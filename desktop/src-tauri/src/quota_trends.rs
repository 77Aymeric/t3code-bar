//! In-memory observations from the limits snapshots Bar already receives.
use bar_core::limits::{Account, LimitsSnapshot, Window};
use chrono::{DateTime, Duration, Utc};
use std::collections::{HashMap, VecDeque};

const HISTORY_SECONDS: i64 = 3600;
const FRESH_SECONDS: i64 = 1800;
const MIN_SAMPLE_SECONDS: i64 = 300;

/// What recent readings say about a window. No value means they say nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Forecast {
    /// Not enough readings yet to measure a rate.
    Estimating,
    /// Usage did not move over the measured period.
    Idle,
    /// The window resets before the current rate would exhaust it.
    LastsUntilReset,
    LimitAt(DateTime<Utc>),
}

#[derive(Default)]
pub(crate) struct QuotaTrends {
    windows: HashMap<(String, String, Option<String>, String), Trend>,
}

#[derive(Default)]
struct Trend {
    samples: VecDeque<(i64, f64)>,
    reset: Option<i64>,
}

fn key(a: &Account, w: &Window) -> (String, String, Option<String>, String) {
    (
        a.id.clone(),
        a.driver.clone(),
        a.email.clone(),
        w.id.clone(),
    )
}

impl Trend {
    fn observe(&mut self, at: i64, used: f64, reset: Option<i64>) -> bool {
        let mut refilled = false;
        if let Some(&(previous, previous_used)) = self.samples.back() {
            if at <= previous {
                return false;
            }
            let rollover = self.reset.is_some_and(|old| {
                old <= at && (reset.is_some_and(|new| new > at) || used < previous_used)
            });
            refilled = (rollover || (previous_used >= 100.0 && used < previous_used))
                && previous_used > 0.0
                && used < 100.0;
            if rollover || used < previous_used || at - previous > FRESH_SECONDS {
                self.samples.clear();
            }
        }
        while self
            .samples
            .front()
            .is_some_and(|(t, _)| at - t > HISTORY_SECONDS)
        {
            self.samples.pop_front();
        }
        self.samples.push_back((at, used));
        self.reset = reset;
        refilled
    }

    fn forecast(&self, at: i64, now: i64, used: f64) -> Option<Forecast> {
        let &(start, baseline) = self.samples.front()?;
        let &(latest, last_used) = self.samples.back()?;
        if latest != at
            || last_used != used
            || now - latest > FRESH_SECONDS
            || used >= 100.0
            || self.reset.is_some_and(|reset| reset <= now)
        {
            return None;
        }
        if latest - start < MIN_SAMPLE_SECONDS {
            return Some(Forecast::Estimating);
        }
        if used <= baseline {
            return Some(Forecast::Idle);
        }
        let seconds_left = (100.0 - used) * (latest - start) as f64 / (used - baseline);
        let eta = latest.checked_add(seconds_left.ceil() as i64)?;
        if self.reset.is_some_and(|reset| eta >= reset) {
            return Some(Forecast::LastsUntilReset);
        }
        if eta <= now {
            return None;
        }
        DateTime::from_timestamp(eta, 0).map(Forecast::LimitAt)
    }
}

impl QuotaTrends {
    pub(crate) fn observe(&mut self, snapshot: &LimitsSnapshot, now: DateTime<Utc>) -> Vec<String> {
        let mut resets = Vec::new();
        self.windows.retain(|_, trend| {
            trend
                .samples
                .back()
                .is_some_and(|(t, _)| now.timestamp() - t <= 86400)
        });
        for account in &snapshot.accounts {
            if account.checked_at > now
                || now - account.checked_at > Duration::seconds(FRESH_SECONDS)
            {
                continue;
            }
            for window in &account.windows {
                if self
                    .windows
                    .entry(key(account, window))
                    .or_default()
                    .observe(
                        account.checked_at.timestamp(),
                        window.used_percent,
                        window.resets_at.map(|dt| dt.timestamp()),
                    )
                {
                    let label = account
                        .display_name
                        .clone()
                        .unwrap_or_else(|| super::provider_label(&account.driver));
                    resets.push(format!("{label} · {}", window.label));
                }
            }
        }
        resets
    }

    pub(crate) fn forecast(
        &self,
        a: &Account,
        w: &Window,
        now: DateTime<Utc>,
    ) -> Option<Forecast> {
        self.windows.get(&key(a, w))?.forecast(
            a.checked_at.timestamp(),
            now.timestamp(),
            w.used_percent,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recent_rate_extrapolates_until_reset_and_expires_when_stale() {
        let mut trend = Trend::default();
        trend.observe(1000, 60.0, Some(4000));
        trend.observe(1600, 70.0, Some(4000));
        assert_eq!(
            trend.forecast(1600, 1600, 70.0),
            DateTime::from_timestamp(3400, 0).map(Forecast::LimitAt)
        );
        assert!(trend.forecast(1600, 3401, 70.0).is_none());
        trend.observe(1900, 70.0, Some(2200));
        assert_eq!(
            trend.forecast(1900, 1900, 70.0),
            Some(Forecast::LastsUntilReset)
        );
        assert!(trend.forecast(1900, 2200, 70.0).is_none());
    }

    #[test]
    fn reset_requires_a_new_reading_and_restarts_the_baseline() {
        let mut trend = Trend::default();
        assert!(!trend.observe(1000, 75.0, Some(1900)));
        assert!(!trend.observe(1600, 80.0, Some(1900)));
        assert!(!trend.observe(1200, 0.0, Some(6000)));
        assert!(trend.observe(2000, 2.0, Some(6000)));
        assert!(!trend.observe(2000, 2.0, Some(6000)));
        assert_eq!(
            trend.forecast(2000, 2000, 2.0),
            Some(Forecast::Estimating)
        );
    }

    #[test]
    fn no_guess_for_short_idle_or_disconnected_samples() {
        let mut trend = Trend::default();
        trend.observe(100, 1.0, None);
        trend.observe(125, 2.0, None);
        assert_eq!(trend.forecast(125, 125, 2.0), Some(Forecast::Estimating));
        trend.observe(3000, 25.0, None);
        trend.observe(3500, 25.0, None);
        assert_eq!(trend.forecast(3500, 3500, 25.0), Some(Forecast::Idle));
        trend.observe(4000, 100.0, None);
        assert!(trend.observe(4500, 0.0, None));
    }
}
