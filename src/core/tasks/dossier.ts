// What Achaja knows about one Jira issue (its knowledge base): the texts of its window, the counts on
// its card, and how far the synchronization that fills it is.

export interface Dossier {
  key: string;
  title: string;
  url: string;
  status: string;
  description: string;
  summary: string;
  // what others wait for from me (empty: nothing)
  waiting: string;
  next: string;
  decisions: string[];
  // oldest first, like the messages and the notes
  comments: { id: string; author: string; at: string; text: string }[];
  files: { name: string; kind: string; author: string; at: string; url: string }[];
  messages: {
    id: string;
    place: string;
    from: string;
    at: number;
    text: string;
    link: string;
    guessed: boolean;
  }[];
  notes: { at: number; text: string }[];
  read_at: number;
  stale: boolean;
}

// The same, short, for the issue's card.
export interface Known {
  summary: string;
  waiting: string;
  comments: number;
  files: number;
  messages: number;
}

export interface SyncProgress {
  phase: 'board' | 'issues';
  done: number;
  total: number;
  // keys of the issues being read now
  current: string[];
}

// "💬 5 · 📎 2 · Slack 3"; empty when there is nothing to count.
export function knownCounts({ comments, files, messages }: Known): string {
  const counts = [comments ? `💬 ${comments}` : '', files ? `📎 ${files}` : '', messages ? `Slack ${messages}` : ''];
  return counts.filter(Boolean).join(' · ');
}

// How much of the bar is full (0-1); undefined while the length of the step is not known.
export function syncShare({ phase, done, total }: SyncProgress): number | undefined {
  if (phase !== 'issues' || total <= 0) return undefined;
  return Math.min(1, done / total);
}

// Jira's time ("2026-12-10T10:00:00.000+0100") or seconds as a short local date and hour.
export function shortTime(at: string | number, locale: string): string {
  // Jira writes the zone without a colon, which not every engine reads
  const date = new Date(typeof at === 'number' ? at * 1000 : at.replace(/([+-]\d\d)(\d\d)$/, '$1:$2'));
  if (!at || Number.isNaN(date.getTime())) return String(at || '');
  return date.toLocaleString(locale, { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
}
