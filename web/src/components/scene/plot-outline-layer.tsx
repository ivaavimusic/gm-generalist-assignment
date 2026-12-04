"use client";

import type { FeatureCollection, LineString } from "geojson";
import type { GeoJSONSource } from "maplibre-gl";
import { useEffect, useMemo } from "react";
import { LAYER, useMap } from "@/components/map";
import { toLonLat, type Analysis } from "@/lib/engine";
import { useScenePalette } from "./palette";

export const PLOT_LAYER = { source: "gm-plot", ring: "gm-plot-ring", road: "gm-plot-road" } as const;

type Props = { analysis: Analysis | null; visible?: boolean };

function outline(a: Analysis | null): FeatureCollection<LineString, { road: 0 | 1 }> {
  if (!a) return { type: "FeatureCollection", features: [] };
  const ring = a.plot.ring.map((p) => toLonLat(a.frame, p));
  const features = [
    { type: "Feature" as const, geometry: { type: "LineString" as const, coordinates: [...ring, ring[0]] }, properties: { road: 0 as const } },
    ...a.edges.flatMap((e, i) =>
      e.kind === "road"
        ? [{ type: "Feature" as const, geometry: { type: "LineString" as const, coordinates: [ring[i], ring[(i + 1) % ring.length]] }, properties: { road: 1 as const } }]
        : [],
    ),
  ];
  return { type: "FeatureCollection", features };
}

/**
 * The plot outline and its road edges as MapLibre line layers, from lon/lat (`toLonLat`),
 * independent of the 3D layer, so the two can be checked against each other. Drawn under
 * the buildings so taller buildings in front hide it.
 */
export function PlotOutlineLayer({ analysis, visible = true }: Props) {
  const map = useMap();
  const palette = useScenePalette();
  const data = useMemo(() => outline(analysis), [analysis]);

  useEffect(() => {
    if (!map) return;
    const before = map.getLayer(LAYER.buildings) ? LAYER.buildings : undefined;
    map.addSource(PLOT_LAYER.source, { type: "geojson", data: { type: "FeatureCollection", features: [] } });
    map.addLayer(
      { id: PLOT_LAYER.road, type: "line", source: PLOT_LAYER.source, filter: ["==", ["get", "road"], 1], layout: { "line-cap": "round" }, paint: { "line-width": 5 } },
      before,
    );
    map.addLayer(
      { id: PLOT_LAYER.ring, type: "line", source: PLOT_LAYER.source, filter: ["==", ["get", "road"], 0], layout: { "line-join": "round" }, paint: { "line-width": 1.5 } },
      before,
    );
    return () => {
      try {
        for (const id of [PLOT_LAYER.ring, PLOT_LAYER.road]) if (map.getLayer(id)) map.removeLayer(id);
        if (map.getSource(PLOT_LAYER.source)) map.removeSource(PLOT_LAYER.source);
      } catch {
        // the map was removed first
      }
    };
  }, [map]);

  useEffect(() => {
    (map?.getSource(PLOT_LAYER.source) as GeoJSONSource | undefined)?.setData(data);
  }, [map, data]);

  useEffect(() => {
    if (!map?.getLayer(PLOT_LAYER.ring)) return;
    map.setPaintProperty(PLOT_LAYER.ring, "line-color", palette.ink);
    map.setPaintProperty(PLOT_LAYER.road, "line-color", palette.ink);
    map.setPaintProperty(PLOT_LAYER.road, "line-opacity", 0.55);
    const v = visible ? "visible" : "none";
    map.setLayoutProperty(PLOT_LAYER.ring, "visibility", v);
    map.setLayoutProperty(PLOT_LAYER.road, "visibility", v);
  }, [map, palette, visible]);

  return null;
}
