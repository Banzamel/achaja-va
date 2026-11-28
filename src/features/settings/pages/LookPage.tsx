// Look: what shows behind the glass panels (the desktop wallpaper, a picked image or a solid
// colour), how big everything is (automatic for 2K / 4K screens, or fixed) and the quick commands.
import type { LookForm } from '../../../core/settings/types.ts';
import { pickImage } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Check } from '../../../shared/ui/Check.tsx';
import { Field } from '../../../shared/ui/Field.tsx';
import { SelectField } from '../../../shared/ui/SelectField.tsx';
import { QuickActionsEditor } from '../components/QuickActionsEditor.tsx';
import { SettingsService } from '../SettingsService.ts';

const BACKGROUNDS: LookForm['background'][] = ['space', 'wallpaper', 'image', 'solid'];
const SCALES = ['auto', '1', '1.25', '1.5', '1.75', '2'];

export function LookPage() {
  const t = useT();
  const svc = useService(SettingsService);
  const { form } = useStore(svc.store);
  if (!form) return null;
  const l = form.look;
  const set = (patch: Partial<LookForm>) => svc.update((f) => ({ ...f, look: { ...f.look, ...patch } }));
  const pick = async () => {
    const path = await pickImage();
    if (path) set({ background_image: path, background: 'image' });
  };
  return (
    <div className="column-gap">
      <div className="page-grid">
        <SelectField label={t('look.background')} value={l.background} options={BACKGROUNDS.map((b) => ({ value: b, label: t(`look.bg_${b}`) }))} onChange={(background) => set({ background: background as LookForm['background'] })} />
        <SelectField label={t('look.scale')} value={l.ui_scale} options={SCALES.map((s) => ({ value: s, label: s === 'auto' ? t('look.scale_auto') : `${Math.round(Number(s) * 100)}%` }))} onChange={(ui_scale) => set({ ui_scale })} />
        {l.background === 'image' ? (
          <>
            <Field label={t('look.image')} value={l.background_image} onChange={(background_image) => set({ background_image })} />
            <div className="align-end"><Button onClick={() => void pick()}>{t('look.pick')}</Button></div>
          </>
        ) : null}
      </div>
      <div className="muted small">{t(`look.bg_${l.background}_hint`)}</div>
      <Check label={t('look.fullscreen')} checked={l.fullscreen} onChange={(fullscreen) => set({ fullscreen })} />
      <fieldset className="card group">
        <legend>{t('look.quick')}</legend>
        <div className="muted small">{t('look.quick_hint')}</div>
        <QuickActionsEditor actions={l.quick_actions} onChange={(quick_actions) => set({ quick_actions })} />
      </fieldset>
    </div>
  );
}
