// The calendar on the Today column: the next event big (title, time, place, in how many minutes
// when it is soon), then the following ones of the next days with their day and time.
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

// status: the calendar connector as the last reading saw it ("connected", "needs-auth", ...)
export function EventCard({ events, status, now }: { events: CalendarEvent[]; status: string; now: Date }) {
  const t = useT();
  const { lang } = useTranslator();
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';
  const [next, ...later] = events;
  const start = next ? new Date(next.start) : null;
  const inMinutes = start ? Math.max(0, Math.round((start.getTime() - now.getTime()) / MINUTE_MS)) : 0;
  const pill = start && inMinutes <= SOON_MINUTES ? t('today.in_min', { min: inMinutes }) : undefined;
  const tomorrow = new Date(now.getTime() + DAY_MS);

  const time = (date: Date) => date.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' });
  const day = (date: Date) => {
    if (sameDay(date, now)) return '';
    if (sameDay(date, tomorrow)) return `${t('today.tomorrow')} `;
    return `${date.toLocaleDateString(locale, { weekday: 'short' })} `;
  };

  return (
    <TodayCard title={t('today.calendar')} pill={pill} tone="warn">
      {next && start ? (
        <>
          <div className="today-big ellipsis">{next.title}</div>
          <div className="today-sub">
            {day(start)}
            {time(start)}
            {next.location ? ` · ${next.location}` : ''}
          </div>
          {later.length ? (
            <ul className="today-list">
              {later.map((event) => {
                const at = new Date(event.start);
                return (
                  <li key={event.start + event.title}>
                    <span className="today-time">
                      {day(at)}
                      {time(at)}
                    </span>
                    <span className="ellipsis">{event.title}</span>
                  </li>
                );
              })}
            </ul>
          ) : null}
        </>
      ) : (
        <span className="today-sub">{status && status !== 'connected' ? t('today.cal_off') : t('today.no_event')}</span>
      )}
    </TodayCard>
  );
}
