// The task board while the Tasks view is shown: read every few seconds (the voice session edits
// the same file through `achaja tasks`), changes shown at once and then saved.
import { useState } from 'react';
import type { Task } from '../../../core/tasks/board.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { usePoll } from '../../../shared/hooks/usePoll.ts';

const POLL_MS = 3000;

export interface Board {
  tasks: Task[];
  add: (title: string) => Promise<void>;
  save: (task: Task) => Promise<void>;
  remove: (id: number) => Promise<void>;
}

export function useBoard(onError: (text: string) => void): Board {
  const [tasks, setTasks] = useState<Task[]>([]);
  const reload = () => void commands.tasksList().then(setTasks, () => undefined);
  usePoll(reload, POLL_MS);

  const attempt = async (work: () => Promise<unknown>) => {
    try {
      await work();
    } catch (e) {
      onError(errorMessage(e));
    }
    reload();
  };

  const add = (title: string) => attempt(() => commands.tasksAdd(title));

  const save = (task: Task) => {
    setTasks((list) => list.map((x) => (x.id === task.id ? task : x)));
    return attempt(() => commands.tasksUpdate(task));
  };

  const remove = (id: number) => {
    setTasks((list) => list.filter((x) => x.id !== id));
    return attempt(() => commands.tasksRemove(id));
  };

  return { tasks, add, save, remove };
}
