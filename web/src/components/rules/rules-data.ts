import type { Analysis, EnvelopeResult, HeightClass, ResolvedInput, SiteResult, UseLimit } from "@/lib/engine";
import { fmtWidth, governingRoad, roadEstimated, roadName, shortRoadName } from "@/components/site/site-data";
import { zoneCodeEn } from "@/lib/road-names";

export const CLASS_LABEL: Record<HeightClass, string> = { low: "Up to 9 m", mid: "Under 23 m", high: "High-rise" };

export type RuleRow = { label: string; value: string; note?: string; source: string; estimated?: boolean };

const m = (v: number, d = 1) => `${v.toLocaleString(undefined, { maximumFractionDigits: d })} m`;
const m2 = (v: number) => `${Math.round(v).toLocaleString()} m²`;
const range = (vs: number[]) => {
  if (!vs.length) return null;
  const lo = Math.min(...vs);
  const hi = Math.max(...vs);
  return Math.abs(hi - lo) < 0.005 ? m(lo, 2) : `${m(lo, 2)} to ${m(hi, 2)}`;
};

/** What the zone allows an office on this plot, as a rules row. */
function officeRow(u: UseLimit): RuleRow {
  const source = u.source.replace("Comprehensive Plan", "City plan");
  if (!u.modelled) return { label: "Office use", value: "not in the tool", note: "Office rules for this zone are not modelled yet", source };
  const free = u.free_up_to;
  const gated = u.gated_up_to;
  const road = `a ${m(u.road, 0)} road or a station`;
  if (!u.open) {
    return {
      label: "Office use",
      value: free === null ? "any size" : `up to ${m2(free)}`,
      note: gated === null ? `Larger needs ${road}` : `Up to ${m2(gated)} with ${road}`,
      source,
    };
  }
  return {
    label: "Office use",
    value: gated === null ? "any size" : `up to ${m2(gated)}`,
    note: gated === null ? `Over ${m2(free ?? 0)} needs a ${m(u.road, 0)} road, met` : "Larger is not allowed in this zone",
    source,
  };
}

/** The class to show when the user has not picked one: the largest the plot allows. */
/** The size picked in Rules, if this plot has it (a size picked on an earlier plot may not exist on this one). */
export function activeSize(pick: HeightClass | null, a: Analysis | null | undefined): HeightClass | null {
  return pick && a?.envelopes.some((e) => e.class === pick) ? pick : null;
}

export function defaultClass(a: Analysis): HeightClass {
  const order: HeightClass[] = ["high", "mid", "low"];
  return order.find((c) => a.envelopes.some((e) => e.class === c && e.footprint_area > 0)) ?? "low";
}

/** Rows for the rules panel, in plain words, each with its source. `input` and `site` (from the live call) add road names, the sub-zone and estimate tags. */
export function ruleRows(a: Analysis, e: EnvelopeResult, input?: ResolvedInput | null, site?: SiteResult | null): RuleRow[] {
  const roadIdx = a.edges.map((x, i) => (x.kind === "road" ? i : -1)).filter((i) => i >= 0);
  const otherIdx = a.edges.map((x, i) => (x.kind === "road" ? -1 : i)).filter((i) => i >= 0);
  const roadSetback = range(roadIdx.map((i) => e.setbacks[i]));
  const otherSetback = range(otherIdx.map((i) => e.setbacks[i]));
  const roads = a.edges.filter((x): x is Extract<typeof x, { kind: "road" }> => x.kind === "road");
  const widest = roads.length ? Math.max(...roads.map((r) => r.width)) : null;
  // CCW edge k came from input edge edge_src[k]; the input carries the estimate flags
  const estimatedAt = (k: number) => !!input?.info[a.plot.edge_src[k]]?.estimated;
  const roadEst = roadIdx.some(estimatedAt);
  const gov = governingRoad(e);
  const govName = gov ? shortRoadName(roadName(input ?? null, gov.road)) : null;
  const heightNote = gov
    ? `Twice the distance across ${govName ?? "the road"}, ${fmtWidth(gov.width)} wide${roads.length > 1 && new Set(roads.map((r) => r.road)).size > 1 ? ", the wider road" : ""}`
    : widest
      ? "Size limit only for this class"
      : "Size limit only, no road marked";
  const subzone = site?.ok && site.site.zone && input?.zone_detected ? site.site.zone.subzone : null;
  const rows: RuleRow[] = [
    {
      label: "Zone",
      value: `${zoneCodeEn(subzone ?? a.zone.code)} · FAR ${a.zone.far}`,
      note: `Open space ${(a.zone.osr * 100).toLocaleString()}% of floor area`,
      source: input && !input.zone_detected ? "Not from the zone map" : "City plan 2556",
    },
    {
      label: "Floor area",
      value: `${e.max_gfa_exclusive ? "under" : "up to"} ${m2(e.max_gfa)}`,
      note: e.max_gfa_exclusive
        ? "10,000 m² and up counts as high-rise"
        : `${e.max_gfa / a.plot.area < a.zone.far - 1e-6 ? (e.max_gfa / a.plot.area).toFixed(2) : a.zone.far} times the plot area`,
      source: e.max_gfa_exclusive ? "Reg 33" : "City plan 2556",
    },
    {
      label: "Height",
      value: `up to ${m(e.max_height, 2)}`,
      note: heightNote,
      source: gov ? "Reg 55 cl.44" : "Reg 33 cl.1",
      estimated: !!gov && roadEstimated(input ?? null, gov.road),
    },
  ];
  if (a.building_type === "office") rows.push(officeRow(a.use_limit));
  if (roadSetback) {
    rows.push({ label: "From the road", value: roadSetback, note: "Back from the road edge", estimated: roadEst, source: e.class === "high" ? "Reg 33 cl.4" : "Reg 55 cl.41" });
  }
  if (otherSetback) {
    rows.push({ label: "From neighbours", value: otherSetback, note: "Walls with windows", source: e.class === "high" ? "Reg 33 cl.4" : "Reg 55 cl.50" });
  }
  rows.push(
    {
      label: "Open space",
      value: `at least ${m2(e.min_open_space)}`,
      note: `Footprint at most ${m2(e.max_footprint)}`,
      source: "City plan 2556, BMA 2544",
    },
    { label: "Permeable ground", value: `at least ${m2(e.min_permeable)}`, note: "Half the open space, planted", source: "City plan 2556" },
  );
  if (e.class === "high" || !a.highrise.allowed) {
    rows.push({
      label: "High-rise access",
      value: a.highrise.allowed ? "met" : "not met",
      note: a.highrise.allowed
        ? `${m(a.highrise.frontage)} on ${shortRoadName(a.highrise.road !== null ? roadName(input ?? null, a.highrise.road) : null) ?? "a road"}, ${m(a.highrise.width)} wide`
        : "Needs 12 m on a road 10 m wide",
      source: "Reg 33 cl.2",
      estimated: a.highrise.road !== null && roadEstimated(input ?? null, a.highrise.road),
    });
  }
  return rows;
}
