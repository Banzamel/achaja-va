import { describe, expect, it } from 'vitest';
import { hueOf, initials } from '../../../src/core/today/hue';

describe('colours and initials of names', () => {
  it('gives a name always the same hue', () => {
    expect(hueOf('MRKT')).toBe(hueOf('MRKT'));
    expect(hueOf('MRKT')).toBeGreaterThanOrEqual(0);
    expect(hueOf('MRKT')).toBeLessThan(360);
  });

  it('takes initials without the channel', () => {
    expect(initials('Jakub Chudarek #it-api-support')).toBe('JC');
    expect(initials('LEG-3616')).toBe('LE');
    expect(initials('')).toBe('?');
  });
});
