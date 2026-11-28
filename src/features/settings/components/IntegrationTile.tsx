// One integration as a tile: its icon and name, what it gives in a few words, the state as a
// coloured dot, and the buttons that fit the state.
import type { ReactNode } from 'react';
import type { State } from '../../../core/integrations/groups.ts';
import { useT } from '../../../shared/i18n/useT.ts';
import { Icon, type IconName } from '../../../shared/ui/Icon.tsx';

interface Props {
  icon: IconName;
  name: string;
  hint: string;
  state: State;
  stateText?: string;
  children: ReactNode;
}

export function IntegrationTile({ icon, name, hint, state, stateText, children }: Props) {
  const t = useT();
  return (
    <div className={`int-tile ${state}`}>
      <div className="int-head">
        <span className="int-icon">
          <Icon name={icon} size={22} />
        </span>
        <div className="int-name">
          <b>{name}</b>
          <span className={`int-state mcp-${state}`}>
            <i />
            {stateText ?? t(`int.state_${state}`)}
          </span>
        </div>
      </div>
      <div className="int-hint">{hint}</div>
      <div className="int-buttons">{children}</div>
    </div>
  );
}
