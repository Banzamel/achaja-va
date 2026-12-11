// A Jira issue's form on its card: the title, the due date and a new comment. "Save in Jira" sends
// only what was changed; Esc or "Cancel" closes it.
import { useState, type KeyboardEvent } from 'react';
import type { BoardIssue, JiraChange } from '../../../core/tasks/jira.ts';
import { useT } from '../../../shared/i18n/useT.ts';

const COMMENT_ROWS = 3;

interface Props {
  issue: BoardIssue;
  onSave: (change: JiraChange) => void;
  onClose: () => void;
}

export function JiraEdit({ issue, onSave, onClose }: Props) {
  const t = useT();
  const [title, setTitle] = useState(issue.title);
  const [due, setDue] = useState(issue.due);
  const [comment, setComment] = useState('');

  const change: JiraChange = { key: issue.key };
  if (title.trim() && title.trim() !== issue.title) change.title = title.trim();
  if (due !== issue.due) change.due = due;
  if (comment.trim()) change.comment = comment.trim();
  const changed = Object.keys(change).length > 1;

  const save = () => {
    onSave(change);
    onClose();
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.key !== 'Escape') return;
    // Esc here closes only the form, not the whole section
    e.stopPropagation();
    onClose();
  };

  return (
    <div className="task-form" onKeyDown={onKey}>
      <input value={title} aria-label={t('tasks.edit_title')} autoFocus onChange={(e) => setTitle(e.target.value)} />
      <input type="date" value={due} aria-label={t('tasks.edit_due')} onChange={(e) => setDue(e.target.value)} />
      <textarea
        rows={COMMENT_ROWS}
        value={comment}
        placeholder={t('tasks.edit_comment')}
        aria-label={t('tasks.edit_comment')}
        onChange={(e) => setComment(e.target.value)}
      />
      <div className="task-moves">
        <button type="button" className="task-icon" onClick={onClose}>
          {t('tasks.edit_cancel')}
        </button>
        <button type="button" className="tasks-chip on" disabled={!changed} onClick={save}>
          {t('tasks.edit_save')}
        </button>
      </div>
    </div>
  );
}
