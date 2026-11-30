import { describe, expect, it } from 'vitest';
import { timeline } from '../../../src/core/today/timeline';

const words = {
  now: 'Teraz',
  morning: 'Poranny przegląd',
  limit: 'Odnowienie limitu',
  quiet: 'Godziny ciszy',
  due: 'termin dziś',
};

describe('timeline', () => {
  it('orders the day with now in place', () => {
    const now = new Date(2026, 10, 28, 9, 30);
    const at = (hours: number, minutes = 0) => new Date(2026, 10, 28, hours, minutes).toISOString();
    const items = timeline(
      {
        now,
        morningAt: '08:00',
        events: [
          { title: 'Przegląd sprintu', start: at(10), location: 'Meet' },
          { title: 'Jutro', start: new Date(2026, 10, 29, 9).toISOString(), location: '' },
        ],
        plan: [{ time: '16:30', label: 'Raport' }],
        dueToday: [{ key: 'WEB-214', title: 'NIP' }],
        limitReset: at(12, 40),
        quietFrom: '22:00',
      },
      words,
    );
    expect(items.map((i) => i.title)).toEqual([
      'Poranny przegląd',
      'Teraz',
      'Przegląd sprintu',
      'Odnowienie limitu',
      'Raport',
      'Godziny ciszy',
      'WEB-214 NIP',
    ]);
    expect(items[1].now).toBe(true);
    expect(items[2].sub).toBe('Meet');
    expect([items[2].kind, items[2].ref]).toEqual(['event', 0]);
    expect(items[1].kind).toBe('now');
    expect(items.at(-1)?.time).toBe('—');
  });

  it('keeps a window around now', () => {
    const now = new Date(2026, 10, 28, 20, 0);
    const plan = Array.from({ length: 12 }, (_, i) => ({
      time: `${String(8 + i).padStart(2, '0')}:00`,
      label: `p${i}`,
    }));
    const items = timeline(
      { now, morningAt: null, events: [], plan, dueToday: [], limitReset: null, quietFrom: '' },
      words,
      6,
    );
    expect(items.length).toBe(6);
    expect(items.some((i) => i.now)).toBe(true);
  });
});
