"use client";

import type { FeatureCollection, LineString } from "geojson";
import type { GeoJSONSource, MapLayerMouseEvent } from "maplibre-gl";
import { useEffect, useMemo, useState } from "react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Popover, PopoverContent, PopoverDescription, PopoverHeader, PopoverTitle, PopoverTrigger } from "@/components/ui/popover";
import { Switch } from "@/components/ui/switch";
import { ToggleGroup, ToggleGroupItem } from "@/components/ui/toggle-group";
import { useLiveAnalysisContext } from "@/components/draw/analysis-context";
import { usePlot } from "@/components/draw/plot-context";
import { boxOf, fromUV } from "@/components/draw/geometry";
import { useMapTick } from "@/components/draw/use-map-tick";
import type { usePlotDrawing } from "@/components/draw/use-plot-drawing";
import { CLASS_LABEL, defaultClass } from "@/components/rules/rules-data";
import { useView } from "@/components/rules/view-context";
import { useScenePalette } from "@/components/scene";
import { DEFAULT_ROAD_WIDTH, USER_ROAD_ID, type Analysis, type Edge, type LonLat, type ResolvedInput } from "@/lib/engine";
import { ccwOf, edgeRule, fmtWidth, shortRoadName } from "./site-data";
import { zoneCodeEn } from "@/lib/road-names";

type Drawing = ReturnType<typeof usePlotDrawing>;

export const SITE_LAYER = { source: "gm-site-edges", road: "gm-site-road", hover: "gm-site-edge-hover", hit: "gm-site-edge-hit" } as const;

type EdgeProps = { i: number; road: 0 | 1 };

function edgeLines(input: ResolvedInput | null): FeatureCollection<LineString, EdgeProps> {
  if (!input) return { type: "FeatureCollection", features: [] };
  const r = input.plot;
  return {
    type: "FeatureCollection",
    features: input.edges.map((e, i) => ({
      type: "Feature" as const,
      geometry: { type: "LineString" as const, coordinates: [r[i], r[(i + 1) % r.length]] },
      properties: { i, road: e.kind === "road" ? 1 : 0 },
    })),
  };
}

const SIDES = ["East", "North east", "North", "North west", "West", "South west", "South", "South east"];

/** Which way an edge faces, from its outward normal (CCW ring in lon and lat). */
function sideOf(ring: LonLat[], i: number) {
  const a = ring[i];
  const b = ring[(i + 1) % ring.length];
  const k = Math.cos((a[1] * Math.PI) / 180);
  let area = 0;
  for (let j = 0; j < ring.length; j++) {
    const p = ring[j];
    const q = ring[(j + 1) % ring.length];
    area += p[0] * q[1] - q[0] * p[1];
  }
  // outward normal: right of the edge for a CCW ring, left for CW
  const dx = (b[0] - a[0]) * k;
  const dy = b[1] - a[1];
  const [nx, ny] = area > 0 ? [dy, -dx] : [-dy, dx];
  const deg = (Math.atan2(ny, nx) * 180) / Math.PI;
  return SIDES[(Math.round(deg / 45) + 8) % 8];
}

/** The road's English name, or the side of the plot it runs along when the BMA data has no name. */
export function roadLabel(input: ResolvedInput, i: number) {
  return shortRoadName(input.info[i]?.name) ?? `${sideOf(input.plot as LonLat[], i)} road`;
}

