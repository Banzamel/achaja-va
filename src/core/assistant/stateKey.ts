// The one state shown in the window, from the listener, the session hooks and the console screen
// (the screen also sees choice dialogs the hooks do not report). The order is the priority.
import type { StateKey, Tick } from './types.ts';

export function isWaiting(tick: Pick<Tick, 'work' | 'work_kind'>): boolean {
  return tick.work === 'waiting' && tick.work_kind === 'permission_prompt';
}

export function stateKey(tick: Tick): StateKey {
  const screen = tick.screen;
  const { state } = tick;
  if (state === 'closed' || state === 'error' || state === 'start' || state === 'off') return state;
  if (state === 'recording' || (screen && screen.rec)) return 'rec';
  if (state === 'wake') return 'wake';
  if (isWaiting(tick)) return 'wait';
  if (screen && screen.dialog) return 'dialog';
  if (tick.speaking) return 'speak';
  if (tick.work === 'busy' || (screen && screen.busy)) return 'busy';
  if (tick.muted) return 'muted';
  if (tick.paused || state === 'paused') return 'paused';
  return 'idle';
}

// "m:ss" of the work so far ("" when unknown), for "Thinking… 1:05".
export function busyFor(tick: Tick, now: number): string {
  if (tick.work !== 'busy' || !tick.work_since) return '';
  const seconds = Math.max(0, Math.floor(now - tick.work_since));
  if (!seconds) return '';
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
}

// The live line under the header: what is being dictated, or what Claude is doing.
export function liveText(key: StateKey, tick: Tick): { kind: 'dictation' | 'activity' | 'none'; text: string } {
  if (key === 'rec') return { kind: 'dictation', text: (tick.screen && tick.screen.input) || tick.heard };
  if (key === 'busy') return { kind: 'activity', text: (tick.screen && tick.screen.activity) || '' };
  return { kind: 'none', text: '' };
}

// Which voice commands the hint chip shows now.
export function hintKind(key: StateKey): 'rec' | 'dialog' | 'muted' | 'paused' | 'start' | 'error' | 'off' | 'idle' {
  if (key === 'rec' || key === 'wake') return 'rec';
  if (key === 'wait' || key === 'dialog') return 'dialog';
  if (key === 'muted' || key === 'paused') return key;
  if (key === 'error' || key === 'off') return key;
  if (key === 'start' || key === 'closed') return 'start';
  return 'idle';
}
