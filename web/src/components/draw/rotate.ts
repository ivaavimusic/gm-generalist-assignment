import type { LonLat } from "@/lib/engine";

/** Centre of the corners (good enough as a pivot for a plot). */
export function centreOf(r: LonLat[]): LonLat {
  const n = r.length;
  return [r.reduce((a, p) => a + p[0], 0) / n, r.reduce((a, p) => a + p[1], 0) / n];
}

/** Rotate a lon/lat ring about a pivot by `deg` (clockwise on the map), in local metres so shapes stay true. */
export function rotateRing(r: LonLat[], deg: number, pivot = centreOf(r)): LonLat[] {
  const ky = 110_574;
  const kx = 111_320 * Math.cos((pivot[1] * Math.PI) / 180);
  const t = (-deg * Math.PI) / 180;
  const [c, s] = [Math.cos(t), Math.sin(t)];
  return r.map(([lon, lat]) => {
    const x = (lon - pivot[0]) * kx;
    const y = (lat - pivot[1]) * ky;
    return [pivot[0] + (x * c - y * s) / kx, pivot[1] + (x * s + y * c) / ky];
  });
}
