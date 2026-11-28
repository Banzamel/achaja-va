// The conversation section as an open stage over the wallpaper: status tiles around the orb, the
// last few exchanges, the input with Talk / Pause and the menu, the quick commands below, and the
// whole conversation in a panel on demand.
import { useCallback, useState } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { AppMenu, AssistantService, ControlBar, LiveBar, UpdateBanner } from '../../assistant/index.ts';
import { ChatInput } from '../../chat/index.ts';
import { ConversationDrawer } from './ConversationDrawer.tsx';
import { Hero } from './Hero.tsx';
import { QuickTiles } from './QuickTiles.tsx';
import { RecentBubbles } from './RecentBubbles.tsx';
import { StatusTiles } from './StatusTiles.tsx';

export function StageView() {
  const svc = useService(AssistantService);
  const { messages } = useStore(svc.store);
  const [open, setOpen] = useState(false);
  const close = useCallback(() => setOpen(false), []);
  const send = (text: string) => svc.request(`type:${text}`);
  return (
    <div className="stage">
      <div className="stage-menu"><AppMenu /></div>
      <UpdateBanner />
      <div className="stage-center">
        <StatusTiles side="left" />
        <Hero />
        <StatusTiles side="right" />
      </div>
      <RecentBubbles messages={messages} onOpen={() => setOpen(true)} />
      <div className="stage-ask">
        <LiveBar />
        <div className="stage-input glass">
          <ChatInput onSend={send} />
          <ControlBar />
        </div>
      </div>
      <QuickTiles />
      <ConversationDrawer open={open} messages={messages} onSend={send} onClose={close} />
    </div>
  );
}
