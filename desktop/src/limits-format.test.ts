import { expect, it } from 'vitest';
import { limitColor, limitDuration, limitReset, limitResetExact, limitsStaleness } from './limits-format';
it('matches the quota remaining thresholds', () => {
  expect(limitColor(51)).toBe('#30d158');
  expect(limitColor(50)).toBe('#ffd60a');
  expect(limitColor(20)).toBe('#ffd60a');
  expect(limitColor(19)).toBe('#ff9f0a');
  expect(limitColor(5)).toBe('#ff9f0a');
  expect(limitColor(4)).toBe('#ff453a');
});
it('matches Swift limits reset floor and staleness boundaries', () => {
  const now = Date.parse('2026-11-06T09:08:00Z');
  expect(limitDuration(183 * 60000 + 59000)).toBe('3h 3m');
  expect(limitDuration(52 * 3600000)).toBe('2d 4h');
  expect(limitReset('2026-11-06T09:08:59Z', now)).toBe('Resets momentarily');
  expect(limitReset('2026-11-06T09:08:00Z', now)).toBe('resets now');
  expect(limitReset('2026-11-06T10:07:59Z', now)).toBe('resets in 59m');
  expect(limitResetExact('2026-11-06T10:07:59Z', now)).toBeTruthy();
  expect(limitResetExact('invalid', now)).toBeNull();
  expect(limitsStaleness('2026-11-06T08:38:00Z', now)).toBeNull();
  expect(limitsStaleness('2026-11-06T08:37:59Z', now)).toContain('30m ago');
});
