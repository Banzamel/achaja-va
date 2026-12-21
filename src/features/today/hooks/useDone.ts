// What the user ticked off on the Start screen's list, remembered in the window's own storage
// (the WebView profile lives in data\, like everything else of Achaja).
import { useCallback, useState } from 'react';

const KEY = 'achaja.queue.done';
// Old ids are of messages long gone; a short memory is enough.
const KEPT = 300;

function read(): string[] {
  try {
    const list: unknown = JSON.parse(window.localStorage.getItem(KEY) ?? '[]');
    return Array.isArray(list) ? list.filter((id): id is string => typeof id === 'string') : [];
  } catch {
    return [];
  }
}

export function useDone() {
  const [done, setDone] = useState<string[]>(read);

  const markDone = useCallback((id: string) => {
    setDone((old) => {
      const next = [id, ...old.filter((known) => known !== id)].slice(0, KEPT);
      try {
        window.localStorage.setItem(KEY, JSON.stringify(next));
      } catch {
        // storage full or off: the tick holds until the window restarts
      }
      return next;
    });
  }, []);

  return { done: new Set(done), markDone };
}
