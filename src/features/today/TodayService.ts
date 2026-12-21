// The Today panel's data: the plan's usage windows, today's token statistics, the plan and the
// phone alerts, refreshed every minute while the panel is shown (each part on its own, so a slow
// or failing one never blanks the others).
import {
  commands,
  type AgentRow,
  type NewsOverview,
  type PhoneOverview,
  type TokenStats,
  type UsageWindow,
} from '../../platform/index.ts';
import type { PlanRow } from '../../core/plan/format.ts';
import type { TodayTab } from '../../core/today/tabs.ts';
import { Store } from '../../shared/lib/Store.ts';

export interface TodayState {
  usage: UsageWindow[];
  // the last reading of the limits failed (no login, no network): the card says so
  usageFailed: boolean;
  // a reading has come back (an empty one: a plan without the 5-hour and weekly limits)
  usageRead: boolean;
  stats: TokenStats | null;
  plan: PlanRow[];
  phone: PhoneOverview | null;
  news: NewsOverview | null;
  // "gmail" -> "connected" for the claude.ai connectors on the account (the top bar's chips)
  connectors: Record<string, string> | null;
  agents: AgentRow[];
  loadedAt: number;
  // "Check now" was pressed then (0: not checking): the panel reads more often for a while
  checkingSince: number;
  // the Today column's open tab, and per tab the items already seen (the badges' "new")
  tab: TodayTab;
  seen: Record<TodayTab, string[]>;
}

// How long after "Check now" the panel keeps reading every few seconds: the loops tick every
// minute and a connector read takes up to another one.
export const CHECKING_MS = 150_000;

export class TodayService {
  readonly store = new Store<TodayState>({
    usage: [],
    usageFailed: false,
    usageRead: false,
    stats: null,
    plan: [],
    phone: null,
    news: null,
    connectors: null,
    agents: [],
    loadedAt: 0,
    checkingSince: 0,
    tab: 'waiting',
    seen: { waiting: [], calendar: [], jira: [], mail: [] },
  });

  showTab(tab: TodayTab) {
    this.store.set({ tab });
  }

  // the open tab's items count as seen; only a change is stored, so rendering does not loop
  markSeen(tab: TodayTab, ids: string[]) {
    const seen = this.store.get().seen;
    if (ids.every((id) => seen[tab].includes(id))) return;
    this.store.set({ seen: { ...seen, [tab]: [...new Set([...seen[tab], ...ids])] } });
  }

  // the calendar and the work news read at the next tick of their loops, not at their interval
  async checkNow() {
    this.store.set({ checkingSince: Date.now() });
    await commands.todayRefresh().catch(() => undefined);
  }

  checking(now = Date.now()): boolean {
    return now - this.store.get().checkingSince < CHECKING_MS;
  }

  async refresh() {
    this.store.set({ loadedAt: Date.now() });
    // a fresh reading (kept a minute on the native side), not only the one the Claude tab saved
    const reading = commands
      .claudeUsage(false)
      .then((usage) => ({ usage, usageFailed: false, usageRead: true }))
      .catch(() => ({ usage: this.store.get().usage, usageFailed: true, usageRead: this.store.get().usageRead }));
    const [{ usage, usageFailed, usageRead }, stats, plan, phone, news, connectors, agents] = await Promise.all([
      reading,
      commands.claudeStats().catch(() => this.store.get().stats),
      commands.planItems().catch(() => this.store.get().plan),
      commands.phoneOverview().catch(() => this.store.get().phone),
      commands.newsOverview().catch(() => this.store.get().news),
      commands.phoneConnectors(false).catch(() => this.store.get().connectors),
      commands.agentsList().catch(() => this.store.get().agents),
    ]);
    this.store.set({ usage, usageFailed, usageRead, stats, plan, phone, news, connectors, agents });
  }
}
