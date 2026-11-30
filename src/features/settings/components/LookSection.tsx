// The window's background in General settings: the night sky, the desktop wallpaper (blurred or
// clear), an image from disk or a solid colour, and how much a picture is dimmed under the panels.
import { BACKGROUNDS, PICTURE_BACKGROUNDS, type Background } from '../../../core/look/look.ts';
import type { LookForm } from '../../../core/settings/types.ts';
import { pickImage } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SelectBox } from './SelectBox.tsx';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

const MAX_DIM = 80;
const DIM_STEP = 5;

export function LookSection() {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  if (!form) return null;
  const look = form.look;
  const set = (patch: Partial<LookForm>) =>
    service.update((settings) => ({ ...settings, look: { ...settings.look, ...patch } }));
  const options = BACKGROUNDS.map((value) => ({ value, label: t(`look.bg_${value}`) }));
  const picture = PICTURE_BACKGROUNDS.includes(look.background);

  const pick = async () => {
    const path = await pickImage();
    if (path) set({ background: 'image', background_image: path });
  };

  return (
    <SetSection title={t('look.section')}>
      <SetRow label={t('look.background')} hint={t(`look.bg_${look.background}_hint`)}>
        <SelectBox
          label={t('look.background')}
          value={look.background}
          options={options}
          onChange={(background) => set({ background: background as Background })}
        />
      </SetRow>
      {look.background === 'image' ? (
        <SetRow label={t('look.image')} hint={look.background_image || undefined}>
          <Button variant="key" onClick={() => void pick()}>
            {t('look.pick')}
          </Button>
        </SetRow>
      ) : null}
      {picture ? (
        <SetRow label={t('look.dim')} hint={`${look.background_dim} %`}>
          <input
            type="range"
            className="range"
            min={0}
            max={MAX_DIM}
            step={DIM_STEP}
            value={look.background_dim}
            aria-label={t('look.dim')}
            onChange={(e) => set({ background_dim: Number(e.target.value) })}
          />
        </SetRow>
      ) : null}
    </SetSection>
  );
}
