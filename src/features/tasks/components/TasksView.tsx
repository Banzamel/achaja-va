// The Tasks section: my Jira issues in a column per status (finished ones last) together with my own
// tasks, filtered by what they have to do with me; how many are in progress and done on top.
// Achaja can change my own tasks by voice too ("add a task", "I finished the report").
import { useState } from 'react';
import { byColumn, counts, moved, type Column, type Task } from '../../../core/tasks/board.ts';
import { shownColumns } from '../../../core/tasks/columns.ts';
import {
  boardColumns,
  columnIssues,
  filterCounts,
  type BoardColumn,
  type BoardFilter,
} from '../../../core/tasks/jira.ts';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';
import { useBoard } from '../hooks/useBoard.ts';
import { useColumnChoice } from '../hooks/useColumnChoice.ts';
import { useJiraBoard } from '../hooks/useJiraBoard.ts';
import { ColumnPicker } from './ColumnPicker.tsx';
import { IssueDossier } from './IssueDossier.tsx';
import { JiraProgress } from './JiraProgress.tsx';
import { JiraSync } from './JiraSync.tsx';
import { NewTask } from './NewTask.tsx';
import { TaskColumn } from './TaskColumn.tsx';
import { TasksFilter } from './TasksFilter.tsx';
import { TasksSummary } from './TasksSummary.tsx';

export function TasksView({ onNote }: { onNote: (text: string) => void }) {
  const t = useT();
  const modal = useService(ModalService);
  const board = useBoard((error) => onNote(t('tasks.error', { error })));
  const { jira, saving, sync, change } = useJiraBoard((key, error) => {
    void modal.alert(t('tasks.jira_error', { key, error }), t('btn.close'));
  });
  const [filter, setFilter] = useState<BoardFilter>('all');
  const [opened, setOpened] = useState('');
  const [choice, setChoice] = useColumnChoice();
  const own = byColumn(board.tasks);
  const ownShown = filter === 'all' || filter === 'own';
  const everything = [...board.tasks, ...jira.issues.map((issue) => ({ column: issue.category }))];

  const columns = boardColumns(jira.statuses);
  const count = (column: BoardColumn) =>
    columnIssues(jira.issues, column, 'all').length + (column.home ? own[column.category].length : 0);
  const shown = shownColumns(columns, choice, count);

  const drop = (id: number, column: Column) => {
    const task = board.tasks.find((x) => x.id === id);
    if (task && task.column !== column) void board.save(moved(task, column));
  };

  // a status is seen by the whole team, so a card dropped by accident must not change it
  const dropIssue = async (key: string, status: string) => {
    const issue = jira.issues.find((x) => x.key === key);
    if (!issue || issue.status.toLowerCase() === status.toLowerCase()) return;
    if (await modal.confirm(t('tasks.move_ask', { key, status }), t('btn.yes'), t('btn.no')))
      void change({ key, status });
  };

  const remove = async (task: Task) => {
    if (await modal.confirm(t('tasks.remove_ask', { name: task.title }), t('btn.yes'), t('btn.no')))
      void board.remove(task.id);
  };

  return (
    <div className="tab-page tasks-page">
      <TasksSummary counts={counts(everything)} />
      <div className="tasks-tools">
        <TasksFilter value={filter} counts={filterCounts(jira.issues, board.tasks.length)} onChange={setFilter} />
        <div className="tasks-sync">
          <ColumnPicker columns={columns} shown={shown.length} count={count} choice={choice} onChange={setChoice} />
          <JiraSync jira={jira} onSync={sync} />
        </div>
      </div>
      <JiraProgress progress={jira.progress} />
      <div className="tasks-board">
        {shown.map((column) => (
          <TaskColumn
            key={`${column.category} ${column.name}`}
            column={column}
            tasks={column.home && ownShown ? own[column.category] : []}
            issues={columnIssues(jira.issues, column, filter)}
            saving={saving}
            onDrop={drop}
            onDropIssue={(key, status) => void dropIssue(key, status)}
            onChangeIssue={(wanted) => void change(wanted)}
            onOpenIssue={setOpened}
            onSave={(task) => void board.save(task)}
            onRemove={(task) => void remove(task)}
          >
            {column.home && column.category === 'todo' ? <NewTask onAdd={(title) => void board.add(title)} /> : null}
          </TaskColumn>
        ))}
      </div>
      {opened ? <IssueDossier key={opened} issueKey={opened} onClose={() => setOpened('')} /> : null}
    </div>
  );
}
