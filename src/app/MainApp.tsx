// Achaja's one window, full screen by default, over the background (Backdrop): the top bar
// (brand, connectors, clock, Settings), the views on the left, the stage in the middle (the only
// place with Achaja's state) and the Today cards on the right. Every other section - Settings too -
// slides in from the right over the stage. Always full screen: no title bar, no resizing.
import { useCallback, type ReactNode } from 'react';
import { AgentsView } from '../features/agents/index.ts';
import { AssistantService, type TabKey } from '../features/assistant/index.ts';
import { ClaudeView } from '../features/claudeAccount/index.ts';
import { LogView } from '../features/log/index.ts';
import { Backdrop } from '../features/look/index.ts';
import { PlanView } from '../features/plan/index.ts';
import { SettingsService, SettingsView } from '../features/settings/index.ts';
import { StageView } from '../features/stage/index.ts';
import { TasksView } from '../features/tasks/index.ts';
import { TerminalView } from '../features/terminal/index.ts';
import { TodayPanel } from '../features/today/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT } from '../shared/i18n/useT.ts';
import { ModalHost } from '../shared/ui/modal/ModalHost.tsx';
import { ModalService } from '../shared/ui/modal/ModalService.ts';
import { SectionDrawer } from './SectionDrawer.tsx';
import { Sidebar } from './Sidebar.tsx';
import { TopBar } from './TopBar.tsx';

export function MainApp() {
  const t = useT();
  const assistant = useService(AssistantService);
  const settings = useService(SettingsService);
  const modal = useService(ModalService);
  const state = useStore(assistant.store);
  const note = (text: string) => assistant.note(text);
  const closeSettings = (saved: boolean) => {
    assistant.setTab('chat');
    if (!saved && state.info?.first_run) note(t('note.setup_needed'));
    if (saved && state.info) assistant.store.set({ info: { ...state.info, first_run: false } });
  };
  const back = useCallback(() => assistant.setTab('chat'), [assistant]);
  // changes in Settings not saved yet are not dropped without asking
  const leave = async (go: () => void) => {
    const unsaved = state.tab === 'settings' && settings.unsaved();
    if (unsaved && !(await modal.confirm(t('set.leave_ask'), t('set.leave'), t('set.stay')))) return;
    go();
  };
  const onTab = (tab: TabKey) => void leave(() => assistant.setTab(tab === state.tab ? 'chat' : tab));
  const views: Record<Exclude<TabKey, 'chat'>, () => ReactNode> = {
    term: () => (
      <TerminalView screen={state.tick?.screen ?? null} dialog={state.key === 'dialog' || state.key === 'wait'} />
    ),
    tasks: () => <TasksView onNote={note} />,
    agents: () => <AgentsView onNote={note} />,
    plan: () => <PlanView onNote={note} />,
    claude: () => <ClaudeView onNote={note} />,
    log: () => <LogView lines={state.logs} />,
    settings: () => <SettingsView onClose={closeSettings} />,
  };
  const section = state.tab === 'chat' ? null : state.tab;
  return (
    <div className="window">
      <Backdrop />
      <TopBar />
      <div className="shell">
        <Sidebar tab={state.tab} onTab={onTab} />
        <main className="shell-main stage-main">
          <StageView />
          <SectionDrawer
            title={section ? t(`tab.${section}`) : null}
            wide={section === 'settings' || section === 'tasks'}
            onClose={section === 'settings' ? () => void leave(() => closeSettings(false)) : back}
          >
            {section ? views[section]() : null}
          </SectionDrawer>
        </main>
        <TodayPanel />
      </div>
      <ModalHost />
    </div>
  );
}