/** Thick accent line along road edges and an invisible wide line on every edge for clicks. */
function useEdgeLayers(map: Drawing["map"], input: ResolvedInput | null, onEdge: (i: number) => void, enabled: boolean) {
  const palette = useScenePalette();
  const data = useMemo(() => edgeLines(input), [input]);

  useEffect(() => {
    if (!map) return;
    map.addSource(SITE_LAYER.source, { type: "geojson", data: { type: "FeatureCollection", features: [] } });
    map.addLayer({
      id: SITE_LAYER.road,
      type: "line",
      source: SITE_LAYER.source,
      filter: ["==", ["get", "road"], 1],
      layout: { "line-cap": "butt" },
      // road sides in the accent colour, so it is clear at a glance which sides face a road
      paint: { "line-width": 6, "line-opacity": 0.9 },
    });
    // the edge under the pointer, so it reads as clickable
    map.addLayer({
      id: SITE_LAYER.hover,
      type: "line",
      source: SITE_LAYER.source,
      filter: ["==", ["get", "i"], -1],
      layout: { "line-cap": "round" },
      paint: { "line-width": 8, "line-opacity": 0.35 },
    });
    map.addLayer({ id: SITE_LAYER.hit, type: "line", source: SITE_LAYER.source, paint: { "line-width": 18, "line-opacity": 0 } });
    return () => {
      try {
        for (const id of [SITE_LAYER.hit, SITE_LAYER.hover, SITE_LAYER.road]) if (map.getLayer(id)) map.removeLayer(id);
        if (map.getSource(SITE_LAYER.source)) map.removeSource(SITE_LAYER.source);
      } catch {
        // the map was removed first
      }
    };
  }, [map]);

  useEffect(() => {
    (map?.getSource(SITE_LAYER.source) as GeoJSONSource | undefined)?.setData(data);
  }, [map, data]);

  useEffect(() => {
    if (map?.getLayer(SITE_LAYER.road)) map.setPaintProperty(SITE_LAYER.road, "line-color", palette.accent);
    if (map?.getLayer(SITE_LAYER.hover)) map.setPaintProperty(SITE_LAYER.hover, "line-color", palette.ink);
  }, [map, palette]);

  useEffect(() => {
    if (!map || !enabled) return;
    const onClick = (e: MapLayerMouseEvent) => {
      const f = e.features?.[0];
      const i = f?.properties?.i;
      if (typeof i === "number") onEdge(i);
    };
    const hover = (i: number) => {
      if (map.getLayer(SITE_LAYER.hover)) map.setFilter(SITE_LAYER.hover, ["==", ["get", "i"], i]);
      map.getCanvas().style.cursor = i >= 0 ? "pointer" : "";
    };
    const onMove = (e: MapLayerMouseEvent) => {
      const i = e.features?.[0]?.properties?.i;
      hover(typeof i === "number" ? i : -1);
    };
    const onLeave = () => hover(-1);
    map.on("click", SITE_LAYER.hit, onClick);
    map.on("mousemove", SITE_LAYER.hit, onMove);
    map.on("mouseleave", SITE_LAYER.hit, onLeave);
    return () => {
      map.off("click", SITE_LAYER.hit, onClick);
      map.off("mousemove", SITE_LAYER.hit, onMove);
      map.off("mouseleave", SITE_LAYER.hit, onLeave);
      onLeave();
    };
  }, [map, enabled, onEdge]);
}

/** A width box that applies on Enter or when left, like the plot size fields. */
function WidthField({ id, value, onCommit }: { id: string; value: number; onCommit: (v: number) => void }) {
  const shown = String(Math.round(value * 100) / 100);
  return (
    <Input
      key={shown}
      id={id}
      inputMode="decimal"
      defaultValue={shown}
      aria-label="Road width in metres"
      className="site-width"
      onKeyDown={(e) => {
        if (e.key === "Enter") e.currentTarget.blur();
        if (e.key === "Escape") {
          e.currentTarget.value = shown;
          e.currentTarget.blur();
        }
      }}
      onBlur={(e) => {
        const v = Number(e.currentTarget.value.replace(",", "."));
        if (Number.isFinite(v) && v >= 2 && v <= 200 && e.currentTarget.value !== shown) onCommit(v);
        else e.currentTarget.value = shown;
      }}
    />
  );
}

