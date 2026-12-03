// One task on the board: its title (renamed with a click), a note when it has one, arrows to the
// column on either side and delete. Cards can also be dragged between the columns; the column is
// the task's state.
import { moved, neighbour, type Task } from '../../../core/tasks/board.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { TaskTitle } from './TaskTitle.tsx';

interface Props {
  task: Task;
  onSave: (task: Task) => void;
  onRemove: (task: Task) => void;
}

export const DRAG_TYPE = 'text/x-achaja-task';

export function TaskCard({ task, onSave, onRemove }: Props) {
  const t = useT();
  const left = neighbour(task.column, -1);
  const right = neighbour(task.column, 1);
  return (
    <li
      className={`task-card ${task.column}`}
      draggable
      onDragStart={(e) => {
        e.dataTransfer.setData(DRAG_TYPE, String(task.id));
        e.dataTransfer.effectAllowed = 'move';
      }}
    >
      <div className="task-head">
        <TaskTitle title={task.title} onRename={(title) => onSave({ ...task, title })} />
        <button type="button" className="task-icon" title={t('tasks.remove')} onClick={() => onRemove(task)}>
          ✕
        </button>
      </div>
      {task.note ? <p className="task-note">{task.note}</p> : null}
      <div className="task-moves">
        {left ? (
          <button
            type="button"
            className="task-icon"
            title={t(`tasks.${left}`)}
            onClick={() => onSave(moved(task, left))}
          >
            ‹ {t(`tasks.${left}`)}
          </button>
        ) : (
          <span />
        )}
        {right ? (
          <button
            type="button"
            className="task-icon"
            title={t(`tasks.${right}`)}
            onClick={() => onSave(moved(task, right))}
          >
            {t(`tasks.${right}`)} ›
          </button>
        ) : null}
      </div>
    </li>
  );
}
