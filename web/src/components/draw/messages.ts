import type { EngineResult, ResolvedInput, SiteResult, SiteWarning } from "@/lib/engine";
import { zoneCodeEn } from "@/lib/road-names";

export type Tone = "ok" | "warn" | "error";
export type Message = { tone: Tone; text: string };

/** Plain-language status for the current plot. No colons, no em dashes. */
export function plotMessage(result: EngineResult | null): Message | null {
  if (!result) return null;
  if (result.ok) {
    const empty = result.warnings.some((w) => w.code === "empty_envelope");
    if (result.envelopes.every((e) => e.footprint_area <= 0)) {
      return { tone: "warn", text: "Setbacks leave no buildable area on this plot" };
    }
    if (empty) return { tone: "warn", text: "Some building sizes do not fit after setbacks" };
    return { tone: "ok", text: `${Math.round(result.plot.area).toLocaleString()} m² plot` };
  }
  const e = result.error;
  switch (e.code) {
    case "too_few_corners":
      return { tone: "error", text: "A plot needs at least three corners" };
    case "too_many_corners":
      return { tone: "error", text: `Use at most ${e.max} corners` };
    case "self_intersecting":
      return { tone: "error", text: "The outline crosses itself" };
    case "too_small":
      return { tone: "error", text: `Plot is ${Math.round(e.area)} m², the minimum is ${e.min} m²` };
    case "short_edge":
      return { tone: "error", text: "Two corners are almost on top of each other" };
    case "outside_area":
      return { tone: "error", text: "Keep the plot inside Thonglor and Ekkamai" };
    default:
      return { tone: "error", text: "This plot could not be checked" };
  }
}

/** One site warning in plain words, or null when what the user set has made it moot. */
function siteWarning(w: SiteWarning, input: ResolvedInput): string | null {
  const roadEdges = input.edges.filter((e) => e.kind === "road").length;
  const detected = (edge: number) => input.info[edge]?.source === "detected";
  switch (w.code) {
    case "no_road_edge":
      return roadEdges ? null : "No road found along this plot, tap an edge to mark one";
    case "estimated_road_width":
      return input.info.some((i) => i.estimated) ? "Road width is estimated, tap the road to check it" : null;
    case "low_confidence_road":
      return detected(w.edge) ? "One road match is uncertain, tap the road to check it" : null;
    case "plot_overlaps_road":
      // a road through the plot matches no edge, so this shows whatever the edges say
      return "The plot covers part of a public road, move it off the road";
    case "outside_zone_data":
      return input.zone_detected ? null : `Outside the zone map, ${zoneCodeEn(input.zone.code)} rules used`;
    case "partly_outside_zone_data":
      return "Part of the plot is outside the zone map";
    case "crosses_zone_boundary":
      return `The plot crosses a zone boundary, the stricter ${w.used} rules apply`;
    case "near_zone_boundary":
      return `Near the ${w.zone} zone boundary, check the zone`;
    case "zone_source_conflict":
      return `The BMA sources disagree on ${zoneCodeEn(w.subzone)}, the map figures are used`;
  }
}

// most important first
const ORDER: SiteWarning["code"][] = [
  "plot_overlaps_road",
  "crosses_zone_boundary",
  "outside_zone_data",
  "no_road_edge",
  "partly_outside_zone_data",
  "zone_source_conflict",
  "near_zone_boundary",
  "estimated_road_width",
  "low_confidence_road",
];

/** Site warnings in plain words, most important first, one per kind. */
export function siteMessages(site: SiteResult | null, input: ResolvedInput | null): string[] {
  if (!site?.ok || !input) return [];
  const ws = [...site.site.warnings].sort((a, b) => ORDER.indexOf(a.code) - ORDER.indexOf(b.code));
  const out: string[] = [];
  for (const w of ws) {
    const t = siteWarning(w, input);
    if (t && !out.includes(t)) out.push(t);
  }
  return out;
}

/** The status line: the plot message, then the most important site warning, joined by a middle dot. */
export function statusMessage(result: EngineResult | null, site: SiteResult | null, input: ResolvedInput | null): Message | null {
  const base = plotMessage(result);
  if (!base || base.tone === "error") return base;
  const [first] = siteMessages(site, input);
  if (!first) return base;
  const onRoad = site?.ok && site.site.warnings.some((w) => w.code === "plot_overlaps_road");
  return { tone: onRoad ? "error" : "warn", text: `${base.text} · ${first}` };
}
