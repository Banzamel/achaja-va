import { describe, expect, it } from 'vitest';
import {
  boardColumns,
  changed,
  columnIssues,
  filterCounts,
  type BoardIssue,
  type JiraBoard,
} from '../../../src/core/tasks/jira.ts';

function issue(key: string, status: string, relation: BoardIssue['relation'], due = ''): BoardIssue {
  return {
    key,
    title: key,
    status,
    category: 'doing',
    relation,
    assignee: '',
    reporter: '',
    priority: '',
    due,
    pages: [],
    url: '',
    mention_by: '',
    known: null,
  };
}

describe('Jira board', () => {
  it('has a column per status, the finished ones last', () => {
    const columns = boardColumns([
      { name: 'Cancelled', category: 'done' },
      { name: 'Done', category: 'done' },
      { name: 'Code review', category: 'doing' },
      { name: 'In Progress', category: 'doing' },
      { name: 'To Do', category: 'todo' },
      { name: 'Backlog', category: 'todo' },
    ]);
    expect(columns.map((x) => x.name)).toEqual(['Backlog', 'To Do', 'In Progress', 'Code review', 'Done', 'Cancelled']);
    expect(columns.filter((x) => x.home).map((x) => x.name)).toEqual(['To Do', 'In Progress', 'Done']);
  });

  it('shows a change while it is being saved', () => {
    const board: JiraBoard = {
      state: 'ok',
      synced: 1,
      syncing: false,
      progress: null,
      failed: false,
      statuses: [{ name: 'Done', category: 'done' }],
      issues: [issue('A-1', 'Review', 'assigned', '2026-12-12'), issue('A-2', 'Review', 'assigned')],
    };
    const [first, second] = changed(board, [{ key: 'A-1', status: 'Done', due: '' }]).issues;
    expect(first).toMatchObject({ status: 'Done', category: 'done', due: '', title: 'A-1' });
    expect(second).toBe(board.issues[1]);
  });

  it('keeps the three own columns without Jira', () => {
    expect(boardColumns([]).map((x) => x.category)).toEqual(['todo', 'doing', 'done']);
    expect(boardColumns([]).every((x) => x.home)).toBe(true);
  });

  it('shows mine first, then by the due date, and filters', () => {
    const column = { name: 'In Progress', category: 'doing', home: true } as const;
    const issues = [
      issue('A-1', 'in progress', 'involved'),
      issue('A-2', 'In Progress', 'assigned'),
      issue('A-3', 'In Progress', 'assigned', '2026-12-12'),
      issue('A-4', 'Review', 'assigned'),
    ];
    expect(columnIssues(issues, column, 'all').map((x) => x.key)).toEqual(['A-3', 'A-2', 'A-1']);
    expect(columnIssues(issues, column, 'involved').map((x) => x.key)).toEqual(['A-1']);
    expect(columnIssues(issues, column, 'own')).toEqual([]);
    expect(filterCounts(issues, 2)).toEqual({ all: 6, assigned: 3, mentioned: 0, involved: 1, own: 2 });
  });
});
