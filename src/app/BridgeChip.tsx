// The Most's state in the top bar, only when it is on: nothing new, reading a message from another
// Achaja (that install's name), or a tick - everything read and up to date. The messages themselves
// stay hidden; Achaja answers them in the background.
import { useState } from 'react';
import { commands, type BridgeStatus } from '../platform/index.ts';
import { usePoll } from '../shared/hooks/usePoll.ts';
import { useT } from '../shared/i18n/useT.ts';

const POLL_MS = 10_000;
// After a read the tick shows this long, then the chip says "nothing new" again.
const TICK_MS = 10 * 60_000;
const SECOND_MS = 1000;

// [the chip's short text, its tone, the longer tooltip]
function chipText(t: ReturnType<typeof useT>, status: BridgeStatus): [string, string, string] {
  if (status.error) return [t('bridge.error', { error: status.error }), 'warn', ''];
  if (status.reading) return [t('bridge.reading', { name: status.reading_from }), 'busy', ''];
  if (Date.now() - status.last_read_at * SECOND_MS < TICK_MS)
    return [`✓ ${t('bridge.read')}`, '', t('bridge.read_tip')];
  return [t('bridge.idle'), 'quiet', t('bridge.idle_tip')];
}

export function BridgeChip() {
  const t = useT();
  const [status, setStatus] = useState<BridgeStatus | null>(null);
  usePoll(() => {
    void commands
      .bridgeStatus()
      .then(setStatus)
      .catch(() => setStatus(null));
  }, POLL_MS);
  if (!status?.enabled) return null;
  const [text, tone, tip] = chipText(t, status);
  const members = status.members.filter((name) => name !== status.name).join(', ');
  const title = [tip, members ? t('bridge.members', { names: members }) : ''].filter(Boolean).join('\n');
  return (
    <span className={`top-chip glass bridge ${tone}`} title={title || undefined}>
      <i />
      {text}
    </span>
  );
}
