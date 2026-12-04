"use client";

import { useEffect, useMemo, useState } from "react";
import { useMap } from "@/components/map";
import { styleFor, useScenePalette } from "./palette";
import type { MeshObject } from "./runtime";
import type { Frame, Highlight, Look, MeshData, MeshStyle } from "./types";

export type MeshLayerProps = {
  /** Local frame of `mesh` (the engine's `Analysis.frame`). */
  frame: Frame | null;
  /** Engine-style mesh in local metres. null draws nothing. */
  mesh: MeshData | null;
  visible?: boolean;
  /** "volume" (translucent, the allowed space) or "solid" (designs). */
  look?: Look;
  /** Part drawn in the accent colour. */
  highlight?: Highlight | null;
  /** Overrides on top of the look's default style (colours follow the theme otherwise). */
  style?: Partial<MeshStyle>;
};

/**
 * Draws one engine-style mesh in 3D on the map from `useMap()`, in true position among the
 * BMA buildings. Geometry is updated in place when `mesh` changes (safe to change on every
 * pointer move). Renders nothing in the DOM.
 */
export function MeshLayer({ frame, mesh, visible = true, look = "volume", highlight = null, style }: MeshLayerProps) {
  const map = useMap();
  const [obj, setObj] = useState<MeshObject | null>(null);
  const palette = useScenePalette();

  useEffect(() => {
    if (!map) return;
    let alive = true;
    let created: MeshObject | null = null;
    import("./runtime")
      .then(({ createMeshObject }) => createMeshObject(map))
      .then((o) => {
        if (!alive) return o.dispose();
        created = o;
        setObj(o);
      })
      .catch((e) => console.error("3D layer failed to load", e));
    return () => {
      alive = false;
      created?.dispose();
      setObj(null);
    };
  }, [map]);

  useEffect(() => {
    obj?.setData(frame, mesh, highlight);
  }, [obj, frame, mesh, highlight]);

  useEffect(() => {
    obj?.setVisible(visible);
  }, [obj, visible]);

  const resolved = useMemo(() => ({ ...styleFor(look, palette), ...style }), [look, palette, style]);
  useEffect(() => {
    obj?.setStyle(resolved);
  }, [obj, resolved]);

  return null;
}
