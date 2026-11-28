// One "quiet hours" for everything Achaja says by itself. config.json keeps three: mail reports
// stay silent in mail.quiet_hours, while phone alerts and work news speak only inside their
// voice_hours - so the settings show one range and write its complement to the other two.
import type { SettingsForm } from './types.ts';

const RANGE = /^\s*(\d{1,2}):(\d{2})\s*-\s*(\d{1,2}):(\d{2})\s*$/;

export function validRange(spec: string): boolean {
  const match = RANGE.exec(spec);
  if (!match) return false;
  const [, fromHour, fromMinute, toHour, toMinute] = match.map(Number);
  return fromHour < 24 && fromMinute < 60 && toHour < 24 && toMinute < 60;
}

// "22:00-07:00" -> "07:00-22:00"; anything else (empty = never quiet) -> "".
export function invertRange(spec: string): string {
  const match = RANGE.exec(spec);
  if (!match || !validRange(spec)) return '';
  const pad = (hours: string, minutes: string) => `${hours.padStart(2, '0')}:${minutes}`;
  return `${pad(match[3], match[4])}-${pad(match[1], match[2])}`;
}

// What the settings show: the mail's quiet hours, or the complement of the news' speaking hours.
export function quietHours(form: SettingsForm): string {
  if (validRange(form.mail.quiet_hours)) return form.mail.quiet_hours.trim();
  return invertRange(form.news.voice_hours) || invertRange(form.ha.phone.voice_hours);
}

export function setQuietHours(form: SettingsForm, quiet: string): SettingsForm {
  const speak = invertRange(quiet);
  return {
    ...form,
    mail: { ...form.mail, quiet_hours: validRange(quiet) ? quiet.trim() : '' },
    news: { ...form.news, voice_hours: speak },
    ha: { ...form.ha, phone: { ...form.ha.phone, voice_hours: speak } },
  };
}

// The speech rate as three words instead of an edge-tts percentage.
export const RATES: [string, string][] = [
  ['slow', '+0%'],
  ['normal', '+15%'],
  ['fast', '+30%'],
];

export function rateKey(rate: string): string {
  return RATES.find(([, value]) => value === rate.trim())?.[0] ?? 'custom';
}
