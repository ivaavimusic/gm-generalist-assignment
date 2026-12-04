"use client";

import { useEffect, useSyncExternalStore, type WheelEvent } from "react";
import { Badge } from "@/components/ui/badge";
import type { LonLat, Pt } from "@/lib/engine";
import { boxOf, distance, fromUV, metres, shownAngle } from "./geometry";
import { useMapTick } from "./use-map-tick";
import type { usePlotDrawing } from "./use-plot-drawing";
import type { HandleId, useTransformGestures } from "./use-transform-gestures";

type Drawing = ReturnType<typeof usePlotDrawing>;
type Gestures = ReturnType<typeof useTransformGestures>;

const HANDLES: HandleId[] = [
  { i: -1, j: -1 },
  { i: 0, j: -1 },
  { i: 1, j: -1 },
  { i: 1, j: 0 },
  { i: 1, j: 1 },
  { i: 0, j: 1 },
  { i: -1, j: 1 },
  { i: -1, j: 0 },
];
const RESIZE = ["ew", "nwse", "ns", "nesw"] as const;
const coarseQuery = "(pointer: coarse)";
function subscribeCoarse(cb: () => void) {
  const m = window.matchMedia(coarseQuery);
  m.addEventListener("change", cb);
  return () => m.removeEventListener("change", cb);
}

/** `a` moved `by` pixels further away from `from`. */
function pushed(a: Pt, from: Pt, by: number): Pt {
  const [dx, dy] = [a[0] - from[0], a[1] - from[1]];
  const n = Math.hypot(dx, dy) || 1;
  return [a[0] + (dx / n) * by, a[1] + (dy / n) * by];
}

/**
 * The handles on the selected plot, like a design tool: a thin frame in the plot's own orientation with scale handles,
 * rotate zones just outside its corners, a dot on every plot corner and a smaller one in the middle of every edge.
 * Plain HTML placed with `map.project`, so it is right at any tilt and turn. It never holds the outline, it only reads `ring` and writes through the gestures.
 */
