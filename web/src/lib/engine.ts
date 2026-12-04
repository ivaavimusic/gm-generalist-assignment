// Typed bridge to the Rust engine running in a Web Worker (public/engine/worker.js).
// Coordinates in results are local metres (x east, y north, z up) around `frame`.

export type LonLat = [number, number];
export type Pt = [number, number];
export type Multi = Pt[][][];

/** `frontage`: metres of the edge that actually run along the road (one stretch); left out = the whole edge */
export type Edge = { kind: "neighbour" } | { kind: "road"; road: number; width: number; frontage?: number };
export type Zone = { code: string; far: number; osr: number };
export type HeightClass = "low" | "mid" | "high";

export type SiteInput = { plot: LonLat[]; edges: Edge[]; zone: Zone; bounds?: LonLat[] };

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
  source: { kind: "road"; road: number; width: number } | { kind: "class_cap" };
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
export type FloorUse = "lobby" | "parking" | "residential";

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
  /** rule id from research/02 (FAR, OSR, PERM, ENV and Z-GATE are ours) */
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
  /** estimates from stated assumptions (net to gross 75%, average unit 35 m²) */
  estimates: {
    units: number;
    residential_area: number;
    parking: number;
    parking_by_units: number;
    parking_by_area: number;
    parking_capacity: number;
  };
  large_building: boolean;
  extra_large: boolean;
  eia_required: boolean;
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
    code: "no_buildable_area" | "plate_too_small" | "no_rectangle" | "height_limit" | "no_room_for_tower" | "tower_too_small";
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

function call<T>(op: "analyse" | "designs", input: SiteInput): Promise<{ result: T; ms: number }> {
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

/** Local metres to [lon, lat]. */
export function toLonLat(frame: Analysis["frame"], p: Pt): LonLat {
  return [frame.lon0 + p[0] / frame.kx, frame.lat0 + p[1] / frame.ky];
}
