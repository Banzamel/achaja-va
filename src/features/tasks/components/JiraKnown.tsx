// What the knowledge base says about an issue, on its card: who waits for me there, and how many
// comments, files and Slack messages it has. A click opens all of it.
import { knownCounts, type Known } from '../../../core/tasks/dossier.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function JiraKnown({ known, onOpen }: { known: Known | null; onOpen: () => void }) {
  const t = useT();
  if (!known) return null;
  const counts = knownCounts(known);
  return (
    <>
      {known.waiting ? <p className="task-waiting">⏳ {known.waiting}</p> : null}
      <button type="button" className="task-link" title={known.summary} onClick={onOpen}>
        🧠 {t('know.open')}
        {counts ? ` · ${counts}` : ''}
      </button>
    </>
  );
}
