// The day at a glance in the left column: the working hours as one bar, today's meetings as blocks
// on it and "now" as a marker, plus the next meeting and how soon it starts.
import type { CalendarEvent } from '../../platform/index.ts';

export interface DayBlock {
  // where the block starts and how wide it is, in percent of the bar
  left: number;
  width: number;
  title: string;
  past: boolean;
}

export interface DayBar {
  from: number;
  to: number;
  blocks: DayBlock[];
  // percent of the bar, null outside the working hours
  now: number | null;
  next: { title: string; start: Date; minutes: number } | null;
}

const MINUTE_MS = 60_000;
const HOUR_MINUTES = 60;
const DEFAULT_HOURS: [number, number] = [8, 18];
// A meeting without an end time is drawn as half an hour.
const DEFAULT_LENGTH_MINUTES = 30;
// Thin blocks would vanish: each one keeps at least this share of the bar.
const MIN_WIDTH = 1.5;
const HOURS = /^(\d{1,2}):\d{2}\s*-\s*(\d{1,2}):(\d{2})$/;

// "07:00-19:00" -> [7, 19] (the end rounded up to the full hour); anything else -> 8 to 18.
export function workHours(text: string): [number, number] {
  const match = HOURS.exec(text.trim());
  if (!match) return DEFAULT_HOURS;
  const from = Number(match[1]);
  const to = Number(match[2]) + (Number(match[3]) > 0 ? 1 : 0);
  return from < to ? [from, Math.min(to, 24)] : DEFAULT_HOURS;
}

const minutesOf = (date: Date) => date.getHours() * HOUR_MINUTES + date.getMinutes();

export function dayBar(events: CalendarEvent[], hours: string, now: Date): DayBar {
  const [from, to] = workHours(hours);
  const span = (to - from) * HOUR_MINUTES;
  const share = (minutes: number) => ((minutes - from * HOUR_MINUTES) / span) * 100;
  const clamp = (value: number) => Math.max(0, Math.min(100, value));

  const timed = events
    .map((event) => ({ event, start: new Date(event.start), end: new Date(event.end || event.start) }))
    .filter(({ start }) => !Number.isNaN(start.getTime()))
    .sort((a, b) => a.start.getTime() - b.start.getTime());
  const blocks = timed.map(({ event, start, end }) => {
    const length = end > start ? (end.getTime() - start.getTime()) / MINUTE_MS : DEFAULT_LENGTH_MINUTES;
    const left = clamp(share(minutesOf(start)));
    const right = clamp(share(minutesOf(start) + length));
    return { left, width: Math.max(MIN_WIDTH, right - left), title: event.title, past: end <= now };
  });

  const position = share(minutesOf(now));
  const upcoming = timed.find(({ start }) => start > now);
  const next = upcoming
    ? {
        title: upcoming.event.title,
        start: upcoming.start,
        minutes: Math.round((upcoming.start.getTime() - now.getTime()) / MINUTE_MS),
      }
    : null;
  return { from, to, blocks, now: position >= 0 && position <= 100 ? position : null, next };
}
