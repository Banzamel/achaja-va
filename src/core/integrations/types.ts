// The account's MCP servers as the native side reports them (connectors/inventory.rs) and the
// user's own servers of .mcp.json (connectors/local.rs). Secrets never come back: has_value says
// one is saved, and an empty value on save keeps it.

export interface McpServer {
  name: string;
  status: string;
  prefix: string;
  tools: string[];
  known: string | null;
  claude_ai: boolean;
}

export interface Pair {
  key: string;
  value: string;
  secret: boolean;
  has_value: boolean;
}

export type LocalKind = 'http' | 'sse' | 'stdio';

export interface LocalServer {
  name: string;
  kind: LocalKind;
  url: string;
  command: string;
  args: string[];
  headers: Pair[];
  env: Pair[];
  enabled: boolean;
}

export interface Integrations {
  inventory: { at: number; servers: McpServer[] };
  local: LocalServer[];
  disabled: string[];
  connect_url: string;
}
