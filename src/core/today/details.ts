// The details window of a calendar event or a point on the day's timeline, as plain lines, and
// which call links may be opened from it (only the known video call services, over https).

export interface EventFacts {
  title: string;
  start: string;
  location: string;
  end: string;
  about: string;
  people: string;
  link: string;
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
