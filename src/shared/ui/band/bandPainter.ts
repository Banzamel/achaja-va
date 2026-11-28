// The band of processor traces under the header (and in the settings sidebar): a chip in the
// middle, the main trace and branches bent at 45° to both sides, ending in vias, fading towards
// the ends. While Achaja listens, thinks or speaks the core pulses in the state's colour and data
// packets run along the traces. A port of the Python window's ornament.py.
import { blend, type Palette } from '../../../core/theme/palettes.ts';

// Each branch: where it leaves the main trace and where it ends (as a part of the span), and
// whether it bends up (-1) or down (1).
const BRANCHES: [number, number, number][] = [
  [0.06, -1, 0.42],
  [0.22, 1, 0.66],
  [0.5, -1, 0.9],
  [0.72, 1, 0.97],
];

// Traces are stroked in pieces of about this many pixels, each faded on its own.
const PIECE = 6;

type Point = [number, number];

interface Trace {
  points: Point[];
  via: boolean;
  // which of the three trace colours it takes
  hue: number;
}

// Sizes shared by all parts of one drawing.
interface Layout {
  height: number;
  centerX: number;
  mid: number;
  // half the chip's width
  chip: number;
  lineWidth: number;
  background: string;
}

// The traces of both sides: the straight main trace and the branches leaving it at 45°.
function traces(centerX: number, chip: number, span: number, mid: number, lane: number): Trace[] {
  const out: Trace[] = [];
  for (const side of [-1, 1]) {
    const x = (fraction: number) => centerX + side * (chip + fraction * span);
    out.push({
      points: [
        [x(0), mid],
        [x(1), mid],
      ],
      via: false,
      hue: 0,
    });
    BRANCHES.forEach(([start, direction, end], i) => {
      const y = mid + direction * lane;
      const startX = x(start);
      out.push({
        points: [
          [startX, mid],
          [startX + side * lane, y],
          [x(end), y],
        ],
        via: true,
        hue: (i + (side > 0 ? 1 : 0)) % 3,
      });
    });
  }
  return out;
}

export function drawBand(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  palette: Palette,
  backgroundKey: string,
  color: string,
  active: boolean,
  now: number,
) {
  ctx.clearRect(0, 0, width, height);
  const centerX = width / 2;
  const chip = height * 0.55;
  const layout: Layout = {
    height,
    centerX,
    mid: height / 2,
    chip,
    lineWidth: Math.max(1, height * 0.07),
    background: palette[backgroundKey] ?? palette.bg,
  };
  const lane = height * 0.3;
  const span = centerX - chip - height * 0.2;
  for (const trace of traces(centerX, chip, span, layout.mid, lane)) {
    drawTrace(ctx, layout, palette, trace, active);
    if (active) drawPacket(ctx, layout, trace, color, now);
  }
  drawCore(ctx, layout, palette, color, active, now);
}

// 0 at the centre of the band, 1 at its ends.
function fromCenter(layout: Layout, x: number): number {
  return Math.abs(x - layout.centerX) / (layout.centerX || 1);
}

// The colour faded into the background the further it is from the centre.
function faded(layout: Layout, color: string, distance: number): string {
  return blend(layout.background, color, Math.max(0, (1 - distance) ** 1.3));
}

function drawTrace(ctx: CanvasRenderingContext2D, layout: Layout, palette: Palette, trace: Trace, active: boolean) {
  const traceColor = [palette.trace, palette.trace2, palette.trace3][trace.hue];
  const neon = [palette.accent, palette.cyan, palette.violet][trace.hue];
  const line = blend(traceColor, neon, active ? 0.55 : 0.4);
  const glow = blend(layout.background, traceColor, 0.45);
  const { points } = trace;
  for (let i = 0; i + 1 < points.length; i++) strokeSegment(ctx, layout, points[i], points[i + 1], glow, line);
  if (!trace.via) return;
  const [viaX, viaY] = points[points.length - 1];
  ctx.beginPath();
  ctx.arc(viaX, viaY, layout.height * 0.1, 0, Math.PI * 2);
  ctx.fillStyle = layout.background;
  ctx.fill();
  ctx.strokeStyle = faded(layout, neon, fromCenter(layout, viaX) * 0.85);
  ctx.lineWidth = layout.lineWidth;
  ctx.stroke();
}

