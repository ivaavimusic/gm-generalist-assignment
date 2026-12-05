"use client";

import { useEffect, useSyncExternalStore } from "react";
import { Kbd } from "@/components/ui/kbd";
import { useMap } from "./map-context";

const noop = () => () => {};
const isMac = () => /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);
const SEEN = "gm-hints-seen";

// shown on the first visit, and again whenever the "?" in the tool rail asks for it
let shown = false;
let decided = false;
const listeners = new Set<() => void>();
const emit = () => listeners.forEach((cb) => cb());
function subscribe(cb: () => void) {
  listeners.add(cb);
  return () => {
    listeners.delete(cb);
  };
}
function current() {
  if (!decided && typeof window !== "undefined") {
    decided = true;
    try {
      shown = window.localStorage.getItem(SEEN) !== "1";
    } catch {
      shown = true;
    }
  }
  return shown;
}
function hide() {
  if (!shown) return;
  shown = false;
  try {
    window.localStorage.setItem(SEEN, "1");
  } catch {
    // storage blocked: the hint shows again next visit, which is fine
  }
  emit();
}
/** Show the view controls hint again (the "?" in the tool rail). */
export function showMapHints() {
  decided = true;
  shown = true;
  emit();
}

/** The view controls, bottom left, taught once: shown on the first visit, faded after the first tilt, turn
 * or zoom (or 10 seconds), and back on demand. Mouse and trackpad hints on desktop, touch hints on touch screens. */
export function MapHints() {
  const map = useMap();
  const visible = useSyncExternalStore(subscribe, current, () => false);
  // the key name depends on the platform, known only in the browser
  const mac = useSyncExternalStore(noop, isMac, () => true);

  useEffect(() => {
    if (!visible || !map) return;
    // only the user's own moves count, not the camera moving itself
    const onUser = (e: { originalEvent?: unknown }) => {
      if (e.originalEvent) hide();
    };
    map.on("rotatestart", onUser);
    map.on("pitchstart", onUser);
    map.on("zoomstart", onUser);
    const t = setTimeout(hide, 10_000);
    return () => {
      clearTimeout(t);
      map.off("rotatestart", onUser);
      map.off("pitchstart", onUser);
      map.off("zoomstart", onUser);
    };
  }, [visible, map]);

  return (
    <p className="map-hints" data-hidden={!visible || undefined} aria-hidden={!visible} aria-label="Map controls">
      <span className="map-hints-pointer">
        <Kbd>{mac ? "⌘" : "Ctrl"}</Kbd> drag to tilt and turn
        <span aria-hidden className="map-hints-sep" />
        <Kbd>Scroll</Kbd> to zoom
      </span>
      <span className="map-hints-touch">Two fingers to tilt, turn and zoom</span>
    </p>
  );
}
