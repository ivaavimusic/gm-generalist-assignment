"use client";

import { useCallback, useState, useSyncExternalStore } from "react";
import { PHONE_QUERY, useMedia } from "@/lib/use-media";

// phones: the panels are a bottom sheet, one open at a time, starting folded and not remembered
let sheetOpen: string | null = null;
const sheetListeners = new Set<() => void>();
function subscribeSheet(cb: () => void) {
  sheetListeners.add(cb);
  return () => {
    sheetListeners.delete(cb);
  };
}
function setSheet(key: string | null) {
  sheetOpen = key;
  sheetListeners.forEach((cb) => cb());
}

/** Open or folded state of a floating panel. On wider screens it is remembered across reloads; on phones
 * the panels start folded and opening one folds the other. Panels only render on the client once a plot
 * exists, so reading storage in the initial state is safe. */
export function usePanelOpen(key: string, initial = true) {
  const storeKey = `gm-panel-${key}`;
  const phone = useMedia(PHONE_QUERY);
  const sheet = useSyncExternalStore(subscribeSheet, () => sheetOpen, () => null);
  const [wide, setWide] = useState<boolean>(() => {
    if (typeof window === "undefined") return initial;
    const v = window.localStorage.getItem(storeKey);
    return v === null ? initial : v === "1";
  });
  const setOpen = useCallback(
    (v: boolean) => {
      if (window.matchMedia(PHONE_QUERY).matches) {
        if (v) setSheet(key);
        else if (sheetOpen === key) setSheet(null);
        return;
      }
      setWide(v);
      try {
        window.localStorage.setItem(storeKey, v ? "1" : "0");
      } catch {
        // storage can be blocked; the panel still works for this visit
      }
    },
    [key, storeKey],
  );
  return [phone ? sheet === key : wide, setOpen] as const;
}
