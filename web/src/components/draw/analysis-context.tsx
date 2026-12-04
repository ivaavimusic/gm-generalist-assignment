"use client";

import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { createLiveAnalyser, type EngineResult } from "@/lib/engine";
import { usePlot } from "./plot-context";

export type LiveAnalysis = { result: EngineResult | null; ms: number | null; failed: boolean };

const AnalysisContext = createContext<LiveAnalysis | null>(null);

/** Runs the engine once per plot change (newest input wins) and shares the result with every panel. */
export function AnalysisProvider({ children }: { children: ReactNode }) {
  const { ring, edges, zone } = usePlot();
  const [state, setState] = useState<LiveAnalysis>({ result: null, ms: null, failed: false });
  const run = useMemo(
    () =>
      createLiveAnalyser(
        (r) => setState({ result: r.result, ms: r.ms, failed: false }),
        () => setState((s) => ({ ...s, failed: true })),
      ),
    [],
  );
  useEffect(() => {
    if (!ring) return;
    run({ plot: ring, edges: edges.map((e) => e ?? { kind: "neighbour" }), zone });
  }, [ring, edges, zone, run]);
  const value = ring ? state : { result: null, ms: null, failed: false };
  return <AnalysisContext.Provider value={value}>{children}</AnalysisContext.Provider>;
}

export function useLiveAnalysisContext() {
  const ctx = useContext(AnalysisContext);
  if (!ctx) throw new Error("useLiveAnalysisContext must be used inside <AnalysisProvider>");
  return ctx;
}
