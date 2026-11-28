// The Today panel's pure parts: what is left in the plan for today, and how long ago the phone
// alerts last checked the mail.
import type { PlanRow } from '../plan/format.ts';

export interface TodayItem {
  id: number;
  time: string;
  label: string;
  kind: string;
}

// Plan items still to come today, soonest first (at most `limit`).
export function todayPlan(rows: PlanRow[], now: Date, limit = 4): TodayItem[] {
  const end = new Date(now);
  end.setHours(23, 59, 59, 999);
  const pad = (n: number) => String(n).padStart(2, '0');
  const isToday = (row: PlanRow) => row.next * 1000 >= now.getTime() && row.next * 1000 <= end.getTime();
  return rows
    .filter(isToday)
    .sort((a, b) => a.next - b.next)
    .slice(0, limit)
    .map((row) => {
      const date = new Date(row.next * 1000);
      return {
        id: row.id,
        time: `${pad(date.getHours())}:${pad(date.getMinutes())}`,
        label: row.label,
        kind: row.kind,
      };
    });
}

// "przed chwilą" / "5 min temu" / "2 h temu"; empty when it never checked.
export function agoText(checkedAt: number, now: number, lang: string): string {
  if (!checkedAt) return '';
  const minutes = Math.max(0, Math.floor((now - checkedAt) / 60));
  const pl = lang === 'pl';
  if (minutes < 1) return pl ? 'przed chwilą' : 'just now';
  if (minutes < 60) return pl ? `${minutes} min temu` : `${minutes} min ago`;
  const hours = Math.floor(minutes / 60);
  return pl ? `${hours} h temu` : `${hours} h ago`;
}
