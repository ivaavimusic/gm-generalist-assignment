import type { ExpressionSpecification, GeoJSONSourceSpecification, LightSpecification, Map } from "maplibre-gl";
import type { FeatureCollection } from "geojson";
import type { MapTheme } from "./base-style";
import { BMA_ATTRIBUTION, LAYER } from "./config";

/** Greys for the BMA layers, light and dark. Kept here so the whole map palette is in one place. */
const PALETTE = {
  light: {
    low: "#ececec", high: "#c4c4c4", est: "#f4f4f4",
    road: "#a8a8a8", zone: "#8a8a8a", label: "#6e6e6e", halo: "#ffffff",
  },
  dark: {
    low: "#2a2a2a", high: "#4a4a4a", est: "#202020",
    road: "#4f4f4f", zone: "#7d7d7d", label: "#9a9a9a", halo: "#0c0c0c",
  },
} as const;

function buildingColour(theme: MapTheme): ExpressionSpecification {
  const p = PALETTE[theme];
  return [
    "case",
    ["==", ["get", "est"], 1], p.est,
    ["interpolate", ["linear"], ["get", "h"], 0, p.low, 120, p.high],
  ];
}

/** Soft light per theme so walls read as gentle greys, not black. */
const LIGHT: Record<MapTheme, LightSpecification> = {
  light: { anchor: "viewport", color: "#ffffff", intensity: 0.25, position: [1.15, 200, 40] },
  dark: { anchor: "viewport", color: "#ffffff", intensity: 0.25, position: [1.15, 200, 40] },
};

export type BmaData = { buildings: FeatureCollection; roads: FeatureCollection; zones: FeatureCollection };

/** Add the BMA sources and layers. Safe to call once per style. */
export function addBmaLayers(map: Map, data: BmaData, theme: MapTheme, labelFont: string[] | null) {
  const p = PALETTE[theme];
  const src = (d: FeatureCollection, maxzoom = 18): GeoJSONSourceSpecification => ({
    type: "geojson", data: d, attribution: BMA_ATTRIBUTION, maxzoom,
  });
  map.addSource(LAYER.zones, src(data.zones));
  map.addSource(LAYER.roads, src(data.roads));
  // z17 tiles keep footprints within about 0.2 m and halve the tile count.
  map.addSource(LAYER.buildings, src(data.buildings, 17));

  map.addLayer({
    id: LAYER.zones, type: "line", source: LAYER.zones,
    filter: ["!=", ["get", "label"], 1],
    paint: { "line-color": p.zone, "line-width": 1, "line-dasharray": [3, 3], "line-opacity": 0.7 },
  });
  map.addLayer({
    id: LAYER.roads, type: "line", source: LAYER.roads,
    layout: { "line-cap": "round", "line-join": "round" },
    paint: {
      "line-color": p.road,
      "line-width": ["interpolate", ["linear"], ["zoom"], 13, 0.5, 18, 1.5],
    },
  });
  map.addLayer({
    id: LAYER.buildings, type: "fill-extrusion", source: LAYER.buildings,
    paint: {
      "fill-extrusion-color": buildingColour(theme),
      "fill-extrusion-height": ["get", "h"],
      "fill-extrusion-base": 0,
      "fill-extrusion-vertical-gradient": true,
    },
  });
  map.setLight(LIGHT[theme]);
  if (labelFont) {
    map.addLayer({
      id: LAYER.zoneLabels, type: "symbol", source: LAYER.zones,
      filter: ["==", ["get", "label"], 1],
      layout: {
        // English: ย (Yor, residential) spelt out, e.g. ย.9 to Yor 9
        "text-field": [
          "case",
          ["==", ["slice", ["get", "zone"], 0, 2], "ย."],
          ["concat", "Yor ", ["slice", ["get", "zone"], 2]],
          ["get", "zone"],
        ],
        "text-font": labelFont,
        "text-size": 12,
        "text-letter-spacing": 0.04,
        "symbol-placement": "point",
      },
      paint: { "text-color": p.label, "text-halo-color": p.halo, "text-halo-width": 1.5 },
    });
  }
}

/** Recolour the BMA layers in place for a theme. */
export function themeBmaLayers(map: Map, theme: MapTheme) {
  const p = PALETTE[theme];
  if (map.getLayer(LAYER.buildings)) map.setPaintProperty(LAYER.buildings, "fill-extrusion-color", buildingColour(theme));
  map.setLight(LIGHT[theme]);
  if (map.getLayer(LAYER.roads)) map.setPaintProperty(LAYER.roads, "line-color", p.road);
  if (map.getLayer(LAYER.zones)) map.setPaintProperty(LAYER.zones, "line-color", p.zone);
  if (map.getLayer(LAYER.zoneLabels)) {
    map.setPaintProperty(LAYER.zoneLabels, "text-color", p.label);
    map.setPaintProperty(LAYER.zoneLabels, "text-halo-color", p.halo);
  }
}
