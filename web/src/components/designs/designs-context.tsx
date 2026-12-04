"use client";

import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { DEMO_AREA, useLiveAnalysisContext, usePlot } from "@/components/draw";
import { useView } from "@/components/rules";
import { designs, type DesignInput, type DesignResult, type DesignsResult, type Strategy } from "@/lib/engine";

/** Quiet time after the last plot change before designs run, when no pointer is held. */
const SETTLE_MS = 150;

type Run = { input: DesignInput; key: string };

export type DesignsState = {
  /** last designs result, kept on screen while a newer one is worked out */
  result: DesignsResult | null;
  /** the input `result` was made from: show its numbers with it, not the newer plot's */
  forInput: DesignInput | null;
  /** true when `result` was made for the plot as it is now */
  fresh: boolean;
  /** a newer plot is waiting or being worked out */
  busy: boolean;
  failed: boolean;
  /** engine time of the last run */
  ms: number | null;
  selected: Strategy | null;
  select: (s: Strategy | null) => void;
  /** the selected design as it is in `result` (fit or not), null when none is selected */
  design: DesignResult | null;
};

const DesignsContext = createContext<DesignsState | null>(null);

/** By value: the drawing tool often writes the same outline twice (its own echo of a change). */
const keyOf = (i: DesignInput) =>
  `${i.plot.map((p) => p.join(",")).join(";")}|${JSON.stringify(i.edges)}|${JSON.stringify(i.zone)}|${i.building_type ?? "condo"}|${i.entry_edge ?? ""}`;

/**
 * Runs the three designs for the current plot: live during a drag (one run at a time, newest shape
 * wins), on pointer release, or 150 ms after the last change when nothing is held (typed sizes,
 * keys). The last result stays on screen while the next one is worked out.
 */
export function DesignsProvider({ children }: { children: ReactNode }) {
  const { ring } = usePlot();
  // roads, zone and entry as resolved by the live analysis (map data plus the user's edits)
  const { input: resolved, result: live } = useLiveAnalysisContext();
  const { setHeightClass } = useView();
  const [state, setState] = useState<{ result: DesignsResult | null; input: DesignInput | null; key: string | null; ms: number | null; failed: boolean }>({
    input: null,
    result: null,
    key: null,
    ms: null,
    failed: false,
  });
  const [selected, setSelected] = useState<Strategy | null>(null);

  const latest = useRef<Run | null>(null);
  const held = useRef(0);
  const releasedAt = useRef(-Infinity);
  const dirty = useRef(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  const inFlight = useRef(false);
  const queued = useRef<Run | null>(null);

  // one run at a time; while one is in flight only the newest input is kept
  const start = useCallback((first: Run) => {
    if (inFlight.current) {
      queued.current = first;
      return;
    }
    const go = (run: Run) => {
      inFlight.current = true;
      designs(run.input)
        .then((r) => setState({ result: r.result, input: run.input, key: run.key, ms: r.ms, failed: false }))
        .catch(() => setState((s) => ({ ...s, failed: true })))
        .finally(() => {
          inFlight.current = false;
          const next = queued.current;
          queued.current = null;
          if (next) go(next);
        });
    };
    go(first);
  }, []);

  const flush = useCallback(() => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    if (!latest.current || !dirty.current) return;
    dirty.current = false;
    start(latest.current);
  }, [start]);

  const schedule = useCallback(
    (ms: number) => {
      if (timer.current) clearTimeout(timer.current);
      timer.current = setTimeout(flush, ms);
    },
    [flush],
  );

  // whether a pointer is held anywhere: while it is, a plot change waits for the release
  useEffect(() => {
    const down = () => {
      held.current++;
    };
    const up = () => {
      held.current = Math.max(0, held.current - 1);
      if (held.current > 0) return;
      releasedAt.current = performance.now();
      // the gesture writes its final outline on this same release; give it one frame to land
      if (dirty.current) schedule(16);
    };
    window.addEventListener("pointerdown", down, true);
    window.addEventListener("pointerup", up, true);
    window.addEventListener("pointercancel", up, true);
    return () => {
      window.removeEventListener("pointerdown", down, true);
      window.removeEventListener("pointerup", up, true);
      window.removeEventListener("pointercancel", up, true);
    };
  }, [schedule]);

  const input = useMemo<DesignInput | null>(
    () =>
      ring && resolved
        ? {
            plot: resolved.plot,
            edges: resolved.edges,
            zone: resolved.zone,
            entry_edge: resolved.entry_edge ?? undefined,
            building_type: resolved.building_type,
            // the same demo-area limit as the main analysis, so a refused plot never gets designs
            bounds: DEMO_AREA,
          }
        : null,
    [ring, resolved],
  );
  const key = useMemo(() => (input ? keyOf(input) : null), [input]);

  useEffect(() => {
    if (!input || !key) {
      latest.current = null;
      dirty.current = false;
      if (timer.current) clearTimeout(timer.current);
      return;
    }
    if (latest.current?.key === key) return; // same plot, nothing to do
    latest.current = { input, key };
    dirty.current = true;
    if (held.current > 0) {
      // during a drag: follow live (about 40 ms a run, one at a time, newest shape wins)
      dirty.current = false;
      start(latest.current);
      return;
    }
    // a change right after a release is the gesture's final outline: run at once
    schedule(performance.now() - releasedAt.current < 120 ? 0 : SETTLE_MS);
  }, [input, key, schedule, start]);

  useEffect(() => () => {
    if (timer.current) clearTimeout(timer.current);
  }, []);

  // dev only: time from release to designs on screen
  useEffect(() => {
    if (process.env.NODE_ENV === "production" || !state.result) return;
    const w = window as unknown as { __gmDesigns?: { releaseToShownMs: number; engineMs: number | null }[]; __gmDesignsResult?: unknown };
    w.__gmDesignsResult = state.result;
    w.__gmDesigns ??= [];
    w.__gmDesigns.push({ releaseToShownMs: performance.now() - releasedAt.current, engineMs: state.ms });
  }, [state.result, state.ms]);

  const fresh = !!key && state.key === key;
  // no designs while the plot itself is refused (outside the area, crossing, too small)
  const plotOk = !!live?.ok;
  const result = ring && plotOk ? state.result : null;
  const design = (selected && result?.ok && result.designs.find((d) => d.strategy === selected)) || null;

  const select = useCallback(
    (s: Strategy | null) => {
      setSelected(s);
      const d = s && state.result?.ok ? state.result.designs.find((x) => x.strategy === s) : null;
      // the rules panel and the allowed space follow the class the design is held to
      if (d?.status === "fit") setHeightClass(d.class);
    },
    [state.result, setHeightClass],
  );

  // keep the rules class on the selected design's class as designs update
  const designClass = design?.status === "fit" ? design.class : null;
  useEffect(() => {
    if (designClass) setHeightClass(designClass);
  }, [designClass, setHeightClass]);

  const value = useMemo<DesignsState>(
    () => ({
      result,
      forInput: result ? state.input : null,
      fresh,
      busy: !!ring && !fresh && !state.failed,
      failed: state.failed,
      ms: state.ms,
      selected,
      select,
      design,
    }),
    [result, state.input, fresh, ring, state.failed, state.ms, selected, select, design],
  );
  return <DesignsContext.Provider value={value}>{children}</DesignsContext.Provider>;
}

export function useDesigns() {
  const ctx = useContext(DesignsContext);
  if (!ctx) throw new Error("useDesigns must be used inside <DesignsProvider>");
  return ctx;
}
