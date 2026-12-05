"use client";

import { useEffect, useMemo } from "react";
import { PlotEnvelope } from "@/components/rules";
import { usePlot } from "@/components/draw";
import { followFrame, MeshLayer, type MeshStyle } from "@/components/scene";
import { floorLines } from "./design-data";
import { useDesigns } from "./designs-context";

/** The allowed space, faint, behind a placed design. */
const FAINT: Partial<MeshStyle> = { roofOpacity: 0.06, wallOpacity: 0.04, edgeOpacity: 0.3 };
const FAINT_ALL = { low: FAINT, mid: FAINT, high: FAINT };
/** Floor lines: edges only, no fill, drawn after the solid. */
const LINES: Partial<MeshStyle> = { roofOpacity: 0, wallOpacity: 0, highlightOpacity: 0, edgeOpacity: 0.4, order: 2 };

/**
 * The allowed space and, when a design is picked, that design as a solid massing on the plot with
 * a line at every floor. During a drag the design follows live; the last one stays on screen until
 * the next is ready, so it never blinks out.
 */
export function DesignScene() {
  const { result, design, forInput } = useDesigns();
  const { ring } = usePlot();
  const placed = result?.ok && design?.status === "fit" ? design : null;
  // while the plot is only moved, the design slides with it at once instead of waiting for the engine
  const madeFrame = result?.ok ? result.frame : null;
  const madeFor = forInput?.plot;
  const frame = useMemo(() => (madeFrame ? followFrame(madeFrame, madeFor, ring) : null), [madeFrame, madeFor, ring]);
  useEffect(() => {
    if (process.env.NODE_ENV === "production") return;
    // dev check: whether the design is being slid along with a moved plot right now
    const w = window as unknown as { __gmFollow?: number };
    if (frame && frame !== madeFrame) w.__gmFollow = (w.__gmFollow ?? 0) + 1;
  }, [frame, madeFrame]);
  const lines = useMemo(() => (placed ? floorLines(placed) : null), [placed]);
  return (
    <>
      <PlotEnvelope style={placed ? FAINT_ALL : undefined} />
      <MeshLayer frame={frame} mesh={placed?.mesh ?? null} visible={!!placed} look="solid" />
      <MeshLayer frame={frame} mesh={lines} visible={!!placed} look="volume" style={LINES} />
    </>
  );
}
