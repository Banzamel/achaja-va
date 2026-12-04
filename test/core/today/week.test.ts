import { describe, expect, it } from 'vitest';
import { localDay, minutesToNext, titled, weekDays, weekStart } from '../../../src/core/today/week';

describe('week calendar', () => {
  it('starts on Monday, also on a Sunday', () => {
    expect(localDay(weekStart(new Date(2026, 11, 3, 15)))).toBe('2026-11-30');
    expect(localDay(weekStart(new Date(2026, 11, 6, 22)))).toBe('2026-11-30');
    expect(localDay(weekStart(new Date(2026, 11, 7, 1)))).toBe('2026-12-07');
  });

  it('puts events and due issues on their days, in order', () => {
    const now = new Date(2026, 11, 3, 15);
    const at = (day: number, hour: number) => new Date(2026, 11, day, hour).toISOString();
    const events = [
      { title: 'Review', start: at(4, 9) },
      { title: 'Daily', start: at(3, 9) },
      { title: 'Early', start: at(3, 8) },
      { title: 'Next week', start: at(8, 9) },
    ];
    const days = weekDays(now, events, [{ due: '2026-12-05', key: 'A-1' }]);
    expect(days).toHaveLength(7);
    expect(days.map((day) => day.today)).toEqual([false, false, false, true, false, false, false]);
    expect(days[2].past).toBe(true);
    expect(days[3].events.map((event) => event.title)).toEqual(['Early', 'Daily']);
    expect(days[4].events.map((event) => event.title)).toEqual(['Review']);
    expect(days[5].due.map((issue) => issue.key)).toEqual(['A-1']);
    expect(days.flatMap((day) => day.events)).toHaveLength(3);
  });
});

describe('next event', () => {
  it('counts the minutes only when it is soon', () => {
    const now = new Date(2026, 11, 3, 15, 0);
    const events = [{ title: 'Daily', start: new Date(2026, 11, 3, 15, 45).toISOString() }];
    expect(minutesToNext(events, now, 120)).toBe(45);
    expect(minutesToNext(events, now, 30)).toBeNull();
    expect(titled({ title: '(bez tytułu)', start: '' })).toBe(false);
  });
});
