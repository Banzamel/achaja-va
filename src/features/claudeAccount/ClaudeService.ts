// The Claude tab's data: the account, plan usage and token statistics (refreshed every minute
// while the tab is shown), the projects with sessions (their sessions loaded when a project is opened), the
// selection, and deleting / tidying (each confirmed by the user in the window).
import {
  commands,
  errorMessage,
  type Account,
  type Project,
  type Session,
  type TokenStats,
  type UsageWindow,
} from '../../platform/index.ts';
import { Store } from '../../shared/lib/Store.ts';

export interface ClaudeState {
  account: Account | null;
  usage: UsageWindow[];
  usageError: string;
  stats: TokenStats | null;
  projects: Project[];
  total: number;
  sessions: Record<string, Session[]>;
  open: string[];
  selected: string[]; // "p:<id>" or "s:<project>:<session>"
  loadedAt: number;
  busy: boolean;
}

export class ClaudeService {
  readonly store = new Store<ClaudeState>({
    account: null,
    usage: [],
    usageError: '',
    stats: null,
    projects: [],
    total: 0,
    sessions: {},
    open: [],
    selected: [],
    loadedAt: 0,
    busy: false,
  });

  async refresh(usageOnly = false) {
    if (this.store.get().busy) return;
    this.store.set({ busy: true });
    const account = await commands.claudeAccount().catch(() => null);
    this.store.set({ account, usage: await commands.claudeUsage(true).catch(() => []) });
    try {
      this.store.set({ usage: await commands.claudeUsage(false), usageError: '' });
    } catch (e) {
      this.store.set({ usageError: errorMessage(e) });
    }
    this.store.set({ stats: await commands.claudeStats().catch(() => this.store.get().stats) });
    if (!usageOnly || !this.store.get().projects.length) {
      const found = await commands.claudeProjects().catch(() => ({ projects: [], total: 0 }));
      this.store.set({ projects: found.projects, total: found.total, sessions: {}, open: [], selected: [] });
    }
    this.store.set({ busy: false, loadedAt: Date.now() });
  }

  async toggle(id: string) {
    const open = this.store.get().open;
    if (open.includes(id)) {
      this.store.set({ open: open.filter((x) => x !== id) });
      return;
    }
    this.store.set({ open: [...open, id] });
    const list = await commands.claudeSessions(id).catch(() => []);
    this.store.set((state) => ({ sessions: { ...state.sessions, [id]: list } }));
  }

  // ticks a row's checkbox or unticks it; a ticked project ticks its sessions too, and unticking
  // one of them leaves the project's other sessions ticked one by one
  select(key: string) {
    const { selected, sessions } = this.store.get();
    if (key.startsWith('p:')) {
      const project = key.slice(2);
      const inside = (x: string) => x.startsWith(`s:${project}:`);
      const toggled = selected.includes(key)
        ? selected.filter((x) => x !== key)
        : [...selected.filter((x) => !inside(x)), key];
      this.store.set({ selected: toggled });
      return;
    }
    const [, project] = key.split(':');
    if (!selected.includes(`p:${project}`)) {
      const toggled = selected.includes(key) ? selected.filter((x) => x !== key) : [...selected, key];
      this.store.set({ selected: toggled });
      return;
    }
    const others = (sessions[project] ?? [])
      .filter((session) => !session.current)
      .map((session) => `s:${project}:${session.id}`)
      .filter((x) => x !== key);
    this.store.set({ selected: [...selected.filter((x) => x !== `p:${project}`), ...others] });
  }

  // a session row shows ticked when it or its whole project is ticked (never Achaja's current one)
  ticked(key: string, locked: boolean): boolean {
    const selected = this.store.get().selected;
    if (selected.includes(key)) return true;
    const [, project] = key.split(':');
    return key.startsWith('s:') && !locked && selected.includes(`p:${project}`);
  }

  clearSelection() {
    this.store.set({ selected: [] });
  }

  // Selected projects, and sessions not inside a selected project.
  targets(): { projects: string[]; sessions: [string, string][] } {
    const selected = this.store.get().selected;
    const projects = selected.filter((key) => key.startsWith('p:')).map((key) => key.slice(2));
    const sessions = selected
      .filter((key) => key.startsWith('s:'))
      .map((key) => {
        const [, project, id] = key.split(':');
        return [project, id] as [string, string];
      })
      .filter(([project]) => !projects.includes(project));
    return { projects, sessions };
  }

  async remove(): Promise<{ freed: number; errors: string[]; kept: number }> {
    const { projects, sessions } = this.targets();
    const out = await commands.claudeDelete(projects, sessions);
    await this.refresh();
    return out;
  }
}
