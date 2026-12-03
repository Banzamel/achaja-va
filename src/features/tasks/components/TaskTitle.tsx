// A task's title, renamed in place: a click opens the field, Enter or leaving it saves, Esc keeps
// the old name.
import { useState, type KeyboardEvent } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';

export function TaskTitle({ title, onRename }: { title: string; onRename: (title: string) => void }) {
  const t = useT();
  const [draft, setDraft] = useState<string | null>(null);
  const finish = () => {
    const value = draft?.trim() ?? '';
    setDraft(null);
    if (value && value !== title) onRename(value);
  };
  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter') finish();
    if (e.key !== 'Escape') return;
    // Esc here only cancels the rename, it does not close the whole section
    e.stopPropagation();
    setDraft(null);
  };
  if (draft === null)
    return (
      <button type="button" className="task-title" title={t('tasks.rename')} onClick={() => setDraft(title)}>
        {title}
      </button>
    );
  return (
    <input
      className="task-title-edit"
      value={draft}
      autoFocus
      aria-label={t('tasks.rename')}
      onChange={(e) => setDraft(e.target.value)}
      onKeyDown={onKey}
      onBlur={finish}
    />
  );
}
