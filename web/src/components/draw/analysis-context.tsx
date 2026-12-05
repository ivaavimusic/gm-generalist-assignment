"use client";

import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { DEMO_BBOX } from "@/components/map/config";
import { createLiveSite, type EngineResult, type LiveInput, type LonLat, type ResolvedInput, type SiteResult } from "@/lib/engine";
import { DEFAULT_ZONE, usePlot } from "./plot-context";

export type LiveAnalysis = {
  result: EngineResult | null;
  /** the roads and zone the BMA data gives for this plot */
  site: SiteResult | null;
  /** what the analysis ran with (BMA data merged with the user's choices); pass to `designs()` */
  input: ResolvedInput | null;
  ms: number | null;
  failed: boolean;
  /** true when the result is for the plot and choices on screen now (false while a newer one is worked out) */
  fresh: boolean;
};

type State = Omit<LiveAnalysis, "fresh"> & { for: LiveInput | null };
const EMPTY: LiveAnalysis = { result: null, site: null, input: null, ms: null, failed: false, fresh: false };
const EMPTY_STATE: State = { result: null, site: null, input: null, ms: null, failed: false, for: null };
const AnalysisContext = createContext<LiveAnalysis | null>(null);

/**
 * Once per plot change (newest input wins), one worker call finds the roads and zone, merges what
 * the user set by hand and runs the engine, so the panels never see roads from one plot and
 * numbers from another.
 */
// plots must stay inside the area our BMA extract covers (the camera may wander a little past it)
const [W, S, E, N] = DEMO_BBOX;
export const DEMO_AREA: LonLat[] = [[W, S], [E, S], [E, N], [W, N]];

export function AnalysisProvider({ children }: { children: ReactNode }) {
  const { ring, overrides, zoneOverride, entry, buildingType } = usePlot();
  const [state, setState] = useState<State>(EMPTY_STATE);
  const run = useMemo(
    () =>
      createLiveSite(
        ({ result, ms }, input) =>
          setState(
            result.ok
              ? { result: result.analysis, site: result.site, input: result.input, ms, failed: false, for: input }
              : { ...EMPTY_STATE, result: { ok: false, error: result.error }, ms, for: input },
          ),
        () => setState((s) => ({ ...s, failed: true })),
      ),
    [],
  );
  useEffect(() => {
    if (!ring) return;
    run({ plot: ring, overrides, zone: zoneOverride, fallback_zone: DEFAULT_ZONE, entry, bounds: DEMO_AREA, building_type: buildingType });
  }, [ring, overrides, zoneOverride, entry, buildingType, run]);
  const f = state.for;
  const fresh = !!f && f.plot === ring && f.overrides === overrides && f.zone === zoneOverride && f.entry === entry && f.building_type === buildingType;
  const value = useMemo<LiveAnalysis>(() => {
    if (!ring) return EMPTY;
    const { for: _for, ...rest } = state;
    void _for;
    return { ...rest, fresh };
  }, [ring, state, fresh]);
  return <AnalysisContext.Provider value={value}>{children}</AnalysisContext.Provider>;
}

export function useLiveAnalysisContext() {
  const ctx = useContext(AnalysisContext);
  if (!ctx) throw new Error("useLiveAnalysisContext must be used inside <AnalysisProvider>");
  return ctx;
}
