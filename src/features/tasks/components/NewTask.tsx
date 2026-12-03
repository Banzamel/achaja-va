// The line at the top of "To do" for a new task: Enter (or +) adds it.
import { useState, type KeyboardEvent } from 'react';
import { useT } from '../../../shared/i18n/useT.ts';

export function NewTask({ onAdd }: { onAdd: (title: string) => void }) {
  const t = useT();
  const [title, setTitle] = useState('');
  const add = () => {
    const value = title.trim();
    if (!value) return;
    setTitle('');
    onAdd(value);
  };
  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter') add();
  };
  return (
    <div className="task-new">
      <input
        value={title}
        placeholder={t('tasks.new')}
        aria-label={t('tasks.new')}
        onChange={(e) => setTitle(e.target.value)}
        onKeyDown={onKey}
      />
      <button type="button" onClick={add} disabled={!title.trim()} aria-label={t('tasks.add')} title={t('tasks.add')}>
        ＋
      </button>
    </div>
  );
}
