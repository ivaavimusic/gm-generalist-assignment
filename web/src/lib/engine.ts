// Typed bridge to the Rust engine running in a Web Worker (public/engine/worker.js).
// Coordinates in results are local metres (x east, y north, z up) around `frame`.

export type LonLat = [number, number];
export type Pt = [number, number];
export type Multi = Pt[][][];

/** `frontage`: metres of the edge that actually run along the road (one stretch); left out = the whole edge */
export type Edge = { kind: "neighbour" } | { kind: "road"; road: number; width: number; frontage?: number };
export type Zone = { code: string; far: number; osr: number };
export type HeightClass = "low" | "mid" | "high";
/** A rule that shapes the allowed space and can be switched off to see what it takes away (exploring only). */
export type EnvelopeRule = "road_setback" | "neighbour_setback" | "corner_cut" | "road_plane" | "height_cap";
/** What the building is for. Left out means condo. */
export type BuildingType = "condo" | "office";

export type SiteInput = { plot: LonLat[]; edges: Edge[]; zone: Zone; bounds?: LonLat[]; building_type?: BuildingType };

/** What the zone allows for the building type on this plot (City plan 2556). */
export type UseLimit = {
  building_type: BuildingType;
  /** false when the zone's rule for this type is not in the tool (designs then do not fit) */
  modelled: boolean;
  /** floor area allowed without the road or station condition, null for no limit */
  free_up_to: number | null;
  /** floor area allowed once the condition is met, null for no limit */
  gated_up_to: number | null;
  /** road right of way (and plot side along it) that meets the condition, m */
  road: number;
  /** the plot meets the condition (road, or a station within 500 m) */
  open: boolean;
  /** most floor area this type may have here, null for no limit */
  max_gfa: number | null;
  source: string;
};

export type PlotError =
  | { code: "too_few_corners"; n?: number; message?: string }
  | { code: "too_many_corners"; n: number; max: number }
  | { code: "not_finite" }
  | { code: "short_edge"; edge: number; length: number }
  | { code: "self_intersecting"; a: number; b: number }
  | { code: "too_small"; area: number; min: number }
  | { code: "outside_area" }
  | { code: "edge_count_mismatch"; corners: number; edges: number }
  | { code: "bad_input" | "internal"; message: string };

export type Warning = { code: "no_road_edge" } | { code: "high_rise_not_allowed" } | { code: "empty_envelope"; class: HeightClass };

export type Limit = {
  c0: number;
  g: Pt;
  floor: number | null;
  /** the limit applies only where n . p > c (narrow road beyond 60 m from the wider road) */
  beyond: { n: Pt; c: number } | null;
  /** `no_limit`: every height rule switched off (exploring); the space is drawn cut off here */
  source: { kind: "road"; road: number; width: number } | { kind: "class_cap" } | { kind: "no_limit" };
};

export type Mesh = { positions: number[]; indices: number[]; top_indices: number };

export type EnvelopeResult = {
  class: HeightClass;
  max_height: number;
  footprint_area: number;
  max_gfa: number;
  /** true when the building must stay under max_gfa, not reach it */
  max_gfa_exclusive: boolean;
  min_open_space: number;
  max_footprint: number;
  min_permeable: number;
  setbacks: number[];
  footprint: Multi;
  limits: Limit[];
  mesh: Mesh;
};

export type Analysis = {
  ok: true;
  frame: { lon0: number; lat0: number; kx: number; ky: number };
  plot: { ring: Pt[]; edge_src: number[]; area: number };
  edges: Edge[];
  zone: Zone;
  building_type: BuildingType;
  use_limit: UseLimit;
  highrise: { allowed: boolean; road: number | null; frontage: number; width: number; allows_over_30000: boolean };
  warnings: Warning[];
  envelopes: EnvelopeResult[];
};

export type EngineResult = Analysis | { ok: false; error: PlotError };

// ---------- designs (designs_json) ----------

export type DesignInput = SiteInput & {
  /** input edge index the entry is on (corner plots); default the widest road */
  entry_edge?: number;
  /** within 500 m of a mass-transit station (opens the ย.5 to ย.7 size gate) */
  near_station?: boolean;
};

export type Strategy = "full_block" | "slender_tower" | "podium_tower";
export type FloorUse = "lobby" | "parking" | "residential" | "office";

export type Floor = {
  z0: number;
  z1: number;
  use: FloorUse;
  /** m², rounded to 0.01; gfa is the sum of these */
  area: number;
  /** floor plate in local metres, rounded to the millimetre */
  outline: Multi;
};

export type Check = {
  /** rule id from research/02 (FAR, OSR, PERM, ENV, Z-GATE and Z-USE are ours) */
  id: string;
  label: string;
  value: number;
  limit: number;
  bound: "at_most" | "under" | "at_least";
  unit: string;
  pass: boolean;
  source: string;
  /** plot edge (CCW, as in Analysis.edges) for setback checks */
  edge?: number;
};

