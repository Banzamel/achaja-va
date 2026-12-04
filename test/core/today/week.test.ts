import { describe, expect, it } from 'vitest';
import { calendarDays, localDay, minutesToNext, titled } from '../../../src/core/today/week';

describe('calendar days', () => {
  it('shows yesterday, today and five days ahead, events and due issues on their days', () => {
    const now = new Date(2026, 11, 4, 15);
    const at = (day: number, hour: number) => new Date(2026, 11, day, hour).toISOString();
    const events = [
      { title: 'Review', start: at(5, 9) },
      { title: 'Daily', start: at(4, 9) },
      { title: 'Early', start: at(4, 8) },
      { title: 'Yesterday', start: at(3, 9) },
      { title: 'Too late', start: at(10, 9) },
    ];
    const days = calendarDays(now, events, [{ due: '2026-12-06', key: 'A-1' }]);
    expect(days.map((day) => day.iso)).toEqual([
      '2026-12-03',
      '2026-12-04',
      '2026-12-05',
      '2026-12-06',
      '2026-12-07',
      '2026-12-08',
      '2026-12-09',
    ]);
    expect(days[0].past && days[1].today).toBe(true);
    expect(days[0].events.map((event) => event.title)).toEqual(['Yesterday']);
    expect(days[1].events.map((event) => event.title)).toEqual(['Early', 'Daily']);
    expect(days[3].due.map((issue) => issue.key)).toEqual(['A-1']);
    expect(days.flatMap((day) => day.events)).toHaveLength(4);
    expect(localDay(new Date(2026, 0, 5))).toBe('2026-01-05');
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
