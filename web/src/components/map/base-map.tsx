"use client";

import "maplibre-gl/dist/maplibre-gl.css";
import type { Map as MapLibreMap, StyleSpecification } from "maplibre-gl";
import type { FeatureCollection } from "geojson";
import { useTheme } from "next-themes";
import { Button } from "@/components/ui/button";
import { useEffect, useRef, useState } from "react";
import { colourPaints, emptyStyle, loadBaseStyle, recolour, themedStyle, type MapTheme } from "./base-style";
import { DATA, DEMO_BBOX, MAX_BOUNDS } from "./config";
import { decodeBuildings } from "./decode-buildings";
import { addBmaLayers, themeBmaLayers } from "./layers";
import { useSetMap } from "./map-context";

/** Isometric look by default: tilted, turned so the main sois run up the screen, narrow lens so
 * buildings keep near-parallel sides. The view control switches to a flat top view and back. */
export const ISO_VIEW = { pitch: 55, bearing: -17, fov: 12 };
export const TOP_VIEW = { pitch: 0, bearing: 0, fov: 36.87 };

declare global {
  interface Window {
    /** Dev only, for checks from the console. */
    __gmMap?: MapLibreMap;
  }
}

async function getJson<T>(url: string, signal: AbortSignal): Promise<T> {
  const res = await fetch(url, { signal });
  if (!res.ok) throw new Error(`${url} ${res.status}`);
  return (await res.json()) as T;
}

function firstFont(style: StyleSpecification): string[] | null {
  if (!style.glyphs) return null;
  for (const l of style.layers) {
    const font = l.type === "symbol" ? l.layout?.["text-font"] : undefined;
    if (Array.isArray(font) && font.every((f) => typeof f === "string")) return font as string[];
  }
  return null;
}

function applyTheme(map: MapLibreMap, base: StyleSpecification | null, theme: MapTheme) {
  if (base) {
    for (const { layer, prop, value } of colourPaints(base)) {
      if (map.getLayer(layer)) map.setPaintProperty(layer, prop, recolour(value, theme));
    }
  } else {
    map.setPaintProperty("background", "background-color", theme === "dark" ? "#141414" : "#f2f2f2");
  }
  themeBmaLayers(map, theme);
}