/** What one edge faces, with the rules that road sets for the current class, and switches to change it. */
function EdgeDetails({ i, input, analysis }: { i: number; input: ResolvedInput; analysis: Analysis | null }) {
  const { setOverrides } = usePlot();
  const { heightClass } = useView();
  const edge = input.edges[i];
  const info = input.info[i];
  const isRoad = edge?.kind === "road";
  const name = isRoad ? info?.name : null;

  const env = analysis
    ? (analysis.envelopes.find((e) => e.class === heightClass) ?? analysis.envelopes.find((e) => e.class === defaultClass(analysis)))
    : null;
  const rule = analysis && env ? edgeRule(analysis, env, ccwOf(analysis, i)) : null;

  const set = (update: (o: (Edge | null)[]) => void) =>
    setOverrides((prev) => {
      const next = prev.length === input.edges.length ? [...prev] : input.edges.map(() => null);
      update(next);
      return next;
    });

  const setRoad = (on: boolean) =>
    set((o) => {
      if (!on) o[i] = { kind: "neighbour" };
      else if (info?.detected) o[i] = null;
      else o[i] = { kind: "road", road: USER_ROAD_ID + i, width: DEFAULT_ROAD_WIDTH };
    });
  // every edge on the same road shares its width
  const setWidth = (w: number) =>
    set((o) => {
      if (edge?.kind !== "road") return;
      input.edges.forEach((e, j) => {
        if (e.kind === "road" && e.road === edge.road) o[j] = { kind: "road", road: e.road, width: w };
      });
    });
  const reset = () => set((o) => void (o[i] = null));

  const title = isRoad ? roadLabel(input, i) : `${sideOf(input.plot as LonLat[], i)} side, neighbour`;
  const where =
    info?.source === "user" ? "Changed by you" : info?.source === "detected" ? "From BMA road data" : "No road in the BMA data";
  const thai = name && shortRoadName(name) !== name ? name : null;

  return (
    <>
      <PopoverHeader>
        <PopoverTitle>{title}</PopoverTitle>
        <PopoverDescription>
          {where}
          {thai && (
            <span className="site-popover-thai" lang="th">
              {thai}
            </span>
          )}
        </PopoverDescription>
      </PopoverHeader>
      <div className="site-row">
        <Label htmlFor={`site-road-${i}`}>Faces a public road</Label>
        <Switch id={`site-road-${i}`} checked={isRoad} onCheckedChange={setRoad} />
      </div>
      {edge?.kind === "road" && (
        <div className="site-row">
          <Label htmlFor={`site-width-${i}`}>Width</Label>
          <span className="site-value">
            {info?.estimated && <Badge variant="outline">Estimated</Badge>}
            <WidthField id={`site-width-${i}`} value={edge.width} onCommit={setWidth} />
            <span className="site-unit">m</span>
          </span>
        </div>
      )}
      {rule && env && (
        <dl className="site-rules">
          <div className="site-row">
            <dt>{isRoad ? "Front setback" : "Setback"}</dt>
            <dd>{fmtWidth(rule.setback)}</dd>
          </div>
          <div className="site-row">
            <dt>Height at the building line</dt>
            <dd>{fmtWidth(Math.round(rule.height * 100) / 100)}</dd>
          </div>
          <div className="site-row">
            <dt>For buildings</dt>
            <dd>{CLASS_LABEL[env.class]}</dd>
          </div>
          {rule.by?.kind === "road" && edge?.kind === "road" && rule.by.road !== edge.road && (
            <p className="site-note">Height set by the wider road</p>
          )}
        </dl>
      )}
      {info?.source === "user" && (
        <Button variant="outline" size="sm" className="w-full" onClick={reset}>
          Use map data
        </Button>
      )}
    </>
  );
}

/**
 * Roads and zone for the drawn plot: road edges drawn thick with a small name and width label,
 * a popover per edge (click the label, or the edge on the map), the zone chip under the plot and,
 * for corner plots, which side the entry is on.
 */
