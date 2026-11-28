// One "quiet hours" for everything Achaja says by itself. config.json keeps three: mail reports
// stay silent in mail.quiet_hours, while phone alerts and work news speak only inside their
// voice_hours - so the settings show one range and write its complement to the other two.
import type { SettingsForm } from './types.ts';

const RANGE = /^\s*(\d{1,2}):(\d{2})\s*-\s*(\d{1,2}):(\d{2})\s*$/;

export function validRange(spec: string): boolean {
  const m = RANGE.exec(spec);
  return !!m && Number(m[1]) < 24 && Number(m[2]) < 60 && Number(m[3]) < 24 && Number(m[4]) < 60;
}

// "22:00-07:00" -> "07:00-22:00"; anything else (empty = never quiet) -> "".
export function invertRange(spec: string): string {
  const m = RANGE.exec(spec);
  if (!m || !validRange(spec)) return '';
  const pad = (h: string, mm: string) => `${h.padStart(2, '0')}:${mm}`;
  return `${pad(m[3], m[4])}-${pad(m[1], m[2])}`;
}

// What the settings show: the mail's quiet hours, or the complement of the news' speaking hours.
export function quietHours(f: SettingsForm): string {
  if (validRange(f.mail.quiet_hours)) return f.mail.quiet_hours.trim();
  return invertRange(f.news.voice_hours) || invertRange(f.ha.phone.voice_hours);
}

export function setQuietHours(f: SettingsForm, quiet: string): SettingsForm {
  const speak = invertRange(quiet);
  return {
    ...f,
    mail: { ...f.mail, quiet_hours: validRange(quiet) ? quiet.trim() : '' },
    news: { ...f.news, voice_hours: speak },
    ha: { ...f.ha, phone: { ...f.ha.phone, voice_hours: speak } },
  };
}

// The speech rate as three words instead of an edge-tts percentage.
export const RATES: [string, string][] = [
  ['slow', '+0%'],
  ['normal', '+15%'],
  ['fast', '+30%'],
];

export function rateKey(rate: string): string {
  return RATES.find(([, v]) => v === rate.trim())?.[0] ?? 'custom';
}
