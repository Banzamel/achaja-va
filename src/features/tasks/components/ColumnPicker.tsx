// "Columns" over the board: a list to tick the columns to show, each with its number of cards, and
// "Hide empty". The button tells how many are shown when some are not.
import { useEffect, useRef, useState, type KeyboardEvent } from 'react';
import { columnId, toggled, type ColumnChoice } from '../../../core/tasks/columns.ts';
import type { BoardColumn } from '../../../core/tasks/jira.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Check } from '../../../shared/ui/Check.tsx';

interface Props {
  columns: BoardColumn[];
  shown: number;
  count: (column: BoardColumn) => number;
  choice: ColumnChoice;
  onChange: (choice: ColumnChoice) => void;
}

export function ColumnPicker({ columns, shown, count, choice, onChange }: Props) {
  const t = useT();
  const [open, setOpen] = useState(false);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!open) return undefined;
    const onDown = (e: PointerEvent) => {
      if (!ref.current?.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener('pointerdown', onDown);
    return () => window.removeEventListener('pointerdown', onDown);
  }, [open]);

  const onKey = (e: KeyboardEvent) => {
    if (e.key !== 'Escape' || !open) return;
    // Esc here closes only the list, not the whole section
    e.stopPropagation();
    setOpen(false);
  };
  const some = shown < columns.length;
  return (
    <div className="tasks-columns" ref={ref} onKeyDown={onKey}>
      <button
        type="button"
        className={`tasks-chip ${some ? 'on' : ''}`}
        aria-expanded={open}
        onClick={() => setOpen(!open)}
      >
        {t('tasks.columns')} {some ? <small>{`${shown}/${columns.length}`}</small> : null} ▾
      </button>
      {open ? (
        <div className="tasks-columns-list">
          <Check
            label={t('tasks.hide_empty')}
            checked={choice.hideEmpty}
            onChange={(hideEmpty) => onChange({ ...choice, hideEmpty })}
          />
          <hr />
          {columns.map((column) => {
            const id = columnId(column);
            return (
              <Check
                key={id}
                label={`${column.name || t(`tasks.${column.category}`)} (${count(column)})`}
                checked={!choice.hidden.includes(id)}
                onChange={(on) => onChange(toggled(choice, id, on))}
              />
            );
          })}
        </div>
      ) : null}
    </div>
  );
}
