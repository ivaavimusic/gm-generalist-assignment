"use client";

import { useLiveAnalysisContext } from "./analysis-context";
import { plotMessage } from "./messages";
import type { usePlotDrawing } from "./use-plot-drawing";

/** One quiet line at the bottom of the map: how to draw while drawing, otherwise the plot area or what is wrong. */
export function PlotStatus({ d }: { d: ReturnType<typeof usePlotDrawing> }) {
  const { result } = useLiveAnalysisContext();
  const msg = d.blocked
    ? { tone: "error" as const, text: d.blocked }
    : d.mode === "draw"
      ? { tone: "info" as const, text: "Click to add corners, click the first corner to finish" }
      : d.hasPlot
        ? plotMessage(result)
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
