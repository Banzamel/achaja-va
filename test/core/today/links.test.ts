import { describe, expect, it } from 'vitest';
import { linksIn, readable } from '../../../src/core/today/links';

describe('message links', () => {
  it('finds Slack and bare https links once, without trailing punctuation', () => {
    const text =
      'Zobacz <https://docs.example.com/plan|plan 2027> i https://jira.example.com/browse/A-1. Też https://docs.example.com/plan, http://old.example.com';
    expect(linksIn(text)).toEqual([
      { url: 'https://docs.example.com/plan', label: 'plan 2027' },
      { url: 'https://jira.example.com/browse/A-1', label: 'jira.example.com/browse/A-1' },
    ]);
  });

  it('writes Slack links as their labels', () => {
    expect(readable('Zobacz <https://x.example.com|plan> i <https://y.example.com>')).toBe(
      'Zobacz plan i https://y.example.com',
    );
  });
});
