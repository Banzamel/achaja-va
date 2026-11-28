// The stage's short view of the conversation: the last few messages and notes, each as one short
// line - Achaja's spoken part when there is one, else the start of its text.
import type { Message } from '../assistant/types.ts';

export interface Recent {
  text: string;
  mine: boolean;
  note: boolean;
}

const MAX_CHARS = 220;

function short(text: string): string {
  const t = text.replace(/\s+/g, ' ').trim();
  return t.length > MAX_CHARS ? `${t.slice(0, MAX_CHARS - 1)}…` : t;
}

export function recentMessages(messages: Message[], n: number): Recent[] {
  return messages
    .slice(-n)
    .map((m) => {
      if (m.kind === 'note') return { text: short(m.body), mine: false, note: true };
      const mine = m.role === 'user';
      return { text: short(mine ? m.body : m.voice || m.body), mine, note: false };
    })
    .filter((r) => r.text);
}
