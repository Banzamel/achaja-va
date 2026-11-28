// Texts and bar heights of the token statistics: short token counts, the estimated cost in
// USD, response times and the daily trend scaled to its largest day.
import type { StatDay } from '../../platform/index.ts';

export function tokensText(count: number): string {
  if (count >= 1_000_000) return `${(count / 1_000_000).toFixed(1)}M`;
  if (count >= 1000) return `${Math.round(count / 1000)}k`;
  return String(count);
}

// Small amounts keep two significant digits: a voice command often costs a fraction of a cent.
export function usdText(usd: number): string {
  if (usd <= 0) return '$0';
  if (usd < 0.01) return `$${usd.toPrecision(2)}`;
  return `$${usd.toFixed(2)}`;
}

export function secondsText(ms: number): string {
  return ms > 0 ? `${(ms / 1000).toFixed(1)} s` : '—';
}

// "2026-11-14" -> "14.11"
export function dayLabel(date: string): string {
  const [, month, day] = date.split('-');
  return month && day ? `${day}.${month}` : date;
}

// The shortest bar in percent: a day with any work stays visible next to a much bigger one.
const MIN_BAR = 3;

// Percent heights of the daily bars.
export function barHeights(days: StatDay[], by: 'cost' | 'tokens'): number[] {
  const max = Math.max(0, ...days.map((day) => day[by]));
  return days.map((day) => (max > 0 && day[by] > 0 ? Math.max(MIN_BAR, Math.round((day[by] / max) * 100)) : 0));
}
