// The day's timeline of the Today column: everything with an hour today - the morning review,
// calendar events, plan items, Jira deadlines, the Claude limit's reset, the start of the quiet
// hours - in order, with "now" where the day is.

export interface TimelineInput {
  now: Date;
  morningAt: string | null;
  events: { title: string; start: string; location: string }[];
  plan: { time: string; label: string }[];
  dueToday: { key: string; title: string }[];
  limitReset: string | null;
  quietFrom: string;
}

export type TimelineKind = 'morning' | 'event' | 'plan' | 'due' | 'limit' | 'quiet' | 'now';

export interface TimelineItem {
  time: string;
  title: string;
  sub: string;
  now: boolean;
  // what the point is, and for events, plan items and deadlines its place in the input (the
  // details window looks it up there)
  kind: TimelineKind;
  ref: number;
}

const hourMinute = (date: Date) =>
  `${String(date.getHours()).padStart(2, '0')}:${String(date.getMinutes()).padStart(2, '0')}`;
const validTime = (time: string) => /^\d{2}:\d{2}$/.test(time);

// Items due "some time today" sort last and show "—" instead of an hour.
const END_OF_DAY = '23:59';
// How many past items stay above "now".
const PAST_ITEMS = 2;

// The hour of a moment, when it falls on the same day as `now`.
function timeToday(iso: string, now: Date): string | null {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime()) || date.toDateString() !== now.toDateString()) return null;
  return hourMinute(date);
}

export interface TimelineWords {
  now: string;
  morning: string;
  limit: string;
  quiet: string;
  due: string;
}

export function timeline(input: TimelineInput, words: TimelineWords, limit = 8): TimelineItem[] {
  const items: TimelineItem[] = [];
  const add = (time: string | null, title: string, kind: TimelineKind, ref = 0, sub = '') =>
    time && validTime(time) && title && items.push({ time, title, sub, now: false, kind, ref });
  if (input.morningAt) add(input.morningAt, words.morning, 'morning');
  input.events.forEach((event, i) => add(timeToday(event.start, input.now), event.title, 'event', i, event.location));
  input.plan.forEach((item, i) => add(item.time, item.label, 'plan', i));
  input.dueToday.forEach((issue, i) => add(END_OF_DAY, `${issue.key} ${issue.title}`, 'due', i, words.due));
  if (input.limitReset) add(timeToday(input.limitReset, input.now), words.limit, 'limit');
  if (validTime(input.quietFrom)) add(input.quietFrom, words.quiet, 'quiet');
  items.push({ time: hourMinute(input.now), title: words.now, sub: '', now: true, kind: 'now', ref: 0 });
  items.sort((a, b) => (a.time === b.time ? Number(b.now) - Number(a.now) : a.time.localeCompare(b.time)));
  // keep the hour around "now": a few past items and what is still to come
  const nowIndex = items.findIndex((item) => item.now);
  const start = Math.max(0, Math.min(nowIndex - PAST_ITEMS, items.length - limit));
  return items.slice(start, start + limit).map((item) => (item.time === END_OF_DAY ? { ...item, time: '—' } : item));
}
