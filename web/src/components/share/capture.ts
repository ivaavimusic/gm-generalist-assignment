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

type Camera = { center: [number, number]; zoom: number; bearing: number; pitch: number; fov: number };

function cameraOf(map: MapLibreMap): Camera {
  const c = map.getCenter();
  return { center: [c.lng, c.lat], zoom: map.getZoom(), bearing: map.getBearing(), pitch: map.getPitch(), fov: map.getVerticalFieldOfView() };
}

function move(map: MapLibreMap, c: Camera) {
  map.setVerticalFieldOfView(c.fov);
  map.jumpTo({ center: c.center, zoom: c.zoom, bearing: c.bearing, pitch: c.pitch });
}

function same(a: Camera, b: Camera) {
  return Math.abs(a.center[0] - b.center[0]) < 1e-7 && Math.abs(a.center[1] - b.center[1]) < 1e-7 && Math.abs(a.zoom - b.zoom) < 1e-4 && Math.abs(a.bearing - b.bearing) < 1e-3 && Math.abs(a.pitch - b.pitch) < 1e-3;
}

/** A camera that frames the plot at the given tilt, turn and lens. */
function framing(map: MapLibreMap, ring: [number, number][], view: { pitch: number; bearing: number; fov: number }): Camera | null {
  const lons = ring.map((p) => p[0]);
  const lats = ring.map((p) => p[1]);
  const keep = map.getVerticalFieldOfView();
  map.setVerticalFieldOfView(view.fov);
  const cam = map.cameraForBounds(
    [
      [Math.min(...lons), Math.min(...lats)],
      [Math.max(...lons), Math.max(...lats)],
    ],
    { padding: 120, bearing: view.bearing, pitch: view.pitch },
  );
  map.setVerticalFieldOfView(keep);
  if (!cam?.center || cam.zoom === undefined) return null;
  const c = cam.center as { lng: number; lat: number } | [number, number];
  const center: [number, number] = Array.isArray(c) ? c : [c.lng, c.lat];
  return { center, zoom: cam.zoom, bearing: view.bearing, pitch: view.pitch, fov: view.fov };
}

/**
 * The two report images: a 3D view (the user's own if the map is tilted, otherwise a standard one
 * framing the plot) and a straight-down view, north up. The camera goes back where it was after,
 * unless the user moved the map meanwhile.
 */
export async function captureViews(
  map: MapLibreMap,
  ring: [number, number][],
  iso: { pitch: number; bearing: number; fov: number },
  top: { pitch: number; bearing: number; fov: number },
): Promise<{ view3d: string; topView: string }> {
  const before = cameraOf(map);
  // hold the map still while the camera is borrowed: a pan or zoom now would be undone by the restore
  const container = map.getCanvasContainer();
  container.style.pointerEvents = "none";
  const handlers = [map.dragPan, map.scrollZoom, map.dragRotate, map.touchZoomRotate, map.touchPitch, map.keyboard, map.doubleClickZoom, map.boxZoom];
  const wasOn = handlers.map((h) => h.isEnabled());
  handlers.forEach((h) => h.disable());
  let last: Camera | null = null;
  const go = async (c: Camera | null) => {
    if (!c) return;
    move(map, c);
    last = cameraOf(map);
    await settled(map);
  };
  try {
    if (before.pitch < 5) await go(framing(map, ring, iso));
    const view3d = await captureMap(map);
    await go(framing(map, ring, { ...top, pitch: 0, bearing: 0 }));
    const topView = await captureMap(map);
    return { view3d, topView };
  } finally {
    // put the camera back only if it is still where the capture left it
    if (last && same(cameraOf(map), last)) move(map, before);
    handlers.forEach((h, i) => wasOn[i] && h.enable());
    container.style.pointerEvents = "";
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
