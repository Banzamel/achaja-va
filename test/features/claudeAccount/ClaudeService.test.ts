import { describe, expect, it, vi } from 'vitest';

vi.mock('../../../src/platform/index.ts', () => ({ commands: {}, errorMessage: (e: unknown) => String(e) }));

import { ClaudeService } from '../../../src/features/claudeAccount/ClaudeService';

const session = (id: string, current = false) => ({
  id,
  title: id,
  messages: 1,
  size: 1,
  mtime: 0,
  active: false,
  current,
  agent: '',
});

function withProject() {
  const service = new ClaudeService();
  service.store.set({ sessions: { data: [session('now', true), session('a'), session('b')] } });
  return service;
}

describe('picking Claude sessions to delete', () => {
  it('a ticked project shows its sessions ticked, except the current one', () => {
    const service = withProject();
    service.select('p:data');
    expect(service.ticked('s:data:a', false)).toBe(true);
    expect(service.ticked('s:data:now', true)).toBe(false);
  });

  it('unticking one session of a ticked project keeps the others ticked one by one', () => {
    const service = withProject();
    service.select('p:data');
    service.select('s:data:a');
    expect(service.store.get().selected).toEqual(['s:data:b']);
    expect(service.targets()).toEqual({ projects: [], sessions: [['data', 'b']] });
  });

  it('ticking the project replaces its single sessions', () => {
    const service = withProject();
    service.select('s:data:a');
    service.select('p:data');
    expect(service.store.get().selected).toEqual(['p:data']);
  });
});
