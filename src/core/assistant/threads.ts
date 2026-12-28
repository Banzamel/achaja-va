// Threads as in Slack: replies under a message instead of in the main conversation. The hooks read
// the marker typed before a reply (hooks/thread.rs) and put the answer into the same thread.
import type { Message } from './types.ts';

export interface Thread {
  message: Message;
  replies: Message[];
}

// A reply whose message is no longer kept is shown in the conversation rather than lost.
export function groupThreads(messages: Message[]): Thread[] {
  const threads: Thread[] = [];
  const byId = new Map<string, Thread>();
  for (const message of messages) {
    const parent = message.thread ? byId.get(message.thread) : undefined;
    if (parent) {
      parent.replies.push(message);
      continue;
    }
    const thread: Thread = { message, replies: [] };
    threads.push(thread);
    if (message.id) byId.set(message.id, thread);
  }
  return threads;
}

export function threadPrompt(thread: string, text: string): string {
  return `[WATEK ${thread}] ${text}`;
}
