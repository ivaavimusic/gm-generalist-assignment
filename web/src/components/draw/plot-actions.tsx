"use client";

import { Redo2Icon, RotateCcwIcon, RotateCwIcon, Trash2Icon, Undo2Icon } from "lucide-react";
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

/** A small number box that applies on Enter or when left. It shows the live value again whenever that changes. */
function Field({ id, label, value, unit, onCommit }: { id: string; label: string; value: string; unit: string; onCommit: (v: number) => void }) {
  return (
    <div className="plot-field">
      <Label htmlFor={id}>{label}</Label>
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
        <Field id="plot-w" label="W" unit="metres" value={metres(box.w)} onCommit={(v) => resize(v, box.h)} />
        <Field id="plot-d" label="D" unit="metres" value={metres(box.h)} onCommit={(v) => resize(box.w, v)} />
        <Field id="plot-a" label="Angle" unit="degrees" value={String(Math.round(deg * 10) / 10)} onCommit={(v) => turn(v - deg)} />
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
