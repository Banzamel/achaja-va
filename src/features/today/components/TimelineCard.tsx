// The day's timeline of the Today column: one point per plan item, event, deadline, limit reset or
// quiet hours, with "now" marked; a click on a point opens its details.
import type { TimelineItem } from '../../../core/today/timeline.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { TodayCard } from './TodayCard.tsx';

export function TimelineCard({ items, onOpen }: { items: TimelineItem[]; onOpen: (item: TimelineItem) => void }) {
  const t = useT();
  return (
    <TodayCard title={t('today.timeline')}>
      <ol className="tl">
        {items.map((item, i) => (
          <li key={`${item.time}${item.title}${i}`} className={item.now ? 'now' : ''}>
            <time>{item.time}</time>
            <span className="tl-pt" />
            {item.now ? (
              <span className="tl-text">
                <b className="ellipsis">{item.title}</b>
              </span>
            ) : (
              <button type="button" className="tl-text today-row" onClick={() => onOpen(item)}>
                <b className="ellipsis">{item.title}</b>
                {item.sub ? <small className="ellipsis">{item.sub}</small> : null}
              </button>
            )}
          </li>
        ))}
      </ol>
    </TodayCard>
  );
}
