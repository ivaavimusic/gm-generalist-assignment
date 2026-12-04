"use client";

import { useReplacedCount } from "@/components/rules/replaced-store";
import { PHONE_QUERY, TOUCH_QUERY, useMedia } from "@/lib/use-media";
import { useLiveAnalysisContext } from "./analysis-context";
import { statusMessage } from "./messages";
import type { usePlotDrawing } from "./use-plot-drawing";

/** One quiet line at the bottom of the map: how to draw while drawing, otherwise the plot area or what is wrong, and the most important site warning. */
export function PlotStatus({ d }: { d: ReturnType<typeof usePlotDrawing> }) {
  const { result, site, input } = useLiveAnalysisContext();
  const replaced = useReplacedCount();
  // phones have the tools in a row at the top, and fingers tap rather than click
  const phone = useMedia(PHONE_QUERY);
  const touch = useMedia(TOUCH_QUERY);
  const base = d.blocked
    ? { tone: "error" as const, text: d.blocked }
    : d.mode === "draw"
      ? { tone: "info" as const, text: touch ? "Tap to add corners, tap the first corner to finish" : "Click to add corners, click the first corner to finish" }
      : d.hasPlot
        ? statusMessage(result, site, input)
        : d.ready
          ? { tone: "info" as const, text: phone ? "Draw a plot, or pick a shape above" : "Draw a plot, or pick a shape on the left" }
          : null;
  // say when existing buildings on the plot are taken down for the new one
  const msg =
    base && d.hasPlot && !d.blocked && d.mode !== "draw" && base.tone !== "error" && replaced > 0
      ? { ...base, text: `${base.text} · Replaces ${replaced} existing building${replaced === 1 ? "" : "s"}` }
      : base;
  if (!msg) return null;
  return (
    <p role="status" className="map-status" data-tone={msg.tone}>
      {msg.text}
    </p>
  );
}
