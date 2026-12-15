import { describe, expect, it } from 'vitest';
import { knownCounts, shortTime, syncShare, type SyncProgress } from '../../../src/core/tasks/dossier.ts';

const known = { summary: '', waiting: '', comments: 0, files: 0, messages: 0 };

describe('issue knowledge', () => {
  it('counts only what there is', () => {
    expect(knownCounts(known)).toBe('');
    expect(knownCounts({ ...known, comments: 5, messages: 3 })).toBe('💬 5 · Slack 3');
  });

  it('knows the share only while issues are counted', () => {
    const step: SyncProgress = { phase: 'issues', done: 3, total: 12, current: ['A-1'] };
    expect(syncShare(step)).toBe(0.25);
    expect(syncShare({ ...step, done: 20 })).toBe(1);
    expect(syncShare({ ...step, total: 0 })).toBeUndefined();
    expect(syncShare({ ...step, phase: 'board' })).toBeUndefined();
  });

  it('reads the times of Jira and Slack', () => {
    const jira = shortTime('2026-12-10T10:00:00.000+0100', 'en-GB');
    expect(jira).toBe(shortTime(Date.UTC(2026, 11, 10, 9) / 1000, 'en-GB'));
    expect(jira).toContain('10 Dec');
    expect(shortTime('wczoraj', 'pl-PL')).toBe('wczoraj');
    expect(shortTime(0, 'pl-PL')).toBe('');
  });
});
