"use client";

import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import type { BuildingType, Edge, LonLat, Zone } from "@/lib/engine";

/**
 * The one plot the user is working on, and what the user set by hand. What lies beyond each edge
 * and the zone come from the BMA data (found in the engine worker); the values the analysis
 * actually ran with are `useLiveAnalysisContext().input`, always in step with its result.
 */
export type PlotState = {
  /** corners as [lon, lat], no closing point; null before anything is drawn */
  ring: LonLat[] | null;
  /** one per edge (corner i to i + 1): set by hand, or null to use the BMA data. Kept while the corner count is unchanged */
  overrides: (Edge | null)[];
  /** zone set by hand, or null to use the BMA zone under the plot */
  zoneOverride: Zone | null;
  /** edge (corner i to i + 1) the user picked as the entry, or null for the widest road */
  entry: number | null;
};

type PlotContextValue = PlotState & {
  /** what the building is for; kept across plots and outside undo (it is a choice, not a plot edit) */
  buildingType: BuildingType;
  setBuildingType: (t: BuildingType) => void;
  setRing: (ring: LonLat[] | null) => void;
  /** set edges by hand (null hands an edge back to the data) */
  setOverrides: (update: (prev: (Edge | null)[]) => (Edge | null)[]) => void;
  setZone: (zone: Zone | null) => void;
  setEntry: (edge: number | null) => void;
  /** forget what the user set (a new plot, not an edit of this one) */
  resetEdits: () => void;
};

const PlotContext = createContext<PlotContextValue | null>(null);

/** Used when the plot is outside the BMA zone data. */
export const DEFAULT_ZONE: Zone = { code: "ย.9", far: 7, osr: 0.045 };

export function PlotProvider({ children }: { children: ReactNode }) {
  const [ring, setRingState] = useState<LonLat[] | null>(null);
  const [overrides, setOverridesState] = useState<(Edge | null)[]>([]);
  const [zoneOverride, setZone] = useState<Zone | null>(null);
  const [entry, setEntry] = useState<number | null>(null);
  const [buildingType, setBuildingType] = useState<BuildingType>("condo");
  // stable setter: the drawing tool keeps it for its whole life
  const setRing = useCallback((r: LonLat[] | null) => {
    setRingState(r);
    // keep what the user set only while the corner count is unchanged
    setOverridesState((prev) => (r && prev.length === r.length ? prev : r ? r.map(() => null) : []));
    setEntry((prev) => (prev !== null && r && prev < r.length ? prev : null));
  }, []);
  const setOverrides = useCallback((update: (prev: (Edge | null)[]) => (Edge | null)[]) => setOverridesState(update), []);
  const resetEdits = useCallback(() => {
    setOverridesState((prev) => prev.map(() => null));
    setZone(null);
    setEntry(null);
  }, []);
  const value = useMemo<PlotContextValue>(
    () => ({ ring, overrides, zoneOverride, entry, buildingType, setRing, setOverrides, setZone, setEntry, setBuildingType, resetEdits }),
    [ring, overrides, zoneOverride, entry, buildingType, setRing, setOverrides, resetEdits],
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
