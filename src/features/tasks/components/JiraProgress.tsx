// How far the synchronization with Jira is: a moving bar while the board is read (its length is not
// known), then how many issues of the knowledge base are done and which are being read.
import { syncShare, type SyncProgress } from '../../../core/tasks/dossier.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function JiraProgress({ progress }: { progress: SyncProgress | null }) {
  const t = useT();
  if (!progress) return null;
  const { phase, done, total, current } = progress;
  const count = { done: String(done), total: String(total), keys: current.join(', ') };
  const text = phase === 'board' ? t('tasks.sync_board') : t('tasks.sync_issues', count);
  return (
    <div className="tasks-progress">
      <progress value={syncShare(progress)} max={1} aria-label={text} />
      <span className="muted small ellipsis">{text}</span>
    </div>
  );
}
