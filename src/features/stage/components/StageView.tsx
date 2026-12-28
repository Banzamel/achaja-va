// The Start screen: the band with the greeting, Achaja's state and the quick commands on top, the
// conversation under it filling the middle with the command bar at its bottom, as in a chat. What
// needs an answer is the first tab of the Today column, so nothing is shown twice.
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { AssistantService, UpdateBanner } from '../../assistant/index.ts';
import { ChatView } from '../../chat/index.ts';
import { StageInput } from './StageInput.tsx';
import { StartHero } from './StartHero.tsx';

export function StageView() {
  const t = useT();
  const service = useService(AssistantService);
  const { messages } = useStore(service.store);
  return (
    <div className="stage start">
      <UpdateBanner />
      <StartHero />
      <section className="start-chat glass" aria-label={t('tab.chat')}>
        <div className="start-chat-head">
          <h2>{t('stage.conversation')}</h2>
          <button
            type="button"
            className="btn btn-ghost"
            onClick={() => service.newConversation()}
            title={t('stage.new_tip')}
          >
            ＋ {t('menu.new')}
          </button>
        </div>
        <ChatView
          messages={messages}
          onSend={(text) => service.request(`type:${text}`)}
          onReply={(thread, text) => service.reply(thread, text)}
          input={false}
        />
        <StageInput />
      </section>
    </div>
  );
}
