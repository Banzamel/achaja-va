// The Today column's tabs (Waiting, Calendar, Jira, Mail) and what each one's badge shows: how many
// items it holds, whether one is pressing, and the items' ids - a tab marks them seen when opened,
// so the badge of another tab can say that something new has come in.
import type { CalendarEvent, JiraIssue } from '../../platform/index.ts';
import type { QueueItem } from './queue.ts';

export type TodayTab = 'waiting' | 'calendar' | 'jira' | 'mail';

export const TODAY_TABS: TodayTab[] = ['waiting', 'calendar', 'jira', 'mail'];

export interface TabBadge {
  count: number;
  urgent: boolean;
  ids: string[];
}

export interface TabSources {
  queue: QueueItem[];
  eventsToday: CalendarEvent[];
  issues: JiraIssue[];
  mail: { title: string; at: number }[];
  now: Date;
}

export function tabBadges(sources: TabSources): Record<TodayTab, TabBadge> {
  const ahead = sources.eventsToday.filter((event) => new Date(event.end || event.start) > sources.now);
  return {
    waiting: {
      count: sources.queue.length,
      urgent: sources.queue.some((item) => item.urgent || item.kind === 'approval'),
      ids: sources.queue.map((item) => item.id),
    },
    calendar: {
      count: ahead.length,
      urgent: false,
      ids: ahead.map((event) => `${event.start}|${event.title}`),
    },
    jira: {
      count: sources.issues.length,
      urgent: false,
      // a new mention is news even for an issue already listed
      ids: sources.issues.map((issue) => `${issue.key}|${issue.mention_by}`),
    },
    mail: {
      count: sources.mail.length,
      urgent: false,
      ids: sources.mail.map((item) => `${item.at}|${item.title}`),
    },
  };
}

// Something in the tab has not been seen yet.
export function hasNew(badge: TabBadge, seen: string[]): boolean {
  return badge.ids.some((id) => !seen.includes(id));
}
