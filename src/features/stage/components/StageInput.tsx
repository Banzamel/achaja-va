// The command bar at the bottom of Start's conversation, one line: the mic (Talk, or Send while
// recording), the text (Enter sends) and "Execute"; above it Cancel while recording. The morning
// review is in the calendar, the state in its own line - neither is repeated here.
import { useState, type KeyboardEvent } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Icon } from '../../../shared/ui/Icon.tsx';
import { AssistantService } from '../../assistant/index.ts';

export function StageInput() {
  const t = useT();
  const service = useService(AssistantService);
  const { key } = useStore(service.store);
  const [text, setText] = useState('');
  const rec = key === 'rec';
  const send = () => {
    const value = text.trim();
    if (!value) return;
    setText('');
    service.request(`type:${value}`);
  };
  const onKey = (e: KeyboardEvent<HTMLInputElement>) => {
    if (e.key === 'Enter') {
      e.preventDefault();
      send();
    }
  };
  return (
    <div className="ask">
      <div className="ask-chips">
        {rec ? (
          <button type="button" className="top-chip glass warn" onClick={() => service.request('cancel')}>
            <i />
            {t('btn.cancel')}
          </button>
        ) : null}
      </div>
      <div className="ask-bar glass">
        <button
          type="button"
          className={`ask-mic ${rec ? 'rec' : ''} ${key}`}
          onClick={() => service.talk()}
          aria-label={rec ? t('btn.send_rec') : t('btn.talk')}
          title={rec ? t('btn.send_rec') : t('btn.talk')}
        >
          <Icon name="mic" size={20} />
        </button>
        <input
          className="ask-input"
          value={text}
          placeholder={t('stage.placeholder')}
          onChange={(e) => setText(e.target.value)}
          onKeyDown={onKey}
          aria-label={t('stage.placeholder')}
        />
        <button type="button" className="ask-go" onClick={send} disabled={!text.trim()}>
          {t('stage.execute')} ›
        </button>
      </div>
    </div>
  );
}
