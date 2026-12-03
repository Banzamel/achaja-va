// The main screen as an open stage over the background: status tiles around the orb, the last
// few exchanges, the one-line command bar and the quick commands, and the whole conversation in
// a panel on demand. The only place that shows Achaja's state.
import { useCallback, useState } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { AssistantService, UpdateBanner } from '../../assistant/index.ts';
import { ConversationDrawer } from './ConversationDrawer.tsx';
import { Hero } from './Hero.tsx';
import { QuickTiles } from './QuickTiles.tsx';
import { RecentBubbles } from './RecentBubbles.tsx';
import { StageInput } from './StageInput.tsx';
import { StatusTiles } from './StatusTiles.tsx';

export function StageView() {
  const service = useService(AssistantService);
  const { messages } = useStore(service.store);
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);
  return (
    <div className="stage">
      <UpdateBanner />
      <div className="stage-center">
        <StatusTiles side="left" />
        <Hero />
        <StatusTiles side="right" />
      </div>
      <RecentBubbles messages={messages} onOpen={() => setOpen(true)} onNew={() => service.newConversation()} />
      <StageInput />
      <QuickTiles />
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
