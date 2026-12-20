// The Start screen: the band with the orb, the greeting and the command bar; "Waiting for you"
// (what needs the user now); the last few exchanges, and the whole conversation in a panel on
// demand. The only place that shows Achaja's state.
import { useCallback, useState } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { AssistantService, UpdateBanner } from '../../assistant/index.ts';
import { ConversationDrawer } from './ConversationDrawer.tsx';
import { RecentBubbles } from './RecentBubbles.tsx';
import { StartHero } from './StartHero.tsx';
import { WaitingQueue } from './WaitingQueue.tsx';

export function StageView() {
  const service = useService(AssistantService);
  const { messages } = useStore(service.store);
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);
  return (
    <div className="stage start">
      <UpdateBanner />
      <StartHero />
      <WaitingQueue />
      <RecentBubbles messages={messages} onOpen={() => setOpen(true)} onNew={() => service.newConversation()} />
      <ConversationDrawer
        open={open}
        messages={messages}
        onSend={(text) => service.request(`type:${text}`)}
        onNew={() => service.newConversation()}
        onClose={close}
      />
    </div>
  );
}
