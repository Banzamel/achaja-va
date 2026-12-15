import { describe, expect, it } from 'vitest';
import { columnId, EVERY_COLUMN, readChoice, shownColumns, toggled } from '../../../src/core/tasks/columns.ts';
import type { BoardColumn } from '../../../src/core/tasks/jira.ts';

const column = (name: string, category: BoardColumn['category'], home = false): BoardColumn => ({
  name,
  category,
  home,
});
const columns = [column('To Do', 'todo', true), column('In Progress', 'doing', true), column('To verify', 'doing')];
const cards: Record<string, number> = { 'In Progress': 2 };
const names = (choice = EVERY_COLUMN) => shownColumns(columns, choice, (x) => cards[x.name] ?? 0).map((x) => x.name);

describe('columns of the board', () => {
  it('shows all until told otherwise', () => {
    expect(names()).toEqual(['To Do', 'In Progress', 'To verify']);
  });

  it('hides the chosen ones, also with cards, and brings them back', () => {
    const hidden = toggled(EVERY_COLUMN, 'in progress', false);
    expect(names(hidden)).toEqual(['To Do', 'To verify']);
    expect(names(toggled(hidden, 'in progress', true))).toEqual(names());
  });

  it('hides the empty ones but the one where tasks are added', () => {
    expect(names({ hidden: [], hideEmpty: true })).toEqual(['To Do', 'In Progress']);
  });

  it('reads a saved choice and survives a broken one', () => {
    const choice = { hidden: ['to verify'], hideEmpty: true };
    expect(readChoice(JSON.stringify(choice))).toEqual(choice);
    for (const broken of [null, '', '{', 'null', '{"hidden": 5}']) expect(readChoice(broken)).toEqual(EVERY_COLUMN);
  });

  it('tells my own columns apart', () => {
    expect(columnId(column('', 'done'))).toBe('own:done');
  });
});
