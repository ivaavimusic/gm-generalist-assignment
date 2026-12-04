/** Local frame from the engine: metres = (lon - lon0) * kx east, (lat - lat0) * ky north. */
export type Frame = { lon0: number; lat0: number; kx: number; ky: number };

/**
 * Any engine-style mesh. `positions` are x east, y north, z up in metres around a `Frame`;
 * `indices` are triangles; the first `top_indices` indices are the roof (use 0 when there is
 * no roof part).
 */
export type MeshData = {
  positions: ArrayLike<number>;
  indices: ArrayLike<number>;
  top_indices: number;
};

/**
 * Part of a mesh drawn in the accent colour. `steps` are the walls standing on a lower roof
 * (where the height limit steps down); `triangles` are triangle numbers (index / 3).
 */
export type Highlight = "roof" | "walls" | "steps" | { triangles: number[] };

/** "volume": translucent fill with crisp edges (the allowed space). "solid": opaque, for designs. */
export type Look = "volume" | "solid";

export type MeshStyle = {
  look: Look;
  color: string;
  accent: string;
  edgeColor: string;
  roofOpacity: number;
  wallOpacity: number;
  highlightOpacity: number;
  edgeOpacity: number;
  /** 0 = flat colour, 1 = full light and shade */
  contrast: number;
  /** draw order among scene meshes, higher draws later */
  order: number;
};
