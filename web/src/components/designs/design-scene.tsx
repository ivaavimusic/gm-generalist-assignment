"use client";

import { useMemo } from "react";
import { PlotEnvelope } from "@/components/rules";
import { MeshLayer, type MeshStyle } from "@/components/scene";
import { floorLines } from "./design-data";
import { useDesigns } from "./designs-context";

/** The allowed space, faint, behind a placed design. */
const FAINT: Partial<MeshStyle> = { roofOpacity: 0.06, wallOpacity: 0.04, edgeOpacity: 0.3 };
const FAINT_ALL = { low: FAINT, mid: FAINT, high: FAINT };
/** Floor lines: edges only, no fill, drawn after the solid. */
const LINES: Partial<MeshStyle> = { roofOpacity: 0, wallOpacity: 0, highlightOpacity: 0, edgeOpacity: 0.4, order: 2 };

/**
 * The allowed space and, when a design is picked, that design as a solid massing on the plot with
 * a line at every floor. While the plot is being changed the design hides (it was made for the
 * old outline) and the allowed space shows in full again.
 */
export function DesignScene() {
  const { result, fresh, design } = useDesigns();
  const placed = fresh && result?.ok && design?.status === "fit" ? design : null;
  const frame = result?.ok ? result.frame : null;
  const lines = useMemo(() => (placed ? floorLines(placed) : null), [placed]);
  return (
    <>
      <PlotEnvelope style={placed ? FAINT_ALL : undefined} />
      <MeshLayer frame={frame} mesh={placed?.mesh ?? null} visible={!!placed} look="solid" />
      <MeshLayer frame={frame} mesh={lines} visible={!!placed} look="volume" style={LINES} />
    </>
  );
}
