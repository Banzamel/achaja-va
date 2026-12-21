import { describe, expect, it } from 'vitest';
import { buildQueue, needsAnswer, type QueueInput } from '../../../src/core/today/queue';

const now = new Date(2026, 11, 21, 10, 0);
const nowSec = now.getTime() / 1000;

const slack = (id: string, reply: boolean, urgency: 'high' | 'normal' | 'low', ago = 60) => ({
  source: 'slack',
  title: `Slack: Ola #${id}`,
  text: 'pyta o termin',
  original: '',
  url: '',
  at: nowSec - ago,
  id,
  reply,
  urgency,
  suggestion: 'Sprawdzę i dam znać.',
});

const input = (patch: Partial<QueueInput>): QueueInput => ({ approval: false, recent: [], waiting: [], now, ...patch });

describe('waiting for you', () => {
  it('keeps only Slack messages that wait or are urgent, urgent first', () => {
    const recent = [slack('a', true, 'normal'), slack('b', false, 'low'), slack('c', false, 'high')];
    const ids = buildQueue(input({ recent }), new Set()).map((item) => item.id);
    expect(ids).toEqual(['slack:c', 'slack:a']);
    expect(recent.map(needsAnswer)).toEqual([true, false, true]);
  });

  it('shows who wrote and what about, without the source prefix', () => {
    const [item] = buildQueue(input({ recent: [slack('a', true, 'normal')] }), new Set());
    expect(item.who).toBe('Ola #a');
    expect(item.text).toBe('pyta o termin');
  });

  it('puts the approval on top and leaves out what was ticked off or is old', () => {
    const recent = [slack('a', true, 'normal'), slack('old', true, 'normal', 3 * 86400)];
    const items = buildQueue(input({ approval: true, recent }), new Set(['slack:a']));
    expect(items.map((item) => item.kind)).toEqual(['approval']);
  });

  it('lists the issues where someone waits, with the next step', () => {
    const waiting = [{ key: 'A-1', title: 'Opis', url: '', waiting: 'Ola czeka', next: 'Odpisz' }];
    const [item] = buildQueue(input({ waiting }), new Set());
    expect(item).toMatchObject({ id: 'jira:A-1', who: 'A-1', text: 'Opis — Ola czeka', suggestion: 'Odpisz' });
  });
});
