// Notifications · work news: Jira and Slack (each greyed out without its connector), how often each
// is checked (and the Tasks board synchronized), the Slack channels to watch, speaking them aloud,
// the morning review and the hours they are checked in.
import { connected } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import type { NewsForm } from '../../../core/settings/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { IntervalSelect } from './IntervalSelect.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

const JIRA_STEPS = [5, 10, 15, 30, 60, 120];
const BOARD_STEPS = [5, 10, 15, 30, 60, 120];
const SLACK_STEPS = [2, 5, 10, 15, 30, 60];

export function WorkNewsSection({ data }: { data: Integrations | null }) {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  if (!form) return null;
  const news = form.news;
  const set = (patch: Partial<NewsForm>) =>
    service.update((settings) => ({ ...settings, news: { ...settings.news, ...patch } }));
  const jira = connected(data, 'atlassian');
  const slack = connected(data, 'slack');
  const work = jira || slack;
  const toggle = (label: string, checked: boolean, onChange: (on: boolean) => void, disabled = false) => (
    <Toggle label={label} checked={checked && !disabled} disabled={disabled} onChange={onChange} />
  );
  return (
    <SetSection
      title={t('not.work')}
      aside={toggle(t('int.news_on'), news.enabled, (enabled) => set({ enabled }), !work)}
    >
      {!work ? <div className="set-empty">{t('not.work_need')}</div> : null}
      {work && news.enabled ? (
        <>
          <SetRow label="Jira" hint={t('not.jira_hint')} disabled={!jira}>
            {toggle('Jira', news.jira, (on) => set({ jira: on }), !jira)}
          </SetRow>
          {jira && news.jira ? (
            <>
              <SetRow label={t('not.jira_every')} hint={t('not.jira_every_hint')}>
                <IntervalSelect
                  label={t('not.jira_every')}
                  minutes={news.jira_minutes}
                  steps={JIRA_STEPS}
                  onChange={(jira_minutes) => set({ jira_minutes })}
                />
              </SetRow>
              <SetRow label={t('not.board_every')} hint={t('not.board_every_hint')}>
                <IntervalSelect
                  label={t('not.board_every')}
                  minutes={news.board_minutes}
                  steps={BOARD_STEPS}
                  onChange={(board_minutes) => set({ board_minutes })}
                />
              </SetRow>
            </>
          ) : null}
          {jira && news.jira ? (
            <SetRow label={t('not.dossiers')} hint={t('not.dossiers_hint')}>
              {toggle(t('not.dossiers'), news.dossiers, (dossiers) => set({ dossiers }))}
            </SetRow>
          ) : null}
          <SetRow label="Slack" hint={t('not.slack_hint')} disabled={!slack}>
            {toggle('Slack', news.slack, (on) => set({ slack: on }), !slack)}
          </SetRow>
          {slack && news.slack ? (
            <SetRow label={t('not.slack_live')} hint={t('not.slack_live_hint')}>
              {toggle(t('not.slack_live'), news.slack_live, (slack_live) => set({ slack_live }))}
            </SetRow>
          ) : null}
          {slack && news.slack && !news.slack_live ? (
            <SetRow label={t('not.slack_every')} hint={t('not.slack_every_hint')}>
              <IntervalSelect
                label={t('not.slack_every')}
                minutes={news.slack_minutes}
                steps={SLACK_STEPS}
                onChange={(slack_minutes) => set({ slack_minutes })}
              />
            </SetRow>
          ) : null}
          {slack && news.slack ? (
            <SetRow label={t('not.channels')} hint={t('not.channels_hint')}>
              <input
                className="input"
                value={news.slack_channels}
                placeholder="dev, wdrozenia"
                aria-label={t('not.channels')}
                onChange={(e) => set({ slack_channels: e.target.value })}
              />
            </SetRow>
          ) : null}
          <SetRow label={t('not.speak_here')}>
            {toggle(t('not.speak_here'), news.voice, (voice) => set({ voice }))}
          </SetRow>
          <SetRow label={t('not.morning')} hint={t('not.morning_hint')}>
            <div className="set-inline">
              <input
                className="input time"
                value={news.morning_at}
                aria-label={t('int.morning_at')}
                onChange={(e) => set({ morning_at: e.target.value })}
              />
              {toggle(t('not.morning'), news.morning, (morning) => set({ morning }))}
            </div>
          </SetRow>
          <SetRow label={t('not.work_hours')} hint={t('adv.work_hint')}>
            <div className="set-inline">
              <input
                className="input range"
                value={news.work_hours}
                placeholder="07:00-19:00"
                aria-label={t('not.work_hours')}
                onChange={(e) => set({ work_hours: e.target.value })}
              />
              <span className="muted small">{t('not.weekdays')}</span>
              {toggle(t('not.weekdays'), news.work_days_only, (work_days_only) => set({ work_days_only }))}
            </div>
          </SetRow>
        </>
      ) : null}
    </SetSection>
  );
}
