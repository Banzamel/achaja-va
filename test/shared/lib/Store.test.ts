import { describe, expect, it } from 'vitest';
import { Store } from '../../../src/shared/lib/Store';

describe('Store', () => {
  it('replaces state and notifies subscribers', () => {
    const store = new Store({ a: 1, b: 'x' });
    let calls = 0;
    const stop = store.subscribe(() => calls++);
    const before = store.get();
    store.set({ a: 2 });
    store.set((state) => ({ b: `${state.b}y` }));
    expect(store.get()).toEqual({ a: 2, b: 'xy' });
    expect(store.get()).not.toBe(before);
    stop();
    store.set({ a: 3 });
    expect(calls).toBe(2);
  });
});
