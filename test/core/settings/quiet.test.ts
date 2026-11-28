import { describe, expect, it } from 'vitest';
import { invertRange, quietHours, rateKey, setQuietHours, validRange } from '../../../src/core/settings/quiet';
import type { SettingsForm } from '../../../src/core/settings/types';

const form = (quiet: string, newsVoice: string) =>
  ({
    mail: { quiet_hours: quiet },
    news: { voice_hours: newsVoice },
    ha: { phone: { voice_hours: '08:00-22:00' } },
  }) as unknown as SettingsForm;

describe('quiet hours', () => {
  it('inverts ranges across midnight', () => {
    expect(invertRange('22:00-07:00')).toBe('07:00-22:00');
    expect(invertRange('7:30-21:00')).toBe('21:00-07:30');
    expect(invertRange('')).toBe('');
    expect(validRange('25:00-07:00')).toBe(false);
  });

  it('shows one range and writes all three', () => {
    expect(quietHours(form('', '08:00-20:00'))).toBe('20:00-08:00');
    expect(quietHours(form('23:00-06:00', '08:00-20:00'))).toBe('23:00-06:00');
    const updated = setQuietHours(form('', ''), '22:00-07:00');
    expect([updated.mail.quiet_hours, updated.news.voice_hours, updated.ha.phone.voice_hours]).toEqual([
      '22:00-07:00',
      '07:00-22:00',
      '07:00-22:00',
    ]);
    const off = setQuietHours(form('22:00-07:00', ''), '');
    expect([off.mail.quiet_hours, off.news.voice_hours]).toEqual(['', '']);
  });

  it('names the speech rate', () => {
    expect(rateKey('+15%')).toBe('normal');
    expect(rateKey('+7%')).toBe('custom');
  });
});
