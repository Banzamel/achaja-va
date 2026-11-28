// What is behind the glass panels: the design's night sky (the default), the desktop wallpaper or
// a picked image - shifted so it lines up with the desktop behind the window, slightly blurred,
// with a veil for readable text - or nothing with a solid background.
import { useEffect } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { LookService } from '../LookService.ts';
import { SpaceSky } from './SpaceSky.tsx';

export function Backdrop() {
  const { look, url, box } = useStore(useService(LookService).store);
  const mode = look?.background ?? 'space';
  const picture = (mode === 'wallpaper' || mode === 'image') && !!url;
  const on = mode === 'space' || picture;
  useEffect(() => {
    document.documentElement.dataset.glass = on ? 'on' : 'off';
  }, [on]);
  if (mode === 'space') return <SpaceSky />;
  if (!picture || !url) return null;
  const style = box ? { left: box.left, top: box.top, width: box.width, height: box.height } : { inset: 0 };
  return (
    <div className="backdrop" aria-hidden="true">
      <div className="backdrop-picture" style={{ ...style, backgroundImage: `url("${url}")` }} />
      <div className="backdrop-veil" />
    </div>
  );
}
