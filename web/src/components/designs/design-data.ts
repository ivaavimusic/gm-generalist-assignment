import type { BuildingType, Check, Design, Mesh, Pt, Strategy } from "@/lib/engine";

export const BUILDING_TYPES: BuildingType[] = ["condo", "office"];
export const TYPE_NAME: Record<BuildingType, string> = { condo: "Condo", office: "Office" };

export const STRATEGIES: Strategy[] = ["full_block", "slender_tower", "podium_tower"];

export const STRATEGY_NAME: Record<Strategy, string> = {
  full_block: "Full block",
  slender_tower: "Slender tower",
  podium_tower: "Podium and tower",
};

export const STRATEGY_LETTER: Record<Strategy, string> = { full_block: "A", slender_tower: "B", podium_tower: "C" };

const num = (v: number, d = 0) => v.toLocaleString("en-US", { minimumFractionDigits: d, maximumFractionDigits: d });
export const m = (v: number) => `${num(v, 1)} m`;
export const m2 = (v: number) => `${num(Math.round(v))} m²`;
export const far = (v: number) => num(v, 2);
export const floorsText = (n: number) => `${n} ${n === 1 ? "floor" : "floors"}`;

export const checksText = (d: Design) => `${d.passed} of ${d.passed + d.failed} checks`;

/** One number with its unit, at the precision people read it in. */
function value(raw: number, unit: string) {
  const v = Math.abs(raw) < 0.005 ? 0 : raw; // no "-0"
  if (unit === "") return num(v, 2);
  if (unit === "m²") return `${num(Math.round(v))} m²`;
  if (unit === "%") return `${num(v, 0)}%`;
  return `${v.toLocaleString("en-US", { maximumFractionDigits: 2 })} ${unit}`;
}

const BOUND: Record<Check["bound"], string> = { at_most: "at most", under: "under", at_least: "at least" };

/** "8,400 m²" and "at most 8,400 m²" for a check. */
export function checkValues(c: Check) {
  return { value: value(c.value, c.unit), limit: `${BOUND[c.bound]} ${value(c.limit, c.unit)}` };
}

/** Failing checks first, otherwise in the engine's order. */
export const sortedChecks = (d: Design) => [...d.checks.filter((c) => !c.pass), ...d.checks.filter((c) => c.pass)];

/** The zone's office rule is what caps this design's floor area. */
export const officeCapped = (d: Design) => d.building_type === "office" && d.use_limit.max_gfa !== null && Math.abs(d.gfa_cap - d.use_limit.max_gfa) < 0.01;

export type DesignRow = { label: string; value: string; note?: string; estimated?: boolean };

/** Rows of numbers for the selected design. A condo shows its units; an office has none. */
export function designRows(d: Design, zoneFar: number): DesignRow[] {
  const office = d.building_type === "office";
  const parkingFloors = d.floors.filter((f) => f.use === "parking").length;
  const floorsNote = [parkingFloors ? `${parkingFloors} of them parking` : null, office ? "4 m floor to floor" : null].filter(Boolean).join(", ");
  const zoneCap = officeCapped(d);
  const rows: DesignRow[] = [
    { label: "Floors", value: `${d.floors.length}`, note: floorsNote || undefined, estimated: office || undefined },
    { label: "Height", value: m(d.height) },
    {
      label: "Floor area",
      value: m2(d.gfa),
      note: zoneCap ? `Up to ${m2(d.gfa_cap)} for an office in this zone` : `${d.gfa_cap_exclusive ? "Under" : "Up to"} ${m2(d.gfa_cap)} allowed`,
    },
    { label: "FAR used", value: far(d.far), note: `Zone allows ${num(zoneFar, 2)}` },
    { label: "Open space", value: m2(d.open_space), note: `${num(d.open_space_share * 100, 0)}% of the plot, ${m2(d.min_open_space)} needed` },
  ];
  if (!office) rows.push({ label: "Units", value: `about ${num(d.estimates.units)}`, note: "Estimate, 35 m² average unit" });
  rows.push({ label: "Parking", value: `about ${num(d.estimates.parking)}`, note: office ? "Estimate, 1 car per 60 m²" : "Estimate, cars" });
  rows.push({
    label: "Environment report",
    value: d.eia_required ? "needed" : "not needed",
    note: office ? "Assumed at 10,000 m²" : "At 80 units or 4,000 m²",
    estimated: d.eia_estimated || undefined,
  });
  return rows;
}

const BAND = 0.02; // m, height of the band each floor line is drawn from
const OUT = 0.02; // m, off the wall so the line never sinks into it

function ringArea(r: Pt[]) {
  let a = 0;
  for (let i = 0, j = r.length - 1; i < r.length; j = i++) a += r[j][0] * r[i][1] - r[i][0] * r[j][1];
  return a / 2;
}

/**
 * A line at every floor the engine merged into one prism: a 2 cm band around each floor's
 * outline, 2 cm off the wall. Drawn with no fill, only its edges show, so the floors read on the
 * solid massing without touching the engine's mesh.
 */
export function floorLines(d: Design): Mesh {
  const positions: number[] = [];
  const indices: number[] = [];
  for (const f of d.floors) {
    if (f.z0 <= 1e-6) continue; // the ground line is the plot outline
    for (const poly of f.outline) {
      poly.forEach((ring, k) => {
        if (ring.length < 3) return;
        // right-hand normal must point away from the floor: outer ring CCW, holes CW
        const flip = k === 0 ? ringArea(ring) < 0 : ringArea(ring) > 0;
        for (let i = 0; i < ring.length; i++) {
          const a = ring[i];
          const b = ring[(i + 1) % ring.length];
          const dx = b[0] - a[0];
          const dy = b[1] - a[1];
          const len = Math.hypot(dx, dy);
          if (len < 1e-3) continue;
          const s = (flip ? -OUT : OUT) / len;
          const nx = dy * s;
          const ny = -dx * s;
          const v = positions.length / 3;
          positions.push(a[0] + nx, a[1] + ny, f.z0, b[0] + nx, b[1] + ny, f.z0, b[0] + nx, b[1] + ny, f.z0 + BAND, a[0] + nx, a[1] + ny, f.z0 + BAND);
          indices.push(v, v + 1, v + 2, v, v + 2, v + 3);
        }
      });
    }
  }
  return { positions, indices, top_indices: 0 };
}
