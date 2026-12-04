"use client";

import { useCallback, useEffect, useRef, useState, type PointerEvent as ReactPointerEvent } from "react";
import type { LonLat, Pt } from "@/lib/engine";
import { boxOf, frameAt, rotateRing, scaleRing, shownAngle, toLocal, toLonLat, toUV, type Box } from "./geometry";
import type { usePlotDrawing } from "./use-plot-drawing";

type Drawing = ReturnType<typeof usePlotDrawing>;

/** What the pointer is doing right now, for labels and for hiding the other handles. */
export type Live = { kind: "move" } | { kind: "scale" } | { kind: "rotate" } | { kind: "corner"; index: number } | null;

/** A scale handle: -1, 0 or 1 along the width and the depth of the box (0, 0 is not a handle). */
export type HandleId = { i: -1 | 0 | 1; j: -1 | 0 | 1 };

/** Pixels the pointer must travel before a press becomes a drag, so a click never nudges anything. More for the plot itself than for a handle. */
const SLOP = 3;
const MOVE_SLOP = 6;
const SNAP = 15;
/** Smallest side a plot can be scaled to, in metres. */
const MIN_SIDE = 1;

type Step = (px: Pt, ev: PointerEvent) => void;
type Press = { pointerId: number; pointerType: string; button: number; clientX: number; clientY: number; preventDefault(): void; stopPropagation(): void };
/** `shared` is for a press on the map itself: the map still sees it, and a second finger hands the gesture back to the map. */
type TrackOptions = { slop?: number; shared?: { abort: () => void } };

/**
 * Pointer gestures for the plot: move, scale, rotate, drag a corner, pull a new corner out of an edge.
 * Every gesture starts from the outline as it was on press and writes the result through `d.setOutline`,
 * so nothing drifts, and the map, the engine and the handles all read the same outline.
 */
