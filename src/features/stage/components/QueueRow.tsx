// One row of "Waiting for you": where it comes from and when, what it is about, and its actions -
// a click unfolds the detail and the ready answer; the main action and "Done" stay on the row.
import { useState } from 'react';
import type { QueueItem } from '../../../core/today/queue.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';

const SECOND_MS = 1000;

export interface QueueAction {
  label: string;
  run: () => void;
}

interface Props {
  item: QueueItem;
  actions: QueueAction[];
  onDone: () => void;
}

function useWhen(at: number): string {
  const { lang } = useTranslator();
  if (!at) return '';
  const date = new Date(at * SECOND_MS);
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';
  const sameDay = date.toDateString() === new Date().toDateString();
  return sameDay
    ? date.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' })
    : date.toLocaleDateString(locale, { day: 'numeric', month: 'short' });
}

export function QueueRow({ item, actions, onDone }: Props) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const when = useWhen(item.at);
  const title = item.kind === 'approval' ? t('queue.approval') : item.title;
  const unfolds = Boolean(item.detail || item.suggestion);
  return (
    <li className={`queue-row ${item.urgent ? 'urgent' : ''}`}>
      <div className="queue-main">
        <span className="queue-source">
          <b>{t(`queue.kind_${item.kind}`)}</b>
          {when ? ` · ${when}` : ''}
          {item.urgent ? ` · ${t('queue.urgent')}` : ''}
        </span>
        <button type="button" className="queue-title" disabled={!unfolds} onClick={() => setOpen(!open)}>
          {title}
        </button>
      </div>
      <div className="queue-actions">
        {actions.map((action) => (
          <button key={action.label} type="button" className="btn btn-accent" onClick={action.run}>
            {action.label}
          </button>
        ))}
        {item.kind === 'approval' ? null : (
          <button type="button" className="btn btn-key" onClick={onDone}>
            {t('queue.done')}
          </button>
        )}
      </div>
      {open ? (
        <div className="queue-detail">
          {item.detail ? <p>{item.detail}</p> : null}
          {item.suggestion ? (
            <p className="queue-suggestion">
              <b>{t(item.kind === 'slack' ? 'queue.draft' : 'queue.next')}</b> {item.suggestion}
            </p>
          ) : null}
        </div>
      ) : null}
    </li>
  );
}
