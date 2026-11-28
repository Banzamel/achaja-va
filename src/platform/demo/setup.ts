// Demo settings, integrations, look and the Claude account: everything connected and filled in.
const day = 86400;
const now = () => Date.now() / 1000;
const say = (label: string, text: string) => ({ label, kind: 'say', text });
const act = (label: string, kind: string) => ({ label, kind, text: '' });
const totals = (count: number, tokens: number, cost: number) => ({
  count, errors: 1, tokens: { input: tokens * 0.2, output: tokens * 0.1, cache_read: tokens * 0.6, cache_5m: tokens * 0.07, cache_1h: tokens * 0.03 }, cost, avg_ms: 4200, p90_ms: 9800,
});
const row = (key: string, count: number, tokens: number, cost: number) => ({ key, count, errors: 0, tokens, cost, avg_ms: 3900 });
const server = (name: string, known: string | null, tools: string[], status = 'connected') => ({ name, status, prefix: `mcp__${name.replace(/\W+/g, '_')}__`, tools, known, claude_ai: name.startsWith('claude.ai') });
const pair = (key: string, secret: boolean) => ({ key, value: secret ? '' : 'https://ha.local:8123', secret, has_value: true });

const form = () => ({
  language: 'pl', model: 'sonnet', effort: 'low', theme: 'auto',
  app: { update_check: true, update_install_on_quit: true, close_to_tray: true, show_console_on_prompt: false },
  voice: { microphone: 'Słuchawki (JBL TUNE510BT)', local_device: 'Słuchawki (JBL TUNE510BT)', rate: '+15%', cast_enabled: true, cast_name: 'Salon', cast_host: '192.168.1.40', default_cast: false },
  project_roots: ['C:\\projekty\\payments-api', 'C:\\projekty\\web-panel', 'D:\\praca\\infra'],
  ha: { enabled: true, url: 'http://homeassistant.local:8123', token: '', has_token: true, phone: { enabled: true, notify_service: 'mobile_app_pixel_8', push: true, voice: true, silent_override: true, voice_hours: '07:00-20:00', gmail: true, imap: true, calendar: true, calendar_minutes: 15 } },
  mail: {
    enabled: true, important_hint: '', quiet_hours: '', delete_after_days: 7, important_senders: '', ignored_senders: '', digest_at: '', announce: [],
    accounts: [
      { key: 'firma', name: 'Firma', user: 'jan.kowalski@firma.example', host: 'imap.firma.example', port: 993, security: 'ssl', display_name: 'Jan Kowalski', signature: '', password: '', has_password: true },
      { key: 'prywatne', name: 'Prywatne', user: 'jan@poczta.example', host: 'imap.poczta.example', port: 993, security: 'ssl', display_name: 'Jan', signature: '', password: '', has_password: true },
    ],
  },
  news: { enabled: true, jira: true, jira_minutes: 15, slack: true, slack_minutes: 5, slack_dm: true, slack_mentions: true, slack_channels: '#zespol-backend, #wdrozenia, #obiady', voice: true, phone: true, voice_hours: '08:00-20:00', work_hours: '08:00-18:00', work_days_only: true, morning: true, morning_at: '08:00' },
  look: { background: 'space', background_image: '', ui_scale: 'auto', fullscreen: true, quick_actions: [] },
  autostart: true,
  editing: true,
});

