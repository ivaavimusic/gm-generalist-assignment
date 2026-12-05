import type { Map as MapLibreMap } from "maplibre-gl";

/** The map canvas as a PNG data URL, read straight after a fresh frame (the WebGL buffer is only readable then).
 * It holds the base map, the plot outline and the 3D shapes; labels and panels are HTML and are left out. */
export function captureMap(map: MapLibreMap): Promise<string> {
  return new Promise((resolve) => {
    map.once("render", () => resolve(map.getCanvas().toDataURL("image/png")));
    map.triggerRepaint();
  });
}

/** Wait until the map has drawn everything for its camera (tiles loaded), or `ms` at most. */
function settled(map: MapLibreMap, ms = 4000): Promise<void> {
  return new Promise((resolve) => {
    const t = setTimeout(done, ms);
    function done() {
      clearTimeout(t);
      map.off("idle", done);
      resolve();
    }
    map.once("idle", done);
    map.triggerRepaint();
  });
}

/** A straight-down view of the plot, north up, then the camera back where it was. */
export async function captureTopView(map: MapLibreMap, ring: [number, number][]): Promise<string> {
  const before = { center: map.getCenter(), zoom: map.getZoom(), bearing: map.getBearing(), pitch: map.getPitch() };
  const lons = ring.map((p) => p[0]);
  const lats = ring.map((p) => p[1]);
  const cam = map.cameraForBounds(
    [
      [Math.min(...lons), Math.min(...lats)],
      [Math.max(...lons), Math.max(...lats)],
    ],
    { padding: 120, bearing: 0, pitch: 0 },
  );
  try {
    if (cam) {
      map.jumpTo({ ...cam, bearing: 0, pitch: 0 });
      await settled(map);
    }
    return await captureMap(map);
  } finally {
    map.jumpTo(before);
  }
}

/** Save a data URL or blob as a file. */
export function download(data: string | Blob, name: string) {
  const url = typeof data === "string" ? data : URL.createObjectURL(data);
  const a = document.createElement("a");
  a.href = url;
  a.download = name;
  document.body.appendChild(a);
  a.click();
  a.remove();
  if (typeof data !== "string") setTimeout(() => URL.revokeObjectURL(url), 10_000);
}

/** Image size in pixels, for keeping its shape in the report. */
export function imageSize(src: string): Promise<{ w: number; h: number }> {
  return new Promise((resolve) => {
    const img = new Image();
    img.onload = () => resolve({ w: img.naturalWidth, h: img.naturalHeight });
    img.onerror = () => resolve({ w: 16, h: 10 });
    img.src = src;
  });
}

/** File name stamp, like 2026-12-05-1432. */
export function stamp(d = new Date()) {
  const p = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}-${p(d.getHours())}${p(d.getMinutes())}`;
}
