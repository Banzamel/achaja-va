import { describe, expect, it } from 'vitest';
import type { Message } from '../../../src/core/assistant/types';
import { recentMessages } from '../../../src/core/stage/recent';

describe('stage recent', () => {
  it('keeps the last messages, Achaja by its spoken part', () => {
    const msgs = [
      { kind: 'msg', role: 'user', time: '', body: 'stare', voice: '' },
      { kind: 'msg', role: 'user', time: '', body: 'Co mam w Jirze?', voice: '' },
      { kind: 'msg', role: 'assistant', time: '', body: 'Długa odpowiedź z tabelą…', voice: 'Masz trzy zadania.' },
      { kind: 'note', body: 'Jira — ABC-1 przypisane' },
    ] as Message[];
    const recent = recentMessages(msgs, 3);
    expect(recent.map((x) => x.text)).toEqual(['Co mam w Jirze?', 'Masz trzy zadania.', 'Jira — ABC-1 przypisane']);
    expect(recent[0].mine && recent[2].note).toBe(true);
    expect(
      recentMessages([{ kind: 'msg', role: 'user', time: '', body: 'x'.repeat(400), voice: '' }] as Message[], 1)[0]
        .text.length,
    ).toBe(220);
  });
});
