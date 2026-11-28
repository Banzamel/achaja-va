// Work news on the Integrations page (saved with the form): Jira and Slack checks - only with
// their claude.ai connector, greyed out without it - where the news goes besides the chat note
// and the desktop notification, and the morning review.
import { connected } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import type { NewsForm } from '../../../core/settings/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Check } from '../../../shared/ui/Check.tsx';
import { Field } from '../../../shared/ui/Field.tsx';
import { SettingsService } from '../SettingsService.ts';

const minutes = (v: string, fallback: number) => Number(v.replace(/\D/g, '')) || fallback;

export function WorkNews({ data }: { data: Integrations }) {
  const t = useT();
  const svc = useService(SettingsService);
  const { form } = useStore(svc.store);
  if (!form) return null;
  const n = form.news;
  const set = (patch: Partial<NewsForm>) => svc.update((f) => ({ ...f, news: { ...f.news, ...patch } }));
  const jiraOk = connected(data, 'atlassian');
  const slackOk = connected(data, 'slack');
  const phoneReady = form.ha.enabled && form.ha.phone.enabled && !!form.ha.phone.notify_service;
  return (
    <fieldset className="card group">
      <legend>{t('int.news')}</legend>
      <Check label={t('int.news_on')} checked={n.enabled} onChange={(enabled) => set({ enabled })} />
      <div className="muted small">{t('int.news_always')}</div>
      <div className="page-grid">
        <Check label={t('int.news_jira')} checked={n.jira && jiraOk} disabled={!jiraOk} onChange={(jira) => set({ jira })} />
        <Field label={t('int.every')} value={String(n.jira_minutes)} disabled={!jiraOk} onChange={(v) => set({ jira_minutes: minutes(v, 15) })} className="narrow" />
        <Check label={t('int.news_slack')} checked={n.slack && slackOk} disabled={!slackOk} onChange={(slack) => set({ slack })} />
        <Field label={t('int.every')} value={String(n.slack_minutes)} disabled={!slackOk} onChange={(v) => set({ slack_minutes: minutes(v, 5) })} className="narrow" />
      </div>
      {slackOk ? (
        <div className="column-gap">
          <div className="row-gap">
            <Check label={t('int.slack_dm')} checked={n.slack_dm} onChange={(slack_dm) => set({ slack_dm })} />
            <Check label={t('int.slack_mentions')} checked={n.slack_mentions} onChange={(slack_mentions) => set({ slack_mentions })} />
          </div>
          <Field label={t('int.slack_channels')} value={n.slack_channels} placeholder="dev, wdrozenia" onChange={(slack_channels) => set({ slack_channels })} />
        </div>
      ) : null}
      <div className="page-grid">
        <Field label={t('int.work_hours')} value={n.work_hours} placeholder="07:00-19:00" onChange={(work_hours) => set({ work_hours })} />
        <Check label={t('int.work_days_only')} checked={n.work_days_only} onChange={(work_days_only) => set({ work_days_only })} />
        <Check label={t('int.news_voice')} checked={n.voice} onChange={(voice) => set({ voice })} />
        <Field label={t('int.voice_hours')} value={n.voice_hours} onChange={(voice_hours) => set({ voice_hours })} />
        <Check label={phoneReady ? t('int.news_phone') : t('int.news_phone_need')} checked={n.phone && phoneReady} disabled={!phoneReady} onChange={(phone) => set({ phone })} />
        <div />
        <Check label={t('int.morning')} checked={n.morning} disabled={!jiraOk && !slackOk} onChange={(morning) => set({ morning })} />
        <Field label={t('int.morning_at')} value={n.morning_at} onChange={(morning_at) => set({ morning_at })} className="narrow" />
      </div>
      {!jiraOk || !slackOk ? <div className="muted small">{t('int.news_need')}</div> : null}
    </fieldset>
  );
}
