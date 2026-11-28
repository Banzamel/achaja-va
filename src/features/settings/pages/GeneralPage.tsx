// General, in two columns on one screen: Achaja (language, model, answer speed) and the program
// (start with Windows, update by itself) on the left; the voice (microphone, speaker, speech rate,
// a Google Cast speaker found with one click) and the project folders on the right.
import { EFFORTS, LANGUAGES, MODELS } from '../../../core/settings/types.ts';
import { pickFolder } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { SetRow } from '../components/SetRow.tsx';
import { SetSection } from '../components/SetSection.tsx';
import { VoiceSection } from '../components/VoiceSection.tsx';
import { SettingsService } from '../SettingsService.ts';

export function GeneralPage() {
  const t = useT();
  const svc = useService(SettingsService);
  const { form } = useStore(svc.store);
  if (!form) return null;
  const select = (
    label: string,
    value: string,
    options: { value: string; label: string }[],
    onChange: (v: string) => void,
  ) => (
    <select className="input select" value={value} aria-label={label} onChange={(e) => onChange(e.target.value)}>
      {options.map((o) => (
        <option key={o.value} value={o.value}>
          {o.label}
        </option>
      ))}
    </select>
  );
  const updates = form.app.update_check && form.app.update_install_on_quit;
  const addFolder = async () => {
    const path = await pickFolder();
    if (path && !form.project_roots.includes(path))
      svc.update((f) => ({ ...f, project_roots: [...f.project_roots, path] }));
  };
  return (
    <div className="set-columns">
      <div className="set-column">
        <SetSection title={t('gen.basics')}>
          <SetRow label={t('set.language')}>
            {select(
              t('set.language'),
              form.language,
              Object.entries(LANGUAGES).map(([value, label]) => ({ value, label })),
              (language) => {
                svc.update((f) => ({ ...f, language }));
                void svc.checkModel(language);
              },
            )}
          </SetRow>
          <SetRow label={t('set.model')}>
            {select(
              t('set.model'),
              form.model,
              MODELS.map((m) => ({ value: m, label: m })),
              (model) => svc.update((f) => ({ ...f, model })),
            )}
          </SetRow>
          <SetRow label={t('gen.speed')}>
            {select(
              t('gen.speed'),
              form.effort,
              EFFORTS.map((e) => ({ value: e, label: t(`adv.effort_${e}`) })),
              (effort) => svc.update((f) => ({ ...f, effort })),
            )}
          </SetRow>
        </SetSection>
        <SetSection title={t('adv.program')}>
          <SetRow label={t('set.autostart')}>
            <Toggle
              label={t('set.autostart')}
              checked={form.autostart}
              onChange={(autostart) => svc.update((f) => ({ ...f, autostart }))}
            />
          </SetRow>
          <SetRow label={t('gen.updates')}>
            <Toggle
              label={t('gen.updates')}
              checked={updates}
              onChange={(on) =>
                svc.update((f) => ({ ...f, app: { ...f.app, update_check: on, update_install_on_quit: on } }))
              }
            />
          </SetRow>
        </SetSection>
      </div>
      <div className="set-column">
        <VoiceSection />
        <SetSection
          title={t('adv.projects')}
          aside={
            <Button variant="key" onClick={() => void addFolder()}>
              + {t('set.add')}
            </Button>
          }
        >
          {form.project_roots.length ? null : <div className="set-empty">{t('gen.projects_none')}</div>}
          {form.project_roots.map((r) => (
            <SetRow key={r} label={r}>
              <Button
                variant="key"
                onClick={() => svc.update((f) => ({ ...f, project_roots: f.project_roots.filter((x) => x !== r) }))}
                aria-label={t('set.remove')}
              >
                ✕
              </Button>
            </SetRow>
          ))}
        </SetSection>
      </div>
    </div>
  );
}
