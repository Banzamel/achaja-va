import { describe, expect, it } from 'vitest';
import { newsInOrder } from '../../../src/core/today/news.ts';

describe('newsInOrder', () => {
  it('keeps the newest items and lists them as the day goes', () => {
    const recent = [{ at: 30 }, { at: 50 }, { at: 10 }, { at: 40 }];
    expect(newsInOrder(recent, 3).map((x) => x.at)).toEqual([30, 40, 50]);
    expect(newsInOrder([], 3)).toEqual([]);
  });
});
