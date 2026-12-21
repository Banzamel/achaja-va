import { describe, expect, it } from 'vitest';
import { hasNew, tabBadges } from '../../../src/core/today/tabs';

const item = (id: string, urgent = false) => ({
  id,
  kind: 'slack' as const,
  urgent,
  at: 0,
  who: '',
  text: '',
  suggestion: '',
  url: '',
});

describe('the Today tabs', () => {
  it('counts what each tab holds and marks a pressing one', () => {
    const now = new Date(2026, 11, 21, 12, 0);
    const past = {
      title: 'Daily',
      start: new Date(2026, 11, 21, 9).toISOString(),
      end: new Date(2026, 11, 21, 10).toISOString(),
    };
    const ahead = { ...past, title: 'Review', start: new Date(2026, 11, 21, 15).toISOString(), end: '' };
    const extra = { location: '', about: '', people: '', link: '', url: '' };
    const badges = tabBadges({
      queue: [item('a'), item('b', true)],
      eventsToday: [
        { ...past, ...extra },
        { ...ahead, ...extra },
      ],
      issues: [],
      mail: [{ title: 'Faktura', at: 1 }],
      now,
    });
    expect(badges.waiting).toMatchObject({ count: 2, urgent: true });
    expect(badges.calendar.count).toBe(1);
    expect(badges.mail.ids).toEqual(['1|Faktura']);
  });

  it('says a tab has news until all its items were seen', () => {
    const badge = { count: 2, urgent: false, ids: ['a', 'b'] };
    expect(hasNew(badge, ['a'])).toBe(true);
    expect(hasNew(badge, ['a', 'b'])).toBe(false);
  });
});
