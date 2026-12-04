import type { Analysis, EnvelopeResult, HeightClass } from "@/lib/engine";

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

/** The class to show when the user has not picked one: the largest the plot allows. */
export function defaultClass(a: Analysis): HeightClass {
  const order: HeightClass[] = ["high", "mid", "low"];
  return order.find((c) => a.envelopes.some((e) => e.class === c && e.footprint_area > 0)) ?? "low";
}

/** Rows for the rules panel, in plain words, each with its source. */
export function ruleRows(a: Analysis, e: EnvelopeResult): RuleRow[] {
  const roadIdx = a.edges.map((x, i) => (x.kind === "road" ? i : -1)).filter((i) => i >= 0);
  const otherIdx = a.edges.map((x, i) => (x.kind === "road" ? -1 : i)).filter((i) => i >= 0);
  const roadSetback = range(roadIdx.map((i) => e.setbacks[i]));
  const otherSetback = range(otherIdx.map((i) => e.setbacks[i]));
  const roads = a.edges.filter((x): x is Extract<typeof x, { kind: "road" }> => x.kind === "road");
  const widest = roads.length ? Math.max(...roads.map((r) => r.width)) : null;
  const rows: RuleRow[] = [
    {
      label: "Zone",
      value: `${a.zone.code}, FAR ${a.zone.far}`,
      note: `Open space at least ${(a.zone.osr * 100).toLocaleString()}% of floor area`,
      source: "City plan 2556",
    },
    {
      label: "Floor area",
      value: `${e.max_gfa_exclusive ? "under" : "up to"} ${m2(e.max_gfa)}`,
      note: e.max_gfa_exclusive
        ? "At 10,000 m² the building becomes extra large and needs the high-rise rules"
        : `FAR ${e.max_gfa / a.plot.area < a.zone.far - 1e-6 ? (e.max_gfa / a.plot.area).toFixed(2) : a.zone.far} times the ${m2(a.plot.area)} plot`,
      source: e.max_gfa_exclusive ? "Reg 33" : "City plan 2556",
    },
    {
      label: "Height",
      value: `up to ${m(e.max_height, 2)}`,
      note: widest
        ? `At most twice the distance to the far side of the road${e.class === "high" ? "" : `, and ${CLASS_LABEL[e.class].toLowerCase()} for this size`}`
        : "No road marked, so only the size limit applies",
      source: widest ? "Reg 55 cl.44" : "Reg 33 cl.1",
    },
  ];
  if (roadSetback) {
    rows.push({ label: "From the road", value: roadSetback, note: "Building line back from the road edge", source: e.class === "high" ? "Reg 33 cl.4" : "Reg 55 cl.41" });
  }
  if (otherSetback) {
    rows.push({ label: "From neighbours", value: otherSetback, note: "Walls with windows or balconies", source: e.class === "high" ? "Reg 33 cl.4" : "Reg 55 cl.50" });
  }
  rows.push(
    {
      label: "Open space",
      value: `at least ${m2(e.min_open_space)}`,
      note: `At full floor area, so the ground footprint is at most ${m2(e.max_footprint)}`,
      source: "City plan 2556, BMA 2544",
    },
    { label: "Permeable ground", value: `at least ${m2(e.min_permeable)}`, note: "Half the open space, for planting", source: "City plan 2556" },
  );
  if (e.class === "high" || !a.highrise.allowed) {
    rows.push({
      label: "High-rise access",
      value: a.highrise.allowed ? "met" : "not met",
      note: a.highrise.allowed
        ? `${m(a.highrise.frontage)} of frontage on a ${m(a.highrise.width)} road`
        : "Needs 12 m of frontage on a public road at least 10 m wide",
      source: "Reg 33 cl.2",
    });
  }
  return rows;
}
