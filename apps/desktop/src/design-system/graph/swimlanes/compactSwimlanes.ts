import type { SwimlaneSection } from "./types";

/** Drop empty lanes and repack x positions contiguously. */
export function compactSwimlanes(lanes: SwimlaneSection[], gap = 0): SwimlaneSection[] {
  if (!lanes.length) return [];

  const sorted = [...lanes].sort((a, b) => a.x - b.x);
  let xCursor = sorted[0].x;

  return sorted.map((lane, index) => {
    const x = index === 0 ? lane.x : xCursor;
    if (index > 0) {
      xCursor = x;
    }
    const packed = { ...lane, x };
    xCursor = packed.x + packed.w + gap;
    return packed;
  });
}
