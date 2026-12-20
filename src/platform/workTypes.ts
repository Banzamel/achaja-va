// Data of the newer work features: what waits for me in Jira, the agents' conversations and the
// Most (the hidden forum with the user's other Achaja installs).
// A Jira issue where someone waits for me, from its dossier in the knowledge base.
export interface WaitingIssue {
  key: string;
  title: string;
  url: string;
  waiting: string;
  next: string;
}
// One conversation of an agent (claude --resume <id>), newest first.
export interface AgentConversation {
  id: string;
  started: number;
  last: number;
  first: string;
  latest: string;
  runs: number;
}
// The Most: the hidden forum with the user's other Achaja installs (state\bridge.json).
export interface BridgeStatus {
  enabled: boolean;
  name: string;
  members: string[];
  unread: number;
  reading: boolean;
  reading_from: string;
  last_read_at: number;
  last_change_at: number;
  error: string;
}
