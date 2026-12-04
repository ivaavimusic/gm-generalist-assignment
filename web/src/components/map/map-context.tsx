"use client";

import type { Map } from "maplibre-gl";
import { createContext, useContext, useState, type ReactNode } from "react";

type MapContextValue = { map: Map | null; setMap: (map: Map | null) => void };

const MapContext = createContext<MapContextValue | null>(null);

/** Holds the MapLibre instance so later features (plot drawing, 3D layer, panels) can attach to it. */
export function MapProvider({ children }: { children: ReactNode }) {
  const [map, setMap] = useState<Map | null>(null);
  return <MapContext.Provider value={{ map, setMap }}>{children}</MapContext.Provider>;
}

function useMapContext() {
  const ctx = useContext(MapContext);
  if (!ctx) throw new Error("useMap must be used inside <MapProvider>");
  return ctx;
}

/**
 * The map once it has loaded with the BMA layers ("bma-buildings", "bma-roads", "bma-zones"),
 * otherwise null. Re-renders when it becomes ready.
 */
export function useMap(): Map | null {
  return useMapContext().map;
}

/** For the map component only. */
export function useSetMap() {
  return useMapContext().setMap;
}
