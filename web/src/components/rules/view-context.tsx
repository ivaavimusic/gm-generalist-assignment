"use client";

import { createContext, useContext, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { DEFAULT_ZONE, DEMO_AREA, usePlot } from "@/components/draw";
import { createLiveSite, type Analysis, type EnvelopeRule, type HeightClass, type LiveInput } from "@/lib/engine";

/**
 * What the user is looking at: which building size class (shared by the rules panel and the 3D
 * view), and which rules are switched off to see what they take away from the allowed space.
 * Switched-off rules only change `explore`, a second analysis for the 3D view; designs and their
 * checklists run from the live analysis, which always follows every rule.
 */
type View = {
  heightClass: HeightClass | null;
  setHeightClass: (c: HeightClass | null) => void;
  /** the size the user picked in Rules, null until they pick one; designs built for another size go inactive */
  sizePick: HeightClass | null;
  pickSize: (c: HeightClass) => void;
  /** rules switched off, empty when every rule is on */
  off: EnvelopeRule[];
  setRule: (rule: EnvelopeRule, on: boolean) => void;
  /** the analysis without the switched-off rules, null when every rule is on */
  explore: Analysis | null;
};

const ViewContext = createContext<View | null>(null);

export function ViewProvider({ children }: { children: ReactNode }) {
  // null = follow the largest class the plot allows
  const [heightClass, setHeightClass] = useState<HeightClass | null>(null);
  const [sizePick, setSizePick] = useState<HeightClass | null>(null);
  const [off, setOff] = useState<EnvelopeRule[]>([]);
  const [explore, setExplore] = useState<Analysis | null>(null);
  const { ring, overrides, zoneOverride, entry, buildingType } = usePlot();

  // a deleted plot takes its switched-off rules with it
  const [lastRing, setLastRing] = useState(ring);
  if (lastRing !== ring) {
    setLastRing(ring);
    if (!ring && off.length) setOff([]);
    if (!ring && sizePick) setSizePick(null);
  }
  // with every rule back on, drop the old result so it never flashes when a rule goes off again
  if (!off.length && explore) setExplore(null);

  // only the reply to the newest request is shown, so a slow older one (other switches, another
  // plot) never appears for the current state
  const latest = useRef<LiveInput | null>(null);
  const runner = useRef<ReturnType<typeof createLiveSite> | null>(null);
  useEffect(() => {
    runner.current = createLiveSite(
      ({ result }, input) => {
        if (input !== latest.current) return;
        setExplore(result.ok && result.analysis.ok ? result.analysis : null);
      },
      (_, input) => {
        if (input === latest.current) setExplore(null);
      },
    );
    return () => {
      runner.current = null;
    };
  }, []);
  useEffect(() => {
    if (!ring || !off.length) {
      latest.current = null;
      return;
    }
    // the same limits and type as the main analysis, minus the switched-off rules
    const input: LiveInput = { plot: ring, overrides, zone: zoneOverride, fallback_zone: DEFAULT_ZONE, entry, bounds: DEMO_AREA, building_type: buildingType, disabled_rules: off };
    latest.current = input;
    runner.current?.(input);
  }, [ring, overrides, zoneOverride, entry, buildingType, off]);

  const value = useMemo<View>(
    () => ({
      heightClass,
      setHeightClass,
      sizePick,
      pickSize: (c) => {
        setSizePick(c);
        setHeightClass(c);
      },
      off,
      setRule: (rule, on) => setOff((o) => (on ? o.filter((r) => r !== rule) : o.includes(rule) ? o : [...o, rule])),
      explore: ring && off.length ? explore : null,
    }),
    [heightClass, sizePick, off, explore, ring],
  );
  return <ViewContext.Provider value={value}>{children}</ViewContext.Provider>;
}

export function useView() {
  const ctx = useContext(ViewContext);
  if (!ctx) throw new Error("useView must be used inside <ViewProvider>");
  return ctx;
}
