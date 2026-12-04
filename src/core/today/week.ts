// The calendar of the Today column: yesterday, today and the five days after it, each with its
// events (in order) and the Jira issues due that day.
export interface WeekEvent {
  title: string;
  start: string;
}

export interface WeekDay<E, I> {
  date: Date;
  // "YYYY-MM-DD" in local time, as Jira due dates are written
  iso: string;
  today: boolean;
  past: boolean;
  events: E[];
  due: I[];
}

const DAYS_BEFORE = 1;
const DAYS_SHOWN = 7;
const pad = (value: number) => String(value).padStart(2, '0');
export const localDay = (date: Date) => `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;

export function calendarDays<E extends WeekEvent, I extends { due: string }>(
  now: Date,
  events: E[],
  issues: I[],
): WeekDay<E, I>[] {
  const first = new Date(now.getFullYear(), now.getMonth(), now.getDate() - DAYS_BEFORE);
  const todayIso = localDay(now);
  const sorted = [...events].sort((a, b) => new Date(a.start).getTime() - new Date(b.start).getTime());
  return Array.from({ length: DAYS_SHOWN }, (_, i) => {
    const date = new Date(first.getFullYear(), first.getMonth(), first.getDate() + i);
    const iso = localDay(date);
    return {
      date,
      iso,
      today: iso === todayIso,
      past: iso < todayIso,
      events: sorted.filter((event) => localDay(new Date(event.start)) === iso),
      due: issues.filter((issue) => issue.due === iso),
    };
  });
}

// Calendar blocks without a name (or hidden as private) say nothing on the card.
const UNTITLED = /^\(?(no title|bez tytułu|private|prywatne|busy|zajęty)\)?$/i;

export function titled(event: WeekEvent): boolean {
  const title = event.title.trim();
  return title !== '' && !UNTITLED.test(title);
}

const MINUTE_MS = 60_000;

// Minutes until the next event starts, when it is within `soon` minutes; null otherwise.
export function minutesToNext(events: WeekEvent[], now: Date, soon: number): number | null {
  const starts = events
    .map((event) => new Date(event.start).getTime())
    .filter((start) => start > now.getTime())
    .sort((a, b) => a - b);
  if (!starts.length) return null;
  const minutes = Math.round((starts[0] - now.getTime()) / MINUTE_MS);
  return minutes <= soon ? minutes : null;
}
