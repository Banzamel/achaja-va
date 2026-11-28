// Projects with Claude sessions (size, last work); opening one lists its sessions with their
// title and flags (active, Achaja's current, an agent's). Ctrl+click selects several.
import type { ReactNode } from 'react';
import { baseName, human, shortDate } from '../../../core/claude/format.ts';
import type { Session } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { ClaudeService } from '../ClaudeService.ts';

const ROW_PADDING_PX = 8;
const INDENT_PX = 18;
const TITLE_MAX = 70;

export function SessionTree() {
  const t = useT();
  const service = useService(ClaudeService);
  const claude = useStore(service.store);

  const row = (key: string, label: string, size: number, when: number, depth: number, project?: string): ReactNode => (
    <div
      key={key}
      className={`tree-row ${claude.selected.includes(key) ? 'selected' : ''}`}
      style={{ paddingLeft: ROW_PADDING_PX + depth * INDENT_PX }}
      onClick={(e) => service.select(key, e.ctrlKey || e.metaKey)}
      onDoubleClick={project ? () => void service.toggle(project) : undefined}
    >
      {project ? (
        <button
          type="button"
          className="tree-toggle"
          onClick={(e) => {
            e.stopPropagation();
            void service.toggle(project);
          }}
        >
          {claude.open.includes(project) ? '▾' : '▸'}
        </button>
      ) : null}
      <span className="grow ellipsis">{label}</span>
      <span className="tree-size">{human(size)}</span>
      <span className="tree-date">{shortDate(when)}</span>
    </div>
  );

  // "● title  [current, agent X]": the dot marks a session in use right now.
  const sessionLabel = (session: Session): string => {
    let state = '';
    if (session.current) state = t('claude.current');
    else if (session.active) state = t('claude.active');
    const agent = session.agent ? t('claude.agent', { name: session.agent }) : '';
    const flags = [state, agent].filter(Boolean);
    const dot = session.active || session.current ? '● ' : '';
    const flagsText = flags.length ? `  [${flags.join(', ')}]` : '';
    return `${dot}${session.title.slice(0, TITLE_MAX)}${flagsText}`;
  };

  const rows: ReactNode[] = [];
  for (const project of claude.projects) {
    const label = `${baseName(project.path)}  (${project.sessions})`;
    rows.push(row(`p:${project.id}`, label, project.size, project.last, 0, project.id));
    if (!claude.open.includes(project.id)) continue;
    const list = claude.sessions[project.id];
    if (!list)
      rows.push(
        <div key={`w:${project.id}`} className="tree-row muted" style={{ paddingLeft: ROW_PADDING_PX + INDENT_PX }}>
          {t('claude.loading')}
        </div>,
      );
    for (const session of list ?? []) {
      rows.push(row(`s:${project.id}:${session.id}`, sessionLabel(session), session.size, session.mtime, 1));
    }
  }

  return (
    <div className="tree">
      <div className="tree-row head">
        <span className="grow">{t('claude.col_name')}</span>
        <span className="tree-size">{t('claude.col_size')}</span>
        <span className="tree-date">{t('claude.col_date')}</span>
      </div>
      {rows}
    </div>
  );
}
