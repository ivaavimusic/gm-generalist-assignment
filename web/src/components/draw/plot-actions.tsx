"use client";

import { MoveHorizontalIcon, Redo2Icon, RotateCcwIcon, RotateCwIcon, Trash2Icon, Undo2Icon } from "lucide-react";
import { useEffect, useRef } from "react";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import type { LonLat } from "@/lib/engine";
import { boxOf, fromUV, metres, rotateRing, shownAngle } from "./geometry";
import { useMapTick } from "./use-map-tick";
import type { usePlotDrawing } from "./use-plot-drawing";
import { resizedRing, type useTransformGestures } from "./use-transform-gestures";

const STEP = 15;
const MAX_SIDE = 2000;

type Scrub = { step: number; start: () => void; end: () => void };

/**
 * A small number box that applies on Enter or when left. It shows the live value again whenever that changes.
 * With `scrub`, the arrows and the label beside it drag the value: right or up for more, left or down for less,
 * one `step` per pixel (ten with Shift), live while dragging, one undo step per drag.
 */
function Field({ id, label, value, unit, onCommit, scrub }: { id: string; label: string; value: string; unit: string; onCommit: (v: number) => void; scrub?: Scrub }) {
  // the drag outlives renders; it always calls the newest commit, made from the plot as it is now
  const latest = useRef(onCommit);
  useEffect(() => {
    latest.current = onCommit;
  });
  const onScrubDown = (e: React.PointerEvent<HTMLSpanElement>) => {
    if (!scrub || e.button !== 0) return;
    e.preventDefault();
    const el = e.currentTarget;
    el.setPointerCapture(e.pointerId);
    const x0 = e.clientX;
    const y0 = e.clientY;
    const v0 = Number(value);
    let moved = false;
    let last = v0;
    const move = (ev: PointerEvent) => {
      // horizontal drags read left to right, vertical ones bottom to top
      const d = ev.clientX - x0 - (ev.clientY - y0);
      if (!moved && Math.abs(d) < 3) return;
      if (!moved) {
        moved = true;
        scrub.start();
        document.documentElement.dataset.scrubbing = "";
      }
      const v = Math.round((v0 + d * scrub.step * (ev.shiftKey ? 10 : 1)) / scrub.step) * scrub.step;
      if (v !== last) {
        last = v;
        latest.current(Number(v.toFixed(4)));
      }
    };
    const up = () => {
      el.removeEventListener("pointermove", move);
      el.removeEventListener("pointerup", up);
      el.removeEventListener("pointercancel", up);
      if (moved) {
        delete document.documentElement.dataset.scrubbing;
        scrub.end();
      }
    };
    el.addEventListener("pointermove", move);
    el.addEventListener("pointerup", up);
    el.addEventListener("pointercancel", up);
  };
  return (
    <div className="plot-field">
      {scrub ? (
        <span className="plot-scrub" onPointerDown={onScrubDown} title={`Drag to change ${label.toLowerCase()}`}>
          <MoveHorizontalIcon aria-hidden />
          <Label htmlFor={id}>{label}</Label>
        </span>
      ) : (
        <Label htmlFor={id}>{label}</Label>
      )}
      <Input
        key={value}
        id={id}
        inputMode="decimal"
        defaultValue={value}
        aria-label={`${label} in ${unit}`}
        onKeyDown={(e) => {
          if (e.key === "Enter") e.currentTarget.blur();
          if (e.key === "Escape") {
            e.currentTarget.value = value;
            e.currentTarget.blur();
          }
        }}
        onBlur={(e) => {
          const v = Number(e.currentTarget.value.replace(",", "."));
          if (e.currentTarget.value.trim() !== "" && Number.isFinite(v) && e.currentTarget.value !== value) onCommit(v);
          else e.currentTarget.value = value;
        }}
      />
    </div>
  );
}

/** Small bar that floats below the selected plot: undo and redo, rotate, exact width, depth and angle, and delete (the picked corner, or the plot).
 * `inset` is the room taken at the bottom of the map by the phone bottom sheet, which the bar stays above. */
