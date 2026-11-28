// The approved design's background: a dark night sky with a violet glow in the middle and a faint
// field of stars (light theme: a pale lilac haze, no stars). Drawn once per size; no animation.
import { useEffect, useRef } from 'react';

// The canvas never gets wider than this: stars need no 4K detail and a smaller bitmap is cheaper.
const MAX_WIDTH_PX = 2400;
const STAR_COUNT = 320;
const BIG_STAR_SHARE = 0.08;
const BIG_STAR_PX = 2.4;
const SMALL_STAR_PX = 1.2;
const MIN_ALPHA = 0.2;
const ALPHA_RANGE = 0.55;
// Stars fill only the upper 80% of the sky.
const SKY_HEIGHT_SHARE = 0.8;
// A fixed seed (Park-Miller generator) keeps the same sky on every redraw.
const SEED = 7;
const MODULUS = 2147483647;
const MULTIPLIER = 16807;

function drawStars(canvas: HTMLCanvasElement) {
  const width = canvas.offsetWidth;
  const height = canvas.offsetHeight;
  if (!width || !height) return;
  canvas.width = Math.min(width, MAX_WIDTH_PX);
  canvas.height = Math.round((canvas.width * height) / width);
  const context = canvas.getContext('2d');
  if (!context) return;
  context.clearRect(0, 0, canvas.width, canvas.height);
  const dark = document.documentElement.dataset.theme !== 'light';
  if (!dark) return;

  context.fillStyle = '#ffffff';
  let seed = SEED;
  const random = () => {
    seed = (seed * MULTIPLIER) % MODULUS;
    return seed / MODULUS;
  };
  for (let i = 0; i < STAR_COUNT; i++) {
    const size = random() < BIG_STAR_SHARE ? BIG_STAR_PX : SMALL_STAR_PX;
    context.globalAlpha = MIN_ALPHA + random() * ALPHA_RANGE;
    context.fillRect(random() * canvas.width, random() * canvas.height * SKY_HEIGHT_SHARE, size, size);
  }
}

export function SpaceSky() {
  const canvas = useRef<HTMLCanvasElement>(null);

  useEffect(() => {
    const draw = () => {
      if (canvas.current) drawStars(canvas.current);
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
