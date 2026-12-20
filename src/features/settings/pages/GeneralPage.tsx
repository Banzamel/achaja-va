// General, in two columns on one screen: Achaja (language, model, answer speed) and the program
// (start with the system, update by itself, Achaja's own Claude account) and the background on the left; the voice (microphone, speaker, speech rate,
// a Google Cast speaker found with one click) and the project folders on the right.
import type { SettingsForm } from '../../../core/settings/types.ts';
import { EFFORTS, LANGUAGES, MODELS } from '../../../core/settings/types.ts';
import { pickFolder } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { BridgeSection } from '../components/BridgeSection.tsx';
import { LookSection } from '../components/LookSection.tsx';
import { SelectBox } from '../components/SelectBox.tsx';
import { SetRow } from '../components/SetRow.tsx';
import { SetSection } from '../components/SetSection.tsx';
import { VoiceSection } from '../components/VoiceSection.tsx';
import { SettingsService } from '../SettingsService.ts';

export function GeneralPage() {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  if (!form) return null;
  const set = (patch: Partial<SettingsForm>) => service.update((settings) => ({ ...settings, ...patch }));

  const languages = Object.entries(LANGUAGES).map(([value, label]) => ({ value, label }));
  const models = MODELS.map((model) => ({ value: model, label: model }));
  const efforts = EFFORTS.map((effort) => ({ value: effort, label: t(`adv.effort_${effort}`) }));

  // A new language may need its speech model downloaded first.
  const setLanguage = (language: string) => {
    set({ language });
    void service.checkModel(language);
  };

  // One switch for both: check for updates and install them on quit.
  const updates = form.app.update_check && form.app.update_install_on_quit;
  const setUpdates = (on: boolean) =>
    service.update((settings) => ({
      ...settings,
      app: { ...settings.app, update_check: on, update_install_on_quit: on },
    }));

  const setOwnAccount = (on: boolean) =>
    service.update((settings) => ({ ...settings, app: { ...settings.app, own_claude_account: on } }));

  const addFolder = async () => {
    const path = await pickFolder();
    if (path && !form.project_roots.includes(path))
      service.update((settings) => ({ ...settings, project_roots: [...settings.project_roots, path] }));
  };
  const removeFolder = (root: string) =>
    service.update((settings) => ({ ...settings, project_roots: settings.project_roots.filter((x) => x !== root) }));

  return (
    <div className="set-columns">
      <div className="set-column">
        <SetSection title={t('gen.basics')}>
          <SetRow label={t('set.language')}>
            <SelectBox label={t('set.language')} value={form.language} options={languages} onChange={setLanguage} />
          </SetRow>
          <SetRow label={t('set.model')}>
            <SelectBox
              label={t('set.model')}
              value={form.model}
              options={models}
              onChange={(model) => set({ model })}
            />
          </SetRow>
          <SetRow label={t('gen.speed')}>
            <SelectBox
              label={t('gen.speed')}
              value={form.effort}
              options={efforts}
              onChange={(effort) => set({ effort })}
            />
          </SetRow>
        </SetSection>
        <SetSection title={t('adv.program')}>
          <SetRow label={t('set.autostart')}>
            <Toggle label={t('set.autostart')} checked={form.autostart} onChange={(autostart) => set({ autostart })} />
          </SetRow>
          <SetRow label={t('gen.updates')}>
            <Toggle label={t('gen.updates')} checked={updates} onChange={setUpdates} />
          </SetRow>
          <SetRow label={t('gen.own_account')} hint={t('gen.own_account_hint')}>
            <Toggle label={t('gen.own_account')} checked={form.app.own_claude_account} onChange={setOwnAccount} />
          </SetRow>
        </SetSection>
        <LookSection />
        <BridgeSection />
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
          {form.project_roots.map((root) => (
            <SetRow key={root} label={root}>
              <Button variant="key" onClick={() => removeFolder(root)} aria-label={t('set.remove')}>
                ✕
              </Button>
            </SetRow>
          ))}
        </SetSection>
      </div>
    </div>
  );
}
