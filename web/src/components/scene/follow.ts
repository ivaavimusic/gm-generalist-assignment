import type { LonLat } from "@/lib/engine";
import type { Frame } from "./types";

const TOL = 2e-7; // degrees, about 2 cm

/**
 * While the plot is being moved, a 3D shape made for the plot a moment ago lags one engine run behind. If the
 * plot now is that same outline only shifted (same corners, any order), shift the shape's frame by the same
 * amount, so it follows the pointer at once; the engine's next result then replaces it. Any other change
 * (resize, a corner moved) keeps the frame as it was made.
 */
export function followFrame(frame: Frame, madeFor: LonLat[] | null | undefined, now: LonLat[] | null | undefined): Frame {
  if (!madeFor?.length || !now?.length || madeFor.length !== now.length) return frame;
  const dx = now[0][0] - madeFor[0][0];
  const dy = now[0][1] - madeFor[0][1];
  if (Math.abs(dx) < TOL && Math.abs(dy) < TOL) return frame;
  // the engine may start the outline at another corner, so match each corner to any shifted one
  for (const p of madeFor) {
    const hit = now.some((q) => Math.abs(q[0] - p[0] - dx) < TOL && Math.abs(q[1] - p[1] - dy) < TOL);
    if (!hit) return frame;
  }
  return { ...frame, lon0: frame.lon0 + dx, lat0: frame.lat0 + dy };
}