export function useTransformGestures(d: Drawing) {
  const { map, setOutline, setCorner, settle } = d;
  // a whole drag is one undo step
  const { hold, release } = d.history;
  const [live, setLive] = useState<Live>(null);
  const busy = useRef(false);
  const moving = useRef(false);
  const stop = useRef<(() => void) | null>(null);
  useEffect(() => () => stop.current?.(), []);

  /** Follow one pointer from press to release. `step` gets the pointer in map pixels, at most once per frame, and once more on release. */
  const track = useCallback(
    (e: Press, begin: () => Step, end?: (moved: boolean) => void, { slop = SLOP, shared }: TrackOptions = {}) => {
      if (!map || busy.current || (e.pointerType === "mouse" && e.button !== 0)) return;
      if (!shared) {
        e.preventDefault();
        e.stopPropagation();
      }
      busy.current = true;
      const id = e.pointerId;
      const rect = map.getContainer().getBoundingClientRect();
      const [x0, y0] = [e.clientX, e.clientY];
      const pan = map.dragPan.isEnabled();
      if (pan) map.dragPan.disable();
      let step: Step | null = null;
      let pending: PointerEvent | null = null;
      let frame = 0;
      const run = () => {
        frame = 0;
        const ev = pending;
        pending = null;
        if (ev && step) step([ev.clientX - rect.left, ev.clientY - rect.top], ev);
      };
      const onMove = (ev: PointerEvent) => {
        if (ev.pointerId !== id) return;
        if (!step) {
          if (Math.hypot(ev.clientX - x0, ev.clientY - y0) < slop) return;
          hold();
          step = begin();
        }
        pending = ev;
        if (!frame) frame = requestAnimationFrame(run);
      };
      const finish = () => {
        cancelAnimationFrame(frame);
        window.removeEventListener("pointermove", onMove);
        window.removeEventListener("pointerup", onUp);
        window.removeEventListener("pointercancel", onCancel);
        window.removeEventListener("pointerdown", onSecond, true);
        if (pan) map.dragPan.enable();
        busy.current = false;
        stop.current = null;
        setLive(null);
        settle();
        if (step) release();
        end?.(!!step);
      };
      const onUp = (ev: PointerEvent) => {
        if (ev.pointerId !== id) return;
        // the release point is the final word, so the handle rests exactly where it was let go
        if (step) {
          pending = ev;
          run();
        }
        finish();
      };
      const onCancel = (ev: PointerEvent) => {
        if (ev.pointerId === id) finish();
      };
      window.addEventListener("pointermove", onMove);
      window.addEventListener("pointerup", onUp);
      window.addEventListener("pointercancel", onCancel);
      // a second finger means pinch or turn the map: put the plot back and let the map have it
      const onSecond = (ev: PointerEvent) => {
        if (!shared || ev.pointerId === id) return;
        if (step) shared.abort();
        finish();
      };
      window.addEventListener("pointerdown", onSecond, true);
      stop.current = finish;
    },
    [map, settle, hold, release],
  );

  /** Drag a scale handle. Corners keep the proportions (Shift frees them), edges stretch one way (Shift keeps the proportions), Alt scales about the centre. */
  const startScale = useCallback(
    (e: ReactPointerEvent, ring: LonLat[], box: Box, h: HandleId, handlePx: Pt, pad: Pt) => {
      if (!map) return;
      const rect = map.getContainer().getBoundingClientRect();
      const off: Pt = [e.clientX - rect.left - handlePx[0], e.clientY - rect.top - handlePx[1]];
      track(e, () => {
        setLive({ kind: "scale" });
        return (px, ev) => {
          const ll = map.unproject([px[0] - off[0], px[1] - off[1]]);
          const uv = toUV(box, [ll.lng, ll.lat]);
          // where the plot's own edge should be, inside the padded frame
          const target: Pt = [uv[0] - h.i * pad[0], uv[1] - h.j * pad[1]];
          const from: Pt = [(h.i * box.w) / 2, (h.j * box.h) / 2];
          const anchor: Pt = ev.altKey ? [0, 0] : [-from[0], -from[1]];
          const d0: Pt = [from[0] - anchor[0], from[1] - anchor[1]];
          const d1: Pt = [target[0] - anchor[0], target[1] - anchor[1]];
          const corner = h.i !== 0 && h.j !== 0;
          const least: Pt = [MIN_SIDE / Math.max(box.w, 1e-6), MIN_SIDE / Math.max(box.h, 1e-6)];
          let sx = h.i !== 0 ? d1[0] / d0[0] : 1;
          let sy = h.j !== 0 ? d1[1] / d0[1] : 1;
          if (corner !== ev.shiftKey) {
            // one factor for both axes: the pointer measured along the handle's own direction
            const s = corner ? (d1[0] * d0[0] + d1[1] * d0[1]) / (d0[0] ** 2 + d0[1] ** 2) : h.i !== 0 ? sx : sy;
            sx = sy = Math.max(s, least[0], least[1]);
          } else {
            if (h.i !== 0) sx = Math.max(sx, least[0]);
            if (h.j !== 0) sy = Math.max(sy, least[1]);
          }
          if (!Number.isFinite(sx) || !Number.isFinite(sy)) return;
          setOutline(scaleRing(ring, box, sx, sy, anchor));
        };
      });
    },
    [map, setOutline, track],
  );

  /** Drag to rotate about the box centre. The angle is measured on the ground, so it is right at any tilt. Shift snaps to 15 degrees. */
  const startRotate = useCallback(
    (e: ReactPointerEvent, ring: LonLat[], box: Box) => {
      if (!map) return;
      const rect = map.getContainer().getBoundingClientRect();
      const ground = (px: Pt) => {
        const ll = map.unproject(px);
        const [x, y] = toLocal(box.frame, [ll.lng, ll.lat]);
        return Math.atan2(y, x);
      };
      const a0 = ground([e.clientX - rect.left, e.clientY - rect.top]);
      const base = shownAngle(box.angle);
      track(e, () => {
        setLive({ kind: "rotate" });
        return (px, ev) => {
          let turn = (-(ground(px) - a0) * 180) / Math.PI;
          if (!Number.isFinite(turn)) return;
          if (ev.shiftKey) turn = Math.round((base + turn) / SNAP) * SNAP - base;
          setOutline(rotateRing(ring, turn, box.centre), box.angle - (turn * Math.PI) / 180);
        };
      });
    },
    [map, setOutline, track],
  );

  /**
   * Drag one corner, or pull a new one out of the middle of an edge (`insert`). Only that corner moves, and it rests where it is released.
   * A press without movement selects the corner instead.
   */
  const startCorner = useCallback(
    (e: ReactPointerEvent, ring: LonLat[], index: number, handlePx: Pt, insert?: LonLat) => {
      if (!map) return;
      const rect = map.getContainer().getBoundingClientRect();
      const off: Pt = [e.clientX - rect.left - handlePx[0], e.clientY - rect.top - handlePx[1]];
      const base = insert ? [...ring.slice(0, index), insert, ...ring.slice(index)] : ring;
      track(
        e,
        () => {
          setLive({ kind: "corner", index });
          setCorner(index);
          return (px) => {
            const ll = map.unproject([px[0] - off[0], px[1] - off[1]]);
            if (!Number.isFinite(ll.lng) || !Number.isFinite(ll.lat)) return;
            const next = base.slice();
            next[index] = [ll.lng, ll.lat];
            setOutline(next);
          };
        },
        (moved) => {
          if (!moved && !insert) setCorner((c) => (c === index ? null : index));
        },
      );
    },
    [map, setOutline, setCorner, track],
  );

  // drag inside the plot to move it. The press lands on the map canvas, so the wheel and pinch still reach the map there.
  const { ring, selected, mode } = d;
  useEffect(() => {
    if (!map || !ring || !selected || mode !== "edit") return;
    const canvas = map.getCanvas();
    const over = (e: PointerEvent): Pt | null => {
      const rect = map.getContainer().getBoundingClientRect();
      const at: Pt = [e.clientX - rect.left, e.clientY - rect.top];
      const outline = ring.map((p): Pt => {
        const q = map.project(p);
        return [q.x, q.y];
      });
      return inside(at, outline) ? at : null;
    };
    const onHover = (e: PointerEvent) => {
      if (busy.current && !moving.current) return;
      if (moving.current || over(e)) canvas.style.cursor = "move";
      else if (canvas.style.cursor === "move") canvas.style.cursor = "";
    };
    const onDown = (e: PointerEvent) => {
      if (!e.isPrimary || e.shiftKey || e.ctrlKey || e.metaKey) return;
      const start = over(e);
      if (!start) return;
      const from = map.unproject(start);
      const frame = frameAt([from.lng, from.lat]);
      track(
        e,
        () => {
          setLive({ kind: "move" });
          moving.current = true;
          return (px) => {
            const to = map.unproject(px);
            // one shift in metres for every corner, measured from where the press began, so the plot stays under the pointer
            const [dx, dy] = toLocal(frame, [to.lng, to.lat]);
            if (!Number.isFinite(dx) || !Number.isFinite(dy)) return;
            setOutline(
              ring.map((p) => {
                const [x, y] = toLocal(frame, p);
                return toLonLat(frame, [x + dx, y + dy]);
              }),
            );
          };
        },
        () => {
          moving.current = false;
        },
        { slop: MOVE_SLOP, shared: { abort: () => setOutline(ring) } },
      );
    };
    canvas.addEventListener("pointerdown", onDown);
    canvas.addEventListener("pointermove", onHover);
    return () => {
      canvas.removeEventListener("pointerdown", onDown);
      canvas.removeEventListener("pointermove", onHover);
      if (canvas.style.cursor === "move") canvas.style.cursor = "";
    };
  }, [map, ring, selected, mode, setOutline, track]);

  return { live, startScale, startRotate, startCorner };
}

/** Is a point inside a polygon (both in pixels)? */
function inside([x, y]: Pt, poly: Pt[]): boolean {
  let hit = false;
  for (let i = 0, j = poly.length - 1; i < poly.length; j = i++) {
    const [xi, yi] = poly[i];
    const [xj, yj] = poly[j];
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) hit = !hit;
  }
  return hit;
}

/** Resize to an exact width and depth in metres, about the box centre. */
export function resizedRing(ring: LonLat[], angle: number, w: number, h: number): LonLat[] {
  const box = boxOf(ring, angle);
  return scaleRing(ring, box, box.w > 0 ? w / box.w : 1, box.h > 0 ? h / box.h : 1);
}
