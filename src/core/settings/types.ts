import type { Background, Profile, QuickAction, Style } from '../look/look.ts';

// The settings form as the native side reads and writes it (passwords and the HA token are never
// sent to the window: has_password / has_token say one is saved; an empty field keeps it).

export interface AccountForm {
  key: string;
  name: string;
  user: string;
  host: string;
  port: number;
  security: string;
  display_name: string;
  signature: string;
  password: string;
  has_password: boolean;
}

export interface SettingsForm {
  language: string;
  model: string;
  effort: string;
  theme: string;
  app: {
    update_check: boolean;
    update_install_on_quit: boolean;
    show_console_on_prompt: boolean;
    own_claude_account: boolean;
  };
  voice: {
    microphone: string;
    local_device: string;
    rate: string;
    cast_enabled: boolean;
    cast_name: string;
    cast_host: string;
    default_cast: boolean;
  };
  project_roots: string[];
  ha: {
    enabled: boolean;
    url: string;
    token: string;
    has_token: boolean;
    phone: {
      enabled: boolean;
      notify_service: string;
      push: boolean;
      voice: boolean;
      silent_override: boolean;
      voice_hours: string;
      gmail: boolean;
      imap: boolean;
      calendar: boolean;
      calendar_minutes: number;
    };
  };
  mail: {
    enabled: boolean;
    important_hint: string;
    quiet_hours: string;
    delete_after_days: number;
    important_senders: string;
    ignored_senders: string;
    digest_at: string;
    announce: string[];
    accounts: AccountForm[];
  };
  news: NewsForm;
  look: LookForm;
  gmail: GmailForm;
  bridge: BridgeForm;
  autostart: boolean;
  editing: boolean;
}

// Gmail's tidying: label proposals and how filters are made (config.json "gmail").
export interface GmailForm {
  labels: boolean;
  filters: 'ask' | 'auto' | 'off';
}

// The Most: a shared folder through which this Achaja talks to the user's other installs.
export interface BridgeForm {
  enabled: boolean;
  folder: string;
  name: string;
}

// The window's look (config.json app.style, profile, background, background_image, ui_scale, quick_actions).
export interface LookForm {
  style: Style;
  profile: Profile;
  background: Background;
  background_image: string;
  background_dim: number;
  ui_scale: string;
  fullscreen: boolean;
  quick_actions: QuickAction[];
}

// Work news (config.json "news"); the chat note and the desktop notification are always on.
export interface NewsForm {
  enabled: boolean;
  jira: boolean;
  jira_minutes: number;
  // the knowledge base of my Jira issues: comments, files, Slack messages, a summary
  dossiers: boolean;
  slack: boolean;
  slack_minutes: number;
  // how often the Tasks board reads Jira and Confluence
  board_minutes: number;
  // Slack every minute in the working hours (near real time)
  slack_live: boolean;
  slack_dm: boolean;
  slack_mentions: boolean;
  slack_channels: string;
  voice: boolean;
  phone: boolean;
  voice_hours: string;
  work_hours: string;
  work_days_only: boolean;
  morning: boolean;
  morning_at: string;
}

export type PageKey = 'general' | 'integrations' | 'notifications' | 'summary';

export const LANGUAGES: Record<string, string> = { pl: 'polski', en: 'English' };
export const MODELS = ['sonnet', 'opus', 'haiku'];
export const EFFORTS = ['low', 'medium', 'high'];
export const THEMES = ['auto', 'light', 'dark'];
export const ANNOUNCE = ['important', 'threat', 'ad', 'spam'];
export const APP_FLAGS = [
  'update_check',
  'update_install_on_quit',
  'show_console_on_prompt',
  'own_claude_account',
] as const;
