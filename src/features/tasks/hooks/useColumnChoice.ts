// The choice of the board's columns, remembered in the window's own profile (data\webview).
import { useState } from 'react';
import { readChoice, type ColumnChoice } from '../../../core/tasks/columns.ts';

const STORAGE_KEY = 'tasks.columns';

export function useColumnChoice(): [ColumnChoice, (choice: ColumnChoice) => void] {
  const [choice, setChoice] = useState(() => readChoice(localStorage.getItem(STORAGE_KEY)));
  const save = (next: ColumnChoice) => {
    setChoice(next);
    localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
  };
  return [choice, save];
}
