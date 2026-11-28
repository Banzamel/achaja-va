import { describe, expect, it } from 'vitest';
import { backdropBox, quickRequest, uiScale } from '../../../src/core/look/look';

describe('look', () => {
  it('scales for 2K and 4K, a fixed setting wins', () => {
    expect(uiScale(1600, 1, 'auto')).toBe(1);
    expect(uiScale(1920, 1, 'auto')).toBe(1);
    expect(uiScale(2560, 1, 'auto')).toBe(1.25);
    expect(uiScale(3840, 1, 'auto')).toBe(1.75);
    // 4K with Windows at 150%: the page sees 2560 px and adds only the rest
    expect(uiScale(2560, 1.5, 'auto')).toBe(1.17);
    // 4K at 200% or a laptop at 125%: Windows already did it
    expect(uiScale(1920, 2, 'auto')).toBe(1);
    expect(uiScale(1536, 1.25, 'auto')).toBe(1);
    expect(uiScale(3840, 1, '1.1')).toBe(1.1);
  });

  it('lines the picture up with the desktop behind the window', () => {
    const box = backdropBox({ winX: 300, winY: 150, monX: 0, monY: 0, monW: 3840, monH: 2160, pxPerCss: 1.5 });
    expect(box).toEqual({ left: -200, top: -100, width: 2560, height: 1440 });
    // a second monitor to the right
    expect(backdropBox({ winX: 2000, winY: 0, monX: 1920, monY: 0, monW: 1920, monH: 1080, pxPerCss: 1 }).left).toBe(
      -80,
    );
  });

  it('turns spoken quick commands into requests', () => {
    expect(quickRequest({ label: 'Zadania', kind: 'say', text: ' Jakie mam zadania? ' })).toBe(
      'type:Jakie mam zadania?',
    );
    expect(quickRequest({ label: 'Pauza', kind: 'pause', text: '' })).toBeNull();
  });
});
