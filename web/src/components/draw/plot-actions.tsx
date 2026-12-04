"use client";

import { RotateCcwIcon, RotateCwIcon, Trash2Icon } from "lucide-react";
import { useEffect, useRef, useState, type PointerEvent } from "react";
import { Button } from "@/components/ui/button";
import type { LonLat } from "@/lib/engine";
import { centreOf, rotateRing } from "./rotate";
import type { usePlotDrawing } from "./use-plot-drawing";

const STEP = 15;

/** Small bar that floats above the selected plot: rotate (drag the handle, or 15 degree steps) and delete. */
export function PlotActions({ d }: { d: ReturnType<typeof usePlotDrawing> }) {
  const { map, ring, selected } = d;
  const [, setTick] = useState(0);
  const drag = useRef<{ base: LonLat[]; pivot: LonLat; a0: number } | null>(null);
  const [angle, setAngle] = useState<number | null>(null);

  // follow the map as it pans and zooms
  useEffect(() => {
    if (!map) return;
    const on = () => setTick((t) => t + 1);
    map.on("move", on);
    return () => {
      map.off("move", on);
    };
  }, [map]);

  if (!map || !ring || !selected || d.mode !== "edit") return null;

  // anchor above the highest corner on screen
  const pts = ring.map((p) => map.project(p));
  const top = pts.reduce((a, p) => (p.y < a.y ? p : a));
  const cx = pts.reduce((a, p) => a + p.x, 0) / pts.length;
  const pivotPx = { x: cx, y: pts.reduce((a, p) => a + p.y, 0) / pts.length };

  const pointerAngle = (e: PointerEvent) => {
    const rect = map.getCanvas().getBoundingClientRect();
    return (Math.atan2(e.clientY - rect.top - pivotPx.y, e.clientX - rect.left - pivotPx.x) * 180) / Math.PI;
  };
  const onDown = (e: PointerEvent<HTMLButtonElement>) => {
    e.currentTarget.setPointerCapture(e.pointerId);
    drag.current = { base: ring, pivot: centreOf(ring), a0: pointerAngle(e) };
    setAngle(0);
  };
  const onMove = (e: PointerEvent<HTMLButtonElement>) => {
    const g = drag.current;
    if (!g) return;
    let a = pointerAngle(e) - g.a0;
    a = ((a + 540) % 360) - 180;
    // hold shift for 15 degree steps
    if (e.shiftKey) a = Math.round(a / STEP) * STEP;
    setAngle(a);
    d.setOutline(rotateRing(g.base, a, g.pivot));
  };
  const onUp = () => {
    drag.current = null;
    setAngle(null);
  };

  return (
    <div className="plot-actions" style={{ left: cx, top: top.y }} role="toolbar" aria-label="Plot actions">
      <Button variant="ghost" size="icon-sm" aria-label={`Rotate ${STEP} degrees left`} onClick={() => d.setOutline(rotateRing(ring, -STEP))}>
        <RotateCcwIcon />
      </Button>
      <Button
        variant="ghost"
        size="sm"
        className="plot-rotate-handle"
        aria-label="Drag to rotate"
        onPointerDown={onDown}
        onPointerMove={onMove}
        onPointerUp={onUp}
        onPointerCancel={onUp}
      >
        {angle === null ? "Rotate" : `${Math.round(angle)}°`}
      </Button>
      <Button variant="ghost" size="icon-sm" aria-label={`Rotate ${STEP} degrees right`} onClick={() => d.setOutline(rotateRing(ring, STEP))}>
        <RotateCwIcon />
      </Button>
      <div className="plot-actions-sep" />
      <Button variant="ghost" size="icon-sm" aria-label="Delete plot" onClick={d.clear}>
        <Trash2Icon />
      </Button>
    </div>
  );
}
