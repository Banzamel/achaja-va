// The details window of a calendar event, a point on the day's timeline, a piece of work news or a
// Jira issue, as plain lines, and which call links may be opened from it (only the known video
// call services, over https).

export interface EventFacts {
  title: string;
  start: string;
  location: string;
  end: string;
  about: string;
  people: string;
  link: string;
  url?: string;
}

export interface DetailWords {
  where: string;
  who: string;
  about: string;
}

export interface Clock {
  day: (date: Date) => string;
  time: (date: Date) => string;
}

const CALL_HOSTS = ['meet.google.com', 'teams.microsoft.com', 'teams.live.com', 'zoom.us'];

// "Daily", "jutro, 09:00–09:15", "Where: Sala 4", "Who: …", "About: …".
export function eventLines(event: EventFacts, clock: Clock, words: DetailWords): string[] {
  const start = new Date(event.start);
  const end = event.end ? new Date(event.end) : null;
  const until = end && !Number.isNaN(end.getTime()) ? `–${clock.time(end)}` : '';
  const lines = [event.title, `${clock.day(start)}, ${clock.time(start)}${until}`];
  if (event.location) lines.push(`${words.where}: ${event.location}`);
  if (event.people) lines.push(`${words.who}: ${event.people}`);
  if (event.about) lines.push(`${words.about}: ${event.about}`);
  return lines;
}

// The link when it leads to a video call (Meet, Teams, Zoom); anything else is not offered.
export function callLink(link: string): string | null {
  let url: URL;
  try {
    url = new URL(link.trim());
  } catch {
    return null;
  }
  const host = url.hostname.toLowerCase();
  const known = CALL_HOSTS.some((call) => host === call || host.endsWith(`.${call}`));
  return url.protocol === 'https:' && known ? url.toString() : null;
}

// The service's name for the join button: "Meet", "Teams" or "Zoom".
export function callName(link: string): string {
  const host = new URL(link).hostname;
  if (host.includes('teams')) return 'Teams';
  return host.includes('zoom') ? 'Zoom' : 'Meet';
}

const CALENDAR_HOSTS = ['calendar.google.com', 'www.google.com'];

// The event's page in Google Calendar, when it is one (https on Google's calendar hosts).
export function calendarPage(link: string | undefined): string | null {
  let url: URL;
  try {
    url = new URL((link ?? '').trim());
  } catch {
    return null;
  }
  const known = CALENDAR_HOSTS.includes(url.hostname.toLowerCase());
  return url.protocol === 'https:' && known ? url.toString() : null;
}

export interface NewsFacts {
  source: string;
  title: string;
  text: string;
}

export interface IssueFacts {
  key: string;
  title: string;
  due: string;
  status?: string;
  priority?: string;
  mention_by?: string;
}

export interface IssueWords {
  due: string;
  mentioned: string;
}

// "Slack: Marek #dev", "dziś, 10:42 · Slack", "Pyta o wdrożenie. Czeka na odpowiedź."
export function newsLines(news: NewsFacts, at: Date, clock: Clock): string[] {
  const source = news.source === 'slack' ? 'Slack' : 'Jira';
  const lines = [news.title || source, `${clock.day(at)}, ${clock.time(at)} · ${source}`];
  if (news.text && news.text !== news.title) lines.push(news.text);
  return lines;
}

// "ABC-12 Logowanie", "W toku · High", "Termin: 2026-12-02", "Wspomina o Tobie: Kasia".
export function issueLines(issue: IssueFacts, words: IssueWords): string[] {
  const lines = [`${issue.key} ${issue.title}`.trim()];
  const state = [issue.status, issue.priority].filter(Boolean).join(' · ');
  if (state) lines.push(state);
  if (issue.due) lines.push(`${words.due}: ${issue.due}`);
  if (issue.mention_by) lines.push(`${words.mentioned}: ${issue.mention_by}`);
  return lines;
}
