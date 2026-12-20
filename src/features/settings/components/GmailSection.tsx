// Notifications · Gmail's tidying: whether Achaja proposes labels (made through the Gmail
// connector) and how it makes Gmail filters - after a yes, on its own, or not at all. Filters are
// imported through Claude in Chrome, so without it they wait as a file to import by hand.
import { connected } from '../../../core/integrations/groups.ts';
import type { Integrations } from '../../../core/integrations/types.ts';
import type { GmailForm } from '../../../core/settings/types.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SelectBox } from './SelectBox.tsx';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

const MODES: GmailForm['filters'][] = ['ask', 'auto', 'off'];

export function GmailSection({ data }: { data: Integrations | null }) {
  const t = useT();
  const service = useService(SettingsService);
  const { form } = useStore(service.store);
  if (!form) return null;
  const gmail = form.gmail;
  const set = (patch: Partial<GmailForm>) =>
    service.update((settings) => ({ ...settings, gmail: { ...settings.gmail, ...patch } }));
  const ready = connected(data, 'gmail');
  const options = MODES.map((value) => ({ value, label: t(`gm.filters_${value}`) }));
  return (
    <SetSection title={t('gm.title')}>
      {!ready ? <div className="set-empty">{t('gm.need')}</div> : null}
      <SetRow label={t('gm.labels')} hint={t('gm.labels_hint')} disabled={!ready}>
        <Toggle
          label={t('gm.labels')}
          checked={gmail.labels}
          disabled={!ready}
          onChange={(labels) => set({ labels })}
        />
      </SetRow>
      <SetRow label={t('gm.filters')} hint={t('gm.filters_hint')} disabled={!ready}>
        <SelectBox
          label={t('gm.filters')}
          value={gmail.filters}
          options={options}
          onChange={(filters) => set({ filters: filters as GmailForm['filters'] })}
        />
      </SetRow>
    </SetSection>
  );
}
