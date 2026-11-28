// Notifications · work news: Jira and Slack (each greyed out without its connector), the Slack
// channels to watch, speaking them aloud, the morning review and the hours they are checked in.
import { connected } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import type { NewsForm } from '../../../core/settings/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

export function WorkNewsSection({ data }: { data: Integrations | null }) {
  const t = useT();
  const svc = useService(SettingsService);
  const { form } = useStore(svc.store);
  if (!form) return null;
  const n = form.news;
  const set = (patch: Partial<NewsForm>) => svc.update((f) => ({ ...f, news: { ...f.news, ...patch } }));
  const jira = connected(data, 'atlassian');
  const slack = connected(data, 'slack');
  const work = jira || slack;
  const toggle = (label: string, checked: boolean, onChange: (v: boolean) => void, disabled = false) => (
    <Toggle label={label} checked={checked && !disabled} disabled={disabled} onChange={onChange} />
  );
  return (
    <SetSection title={t('not.work')} aside={toggle(t('int.news_on'), n.enabled, (enabled) => set({ enabled }), !work)}>
      {!work ? <div className="set-empty">{t('not.work_need')}</div> : null}
      {work && n.enabled ? (
        <>
          <SetRow label="Jira" hint={t('not.jira_hint')} disabled={!jira}>
            {toggle('Jira', n.jira, (v) => set({ jira: v }), !jira)}
          </SetRow>
          <SetRow label="Slack" hint={t('not.slack_hint')} disabled={!slack}>
            {toggle('Slack', n.slack, (v) => set({ slack: v }), !slack)}
          </SetRow>
          {slack && n.slack ? (
            <SetRow label={t('not.channels')} hint={t('not.channels_hint')}>
              <input
                className="input"
                value={n.slack_channels}
                placeholder="dev, wdrozenia"
                aria-label={t('not.channels')}
                onChange={(e) => set({ slack_channels: e.target.value })}
              />
            </SetRow>
          ) : null}
          <SetRow label={t('not.speak_here')}>{toggle(t('not.speak_here'), n.voice, (voice) => set({ voice }))}</SetRow>
          <SetRow label={t('not.morning')} hint={t('not.morning_hint')}>
            <div className="set-inline">
              <input
                className="input time"
                value={n.morning_at}
                aria-label={t('int.morning_at')}
                onChange={(e) => set({ morning_at: e.target.value })}
              />
              {toggle(t('not.morning'), n.morning, (morning) => set({ morning }))}
            </div>
          </SetRow>
          <SetRow label={t('not.work_hours')} hint={t('adv.work_hint')}>
            <div className="set-inline">
              <input
                className="input range"
                value={n.work_hours}
                placeholder="07:00-19:00"
                aria-label={t('not.work_hours')}
                onChange={(e) => set({ work_hours: e.target.value })}
              />
              <span className="muted small">{t('not.weekdays')}</span>
              {toggle(t('not.weekdays'), n.work_days_only, (work_days_only) => set({ work_days_only }))}
            </div>
          </SetRow>
        </>
      ) : null}
    </SetSection>
  );
}
