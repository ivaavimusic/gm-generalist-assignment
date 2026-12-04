"use client";

import { createContext, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { DEFAULT_ZONE, usePlot } from "@/components/draw";
import { createLiveSite, type Analysis, type EnvelopeRule, type HeightClass } from "@/lib/engine";

/**
 * What the user is looking at: which building size class (shared by the rules panel and the 3D
 * view), and which rules are switched off to see what they take away from the allowed space.
 * Switched-off rules only change `explore`, a second analysis for the 3D view; designs and their
 * checklists run from the live analysis, which always follows every rule.
 */
type View = {
  heightClass: HeightClass | null;
  setHeightClass: (c: HeightClass | null) => void;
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
  const [off, setOff] = useState<EnvelopeRule[]>([]);
  const [explore, setExplore] = useState<Analysis | null>(null);
  const { ring, overrides, zoneOverride, entry } = usePlot();

  // a deleted plot takes its switched-off rules with it
  const [lastRing, setLastRing] = useState(ring);
  if (lastRing !== ring) {
    setLastRing(ring);
    if (!ring && off.length) setOff([]);
  }
  // with every rule back on, drop the old result so it never flashes when a rule goes off again
  if (!off.length && explore) setExplore(null);

  const run = useMemo(
    () =>
      createLiveSite(
        ({ result }) => setExplore(result.ok && result.analysis.ok ? result.analysis : null),
        () => setExplore(null),
      ),
    [],
  );
  useEffect(() => {
    if (!ring || !off.length) return;
    run({ plot: ring, overrides, zone: zoneOverride, fallback_zone: DEFAULT_ZONE, entry, disabled_rules: off });
  }, [ring, overrides, zoneOverride, entry, off, run]);

  const value = useMemo<View>(
    () => ({
      heightClass,
      setHeightClass,
      off,
      setRule: (rule, on) => setOff((o) => (on ? o.filter((r) => r !== rule) : o.includes(rule) ? o : [...o, rule])),
      explore: ring && off.length ? explore : null,
    }),
    [heightClass, off, explore, ring],
  );
  return <ViewContext.Provider value={value}>{children}</ViewContext.Provider>;
}

export function useView() {
  const ctx = useContext(ViewContext);
  if (!ctx) throw new Error("useView must be used inside <ViewProvider>");
  return ctx;
}
