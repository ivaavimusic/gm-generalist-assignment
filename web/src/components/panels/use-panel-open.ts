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

/** Open or folded state of a floating panel. On wider screens every visit starts with the panels open
 * (a fold lasts for the visit, not across reloads); on phones the panels start folded, so the map shows,
 * and opening one folds the other. */
export function usePanelOpen(key: string, initial = true) {
  const phone = useMedia(PHONE_QUERY);
  const sheet = useSyncExternalStore(subscribeSheet, () => sheetOpen, () => null);
  const [wide, setWide] = useState<boolean>(initial);
  const setOpen = useCallback(
    (v: boolean) => {
      if (window.matchMedia(PHONE_QUERY).matches) {
        if (v) setSheet(key);
        else if (sheetOpen === key) setSheet(null);
        return;
      }
      setWide(v);
    },
    [key],
  );
  return [phone ? sheet === key : wide, setOpen] as const;
}
