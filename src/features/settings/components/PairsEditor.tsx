// Headers (http) or environment variables (stdio) of a server: name, value and "secret". A saved
// secret shows as dots; leaving it empty keeps it.
import type { Pair } from '../../../core/integrations/types.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { Check } from '../../../shared/ui/Check.tsx';

interface Props {
  label: string;
  pairs: Pair[];
  onChange: (pairs: Pair[]) => void;
}

export function PairsEditor({ label, pairs, onChange }: Props) {
  const t = useT();
  const set = (i: number, patch: Partial<Pair>) =>
    onChange(pairs.map((pair, j) => (j === i ? { ...pair, ...patch } : pair)));
  const add = () => onChange([...pairs, { key: '', value: '', secret: false, has_value: false }]);
  return (
    <div className="column-gap">
      <div className="row-gap">
        <span className="field-label grow">{label}</span>
        <Button variant="key" onClick={add}>
          + {t('int.add_pair')}
        </Button>
      </div>
      {pairs.map((pair, i) => (
        <div key={i} className="row-gap pair-row">
          <input
            className="input"
            placeholder={t('int.pair_key')}
            value={pair.key}
            onChange={(e) => set(i, { key: e.target.value })}
          />
          <input
            className="input grow"
            type={pair.secret ? 'password' : 'text'}
            placeholder={pair.secret && pair.has_value ? '••••••' : t('int.pair_value')}
            value={pair.value}
            onChange={(e) => set(i, { value: e.target.value })}
          />
          <Check label={t('int.secret')} checked={pair.secret} onChange={(secret) => set(i, { secret })} />
          <Button variant="key" onClick={() => onChange(pairs.filter((_, j) => j !== i))}>
            ✕
          </Button>
        </div>
      ))}
    </div>
  );
}
