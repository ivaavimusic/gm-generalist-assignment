"use client";

import { useEffect } from "react";
import type { usePlotDrawing } from "./use-plot-drawing";

/**
 * A click on the plot's building or its allowed space in 3D selects the plot, the same as a click on its
 * outline on the ground, and the pointer shows a hand over them. The 3D shapes stand above the ground, so
 * the drawing tool alone would only see a click on the map beside the plot.
 */
export function useSceneSelect(d: ReturnType<typeof usePlotDrawing>) {
  const { map, ring, mode, edit } = d;
  const active = !!map && !!ring && mode !== "draw";
  useEffect(() => {
    if (!map || !active) return;
    let runtime: typeof import("@/components/scene/runtime") | null = null;
    let alive = true;
    import("@/components/scene/runtime").then((m) => {
      if (alive) runtime = m;
    });
    const canvas = map.getCanvas();
    let hand = false;
    const onClick = (e: { point: { x: number; y: number } }) => {
      if (!runtime?.sceneHitAt(map, e.point.x, e.point.y)) return;
      // after the drawing tool has handled the same click (it lets go of a plot on a click off it)
      setTimeout(edit, 0);
    };
    const onMove = (e: { point: { x: number; y: number }; originalEvent: MouseEvent }) => {
      if (e.originalEvent.buttons) return;
      const over = !!runtime?.sceneHitAt(map, e.point.x, e.point.y);
      if (over && !canvas.style.cursor) {
        canvas.style.cursor = "pointer";
        hand = true;
      } else if (!over && hand && canvas.style.cursor === "pointer") {
        canvas.style.cursor = "";
        hand = false;
      }
    };
    map.on("click", onClick);
    map.on("mousemove", onMove);
    return () => {
      alive = false;
      map.off("click", onClick);
      map.off("mousemove", onMove);
      if (hand && canvas.style.cursor === "pointer") canvas.style.cursor = "";
    };
  }, [map, active, edit]);
}
