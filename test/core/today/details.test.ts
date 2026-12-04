import { describe, expect, it } from 'vitest';
import { calendarPage, callLink, callName, eventLines, issueLines, newsLines } from '../../../src/core/today/details';

const clock = {
  day: () => 'jutro',
  time: (date: Date) => `${String(date.getHours()).padStart(2, '0')}:${String(date.getMinutes()).padStart(2, '0')}`,
};
const words = { where: 'Gdzie', who: 'Kto', about: 'O czym' };

describe('event details', () => {
  it('lists what is known and skips the rest', () => {
    const event = {
      title: 'Onboarding',
      start: new Date(2026, 11, 2, 9, 0).toISOString(),
      end: new Date(2026, 11, 2, 12, 0).toISOString(),
      location: 'Sala 4',
      people: 'Radek, Ola +2',
      about: 'Przynieś laptopa',
      link: '',
    };
    expect(eventLines(event, clock, words)).toEqual([
      'Onboarding',
      'jutro, 09:00–12:00',
      'Gdzie: Sala 4',
      'Kto: Radek, Ola +2',
      'O czym: Przynieś laptopa',
    ]);
    expect(eventLines({ ...event, end: '', location: '', people: '', about: '' }, clock, words)).toEqual([
      'Onboarding',
      'jutro, 09:00',
    ]);
  });

  it('offers only video call links', () => {
    expect(callLink('https://meet.google.com/abc-defg-hij')).toBe('https://meet.google.com/abc-defg-hij');
    expect(callLink('https://us02web.zoom.us/j/123')).toBe('https://us02web.zoom.us/j/123');
    expect(callLink('http://meet.google.com/x')).toBeNull();
    expect(callLink('https://meet.google.com.evil.example/x')).toBeNull();
    expect(callLink('nie link')).toBeNull();
    expect(callName('https://meet.google.com/abc')).toBe('Meet');
    expect(callName('https://teams.microsoft.com/l/x')).toBe('Teams');
    expect(calendarPage('https://www.google.com/calendar/event?eid=abc')).toBe(
      'https://www.google.com/calendar/event?eid=abc',
    );
    expect(calendarPage('https://evil.example/calendar')).toBeNull();
    expect(calendarPage(undefined)).toBeNull();
  });
});

describe('news and issue details', () => {
  it('says where and when a piece of news came from', () => {
    const news = { source: 'slack', title: 'Slack: Marek #dev', text: 'Pyta o wdrożenie.' };
    expect(newsLines(news, new Date(2026, 11, 2, 10, 42), clock)).toEqual([
      'Slack: Marek #dev',
      'jutro, 10:42 · Slack',
      'Pyta o wdrożenie.',
    ]);
  });

  it('shows the due date, the state and a mention only when there are some', () => {
    const words = { due: 'Termin', mentioned: 'Wspomina o Tobie' };
    expect(issueLines({ key: 'ABC-1', title: 'Login', due: '' }, words)).toEqual(['ABC-1 Login']);
    expect(issueLines({ key: 'ABC-1', title: 'Login', due: '2026-12-02' }, words)).toEqual([
      'ABC-1 Login',
      'Termin: 2026-12-02',
    ]);
    const mentioned = { key: 'B-7', title: 'Cudze', due: '', status: 'W toku', priority: 'High', mention_by: 'Kasia' };
    expect(issueLines(mentioned, words)).toEqual(['B-7 Cudze', 'W toku · High', 'Wspomina o Tobie: Kasia']);
  });
});
