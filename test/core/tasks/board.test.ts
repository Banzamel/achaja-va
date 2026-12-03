import { describe, expect, it } from 'vitest';
import { byColumn, counts, moved, neighbour, share, type Task } from '../../../src/core/tasks/board.ts';

function task(id: number, column: Task['column'], updated = id): Task {
  return { id, title: `T${id}`, note: '', column, created: 0, updated };
}

describe('task board', () => {
  it('groups by column, newest change first', () => {
    const board = byColumn([task(1, 'todo', 5), task(2, 'todo', 9), task(3, 'done')]);
    expect(board.todo.map((x) => x.id)).toEqual([2, 1]);
    expect(board.doing).toEqual([]);
    expect(board.done.map((x) => x.id)).toEqual([3]);
    expect(moved(task(1, 'todo'), 'done').column).toBe('done');
  });

  it('counts the tasks in progress and done', () => {
    expect(counts([task(1, 'todo'), task(2, 'doing'), task(3, 'done'), task(4, 'done')])).toEqual({
      total: 4,
      doing: 1,
      done: 2,
    });
    expect(share(1, 4)).toBe(25);
    expect(share(0, 0)).toBe(0);
  });

  it('finds the neighbouring column', () => {
    expect(neighbour('todo', -1)).toBeNull();
    expect(neighbour('todo', 1)).toBe('doing');
    expect(neighbour('done', 1)).toBeNull();
  });
});
