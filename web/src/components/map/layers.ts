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

/** Zone shading: the brand green, fainter where the zone allows less floor area (FAR 5) and stronger where it allows more (FAR 8). */
const TINT: Record<MapTheme, string> = { light: "#224f2c", dark: "#cfe3d3" };
/** [FAR, opacity] stops: one clear step between each of the area's zones (5, 7, 8). */
const TINT_STOPS: [number, number][] = [[5, 0.05], [7, 0.16], [8, 0.3]];
/** The shading's opacity for a floor area ratio, shared by the map and the legend. */
export function tintOpacity(far: number) {
  const s = TINT_STOPS;
  if (far <= s[0][0]) return s[0][1];
  for (let i = 1; i < s.length; i++) {
    const [f0, o0] = s[i - 1];
    const [f1, o1] = s[i];
    if (far <= f1) return o0 + ((far - f0) / (f1 - f0)) * (o1 - o0);
  }
  return s[s.length - 1][1];
}

/** Show or hide the zone shading. */
export function setZoneTint(map: Map, on: boolean) {
  if (map.getLayer(LAYER.zoneTint)) map.setLayoutProperty(LAYER.zoneTint, "visibility", on ? "visible" : "none");
}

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
    id: LAYER.zoneTint, type: "fill", source: LAYER.zones,
    filter: ["==", ["geometry-type"], "Polygon"],
    layout: { visibility: "none" },
    paint: {
      "fill-color": TINT[theme],
      "fill-opacity": ["interpolate", ["linear"], ["get", "far"], ...TINT_STOPS.flat()] as ExpressionSpecification,
      "fill-antialias": false,
    },
  });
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
  if (map.getLayer(LAYER.zoneTint)) map.setPaintProperty(LAYER.zoneTint, "fill-color", TINT[theme]);
  if (map.getLayer(LAYER.zoneLabels)) {
    map.setPaintProperty(LAYER.zoneLabels, "text-color", p.label);
    map.setPaintProperty(LAYER.zoneLabels, "text-halo-color", p.halo);
  }
}
