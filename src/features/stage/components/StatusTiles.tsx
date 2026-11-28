// Small floating tiles beside the orb: the listener, the Claude session, work connectors (Jira,
// Slack) and phone alerts - a word and a dot each, details are in their sections.
import type { StateKey } from '../../../core/assistant/types.ts';
import type { NewsOverview } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Icon, type IconName } from '../../../shared/ui/Icon.tsx';
import { AssistantService } from '../../assistant/index.ts';
import { TodayService } from '../../today/index.ts';

type Dot = 'ok' | 'warn' | 'off';

function Tile({ icon, title, sub, dot }: { icon: IconName; title: string; sub: string; dot: Dot }) {
  return (
    <div className="status-tile glass">
      <Icon name={icon} size={18} />
      <div className="status-text">
        <b>{title}</b>
        <span className="ellipsis">{sub}</span>
      </div>
      <i className={`status-dot ${dot}`} />
    </div>
  );
}

function listenerDot(key: StateKey, paused: boolean): Dot {
  if (key === 'off' || key === 'error') return 'warn';
  return paused ? 'off' : 'ok';
}

function workDot(news: NewsOverview | null): Dot {
  if (!news?.enabled) return 'off';
  const connected = news.jira_status === 'connected' || news.slack_status === 'connected';
  return connected ? 'ok' : 'warn';
}

// "Jira ● · Slack ○": a filled dot for a connected service, empty for one that is not.
function workText(news: NewsOverview): string {
  const mark = (status: string) => (status === 'connected' ? '●' : '○');
  const jira = news.jira ? `Jira ${mark(news.jira_status)}` : '';
  const slack = news.slack ? `Slack ${mark(news.slack_status)}` : '';
  return [jira, slack].filter(Boolean).join(' · ');
}

export function StatusTiles({ side }: { side: 'left' | 'right' }) {
  const t = useT();
  const { key, tick } = useStore(useService(AssistantService).store);
  const { news, phone } = useStore(useService(TodayService).store);

  if (side === 'left') {
    const paused = !!tick?.paused || key === 'paused';
    const sessionDot: Dot = key === 'closed' || key === 'start' ? 'warn' : 'ok';
    let listener = t('side.listening');
    if (paused) listener = t('side.paused');
    else if (key === 'off') listener = t('side.off');
    return (
      <div className="status-col left">
        <Tile icon="mic" title={t('stage.listener')} sub={listener} dot={listenerDot(key, paused)} />
        <Tile
          icon="terminal"
          title={t('stage.session')}
          sub={t(sessionDot === 'ok' ? 'stage.session_on' : 'stage.session_off')}
          dot={sessionDot}
        />
      </div>
    );
  }

  const work = news?.enabled ? workText(news) : '';
  return (
    <div className="status-col right">
      <Tile icon="plug" title={t('stage.work')} sub={work || t('stage.off')} dot={workDot(news)} />
      <Tile
        icon="phone"
        title={t('stage.phone')}
        sub={phone?.enabled ? t('stage.on') : t('stage.off')}
        dot={phone?.enabled ? 'ok' : 'off'}
      />
    </div>
  );
}
