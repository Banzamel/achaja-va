// One day of the week calendar other than today: its events (start–end, title, place, the join
// button) and the Jira issues due that day; a click on an event opens its details.
import type { CalendarEvent, JiraIssue } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';
import { JoinButton } from './JoinButton.tsx';

interface Props {
  events: CalendarEvent[];
  due: JiraIssue[];
  onEvent: (event: CalendarEvent) => void;
  onIssue: (issue: JiraIssue) => void;
}

function span(event: CalendarEvent): string {
  const start = clockTime(new Date(event.start));
  const end = new Date(event.end);
  return Number.isNaN(end.getTime()) ? start : `${start}–${clockTime(end)}`;
}

export function DayAgenda({ events, due, onEvent, onIssue }: Props) {
  const t = useT();
  if (!events.length && !due.length) return <p className="today-sub week-empty">{t('today.day_empty')}</p>;
  return (
    <ul className="week-agenda">
      {events.map((event) => (
        <li key={event.start + event.title}>
          <button type="button" className="week-event" onClick={() => onEvent(event)}>
            <span className="today-time">{span(event)}</span>
            <span className="week-what">
              <b>{event.title}</b>
              {event.location ? <small>{event.location}</small> : null}
            </span>
          </button>
          <JoinButton link={event.link} />
        </li>
      ))}
      {due.map((issue) => (
        <li key={issue.key}>
          <button type="button" className="week-event" onClick={() => onIssue(issue)}>
            <span className="today-time">{t('today.due_short')}</span>
            <span className="week-what">
              <b>
                {issue.key} {issue.title}
              </b>
              <small>{t('det.jira_due')}</small>
            </span>
          </button>
        </li>
      ))}
    </ul>
  );
}
