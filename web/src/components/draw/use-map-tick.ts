"use client";

import { useEffect, useState } from "react";
import type { useMap } from "@/components/map";

/** Re-render whenever the map moves, turns, tilts or changes size, so things placed with `map.project` follow it. */
export function useMapTick(map: ReturnType<typeof useMap>) {
  const [tick, setTick] = useState(0);
  useEffect(() => {
    if (!map) return;
    const on = () => setTick((t) => t + 1);
    map.on("move", on);
    map.on("resize", on);
    return () => {
      map.off("move", on);
      map.off("resize", on);
    };
  }, [map]);
  return tick;
}
