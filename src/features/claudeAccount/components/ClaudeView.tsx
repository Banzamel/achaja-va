// The Claude tab: the signed-in account and plan, usage bars, then either every Claude Code session
// on this PC by project with tidying (Delete, also several; Clean older than 30 days; open the
// folder) or the token statistics.
import { useState } from 'react';
import { human } from '../../../core/claude/format.ts';
import { commands } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { usePoll } from '../../../shared/hooks/usePoll.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { ModalService } from '../../../shared/ui/modal/ModalService.ts';
import { ClaudeService, type ClaudeState } from '../ClaudeService.ts';
import { AccountCard } from './AccountCard.tsx';
import { SessionTree } from './SessionTree.tsx';
import { StatsPanel } from './StatsPanel.tsx';

const CLEAN_DAYS = 30;
const POLL_MS = 5000;
// The account and usage are refreshed once a minute while the tab is shown.
const REFRESH_MS = 60_000;
const TITLE_MAX = 80;

export function ClaudeView({ onNote }: { onNote: (text: string) => void }) {
  const t = useT();
  const service = useService(ClaudeService);
  const modal = useService(ModalService);
  const claude = useStore(service.store);
  const [view, setView] = useState<'sessions' | 'stats'>('sessions');

  usePoll(() => {
    const state = service.store.get();
    if (Date.now() - state.loadedAt > REFRESH_MS) void service.refresh(state.projects.length > 0);
  }, POLL_MS);

  const { projects, sessions } = service.targets();
  const count = projects.length + sessions.length;

  const ask = (): string => {
    if (count > 1) return t('claude.del_many', { sessions: sessions.length, projects: projects.length });
    if (projects.length) {
      const path = claude.projects.find((project) => project.id === projects[0])?.path ?? projects[0];
      return t('claude.del_project', { path });
    }
    const [project, id] = sessions[0];
    const title = claude.sessions[project]?.find((x) => x.id === id)?.title ?? id;
    return t('claude.del_session', { title: title.slice(0, TITLE_MAX) });
  };

  const remove = async () => {
    if (!(await modal.confirm(ask(), t('btn.yes'), t('btn.no')))) return;
    const result = await service.remove();
    result.errors.forEach(onNote);
    onNote(t('note.freed', { size: human(result.freed) }));
    if (result.kept) onNote(t('note.kept', { count: result.kept }));
  };

  const clean = async () => {
    const [sessionCount, fileCount, bytes] = await commands.claudeCleanPreview(CLEAN_DAYS);
    if (!sessionCount && !fileCount) {
      onNote(t('note.clean_none', { days: CLEAN_DAYS }));
      return;
    }
    const question = t('claude.clean_ask', {
      sessions: sessionCount,
      days: CLEAN_DAYS,
      files: fileCount,
      size: human(bytes),
    });
    if (!(await modal.confirm(question, t('btn.yes'), t('btn.no')))) return;
    onNote(t('note.freed', { size: human(await commands.claudeClean(CLEAN_DAYS)) }));
    void service.refresh();
  };

  return (
    <div className="tab-page">
      <AccountCard claude={claude} onRefresh={() => void service.refresh()} />
      <div className="card grow-card column">
        <div className="card-head">
          <Button variant="chip" selected={view === 'sessions'} onClick={() => setView('sessions')}>
            {t('claude.view_sessions')}
          </Button>
          <Button variant="chip" selected={view === 'stats'} onClick={() => setView('stats')}>
            {t('claude.view_stats')}
          </Button>
        </div>
        {view === 'stats' ? <StatsPanel stats={claude.stats} /> : <SessionsPart claude={claude} />}
      </div>
      {view === 'sessions' ? (
        <div className="key-row">
          <Button variant="key" disabled={!count} onClick={() => void remove()}>
            {t('btn.delete')}
            {count > 1 ? ` (${count})` : ''}
          </Button>
          <Button variant="key" onClick={() => void clean()}>
            {t('claude.clean', { days: CLEAN_DAYS })}
          </Button>
          <span className="grow" />
          <Button variant="key" onClick={() => void commands.claudeOpenDir(projects[0] ?? null)}>
            {t('btn.folder')}
          </Button>
        </div>
      ) : null}
    </div>
  );
}

function SessionsPart({ claude }: { claude: ClaudeState }) {
  const t = useT();
  const sessionsSize = claude.projects.reduce((sum, project) => sum + project.size, 0);
  const summary = claude.total
    ? t('claude.total', { total: human(claude.total), sessions: human(sessionsSize) })
    : t('claude.loading');
  return (
    <>
      <div className="card-title">{t('claude.sessions')}</div>
      <div className="muted small">{summary}</div>
      <SessionTree />
    </>
  );
}
