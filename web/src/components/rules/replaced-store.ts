import { useSyncExternalStore } from "react";

/** How many existing buildings the plot replaces (hidden on the map, outlined faintly). */
let count = 0;
const subs = new Set<() => void>();

export function setReplacedCount(n: number) {
  if (n === count) return;
  count = n;
  subs.forEach((f) => f());
}

export function useReplacedCount() {
  return useSyncExternalStore(
    (f) => {
      subs.add(f);
      return () => subs.delete(f);
    },
    () => count,
    () => 0,
  );
}
