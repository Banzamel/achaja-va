// One column of the board (to do, in progress, done) with its count; a card dropped on it moves
// here. "To do" starts with the line for a new task.
import { useState, type DragEvent, type ReactNode } from 'react';
import type { Column, Task } from '../../../core/tasks/board.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { DRAG_TYPE, TaskCard } from './TaskCard.tsx';

interface Props {
  column: Column;
  tasks: Task[];
  onDrop: (id: number, column: Column) => void;
  onSave: (task: Task) => void;
  onRemove: (task: Task) => void;
  children?: ReactNode;
}

export function TaskColumn({ column, tasks, onDrop, onSave, onRemove, children }: Props) {
  const t = useT();
  const [over, setOver] = useState(false);
  const accept = (e: DragEvent) => {
    if (!e.dataTransfer.types.includes(DRAG_TYPE)) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    setOver(true);
  };
  const drop = (e: DragEvent) => {
    e.preventDefault();
    setOver(false);
    const id = Number(e.dataTransfer.getData(DRAG_TYPE));
    if (id) onDrop(id, column);
  };
  return (
    <section
      className={`task-column ${over ? 'over' : ''}`}
      onDragOver={accept}
      onDragLeave={() => setOver(false)}
      onDrop={drop}
      aria-label={t(`tasks.${column}`)}
    >
      <header className="task-column-head">
        <b>{t(`tasks.${column}`)}</b>
        <span className="task-count">{tasks.length}</span>
      </header>
      {children}
      <ul className="task-list">
        {tasks.map((task) => (
          <TaskCard key={task.id} task={task} onSave={onSave} onRemove={onRemove} />
        ))}
      </ul>
    </section>
  );
}
