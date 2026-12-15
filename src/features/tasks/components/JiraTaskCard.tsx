// One Jira issue on the board: its key (a link to Jira), what it has to do with me, the title, the
// people on it, the due date, its Confluence pages and what Achaja knows about it. Dragged to another column it changes its
// status in Jira; ✎ opens the form with its title, due date and a new comment.
import { useState } from 'react';
import type { BoardIssue, JiraChange } from '../../../core/tasks/jira.ts';
import { commands } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { JiraEdit } from './JiraEdit.tsx';
import { JiraKnown } from './JiraKnown.tsx';

export const DRAG_ISSUE = 'text/x-achaja-jira';

interface Props {
  issue: BoardIssue;
  // a change of it is on its way to Jira: no other one until it is there
  saving: boolean;
  onChange: (change: JiraChange) => void;
  // all that is known about the issue
  onOpen: (key: string) => void;
}

function Relation({ issue }: { issue: BoardIssue }) {
  const t = useT();
  const who = issue.mention_by ? t('tasks.mention_by', { name: issue.mention_by }) : undefined;
  return (
    <span className={`task-relation ${issue.relation}`} title={who}>
      {t(`tasks.rel_${issue.relation}`)}
    </span>
  );
}

function People({ issue }: { issue: BoardIssue }) {
  const t = useT();
  return (
    <p className="task-people">
      <span title={t('tasks.assignee')}>👤 {issue.assignee || t('tasks.unassigned')}</span>
      {issue.reporter && issue.reporter !== issue.assignee ? (
        <span>{t('tasks.reporter', { name: issue.reporter })}</span>
      ) : null}
    </p>
  );
}

function Head({ issue, saving, onEdit }: { issue: BoardIssue; saving: boolean; onEdit: () => void }) {
  const t = useT();
  return (
    <div className="task-head">
      <button
        type="button"
        className="task-link task-key"
        disabled={!issue.url}
        title={t('det.open_jira')}
        onClick={() => void commands.openUrl(issue.url)}
      >
        {issue.key} ↗
      </button>
      <span className="task-head-end">
        {saving ? <small className="muted">{t('tasks.saving')}</small> : <Relation issue={issue} />}
        <button
          type="button"
          className="task-icon"
          disabled={saving || !issue.url}
          title={t('tasks.edit')}
          onClick={onEdit}
        >
          ✎
        </button>
      </span>
    </div>
  );
}

function Details({ issue, onOpen }: { issue: BoardIssue; onOpen: () => void }) {
  const t = useT();
  const details = [issue.priority, issue.due ? t('tasks.due', { day: issue.due }) : ''].filter(Boolean).join(' · ');
  return (
    <>
      <span className="task-title">{issue.title}</span>
      <People issue={issue} />
      {details ? <p className="task-note">{details}</p> : null}
      {issue.pages.map((page) => (
        <button
          key={page.url}
          type="button"
          className="task-link ellipsis"
          title={`Confluence: ${page.title}`}
          onClick={() => void commands.openUrl(page.url)}
        >
          📄 {page.title || 'Confluence'}
        </button>
      ))}
      <JiraKnown known={issue.known} onOpen={onOpen} />
    </>
  );
}

export function JiraTaskCard({ issue, saving, onChange, onOpen }: Props) {
  const [editing, setEditing] = useState(false);
  return (
    <li
      className={`task-card jira ${issue.category} ${issue.relation} ${saving ? 'saving' : ''}`}
      draggable={Boolean(issue.url) && !saving && !editing}
      onDragStart={(e) => {
        e.dataTransfer.setData(DRAG_ISSUE, issue.key);
        e.dataTransfer.effectAllowed = 'move';
      }}
    >
      <Head issue={issue} saving={saving} onEdit={() => setEditing(!editing)} />
      {editing ? (
        <JiraEdit issue={issue} onSave={onChange} onClose={() => setEditing(false)} />
      ) : (
        <Details issue={issue} onOpen={() => onOpen(issue.key)} />
      )}
    </li>
  );
}
