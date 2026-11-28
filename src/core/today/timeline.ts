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

export interface TimelineItem {
  time: string;
  title: string;
  sub: string;
  now: boolean;
}

const hm = (d: Date) => `${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`;
const valid = (t: string) => /^\d{2}:\d{2}$/.test(t);

export interface TimelineWords {
  now: string;
  morning: string;
  limit: string;
  quiet: string;
  due: string;
}

export function timeline(input: TimelineInput, w: TimelineWords, limit = 8): TimelineItem[] {
  const items: TimelineItem[] = [];
  const add = (time: string, title: string, sub = '') =>
    valid(time) && title && items.push({ time, title, sub, now: false });
  if (input.morningAt) add(input.morningAt, w.morning);
  for (const e of input.events) {
    const d = new Date(e.start);
    if (!Number.isNaN(d.getTime()) && d.toDateString() === input.now.toDateString()) add(hm(d), e.title, e.location);
  }
  for (const p of input.plan) add(p.time, p.label);
  for (const j of input.dueToday) add('23:59', `${j.key} ${j.title}`, w.due);
  if (input.limitReset) {
    const d = new Date(input.limitReset);
    if (!Number.isNaN(d.getTime()) && d.toDateString() === input.now.toDateString()) add(hm(d), w.limit);
  }
  if (valid(input.quietFrom)) add(input.quietFrom, w.quiet);
  items.push({ time: hm(input.now), title: w.now, sub: '', now: true });
  items.sort((a, b) => (a.time === b.time ? Number(b.now) - Number(a.now) : a.time.localeCompare(b.time)));
  // keep the hour around "now": a few past items and what is still to come
  const at = items.findIndex((i) => i.now);
  const start = Math.max(0, Math.min(at - 2, items.length - limit));
  return items.slice(start, start + limit).map((i) => (i.time === '23:59' ? { ...i, time: '—' } : i));
}
