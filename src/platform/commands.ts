// Typed calls of the native side's commands (src-tauri/src/commands). Errors come back as the
// native error's message (a string).
import { invoke } from '@tauri-apps/api/core';
import type { ChatLine, Tick } from '../core/assistant/types.ts';
import type { PlanRow } from '../core/plan/format.ts';
import type { Integrations, LocalServer } from '../core/integrations/types.ts';
import type { Look } from '../core/look/look.ts';
import type { AccountForm, SettingsForm } from '../core/settings/types.ts';
import type { Task } from '../core/tasks/board.ts';
import type { Dossier } from '../core/tasks/dossier.ts';
import type { AgentConversation, BridgeStatus, WaitingIssue } from './workTypes.ts';
import type { JiraBoard, JiraChange } from '../core/tasks/jira.ts';

export interface AppInfo {
  version: string;
  language: string;
  theme: string;
  hint_words: { end: string; cancel: string; clear: string };
  data: string;
  first_run: boolean;
  open_settings: boolean;
}
export interface AgentRow {
  name: string;
  working: boolean;
  minutes: number;
  finished_at: number;
}
export interface Account {
  email: string;
  name: string;
  org: string;
  plan: string;
  logged_in: boolean;
  own: boolean;
}
export interface UsageWindow {
  key: string;
  percent: number;
  resets_at: string | null;
  // dollars spent and the monthly limit, on a plan billed by money (key monthly_spend)
  spent?: number | null;
  limit?: number | null;
}
export interface Project {
  id: string;
  path: string;
  size: number;
  sessions: number;
  last: number;
}
export interface Session {
  id: string;
  title: string;
  messages: number;
  size: number;
  mtime: number;
  active: boolean;
  current: boolean;
  agent: string;
}
export interface Tokens {
  input: number;
  output: number;
  cache_read: number;
  cache_5m: number;
  cache_1h: number;
}
export interface StatTotals {
  count: number;
  errors: number;
  tokens: Tokens;
  cost: number;
  avg_ms: number;
  p90_ms: number;
}
export interface StatRow {
  key: string;
  count: number;
  errors: number;
  tokens: number;
  cost: number;
  avg_ms: number;
}
export interface StatDay {
  date: string;
  count: number;
  tokens: number;
  cost: number;
}
export interface StatTop {
  kind: string;
  name: string;
  session: string;
  last: number;
  count: number;
  tokens: number;
  cost: number;
}
export interface TokenStats {
  today: StatTotals;
  week: StatTotals;
  kinds: StatRow[];
  models: StatRow[];
  days: StatDay[];
  top: StatTop[];
  retries: number;
}
// One calendar event; end, about, people and link fill the details window (empty when unknown).
export interface CalendarEvent {
  title: string;
  start: string;
  location: string;
  end: string;
  about: string;
  people: string;
  link: string;
  // the event's page in Google Calendar (may be empty)
  url: string;
}
export interface PhoneOverview {
  enabled: boolean;
  gmail: boolean;
  gmail_status: string;
  accounts: number;
  imap: boolean;
  calendar: boolean;
  calendar_status: string;
  last_check: number;
  pending: number;
  next_event: CalendarEvent | null;
  upcoming: CalendarEvent[];
  events_today: CalendarEvent[];
  // yesterday to five days ahead, past events too, in order
  week: CalendarEvent[];
  mail_important: number;
  // today's important mail, newest first: who (title) and about what (text)
  mail_today: { title: string; text: string; at: number }[];
}
export interface NewsRecent {
  source: string;
  title: string;
  text: string;
  // the message as written (empty for older news and changes without text)
  original: string;
  // a Slack message's permalink (empty for Jira and older news)
  url: string;
  at: number;
  // the message's id (channel:ts), empty for Jira
  id: string;
  // the sender waits for an answer
  reply: boolean;
  urgency: 'high' | 'normal' | 'low';
  // a ready answer or the next step, written by the check (may be empty)
  suggestion: string;
}
export interface JiraIssue {
  key: string;
  title: string;
  due: string;
  status: string;
  priority: string;
  // the issue in the browser, empty while the site is not known yet
  url: string;
  // who mentioned me there and what they wrote; empty for one of my own open issues
  mention_by: string;
  mention_text: string;
}
export interface NewsOverview {
  enabled: boolean;
  jira: boolean;
  jira_status: string;
  slack: boolean;
  slack_status: string;
  morning: boolean;
  morning_at: string;
  last_check: number;
  recent: NewsRecent[];
  open_issues: JiraIssue[];
  quiet_from: string;
  work_hours: string;
  waiting: WaitingIssue[];
}
export interface Devices {
  input: string[];
  output: string[];
}
export interface Speaker {
  name: string;
  host: string;
  model: string;
}
export interface TrayTexts {
  show: string;
  talk: string;
  pause: string;
  resume: string;
  settings: string;
  quit: string;
}