export function TransformOverlay({ d, g }: { d: Drawing; g: Gestures }) {
  const { map, ring, selected, angle, corner, setCorner, deleteCorner } = d;
  useMapTick(map);
  const coarse = useSyncExternalStore(subscribeCoarse, () => window.matchMedia(coarseQuery).matches, () => false);
  const shown = !!map && !!ring && selected && d.mode === "edit";

  // Delete removes the picked corner, Escape lets go of it; a click on the map lets go of it too
  useEffect(() => {
    if (!shown || corner === null) return;
    const onKey = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement | null;
      if (t && (t.tagName === "INPUT" || t.tagName === "TEXTAREA" || t.isContentEditable)) return;
      if (e.key === "Delete" || e.key === "Backspace") {
        e.preventDefault();
        deleteCorner(corner);
      }
    };
    const onClick = () => setCorner(null);
    window.addEventListener("keydown", onKey);
    map?.on("click", onClick);
    return () => {
      window.removeEventListener("keydown", onKey);
      map?.off("click", onClick);
    };
  }, [shown, corner, deleteCorner, setCorner, map]);

  if (!map || !ring || !shown) return null;

  const px = (p: LonLat): Pt => {
    const q = map.project(p);
    return [q.x, q.y];
  };
  const box = boxOf(ring, angle);
  const c = px(box.centre);
  // the frame stands a fixed number of pixels off the plot, so its handles never sit on the plot's own corners
  const gap = coarse ? 22 : 16;
  const perMetre = (uv: Pt) => {
    const q = px(fromUV(box, uv));
    return Math.hypot(q[0] - c[0], q[1] - c[1]) || 1;
  };
  const pad: Pt = [gap / perMetre([1, 0]), gap / perMetre([0, 1])];
  const at = (h: HandleId): Pt => px(fromUV(box, [h.i * (box.w / 2 + pad[0]), h.j * (box.h / 2 + pad[1])]));
  const handles = HANDLES.map((h) => ({ h, p: at(h) }));
  const corners = handles.filter(({ h }) => h.i !== 0 && h.j !== 0);
  const sides = handles.filter(({ h }) => h.i === 0 || h.j === 0);

  const pts = ring.map(px);
  const n = ring.length;
  const mids = ring.map((a, k): LonLat => {
    const b = ring[(k + 1) % n];
    return [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  });
  const midPts = mids.map(px);

  // labels: the size under the lowest side of the frame, or the angle while turning
  const low = sides.reduce((a, s) => (s.p[1] > a.p[1] ? s : a));
  const label = pushed(low.p, c, 22);
  const deg = Math.round(shownAngle(angle) * 10) / 10;
  const dragged = g.live?.kind === "corner" ? g.live.index : null;
  const sideLabels =
    dragged !== null && dragged < n
      ? [(dragged - 1 + n) % n, dragged].map((k) => ({ k, p: midPts[k], len: distance(ring[k], ring[(k + 1) % n]) }))
      : [];

  // the wheel still zooms the map when the pointer is on a handle
  const onWheel = (e: WheelEvent) => {
    map.getCanvas().dispatchEvent(new globalThis.WheelEvent("wheel", e.nativeEvent));
  };
  const place = (p: Pt) => ({ left: p[0], top: p[1] });

  return (
    <div className="plot-transform" data-live={g.live?.kind} onWheel={onWheel}>
      <svg className="plot-frame" aria-hidden>
        <polygon points={corners.map(({ p }) => p.join(",")).join(" ")} />
      </svg>

      {corners.map(({ h, p }) => {
        const z = pushed(p, c, coarse ? 26 : 18);
        const q = z[0] >= p[0] ? (z[1] < p[1] ? 0 : 1) : z[1] < p[1] ? 3 : 2;
        return (
          <div
            key={`r${h.i}${h.j}`}
            className="plot-rotate-zone"
            data-q={q}
            style={place(z)}
            role="button"
            aria-label="Drag to rotate"
            onPointerDown={(e) => g.startRotate(e, ring, box)}
          />
        );
      })}

      {handles.map(({ h, p }) => {
        const a = (Math.atan2(p[1] - c[1], p[0] - c[0]) * 180) / Math.PI;
        const dir = RESIZE[((Math.round(a / 45) % 4) + 4) % 4];
        return (
          <div
            key={`s${h.i}${h.j}`}
            className="plot-scale-handle"
            data-dir={dir}
            data-kind={h.i !== 0 && h.j !== 0 ? "corner" : "side"}
            data-handle={`${h.i},${h.j}`}
            style={place(p)}
            role="button"
            aria-label={h.i !== 0 && h.j !== 0 ? "Drag to resize" : "Drag to stretch"}
            onPointerDown={(e) => g.startScale(e, ring, box, h, p, pad)}
          />
        );
      })}

      {n < d.maxCorners &&
        midPts.map((p, k) => (
          <div
            key={`m${k}`}
            className="plot-midpoint"
            data-edge={k}
            style={place(p)}
            role="button"
            aria-label="Drag to add a corner"
            onPointerDown={(e) => g.startCorner(e, ring, k + 1, p, mids[k])}
          />
        ))}

      {pts.map((p, k) => (
        <div
          key={`v${k}`}
          className="plot-corner"
          data-corner={k}
          data-selected={corner === k || undefined}
          data-dragged={dragged === k || undefined}
          style={place(p)}
          role="button"
          aria-label={`Corner ${k + 1}`}
          aria-pressed={corner === k}
          onPointerDown={(e) => g.startCorner(e, ring, k, p)}
          onContextMenu={(e) => {
            e.preventDefault();
            deleteCorner(k);
          }}
        />
      ))}

      {sideLabels.map(({ k, p, len }) => (
        <div key={`l${k}`} className="plot-label" style={place(p)}>
          <Badge>{metres(len)} m</Badge>
        </div>
      ))}
      {dragged === null && (
        <div className="plot-label" data-role="size" style={place(label)}>
          <Badge>{g.live?.kind === "rotate" ? `${deg}°` : `${metres(box.w)} × ${metres(box.h)} m`}</Badge>
        </div>
      )}
    </div>
  );
}
