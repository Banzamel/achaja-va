// The voice: the microphone and the speaker (the system's default unless picked), how fast Achaja
// speaks, and a Google Cast speaker found on the network with one click (an address by hand only
// when the search does not find it).
import { useState } from 'react';
import { matchDevice } from '../../../core/settings/form.ts';
import { RATES, rateKey } from '../../../core/settings/quiet.ts';
import { commands } from '../../../platform/index.ts';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Toggle } from '../../../shared/ui/Toggle.tsx';
import { SettingsService } from '../SettingsService.ts';
import { SelectBox, type SelectOption } from './SelectBox.tsx';
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

export function VoiceSection() {
  const t = useT();
  const service = useService(SettingsService);
  const { form, devices } = useStore(service.store);
  const [found, setFound] = useState('');
  if (!form) return null;
  const voice = form.voice;
  const set = (patch: Partial<typeof voice>) =>
    service.update((settings) => ({ ...settings, voice: { ...settings.voice, ...patch } }));

  // A saved device that is unplugged now stays in the list, so the choice is not lost silently.
  const devicesOf = (names: string[], current: string): SelectOption[] => {
    const shown = matchDevice(current, names);
    const all = shown && !names.includes(shown) ? [shown, ...names] : names;
    return [{ value: '', label: t('set.default_dev') }, ...all.map((name) => ({ value: name, label: name }))];
  };

  const find = async () => {
    setFound(t('set.searching'));
    const speakers = await commands.castDiscover().catch(() => []);
    if (!speakers.length) return setFound(t('set.none_found'));
    set({ cast_enabled: true, cast_name: speakers[0].name, cast_host: speakers[0].host });
    setFound('');
  };

  const rate = rateKey(voice.rate);
  const rates = [
    ...RATES.map(([key]) => ({ value: key, label: t(`gen.rate_${key}`) })),
    ...(rate === 'custom' ? [{ value: 'custom', label: voice.rate }] : []),
  ];
  const setRate = (key: string) => set({ rate: RATES.find(([known]) => known === key)?.[1] ?? voice.rate });
  const castHint = voice.cast_host ? voice.cast_name || voice.cast_host : found || t('gen.cast_hint');
  const askHost = found === t('set.none_found') || (voice.cast_enabled && !voice.cast_name);

  return (
    <SetSection title={t('gen.voice')}>
      <SetRow label={t('set.mic')}>
        <SelectBox
          label={t('set.mic')}
          value={matchDevice(voice.microphone, devices.input)}
          options={devicesOf(devices.input, voice.microphone)}
          onChange={(microphone) => set({ microphone })}
        />
      </SetRow>
      <SetRow label={t('gen.speaker')}>
        <SelectBox
          label={t('gen.speaker')}
          value={matchDevice(voice.local_device, devices.output)}
          options={devicesOf(devices.output, voice.local_device)}
          onChange={(local_device) => set({ local_device })}
        />
      </SetRow>
      <SetRow label={t('gen.rate')}>
        <SelectBox label={t('gen.rate')} value={rate} options={rates} onChange={setRate} />
      </SetRow>
      <SetRow label={t('gen.cast')} hint={castHint}>
        <div className="set-inline">
          <Button variant="key" onClick={() => void find()}>
            {t('gen.cast_find')}
          </Button>
          <Toggle
            label={t('gen.cast')}
            checked={voice.cast_enabled}
            disabled={!voice.cast_host}
            onChange={(cast_enabled) => set({ cast_enabled })}
          />
        </div>
      </SetRow>
      {askHost ? (
        <SetRow label={t('set.cast_host')} hint={t('gen.cast_host_hint')}>
          <input
            className="input"
            value={voice.cast_host}
            placeholder="192.168.1.20"
            aria-label={t('set.cast_host')}
            onChange={(e) => set({ cast_host: e.target.value.trim() })}
          />
        </SetRow>
      ) : null}
      {voice.cast_enabled ? (
        <SetRow label={t('gen.cast_default')}>
          <Toggle
            label={t('gen.cast_default')}
            checked={voice.default_cast}
            onChange={(default_cast) => set({ default_cast })}
          />
        </SetRow>
      ) : null}
    </SetSection>
  );
}
