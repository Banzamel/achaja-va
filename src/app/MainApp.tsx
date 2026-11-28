// Achaja's one window, full screen by default, over the background (Backdrop): the top bar
// (brand, connectors, clock, Settings), the views on the left, the stage in the middle (the only
// place with Achaja's state) and the Today cards on the right. Every other section - Settings too -
// slides in from the right over the stage. The shared title bar shows only in a normal window.
import { useCallback, type ReactNode } from 'react';
import { AgentsView } from '../features/agents/index.ts';
import { AssistantService, useQuitRequests, type TabKey } from '../features/assistant/index.ts';
import { ClaudeView } from '../features/claudeAccount/index.ts';
import { LogView } from '../features/log/index.ts';
import { Backdrop, LookService } from '../features/look/index.ts';
import { PlanView } from '../features/plan/index.ts';
import { SettingsView } from '../features/settings/index.ts';
import { StageView } from '../features/stage/index.ts';
import { TerminalView } from '../features/terminal/index.ts';
import { TodayPanel } from '../features/today/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { ModalHost } from '../shared/ui/modal/ModalHost.tsx';
import { AppTitleBar } from './AppTitleBar.tsx';
import { SectionDrawer } from './SectionDrawer.tsx';
import { Sidebar } from './Sidebar.tsx';
import { TopBar } from './TopBar.tsx';

export function MainApp() {
  const t = useT();
  const svc = useService(AssistantService);
  const s = useStore(svc.store);
  const { fullscreen } = useStore(useService(LookService).store);
  useQuitRequests();
  const note = (text: string) => svc.note(text);
  const closeSettings = (saved: boolean) => {
    svc.setTab('chat');
    if (!saved && s.info?.first_run) note(t('note.setup_needed'));
    if (saved && s.info) svc.store.set({ info: { ...s.info, first_run: false } });
  };
  const back = useCallback(() => svc.setTab('chat'), [svc]);
  const views: Record<Exclude<TabKey, 'chat'>, () => ReactNode> = {
    term: () => <TerminalView screen={s.tick?.screen ?? null} dialog={s.key === 'dialog' || s.key === 'wait'} />,
    agents: () => <AgentsView onNote={note} />,
    plan: () => <PlanView onNote={note} />,
    claude: () => <ClaudeView onNote={note} />,
    log: () => <LogView lines={s.logs} />,
    settings: () => <SettingsView onClose={closeSettings} />,
  };
  const section = s.tab === 'chat' ? null : s.tab;
  return (
    <div className="window">
      <Backdrop />
      {fullscreen ? null : <AppTitleBar name={t('app.name')} />}
      <TopBar />
      <div className="shell">
        <Sidebar tab={s.tab} onTab={(tab) => svc.setTab(tab === s.tab ? 'chat' : tab)} />
        <main className="shell-main stage-main">
          <StageView />
          <SectionDrawer title={section ? t(section === 'settings' ? 'set.title' : `tab.${section}`) : null} wide={section === 'settings' || section === 'claude'} onClose={section === 'settings' ? () => closeSettings(false) : back}>
            {section ? views[section]() : null}
          </SectionDrawer>
        </main>
        <TodayPanel />
      </div>
      <ModalHost />
    </div>
  );
}
