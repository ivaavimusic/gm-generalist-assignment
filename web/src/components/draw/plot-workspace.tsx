"use client";

import type { ReactNode } from "react";
import { PlotActions } from "./plot-actions";
import { PlotStatus } from "./plot-status";
import { ToolRail } from "./tool-rail";
import { usePlotDrawing } from "./use-plot-drawing";

/** The floating UI over the map: tool rail on the left, panels beside it. */
export function PlotWorkspace({ children }: { children?: ReactNode }) {
  const d = usePlotDrawing();
  return (
    <>
      <ToolRail d={d} />
      <PlotActions d={d} />
      <PlotStatus d={d} />
      <div className="map-overlay">
        {children}
      </div>
    </>
  );
}
