#[cfg(not(target_os = "macos"))]
use bar_core::threads::ThreadStatus;
use bar_core::{settings::MenuBarMode, threads::ThreadSummary};

#[cfg(target_os = "macos")]
#[path = "tray_macos.rs"]
mod macos;

pub fn update(
    app: &tauri::AppHandle,
    summary: &ThreadSummary,
    snapshot: Option<&super::AppSnapshot>,
) {
    let Some(tray) = app.tray_by_id("bar-tray") else {
        return;
    };
    let status = summary.status;
    let label = format!("{status:?}");
    #[cfg(not(target_os = "macos"))]
    update_icon(&tray, summary);
    #[cfg(target_os = "macos")]
    {
        let title = snapshot.and_then(|snapshot| menu_bar_title(summary, snapshot));
        if let Err(error) = macos::update(&tray, status, summary.badge_count, title.as_deref()) {
            crate::record("tray_render_error", serde_json::json!({"error":error}));
        }
    }
    if let Err(error) = tray.set_tooltip(Some(format!(
        "T3 Code Bar · {label} · {} running · {} need attention",
        summary.running_count, summary.attention_count
    ))) {
        crate::record(
            "tray_tooltip_error",
            serde_json::json!({"error":error.to_string()}),
        );
    }
}

#[cfg(any(target_os = "macos", test))]
fn menu_bar_title(summary: &ThreadSummary, snapshot: &super::AppSnapshot) -> Option<String> {
    let mode = snapshot.settings.menu_bar_mode;
    if mode == MenuBarMode::Minimal {
        return None;
    }

    let selected = snapshot.settings.menu_bar_limit_ids.as_ref();
    let values = snapshot
        .limits
        .as_ref()
        .into_iter()
        .flat_map(|limits| limits.groups.iter())
        .flat_map(|group| {
            let driver = group
                .get("driver")
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            group
                .get("rows")
                .and_then(serde_json::Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(move |row| {
                    let id = row.get("id")?.as_str()?;
                    let key = format!("{driver}:{id}");
                    if selected.is_some_and(|ids| !ids.contains(&key)) {
                        return None;
                    }
                    let remaining = row.get("remainingPercent")?.as_i64()?;
                    (0..=100)
                        .contains(&remaining)
                        .then(|| format!("{remaining}%"))
                })
        })
        .collect::<Vec<_>>();
    let max_values = if selected.is_some() { 6 } else { 5 };
    let quota_label = if values.is_empty() {
        "—".to_owned()
    } else {
        let suffix = (values.len() > max_values)
            .then(|| format!(" +{}", values.len() - max_values))
            .unwrap_or_default();
        format!(
            "{}{}",
            values
                .iter()
                .take(max_values)
                .cloned()
                .collect::<Vec<_>>()
                .join(" · "),
            suffix
        )
    };

    Some(match mode {
        MenuBarMode::Minimal => return None,
        MenuBarMode::Quotas => quota_label,
        MenuBarMode::Complete => {
            let running = if snapshot.online {
                summary.running_count.to_string()
            } else {
                "—".to_owned()
            };
            format!("{running} · {quota_label}")
        }
    })
}

#[cfg(not(target_os = "macos"))]
fn update_icon(tray: &tauri::tray::TrayIcon, summary: &ThreadSummary) {
    let status = summary.status;
    let label = format!("{status:?}");
    let attention = matches!(
        status,
        ThreadStatus::Approval
            | ThreadStatus::Input
            | ThreadStatus::Request
            | ThreadStatus::Woke
            | ThreadStatus::Failed
            | ThreadStatus::Limited
    );
    let title = if attention {
        if summary.badge_count > 1 {
            format!("{label} {}", summary.badge_count)
        } else {
            label.clone()
        }
    } else if summary.badge_count > 1 {
        summary.badge_count.to_string()
    } else {
        String::new()
    };
    let _ = tray.set_title(Some(&title));
    let image = tauri::include_image!("icons/32x32.png");
    let mut rgba = image.rgba().to_vec();
    if status != ThreadStatus::Settled {
        let color = match status {
            ThreadStatus::Working | ThreadStatus::Goal => [96, 165, 250, 255],
            ThreadStatus::Approval | ThreadStatus::Woke | ThreadStatus::Limited => {
                [251, 191, 36, 255]
            }
            ThreadStatus::Input => [165, 180, 252, 255],
            ThreadStatus::Request => [240, 171, 252, 255],
            ThreadStatus::Failed => [248, 113, 113, 255],
            ThreadStatus::Done => [52, 211, 153, 255],
            _ => [163, 163, 163, 255],
        };
        let width = image.width() as usize;
        let height = image.height() as usize;
        for y in 0..height {
            for x in 0..width {
                let distance =
                    (x as f64 - width as f64 * 0.805).hypot(y as f64 - height as f64 * 0.805);
                let pixel = &mut rgba[(y * width + x) * 4..][..4];
                if distance <= width as f64 * 0.139 {
                    pixel.copy_from_slice(&color);
                } else if distance <= width as f64 * 0.181 {
                    pixel.copy_from_slice(&[0, 0, 0, 255]);
                }
            }
        }
    }
    let _ = tray.set_icon(Some(tauri::image::Image::new_owned(
        rgba,
        image.width(),
        image.height(),
    )));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(mode: MenuBarMode, ids: Option<Vec<&str>>) -> super::super::AppSnapshot {
        let mut snapshot = super::super::AppSnapshot::default();
        snapshot.online = true;
        snapshot.settings.menu_bar_mode = mode;
        snapshot.settings.menu_bar_limit_ids =
            ids.map(|ids| ids.into_iter().map(str::to_owned).collect());
        snapshot.limits = Some(super::super::LimitsReport {
            groups: vec![serde_json::json!({
                "driver":"openai",
                "rows":[
                    {"id":"five-hour","remainingPercent":72},
                    {"id":"weekly","remainingPercent":41},
                    {"id":"invalid","remainingPercent":101}
                ]
            })],
            ..Default::default()
        });
        snapshot
    }

    #[test]
    fn menu_bar_modes_show_percentages_and_keep_minimal_thread_badge() {
        let summary = ThreadSummary::new(&[], false);
        assert_eq!(
            menu_bar_title(&summary, &snapshot(MenuBarMode::Quotas, None)).as_deref(),
            Some("72% · 41%")
        );
        assert_eq!(
            menu_bar_title(&summary, &snapshot(MenuBarMode::Minimal, None)),
            None
        );
        assert_eq!(
            menu_bar_title(&summary, &snapshot(MenuBarMode::Complete, None)).as_deref(),
            Some("0 · 72% · 41%")
        );
        let mut offline = snapshot(MenuBarMode::Complete, None);
        offline.online = false;
        assert_eq!(
            menu_bar_title(&summary, &offline).as_deref(),
            Some("— · 72% · 41%")
        );
    }

    #[test]
    fn menu_bar_quota_selection_filters_rows_and_allows_none() {
        let summary = ThreadSummary::new(&[], false);
        assert_eq!(
            menu_bar_title(
                &summary,
                &snapshot(MenuBarMode::Quotas, Some(vec!["openai:weekly"]))
            )
            .as_deref(),
            Some("41%")
        );
        assert_eq!(
            menu_bar_title(&summary, &snapshot(MenuBarMode::Quotas, Some(vec![]))).as_deref(),
            Some("—")
        );
    }
}
