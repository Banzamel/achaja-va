// Jira on the task board: one column per Jira status (to do first, finished ones always last), my own
// tasks in the column that fits each state, and the filter by what an issue has to do with me.
import { COLUMNS, type Column } from './board.ts';
import type { Known, SyncProgress } from './dossier.ts';

export type Relation = 'assigned' | 'mentioned' | 'involved';
export type BoardFilter = 'all' | Relation | 'own';

export const FILTERS: BoardFilter[] = ['all', 'assigned', 'mentioned', 'involved', 'own'];
const RELATIONS: Relation[] = ['assigned', 'mentioned', 'involved'];

export interface JiraStatus {
  name: string;
  category: Column;
}

export interface BoardIssue {
  key: string;
  title: string;
  status: string;
  category: Column;
  relation: Relation;
  assignee: string;
  reporter: string;
  priority: string;
  // YYYY-MM-DD, or empty
  due: string;
  // Confluence pages connected with the issue
  pages: { title: string; url: string }[];
  // the issue in the browser (empty while the site is not known)
  url: string;
  mention_by: string;
  // null: nothing about it in the knowledge base yet
  known: Known | null;
}

export interface JiraBoard {
  state: 'off' | 'disconnected' | 'ok';
  synced: number;
  syncing: boolean;
  // the step being read now, also one the background started (null: nothing is)
  progress: SyncProgress | null;
  failed: boolean;
  statuses: JiraStatus[];
  issues: BoardIssue[];
}

// What to change in an issue; what is left out stays.
export interface JiraChange {
  key: string;
  status?: string;
  title?: string;
  // YYYY-MM-DD, or empty to clear it
  due?: string;
  comment?: string;
}

// One column: a Jira status, or (without a name) my own tasks of a state Jira has no status for.
export interface BoardColumn {
  name: string;
  category: Column;
  // my own tasks of this state are in this column
  home: boolean;
}

// Jira does not tell the order of the statuses, so their names do: words of the early and the late
// ones within a category (English and Polish); the others stay between them.
const EARLY: Record<Column, RegExp> = {
  todo: /backlog|rejestr|pomys/i,
  doing: /progress|toku|trakcie|develop/i,
  done: /^(done|gotowe|zrobione|zako)/i,
};
const LATE: Record<Column, RegExp[]> = {
  todo: [/to do|todo|do zrobienia|select|wybran|ready/i],
  doing: [/review|przegl/i, /test|qa/i, /ready|deploy|release|wdro/i, /block|hold|wait|wstrzym|czeka/i],
  done: [/cancel|reject|won|anulow|odrzuc/i],
};

function rank({ name, category }: JiraStatus): number {
  // a late word decides first: "Ready for development" is not being developed yet
  const late = LATE[category].findIndex((pattern) => pattern.test(name));
  if (late >= 0) return 2 + late;
  return EARLY[category].test(name) ? 0 : 1;
}

export function boardColumns(statuses: JiraStatus[]): BoardColumn[] {
  return COLUMNS.flatMap((category) => {
    const own = statuses.filter((status) => status.category === category);
    if (!own.length) return [{ name: '', category, home: true }];
    own.sort((a, b) => rank(a) - rank(b) || a.name.localeCompare(b.name));
    // to do: the column next to the work (not the backlog); otherwise the first one
    const home = category === 'todo' ? own.length - 1 : 0;
    return own.map(({ name }, i) => ({ name, category, home: i === home }));
  });
}

// A column's issues the filter lets through: mine first, then by the nearest due date.
export function columnIssues(issues: BoardIssue[], column: BoardColumn, filter: BoardFilter): BoardIssue[] {
  const name = column.name.toLowerCase();
  const noDue = '9999';
  return issues
    .filter((issue) => issue.status.toLowerCase() === name)
    .filter((issue) => filter === 'all' || issue.relation === filter)
    .sort(
      (a, b) =>
        RELATIONS.indexOf(a.relation) - RELATIONS.indexOf(b.relation) ||
        (a.due || noDue).localeCompare(b.due || noDue) ||
        a.key.localeCompare(b.key),
    );
}

// The board with changes still on their way to Jira.
export function changed(board: JiraBoard, changes: JiraChange[]): JiraBoard {
  if (!changes.length) return board;
  const issues = board.issues.map((issue) => {
    const change = changes.find((x) => x.key === issue.key);
    if (!change) return issue;
    const status = change.status ?? issue.status;
    const category = board.statuses.find((x) => x.name === status)?.category ?? issue.category;
    return { ...issue, status, category, title: change.title ?? issue.title, due: change.due ?? issue.due };
  });
  return { ...board, issues };
}

// How many cards each filter shows.
export function filterCounts(issues: BoardIssue[], ownTasks: number): Record<BoardFilter, number> {
  const of = (relation: Relation) => issues.filter((issue) => issue.relation === relation).length;
  return {
    all: issues.length + ownTasks,
    assigned: of('assigned'),
    mentioned: of('mentioned'),
    involved: of('involved'),
    own: ownTasks,
  };
}
