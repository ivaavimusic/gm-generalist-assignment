/** Demo area and data locations. Shared by the map and later features (plot drawing, 3D layer). */

/** Thonglor and Ekkamai extract, [west, south, east, north] (see public/data/thonglor/meta.json). */
export const DEMO_BBOX: [number, number, number, number] = [100.572, 13.726, 100.596, 13.748];

/** How far the camera may wander past the extract, in degrees (about 450 m). */
const PAD = 0.004;
export const MAX_BOUNDS: [[number, number], [number, number]] = [
  [DEMO_BBOX[0] - PAD, DEMO_BBOX[1] - PAD],
  [DEMO_BBOX[2] + PAD, DEMO_BBOX[3] + PAD],
];

export const DATA = {
  buildings: "/data/thonglor/buildings.bin.json",
  roads: "/data/thonglor/roads.min.geojson",
  zones: "/data/thonglor/zones.min.geojson",
} as const;

/** Open base map, no key. Recoloured to greys in base-style.ts. */
export const BASE_STYLE_URL = "https://tiles.openfreemap.org/styles/positron";

export const BMA_ATTRIBUTION =
  'Buildings, roads and zones from the <a href="https://cpudgiapp.bangkok.go.th" target="_blank" rel="noopener">BMA</a>, indicative only';

/** Layer and source ids other features can rely on. */
export const LAYER = {
  buildings: "bma-buildings",
  roads: "bma-roads",
  zones: "bma-zones",
  zoneTint: "bma-zones-tint",
  zoneLabels: "bma-zones-label",
} as const;
