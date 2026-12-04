"use client";

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import type { Edge, LonLat, Zone } from "@/lib/engine";

/** The one plot the user is working on, plus what lies beyond each edge and the zone. */
export type PlotState = {
  /** corners as [lon, lat], no closing point; null before anything is drawn */
  ring: LonLat[] | null;
  /** one per edge (corner i to i + 1); null means not set yet, treated as a neighbour */
  edges: (Edge | null)[];
  zone: Zone;
};

type PlotContextValue = PlotState & {
  setRing: (ring: LonLat[] | null) => void;
  setEdges: (edges: (Edge | null)[]) => void;
  setZone: (zone: Zone) => void;
};

const PlotContext = createContext<PlotContextValue | null>(null);

/** Default until the plot's own zone is looked up from the BMA zones. */
export const DEFAULT_ZONE: Zone = { code: "ย.9", far: 7, osr: 0.045 };

export function PlotProvider({ children }: { children: ReactNode }) {
  const [ring, setRingState] = useState<LonLat[] | null>(null);
  const [edges, setEdges] = useState<(Edge | null)[]>([]);
  const [zone, setZone] = useState<Zone>(DEFAULT_ZONE);
  // stable setter: the drawing tool keeps it for its whole life
  const setRing = useCallback((r: LonLat[] | null) => {
    setRingState(r);
    // keep edge attributes only while the corner count is unchanged
    setEdges((prev) => (r && prev.length === r.length ? prev : r ? r.map(() => null) : []));
  }, []);
  const value = useMemo<PlotContextValue>(
    () => ({ ring, edges, zone, setRing, setEdges, setZone }),
    [ring, edges, zone, setRing],
  );
  useEffect(() => {
    if (process.env.NODE_ENV !== "production") (window as unknown as { __gmRing: unknown }).__gmRing = ring;
  }, [ring]);
  return <PlotContext.Provider value={value}>{children}</PlotContext.Provider>;
}

export function usePlot() {
  const ctx = useContext(PlotContext);
  if (!ctx) throw new Error("usePlot must be used inside <PlotProvider>");
  return ctx;
}
