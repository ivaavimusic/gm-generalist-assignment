import type { FeatureCollection, Polygon } from "geojson";

/** Compact building file written by scripts/compact_bma.py (format v1). */
type Packed = { v: 1; q: number; o: [number, number]; b: (number | number[])[][] };

export type BuildingProps = { h: number; est: 0 | 1 };

/** Decode buildings.bin.json into GeoJSON. Height in metres; est = 1 when the BMA gave none (9 m used). */
export function decodeBuildings(packed: Packed): FeatureCollection<Polygon, BuildingProps> {
  if (packed.v !== 1) throw new Error(`Unknown buildings format ${packed.v}`);
  const { q, o } = packed;
  const features = packed.b.map((entry, id) => {
    const [hd, ...rings] = entry as [number, ...number[][]];
    const coordinates = rings.map((flat) => {
      let x = o[0] + flat[0];
      let y = o[1] + flat[1];
      const ring: [number, number][] = [[x / q, y / q]];
      for (let i = 2; i < flat.length; i += 2) {
        x += flat[i];
        y += flat[i + 1];
        ring.push([x / q, y / q]);
      }
      ring.push(ring[0]);
      return ring;
    });
    return {
      type: "Feature" as const,
      id,
      geometry: { type: "Polygon" as const, coordinates },
      properties: { h: Math.abs(hd) / 10, est: (hd < 0 ? 1 : 0) as 0 | 1 },
    };
  });
  return { type: "FeatureCollection", features };
}
