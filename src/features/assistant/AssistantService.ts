// The main window's assistant state: polls the native side every 300 ms (the listener, the Claude
// console, the session's work, new log lines, notes and chat messages), turns it into the shown
// state, and opens the Terminal tab (with a note and a spoken hint) when Claude waits for a choice.
// Settings are a view of this window too: the first run and `--settings` start on it. A new
// conversation (/clear, however it was asked for) empties the chat once Claude confirms it.
import { CLEAR_ROLE, appendMessages, toMessage } from '../../core/assistant/messages.ts';
import { stateKey } from '../../core/assistant/stateKey.ts';
import { threadPrompt } from '../../core/assistant/threads.ts';
import type { Message, StateKey, Tick } from '../../core/assistant/types.ts';
import { commands, onEvent, type AppInfo } from '../../platform/index.ts';
import type { I18nService } from '../../shared/i18n/I18nService.ts';
import { Store } from '../../shared/lib/Store.ts';

export type TabKey = 'chat' | 'tasks' | 'term' | 'agents' | 'plan' | 'claude' | 'log' | 'settings';

export interface AssistantState {
  info: AppInfo | null;
  tick: Tick | null;
  key: StateKey;
  messages: Message[];
  logs: string[];
  tab: TabKey;
}

const POLL_MS = 300;
// The Log tab keeps the newest lines only, so a long session does not grow the window's memory.
const MAX_LOG_LINES = 3000;
// The listener tries /clear twice and waits for Claude's confirmation each time.
const CLEAR_TIMEOUT_MS = 25_000;
const CLEAR_COMMAND = '/clear';
// What the window says when the listener reports a problem (the Terminal tab comes up with it).
const PROBLEM_NOTES: Record<string, string> = {
  rec_failed: 'note.rec_failed',
  send_failed: 'note.send_failed',
};

export class AssistantService {
  readonly store = new Store<AssistantState>({
    info: null,
    tick: null,
    key: 'start',
    messages: [],
    logs: [],
    tab: 'chat',
  });
  private feedAfter = 0;
  private chatOffset = 0;
  private dialogSeen = false;
  private timer = 0;
  private clearTimer = 0;

  constructor(private readonly i18n: I18nService) {}

  async start(info: AppInfo) {
    const [lines, offset] = await commands.chatHistory();
    this.chatOffset = offset;
    this.store.set({ info, messages: appendMessages([], lines.map(toMessage)) });
    if (info.first_run || info.open_settings) this.setTab('settings');
    await onEvent('achaja://open-settings', () => this.setTab('settings'));
    await onEvent('achaja://open-terminal', () => this.setTab('term'));
    this.timer = window.setInterval(() => void this.poll(), POLL_MS);
  }

  stop() {
    window.clearInterval(this.timer);
  }

  setTab(tab: TabKey) {
    this.store.set({ tab });
    void commands.setTerminalOpen(tab === 'term');
  }

  note(text: string) {
    this.store.set((state) => ({ messages: appendMessages(state.messages, [{ kind: 'note', body: text }]) }));
  }

  private noteText(text: string): string {
    return text.startsWith('@') ? this.i18n.t(`note.${text.slice(1)}`) : text;
  }

  private async poll() {
    let tick: Tick;
    try {
      tick = await commands.tick(this.feedAfter, this.chatOffset);
    } catch {
      return;
    }
    this.chatOffset = tick.chat_offset;
    const last = tick.feed[tick.feed.length - 1];
    if (last) this.feedAfter = last.seq;
    const key = stateKey(tick);
    const notes: Message[] = tick.feed
      .filter((entry) => entry.kind === 'note')
      .map((entry) => ({ kind: 'note', body: this.noteText(entry.text) }));
    const logs = tick.feed.filter((entry) => entry.kind === 'log').map((entry) => entry.text);
    const cleared = tick.chat.map((line) => line.role).lastIndexOf(CLEAR_ROLE);
    const chat = tick.chat.slice(cleared + 1).map(toMessage);
    if (cleared >= 0) this.confirmCleared();
    this.store.set((state) => ({
      tick,
      key,
      messages: appendMessages(cleared >= 0 ? [this.clearedNote()] : state.messages, [...chat, ...notes]),
      logs: logs.length ? state.logs.concat(logs).slice(-MAX_LOG_LINES) : state.logs,
    }));
    this.watchDialog(key, tick);
  }

  // A choice window in the console (e.g. a new MCP server at start): without an answer Achaja
  // can neither record nor reply, so the Terminal tab comes up once per dialog.
  private watchDialog(key: StateKey, tick: Tick) {
    const problem = tick.problem;
    if (key !== 'dialog' && !problem) {
      this.dialogSeen = false;
      return;
    }
    if (this.dialogSeen) return;
    this.dialogSeen = true;
    this.setTab('term');
    this.note(this.i18n.t((problem && PROBLEM_NOTES[problem]) || 'note.dialog'));
    const waiting = tick.work === 'waiting' && tick.work_kind === 'permission_prompt';
    if (key === 'dialog' && !waiting) void commands.request(`say:${this.i18n.t('note.dialog_say')}`);
  }

  request(action: string) {
    if (action.trim() === `type:${CLEAR_COMMAND}`) return this.newConversation();
    void commands.request(action);
  }

  // A reply under a message: Achaja's answer comes to the same thread, not to the conversation.
  reply(thread: string, text: string) {
    void commands.request(`type:${threadPrompt(thread, text)}`);
  }

  // /clear in the Claude session: the next question starts without the earlier context, so it
  // costs fewer tokens. The chat empties when Claude confirms (poll); without that, a note says so.
  newConversation() {
    void commands.request('clear');
    window.clearTimeout(this.clearTimer);
    this.clearTimer = window.setTimeout(() => this.note(this.i18n.t('note.clear_failed')), CLEAR_TIMEOUT_MS);
  }

  private confirmCleared() {
    window.clearTimeout(this.clearTimer);
  }

  private clearedNote(): Message {
    return { kind: 'note', body: this.i18n.t('note.new_conversation') };
  }

  talk() {
    this.request(this.store.get().tick?.state === 'recording' ? 'send' : 'record');
  }

  toggleVoice() {
    const muted = this.store.get().tick?.muted ?? false;
    void commands.setMuted(!muted);
  }

  togglePause() {
    const paused = this.store.get().tick?.paused ?? false;
    void commands.setPaused(!paused);
  }
}
