import type { Analysis, EnvelopeResult, Limit, Pt, ResolvedInput } from "@/lib/engine";

/** Short road name for labels: no "ถนน" or "ซอย" prefix, no bracketed alias. */
export function shortRoadName(name: string | null | undefined): string | null {
  if (!name) return null;
  const s = name
    .replace(/\s*\(.*?\)\s*/g, " ")
    .replace(/^(ถนน|ซอย)\s*/, "")
    .trim();
  return s || name;
}

export const fmtWidth = (w: number) => `${w.toLocaleString(undefined, { maximumFractionDigits: 2 })} m`;

/** Name of a road id from the resolved input, or null for a road the user marked by hand. */
export function roadName(input: ResolvedInput | null, road: number): string | null {
  if (!input) return null;
  const i = input.edges.findIndex((e) => e.kind === "road" && e.road === road);
  return i >= 0 ? (input.info[i]?.name ?? null) : null;
}

/** Whether any edge on this road has an estimated width. */
export function roadEstimated(input: ResolvedInput | null, road: number): boolean {
  if (!input) return false;
  return input.edges.some((e, i) => e.kind === "road" && e.road === road && input.info[i]?.estimated);
}

/** CCW edge index in the analysis for an input edge. */
export const ccwOf = (a: Analysis, inputEdge: number) => a.plot.edge_src.indexOf(inputEdge);

/** The road whose height plane governs this class: the widest road among its limits. */
export function governingRoad(e: EnvelopeResult): { road: number; width: number } | null {
  let best: { road: number; width: number } | null = null;
  for (const l of e.limits) {
    if (l.source.kind === "road" && (!best || l.source.width > best.width)) best = { road: l.source.road, width: l.source.width };
  }
  return best;
}

function limitAt(l: Limit, p: Pt): number | null {
  if (l.beyond && l.beyond.n[0] * p[0] + l.beyond.n[1] * p[1] <= l.beyond.c) return null;
  const h = l.c0 + l.g[0] * p[0] + l.g[1] * p[1];
  return l.floor !== null ? Math.max(h, l.floor) : h;
}

/**
 * Front setback and the height allowed at the building line, for one CCW edge and class:
 * the point `setback` metres in from the middle of the edge, lowest of every limit that applies there.
 */
export function edgeRule(a: Analysis, e: EnvelopeResult, k: number): { setback: number; height: number; by: Limit["source"] | null } | null {
  const n = a.plot.ring.length;
  if (k < 0 || k >= n) return null;
  const p = a.plot.ring[k];
  const q = a.plot.ring[(k + 1) % n];
  const len = Math.hypot(q[0] - p[0], q[1] - p[1]) || 1;
  // CCW ring: inward is to the left of the edge
  const inward: Pt = [-(q[1] - p[1]) / len, (q[0] - p[0]) / len];
  const setback = e.setbacks[k] ?? 0;
  const at: Pt = [(p[0] + q[0]) / 2 + inward[0] * setback, (p[1] + q[1]) / 2 + inward[1] * setback];
  let height = Infinity;
  let by: Limit["source"] | null = null;
  for (const l of e.limits) {
    const h = limitAt(l, at);
    if (h !== null && h < height) {
      height = h;
      by = l.source;
    }
  }
  if (!Number.isFinite(height)) height = e.max_height;
  return { setback, height: Math.min(height, e.max_height), by };
}
