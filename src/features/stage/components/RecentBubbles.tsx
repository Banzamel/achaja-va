// The last few exchanges under the orb, fading upwards - Achaja's spoken part when there is one
// (it is what the user heard), the full text in the conversation panel.
import { recentMessages } from '../../../core/stage/recent.ts';
import type { Message } from '../../../core/assistant/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';

export function RecentBubbles({ messages, onOpen }: { messages: Message[]; onOpen: () => void }) {
  const t = useT();
  const recent = recentMessages(messages, 4);
  return (
    <div className="recent">
      {recent.length === 0 ? <div className="recent-empty muted">{t('chat.empty')}</div> : null}
      {recent.map((m, i) => (
        <div key={i} className={`recent-msg glass ${m.mine ? 'mine' : ''} ${m.note ? 'note' : ''}`}>
          {m.text}
        </div>
      ))}
      <button type="button" className="recent-more" onClick={onOpen}>{t('stage.all')} ›</button>
    </div>
  );
}
