"use client";

import type maplibregl from "maplibre-gl";

import { useEffect, useMemo } from "react";
import { useLiveAnalysisContext, usePlot } from "@/components/draw";
import { LAYER, useMap } from "@/components/map";
import { EnvelopeLayer, useScenePalette, type EnvelopeLayerProps, type MeshStyle } from "@/components/scene";
import type { LonLat } from "@/lib/engine";
import { defaultClass } from "./rules-data";

function inside([x, y]: LonLat, r: LonLat[]) {
  let c = false;
  for (let i = 0, j = r.length - 1; i < r.length; j = i++) {
    const [xi, yi] = r[i];
    const [xj, yj] = r[j];
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) c = !c;
  }
  return c;
}

/** Rough overlap test, enough for hiding buildings: a corner of either inside the other, or the building centre inside. */
function overlaps(b: LonLat[], plot: LonLat[]) {
  const n = b.length;
  const c: LonLat = [b.reduce((a, p) => a + p[0], 0) / n, b.reduce((a, p) => a + p[1], 0) / n];
  return inside(c, plot) || b.some((p) => inside(p, plot)) || plot.some((p) => inside(p, b));
}
import { setReplacedCount } from "./replaced-store";
import { useView } from "./view-context";

const REPLACED = "gm-replaced-buildings";

/** The allowed space without the switched-off rules: the part those rules take away shows in the accent colour around the real one. */
const WITHOUT: Partial<MeshStyle> = { roofOpacity: 0.1, wallOpacity: 0.06, edgeOpacity: 0.9, contrast: 0.2, order: 1 };

/** The allowed space for the class picked in the rules panel, in 3D on the map. `style` (optional) changes its look, e.g. faint behind a design. */
export function PlotEnvelope({ style }: { style?: EnvelopeLayerProps["style"] } = {}) {
  const { result } = useLiveAnalysisContext();
  const { heightClass, explore } = useView();
  const palette = useScenePalette();
  const without = useMemo(() => {
    const st = { ...WITHOUT, color: palette.accent, edgeColor: palette.accent };
    return { low: st, mid: st, high: st };
  }, [palette.accent]);
  const map = useMap();
  const { ring } = usePlot();

  // hide the buildings standing on the plot (any that overlap it): a new building replaces them,
  // and they would hide the allowed space
  useEffect(() => {
    if (!map || !map.getLayer(LAYER.buildings)) return;
    // the replaced buildings stay as a faint dashed outline, so it is clear something was there
    if (!map.getLayer(REPLACED)) {
      map.addLayer({
        id: REPLACED,
        type: "line",
        source: LAYER.buildings,
        filter: ["in", ["id"], ["literal", []]],
        paint: { "line-color": "#8a8a8a", "line-width": 1, "line-dasharray": [2, 2], "line-opacity": 0.8 },
      });
    }
    if (!ring) {
      map.setFilter(LAYER.buildings, null);
      map.setFilter(REPLACED, ["in", ["id"], ["literal", []]]);
      setReplacedCount(0);
      return;
    }
    const ids = new Set<number>();
    for (const f of map.querySourceFeatures(LAYER.buildings)) {
      if (f.geometry.type !== "Polygon" || typeof f.id !== "number") continue;
      if (overlaps(f.geometry.coordinates[0] as LonLat[], ring)) ids.add(f.id);
    }
    map.setFilter(LAYER.buildings, ["!", ["in", ["id"], ["literal", [...ids]]]] as maplibregl.FilterSpecification);
    map.setFilter(REPLACED, ["in", ["id"], ["literal", [...ids]]] as maplibregl.FilterSpecification);
    setReplacedCount(ids.size);
  }, [map, ring]);

  const analysis = result?.ok ? result : null;
  const available = analysis?.envelopes.map((e) => e.class) ?? [];
  const cls = analysis ? (heightClass && available.includes(heightClass) ? heightClass : defaultClass(analysis)) : null;
  // the drawing tool already draws the outline
  return (
    <>
      <EnvelopeLayer analysis={analysis} visibleClass={cls} showPlot={false} style={style} follow={ring} />
      <EnvelopeLayer analysis={explore} visibleClass={explore ? cls : null} showPlot={false} style={without} follow={ring} />
    </>
  );
}
