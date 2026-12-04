"use client";

import { useCallback, useState } from "react";

/** Open or folded state of a floating panel, remembered across reloads. Panels only render on the
 * client once a plot exists, so reading storage in the initial state is safe. */
export function usePanelOpen(key: string, initial = true) {
  const storeKey = `gm-panel-${key}`;
  const [open, setOpenState] = useState<boolean>(() => {
    if (typeof window === "undefined") return initial;
    const v = window.localStorage.getItem(storeKey);
    return v === null ? initial : v === "1";
  });
  const setOpen = useCallback(
    (v: boolean) => {
      setOpenState(v);
      try {
        window.localStorage.setItem(storeKey, v ? "1" : "0");
      } catch {
        // storage can be blocked; the panel still works for this visit
      }
    },
    [storeKey],
  );
  return [open, setOpen] as const;
}
