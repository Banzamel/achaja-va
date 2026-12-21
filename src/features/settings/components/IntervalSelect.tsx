// How often something is checked, as a drop-down of sensible steps ("every 15 min"); a value set
// by hand in config.json that is not one of them still shows as it is.
import { useT } from '../../../shared/i18n/useT.ts';
import { SelectBox } from './SelectBox.tsx';

interface Props {
  label: string;
  minutes: number;
  steps: number[];
  onChange: (minutes: number) => void;
}

export function IntervalSelect({ label, minutes, steps, onChange }: Props) {
  const t = useT();
  const values = steps.includes(minutes) ? steps : [...steps, minutes].sort((a, b) => a - b);
  const options = values.map((value) => ({ value: String(value), label: t('not.every', { min: value }) }));
  return (
    <SelectBox label={label} value={String(minutes)} options={options} onChange={(value) => onChange(Number(value))} />
  );
}
