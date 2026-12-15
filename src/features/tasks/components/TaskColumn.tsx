// One column of the board (a Jira status, or a state of my own tasks) with its count: my tasks of
// that state, then the Jira issues in that status. My task dropped on the state's column moves here,
// a Jira issue dropped on a status changes to it.
import { useState, type DragEvent, type ReactNode } from 'react';
import type { Column, Task } from '../../../core/tasks/board.ts';
import type { BoardColumn, BoardIssue, JiraChange } from '../../../core/tasks/jira.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { DRAG_ISSUE, JiraTaskCard } from './JiraTaskCard.tsx';
import { DRAG_TYPE, TaskCard } from './TaskCard.tsx';

interface Props {
  column: BoardColumn;
  tasks: Task[];
  issues: BoardIssue[];
  // keys of the issues being saved in Jira
  saving: string[];
  onDrop: (id: number, column: Column) => void;
  onDropIssue: (key: string, status: string) => void;
  onChangeIssue: (change: JiraChange) => void;
  onOpenIssue: (key: string) => void;
  onSave: (task: Task) => void;
  onRemove: (task: Task) => void;
  children?: ReactNode;
}

export function TaskColumn({ column, tasks, issues, saving, children, ...on }: Props) {
  const t = useT();
  const [over, setOver] = useState(false);
  const name = column.name || t(`tasks.${column.category}`);
  const accept = (e: DragEvent) => {
    const { types } = e.dataTransfer;
    const mine = column.home && types.includes(DRAG_TYPE);
    const jira = column.name !== '' && types.includes(DRAG_ISSUE);
    if (!mine && !jira) return;
    e.preventDefault();
    e.dataTransfer.dropEffect = 'move';
    setOver(true);
  };
  const drop = (e: DragEvent) => {
    e.preventDefault();
    setOver(false);
    const id = Number(e.dataTransfer.getData(DRAG_TYPE));
    const key = e.dataTransfer.getData(DRAG_ISSUE);
    if (id && column.home) on.onDrop(id, column.category);
    if (key && column.name) on.onDropIssue(key, column.name);
  };
  return (
    <section
      className={`task-column ${over ? 'over' : ''}`}
      onDragOver={accept}
      onDragLeave={() => setOver(false)}
      onDrop={drop}
      aria-label={name}
    >
      <header className="task-column-head">
        <b>{name}</b>
        <span className="task-count">{tasks.length + issues.length}</span>
      </header>
      {children}
      <ul className="task-list">
        {tasks.map((task) => (
          <TaskCard key={task.id} task={task} onSave={on.onSave} onRemove={on.onRemove} />
        ))}
        {issues.map((issue) => (
          <JiraTaskCard
            key={issue.key}
            issue={issue}
            saving={saving.includes(issue.key)}
            onChange={on.onChangeIssue}
            onOpen={on.onOpenIssue}
          />
        ))}
      </ul>
    </section>
  );
}
