// The task board's rules, the same as the native store's (tasks/store.rs) so a change shows at
// once, before the saved copy comes back: three columns, progress 0-100 in steps, done is 100%.

export type Column = 'todo' | 'doing' | 'done';

export const COLUMNS: Column[] = ['todo', 'doing', 'done'];

export const FULL = 100;
export const STEP = 10;

export interface Task {
  id: number;
  title: string;
  note: string;
  column: Column;
  progress: number;
  created: number;
  updated: number;
}

// The tasks of each column, the most recently changed first.
export function byColumn(tasks: Task[]): Record<Column, Task[]> {
  const board: Record<Column, Task[]> = { todo: [], doing: [], done: [] };
  const newest = [...tasks].sort((a, b) => b.updated - a.updated);
  for (const task of newest) board[task.column].push(task);
  return board;
}

// Moving a task: into done is 100%, out of done reopens it at 0%.
export function moved(task: Task, column: Column): Task {
  if (column === 'done') return { ...task, column, progress: FULL };
  const progress = task.progress >= FULL ? 0 : task.progress;
  return { ...task, column, progress };
}

// Setting the progress: 100% is done, started work leaves "to do".
export function withProgress(task: Task, percent: number): Task {
  const progress = Math.max(0, Math.min(FULL, Math.round(percent / STEP) * STEP));
  if (progress === FULL) return { ...task, progress, column: 'done' };
  if (task.column === 'done') return { ...task, progress, column: 'doing' };
  if (task.column === 'todo' && progress > 0) return { ...task, progress, column: 'doing' };
  return { ...task, progress };
}

// The column one step left (-1) or right (+1), or null at the edge.
export function neighbour(column: Column, direction: -1 | 1): Column | null {
  return COLUMNS[COLUMNS.indexOf(column) + direction] ?? null;
}

// The whole board's progress: the average of all tasks, for the header.
export function overall(tasks: Task[]): number {
  if (!tasks.length) return 0;
  const sum = tasks.reduce((total, task) => total + task.progress, 0);
  return Math.round(sum / tasks.length);
}
