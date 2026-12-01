// The top of the full-screen window, as in the approved design: the brand, the connectors' chips,
// the clock and date, the menu, Settings, minimize and close (a full-screen app has no title bar).
import { useEffect, useState } from 'react';
import logo from '../assets/achaja.svg';
import { AppMenu, AssistantService } from '../features/assistant/index.ts';
import { TodayService } from '../features/today/index.ts';
import { windowFrame } from '../platform/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT, useTranslator } from '../shared/i18n/useT.ts';
import { Icon } from '../shared/ui/Icon.tsx';

// The clock shows minutes, so a few refreshes a minute are enough.
const CLOCK_REFRESH_MS = 15_000;

function useClock(lang: string) {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), CLOCK_REFRESH_MS);
    return () => window.clearInterval(id);
  }, []);
  const locale = lang === 'en' ? 'en-GB' : 'pl-PL';
  return {
    time: now.toLocaleTimeString(locale, { hour: '2-digit', minute: '2-digit' }),
    date: now.toLocaleDateString(locale, { weekday: 'short', day: 'numeric', month: 'short' }),
  };
}

export function TopBar() {
  const t = useT();
  const { lang } = useTranslator();
  const assistant = useService(AssistantService);
  const { connectors } = useStore(useService(TodayService).store);
  const { tick } = useStore(assistant.store);
  const [busy, auto] = tick?.busy ?? [false, false];
  const muted = tick?.muted ?? false;
  const { time, date } = useClock(lang);
  const chip = (label: string, status: string | undefined) => {
    const ok = status === 'connected';
    return (
      <span key={label} className={`top-chip glass ${ok ? '' : 'warn'}`}>
        <i />
        {ok ? label : `${label}: ${t('int.connect').toLowerCase()}`}
      </span>
    );
  };
  // every known connector the account has, in a fixed order
  const labels: [string, string][] = [
    ['gmail', 'Gmail'],
    ['calendar', t('today.calendar')],
    ['atlassian', 'Jira · Confluence'],
    ['slack', 'Slack'],
  ];
  const chips = labels.filter(([key]) => connectors?.[key]).map(([key, label]) => chip(label, connectors?.[key]));
  return (
    <header className="topbar">
      <div className="top-brand">
        <img src={logo} alt="" />
        <div>
          ACHAJA<small>{t('side.subtitle')}</small>
        </div>
      </div>
      <span className="grow" />
      <div className="top-chips">{chips}</div>
      <span className="grow" />
      <div className="top-clock">
        <span>{time}</span>
        <small>{date}</small>
      </div>
      <div className="top-buttons">
        <AppMenu />
        <button
          type="button"
          className={`top-btn glass ${busy ? 'busy' : ''}`}
          onClick={() => assistant.toggleBusy()}
          aria-label={t('busy.toggle')}
          title={busy ? t(auto ? 'busy.on_call' : 'busy.on') : t('busy.toggle')}
        >
          <Icon name="moon" />
        </button>
        <button
          type="button"
          className={`top-btn glass ${muted ? 'busy' : ''}`}
          onClick={() => assistant.toggleVoice()}
          aria-label={t(muted ? 'voice.off' : 'voice.on')}
          aria-pressed={muted}
          title={t(muted ? 'voice.off' : 'voice.on')}
        >
          <Icon name={muted ? 'mute' : 'voice'} />
        </button>
        <button
          type="button"
          className="top-btn glass"
          onClick={() => assistant.setTab('settings')}
          aria-label={t('tab.settings')}
          title={t('tab.settings')}
        >
          <Icon name="settings" />
        </button>
        <button
          type="button"
          className="top-btn glass"
          onClick={() => void windowFrame.minimize()}
          aria-label={t('window.minimize')}
          title={t('window.minimize')}
        >
          –
        </button>
        <button
          type="button"
          className="top-btn glass close"
          onClick={() => void windowFrame.close()}
          aria-label={t('window.close')}
          title={t('window.close')}
        >
          ✕
        </button>
      </div>
    </header>
  );
}
