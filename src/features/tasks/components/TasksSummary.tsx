// The bar over the board: of all tasks, the part done (full accent) and the part in progress
// (soft accent), with their counts.
import { share, type Counts } from '../../../core/tasks/board.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function TasksSummary({ counts }: { counts: Counts }) {
  const t = useT();
  const { total, doing, done } = counts;
  return (
    <div className="tasks-summary">
      <span className="muted">{t('tasks.total', { count: total })}</span>
      <div className="tasks-bar" aria-hidden>
        <i className="done" style={{ width: `${share(done, total)}%` }} />
        <i className="doing" style={{ width: `${share(doing, total)}%` }} />
      </div>
      <span className="tasks-legend">
        <i className="doing" /> {t('tasks.doing')} {doing}
      </span>
      <span className="tasks-legend">
        <i className="done" /> {t('tasks.done')} {done}
      </span>
    </div>
  );
}
