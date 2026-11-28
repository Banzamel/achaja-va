// A plain drop-down for a settings row: the row shows the name, so the label is only read aloud.
export interface SelectOption {
  value: string;
  label: string;
}

interface Props {
  label: string;
  value: string;
  options: SelectOption[];
  onChange: (value: string) => void;
}

export function SelectBox({ label, value, options, onChange }: Props) {
  return (
    <select className="input select" value={value} aria-label={label} onChange={(e) => onChange(e.target.value)}>
      {options.map((option) => (
        <option key={option.value} value={option.value}>
          {option.label}
        </option>
      ))}
    </select>
  );
}