/** Full-size MapLibre map of the demo area. MapLibre is loaded on the client only, after first paint. */
export function BaseMap() {
  const ref = useRef<HTMLDivElement>(null);
  const setMap = useSetMap();
  const { resolvedTheme } = useTheme();
  const theme: MapTheme = resolvedTheme === "dark" ? "dark" : "light";
  const themeRef = useRef(theme);
  const mapRef = useRef<MapLibreMap | null>(null);
  const baseRef = useRef<StyleSpecification | null>(null);
  // hide the map until its first full render, so it appears once instead of flickering in
  const [state, setState] = useState<"loading" | "ready" | "error">("loading");

  useEffect(() => {
    const container = ref.current;
    if (!container) return;
    const abort = new AbortController();
    let map: MapLibreMap | null = null;

    (async () => {
      const [maplibre, base, packed, roads, zones] = await Promise.all([
        import("maplibre-gl"),
        loadBaseStyle(abort.signal),
        getJson<Parameters<typeof decodeBuildings>[0]>(DATA.buildings, abort.signal),
        getJson<FeatureCollection>(DATA.roads, abort.signal),
        getJson<FeatureCollection>(DATA.zones, abort.signal),
      ]);
      if (abort.signal.aborted) return;
      baseRef.current = base;
      const style = base ?? emptyStyle();
      const t = themeRef.current;

      map = new maplibre.Map({
        container,
        style: base ? themedStyle(base, t) : style,
        bounds: DEMO_BBOX,
        fitBoundsOptions: { padding: 24 },
        maxBounds: MAX_BOUNDS,
        minZoom: 13,
        maxZoom: 19.5,
        // a side top view from the start; right drag or two fingers rotate and tilt, the compass resets north
        pitch: ISO_VIEW.pitch,
        bearing: ISO_VIEW.bearing,
        maxPitch: 70,
        attributionControl: { compact: true },
        renderWorldCopies: false,
      });
      // compass resets north only, so the tilt stays; ctrl or right drag (two fingers on touch) rotates and tilts
      map.setVerticalFieldOfView(ISO_VIEW.fov);
      map.addControl(new maplibre.NavigationControl({ visualizePitch: false, visualizeRoll: false }), "top-right");
      // Cmd + drag on a Mac does what Ctrl + drag does: up and down tilt, left and right rotate
      const canvas = map.getCanvasContainer();
      let last: { x: number; y: number } | null = null;
      canvas.addEventListener("mousedown", (e) => {
        if (!e.metaKey || e.button !== 0 || !map) return;
        e.preventDefault();
        e.stopPropagation();
        last = { x: e.clientX, y: e.clientY };
        map.dragPan.disable();
      }, { capture: true, signal: abort.signal });
      window.addEventListener("mousemove", (e) => {
        if (!last || !map) return;
        const dx = e.clientX - last.x;
        const dy = e.clientY - last.y;
        last = { x: e.clientX, y: e.clientY };
        map.jumpTo({ bearing: map.getBearing() + dx * 0.5, pitch: Math.max(0, Math.min(70, map.getPitch() - dy * 0.5)) });
      }, { signal: abort.signal });
      window.addEventListener("mouseup", () => {
        if (!last || !map) return;
        last = null;
        map.dragPan.enable();
      }, { signal: abort.signal });
      // trackpad: Safari's two-finger rotate turns the view; Option + two-finger scroll rotates (sideways)
      // and tilts (up and down) in every browser. Bearing is unbounded, so the view turns a full 360.
      type Gesture = Event & { rotation: number };
      let g0 = 0;
      // iOS Safari sends a touch pinch as these same events: leave those to the map, or pinch zoom stops working
      const touch = () => window.matchMedia("(pointer: coarse)").matches || navigator.maxTouchPoints > 0;
      canvas.addEventListener("gesturestart", (e) => {
        if (touch()) return;
        e.preventDefault();
        g0 = map?.getBearing() ?? 0;
      }, { signal: abort.signal });
      canvas.addEventListener("gesturechange", (e) => {
        if (touch()) return;
        e.preventDefault();
        map?.jumpTo({ bearing: g0 - (e as Gesture).rotation });
      }, { signal: abort.signal });
      canvas.addEventListener("wheel", (e) => {
        if (!e.altKey || !map) return;
        e.preventDefault();
        e.stopPropagation();
        map.jumpTo({ bearing: map.getBearing() + e.deltaX * 0.4, pitch: Math.max(0, Math.min(70, map.getPitch() - e.deltaY * 0.3)) });
      }, { capture: true, passive: false, signal: abort.signal });
      map.on("load", () => {
        if (!map) return;
        addBmaLayers(map, { buildings: decodeBuildings(packed), roads, zones }, themeRef.current, firstFont(style));
        if (themeRef.current !== t) applyTheme(map, base, themeRef.current);
        mapRef.current = map;
        if (process.env.NODE_ENV !== "production") window.__gmMap = map;
        setMap(map);
        map.once("idle", () => {
          setState("ready");
          // the compact attribution opens itself on wide screens; keep it folded until the i is pressed
          map?.getContainer().querySelector(".maplibregl-ctrl-attrib")?.classList.remove("maplibregl-compact-show");
        });
      });
      map.on("error", (e) => {
        // a missing tile is fine; only a failed style or data load leaves the map unusable
        if (!mapRef.current) console.error("Map error", e.error);
      });
    })().catch((err) => {
      if (abort.signal.aborted) return;
      console.error("Map failed to load", err);
      setState("error");
    });

    return () => {
      abort.abort();
      setMap(null);
      mapRef.current = null;
      map?.remove();
    };
  }, [setMap]);

  // Theme change: recolour in place so layers added by other features stay.
  useEffect(() => {
    themeRef.current = theme;
    const map = mapRef.current;
    if (!map) return;
    applyTheme(map, baseRef.current, theme);
  }, [theme]);

  return (
    <>
      <div ref={ref} className="map-stage" data-state={state} />
      {state !== "ready" && (
        <div className="map-loading" role="status" aria-live="polite">
          {state === "loading" ? (
            <>
              <span className="map-loading-bar" aria-hidden />
              <span>Loading Thonglor and Ekkamai</span>
            </>
          ) : (
            <>
              <span>The map could not load</span>
              <Button variant="outline" size="sm" onClick={() => window.location.reload()}>
                Try again
              </Button>
            </>
          )}
        </div>
      )}
    </>
  );
}
