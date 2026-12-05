"use client";

import { useMemo } from "react";
import { toLonLat, type Analysis, type HeightClass, type LonLat } from "@/lib/engine";
import { followFrame } from "./follow";
import { MeshLayer } from "./mesh-layer";
import { PlotOutlineLayer } from "./plot-outline-layer";
import type { Highlight, MeshStyle } from "./types";

const CLASSES: HeightClass[] = ["low", "mid", "high"];

export type EnvelopeLayerProps = {
  /** Latest engine result. Pass a new one on every pointer move; geometry updates in place. */
  analysis: Analysis | null;
  /** Which class envelopes show. One class, several, or none (null). */
  visibleClass: HeightClass | HeightClass[] | null;
  /** Accent part, for all classes or per class (for rule toggles, e.g. "steps"). */
  highlight?: Highlight | null | Partial<Record<HeightClass, Highlight | null>>;
  /** Style overrides per class, e.g. a fainter ghost for a class shown behind another. */
  style?: Partial<Record<HeightClass, Partial<MeshStyle>>>;
  /** Draw the plot outline and road edges as map lines. Default true. */
  showPlot?: boolean;
  /** The plot outline as it is now: while it is only moved, the space follows it before the engine catches up. */
  follow?: LonLat[] | null;
};

function isPerClass(h: EnvelopeLayerProps["highlight"]): h is Partial<Record<HeightClass, Highlight | null>> {
  return !!h && typeof h === "object" && !("triangles" in h);
}

/**
 * The allowed space for each height class as a translucent volume. All three classes stay
 * mounted with their geometry current, so switching the visible class is instant.
 */
export function EnvelopeLayer({ analysis, visibleClass, highlight = null, style, showPlot = true, follow }: EnvelopeLayerProps) {
  const frame = useMemo(
    () => (analysis ? followFrame(analysis.frame, analysis.plot.ring.map((p) => toLonLat(analysis.frame, p)), follow) : null),
    [analysis, follow],
  );
  const shown = visibleClass === null ? [] : Array.isArray(visibleClass) ? visibleClass : [visibleClass];
  return (
    <>
      {showPlot && <PlotOutlineLayer analysis={analysis} />}
      {CLASSES.map((c) => {
        const env = analysis?.envelopes.find((e) => e.class === c) ?? null;
        const hi = isPerClass(highlight) ? (highlight[c] ?? null) : highlight;
        return (
          <MeshLayer
            key={c}
            frame={frame}
            mesh={env?.mesh ?? null}
            visible={shown.includes(c) && !!env}
            look="volume"
            highlight={hi}
            style={style?.[c]}
          />
        );
      })}
    </>
  );
}
