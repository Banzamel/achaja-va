// Pure helpers of the Settings view: its pages, the phone notification mode, a new account,
// the port that follows the encryption, and the summary of the first-run wizard.
import type { AccountForm, PageKey, SettingsForm } from './types.ts';

// Editing existing settings shows sections; the first run walks through them with a summary.
export function pages(editing: boolean): PageKey[] {
  const list: PageKey[] = ['general', 'integrations', 'notifications'];
  return editing ? list : [...list, 'summary'];
}

export type PhoneMode = 'both' | 'push' | 'voice';

export function phoneMode(phone: { push: boolean; voice: boolean }): PhoneMode {
  if (!phone.voice) return 'push';
  if (!phone.push) return 'voice';
  return 'both';
}

export function setPhoneMode(mode: PhoneMode): { push: boolean; voice: boolean } {
  return { push: mode !== 'voice', voice: mode !== 'push' };
}

// The standard IMAP ports: with TLS from the start, and plain (or STARTTLS).
const IMAP_SSL_PORT = 993;
const IMAP_PORT = 143;

export function newAccount(): AccountForm {
  return {
    key: '',
    name: '',
    user: '',
    host: '',
    port: IMAP_SSL_PORT,
    security: 'ssl',
    display_name: '',
    signature: '',
    password: '',
    has_password: false,
  };
}

export function portFor(security: string): number {
  return security === 'ssl' ? IMAP_SSL_PORT : IMAP_PORT;
}

// An account can be saved once it has a server and an address; its name defaults to the address.
export function finishAccount(account: AccountForm): AccountForm | null {
  if (!account.host.trim() || !account.user.trim()) return null;
  const name = account.name.trim() || account.user.trim();
  return { ...account, name, has_password: account.has_password || account.password !== '' };
}

export interface SummaryWords {
  language: string;
  model: string;
  mic: string;
  out: string;
  cast: string;
  roots: string;
  accounts: string;
  mailOff: string;
  ha: string;
  off: string;
  systemDefault: string;
}

// The summary lines (texts with {} filled in by the caller's words).
export function summaryLines(form: SettingsForm, words: SummaryWords, languageName: string): string[] {
  const device = (name: string) => name || words.systemDefault;
  const accounts = form.mail.accounts.map((account) => account.name || account.user);
  return [
    `${words.language}: ${languageName} · ${words.model}: ${form.model} / ${form.effort}`,
    words.mic.replace('{}', device(form.voice.microphone)),
    words.out.replace('{}', device(form.voice.local_device)),
    words.cast.replace('{}', form.voice.cast_enabled ? `${form.voice.cast_name} (${form.voice.cast_host})` : words.off),
    words.roots.replace('{}', form.project_roots.join(', ') || '—'),
    form.mail.enabled && accounts.length ? words.accounts.replace('{}', accounts.join(', ')) : words.mailOff,
    words.ha.replace('{}', form.ha.enabled ? form.ha.url : words.off),
  ];
}

// The part of a device name config.json keeps; the list shows it as the full matching name.
export function matchDevice(wanted: string, names: string[]): string {
  if (!wanted) return '';
  return names.find((name) => name.toLowerCase().includes(wanted.toLowerCase())) ?? wanted;
}

// The results of a test, one line each: ✓ or ✗ and the description.
export function resultsText(results: [boolean, string][]): string {
  return results.map(([ok, text]) => `${ok ? '✓' : '✗'} ${text}`).join('\n');
}
