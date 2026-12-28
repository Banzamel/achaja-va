import { describe, expect, it } from 'vitest';
import { groupThreads, threadPrompt } from '../../../src/core/assistant/threads';
import type { Message } from '../../../src/core/assistant/types';

const message = (id: string, thread = ''): Message => ({ kind: 'msg', role: 'ai', body: id, id, thread });

describe('threads', () => {
  it('puts replies under their message and keeps the order', () => {
    const threads = groupThreads([message('a'), message('b'), message('a1', 'a'), message('c'), message('a2', 'a')]);
    expect(threads.map((thread) => thread.message.id)).toEqual(['a', 'b', 'c']);
    expect(threads[0].replies.map((reply) => reply.id)).toEqual(['a1', 'a2']);
  });

  it('shows a reply whose message is gone', () => {
    expect(groupThreads([message('x1', 'x')]).map((thread) => thread.message.id)).toEqual(['x1']);
  });

  it('marks the prompt for the hook', () => {
    expect(threadPrompt('a1b2', 'tak')).toBe('[WATEK a1b2] tak');
  });
});
