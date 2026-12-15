// The Jira issues on the board while the Tasks view is shown: the native side reads Jira in the
// background, here only its saved copy is re-read every few seconds. A change of an issue shows at
// once, while it is being saved in Jira (half a minute or so), and goes back when Jira refuses it.
import { useState } from 'react';
import { changed, type JiraBoard, type JiraChange } from '../../../core/tasks/jira.ts';
import { commands, errorMessage } from '../../../platform/index.ts';
import { usePoll } from '../../../shared/hooks/usePoll.ts';

const POLL_MS = 5000;
const EMPTY: JiraBoard = {
  state: 'ok',
  synced: 0,
  syncing: false,
  progress: null,
  failed: false,
  statuses: [],
  issues: [],
};

export function useJiraBoard(onError: (key: string, error: string) => void) {
  const [saved, setSaved] = useState<JiraBoard>(EMPTY);
  const [saving, setSaving] = useState<JiraChange[]>([]);
  const reload = () => commands.jiraBoard().then(setSaved, () => undefined);
  usePoll(() => void reload(), POLL_MS);

  const sync = () => {
    setSaved((board) => ({ ...board, syncing: true }));
    void commands.jiraBoardRefresh().then(reload, reload);
  };

  const change = async (wanted: JiraChange) => {
    setSaving((list) => [...list, wanted]);
    try {
      await commands.jiraChange(wanted);
    } catch (e) {
      onError(wanted.key, errorMessage(e));
    }
    await reload();
    setSaving((list) => list.filter((x) => x !== wanted));
  };

  return { jira: changed(saved, saving), saving: saving.map((x) => x.key), sync, change };
}
