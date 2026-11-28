// Notifications - everything Achaja tells by itself, in one place: work news (Jira, Slack), mail
// reports, the phone, the morning review, and ONE quiet-hours range for all of them. Options
// that need a connector or Home Assistant are greyed out until it is there.
import { connected } from "../../../core/integrations/groups.ts";
import {
  phoneMode,
  setPhoneMode,
  type PhoneMode,
} from "../../../core/settings/form.ts";
import { quietHours, setQuietHours } from "../../../core/settings/quiet.ts";
import { ANNOUNCE, type NewsForm } from "../../../core/settings/types.ts";
import { useService, useStore } from "../../../shared/hooks/services.tsx";
import { useT } from "../../../shared/i18n/useT.ts";
import { Check } from "../../../shared/ui/Check.tsx";
import { Toggle } from "../../../shared/ui/Toggle.tsx";
import { SetRow } from "../components/SetRow.tsx";
import { SetSection } from "../components/SetSection.tsx";
import { useIntegrations } from "../hooks/useIntegrations.ts";
import { SettingsService } from "../SettingsService.ts";

const MODES: PhoneMode[] = ["both", "push", "voice"];

export function NotificationsPage() {
  const t = useT();
  const svc = useService(SettingsService);
  const { form } = useStore(svc.store);
  const { data } = useIntegrations();
  if (!form) return null;
  const n = form.news;
  const p = form.ha.phone;
  const m = form.mail;
  const setNews = (patch: Partial<NewsForm>) =>
    svc.update((f) => ({ ...f, news: { ...f.news, ...patch } }));
  const setPhone = (patch: Partial<typeof p>) =>
    svc.update((f) => ({
      ...f,
      ha: { ...f.ha, phone: { ...f.ha.phone, ...patch } },
    }));
  const jira = connected(data, "atlassian");
  const slack = connected(data, "slack");
  const calendar = connected(data, "calendar");
  const work = jira || slack;
  const phoneReady = form.ha.enabled && !!p.notify_service;
  const toggle = (
    label: string,
    checked: boolean,
    onChange: (v: boolean) => void,
    disabled = false,
  ) => (
    <Toggle
      label={label}
      checked={checked && !disabled}
      disabled={disabled}
      onChange={onChange}
    />
  );
  return (
    <div className="set-columns">
      <div className="set-column">
        <SetSection
          title={t("not.work")}
          aside={toggle(
            t("int.news_on"),
            n.enabled,
            (enabled) => setNews({ enabled }),
            !work,
          )}
        >
          {!work ? <div className="set-empty">{t("not.work_need")}</div> : null}
          {work && n.enabled ? (
            <>
              <SetRow label="Jira" hint={t("not.jira_hint")} disabled={!jira}>
                {toggle("Jira", n.jira, (v) => setNews({ jira: v }), !jira)}
              </SetRow>
              <SetRow
                label="Slack"
                hint={t("not.slack_hint")}
                disabled={!slack}
              >
                {toggle("Slack", n.slack, (v) => setNews({ slack: v }), !slack)}
              </SetRow>
              {slack && n.slack ? (
                <SetRow label={t("not.channels")} hint={t("not.channels_hint")}>
                  <input
                    className="input"
                    value={n.slack_channels}
                    placeholder="dev, wdrozenia"
                    aria-label={t("not.channels")}
                    onChange={(e) =>
                      setNews({ slack_channels: e.target.value })
                    }
                  />
                </SetRow>
              ) : null}
              <SetRow label={t("not.speak_here")}>
                {toggle(t("not.speak_here"), n.voice, (voice) =>
                  setNews({ voice }),
                )}
              </SetRow>
              <SetRow label={t("not.morning")} hint={t("not.morning_hint")}>
                <div className="set-inline">
                  <input
                    className="input time"
                    value={n.morning_at}
                    aria-label={t("int.morning_at")}
                    onChange={(e) => setNews({ morning_at: e.target.value })}
                  />
                  {toggle(t("not.morning"), n.morning, (morning) =>
                    setNews({ morning }),
                  )}
                </div>
              </SetRow>
              <SetRow label={t("not.work_hours")} hint={t("adv.work_hint")}>
                <div className="set-inline">
                  <input
                    className="input range"
                    value={n.work_hours}
                    placeholder="07:00-19:00"
                    aria-label={t("not.work_hours")}
                    onChange={(e) => setNews({ work_hours: e.target.value })}
                  />
                  <span className="muted small">{t("not.weekdays")}</span>
                  {toggle(
                    t("not.weekdays"),
                    n.work_days_only,
                    (work_days_only) => setNews({ work_days_only }),
                  )}
                </div>
              </SetRow>
            </>
          ) : null}
        </SetSection>
      </div>
      <div className="set-column">
        <SetSection title={t("not.mail")}>
          <SetRow label={t("not.mail_say")} hint={t("not.mail_say_hint")}>
            <div className="set-inline wrap">
              {ANNOUNCE.map((c) => (
                <Check
                  key={c}
                  label={t(`set.c_${c}`)}
                  checked={m.announce.includes(c)}
                  onChange={(on) =>
                    svc.update((f) => ({
                      ...f,
                      mail: {
                        ...f.mail,
                        announce: on
                          ? [...f.mail.announce, c]
                          : f.mail.announce.filter((x) => x !== c),
                      },
                    }))
                  }
                />
              ))}
            </div>
          </SetRow>
          <SetRow label={t("not.digest")} hint={t("not.digest_hint")}>
            <input
              className="input"
              value={m.digest_at}
              placeholder="08:00, 16:00"
              aria-label={t("not.digest")}
              onChange={(e) =>
                svc.update((f) => ({
                  ...f,
                  mail: { ...f.mail, digest_at: e.target.value },
                }))
              }
            />
          </SetRow>
        </SetSection>
        <SetSection
          title={t("not.phone")}
          aside={toggle(
            t("set.ph_on"),
            p.enabled,
            (enabled) => setPhone({ enabled }),
            !phoneReady,
          )}
        >
          {!phoneReady ? (
            <div className="set-empty">{t("not.phone_need")}</div>
          ) : null}
          {phoneReady && p.enabled ? (
            <>
              <SetRow label={t("set.ph_mode")}>
                <select
                  className="input select"
                  value={phoneMode(p)}
                  aria-label={t("set.ph_mode")}
                  onChange={(e) =>
                    setPhone(setPhoneMode(e.target.value as PhoneMode))
                  }
                >
                  {MODES.map((mode) => (
                    <option key={mode} value={mode}>
                      {t(`set.ph_${mode}`)}
                    </option>
                  ))}
                </select>
              </SetRow>
              <SetRow
                label={t("not.phone_loud")}
                hint={t("not.phone_loud_hint")}
              >
                {toggle(
                  t("not.phone_loud"),
                  p.silent_override,
                  (silent_override) => setPhone({ silent_override }),
                )}
              </SetRow>
              <SetRow label={t("not.phone_mail")}>
                <div className="set-inline wrap">
                  <Check
                    label="Gmail"
                    checked={p.gmail}
                    onChange={(gmail) => setPhone({ gmail })}
                  />
                  <Check
                    label={t("not.phone_boxes")}
                    checked={p.imap}
                    onChange={(imap) => setPhone({ imap })}
                  />
                </div>
              </SetRow>
              <SetRow
                label={t("set.ph_calendar")}
                hint={
                  calendar
                    ? t("not.calendar_hint", { min: p.calendar_minutes || 15 })
                    : t("not.calendar_need")
                }
                disabled={!calendar}
              >
                <div className="set-inline">
                  <input
                    className="input time"
                    value={String(p.calendar_minutes || 15)}
                    disabled={!calendar}
                    aria-label={t("set.ph_cal_minutes")}
                    onChange={(e) =>
                      setPhone({
                        calendar_minutes:
                          Number(e.target.value.replace(/\D/g, "")) || 15,
                      })
                    }
                  />
                  {toggle(
                    t("set.ph_calendar"),
                    p.calendar,
                    (v) => setPhone({ calendar: v }),
                    !calendar,
                  )}
                </div>
              </SetRow>
            </>
          ) : null}
        </SetSection>
        <SetSection title={t("not.quiet")}>
          <SetRow label={t("not.quiet_hours")} hint={t("not.quiet_hint")}>
            <input
              className="input"
              value={quietHours(form)}
              placeholder="22:00-07:00"
              aria-label={t("not.quiet_hours")}
              onChange={(e) =>
                svc.update((f) => setQuietHours(f, e.target.value))
              }
            />
          </SetRow>
        </SetSection>
      </div>
    </div>
  );
}
