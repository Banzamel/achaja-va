// The picture behind the glass panels: the desktop wallpaper (or the picked image) shifted so it
// lines up with the desktop behind the window, slightly blurred, with a veil for readable text.
// Nothing with a solid background or before the picture has loaded.
import { useEffect } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { LookService } from '../LookService.ts';

export function Backdrop() {
  const { look, url, box } = useStore(useService(LookService).store);
  const on = !!look && look.background !== 'solid' && !!url;
  useEffect(() => {
    document.documentElement.dataset.glass = on ? 'on' : 'off';
  }, [on]);
  if (!on || !url) return null;
  const style = box ? { left: box.left, top: box.top, width: box.width, height: box.height } : { inset: 0 };
  return (
    <div className="backdrop" aria-hidden="true">
      <div className="backdrop-picture" style={{ ...style, backgroundImage: `url("${url}")` }} />
      <div className="backdrop-veil" />
    </div>
  );
}
