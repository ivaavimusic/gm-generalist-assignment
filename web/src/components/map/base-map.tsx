"use client";

import "maplibre-gl/dist/maplibre-gl.css";
import type { Map as MapLibreMap, StyleSpecification } from "maplibre-gl";
import type { FeatureCollection } from "geojson";
import { useTheme } from "next-themes";
import { useEffect, useRef } from "react";
import { colourPaints, emptyStyle, loadBaseStyle, recolour, themedStyle, type MapTheme } from "./base-style";
import { DATA, DEMO_BBOX, MAX_BOUNDS } from "./config";
import { decodeBuildings } from "./decode-buildings";
import { addBmaLayers, themeBmaLayers } from "./layers";
import { useSetMap } from "./map-context";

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
        pitch: 0,
        maxPitch: 70,
        attributionControl: { compact: true },
        renderWorldCopies: false,
      });
      map.addControl(new maplibre.NavigationControl({ visualizePitch: true }), "top-right");
      map.on("load", () => {
        if (!map) return;
        addBmaLayers(map, { buildings: decodeBuildings(packed), roads, zones }, themeRef.current, firstFont(style));
        if (themeRef.current !== t) applyTheme(map, base, themeRef.current);
        mapRef.current = map;
        if (process.env.NODE_ENV !== "production") window.__gmMap = map;
        setMap(map);
      });
    })().catch((err) => {
      if (!abort.signal.aborted) console.error("Map failed to load", err);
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

  return <div ref={ref} className="map-stage" />;
}
