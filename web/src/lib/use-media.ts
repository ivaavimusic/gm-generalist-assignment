"use client";

import { useSyncExternalStore } from "react";

/** Phones: the width where the panels become a bottom sheet and the tool rail a row at the top (matches globals.css). */
export const PHONE_QUERY = "(max-width: 639px)";
/** A finger rather than a mouse. */
export const TOUCH_QUERY = "(pointer: coarse)";

/** Whether a media query matches, kept current. False on the server. */
export function useMedia(query: string) {
  return useSyncExternalStore(
    (cb) => {
      const m = window.matchMedia(query);
      m.addEventListener("change", cb);
      return () => m.removeEventListener("change", cb);
    },
    () => window.matchMedia(query).matches,
    () => false,
  );
}
