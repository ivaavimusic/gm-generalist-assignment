"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import {
  TerraDraw,
  TerraDrawPolygonMode,
  TerraDrawSelectMode,
  ValidateNotSelfIntersecting,
  type GeoJSONStoreFeatures,
  type HexColor,
} from "terra-draw";
import { TerraDrawMapLibreGLAdapter } from "terra-draw-maplibre-gl-adapter";
import { useTheme } from "next-themes";
import { useMap } from "@/components/map";
import type { LonLat } from "@/lib/engine";
import { minAreaAngle } from "./geometry";
import { usePlot } from "./plot-context";
import { presetRing, type PresetId } from "./presets";
import { usePlotHistory, type PlotSnapshot } from "./use-plot-history";

const MAX_CORNERS = 24;

export type DrawMode = "idle" | "draw" | "edit";

function inks(dark: boolean) {
  const ink: HexColor = dark ? "#f2f2f2" : "#111111";
  const paper: HexColor = dark ? "#111111" : "#ffffff";
  return {
    polygon: {
      fillColor: ink,
      fillOpacity: 0.08,
      outlineColor: ink,
      outlineWidth: 2,
      closingPointColor: paper,
      closingPointOutlineColor: ink,
      closingPointWidth: 5,
      closingPointOutlineWidth: 2,
    },
    select: {
      selectedPolygonColor: ink,
      selectedPolygonFillOpacity: 0.1,
      selectedPolygonOutlineColor: ink,
      selectedPolygonOutlineWidth: 2,
    },
  };
}

function ringOf(f: GeoJSONStoreFeatures | undefined): LonLat[] | null {
  if (!f || f.geometry.type !== "Polygon") return null;
  const coords = f.geometry.coordinates[0] as LonLat[];
  return coords.slice(0, -1).map(([x, y]) => [x, y]);
}

/** A lot on Thong Lo (24 m road, zone ย.9, high-rise possible, no warnings) found with the
 * `find_lots` helper in crates/engine-wasm/tests/break_it.rs. */
const DEFAULT_LOT: [number, number] = [100.5837, 13.7364];

