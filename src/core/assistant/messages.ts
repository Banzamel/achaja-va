// Chat lines from state\chat.jsonl turned into what the conversation shows: the user's prompts
// on the right; Achaja's answers on the left, split into the text and the spoken [GŁOS] part, and
// so are the notices from the bridge, Slack, Jira, mail and the calendar, under their sender's
// name; notes (a background task ended) in between. A "clear" line marks a new conversation.
import type { ChatLine, Message } from './types.ts';

export const CLEAR_ROLE = 'clear';

const MARKER = /^\s*\[(?:G[ŁL]OS|VOICE)\]\s*:?\s*/gim;

export function splitVoice(text: string): { body: string; voice: string } {
  const matches = [...(text || '').matchAll(MARKER)];
  if (!matches.length) return { body: (text || '').trim(), voice: '' };
  const last = matches[matches.length - 1];
  const at = last.index ?? 0;
  return { body: text.slice(0, at).trim(), voice: text.slice(at + last[0].length).trim() };
}

export function clock(at: number): string {
  const date = new Date(at * 1000);
  return `${String(date.getHours()).padStart(2, '0')}:${String(date.getMinutes()).padStart(2, '0')}`;
}

export function toMessage(line: ChatLine): Message {
  const time = clock(line.at || Date.now() / 1000);
  // e.g. "Agent vector finished": Claude Code's own turn, not something the user said
  if (line.role === 'note') return { kind: 'note', body: line.text.trim() };
  const place = { id: line.id, thread: line.thread };
  if (line.role === 'user') return { kind: 'msg', role: 'user', time, body: line.text.trim(), voice: '', ...place };
  if (line.role === 'notice') {
    const { source, title, original, url } = line;
    return { kind: 'msg', role: 'notice', time, body: line.text.trim(), source, title, original, url, ...place };
  }
  const { body, voice } = splitVoice(line.text);
  return { kind: 'msg', role: 'ai', time, body, voice, ...place };
}

// The conversation keeps its last 200 messages once it passes 300 (trimmed in a batch, not on
// every new message).
const MAX_MESSAGES = 300;
const KEEP_MESSAGES = 200;

export function appendMessages(list: Message[], more: Message[]): Message[] {
  const next = list.concat(more.filter((message) => message.kind === 'note' || message.body || message.voice));
  return next.length > MAX_MESSAGES ? next.slice(-KEEP_MESSAGES) : next;
}

// The text copied by "Copy" under an answer.
export function copyText(message: Message): string {
  return [message.body, message.voice].filter(Boolean).join('\n\n');
}
