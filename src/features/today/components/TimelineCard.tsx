// The day's timeline of the Today column: one point per plan item, event, deadline, limit reset or
// quiet hours, with "now" marked.
import type { TimelineItem } from '../../../core/today/timeline.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { TodayCard } from './TodayCard.tsx';

export function TimelineCard({ items }: { items: TimelineItem[] }) {
  const t = useT();
  return (
    <TodayCard title={t('today.timeline')}>
      <ol className="tl">
        {items.map((item, i) => (
          <li key={`${item.time}${item.title}${i}`} className={item.now ? 'now' : ''}>
            <time>{item.time}</time>
            <span className="tl-pt" />
            <span className="tl-text">
              <b className="ellipsis">{item.title}</b>
              {item.sub ? <small className="ellipsis">{item.sub}</small> : null}
            </span>
          </li>
        ))}
      </ol>
    </TodayCard>
  );
}
