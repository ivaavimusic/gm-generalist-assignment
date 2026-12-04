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
import { usePlot } from "./plot-context";
import { presetRing, type PresetId } from "./presets";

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
      selectionPointColor: paper,
      selectionPointOutlineColor: ink,
      selectionPointWidth: 5,
      selectionPointOutlineWidth: 2,
      midPointColor: ink,
      midPointOutlineColor: paper,
      midPointWidth: 3,
      midPointOutlineWidth: 1,
    },
  };
}

function ringOf(f: GeoJSONStoreFeatures | undefined): LonLat[] | null {
  if (!f || f.geometry.type !== "Polygon") return null;
  const coords = f.geometry.coordinates[0] as LonLat[];
  return coords.slice(0, -1).map(([x, y]) => [x, y]);
}

/** Terra Draw on the map: pen, preset shapes and corner editing for the one plot, with live validation. */
export function usePlotDrawing() {
  const map = useMap();
  const { ring, setRing } = usePlot();
  const drawRef = useRef<TerraDraw | null>(null);
  const plotIdRef = useRef<string | number | null>(null);
  const [mode, setMode] = useState<DrawMode>("idle");
  const [blocked, setBlocked] = useState<string | null>(null);
  const [selected, setSelected] = useState(false);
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
      // a few pixels of slack so a click on the plot does not nudge it
      adapter: new TerraDrawMapLibreGLAdapter({ map, minPixelDragDistanceSelecting: 6, minPixelDragDistance: 4 }),
      modes: [
        new TerraDrawPolygonMode({
          validation,
          styles: styles.polygon,
        }),
        new TerraDrawSelectMode({
          flags: {
            polygon: {
              feature: {
                draggable: true,
                // keyboard extras: hold R and drag to rotate, S to scale (the action bar has a rotate handle)
                rotateable: true,
                scaleable: true,
                validation,
                coordinates: { midpoints: true, draggable: true, deletable: true },
              },
            },
          },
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
      sync();
      if (draw.getMode() !== "select") {
        draw.setMode("select");
        draw.selectFeature(id);
        setMode("edit");
      }
    });
    draw.on("select", (id) => {
      if (id === plotIdRef.current) setSelected(true);
    });
    draw.on("deselect", () => setSelected(false));
    draw.on("change", (ids) => {
      if (plotIdRef.current !== null && ids.includes(plotIdRef.current)) sync();
    });

    return () => {
      cancelAnimationFrame(frame);
      draw.stop();
      drawRef.current = null;
      plotIdRef.current = null;
    };
  }, [map, setRing]);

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
      const c = map.getCenter();
      const r = presetRing(id, [c.lng, c.lat]);
      draw.clear();
      const out = draw.addFeatures([
        { type: "Feature", geometry: { type: "Polygon", coordinates: [[...r, r[0]]] }, properties: { mode: "polygon" } },
      ]);
      const res = out[0];
      if (!res?.valid) return;
      plotIdRef.current = res.id as string;
      setRing(r);
      setBlocked(null);
      // bring the new plot into view at a working zoom
      map.easeTo({ center: [c.lng, c.lat], zoom: Math.max(map.getZoom(), 18), duration: 600 });
      draw.setMode("select");
      draw.selectFeature(res.id as string);
      setMode("edit");
    },
    [map, setRing],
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
    setMode("idle");
  }, [setRing]);

  /** Replace the plot outline (used by rotate). Rounded to 8 decimals, which the drawing library needs. */
  const setOutline = useCallback(
    (r: LonLat[]) => {
      const draw = drawRef.current;
      const id = plotIdRef.current;
      if (!draw || id === null) return false;
      const round = (v: number) => Math.round(v * 1e8) / 1e8;
      const rr = r.map(([x, y]) => [round(x), round(y)] as LonLat);
      const geometry = { type: "Polygon" as const, coordinates: [[...rr, rr[0]]] };
      draw.updateFeatureGeometry(id, geometry);
      setRing(rr);
      return true;
    },
    [setRing],
  );

  const edit = useCallback(() => {
    const draw = drawRef.current;
    const id = plotIdRef.current;
    if (!draw || id === null) return;
    draw.setMode("select");
    draw.selectFeature(id);
    setMode("edit");
  }, []);

  return { map, ring, ready: !!map, mode, blocked, selected, hasPlot: !!ring, startPen, placePreset, clear, edit, setOutline };
}
