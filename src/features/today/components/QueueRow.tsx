// One row of "Waiting for you": a round mark (the writer's initials in their own colour, or the
// Jira / Terminal sign), the source and time, who wrote, what it is about in two lines; a click unfolds the ready answer (or the next step) and the actions - the main one, open in Slack
// or Jira, and "Done", which hides the row for good.
import { hueOf, initials } from '../../../core/today/hue.ts';
import type { QueueItem } from '../../../core/today/queue.ts';
import { Icon } from '../../../shared/ui/Icon.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { clockTime } from '../clock.ts';

const SECOND_MS = 1000;

export interface QueueAction {
  label: string;
  main?: boolean;
  run: () => void;
}

interface Props {
  item: QueueItem;
  open: boolean;
  actions: QueueAction[];
  onToggle: () => void;
  onDone: () => void;
}

function Mark({ item }: { item: QueueItem }) {
  const hue = { ['--hue' as string]: hueOf(item.who) };
  if (item.kind === 'approval') {
    return (
      <span className="queue-mark approval" aria-hidden="true">
        <Icon name="terminal" size={16} />
      </span>
    );
  }
  if (item.kind === 'jira') {
    return (
      <span className="queue-mark jira" aria-hidden="true">
        <Icon name="jira" size={16} />
      </span>
    );
  }
  return (
    <span className="queue-mark" style={hue} aria-hidden="true">
      {initials(item.who)}
    </span>
  );
}

export function QueueRow({ item, open, actions, onToggle, onDone }: Props) {
  const t = useT();
  const approval = item.kind === 'approval';
  const when = item.at ? clockTime(new Date(item.at * SECOND_MS)) : '';
  const meta = [t(`queue.kind_${item.kind}`), when, item.urgent && !approval ? t('queue.urgent') : '']
    .filter(Boolean)
    .join(' · ');
  // the approval has one thing to do, so the row itself does it
  const onClick = approval ? actions[0]?.run : onToggle;
  return (
    <li className={`queue-row ${item.urgent ? 'urgent' : ''} ${open ? 'open' : ''}`}>
      <button type="button" className="queue-head" aria-expanded={approval ? undefined : open} onClick={onClick}>
        <Mark item={item} />
        <span className="queue-lines">
          <span className="queue-meta">{meta}</span>
          <span className="queue-who">{approval ? t('queue.approval') : item.who}</span>
          {item.text ? <span className="queue-text">{item.text}</span> : null}
        </span>
      </button>
      {open && !approval ? (
        <div className="queue-body">
          {item.suggestion ? (
            <p className="queue-suggestion">
              <b>{t(item.kind === 'slack' ? 'queue.draft' : 'queue.next')}</b> {item.suggestion}
            </p>
          ) : null}
          <div className="queue-actions">
            {actions.map((action) => (
              <button
                key={action.label}
                type="button"
                className={`btn ${action.main ? 'btn-accent' : 'btn-key'}`}
                onClick={action.run}
              >
                {action.label}
              </button>
            ))}
            <button type="button" className="btn btn-ghost" onClick={onDone}>
              ✓ {t('queue.done')}
            </button>
          </div>
        </div>
      ) : null}
    </li>
  );
}
