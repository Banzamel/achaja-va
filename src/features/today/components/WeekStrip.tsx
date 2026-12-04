// The days of the calendar card, yesterday to five days ahead: the weekday, the day of the month and one
// dot per event (at most three); today stands out, the chosen day is selected.
import type { WeekDay } from '../../../core/today/week.ts';

const DOTS_SHOWN = 3;

interface Props {
  days: WeekDay<unknown, unknown>[];
  chosen: string;
  locale: string;
  onChoose: (iso: string) => void;
}

export function WeekStrip({ days, chosen, locale, onChoose }: Props) {
  return (
    <div className="week-strip" role="tablist">
      {days.map((day) => {
        const name = day.date.toLocaleDateString(locale, { weekday: 'short' }).replace('.', '');
        const busy = day.events.length + day.due.length;
        const classes = [
          'week-day',
          day.today ? 'today' : '',
          day.past ? 'past' : '',
          day.iso === chosen ? 'chosen' : '',
        ];
        return (
          <button
            key={day.iso}
            type="button"
            role="tab"
            aria-selected={day.iso === chosen}
            className={classes.filter(Boolean).join(' ')}
            onClick={() => onChoose(day.iso)}
          >
            <small>{name}</small>
            <b>{day.date.getDate()}</b>
            <span className="week-dots">
              {Array.from({ length: Math.min(busy, DOTS_SHOWN) }, (_, i) => (
                <i key={i} />
              ))}
            </span>
          </button>
        );
      })}
    </div>
  );
}
