// The last few exchanges under the orb, fading upwards - Achaja's spoken part when there is one
// (it is what the user heard), the full text in the conversation panel - and New conversation,
// which starts Claude afresh to save tokens.
import { recentMessages } from '../../../core/stage/recent.ts';
import type { Message } from '../../../core/assistant/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';

const RECENT_COUNT = 4;

interface Props {
  messages: Message[];
  onOpen: () => void;
  onNew: () => void;
}

export function RecentBubbles({ messages, onOpen, onNew }: Props) {
  const t = useT();
  const recent = recentMessages(messages, RECENT_COUNT);
  return (
    <div className="recent">
      {recent.map((message, i) => (
        <div key={i} className={`recent-msg glass ${message.mine ? 'mine' : ''} ${message.note ? 'note' : ''}`}>
          {message.text}
        </div>
      ))}
      {recent.length ? (
        <div className="recent-links">
          <button type="button" className="recent-more" onClick={onNew} title={t('stage.new_tip')}>
            ＋ {t('menu.new')}
          </button>
          <button type="button" className="recent-more" onClick={onOpen}>
            {t('stage.all')} ›
          </button>
        </div>
      ) : null}
    </div>
  );
}