export function PlotActions({ d, g, inset = 0 }: { d: ReturnType<typeof usePlotDrawing>; g: ReturnType<typeof useTransformGestures>; inset?: number }) {
  const { map, ring, selected, angle, corner } = d;
  useMapTick(map);

  if (!map || !ring || !selected || d.mode !== "edit") return null;

  // sit below the lowest point of the frame (the allowed space grows upward, so above would cover it),
  // kept on screen
  const box = boxOf(ring, angle);
  const tips = [-1, 1].flatMap((i) => [-1, 1].map((j) => map.project(fromUV(box, [(i * box.w) / 2, (j * box.h) / 2]))));
  const centre = map.project(box.centre);
  const size = map.getContainer().getBoundingClientRect();
  const half = Math.min(270, size.width / 2);
  const left = Math.min(Math.max(centre.x, half), size.width - half);
  const low = Math.min(Math.max(...tips.map((p) => p.y)), size.height - 96 - inset);
  // phones: never under the tool row at the top either
  const top = inset > 0 ? Math.max(low, 8) : low;

  const deg = shownAngle(angle);
  const turn = (by: number) => d.setOutline(rotateRing(ring, by, box.centre), angle - (by * Math.PI) / 180);
  const resize = (w: number, h: number) => {
    const ok = (v: number) => v >= 1 && v <= MAX_SIDE;
    if (ok(w) && ok(h)) d.setOutline(resizedRing(ring as LonLat[], angle, w, h));
  };
  const canDeleteCorner = corner !== null && ring.length > 3;
  // a drag on a field's arrows is one gesture: one undo step, and the "not allowed" message cleared at the end
  const scrub = (step: number): Scrub => ({
    step,
    start: d.history.hold,
    end: () => {
      d.history.release();
      d.settle();
    },
  });

  return (
    <div className="plot-actions" style={{ left, top }} role="toolbar" aria-label="Plot actions">
      <Button variant="ghost" size="icon-sm" aria-label="Undo" title="Undo" disabled={!d.history.canUndo} onClick={d.history.undo}>
        <Undo2Icon />
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label="Redo" title="Redo" disabled={!d.history.canRedo} onClick={d.history.redo}>
        <Redo2Icon />
      </Button>
      <div className="plot-actions-sep" />
      <Button variant="ghost" size="icon-sm" aria-label={`Rotate ${STEP} degrees left`} title={`Rotate ${STEP}° left`} onClick={() => turn(-STEP)}>
        <RotateCcwIcon />
      </Button>
      <Button
        variant="ghost"
        size="sm"
        className="plot-rotate-handle"
        aria-label="Drag to rotate"
        onPointerDown={(e) => g.startRotate(e, ring, box)}
      >
        {g.live?.kind === "rotate" ? `${Math.round(deg)}°` : "Rotate"}
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label={`Rotate ${STEP} degrees right`} title={`Rotate ${STEP}° right`} onClick={() => turn(STEP)}>
        <RotateCwIcon />
      </Button>
      <div className="plot-actions-sep" />
      <div className="plot-fields">
        <Field id="plot-w" label="W" unit="metres" value={metres(box.w)} onCommit={(v) => resize(v, box.h)} scrub={scrub(0.1)} />
        <Field id="plot-d" label="D" unit="metres" value={metres(box.h)} onCommit={(v) => resize(box.w, v)} scrub={scrub(0.1)} />
        <Field id="plot-a" label="Angle" unit="degrees" value={String(Math.round(deg * 10) / 10)} onCommit={(v) => turn(v - deg)} scrub={scrub(0.5)} />
        <div className="plot-actions-sep" />
      </div>
      {corner !== null ? (
        <Button variant="ghost" size="sm" aria-label="Delete corner" disabled={!canDeleteCorner} title={canDeleteCorner ? undefined : "A plot needs at least three corners"} onClick={() => d.deleteCorner(corner)}>
          <Trash2Icon />
          <span className="plot-action-label">Delete corner</span>
        </Button>
      ) : (
        <Button variant="ghost" size="sm" aria-label="Delete plot" onClick={d.clear}>
          <Trash2Icon />
          <span className="plot-action-label">Delete plot</span>
        </Button>
      )}
    </div>
  );
}
