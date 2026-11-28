// The approved design's background: a dark night sky with a violet glow in the middle and a faint
// field of stars (light theme: a pale lilac haze, no stars). Drawn once per size; no animation.
import { useEffect, useRef } from 'react';

export function SpaceSky() {
  const canvas = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const draw = () => {
      const c = canvas.current;
      if (!c) return;
      const w = c.offsetWidth;
      const h = c.offsetHeight;
      if (!w || !h) return;
      c.width = Math.min(w, 2400);
      c.height = Math.round((c.width * h) / w);
      const g = c.getContext('2d');
      if (!g) return;
      g.clearRect(0, 0, c.width, c.height);
      const dark = document.documentElement.dataset.theme !== 'light';
      if (!dark) return;
      g.fillStyle = '#ffffff';
      let seed = 7;
      const rnd = () => {
        seed = (seed * 16807) % 2147483647;
        return seed / 2147483647;
      };
      for (let i = 0; i < 320; i++) {
        const s = rnd() < 0.08 ? 2.4 : 1.2;
        g.globalAlpha = 0.2 + rnd() * 0.55;
        g.fillRect(rnd() * c.width, rnd() * c.height * 0.8, s, s);
      }
    };
    draw();
    window.addEventListener('resize', draw);
    const watch = new MutationObserver(draw);
    watch.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
    return () => {
      window.removeEventListener('resize', draw);
      watch.disconnect();
    };
  }, []);
  return (
    <div className="backdrop" aria-hidden="true">
      <div className="backdrop-sky" />
      <canvas className="backdrop-stars" ref={canvas} />
    </div>
  );
}