export function SiteOverlay({ d, inset = 0 }: { d: Drawing; inset?: number }) {
  const { map, ring, selected, angle } = d;
  const { result, input, site } = useLiveAnalysisContext();
  const { entry, setEntry } = usePlot();
  const [open, setOpen] = useState<number | null>(null);
  useMapTick(map);
  const drawing = d.mode === "draw";
  // the result belongs to the plot on screen only when the corner counts agree
  const live = input && ring && input.plot.length === ring.length && !drawing ? input : null;
  useEdgeLayers(map, live, setOpen, !!live);
  const analysis = result?.ok ? result : null;

  if (!map || !live || !ring) return null;

  const pts = live.plot.map((p) => map.project(p as LonLat));
  const n = pts.length;
  const cx = pts.reduce((a, p) => a + p.x, 0) / n;
  const cy = pts.reduce((a, p) => a + p.y, 0) / n;
  const size = map.getContainer().getBoundingClientRect();

  // one anchor per edge: the label for a road, an unseen button for a neighbour side (still reachable by keyboard)
  const anchors = live.edges.map((e, i) => {
    const a = pts[i];
    const b = pts[(i + 1) % n];
    // a quarter of the way along its edge, clear of the frame's size badge mid side; the same spot
    // for a road label and a neighbour anchor, so the popover stays put when an edge is switched
    const t = 0.25;
    const mx = a.x + (b.x - a.x) * t;
    const my = a.y + (b.y - a.y) * t;
    let nx = -(b.y - a.y);
    let ny = b.x - a.x;
    const l = Math.hypot(nx, ny) || 1;
    nx /= l;
    ny /= l;
    if (nx * ((a.x + b.x) / 2 - cx) + ny * ((a.y + b.y) / 2 - cy) < 0) {
      nx = -nx;
      ny = -ny;
    }
    // past the frame and its side handles
    const off = 44;
    return { i, e, x: mx + nx * off, y: my + ny * off };
  });

  // zone chip and entry choice: under the plot, below the action bar when that shows
  const actions = selected && d.mode === "edit";
  const box = boxOf(ring, angle);
  const frameLow = Math.max(...[-1, 1].flatMap((i) => [-1, 1].map((j) => map.project(fromUV(box, [(i * box.w) / 2, (j * box.h) / 2])).y)));
  const lowest = actions ? frameLow + 96 : Math.max(...pts.map((p) => p.y)) + 24;
  const half = Math.min(180, size.width / 2);
  const barLeft = Math.min(Math.max(cx, half), size.width - half);

  const zone = zoneCodeEn(site?.ok && site.site.zone && live.zone_detected ? site.site.zone.subzone : live.zone.code);
  // one choice per road: its longest edge
  const roadChoices = new Map<number, { edge: number; len: number; name: string }>();
  live.edges.forEach((e, i) => {
    if (e.kind !== "road") return;
    const a = pts[i];
    const b = pts[(i + 1) % n];
    const len = Math.hypot(b.x - a.x, b.y - a.y);
    const cur = roadChoices.get(e.road);
    const name = `${roadLabel(live, i)} ${fmtWidth(e.width)}`;
    if (!cur || len > cur.len) roadChoices.set(e.road, { edge: i, len, name });
  });
  const showEntry = live.needs_entry_choice && roadChoices.size >= 2;
  let barTop = Math.min(lowest, size.height - 132);
  let above = false;
  if (inset > 0) {
    // phones: under the action bar (placed like in PlotActions) while it fits above the bottom sheet,
    // otherwise just above that bar
    const sheetTop = size.height - inset;
    const actionsTop = actions ? Math.max(Math.min(frameLow, sheetTop - 96), 8) : 0;
    const want = actions ? actionsTop + 100 : lowest;
    const fits = want + (showEntry ? 76 : 28) <= sheetTop;
    above = !fits && actions;
    barTop = fits ? want : actions ? actionsTop + 40 : sheetTop - (showEntry ? 76 : 28);
  }
  // a road label along the near edge lands where the chip goes: step the chip down below any label
  // it would cover (sizes estimated from the text; labels are centred on their point)
  if (!above) {
    const chipW = (zone.length + 8 + String(live.zone.far).length) * 8 + 24;
    const barHalf = (showEntry ? Math.max(chipW, 320) : chipW) / 2;
    const barH = showEntry ? 76 : 28;
    const labels = anchors
      .filter((x) => x.e.kind === "road")
      .map((x) => ({ x: x.x, y: x.y, half: Math.min(224, (roadLabel(live, x.i).length + 9) * 7 + 20) / 2 }))
      .sort((p, q) => p.y - q.y);
    for (const l of labels) {
      const across = Math.abs(l.x - barLeft) < l.half + barHalf + 6;
      const down = l.y + 12 + 6 > barTop && l.y - 12 - 6 < barTop + barH;
      if (across && down) barTop = l.y + 12 + 8;
    }
    barTop = Math.min(barTop, size.height - barH - 40);
  }
  const entryEdge = live.entry_edge;
  const entryRoad = entryEdge !== null ? live.edges[entryEdge] : null;
  const entryValue = entryRoad?.kind === "road" ? String(roadChoices.get(entryRoad.road)?.edge ?? entryEdge) : null;

  return (
    <div className="site-overlay">
      {anchors.map(({ i, e, x, y }) => (
        <Popover key={i} open={open === i && i < live.edges.length} onOpenChange={(o) => setOpen(o ? i : null)}>
          <PopoverTrigger
            render={
              e.kind === "road" ? (
                <Button variant="outline" size="xs" className="site-road-label" />
              ) : (
                <button type="button" className="site-edge-anchor" />
              )
            }
            style={{ left: x, top: y }}
            aria-label={e.kind === "road" ? `Road along edge ${i + 1}` : `Edge ${i + 1}, neighbour side`}
            data-edge={i}
          >
            {e.kind === "road" && (
              <>
                {roadLabel(live, i)} · {fmtWidth(e.width)}
              </>
            )}
          </PopoverTrigger>
          <PopoverContent side="top" sideOffset={8} className="site-popover">
            <EdgeDetails i={i} input={live} analysis={analysis} />
          </PopoverContent>
        </Popover>
      ))}

      <div className="site-bar" data-above={above || undefined} style={{ left: barLeft, top: barTop }}>
        <Badge variant="secondary" className="mono">
          {zone} · FAR {live.zone.far}
        </Badge>
        {showEntry && (
          <div className="site-entry" role="group" aria-label="Entry side">
            <span className="site-note">Entry on</span>
            <ToggleGroup
              size="sm"
              variant="outline"
              value={entryValue ? [entryValue] : []}
              onValueChange={(v: string[]) => {
                if (v[0] !== undefined) setEntry(Number(v[0]));
              }}
            >
              {[...roadChoices.values()].map((c) => (
                <ToggleGroupItem key={c.edge} value={String(c.edge)}>
                  {c.name}
                </ToggleGroupItem>
              ))}
            </ToggleGroup>
            {entry === null && <span className="site-note">Widest road by default</span>}
          </div>
        )}
      </div>
    </div>
  );
}
