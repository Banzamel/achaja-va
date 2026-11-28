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
import { SetRow } from './SetRow.tsx';
import { SetSection } from './SetSection.tsx';

export function VoiceSection() {
  const t = useT();
  const svc = useService(SettingsService);
  const { form, devices } = useStore(svc.store);
  const [found, setFound] = useState('');
  if (!form) return null;
  const v = form.voice;
  const set = (patch: Partial<typeof v>) => svc.update((f) => ({ ...f, voice: { ...f.voice, ...patch } }));
  const devicesOf = (names: string[], current: string) => {
    const shown = matchDevice(current, names);
    const all = shown && !names.includes(shown) ? [shown, ...names] : names;
    return [{ value: '', label: t('set.default_dev') }, ...all.map((n) => ({ value: n, label: n }))];
  };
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
  const find = async () => {
    setFound(t('set.searching'));
    const speakers = await commands.castDiscover().catch(() => []);
    if (!speakers.length) return setFound(t('set.none_found'));
    set({ cast_enabled: true, cast_name: speakers[0].name, cast_host: speakers[0].host });
    setFound('');
  };
  const rate = rateKey(v.rate);
  const rates = [
    ...RATES.map(([k]) => ({ value: k, label: t(`gen.rate_${k}`) })),
    ...(rate === 'custom' ? [{ value: 'custom', label: v.rate }] : []),
  ];
  return (
    <SetSection title={t('gen.voice')}>
      <SetRow label={t('set.mic')}>
        {select(
          t('set.mic'),
          matchDevice(v.microphone, devices.input),
          devicesOf(devices.input, v.microphone),
          (microphone) => set({ microphone }),
        )}
      </SetRow>
      <SetRow label={t('gen.speaker')}>
        {select(
          t('gen.speaker'),
          matchDevice(v.local_device, devices.output),
          devicesOf(devices.output, v.local_device),
          (local_device) => set({ local_device }),
        )}
      </SetRow>
      <SetRow label={t('gen.rate')}>
        {select(t('gen.rate'), rate, rates, (k) => set({ rate: RATES.find(([r]) => r === k)?.[1] ?? v.rate }))}
      </SetRow>
      <SetRow label={t('gen.cast')} hint={v.cast_host ? `${v.cast_name || v.cast_host}` : found || t('gen.cast_hint')}>
        <div className="set-inline">
          <Button variant="key" onClick={() => void find()}>
            {t('gen.cast_find')}
          </Button>
          <Toggle
            label={t('gen.cast')}
            checked={v.cast_enabled}
            disabled={!v.cast_host}
            onChange={(cast_enabled) => set({ cast_enabled })}
          />
        </div>
      </SetRow>
      {found === t('set.none_found') || (v.cast_enabled && !v.cast_name) ? (
        <SetRow label={t('set.cast_host')} hint={t('gen.cast_host_hint')}>
          <input
            className="input"
            value={v.cast_host}
            placeholder="192.168.1.20"
            aria-label={t('set.cast_host')}
            onChange={(e) => set({ cast_host: e.target.value.trim() })}
          />
        </SetRow>
      ) : null}
      {v.cast_enabled ? (
        <SetRow label={t('gen.cast_default')}>
          <Toggle
            label={t('gen.cast_default')}
            checked={v.default_cast}
            onChange={(default_cast) => set({ default_cast })}
          />
        </SetRow>
      ) : null}
    </SetSection>
  );
}