// One straight part of a trace: a wide glow under the line, both fading piece by piece.
function strokeSegment(
  ctx: CanvasRenderingContext2D,
  layout: Layout,
  [startX, startY]: Point,
  [endX, endY]: Point,
  glow: string,
  line: string,
) {
  const pieces = Math.max(1, Math.floor(Math.abs(endX - startX) / PIECE));
  for (let i = 0; i < pieces; i++) {
    const [t0, t1] = [i / pieces, (i + 1) / pieces];
    const distance = fromCenter(layout, startX + ((endX - startX) * (t0 + t1)) / 2);
    const strokes: [string, number][] = [
      [faded(layout, glow, distance), layout.lineWidth * 3],
      [faded(layout, line, distance), layout.lineWidth],
    ];
    for (const [color, width] of strokes) {
      ctx.beginPath();
      ctx.moveTo(startX + (endX - startX) * t0, startY + (endY - startY) * t0);
      ctx.lineTo(startX + (endX - startX) * t1, startY + (endY - startY) * t1);
      ctx.strokeStyle = color;
      ctx.lineWidth = width;
      ctx.stroke();
    }
  }
}

// A data packet running along the trace; every trace has its own speed and phase, so the
// packets do not move in step.
function drawPacket(ctx: CanvasRenderingContext2D, layout: Layout, trace: Trace, color: string, now: number) {
  const { points, via } = trace;
  const lengths = points.slice(1).map((point, i) => Math.hypot(point[0] - points[i][0], point[1] - points[i][1]));
  const total = lengths.reduce((sum, length) => sum + length, 0) || 1;
  const speed = via ? 0.8 : 0.55;
  const lanePhase = (points[points.length - 1][1] - layout.mid) * 0.01;
  const startPhase = points[0][0] * 0.003;
  let along = ((now * speed + lanePhase + startPhase) % 1) * total;
  for (let i = 0; i < lengths.length; i++) {
    if (along <= lengths[i]) {
      const t = along / (lengths[i] || 1);
      const x = points[i][0] + (points[i + 1][0] - points[i][0]) * t;
      const y = points[i][1] + (points[i + 1][1] - points[i][1]) * t;
      drawDot(ctx, layout, x, y, color);
      return;
    }
    along -= lengths[i];
  }
}

// The packet itself: a soft halo and a solid centre, fading towards the ends like the traces.
function drawDot(ctx: CanvasRenderingContext2D, layout: Layout, x: number, y: number, color: string) {
  const distance = fromCenter(layout, x);
  for (const [radius, mix] of [
    [layout.height * 0.22, 0.75],
    [layout.height * 0.12, 0],
  ]) {
    ctx.beginPath();
    ctx.arc(x, y, radius, 0, Math.PI * 2);
    ctx.fillStyle = blend(color, layout.background, Math.min(1, mix + distance * 0.8));
    ctx.fill();
  }
}

// The chip in the middle: its glow while active, the pins, the body and the pulsing core.
function drawCore(
  ctx: CanvasRenderingContext2D,
  layout: Layout,
  palette: Palette,
  color: string,
  active: boolean,
  now: number,
) {
  const { centerX, mid, chip, height } = layout;
  const pulse = active ? 0.5 + 0.5 * Math.sin(now * 4) : 0;
  const halfHeight = height * 0.36;
  if (active) {
    const glow = chip * (1.25 + 0.2 * pulse);
    ctx.fillStyle = blend(color, palette.bg, 0.82 - 0.1 * pulse);
    ctx.fillRect(centerX - glow, mid - halfHeight * 1.5, glow * 2, halfHeight * 3);
  }
  ctx.strokeStyle = palette.accent;
  ctx.lineWidth = layout.lineWidth;
  // four pins above and four below
  for (let i = 0; i < 4; i++) {
    const x = centerX - chip * 0.66 + i * chip * 0.44;
    for (const side of [-1, 1]) {
      ctx.beginPath();
      ctx.moveTo(x, mid + side * halfHeight);
      ctx.lineTo(x, mid + side * (halfHeight + height * 0.13));
      ctx.stroke();
    }
  }
  ctx.fillStyle = palette.surface2;
  ctx.fillRect(centerX - chip, mid - halfHeight, chip * 2, halfHeight * 2);
  ctx.strokeRect(centerX - chip, mid - halfHeight, chip * 2, halfHeight * 2);
  const coreSize = height * (0.13 + 0.04 * pulse);
  ctx.fillStyle = active ? blend(palette.accent, color, 0.5 + 0.5 * pulse) : palette.accent;
  ctx.fillRect(centerX - coreSize, mid - coreSize, coreSize * 2, coreSize * 2);
}
