// When the board was last read from Jira (or why it is not), with "Synchronize" to read it now.
import type { JiraBoard } from '../../../core/tasks/jira.ts';
import { agoText } from '../../../core/today/today.ts';
import { useT, useTranslator } from '../../../shared/i18n/useT.ts';

const SECOND_MS = 1000;

export function JiraSync({ jira, onSync }: { jira: JiraBoard; onSync: () => void }) {
  const t = useT();
  const { lang } = useTranslator();
  if (jira.state !== 'ok') return <span className="muted small">{t(`tasks.jira_${jira.state}`)}</span>;
  const ago = agoText(jira.synced, Date.now() / SECOND_MS, lang);
  const read = ago ? t('tasks.synced', { ago }) : t('tasks.not_synced');
  return (
    <span className="tasks-sync">
      <span className="muted small">
        {read}
        {jira.failed ? ` · ${t('tasks.sync_failed')}` : ''}
      </span>
      <button type="button" className="today-check" disabled={jira.syncing} onClick={onSync}>
        {jira.syncing ? t('tasks.syncing') : `↻ ${t('tasks.sync')}`}
      </button>
    </span>
  );
}
