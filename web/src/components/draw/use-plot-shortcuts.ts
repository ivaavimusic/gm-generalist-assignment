"use client";

import { useEffect } from "react";
import type { usePlotDrawing } from "./use-plot-drawing";

type Drawing = ReturnType<typeof usePlotDrawing>;

/** Typing in a field, or in a popover: the field keeps its own keys (its own undo, Backspace, Escape). */
function inField(t: EventTarget | null) {
  if (!(t instanceof HTMLElement)) return false;
  return t.isContentEditable || !!t.closest("input, textarea, select, [contenteditable], [data-slot='popover-content']");
}

/**
 * Every keyboard shortcut for the plot, in one place.
 * Cmd or Ctrl + Z undo, Cmd or Ctrl + Shift + Z and Ctrl + Y redo.
 * Delete or Backspace removes the picked corner, or else the selected plot (one undo step either way).
 * Escape lets go of the picked corner, or else of the plot. While the pen is out, Escape belongs to the pen.
 */
export function usePlotShortcuts(d: Drawing) {
  const { history, mode, selected, corner, setCorner, deleteCorner, clear, deselect, ring } = d;
  const { undo, redo } = history;
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.defaultPrevented || inField(e.target)) return;
      const key = e.key.toLowerCase();
      if (e.metaKey || e.ctrlKey) {
        if (e.altKey) return;
        if (key === "z") {
          e.preventDefault();
          if (e.shiftKey) redo();
          else undo();
        } else if (key === "y" && e.ctrlKey && !e.metaKey) {
          e.preventDefault();
          redo();
        }
        return;
      }
      if (e.altKey || mode !== "edit" || !selected || !ring) return;
      if (e.key === "Delete" || e.key === "Backspace") {
        e.preventDefault();
        if (corner !== null) deleteCorner(corner);
        else clear();
      } else if (e.key === "Escape") {
        e.preventDefault();
        if (corner !== null) setCorner(null);
        else deselect();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [undo, redo, mode, selected, corner, setCorner, deleteCorner, clear, deselect, ring]);
}
