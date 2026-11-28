// The daily cost trend: one bar per day, scaled to the most expensive day, the cost on hover;
// every other day is labelled, counting back from today.
import { barHeights, dayLabel, tokensText, usdText } from '../../../core/claude/stats.ts';
import type { StatDay } from '../../../platform/index.ts';

// Every other bar gets its date, counting back from today so today is always labelled.
const labelled = (count: number, i: number) => (count - 1 - i) % 2 === 0;

export function DayBars({ days }: { days: StatDay[] }) {
  const heights = barHeights(days, 'cost');
  return (
    <div className="day-bars">
      {days.map((day, i) => (
        <div
          key={day.date}
          className="day-bar"
          title={`${dayLabel(day.date)}: ${usdText(day.cost)} · ${tokensText(day.tokens)} · ×${day.count}`}
        >
          <div className="day-fill" style={{ height: `${heights[i]}%` }} />
          <span className="day-label">{labelled(days.length, i) ? dayLabel(day.date) : ''}</span>
        </div>
      ))}
    </div>
  );
}
