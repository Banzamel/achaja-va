import { describe, expect, it } from 'vitest';
import { inlineParts } from '../../../src/core/assistant/inline';

describe('inlineParts', () => {
  it('splits bold and code out of the text', () => {
    expect(inlineParts('Agent **migracja-bazy** w `payments-api`.')).toEqual([
      { kind: 'text', text: 'Agent ' },
      { kind: 'bold', text: 'migracja-bazy' },
      { kind: 'text', text: ' w ' },
      { kind: 'code', text: 'payments-api' },
      { kind: 'text', text: '.' },
    ]);
  });

  it('leaves plain text and lone stars alone', () => {
    expect(inlineParts('2 * 3 = 6')).toEqual([{ kind: 'text', text: '2 * 3 = 6' }]);
    expect(inlineParts('')).toEqual([]);
  });
});
