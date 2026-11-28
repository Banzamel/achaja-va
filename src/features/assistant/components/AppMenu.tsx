// The ☰ menu (also F10): large, readable entries with icons in the theme's colours.
import { useEffect, useRef, useState } from 'react';
import { useService } from '../../../shared/hooks/services.tsx';
import { useT } from '../../../shared/i18n/useT.ts';
import { Button } from '../../../shared/ui/Button.tsx';
import { useMenuActions, type MenuItem } from '../hooks/useMenuActions.ts';
import { AssistantService } from '../AssistantService.ts';

export function AppMenu() {
  const t = useT();
  const service = useService(AssistantService);
  const [open, setOpen] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  const items = useMenuActions(service);
  const toggle = () => setOpen((wasOpen) => !wasOpen);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'F10') {
        e.preventDefault();
        toggle();
      }
      if (e.key === 'Escape') setOpen(false);
    };
    const onClick = (e: MouseEvent) => {
      if (box.current && !box.current.contains(e.target as Node)) setOpen(false);
    };
    window.addEventListener('keydown', onKey);
    window.addEventListener('mousedown', onClick);
    return () => {
      window.removeEventListener('keydown', onKey);
      window.removeEventListener('mousedown', onClick);
    };
  }, []);

  return (
    <div className="menu-anchor" ref={box}>
      <Button variant="ghost" title={t('menu.tip')} onClick={toggle}>
        ☰
      </Button>
      {open ? (
        <div className="popup-menu card">
          {items.map((item, i) =>
            item ? (
              <MenuEntry key={item.label} item={item} onPick={() => setOpen(false)} />
            ) : (
              <div key={`sep${i}`} className="menu-sep" />
            ),
          )}
        </div>
      ) : null}
    </div>
  );
}

function MenuEntry({ item, onPick }: { item: MenuItem; onPick: () => void }) {
  const pick = () => {
    onPick();
    item.run();
  };
  return (
    <button type="button" className="menu-item" onClick={pick}>
      <span className="menu-icon">{item.icon}</span>
      <span>{item.label}</span>
    </button>
  );
}
