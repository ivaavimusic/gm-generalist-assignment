"use client";

import { useMemo } from "react";
import type { Design, Floor } from "@/lib/engine";

type P = [number, number];
type Face = { pts: P[]; depth: number; tone: "top" | "left" | "right" };

const C = Math.cos(Math.PI / 6);
const S = Math.sin(Math.PI / 6);
// isometric: x to the right and down, y to the left and down, z up
const iso = (x: number, y: number, z: number): P => [(x - y) * C, (x + y) * S - z];

/** Consecutive floors with the same plate become one block (a podium, a tower). */
function blocks(floors: Floor[]) {
  const out: { z0: number; z1: number; rings: P[][] }[] = [];
  let key = "";
  for (const f of floors) {
    const k = JSON.stringify(f.outline);
    const rings = f.outline.map((poly) => poly[0] as P[]).filter((r) => r.length >= 3);
    if (k === key && out.length) out[out.length - 1].z1 = f.z1;
    else out.push({ z0: f.z0, z1: f.z1, rings });
    key = k;
  }
  return out;
}

function faces(d: Design): Face[] {
  const fs: Face[] = [];
  // block by block from the ground up: its walls far to near, then its roof
  for (const b of blocks(d.floors)) {
    const walls: Face[] = [];
    const roofs: Face[] = [];
    for (const r of b.rings) {
      const area = r.reduce((s, p, j) => s + p[0] * r[(j + 1) % r.length][1] - r[(j + 1) % r.length][0] * p[1], 0);
      const sgn = area > 0 ? 1 : -1;
      for (let i = 0; i < r.length; i++) {
        const a = r[i];
        const c = r[(i + 1) % r.length];
        // outward normal, only walls facing the viewer (towards +x and +y)
        const nx = (c[1] - a[1]) * sgn;
        const ny = -(c[0] - a[0]) * sgn;
        if (nx + ny <= 0) continue;
        walls.push({
          pts: [iso(a[0], a[1], b.z0), iso(c[0], c[1], b.z0), iso(c[0], c[1], b.z1), iso(a[0], a[1], b.z1)],
          depth: (a[0] + a[1] + c[0] + c[1]) / 2,
          tone: nx > ny ? "right" : "left",
        });
      }
      roofs.push({ pts: r.map((p) => iso(p[0], p[1], b.z1)), depth: 0, tone: "top" });
    }
    fs.push(...walls.sort((p, q) => p.depth - q.depth), ...roofs);
  }
  return fs;
}

/** A small isometric drawing of a design's massing for its card. */
export function DesignFigure({ d }: { d: Design }) {
  const { list, box } = useMemo(() => {
    const list = faces(d);
    const xs = list.flatMap((f) => f.pts.map((p) => p[0]));
    const ys = list.flatMap((f) => f.pts.map((p) => p[1]));
    const box = { x: Math.min(...xs), y: Math.min(...ys), w: Math.max(...xs) - Math.min(...xs), h: Math.max(...ys) - Math.min(...ys) };
    return { list, box };
  }, [d]);
  if (!list.length) return null;
  const pad = Math.max(box.w, box.h) * 0.06;
  return (
    <svg
      className="design-figure"
      viewBox={`${box.x - pad} ${box.y - pad} ${box.w + 2 * pad} ${box.h + 2 * pad}`}
      preserveAspectRatio="xMidYMax meet"
      aria-hidden
    >
      {list.map((f, i) => (
        <polygon key={i} points={f.pts.map((p) => p.join(",")).join(" ")} data-tone={f.tone} vectorEffect="non-scaling-stroke" />
      ))}
    </svg>
  );
}
