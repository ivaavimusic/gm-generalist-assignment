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
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { useMap } from "@/components/map";
import type { LonLat } from "@/lib/engine";
import { plotMessage } from "./messages";
import { usePlot } from "./plot-context";
import { presetRing, type PresetId } from "./presets";
import { useLiveAnalysisContext } from "./analysis-context";

const MAX_CORNERS = 24;

type Mode = "idle" | "draw" | "edit";

function ringOf(f: GeoJSONStoreFeatures | undefined): LonLat[] | null {
  if (!f || f.geometry.type !== "Polygon") return null;
  const coords = f.geometry.coordinates[0] as LonLat[];
  return coords.slice(0, -1).map(([x, y]) => [x, y]);
}

/** Pen, preset shapes and corner editing for the one plot, with live validation. */
export function PlotDraw() {
  const map = useMap();
  const { ring, setRing } = usePlot();
  const { result } = useLiveAnalysisContext();
  const drawRef = useRef<TerraDraw | null>(null);
  const plotIdRef = useRef<string | number | null>(null);
  const [mode, setMode] = useState<Mode>("idle");
  const [blocked, setBlocked] = useState<string | null>(null);

  useEffect(() => {
    if (!map) return;
    const dark = document.documentElement.classList.contains("dark");
    const ink: HexColor = dark ? "#f2f2f2" : "#111111";
    const paper: HexColor = dark ? "#111111" : "#ffffff";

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
      adapter: new TerraDrawMapLibreGLAdapter({ map }),
      modes: [
        new TerraDrawPolygonMode({
          validation,
          styles: {
            fillColor: ink,
            fillOpacity: 0.08,
            outlineColor: ink,
            outlineWidth: 2,
            closingPointColor: paper,
            closingPointOutlineColor: ink,
            closingPointWidth: 5,
            closingPointOutlineWidth: 2,
          },
        }),
        new TerraDrawSelectMode({
          flags: {
            polygon: {
              feature: {
                draggable: true,
                validation,
                coordinates: { midpoints: true, draggable: true, deletable: true },
              },
            },
          },
          styles: {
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
    setMode("idle");
  }, [setRing]);

  const status = blocked ? { tone: "error" as const, text: blocked } : plotMessage(ring ? result : null);
  const hint =
    mode === "draw"
      ? "Click to add corners, click the first corner to finish"
      : mode === "edit"
        ? "Drag corners to reshape, drag a midpoint to add a corner"
        : "Draw a plot, or start from a shape";

  return (
    <Card size="sm">
      <CardHeader>
        <CardTitle>
          <span className="mono">Plot</span>
        </CardTitle>
        <CardDescription>{hint}</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        <div className="flex flex-wrap gap-2">
          <Button size="sm" variant={mode === "draw" ? "default" : "outline"} onClick={startPen} disabled={!map}>
            Draw
          </Button>
          <Button size="sm" variant="outline" onClick={() => placePreset("rectangle")} disabled={!map}>
            Rectangle
          </Button>
          <Button size="sm" variant="outline" onClick={() => placePreset("l-shape")} disabled={!map}>
            L shape
          </Button>
          <Button size="sm" variant="outline" onClick={() => placePreset("trapezoid")} disabled={!map}>
            Trapezoid
          </Button>
          {ring && (
            <Button size="sm" variant="ghost" onClick={clear}>
              Clear
            </Button>
          )}
        </div>
        {status && (
          <p
            role="status"
            className={status.tone === "error" ? "text-sm text-destructive" : "text-sm text-muted-foreground"}
          >
            {status.text}
          </p>
        )}
      </CardContent>
    </Card>
  );
}
