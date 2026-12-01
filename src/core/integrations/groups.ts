// The Integrations page's rows: the connectors Achaja has features for (always listed, so a missing
// one shows "connect"), the other claude.ai connectors, the user's own servers with what Claude
// Code says about them, and plugins' servers.
import type { Integrations, LocalServer, McpServer } from './types.ts';

export const KNOWN = [
  { key: 'gmail', label: 'Gmail' },
  { key: 'calendar', label: 'Google Calendar' },
  { key: 'atlassian', label: 'Jira · Confluence' },
  { key: 'slack', label: 'Slack' },
  { key: 'figma', label: 'Figma' },
] as const;

export type State = 'ok' | 'auth' | 'off' | 'error' | 'absent';

export function stateOf(status: string | undefined): State {
  if (!status) return 'absent';
  if (status === 'connected') return 'ok';
  if (status === 'needs-auth') return 'auth';
  if (status === 'disabled') return 'off';
  return status === 'pending' ? 'auth' : 'error';
}

export interface KnownRow {
  key: string;
  label: string;
  state: State;
  tools: number;
  // the server's name (for switching it off in Achaja), null when the account has none
  server: string | null;
}

// One row per known connector; of two servers of one kind (Atlassian MCP and Rovo) the connected
// one counts.
export function knownRows(servers: McpServer[], disabled: string[] = []): KnownRow[] {
  return KNOWN.map(({ key, label }) => {
    const mine = servers.filter((server) => server.known === key);
    const off = mine.find((server) => disabled.includes(server.name));
    const best = mine.find((server) => server.status === 'connected') ?? off ?? mine[0];
    const anyConnected = mine.some((server) => server.status === 'connected');
    const state: State = off && !anyConnected ? 'off' : stateOf(best?.status);
    return { key, label, state, tools: best?.tools.length ?? 0, server: best?.name ?? null };
  });
}

export interface LocalRow {
  server: LocalServer;
  state: State;
  tools: number;
}

export function localRows(data: Integrations): LocalRow[] {
  return data.local.map((server) => {
    const seen = data.inventory.servers.find((other) => !other.claude_ai && other.name === server.name);
    let state: State = 'off';
    if (server.enabled) state = seen ? stateOf(seen.status) : 'absent';
    return { server, state, tools: seen?.tools.length ?? 0 };
  });
}

// claude.ai connectors without an Achaja feature, and servers of plugins (not in .mcp.json).
export function otherServers(data: Integrations): McpServer[] {
  const local = new Set(data.local.map((server) => server.name));
  return data.inventory.servers.filter((server) => {
    if (!server.claude_ai) return !local.has(server.name);
    return !server.known || !KNOWN.some((known) => known.key === server.known);
  });
}

export interface OtherRow {
  name: string;
  state: State;
  tools: number;
  off: boolean;
}

// The other servers with their switch: one switched off in Achaja stays listed (also when Claude
// Code no longer reports it), so it can be switched back on.
export function otherRows(data: Integrations): OtherRow[] {
  const rows = otherServers(data).map((server) => {
    const off = data.disabled.includes(server.name);
    return {
      name: server.name,
      state: off ? ('off' as const) : stateOf(server.status),
      tools: server.tools.length,
      off,
    };
  });
  const seen = new Set([
    ...data.inventory.servers.map((server) => server.name),
    ...data.local.map((server) => server.name),
  ]);
  for (const name of data.disabled) if (!seen.has(name)) rows.push({ name, state: 'off', tools: 0, off: true });
  return rows;
}

export function connected(data: Integrations | null, key: string): boolean {
  return !!data && knownRows(data.inventory.servers).some((row) => row.key === key && row.state === 'ok');
}

export function emptyServer(): LocalServer {
  return { name: '', kind: 'http', url: '', command: '', args: [], headers: [], env: [], enabled: true };
}

// One argument: double-quoted, single-quoted or a bare word.
const ARGUMENT = /"([^"]*)"|'([^']*)'|(\S+)/g;

// "a b 'c d'" -> ["a", "b", "c d"]: the arguments field of a stdio server.
export function splitArgs(line: string): string[] {
  return [...line.matchAll(ARGUMENT)].map((match) => match[1] ?? match[2] ?? match[3] ?? '');
}

export function joinArgs(args: string[]): string {
  return args.map((arg) => (/\s/.test(arg) ? `"${arg}"` : arg)).join(' ');
}
