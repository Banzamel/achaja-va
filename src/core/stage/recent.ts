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
  const line = text.replace(/\s+/g, ' ').trim();
  return line.length > MAX_CHARS ? `${line.slice(0, MAX_CHARS - 1)}…` : line;
}

export function recentMessages(messages: Message[], count: number): Recent[] {
  return messages
    .slice(-count)
    .map((message) => {
      if (message.kind === 'note') return { text: short(message.body), mine: false, note: true };
      const mine = message.role === 'user';
      return { text: short(mine ? message.body : message.voice || message.body), mine, note: false };
    })
    .filter((recent) => recent.text);
}
