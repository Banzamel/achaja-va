// "Waiting for you", the first card of the Today column: what needs the user's answer, most
// pressing first - Claude asking for a yes, urgent Slack messages and those waiting for an answer
// (with a draft), Jira issues where someone waits (with the next step). Meetings, mail and Jira
// mentions have their own cards, so they are not repeated here. Items ticked off stay away.
import type { NewsRecent, WaitingIssue } from '../../platform/index.ts';

export type QueueKind = 'approval' | 'slack' | 'jira';

export interface QueueItem {
  id: string;
  kind: QueueKind;
  urgent: boolean;
  // unix seconds, 0 when unknown
  at: number;
  // who wrote (Slack) or the issue's key (Jira)
  who: string;
  // what it is about, in a sentence or two
  text: string;
  // a ready answer or the next step (may be empty)
  suggestion: string;
  // where it opens (Slack permalink, Jira issue), empty when nowhere
  url: string;
}

export interface QueueInput {
  approval: boolean;
  recent: NewsRecent[];
  waiting: WaitingIssue[];
  now: Date;
}

const SECOND_MS = 1000;
// Slack messages older than this are no longer "waiting".
const SLACK_FRESH_MS = 2 * 24 * 60 * 60_000;
const SLACK_PREFIX = /^Slack:\s*/;

const ORDER: QueueKind[] = ['approval', 'slack', 'jira'];

// A Slack message needs the user when its sender waits for an answer or it is urgent.
export function needsAnswer(item: NewsRecent): boolean {
  return item.source === 'slack' && (item.reply || item.urgency === 'high');
}

function slackItems(recent: NewsRecent[], now: Date): QueueItem[] {
  return recent
    .filter((item) => needsAnswer(item) && now.getTime() - item.at * SECOND_MS < SLACK_FRESH_MS)
    .map((item) => ({
      id: `slack:${item.id || `${item.at}:${item.title}`}`,
      kind: 'slack',
      urgent: item.urgency === 'high',
      at: item.at,
      who: item.title.replace(SLACK_PREFIX, ''),
      text: item.text,
      suggestion: item.suggestion,
      url: item.url,
    }));
}

function jiraItems(waiting: WaitingIssue[]): QueueItem[] {
  return waiting.map((issue) => ({
    id: `jira:${issue.key}`,
    kind: 'jira',
    urgent: false,
    at: 0,
    who: issue.key,
    text: [issue.title, issue.waiting].filter(Boolean).join(' — '),
    suggestion: issue.next,
    url: issue.url,
  }));
}

export function buildQueue(input: QueueInput, done: ReadonlySet<string>): QueueItem[] {
  const approval: QueueItem[] = input.approval
    ? [{ id: 'approval', kind: 'approval', urgent: true, at: 0, who: '', text: '', suggestion: '', url: '' }]
    : [];
  const all = [...approval, ...slackItems(input.recent, input.now), ...jiraItems(input.waiting)];
  const rank = (item: QueueItem) => (item.urgent ? 0 : 10) + ORDER.indexOf(item.kind);
  return all
    .filter((item) => item.kind === 'approval' || !done.has(item.id))
    .sort((a, b) => rank(a) - rank(b) || b.at - a.at);
}
