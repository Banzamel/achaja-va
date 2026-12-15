// Which columns of the board are shown: the user unticks single ones and may hide all the empty ones.
// Kept as JSON; a status that is new in Jira is shown until it is unticked.
import type { BoardColumn } from './jira.ts';

export interface ColumnChoice {
  // ids (columnId) of the columns the user does not want
  hidden: string[];
  hideEmpty: boolean;
}

export const EVERY_COLUMN: ColumnChoice = { hidden: [], hideEmpty: false };

// A status keeps its choice when Jira spells it with other letters or moves it to another category.
export function columnId({ name, category }: BoardColumn): string {
  return name ? name.toLowerCase() : `own:${category}`;
}

// The saved choice; a missing or broken one shows everything.
export function readChoice(saved: string | null): ColumnChoice {
  try {
    const { hidden, hideEmpty } = JSON.parse(saved ?? '') as Partial<ColumnChoice>;
    const ids = Array.isArray(hidden) ? hidden.filter((id) => typeof id === 'string') : [];
    return { hidden: ids, hideEmpty: hideEmpty === true };
  } catch {
    return EVERY_COLUMN;
  }
}

export function toggled(choice: ColumnChoice, id: string, shown: boolean): ColumnChoice {
  const others = choice.hidden.filter((x) => x !== id);
  return { ...choice, hidden: shown ? others : [...others, id] };
}

// `count`: the cards of a column whatever the filter, so that columns do not jump with it.
export function shownColumns(
  columns: BoardColumn[],
  choice: ColumnChoice,
  count: (column: BoardColumn) => number,
): BoardColumn[] {
  return columns.filter((column) => {
    if (choice.hidden.includes(columnId(column))) return false;
    // new tasks are added in this one, so it stays also when it is empty
    const addsTasks = column.home && column.category === 'todo';
    return !choice.hideEmpty || addsTasks || count(column) > 0;
  });
}
