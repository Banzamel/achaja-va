// The task board's rules, the same as the native store's (tasks/store.rs) so a change shows at
// once, before the saved copy comes back: three columns, and the column is the task's state.

export type Column = 'todo' | 'doing' | 'done';

export const COLUMNS: Column[] = ['todo', 'doing', 'done'];

export interface Task {
  id: number;
  title: string;
  note: string;
  column: Column;
  created: number;
  updated: number;
}

// How many tasks there are, and how many of them are in progress and done (the bar on top).
export interface Counts {
  total: number;
  doing: number;
  done: number;
}

// The tasks of each column, the most recently changed first.
export function byColumn(tasks: Task[]): Record<Column, Task[]> {
  const board: Record<Column, Task[]> = { todo: [], doing: [], done: [] };
  const newest = [...tasks].sort((a, b) => b.updated - a.updated);
  for (const task of newest) board[task.column].push(task);
  return board;
}

export function moved(task: Task, column: Column): Task {
  return { ...task, column };
}

// The column one step left (-1) or right (+1), or null at the edge.
export function neighbour(column: Column, direction: -1 | 1): Column | null {
  return COLUMNS[COLUMNS.indexOf(column) + direction] ?? null;
}

export function counts(tasks: Pick<Task, 'column'>[]): Counts {
  const doing = tasks.filter((task) => task.column === 'doing').length;
  const done = tasks.filter((task) => task.column === 'done').length;
  return { total: tasks.length, doing, done };
}

// A part of all tasks in percent (0 without tasks), for the width of a piece of the bar.
export function share(part: number, total: number): number {
  return total ? Math.round((part / total) * 100) : 0;
}