export function demoSetup(): Record<string, (a: Record<string, unknown>) => unknown> {
  return {
    app_info: () => ({ version: '0.16.1', language: 'pl', theme: 'auto', hint_words: { end: 'koniec', cancel: 'anuluj', clear: 'wyczyść' }, data: 'P:\\Achaja\\data', first_run: false, open_settings: false }),
    settings_load: () => form(),
    look_info: () => ({
      background: 'space', stamp: '', ui_scale: 'auto', fullscreen: true,
      quick_actions: [say('Co nowego w pracy', 'x'), say('Poranny przegląd', 'x'), say('Moje zadania', 'x'), act('Zajęty', 'busy'), act('Wstrzymaj nasłuch', 'pause'), act('Pokaż konsolę', 'console')],
    }),
    integrations: () => ({
      inventory: {
        at: now() - 600,
        servers: [
          server('claude.ai Gmail', 'gmail', ['search_threads', 'get_thread', 'create_draft', 'send_message']),
          server('claude.ai Google Calendar', 'calendar', ['list_events', 'get_event', 'create_event']),
          server('claude.ai Atlassian MCP', 'atlassian', ['searchJiraIssuesUsingJql', 'getJiraIssue', 'searchConfluence', 'addOrEditJiraIssueComment']),
          server('claude.ai Slack', 'slack', ['slack_search_public_and_private', 'slack_read_channel', 'slack_send_message', 'slack_add_reaction']),
          server('claude.ai Google Drive', 'drive', [], 'needs-auth'),
          server('claude.ai Notion', null, ['search', 'fetch']),
          server('claude.ai Linear', null, ['list_issues', 'create_issue']),
          server('homeassistant', null, ['HassTurnOn', 'HassTurnOff', 'GetLiveContext']),
          server('postgres-staging', null, ['query'], 'failed'),
          server('plugin:github', null, ['create_pull_request', 'list_issues', 'get_file_contents']),
        ],
      },
      local: [
        { name: 'homeassistant', kind: 'http', url: 'http://homeassistant.local:8123/mcp_server/sse', command: '', args: [], headers: [pair('Authorization', true)], env: [], enabled: true },
        { name: 'postgres-staging', kind: 'stdio', url: '', command: 'npx', args: ['-y', '@modelcontextprotocol/server-postgres'], headers: [], env: [pair('DATABASE_URL', true)], enabled: true },
        { name: 'sentry', kind: 'http', url: 'https://mcp.sentry.dev/mcp', command: '', args: [], headers: [], env: [], enabled: false },
      ],
      disabled: ['claude.ai Linear'],
      connect_url: 'https://claude.ai/settings/connectors',
    }),
    claude_account: () => ({ email: 'jan.kowalski@firma.example', name: 'Jan Kowalski', org: 'Firma Sp. z o.o.', plan: 'Max', logged_in: true }),
    claude_stats: () => ({
      today: totals(146, 2_840_000, 7.42), week: totals(812, 15_300_000, 41.9), retries: 3,
      kinds: [row('session', 92, 1_600_000, 4.1), row('news', 38, 640_000, 1.6), row('job', 12, 480_000, 1.3), row('agent', 4, 120_000, 0.4)],
      models: [row('sonnet', 128, 2_300_000, 5.9), row('haiku', 14, 300_000, 0.4), row('opus', 4, 240_000, 1.1)],
      days: Array.from({ length: 7 }, (_, i) => ({ date: new Date((now() - (6 - i) * day) * 1000).toISOString().slice(0, 10), count: 80 + i * 13, tokens: 1_500_000 + i * 220_000, cost: 4 + i * 0.6 })),
      top: [{ kind: 'agent', name: 'migracja-bazy', session: 'a1', last: now() - 300, count: 3, tokens: 420_000, cost: 1.2 }, { kind: 'job', name: 'Wybór obiadu', session: 'b2', last: now() - 1800, count: 1, tokens: 38_000, cost: 0.1 }],
    }),
    claude_projects: () => ({
      projects: [
        { id: 'P--Achaja-data', path: 'P:\\Achaja\\data', size: 48_000_000, sessions: 31, last: now() - 60 },
        { id: 'C--projekty-payments-api', path: 'C:\\projekty\\payments-api', size: 112_000_000, sessions: 54, last: now() - 900 },
        { id: 'C--projekty-web-panel', path: 'C:\\projekty\\web-panel', size: 23_000_000, sessions: 12, last: now() - 3 * day },
      ],
      total: 183_000_000,
    }),
    claude_sessions: () => [
      { id: 's1', title: 'Migracja tabeli partnerów', messages: 84, size: 2_100_000, mtime: now() - 300, active: true, current: false, agent: 'migracja-bazy' },
      { id: 's2', title: 'Zwroty częściowe 502', messages: 140, size: 3_900_000, mtime: now() - 2 * day, active: false, current: false, agent: '' },
    ],
    audio_devices: () => ({ input: ['Słuchawki (JBL TUNE510BT)', 'Mikrofon (SM900)'], output: ['Słuchawki (JBL TUNE510BT)', 'Głośniki (Realtek)'] }),
    model_status: () => null,
    cast_discover: () => [{ name: 'Salon', host: '192.168.1.40', model: 'Nest Audio' }],
  };
}
