"use client";

import { useSyncExternalStore } from "react";
import { Kbd } from "@/components/ui/kbd";

const noop = () => () => {};
const isMac = () => /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);

/** Small reminder of the view controls, bottom left. Mouse and trackpad hints on desktop, touch hints on phones. */
export function MapHints() {
  // the key name depends on the platform, known only in the browser
  const mac = useSyncExternalStore(noop, isMac, () => true);
  return (
    <p className="map-hints" aria-label="Map controls">
      <span className="map-hints-pointer">
        <Kbd>{mac ? "⌘" : "Ctrl"}</Kbd> drag to tilt and turn
        <span aria-hidden className="map-hints-sep" />
        <Kbd>Scroll</Kbd> to zoom
      </span>
      <span className="map-hints-touch">Two fingers to tilt, turn and zoom</span>
    </p>
  );
}
