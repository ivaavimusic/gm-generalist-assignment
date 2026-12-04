"use client";

import { useLiveAnalysisContext } from "./analysis-context";
import { statusMessage } from "./messages";
import type { usePlotDrawing } from "./use-plot-drawing";

/** One quiet line at the bottom of the map: how to draw while drawing, otherwise the plot area or what is wrong, and the most important site warning. */
export function PlotStatus({ d }: { d: ReturnType<typeof usePlotDrawing> }) {
  const { result, site, input } = useLiveAnalysisContext();
  const msg = d.blocked
    ? { tone: "error" as const, text: d.blocked }
    : d.mode === "draw"
      ? { tone: "info" as const, text: "Click to add corners, click the first corner to finish" }
      : d.hasPlot
        ? statusMessage(result, site, input)
        : d.ready
          ? { tone: "info" as const, text: "Draw a plot, or pick a shape on the left" }
          : null;
  if (!msg) return null;
  return (
    <p role="status" className="map-status" data-tone={msg.tone}>
      {msg.text}
    </p>
  );
}