export type Design = {
  status: "fit";
  strategy: Strategy;
  building_type: BuildingType;
  /** class whose rules the finished design falls under */
  class: HeightClass;
  /** class whose allowed space it was generated in */
  generated_in: HeightClass;
  /** CCW edge the front faces */
  entry_edge: number;
  floors: Floor[];
  height: number;
  gfa: number;
  far: number;
  gfa_cap: number;
  gfa_cap_exclusive: boolean;
  ground_footprint: number;
  open_space: number;
  open_space_share: number;
  min_open_space: number;
  permeable_needed: number;
  /** estimates from stated assumptions (net to gross 75%, average unit 35 m²); an office has no units */
  estimates: {
    units: number;
    residential_area: number;
    office_area: number;
    parking: number;
    /** the use's own rule: condo units of 60 m² or more, office 1 per 60 m² */
    parking_by_use: number;
    parking_by_units: number;
    parking_by_area: number;
    parking_capacity: number;
  };
  large_building: boolean;
  extra_large: boolean;
  eia_required: boolean;
  /** the EIA threshold is a stated assumption (offices) */
  eia_estimated: boolean;
  use_limit: UseLimit;
  stopped_by: "floor_area_cap" | "height_limit" | "class_height" | "floor_limit";
  checks: Check[];
  passed: number;
  failed: number;
  /** extruded floor slabs; the first top_indices indices are roofs */
  mesh: Mesh;
};

export type UnfitDesign = {
  status: "unfit";
  strategy: Strategy;
  reason: {
    code: "no_buildable_area" | "plate_too_small" | "no_rectangle" | "height_limit" | "no_room_for_tower" | "tower_too_small" | "use_not_modelled";
    message: string;
  };
};

export type DesignResult = Design | UnfitDesign;

export type DesignsResult =
  | { ok: true; frame: Analysis["frame"]; entry_edge: number; designs: DesignResult[] }
  | { ok: false; error: PlotError };

type Pending = { resolve: (r: { result: unknown; ms: number }) => void; reject: (e: unknown) => void };

let worker: Worker | null = null;
let nextId = 1;
const pending = new Map<number, Pending>();
let readyPromise: Promise<string> | null = null;

/** Fail every waiting call and drop the worker, so the next call starts a fresh one. */
function failAll(reason: unknown) {
  for (const p of pending.values()) p.reject(reason);
  pending.clear();
  worker?.terminate();
  worker = null;
  readyPromise = null;
}

function getWorker(): Worker {
  if (worker) return worker;
  const w = new Worker("/engine/worker.js", { type: "module" });
  worker = w;
  readyPromise = new Promise((resolve, reject) => {
    w.addEventListener("message", (e) => {
      if (e.data?.type === "ready") resolve(e.data.version as string);
      if (e.data?.type === "init_error") {
        const err = new Error(`engine failed to load ${e.data.message}`);
        reject(err);
        failAll(err);
      }
    });
    w.addEventListener("error", (e) => {
      const err = new Error(`engine worker error ${e.message ?? ""}`);
      reject(err);
      failAll(err);
    });
  });
  // a rejected ready promise must not surface as an unhandled rejection
  readyPromise.catch(() => {});
  w.addEventListener("message", (e) => {
    const { id, result, ms } = e.data ?? {};
    if (typeof id !== "number") return;
    const p = pending.get(id);
    if (!p) return;
    pending.delete(id);
    p.resolve({ result, ms });
  });
  return w;
}

/** Resolves with the engine version once the wasm has loaded. */
export function engineReady(): Promise<string> {
  getWorker();
  return readyPromise!;
}

function call<T>(op: "analyse" | "designs" | "live" | "site", input: unknown): Promise<{ result: T; ms: number }> {
  const w = getWorker();
  const id = nextId++;
  return new Promise((resolve, reject) => {
    pending.set(id, { resolve: (r) => resolve(r as { result: T; ms: number }), reject });
    w.postMessage({ id, input, op });
  });
}

/** Run one analysis. */
export function analyse(input: SiteInput): Promise<{ result: EngineResult; ms: number }> {
  return call<EngineResult>("analyse", input);
}

/** Generate the three designs with checklists. Tens of ms: call when a drag ends. */
export function designs(input: DesignInput): Promise<{ result: DesignsResult; ms: number }> {
  return call<DesignsResult>("designs", input);
}

/**
 * Latest-wins runner for pointer moves: while one call is in flight, only the newest input is
 * kept, so the engine never falls behind the pointer.
 */
export function createLiveAnalyser(
  onResult: (r: { result: EngineResult; ms: number }) => void,
  onError?: (e: unknown) => void,
) {
  let busy = false;
  let queued: SiteInput | null = null;
  const run = async (input: SiteInput) => {
    busy = true;
    try {
      const r = await analyse(input);
      // Always show it, even if a newer input is waiting: calls run one at a time, so results
      // arrive in order and this one is newer than what is on screen. Skipping it froze the
      // view during a continuous drag or rotate until the pointer stopped.
      onResult(r);
    } catch (e) {
      onError?.(e);
    } finally {
      busy = false;
      if (queued) {
        const next = queued;
        queued = null;
        void run(next);
      }
    }
  };
  return (input: SiteInput) => {
    if (busy) queued = input;
    else void run(input);
  };
}

