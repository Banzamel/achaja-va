import { describe, expect, it } from 'vitest';
import { byColumn, moved, neighbour, overall, withProgress, type Task } from '../../../src/core/tasks/board.ts';

function task(id: number, column: Task['column'], progress: number, updated = id): Task {
  return { id, title: `T${id}`, note: '', column, progress, created: 0, updated };
}

describe('task board', () => {
  it('groups by column, newest change first', () => {
    const board = byColumn([task(1, 'todo', 0, 5), task(2, 'todo', 0, 9), task(3, 'done', 100)]);
    expect(board.todo.map((x) => x.id)).toEqual([2, 1]);
    expect(board.doing).toEqual([]);
    expect(board.done.map((x) => x.id)).toEqual([3]);
  });

  it('keeps the column and the progress in step', () => {
    expect(moved(task(1, 'doing', 40), 'done').progress).toBe(100);
    expect(moved(task(1, 'done', 100), 'doing').progress).toBe(0);
    expect(moved(task(1, 'doing', 40), 'todo')).toMatchObject({ column: 'todo', progress: 40 });
    expect(withProgress(task(1, 'todo', 0), 30).column).toBe('doing');
    expect(withProgress(task(1, 'doing', 90), 100).column).toBe('done');
    expect(withProgress(task(1, 'done', 100), 70).column).toBe('doing');
    expect(withProgress(task(1, 'doing', 0), 43).progress).toBe(40);
  });

  it('finds the neighbouring column and the overall progress', () => {
    expect(neighbour('todo', -1)).toBeNull();
    expect(neighbour('todo', 1)).toBe('doing');
    expect(neighbour('done', 1)).toBeNull();
    expect(overall([])).toBe(0);
    expect(overall([task(1, 'done', 100), task(2, 'doing', 50)])).toBe(75);
  });
});