export const commands = {
  appInfo: () => invoke<AppInfo>('app_info'),
  tick: (feedAfter: number, chatOffset: number) => invoke<Tick>('tick', { feedAfter, chatOffset }),
  chatHistory: () => invoke<[ChatLine[], number]>('chat_history'),
  request: (action: string) => invoke<void>('request', { action }),
  setPaused: (paused: boolean) => invoke<void>('set_paused', { paused }),
  setMuted: (muted: boolean) => invoke<void>('set_muted', { muted }),
  setTerminalOpen: (open: boolean) => invoke<void>('set_terminal_open', { open }),
  toggleConsole: () => invoke<void>('toggle_console'),
  repeatLast: () => invoke<void>('repeat_last'),
  restartListener: () => invoke<void>('restart_listener'),
  hideWindow: () => invoke<void>('hide_window'),
  trayTexts: (texts: TrayTexts) => invoke<void>('tray_texts', { texts }),
  quit: (installNow: boolean) => invoke<void>('quit', { installNow }),
  agentsList: () => invoke<AgentRow[]>('agents_list'),
  agentLog: (name: string) => invoke<[string, number]>('agent_log', { name }),
  agentStop: (name: string) => invoke<boolean>('agent_stop', { name }),
  agentRemove: (name: string) => invoke<void>('agent_remove', { name }),
  agentConversations: (name: string) => invoke<AgentConversation[]>('agent_conversations', { name }),
  agentSend: (name: string, text: string, session: string | null) =>
    invoke<void>('agent_send', { name, text, session }),
  agentConsole: (name: string, session: string | null) => invoke<void>('agent_console', { name, session }),
  bridgeStatus: () => invoke<BridgeStatus>('bridge_status'),
  planItems: () => invoke<PlanRow[]>('plan_items'),
  planDetail: (id: number) => invoke<[string, string | null] | null>('plan_detail', { id }),
  planRemove: (id: number) => invoke<number>('plan_remove', { id }),
  planRun: (id: number) => invoke<string>('plan_run', { id }),
  planPause: (id: number, paused: boolean) => invoke<void>('plan_pause', { id, paused }),
  tasksList: () => invoke<Task[]>('tasks_list'),
  tasksAdd: (title: string) => invoke<Task>('tasks_add', { title }),
  tasksUpdate: (task: Task) => invoke<Task>('tasks_update', { task }),
  tasksRemove: (id: number) => invoke<boolean>('tasks_remove', { id }),
  jiraBoard: () => invoke<JiraBoard>('jira_board'),
  jiraChange: (change: JiraChange) => invoke<void>('jira_change', { change }),
  issueDossier: (key: string) => invoke<Dossier | null>('issue_dossier', { key }),
  jiraBoardRefresh: () => invoke<void>('jira_board_refresh'),
  claudeAccount: () => invoke<Account>('claude_account'),
  claudeLogin: () => invoke<void>('claude_login'),
  claudeUsage: (cached: boolean) => invoke<UsageWindow[]>('claude_usage', { cached }),
  claudeStats: () => invoke<TokenStats>('claude_stats'),
  claudeProjects: () => invoke<{ projects: Project[]; total: number }>('claude_projects'),
  claudeSessions: (project: string) => invoke<Session[]>('claude_sessions', { project }),
  claudeDelete: (projects: string[], sessions: [string, string][]) =>
    invoke<{ freed: number; errors: string[]; kept: number }>('claude_delete', { projects, sessions }),
  claudeCleanPreview: (days: number) => invoke<[number, number, number]>('claude_clean_preview', { days }),
  claudeClean: (days: number) => invoke<number>('claude_clean', { days }),
  claudeOpenDir: (project: string | null) => invoke<void>('claude_open_dir', { project }),
  settingsLoad: () => invoke<SettingsForm>('settings_load'),
  settingsSave: (form: SettingsForm) => invoke<void>('settings_save', { form }),
  audioDevices: () => invoke<Devices>('audio_devices'),
  castDiscover: () => invoke<Speaker[]>('cast_discover'),
  mailTest: (row: AccountForm) => invoke<[boolean, string][]>('mail_test', { row }),
  haTest: (url: string, token: string) => invoke<[boolean, string]>('ha_test', { url, token }),
  haPhones: (url: string, token: string) => invoke<string[]>('ha_phones', { url, token }),
  phoneOverview: () => invoke<PhoneOverview>('phone_overview'),
  phoneConnectors: (refresh: boolean) => invoke<Record<string, string>>('phone_connectors', { refresh }),
  integrations: (refresh: boolean) => invoke<Integrations>('integrations', { refresh }),
  mcpSave: (server: LocalServer, old: string | null) => invoke<void>('mcp_save', { server, old }),
  mcpRemove: (name: string) => invoke<void>('mcp_remove', { name }),
  mcpEnable: (name: string, enabled: boolean) => invoke<void>('mcp_enable', { name, enabled }),
  connectorSwitch: (server: string, off: boolean) => invoke<void>('connector_switch', { server, off }),
  sessionRestart: () => invoke<void>('session_restart'),
  lookInfo: () => invoke<Look>('look_info'),
  setTheme: (theme: string) => invoke<void>('set_theme', { theme }),
  wallpaperBytes: () => invoke<ArrayBuffer>('wallpaper_bytes'),
  newsOverview: () => invoke<NewsOverview>('news_overview'),
  todayRefresh: () => invoke<void>('today_refresh'),
  modelStatus: (language: string) => invoke<string | null>('model_status', { language }),
  modelDownload: (name: string) => invoke<void>('model_download', { name }),
  editConfig: () => invoke<void>('edit_config'),
  backupNow: () => invoke<[string, number]>('backup_now'),
  openBackups: () => invoke<void>('open_backups'),
  openUrl: (url: string) => invoke<void>('open_url', { url }),
  updateCheck: () => invoke<void>('update_check'),
  updateInstall: () => invoke<void>('update_install'),
};

export function errorMessage(error: unknown): string {
  if (typeof error === 'string') return error;
  return error instanceof Error ? error.message : String(error);
}
