// The top of the full-screen window, as in the approved design: the brand, the connectors' chips,
// the clock and date, the menu, Settings and - in full screen, where there is no title bar -
// minimize, leave full screen (F11) and close.
import { useEffect, useState } from 'react';
import logo from '../assets/achaja.svg';
import { AppMenu, AssistantService } from '../features/assistant/index.ts';
import { LookService } from '../features/look/index.ts';
import { TodayService } from '../features/today/index.ts';
import { windowFrame } from '../platform/index.ts';
import { useService, useStore } from '../shared/hooks/services.tsx';
import { useT, useTranslator } from '../shared/i18n/useT.ts';
import { Icon } from '../shared/ui/Icon.tsx';

function useClock(lang: string) {
  const [now, setNow] = useState(() => new Date());
  useEffect(() => {
    const id = window.setInterval(() => setNow(new Date()), 15_000);
    return () => window.clearInterval(id);
  }, []);
  const loc = lang === 'en' ? 'en-GB' : 'pl-PL';
  return { time: now.toLocaleTimeString(loc, { hour: '2-digit', minute: '2-digit' }), date: now.toLocaleDateString(loc, { weekday: 'short', day: 'numeric', month: 'short' }) };
}

export function TopBar() {
  const t = useT();
  const { lang } = useTranslator();
  const svc = useService(AssistantService);
  const look = useService(LookService);
  const { fullscreen } = useStore(look.store);
  const { connectors } = useStore(useService(TodayService).store);
  const { time, date } = useClock(lang);
  const chip = (label: string, status: string | undefined) => {
    const ok = status === 'connected';
    return <span key={label} className={`top-chip glass ${ok ? '' : 'warn'}`}><i />{ok ? label : `${label}: ${t('int.connect').toLowerCase()}`}</span>;
  };
  // every known connector the account has, in a fixed order
  const labels: [string, string][] = [['gmail', 'Gmail'], ['calendar', t('today.calendar')], ['atlassian', 'Jira · Confluence'], ['slack', 'Slack']];
  const chips = labels.filter(([k]) => connectors?.[k]).map(([k, label]) => chip(label, connectors?.[k]));
  return (
    <header className="topbar" data-tauri-drag-region={fullscreen ? undefined : true}>
      <div className="top-brand">
        <img src={logo} alt="" />
        <div>ACHAJA<small>{t('side.subtitle')}</small></div>
      </div>
      <span className="grow" />
      <div className="top-chips">{chips}</div>
      <span className="grow" />
      <div className="top-clock"><span>{time}</span><small>{date}</small></div>
      <div className="top-buttons">
        <AppMenu />
        <button type="button" className="top-btn glass" onClick={() => svc.setTab('settings')} aria-label={t('tab.settings')} title={t('tab.settings')}><Icon name="settings" /></button>
        {fullscreen ? (
          <>
            <button type="button" className="top-btn glass" onClick={() => void windowFrame.minimize()} aria-label={t('window.minimize')} title={t('window.minimize')}>–</button>
            <button type="button" className="top-btn glass" onClick={() => void look.toggleFullscreen()} aria-label={t('window.restore')} title={`${t('window.restore')} (F11)`}>⤢</button>
            <button type="button" className="top-btn glass close" onClick={() => void windowFrame.close()} aria-label={t('window.close')} title={t('window.close')}>✕</button>
          </>
        ) : null}
      </div>
    </header>
  );
}
