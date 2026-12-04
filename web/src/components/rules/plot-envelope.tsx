"use client";

import { useLiveAnalysisContext } from "@/components/draw";
import { EnvelopeLayer } from "@/components/scene";
import { defaultClass } from "./rules-data";
import { useView } from "./view-context";

/** The allowed space for the class picked in the rules panel, in 3D on the map. */
export function PlotEnvelope() {
  const { result } = useLiveAnalysisContext();
  const { heightClass } = useView();
  const analysis = result?.ok ? result : null;
  const available = analysis?.envelopes.map((e) => e.class) ?? [];
  const cls = analysis ? (heightClass && available.includes(heightClass) ? heightClass : defaultClass(analysis)) : null;
  // the drawing tool already draws the outline
  return <EnvelopeLayer analysis={analysis} visibleClass={cls} showPlot={false} />;
}
