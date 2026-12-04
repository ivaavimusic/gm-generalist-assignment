"use client";

import { useCallback, useState } from "react";
import type { PlotState } from "./plot-context";

/** A plot state worth going back to. `angle` is the frame orientation, kept so undoing a rotation turns the frame back too. */
export type PlotSnapshot = PlotState & { angle: number };

const MAX_STEPS = 50;

type History = { past: PlotSnapshot[]; future: PlotSnapshot[]; at: PlotSnapshot };

function sameRing(a: PlotState["ring"], b: PlotState["ring"]) {
  if (a === b) return true;
  if (!a || !b || a.length !== b.length) return false;
  // within the 8 decimal rounding `setOutline` applies (about 1 mm), so writing a remembered outline back is not a new step
  return a.every((p, i) => Math.abs(p[0] - b[i][0]) < 1e-8 && Math.abs(p[1] - b[i][1]) < 1e-8);
}

/** Same plot as far as the user can tell (the frame angle alone is not an edit). */
function samePlot(a: PlotState, b: PlotState) {
  return (
    sameRing(a.ring, b.ring) &&
    a.entry === b.entry &&
    JSON.stringify(a.overrides) === JSON.stringify(b.overrides) &&
    JSON.stringify(a.zoneOverride) === JSON.stringify(b.zoneOverride)
  );
}

/**
 * Undo and redo for the plot. It watches the plot state: every settled change is one step, whoever made it
 * (shape tools, the bar, road and entry edits). A drag calls `hold` when it starts and `release` when it ends,
 * so the whole drag is one step. Changes that only repeat the same values (the drawing library echoing an outline back) are not steps.
 * `apply` writes a snapshot back into the drawing and the plot state.
 */
export function usePlotHistory(current: PlotSnapshot, apply: (s: PlotSnapshot) => void) {
  const [h, setH] = useState<History>({ past: [], future: [], at: current });
  const [held, setHeld] = useState(false);

  // record during render (React's "adjust state when inputs change"), so the counts are right on the same frame
  if (!held && h.at !== current) {
    if (!samePlot(h.at, current)) setH({ past: [...h.past, h.at].slice(-MAX_STEPS), future: [], at: current });
    else if (h.at.angle !== current.angle) setH({ ...h, at: current });
  }

  const undo = useCallback(() => {
    if (held || !h.past.length) return;
    const target = h.past[h.past.length - 1];
    setH({ past: h.past.slice(0, -1), future: [h.at, ...h.future], at: target });
    apply(target);
  }, [held, h, apply]);

  const redo = useCallback(() => {
    if (held || !h.future.length) return;
    const target = h.future[0];
    setH({ past: [...h.past, h.at].slice(-MAX_STEPS), future: h.future.slice(1), at: target });
    apply(target);
  }, [held, h, apply]);

  const hold = useCallback(() => setHeld(true), []);
  const release = useCallback(() => setHeld(false), []);

  return { canUndo: !held && h.past.length > 0, canRedo: !held && h.future.length > 0, undo, redo, hold, release };
}
