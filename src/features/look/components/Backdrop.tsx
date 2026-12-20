// What is behind the glass panels: the design's night sky (the default), the desktop wallpaper or
// a picked image - shifted so it lines up with the desktop behind the window, slightly blurred
// (the clear wallpaper is not), under a veil as dark as the settings say - or nothing with a
// solid background.
import { useEffect } from 'react';
import { useService, useStore } from '../../../shared/hooks/services.tsx';
import { PICTURE_BACKGROUNDS } from '../../../core/look/look.ts';
import { LookService } from '../LookService.ts';

// The veil over a picture by default, in percent (Settings → General → Look).
const DEFAULT_DIM = 45;
import { SpaceSky } from './SpaceSky.tsx';

export function Backdrop() {
  const { look, url, box } = useStore(useService(LookService).store);
  const mode = look?.background ?? 'space';
  const picture = PICTURE_BACKGROUNDS.includes(mode) && !!url;
  const dim = (look?.background_dim ?? DEFAULT_DIM) / 100;
  // the Orzeł style is solid: no sky, no picture, no glass
  const solid = look?.style === 'orzel';
  const on = !solid && (mode === 'space' || picture);
  useEffect(() => {
    document.documentElement.dataset.glass = on ? 'on' : 'off';
  }, [on]);
  if (solid) return null;
  if (mode === 'space') return <SpaceSky />;
  if (!picture || !url) return null;
  const style = box ? { left: box.left, top: box.top, width: box.width, height: box.height } : { inset: 0 };
  return (
    <div className="backdrop" aria-hidden="true">
      <div
        className={`backdrop-picture ${mode === 'clear' ? 'sharp' : ''}`}
        style={{ ...style, backgroundImage: `url("${url}")` }}
      />
      <div className="backdrop-veil" style={{ opacity: dim }} />
    </div>
  );
}
