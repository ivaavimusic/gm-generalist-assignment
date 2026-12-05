"use client";

import { useEffect, useRef, useState, type ReactNode } from "react";
import { SiteOverlay } from "@/components/site/site-overlay";
import { PHONE_QUERY, useMedia } from "@/lib/use-media";
import { PlotActions } from "./plot-actions";
import { useSceneSelect } from "./use-scene-select";
import { PlotStatus } from "./plot-status";
import { ToolRail } from "./tool-rail";
import { TransformOverlay } from "./transform-overlay";
import { usePlotDrawing } from "./use-plot-drawing";
import { usePlotShortcuts } from "./use-plot-shortcuts";
import { useTransformGestures } from "./use-transform-gestures";

/**
 * On phones the panels are a bottom sheet with the status line on top. Its height from the bottom of the map
 * is shared as `--sheet-h` (the attribution sits above it) and returned in px, so things placed from
 * the map in px (the plot action bar, the zone chip) stay clear of it. Zero on wider screens.
 */
function useSheetHeight() {
  const ref = useRef<HTMLDivElement>(null);
  const phone = useMedia(PHONE_QUERY);
  const [h, setH] = useState(0);
  useEffect(() => {
    const el = ref.current;
    const host = el?.parentElement;
    if (!el || !host) return;
    const measure = () => {
      const v = phone && el.offsetHeight > 0 ? Math.round(host.getBoundingClientRect().bottom - el.getBoundingClientRect().top) : 0;
      host.style.setProperty("--sheet-h", `${v}px`);
      setH(v);
    };
    measure();
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    ro.observe(host);
    return () => {
      ro.disconnect();
      host.style.removeProperty("--sheet-h");
    };
  }, [phone]);
  return [ref, h] as const;
}

/** The floating UI over the map: tool rail on the left (a row at the top on phones), panels beside it (a bottom sheet on phones). */
export function PlotWorkspace({ children }: { children?: ReactNode }) {
  const d = usePlotDrawing();
  const g = useTransformGestures(d);
  usePlotShortcuts(d);
  useSceneSelect(d);
  const [sheetRef, inset] = useSheetHeight();
  const phone = useMedia(PHONE_QUERY);
  return (
    <>
      <ToolRail d={d} />
      <SiteOverlay d={d} inset={inset} />
      <TransformOverlay d={d} g={g} />
      <PlotActions d={d} g={g} inset={inset} />
      {!phone && <PlotStatus d={d} />}
      <div ref={sheetRef} className="map-overlay">
        {/* phones: the status line rides on top of the bottom sheet */}
        {phone && <PlotStatus d={d} />}
        {children}
      </div>
    </>
  );
}
