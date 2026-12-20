import { describe, expect, it } from 'vitest';
import { buildQueue, type QueueInput } from '../../../src/core/today/queue';

const now = new Date(2026, 11, 21, 10, 0);
const nowSec = now.getTime() / 1000;

const slack = (id: string, reply: boolean, urgency: 'high' | 'normal' | 'low', ago = 60) => ({
  source: 'slack',
  title: `Slack: ${id}`,
  text: 'pyta o termin',
  original: '',
  url: '',
  at: nowSec - ago,
  id,
  reply,
  urgency,
  suggestion: 'Sprawdzę i dam znać.',
});

const input = (patch: Partial<QueueInput>): QueueInput => ({
  approval: false,
  recent: [],
  waiting: [],
  issues: [],
  events: [],
  mail: [],
  now,
  ...patch,
});

describe('waiting for you', () => {
  it('keeps only Slack messages that wait or are urgent, urgent first', () => {
    const recent = [slack('a', true, 'normal'), slack('b', false, 'low'), slack('c', false, 'high')];
    const ids = buildQueue(input({ recent }), new Set()).map((item) => item.id);
    expect(ids).toEqual(['slack:c', 'slack:a']);
  });

  it('puts the approval on top and leaves out what was ticked off or is old', () => {
    const recent = [slack('a', true, 'normal'), slack('old', true, 'normal', 3 * 86400)];
    const items = buildQueue(input({ approval: true, recent }), new Set(['slack:a']));
    expect(items.map((item) => item.kind)).toEqual(['approval']);
  });

  it('joins waiting issues and mentions without repeating an issue', () => {
    const waiting = [{ key: 'A-1', title: 'Opis', url: '', waiting: 'Ola czeka', next: 'Odpisz' }];
    const issue = (key: string, by: string) => ({
      key,
      title: 't',
      due: '',
      status: '',
      priority: '',
      url: '',
      mention_by: by,
      mention_text: '?',
    });
    const items = buildQueue(
      input({ waiting, issues: [issue('A-1', 'Ola'), issue('B-2', 'Marek'), issue('C-3', '')] }),
      new Set(),
    );
    expect(items.map((item) => item.id)).toEqual(['jira:A-1', 'mention:B-2']);
    expect(items[0].suggestion).toBe('Odpisz');
  });

  it('shows a meeting that starts within a quarter of an hour', () => {
    const event = (minutes: number) => ({
      title: `Spotkanie ${minutes}`,
      start: new Date(now.getTime() + minutes * 60_000).toISOString(),
      location: '',
      end: '',
      about: '',
      people: '',
      link: 'https://meet.google.com/x',
      url: '',
    });
    const items = buildQueue(input({ events: [event(10), event(60), event(-30)] }), new Set());
    expect(items.map((item) => item.title)).toEqual(['Spotkanie 10']);
  });
});
