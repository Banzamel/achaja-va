// The day as one bar (core/today/dayBar.ts): the working hours, today's meetings as blocks (the
// past ones faded), a pulsing "now" marker, and under it the next meeting with how soon it starts.
// A click opens the calendar tab.
import { dayBar } from '../../../core/today/dayBar.ts';
import type { CalendarEvent } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';

// The next meeting is "soon" (amber) within this many minutes.
const SOON_MINUTES = 15;

interface Props {
  events: CalendarEvent[];
  hours: string;
  now: Date;
  onOpen: () => void;
}

export function DayBarView({ events, hours, now, onOpen }: Props) {
  const t = useT();
  const bar = dayBar(events, hours, now);
  const soon = bar.next !== null && bar.next.minutes <= SOON_MINUTES;
  return (
    <button type="button" className="day-bar" onClick={onOpen} title={t('today.tab_calendar')}>
      <span className="day-bar-track">
        {bar.blocks.map((block) => (
          <i
            key={`${block.left}${block.title}`}
            className={block.past ? 'past' : ''}
            style={{ left: `${block.left}%`, width: `${block.width}%` }}
            title={block.title}
          />
        ))}
        {bar.now === null ? null : <b className="day-bar-now" style={{ left: `${bar.now}%` }} />}
      </span>
      <span className="day-bar-hours">
        <span>{bar.from}:00</span>
        <span>{bar.to}:00</span>
      </span>
      {bar.next ? (
        <span className={`day-bar-next ${soon ? 'soon' : ''}`}>
          <b>{clockTime(bar.next.start)}</b>
          <span className="ellipsis">{bar.next.title}</span>
          <em>{t('today.in_min', { min: bar.next.minutes })}</em>
        </span>
      ) : (
        <span className="day-bar-next free">{t('glance.no_more')}</span>
      )}
    </button>
  );
}