/** Terra Draw on the map: pen, preset shapes and selecting the one plot, with live validation. It holds the outline; the handles write to it through `setOutline`. */
export function usePlotDrawing() {
  const map = useMap();
  const { ring, overrides, zoneOverride, entry, setRing, setOverrides, setZone, setEntry, resetEdits } = usePlot();
  const drawRef = useRef<TerraDraw | null>(null);
  const plotIdRef = useRef<string | number | null>(null);
  const [mode, setMode] = useState<DrawMode>("idle");
  const [blocked, setBlocked] = useState<string | null>(null);
  const [selected, setSelected] = useState(false);
  // orientation of the plot's own frame (radians, counter-clockwise from east): set when a plot appears, then only rotation changes it
  const [angle, setAngle] = useState(0);
  // the corner picked for deleting, if any
  const [corner, setCorner] = useState<number | null>(null);
  const { resolvedTheme } = useTheme();
  const dark = resolvedTheme === "dark";
  const darkRef = useRef(dark);
  useEffect(() => {
    darkRef.current = dark;
  }, [dark]);

  useEffect(() => {
    if (!map) return;
    const styles = inks(darkRef.current);

    // block shapes the engine would reject anyway, and say why
    const validation = (feature: GeoJSONStoreFeatures) => {
      if (feature.geometry.type === "Polygon" && feature.geometry.coordinates[0].length - 1 > MAX_CORNERS) {
        setBlocked(`Use at most ${MAX_CORNERS} corners`);
        return { valid: false, reason: "too many corners" };
      }
      const r = ValidateNotSelfIntersecting(feature);
      setBlocked(r.valid ? null : "The outline cannot cross itself");
      return r;
    };

    const draw = new TerraDraw({
      adapter: new TerraDrawMapLibreGLAdapter({ map, minPixelDragDistanceSelecting: 6, minPixelDragDistance: 4 }),
      modes: [
        new TerraDrawPolygonMode({
          validation,
          styles: styles.polygon,
        }),
        new TerraDrawSelectMode({
          flags: {
            polygon: {
              // the library only draws and selects the plot; moving, corners, size and rotation are ours (use-transform-gestures.ts)
              feature: { draggable: false, validation },
            },
          },
          // keys are ours (use-plot-shortcuts.ts)
          keyEvents: { deselect: null, delete: null, rotate: null, scale: null },
          styles: styles.select,
        }),
      ],
    });
    draw.start();
    drawRef.current = draw;

    let frame = 0;
    const sync = () => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => {
        const id = plotIdRef.current;
        if (id === null) return;
        const r = ringOf(draw.getSnapshotFeature(id));
        if (r) setRing(r);
      });
    };

    draw.on("finish", (id) => {
      const f = draw.getSnapshotFeature(id);
      if (!f || f.geometry.type !== "Polygon") return;
      // one plot at a time
      const others = draw.getSnapshot().filter((g) => g.id !== id).map((g) => g.id as string);
      if (others.length) draw.removeFeatures(others);
      plotIdRef.current = id;
      const r = ringOf(f);
      if (r && draw.getMode() !== "select") {
        // a new plot: what the user set on the old one does not carry over
        resetEdits();
        setAngle(minAreaAngle(r));
        setCorner(null);
      }
      // set the outline now, in the same update as the reset, so a new plot is one undo step
      if (r) setRing(r);
      if (draw.getMode() !== "select") {
        draw.setMode("select");
        draw.selectFeature(id);
        setMode("edit");
      }
    });
    draw.on("select", (id) => {
      if (id === plotIdRef.current) setSelected(true);
    });
    draw.on("deselect", () => {
      setSelected(false);
      setCorner(null);
    });
    draw.on("change", (ids) => {
      if (plotIdRef.current !== null && ids.includes(plotIdRef.current)) sync();
    });

    return () => {
      cancelAnimationFrame(frame);
      // the map can already be torn down (hot reload, theme style swap); stopping then throws inside Terra Draw
      try {
        if (draw.enabled) draw.stop();
      } catch {
        // nothing left to clean up
      }
      drawRef.current = null;
      plotIdRef.current = null;
    };
  }, [map, setRing, resetEdits]);

  // follow the theme without restarting the drawing (which would drop the plot)
  useEffect(() => {
    const draw = drawRef.current;
    if (!draw) return;
    const styles = inks(dark);
    draw.setModeStyles("polygon", styles.polygon);
    draw.setModeStyles("select", styles.select);
  }, [dark]);

  const startPen = useCallback(() => {
    const draw = drawRef.current;
    if (!draw) return;
    setBlocked(null);
    draw.setMode("polygon");
    setMode("draw");
  }, []);

  const placePreset = useCallback(
    (id: PresetId) => {
      const draw = drawRef.current;
      if (!draw || !map) return;
      // zoomed out, the map centre is often a road; start on a clean roadside lot instead
      const c = map.getZoom() < 17 ? { lng: DEFAULT_LOT[0], lat: DEFAULT_LOT[1] } : map.getCenter();
      const r = presetRing(id, [c.lng, c.lat]);
      draw.clear();
      const out = draw.addFeatures([
        { type: "Feature", geometry: { type: "Polygon", coordinates: [[...r, r[0]]] }, properties: { mode: "polygon" } },
      ]);
      const res = out[0];
      if (!res?.valid) return;
      plotIdRef.current = res.id as string;
      resetEdits();
      setRing(r);
      setAngle(minAreaAngle(r));
      setCorner(null);
      setBlocked(null);
      // bring the new plot into view at a working zoom
      map.easeTo({ center: [c.lng, c.lat], zoom: Math.max(map.getZoom(), 18), duration: 600 });
      draw.setMode("select");
      draw.selectFeature(res.id as string);
      setMode("edit");
    },
    [map, setRing, resetEdits],
  );

  const clear = useCallback(() => {
    const draw = drawRef.current;
    if (!draw) return;
    draw.clear();
    draw.setMode("select");
    plotIdRef.current = null;
    setRing(null);
    setBlocked(null);
    setSelected(false);
    setCorner(null);
    setMode("idle");
  }, [setRing]);

  /**
   * Replace the plot outline, and its frame orientation when the change is a rotation. The one way handles and buttons change the plot.
   * Rounded to 8 decimals, which the drawing library needs. Returns false, and changes nothing, when the outline is not allowed.
   */
  const setOutline = useCallback(
    (r: LonLat[], nextAngle?: number) => {
      const draw = drawRef.current;
      const id = plotIdRef.current;
      if (!draw || id === null || r.length < 3) return false;
      const round = (v: number) => Math.round(v * 1e8) / 1e8;
      const rr = r.map(([x, y]) => [round(x), round(y)] as LonLat);
      if (rr.some(([x, y]) => !Number.isFinite(x) || !Number.isFinite(y))) return false;
      try {
        // runs the same validation as drawing, which also sets or clears the message
        draw.updateFeatureGeometry(id, { type: "Polygon", coordinates: [[...rr, rr[0]]] });
      } catch {
        return false;
      }
      setRing(rr);
      if (nextAngle !== undefined) setAngle(nextAngle);
      return true;
    },
    [setRing],
  );

  /** Remove one corner (a plot keeps at least three). */
  const deleteCorner = useCallback(
    (i: number) => {
      if (!ring || ring.length <= 3 || i < 0 || i >= ring.length) return false;
      const ok = setOutline(ring.filter((_, k) => k !== i));
      if (ok) setCorner(null);
      return ok;
    },
    [ring, setOutline],
  );

  /** Drop the "not allowed" message once a gesture ends: the outline on the map is always an allowed one. */
  const settle = useCallback(() => setBlocked(null), []);

  /** Let go of the plot (it stays, the handles and the bar hide). */
  const deselect = useCallback(() => {
    const draw = drawRef.current;
    const id = plotIdRef.current;
    if (!draw || id === null) return;
    try {
      draw.deselectFeature(id);
    } catch {
      // not selected
    }
  }, []);

  const edit = useCallback(() => {
    const draw = drawRef.current;
    const id = plotIdRef.current;
    if (!draw || id === null) return;
    draw.setMode("select");
    draw.selectFeature(id);
    setMode("edit");
  }, []);

  /** Put a remembered plot back: the outline into the drawing (or no plot), and what the user set by hand. */
  const restore = useCallback(
    (s: PlotSnapshot) => {
      const draw = drawRef.current;
      if (!draw) return;
      if (!s.ring) {
        clear();
      } else {
        // leave the pen if it is out (its unfinished outline is dropped)
        if (draw.getMode() !== "select") draw.setMode("select");
        const id = plotIdRef.current;
        if (id !== null && draw.getSnapshotFeature(id)) {
          setOutline(s.ring, s.angle);
        } else {
          draw.clear();
          const res = draw.addFeatures([
            { type: "Feature", geometry: { type: "Polygon", coordinates: [[...s.ring, s.ring[0]]] }, properties: { mode: "polygon" } },
          ])[0];
          if (!res?.valid) return;
          plotIdRef.current = res.id as string;
          setRing(s.ring);
          setAngle(s.angle);
        }
        try {
          draw.selectFeature(plotIdRef.current as string);
        } catch {
          // already selected
        }
        setMode("edit");
      }
      setOverrides(() => s.overrides);
      setZone(s.zoneOverride);
      setEntry(s.entry);
      setCorner(null);
      setBlocked(null);
    },
    [clear, setOutline, setRing, setOverrides, setZone, setEntry],
  );

  const history = usePlotHistory({ ring, overrides, zoneOverride, entry, angle }, restore);

  return { map, ring, ready: !!map, mode, blocked, selected, hasPlot: !!ring, angle, corner, setCorner, deleteCorner, settle, maxCorners: MAX_CORNERS, startPen, placePreset, clear, edit, deselect, setOutline, history };
}
