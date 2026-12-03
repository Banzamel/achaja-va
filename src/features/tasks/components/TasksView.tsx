// The Tasks section: my main tasks on a board of three columns (to do, in progress, done) with how
// far along each one is, and the whole board's progress on top. Achaja can change it by voice too
// ("add a task", "the report is half done").
import { COLUMNS, byColumn, moved, overall, type Column, type Task } from '../../../core/tasks/board.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';
import { useBoard } from '../hooks/useBoard.ts';
import { NewTask } from './NewTask.tsx';
import { TaskColumn } from './TaskColumn.tsx';

export function TasksView({ onNote }: { onNote: (text: string) => void }) {
  const t = useT();
  const modal = useService(ModalService);
  const board = useBoard((error) => onNote(t('tasks.error', { error })));
  const columns = byColumn(board.tasks);
  const done = overall(board.tasks);

  const drop = (id: number, column: Column) => {
    const task = board.tasks.find((x) => x.id === id);
    if (task && task.column !== column) void board.save(moved(task, column));
  };

  const remove = async (task: Task) => {
    if (await modal.confirm(t('tasks.remove_ask', { name: task.title }), t('btn.yes'), t('btn.no')))
      void board.remove(task.id);
  };

  return (
    <div className="tab-page tasks-page">
      <div className="tasks-summary">
        <span className="muted">{t('tasks.overall', { count: board.tasks.length })}</span>
        <div className="tasks-bar" aria-hidden>
          <i style={{ width: `${done}%` }} />
        </div>
        <b>{done}%</b>
      </div>
      <div className="tasks-board">
        {COLUMNS.map((column) => (
          <TaskColumn
            key={column}
            column={column}
            tasks={columns[column]}
            onDrop={drop}
            onSave={(task) => void board.save(task)}
            onRemove={(task) => void remove(task)}
          >
            {column === 'todo' ? <NewTask onAdd={(title) => void board.add(title)} /> : null}
          </TaskColumn>
        ))}
      </div>
    </div>
  );
}
