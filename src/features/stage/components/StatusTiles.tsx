// Small floating tiles beside the orb: the listener, the Claude session, work connectors (Jira,
// Slack) and phone alerts - a word and a dot each, details are in their sections.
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

export function StatusTiles({ side }: { side: 'left' | 'right' }) {
  const t = useT();
  const { key, tick } = useStore(useService(AssistantService).store);
  const { news, phone } = useStore(useService(TodayService).store);
  if (side === 'left') {
    const paused = tick?.paused || key === 'paused';
    const listenerDot: Dot = key === 'off' || key === 'error' ? 'warn' : paused ? 'off' : 'ok';
    const sessionDot: Dot = key === 'closed' || key === 'start' ? 'warn' : 'ok';
    return (
      <div className="status-col left">
        <Tile
          icon="mic"
          title={t('stage.listener')}
          sub={paused ? t('side.paused') : key === 'off' ? t('side.off') : t('side.listening')}
          dot={listenerDot}
        />
        <Tile
          icon="terminal"
          title={t('stage.session')}
          sub={t(sessionDot === 'ok' ? 'stage.session_on' : 'stage.session_off')}
          dot={sessionDot}
        />
      </div>
    );
  }
  const work = news?.enabled
    ? [
        news.jira ? `Jira ${news.jira_status === 'connected' ? '●' : '○'}` : '',
        news.slack ? `Slack ${news.slack_status === 'connected' ? '●' : '○'}` : '',
      ]
        .filter(Boolean)
        .join(' · ')
    : t('stage.off');
  const workOk = !!news?.enabled && (news.jira_status === 'connected' || news.slack_status === 'connected');
  return (
    <div className="status-col right">
      <Tile
        icon="plug"
        title={t('stage.work')}
        sub={work || t('stage.off')}
        dot={workOk ? 'ok' : news?.enabled ? 'warn' : 'off'}
      />
      <Tile
        icon="phone"
        title={t('stage.phone')}
        sub={phone?.enabled ? t('stage.on') : t('stage.off')}
        dot={phone?.enabled ? 'ok' : 'off'}
      />
    </div>
  );
}
