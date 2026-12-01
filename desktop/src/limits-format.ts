import type { ForecastState } from './contracts';

export function limitColor(remaining: number): string {
  return remaining > 50 ? '#30d158' : remaining >= 20 ? '#ffd60a' : remaining >= 5 ? '#ff9f0a' : '#ff453a';
}
export function limitDuration(milliseconds: number): string {
  const minutes = Math.floor(Math.max(0, milliseconds) / 60000);
  const hours = Math.floor(minutes / 60);
  const days = Math.floor(hours / 24);
  return days > 0 ? `${days}d ${hours % 24}h` : hours > 0 ? `${hours}h ${minutes % 60}m` : `${minutes}m`;
}
export function limitReset(reset: string | null, now = Date.now()): string | null {
  if (!reset) return null;
  const remaining = Date.parse(reset) - now;
  if (!Number.isFinite(remaining)) return null;
  return remaining <= 0 ? 'resets now' : remaining < 60000 ? 'Resets momentarily' : `resets in ${limitDuration(remaining)}`;
}
export function limitResetExact(reset: string | null, now = Date.now()): string | null {
  if (!reset) return null;
  const target = Date.parse(reset);
  if (!Number.isFinite(target)) return null;
  const targetDate = new Date(target);
  const nowDate = new Date(now);
  const sameDay =
    targetDate.getFullYear() === nowDate.getFullYear() &&
    targetDate.getMonth() === nowDate.getMonth() &&
    targetDate.getDate() === nowDate.getDate();
  const time = targetDate.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
  if (sameDay) return time;
  const day = targetDate.toLocaleDateString([], { month: 'short', day: 'numeric' });
  return `${day}, ${time}`;
}
export function limitAgo(date: string, now = Date.now()): string {
  const age = Math.max(0, now - Date.parse(date));
  if (!Number.isFinite(age) || age < 60000) return 'just now';
  const minutes = Math.floor(age / 60000);
  return minutes < 60 ? `${minutes}m ago` : minutes < 1440 ? `${Math.floor(minutes / 60)}h ago` : `${Math.floor(minutes / 1440)}d ago`;
}
export function limitsStaleness(checkedAt: string | null, now = Date.now()): string | null {
  if (!checkedAt || now - Date.parse(checkedAt) <= 1800000 || !Number.isFinite(Date.parse(checkedAt))) return null;
  return `T3 Code last checked ${limitAgo(checkedAt, now)}. These numbers may be out of date. Open T3 Code to refresh them.`;
}

const forecastLabels: Record<ForecastState, string> = { estimating: 'Estimating pace…', idle: 'No recent usage', lastsUntilReset: 'Lasts until reset' };

export function quotaForecast(at: string | null | undefined, now: number, state?: ForecastState | null): string | null {
  if (state) return forecastLabels[state];
  const remaining = at ? Date.parse(at) - now : NaN;
  if (!Number.isFinite(remaining) || remaining <= 0) return null;
  return remaining < 60000 ? 'Limit in <1m at this pace' : `Limit in ~${limitDuration(remaining)} at this pace`;
}
