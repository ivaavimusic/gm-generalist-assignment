import type { LonLat } from "@/lib/engine";

export type PresetId = "rectangle" | "l-shape" | "trapezoid";

/** Shapes in metres (x east, y north), centred on the origin, counter-clockwise. */
const SHAPES: Record<PresetId, [number, number][]> = {
  rectangle: [
    [-20, -15],
    [20, -15],
    [20, 15],
    [-20, 15],
  ],
  "l-shape": [
    [-22, -22],
    [22, -22],
    [22, 0],
    [0, 0],
    [0, 22],
    [-22, 22],
  ],
  trapezoid: [
    [-22, -16],
    [22, -16],
    [14, 16],
    [-14, 16],
  ],
};

/** A preset plot centred at `center`, as [lon, lat] corners. Metres per degree at that latitude. */
export function presetRing(id: PresetId, center: LonLat): LonLat[] {
  const lat = (center[1] * Math.PI) / 180;
  const ky = 111_132.92 - 559.82 * Math.cos(2 * lat) + 1.175 * Math.cos(4 * lat);
  const kx = 111_412.84 * Math.cos(lat) - 93.5 * Math.cos(3 * lat);
  // 8 decimals is about 1 mm; the drawing library rejects more than 9
  const round = (v: number) => Math.round(v * 1e8) / 1e8;
  return SHAPES[id].map(([x, y]) => [round(center[0] + x / kx), round(center[1] + y / ky)]);
}