// ---------- site lookup (BMA roads and zones) and the live call ----------

export type WidthSource = "official" | "surface" | "lanes" | "default";

/** A BMA road found along one plot edge. */
export type RoadMatch = {
  /** road id (records of one road share it) */
  road: number;
  /** BMA record id */
  feature: number;
  name: string | null;
  /** right of way in metres */
  width: number;
  width_source: WidthSource;
  estimated: boolean;
  centreline_offset: number;
  coverage: number;
  angle_deg: number;
  confidence: number;
};

export type RoadSummary = { road: number; name: string | null; width: number; estimated: boolean; edges: number[]; frontage: number };
export type ZoneInfo = { code: string; subzone: string; far: number; osr: number; colour: string | null };

export type SiteWarning =
  | { code: "no_road_edge" }
  | { code: "estimated_road_width"; road: number }
  | { code: "low_confidence_road"; edge: number; confidence: number }
  | { code: "plot_overlaps_road"; edge: number; road: number }
  | { code: "outside_zone_data" }
  | { code: "partly_outside_zone_data"; share_outside: number }
  | { code: "crosses_zone_boundary"; zones: string[]; used: string }
  | { code: "near_zone_boundary"; zone: string; distance: number }
  | { code: "zone_source_conflict"; subzone: string; layer_far: number; layer_osr: number; regulation_far: number; regulation_osr: number };

/** What the BMA data says about a plot. Edges are in the order given (not CCW). */
export type Site = {
  frame: Analysis["frame"];
  plot: Pt[];
  area: number;
  edges: { index: number; length: number; road: RoadMatch | null }[];
  /** widest first */
  roads: RoadSummary[];
  needs_entry_choice: boolean;
  zone: ZoneInfo | null;
  zones: { zone: ZoneInfo; share: number }[];
  warnings: SiteWarning[];
};

export type SiteResult = { ok: true; site: Site } | { ok: false; error: { code: string } };

export type EdgeInfo = {
  /** detected from the BMA roads, set by the user, or nothing found (neighbour) */
  source: "detected" | "user" | "default";
  /** the BMA road along this edge, even when the user overrode it */
  detected: RoadMatch | null;
  name: string | null;
  /** the width in use is a guess */
  estimated: boolean;
};

/** What the analysis ran with, in input order. Pass it to `designs()` as is. */
export type ResolvedInput = SiteInput & {
  /** input edge the entry is on: the user's pick if it is a road, otherwise the widest road */
  entry_edge: number | null;
  info: EdgeInfo[];
  zone_detected: boolean;
  needs_entry_choice: boolean;
  building_type: BuildingType;
};

export type LiveInput = {
  plot: LonLat[];
  /** one per edge, null to use the BMA data */
  overrides: (Edge | null)[];
  /** zone set by hand, null to use the BMA data */
  zone: Zone | null;
  /** used when the plot is outside the zone data */
  fallback_zone: Zone;
  /** input edge the user picked as the entry */
  entry: number | null;
  bounds?: LonLat[];
  /** rules left out of the allowed space, for exploring only (default none); `input` in the reply never carries it, so designs follow every rule */
  disabled_rules?: EnvelopeRule[];
  /** what the building is for (default condo) */
  building_type?: BuildingType;
};

export type LiveResult =
  | { ok: true; site: SiteResult; input: ResolvedInput; analysis: EngineResult }
  | { ok: false; error: PlotError };

/** Road ids at or above this were marked by hand (not BMA roads). */
export const USER_ROAD_ID = 900_000;
/** Width given to an edge marked as a road by hand. */
export const DEFAULT_ROAD_WIDTH = 6;

/** Find the roads and zone, merge the user's choices and run the analysis, in one worker call. */
export function live(input: LiveInput): Promise<{ result: LiveResult; ms: number }> {
  return call<LiveResult>("live", input);
}

/** The site lookup alone; `repeat` runs it that many times and `ms` is the time per run. */
export function siteLookup(plot: LonLat[], repeat = 1): Promise<{ result: SiteResult; ms: number }> {
  return call<SiteResult>("site", { plot, repeat });
}

/** Latest-wins runner for `live`, like `createLiveAnalyser`. */
export function createLiveSite(
  onResult: (r: { result: LiveResult; ms: number }, input: LiveInput) => void,
  onError?: (e: unknown, input: LiveInput) => void,
) {
  let busy = false;
  let queued: LiveInput | null = null;
  const run = async (input: LiveInput) => {
    busy = true;
    try {
      onResult(await live(input), input);
    } catch (e) {
      onError?.(e, input);
    } finally {
      busy = false;
      if (queued) {
        const next = queued;
        queued = null;
        void run(next);
      }
    }
  };
  return (input: LiveInput) => {
    if (busy) queued = input;
    else void run(input);
  };
}

/** Local metres to [lon, lat]. */
export function toLonLat(frame: Analysis["frame"], p: Pt): LonLat {
  return [frame.lon0 + p[0] / frame.kx, frame.lat0 + p[1] / frame.ky];
}
