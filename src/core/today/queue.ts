// "Waiting for you" on the Start screen: one list of what needs the user now, most pressing first -
// Claude asking for a yes, urgent Slack messages and those waiting for an answer, Jira issues where
// someone waits or mentioned the user, a meeting about to start, today's important mail. Items the
// user ticked off stay away.
import type { CalendarEvent, JiraIssue, NewsRecent, WaitingIssue } from '../../platform/index.ts';

export type QueueKind = 'approval' | 'slack' | 'jira' | 'meeting' | 'mail';

export interface QueueItem {
  id: string;
  kind: QueueKind;
  urgent: boolean;
  // unix seconds, 0 when unknown
  at: number;
  title: string;
  detail: string;
  // a ready answer or the next step (may be empty)
  suggestion: string;
  // where it opens (Slack permalink, Jira issue, call link), empty when nowhere
  url: string;
}

export interface QueueInput {
  approval: boolean;
  recent: NewsRecent[];
  waiting: WaitingIssue[];
  issues: JiraIssue[];
  events: CalendarEvent[];
  mail: { title: string; text: string; at: number }[];
  now: Date;
}

const MAX_ITEMS = 8;
const SECOND_MS = 1000;
// Slack messages older than this are no longer "waiting" on the Start screen.
const SLACK_FRESH_MS = 2 * 24 * 60 * 60_000;
// A meeting shows this long before it starts (and until it has run for a few minutes).
const MEETING_BEFORE_MS = 15 * 60_000;
const MEETING_AFTER_MS = 10 * 60_000;
const DETAIL_CHARS = 220;

const ORDER: QueueKind[] = ['approval', 'meeting', 'slack', 'jira', 'mail'];

function short(text: string): string {
  const flat = text.replace(/\s+/g, ' ').trim();
  return flat.length > DETAIL_CHARS ? `${flat.slice(0, DETAIL_CHARS - 1)}…` : flat;
}

function slackItems(recent: NewsRecent[], now: Date): QueueItem[] {
  return recent
    .filter((item) => item.source === 'slack' && (item.reply || item.urgency === 'high'))
    .filter((item) => now.getTime() - item.at * SECOND_MS < SLACK_FRESH_MS)
    .map((item) => ({
      id: `slack:${item.id || `${item.at}:${item.title}`}`,
      kind: 'slack',
      urgent: item.urgency === 'high',
      at: item.at,
      title: item.title,
      detail: short(item.text),
      suggestion: item.suggestion,
      url: item.url,
    }));
}

function jiraItems(waiting: WaitingIssue[], issues: JiraIssue[]): QueueItem[] {
  const waits: QueueItem[] = waiting.map((issue) => ({
    id: `jira:${issue.key}`,
    kind: 'jira',
    urgent: false,
    at: 0,
    title: `${issue.key} ${issue.title}`.trim(),
    detail: short(issue.waiting),
    suggestion: issue.next,
    url: issue.url,
  }));
  const known = new Set(waiting.map((issue) => issue.key));
  const mentions: QueueItem[] = issues
    .filter((issue) => issue.mention_by && !known.has(issue.key))
    .map((issue) => ({
      id: `mention:${issue.key}`,
      kind: 'jira',
      urgent: false,
      at: 0,
      title: `${issue.key} ${issue.title}`.trim(),
      detail: short(`${issue.mention_by}: ${issue.mention_text}`),
      suggestion: '',
      url: issue.url,
    }));
  return [...waits, ...mentions];
}

function meetingItems(events: CalendarEvent[], now: Date): QueueItem[] {
  return events
    .filter((event) => {
      const start = new Date(event.start).getTime();
      return start - now.getTime() < MEETING_BEFORE_MS && now.getTime() - start < MEETING_AFTER_MS;
    })
    .map((event) => ({
      id: `meeting:${event.start}:${event.title}`,
      kind: 'meeting',
      urgent: true,
      at: new Date(event.start).getTime() / SECOND_MS,
      title: event.title,
      detail: short([event.location, event.about].filter(Boolean).join(' · ')),
      suggestion: '',
      url: event.link,
    }));
}

function mailItems(mail: QueueInput['mail']): QueueItem[] {
  return mail.map((item) => ({
    id: `mail:${item.at}:${item.title}`,
    kind: 'mail',
    urgent: false,
    at: item.at,
    title: item.title,
    detail: short(item.text),
    suggestion: '',
    url: '',
  }));
}

export function buildQueue(input: QueueInput, done: ReadonlySet<string>): QueueItem[] {
  const approval: QueueItem[] = input.approval
    ? [{ id: 'approval', kind: 'approval', urgent: true, at: 0, title: '', detail: '', suggestion: '', url: '' }]
    : [];
  const all = [
    ...approval,
    ...meetingItems(input.events, input.now),
    ...slackItems(input.recent, input.now),
    ...jiraItems(input.waiting, input.issues),
    ...mailItems(input.mail),
  ];
  const rank = (item: QueueItem) => (item.urgent ? 0 : 10) + ORDER.indexOf(item.kind);
  return all
    .filter((item) => item.kind === 'approval' || !done.has(item.id))
    .sort((a, b) => rank(a) - rank(b) || b.at - a.at)
    .slice(0, MAX_ITEMS);
}
