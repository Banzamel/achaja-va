import { describe, expect, it } from 'vitest';
import {
  connected,
  joinArgs,
  knownRows,
  localRows,
  otherRows,
  otherServers,
  splitArgs,
  stateOf,
} from '../../../src/core/integrations/groups';
import type { Integrations, McpServer } from '../../../src/core/integrations/types';

const server = (name: string, status: string, known: string | null, tools: string[] = []): McpServer => ({
  name,
  status,
  prefix: '',
  tools,
  known,
  claude_ai: name.startsWith('claude.ai '),
});

const data = (): Integrations => ({
  inventory: {
    at: 1,
    servers: [
      server('claude.ai Atlassian Rovo', 'needs-auth', 'atlassian'),
      server('claude.ai Atlassian MCP', 'connected', 'atlassian', ['getJiraIssue', 'searchConfluence']),
      server('claude.ai Canva', 'connected', null, ['x']),
      server('home-assistant', 'failed', null),
      server('plugin:tool', 'connected', null),
    ],
  },
  local: [
    {
      name: 'home-assistant',
      kind: 'http',
      url: 'http://ha',
      command: '',
      args: [],
      headers: [],
      env: [],
      enabled: true,
    },
    { name: 'off-one', kind: 'stdio', url: '', command: 'npx', args: [], headers: [], env: [], enabled: false },
  ],
  disabled: [],
  connect_url: 'https://claude.ai/settings/connectors',
});

describe('integrations rows', () => {
  it('lists every known connector, a connected server winning', () => {
    const rows = knownRows(data().inventory.servers);
    expect(rows.map((r) => r.key)).toEqual(['gmail', 'calendar', 'atlassian', 'slack', 'figma']);
    expect(rows.find((r) => r.key === 'atlassian')).toMatchObject({ state: 'ok', tools: 2 });
    expect(rows.find((r) => r.key === 'slack')?.state).toBe('absent');
    expect(connected(data(), 'atlassian')).toBe(true);
    expect(connected(null, 'atlassian')).toBe(false);
    expect(knownRows([server('claude.ai Slack', 'disabled', 'slack')], ['claude.ai Slack'])[3]).toMatchObject({
      state: 'off',
      server: 'claude.ai Slack',
    });
  });

  it('joins own servers with what Claude Code reports', () => {
    const rows = localRows(data());
    expect(rows[0].state).toBe('error');
    expect(rows[1].state).toBe('off');
  });

  it('keeps the other connectors and plugin servers apart', () => {
    expect(otherServers(data()).map((s) => s.name)).toEqual(['claude.ai Canva', 'plugin:tool']);
    const off = otherRows({ ...data(), disabled: ['claude.ai Canva', 'claude.ai Linear'] });
    expect(off.map((r) => [r.name, r.state, r.off])).toEqual([
      ['claude.ai Canva', 'off', true],
      ['plugin:tool', expect.any(String), false],
      ['claude.ai Linear', 'off', true],
    ]);
    expect(stateOf('needs-auth')).toBe('auth');
    expect(stateOf(undefined)).toBe('absent');
  });

  it('splits and joins stdio arguments with quotes', () => {
    expect(splitArgs(`-y @scope/server "C:\\my dir" 'a b'`)).toEqual(['-y', '@scope/server', 'C:\\my dir', 'a b']);
    expect(joinArgs(['-y', 'a b'])).toBe('-y "a b"');
  });
});
