// Who a notice is from: the sign of its source, the sender and "Open" when it has a link.
import type { Message } from '../../../core/assistant/types.ts';
import { commands } from '../../../platform/index.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Icon, type IconName } from '../../../shared/ui/Icon.tsx';

const ICONS: Record<string, IconName> = {
  bridge: 'plug',
  slack: 'slack',
  jira: 'jira',
  mail: 'mail',
  calendar: 'calendar',
};
const ICON_SIZE = 13;

export function NoticeSource({ message }: { message: Message }) {
  const t = useT();
  const { source = '', title, body, url } = message;
  // a notice with a title only has it as its text already
  const sender = title && title !== body ? title : t('chat.achaja');
  return (
    <span className="chat-source">
      <Icon name={ICONS[source] ?? 'bell'} size={ICON_SIZE} />
      {sender}
      {url ? (
        <button type="button" className="chat-open" onClick={() => void commands.openUrl(url)}>
          {t('chat.open')} ↗
        </button>
      ) : null}
    </span>
  );
}
