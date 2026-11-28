// The Integrations page's rows: the connectors Achaja has features for (always listed, so a missing
// one shows "connect"), the other claude.ai connectors, the user's own servers with what Claude
// Code says about them, and plugins' servers.
import type { Integrations, LocalServer, McpServer } from './types.ts';

export const KNOWN = [
  { key: 'gmail', label: 'Gmail' },
  { key: 'calendar', label: 'Google Calendar' },
  { key: 'atlassian', label: 'Jira · Confluence' },
  { key: 'slack', label: 'Slack' },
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
    const mine = servers.filter((s) => s.known === key);
    const off = mine.find((s) => disabled.includes(s.name));
    const best = mine.find((s) => s.status === 'connected') ?? off ?? mine[0];
    const state: State = off && !mine.some((s) => s.status === 'connected') ? 'off' : stateOf(best?.status);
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
    const seen = data.inventory.servers.find((s) => !s.claude_ai && s.name === server.name);
    const state: State = !server.enabled ? 'off' : seen ? stateOf(seen.status) : 'absent';
    return { server, state, tools: seen?.tools.length ?? 0 };
  });
}

// claude.ai connectors without an Achaja feature, and servers of plugins (not in .mcp.json).
export function otherServers(data: Integrations): McpServer[] {
  const local = new Set(data.local.map((s) => s.name));
  return data.inventory.servers.filter((s) =>
    s.claude_ai ? !s.known || !KNOWN.some((k) => k.key === s.known) : !local.has(s.name),
  );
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
  const rows = otherServers(data).map((s) => {
    const off = data.disabled.includes(s.name);
    return { name: s.name, state: off ? ('off' as const) : stateOf(s.status), tools: s.tools.length, off };
  });
  const seen = new Set([...data.inventory.servers.map((s) => s.name), ...data.local.map((s) => s.name)]);
  for (const name of data.disabled) if (!seen.has(name)) rows.push({ name, state: 'off', tools: 0, off: true });
  return rows;
}

export function connected(data: Integrations | null, key: string): boolean {
  return !!data && knownRows(data.inventory.servers).some((r) => r.key === key && r.state === 'ok');
}

export function emptyServer(): LocalServer {
  return { name: '', kind: 'http', url: '', command: '', args: [], headers: [], env: [], enabled: true };
}

// "a b 'c d'" -> ["a", "b", "c d"]: the arguments field of a stdio server.
export function splitArgs(line: string): string[] {
  const out: string[] = [];
  const re = /"([^"]*)"|'([^']*)'|(\S+)/g;
  for (let m = re.exec(line); m; m = re.exec(line)) out.push(m[1] ?? m[2] ?? m[3] ?? '');
  return out;
}

export function joinArgs(args: string[]): string {
  return args.map((a) => (/\s/.test(a) ? `"${a}"` : a)).join(' ');
}
