// The week calendar of the Today column: the seven days from Monday to Sunday of the week that
// holds `now`, each with its events (in order) and the Jira issues due that day.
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

const WEEK_DAYS = 7;
const pad = (value: number) => String(value).padStart(2, '0');
export const localDay = (date: Date) => `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;

// Monday 00:00 of the week that holds `now` (Sunday belongs to the week before, as in Poland).
export function weekStart(now: Date): Date {
  const monday = new Date(now.getFullYear(), now.getMonth(), now.getDate());
  const sinceMonday = (monday.getDay() + WEEK_DAYS - 1) % WEEK_DAYS;
  monday.setDate(monday.getDate() - sinceMonday);
  return monday;
}

export function weekDays<E extends WeekEvent, I extends { due: string }>(
  now: Date,
  events: E[],
  issues: I[],
): WeekDay<E, I>[] {
  const monday = weekStart(now);
  const todayIso = localDay(now);
  const sorted = [...events].sort((a, b) => new Date(a.start).getTime() - new Date(b.start).getTime());
  return Array.from({ length: WEEK_DAYS }, (_, i) => {
    const date = new Date(monday.getFullYear(), monday.getMonth(), monday.getDate() + i);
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
