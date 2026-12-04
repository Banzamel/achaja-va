// Today in the week calendar: the day's timeline (plan, events, deadlines, the limit's reset, the
// quiet hours) with "now" marked; events have their join button, a click on a point opens its
// details.
import type { TimelineItem } from '../../../core/today/timeline.ts';
import type { CalendarEvent } from '../../../platform/index.ts';
import { JoinButton } from './JoinButton.tsx';

interface Props {
  items: TimelineItem[];
  events: CalendarEvent[];
  onOpen: (item: TimelineItem) => void;
}

export function TodayTimeline({ items, events, onOpen }: Props) {
  return (
    <ol className="tl week-agenda">
      {items.map((item, i) => {
        const event = item.kind === 'event' ? events[item.ref] : undefined;
        return (
          <li key={`${item.time}${item.title}${i}`} className={item.now ? 'now' : ''}>
            <time>{item.time}</time>
            <span className="tl-pt" />
            {item.now ? (
              <span className="tl-text">
                <b className="ellipsis">{item.title}</b>
              </span>
            ) : (
              <span className="tl-line">
                <button type="button" className="tl-text today-row" onClick={() => onOpen(item)}>
                  <b className="ellipsis">{item.title}</b>
                  {item.sub ? <small className="ellipsis">{item.sub}</small> : null}
                </button>
                {event ? <JoinButton link={event.link} /> : null}
              </span>
            )}
          </li>
        );
      })}
    </ol>
  );
}
