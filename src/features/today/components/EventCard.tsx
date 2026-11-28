// The next calendar event of the Today column: its title, start time and place, and in how many
// minutes it begins.
import type { PhoneOverview } from '../../../platform/index.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';
import { TodayCard } from './TodayCard.tsx';

const MINUTE_MS = 60_000;

type CalendarEvent = NonNullable<PhoneOverview['next_event']>;

export function EventCard({ event, now }: { event: CalendarEvent | null; now: Date }) {
  const t = useT();
  const { lang } = useTranslator();
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';
  const start = event ? new Date(event.start) : null;
  const inMinutes = start ? Math.max(0, Math.round((start.getTime() - now.getTime()) / MINUTE_MS)) : 0;
  return (
    <TodayCard title={t('today.calendar')} pill={event ? t('today.in_min', { min: inMinutes }) : undefined} tone="warn">
      {event && start ? (
        <>
          <div className="today-big ellipsis">{event.title}</div>
          <div className="today-sub">
            {start.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' })}
            {event.location ? ` · ${event.location}` : ''}
          </div>
        </>
      ) : (
        <span className="today-sub">{t('today.no_event')}</span>
      )}
    </TodayCard>
  );
}
