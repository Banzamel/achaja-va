import { describe, expect, it } from 'vitest';
import { dayBar, workHours } from '../../../src/core/today/dayBar';

const at = (hours: number, minutes = 0) => {
  const date = new Date(2026, 11, 21, hours, minutes);
  return date.toISOString();
};
const event = (title: string, start: string, end: string) => ({
  title,
  start,
  end,
  location: '',
  about: '',
  people: '',
  link: '',
  url: '',
});

describe('the day bar', () => {
  it('reads the working hours, rounding the end up to the hour', () => {
    expect(workHours('07:00-19:00')).toEqual([7, 19]);
    expect(workHours('08:00-16:30')).toEqual([8, 17]);
    expect(workHours('')).toEqual([8, 18]);
  });

  it('places meetings and now on the bar and names the next one', () => {
    const events = [event('Daily', at(10, 30), at(11)), event('Review', at(15), at(16))];
    const bar = dayBar(events, '08:00-18:00', new Date(2026, 11, 21, 13, 0));
    expect(bar.blocks[0]).toMatchObject({ left: 25, width: 5, past: true });
    expect(bar.blocks[1]).toMatchObject({ left: 70, width: 10, past: false });
    expect(bar.now).toBe(50);
    expect(bar.next).toMatchObject({ title: 'Review', minutes: 120 });
  });

  it('has no marker outside the working hours and no next meeting after the last one', () => {
    const bar = dayBar([event('Daily', at(10), at(11))], '08:00-18:00', new Date(2026, 11, 21, 20, 0));
    expect(bar.now).toBeNull();
    expect(bar.next).toBeNull();
  });
});
