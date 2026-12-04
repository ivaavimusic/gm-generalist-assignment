"use client";

import type { ReactNode } from "react";
import { SiteOverlay } from "@/components/site/site-overlay";
import { PlotActions } from "./plot-actions";
import { PlotStatus } from "./plot-status";
import { ToolRail } from "./tool-rail";
import { TransformOverlay } from "./transform-overlay";
import { usePlotDrawing } from "./use-plot-drawing";
import { usePlotShortcuts } from "./use-plot-shortcuts";
import { useTransformGestures } from "./use-transform-gestures";

/** The floating UI over the map: tool rail on the left, panels beside it. */
export function PlotWorkspace({ children }: { children?: ReactNode }) {
  const d = usePlotDrawing();
  const g = useTransformGestures(d);
  usePlotShortcuts(d);
  return (
    <>
      <ToolRail d={d} />
      <SiteOverlay d={d} />
      <TransformOverlay d={d} g={g} />
      <PlotActions d={d} g={g} />
      <PlotStatus d={d} />
      <div className="map-overlay">
        {children}
      </div>
    </>
  );
}
