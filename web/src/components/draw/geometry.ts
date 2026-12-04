import type { LonLat, Pt } from "@/lib/engine";

/** Local metres around an origin. Same WGS84 formula as the engine (`crates/engine/src/frame.rs`), so sizes agree with it. */
export type Frame = { lon0: number; lat0: number; kx: number; ky: number };

const A = 6_378_137;
const F = 1 / 298.257_223_563;

export function frameAt([lon0, lat0]: LonLat): Frame {
  const e2 = F * (2 - F);
  const phi = (lat0 * Math.PI) / 180;
  const w = 1 - e2 * Math.sin(phi) ** 2;
  const r = Math.PI / 180;
  return { lon0, lat0, kx: (A / Math.sqrt(w)) * Math.cos(phi) * r, ky: ((A * (1 - e2)) / w ** 1.5) * r };
}
export const toLocal = (f: Frame, p: LonLat): Pt => [(p[0] - f.lon0) * f.kx, (p[1] - f.lat0) * f.ky];
export const toLonLat = (f: Frame, p: Pt): LonLat => [f.lon0 + p[0] / f.kx, f.lat0 + p[1] / f.ky];

/** Centre of the corners. */
export function centreOf(r: LonLat[]): LonLat {
  const n = r.length;
  return [r.reduce((a, p) => a + p[0], 0) / n, r.reduce((a, p) => a + p[1], 0) / n];
}

/** Distance in metres between two points a plot apart. */
export function distance(a: LonLat, b: LonLat): number {
  const [x, y] = toLocal(frameAt(a), b);
  return Math.hypot(x, y);
}

const rot = ([x, y]: Pt, t: number): Pt => {
  const [c, s] = [Math.cos(t), Math.sin(t)];
  return [x * c - y * s, x * s + y * c];
};

/**
 * The plot's own frame: the bounding rectangle of the corners at a given orientation.
 * `angle` is the direction of the width axis in radians, counter-clockwise from east.
 * `u` runs along the width, `v` along the depth, both in metres from the box centre.
 */
export type Box = { centre: LonLat; angle: number; w: number; h: number; frame: Frame };

export function boxOf(ring: LonLat[], angle: number): Box {
  const f0 = frameAt(centreOf(ring));
  let [u0, u1, v0, v1] = [Infinity, -Infinity, Infinity, -Infinity];
  for (const p of ring) {
    const [u, v] = rot(toLocal(f0, p), -angle);
    u0 = Math.min(u0, u);
    u1 = Math.max(u1, u);
    v0 = Math.min(v0, v);
    v1 = Math.max(v1, v);
  }
  const centre = toLonLat(f0, rot([(u0 + u1) / 2, (v0 + v1) / 2], angle));
  return { centre, angle, w: u1 - u0, h: v1 - v0, frame: frameAt(centre) };
}
export const toUV = (b: Box, p: LonLat): Pt => rot(toLocal(b.frame, p), -b.angle);
export const fromUV = (b: Box, uv: Pt): LonLat => toLonLat(b.frame, rot(uv, b.angle));

/** Orientation of the smallest rectangle that holds the plot, between -45 and 45 degrees (radians). */
export function minAreaAngle(ring: LonLat[]): number {
  const f = frameAt(centreOf(ring));
  const pts = ring.map((p) => toLocal(f, p)).sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  // convex hull (monotone chain); the smallest rectangle always lies along one of its edges
  const cross = (o: Pt, a: Pt, b: Pt) => (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
  const half = (src: Pt[]) => {
    const h: Pt[] = [];
    for (const p of src) {
      while (h.length >= 2 && cross(h[h.length - 2], h[h.length - 1], p) <= 0) h.pop();
      h.push(p);
    }
    h.pop();
    return h;
  };
  const hull = [...half(pts), ...half([...pts].reverse())];
  const quarter = Math.PI / 2;
  let best = { area: Infinity, angle: 0 };
  for (let i = 0; i < hull.length; i++) {
    const a = hull[i];
    const b = hull[(i + 1) % hull.length];
    let t = Math.atan2(b[1] - a[1], b[0] - a[0]);
    t -= Math.round(t / quarter) * quarter;
    let [u0, u1, v0, v1] = [Infinity, -Infinity, Infinity, -Infinity];
    for (const p of hull) {
      const [u, v] = rot(p, -t);
      u0 = Math.min(u0, u);
      u1 = Math.max(u1, u);
      v0 = Math.min(v0, v);
      v1 = Math.max(v1, v);
    }
    const area = (u1 - u0) * (v1 - v0);
    // on a tie, the orientation closest to the map's own axes
    if (area < best.area * (1 - 1e-9) || (area <= best.area * (1 + 1e-9) && Math.abs(t) < Math.abs(best.angle))) best = { area, angle: t };
  }
  return Math.abs(best.angle) < 1e-9 ? 0 : best.angle;
}

/** Rotate a ring about a pivot by `deg` (clockwise on the map), in local metres so shapes stay true. */
export function rotateRing(r: LonLat[], deg: number, pivot: LonLat = centreOf(r)): LonLat[] {
  const f = frameAt(pivot);
  const t = (-deg * Math.PI) / 180;
  return r.map((p) => toLonLat(f, rot(toLocal(f, p), t)));
}

/** Stretch a ring along the box axes by `sx` and `sy` about `anchor` (in box metres). */
export function scaleRing(r: LonLat[], b: Box, sx: number, sy: number, anchor: Pt = [0, 0]): LonLat[] {
  return r.map((p) => {
    const [u, v] = toUV(b, p);
    return fromUV(b, [anchor[0] + (u - anchor[0]) * sx, anchor[1] + (v - anchor[1]) * sy]);
  });
}

/** Box angle (radians, counter-clockwise) to the angle shown to people: degrees clockwise, -180 to 180. */
export function shownAngle(angle: number): number {
  const d = (-angle * 180) / Math.PI;
  const n = ((((d + 180) % 360) + 360) % 360) - 180;
  return n === -180 ? 180 : n;
}

export const metres = (v: number) => v.toFixed(1);
