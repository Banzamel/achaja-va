// The calendar on the Today column: the next event big (title, time, place, in how many minutes
// when it is soon), then the following ones of the next days with their day and time; a click
// opens an event's details.
import type { PhoneOverview } from '../../../platform/index.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { TodayCard } from './TodayCard.tsx';

const MINUTE_MS = 60_000;
const DAY_MS = 24 * 60 * MINUTE_MS;
// The "in N min" pill only for an event within the next two hours.
const SOON_MINUTES = 120;

type CalendarEvent = PhoneOverview['upcoming'][number];

function sameDay(a: Date, b: Date): boolean {
  return a.toDateString() === b.toDateString();
}

// Calendar blocks without a name (or hidden as private) say nothing on the card.
const UNTITLED = /^\(?(no title|bez tytułu|private|prywatne|busy|zajęty)\)?$/i;
// Events listed under the next one.
const LATER_SHOWN = 3;

function titled(event: CalendarEvent): boolean {
  const title = event.title.trim();
  return title !== '' && !UNTITLED.test(title);
}

interface Props {
  events: CalendarEvent[];
  // the calendar connector as the last reading saw it ("connected", "needs-auth", ...)
  status: string;
  now: Date;
  onOpen: (event: CalendarEvent) => void;
}

export function EventCard({ events, status, now, onOpen }: Props) {
  const t = useT();
  const { lang } = useTranslator();
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';
  const [next, ...rest] = events.filter(titled);
  const later = rest.slice(0, LATER_SHOWN);
  const start = next ? new Date(next.start) : null;
  const inMinutes = start ? Math.max(0, Math.round((start.getTime() - now.getTime()) / MINUTE_MS)) : 0;
  const pill = start && inMinutes <= SOON_MINUTES ? t('today.in_min', { min: inMinutes }) : undefined;
  const tomorrow = new Date(now.getTime() + DAY_MS);

  const time = (date: Date) => date.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' });
  const day = (date: Date) => {
    if (sameDay(date, now)) return t('today.today');
    if (sameDay(date, tomorrow)) return t('today.tomorrow');
    return date.toLocaleDateString(locale, { weekday: 'long' });
  };

  if (!next || !start) {
    const empty = status && status !== 'connected' ? t('today.cal_off') : t('today.no_event');
    return (
      <TodayCard title={t('today.calendar')} tone="warn">
        <span className="today-sub">{empty}</span>
      </TodayCard>
    );
  }

  // the list repeats a day only when it changes (the first one is in the line under the title)
  let shownDay = start.toDateString();
  return (
    <TodayCard title={t('today.calendar')} pill={pill} tone="warn">
      <button type="button" className="today-open" onClick={() => onOpen(next)}>
        <span className="today-big today-two-lines">{next.title}</span>
        <span className="today-sub">
          {day(start)}, {time(start)}
          {next.location ? ` · ${next.location}` : ''}
        </span>
      </button>
      {later.length ? (
        <ul className="today-list today-events">
          {later.flatMap((event) => {
            const at = new Date(event.start);
            const heading =
              at.toDateString() === shownDay
                ? []
                : [
                    <li key={`day-${at.toDateString()}`} className="today-day">
                      {day(at)}
                    </li>,
                  ];
            shownDay = at.toDateString();
            return [
              ...heading,
              <li key={event.start + event.title}>
                <button type="button" className="today-row" onClick={() => onOpen(event)}>
                  <span className="today-time">{time(at)}</span>
                  <span className="ellipsis">{event.title}</span>
                </button>
              </li>,
            ];
          })}
        </ul>
      ) : null}
    </TodayCard>
  );
}
