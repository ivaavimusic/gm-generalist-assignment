// Three.js side of the 3D layer. Imported only with a dynamic import() from the React
// components, so three stays out of every bundle until a mesh is shown on the map.
//
// Placement: the engine gives positions in local metres (x east, y north, z up) around a
// frame origin. One MapLibre custom layer ("gm-scene", renderingMode 3d, so it shares the
// depth buffer with the BMA fill-extrusions) draws every mesh. The first frame seen becomes
// the host origin; the camera matrix is MapLibre's mercator matrix times the origin's
// metres-to-mercator matrix, multiplied in float64 on the CPU, so the GPU only ever sees
// metres near the plot (no float32 jitter at street zoom).

import {
  BufferAttribute,
  BufferGeometry,
  Camera,
  Color,
  DoubleSide,
  DynamicDrawUsage,
  Group,
  LineBasicMaterial,
  LineSegments,
  Matrix4,
  Mesh,
  Scene,
  ShaderMaterial,
  Vector3,
  Vector4,
  WebGLRenderer,
} from "three";
import type { CustomLayerInterface, Map as MapLibreMap } from "maplibre-gl";
import type { Frame, Highlight, MeshData, MeshStyle } from "./types";

type MercatorCoordinateCtor = typeof import("maplibre-gl").MercatorCoordinate;

export const SCENE_LAYER_ID = "gm-scene";

/**
 * Local metres around `frame` to mercator units [0, 1]. x and y scales come from the frame's
 * own degrees per metre, so a vertex lands exactly where `toLonLat` would put it; z uses
 * MapLibre's metre scale at the origin, the same one fill-extrusion heights use.
 */
export function frameToMercator(frame: Frame, Mercator: MercatorCoordinateCtor): Matrix4 {
  const o = Mercator.fromLngLat([frame.lon0, frame.lat0], 0);
  const dLat = 1 / frame.ky;
  const n = Mercator.fromLngLat([frame.lon0, frame.lat0 + dLat], 0);
  const s = Mercator.fromLngLat([frame.lon0, frame.lat0 - dLat], 0);
  const sx = 1 / frame.kx / 360;
  const sy = (n.y - s.y) / 2; // negative: mercator y grows southwards
  const sz = o.meterInMercatorCoordinateUnits();
  return new Matrix4().set(sx, 0, 0, o.x, 0, sy, 0, o.y, 0, 0, sz, 0, 0, 0, 0, 1);
}

// ---------------------------------------------------------------- host (one per map)

class SceneHost {
  readonly scene = new Scene();
  private readonly camera = new Camera();
  private renderer: WebGLRenderer | null = null;
  private origin: Matrix4 | null = null;
  private originInv = new Matrix4();
  private readonly mvp = new Matrix4();
  private readonly mvpInv = new Matrix4();
  private readonly eye = new Vector4();
  readonly eyeUniform = { value: new Vector3() };
  private readonly objects = new Set<MeshObject>();
  private readonly layer: CustomLayerInterface;

  constructor(
    readonly map: MapLibreMap,
    readonly Mercator: MercatorCoordinateCtor,
  ) {
    this.scene.matrixWorldAutoUpdate = false;
    this.layer = {
      id: SCENE_LAYER_ID,
      type: "custom",
      renderingMode: "3d",
      onAdd: (m, gl) => {
        this.renderer = new WebGLRenderer({ canvas: m.getCanvas(), context: gl, antialias: true });
        this.renderer.autoClear = false;
        this.renderer.sortObjects = false; // draw order is set by renderOrder
      },
      onRemove: () => {
        this.renderer?.dispose();
        this.renderer = null;
      },
      render: (_gl, args) => this.render(args.defaultProjectionData.mainMatrix as unknown as ArrayLike<number>),
    };
    this.attach();
    // A style reload (setStyle) drops custom layers; put ours back.
    map.on("styledata", this.attach);
  }

  private attach = () => {
    if (!this.map.style || this.map.getLayer(SCENE_LAYER_ID)) return;
    this.map.addLayer(this.layer);
  };

  /** Object matrix that places `frame` metres in the host's metre space. */
  placement(frame: Frame, out: Matrix4) {
    const m = frameToMercator(frame, this.Mercator);
    if (!this.origin) {
      this.origin = m.clone();
      this.originInv.copy(m).invert();
    }
    return out.multiplyMatrices(this.originInv, m);
  }

  add(o: MeshObject) {
    this.objects.add(o);
    this.scene.add(o.group);
  }

  remove(o: MeshObject) {
    this.objects.delete(o);
    this.scene.remove(o.group);
  }

  get size() {
    return this.objects.size;
  }

  repaint() {
    this.map.triggerRepaint();
  }

  private render(main: ArrayLike<number>) {
    const r = this.renderer;
    if (!r || !this.origin) return;
    let any = false;
    for (const o of this.objects) any ||= o.group.visible;
    if (!any) return;
    this.mvp.fromArray(main as number[]).multiply(this.origin);
    this.camera.projectionMatrix.copy(this.mvp);
    this.camera.projectionMatrixInverse.copy(this.mvp).invert();
    // Camera position in host metres, for shading that faces the viewer whichever way
    // the engine wound its triangles.
    this.mvpInv.copy(this.mvp).invert();
    this.eye.set(0, 0, -1, 0).applyMatrix4(this.mvpInv);
    if (Math.abs(this.eye.w) > 1e-12) this.eyeUniform.value.set(this.eye.x / this.eye.w, this.eye.y / this.eye.w, this.eye.z / this.eye.w);
    r.resetState();
    r.render(this.scene, this.camera);
  }

  /** Whether the screen point (CSS pixels on the map canvas) falls on a shown fill: a ray from the
   * camera through the point, against every visible mesh, using the last frame's camera. */
  hit(px: number, py: number): boolean {
    if (!this.origin) return false;
    const c = this.map.getCanvas();
    const w = c.clientWidth;
    const h = c.clientHeight;
    if (!w || !h) return false;
    const x = (px / w) * 2 - 1;
    const y = 1 - (py / h) * 2;
    const near = new Vector4(x, y, -1, 1).applyMatrix4(this.mvpInv);
    const far = new Vector4(x, y, 1, 1).applyMatrix4(this.mvpInv);
    if (Math.abs(near.w) < 1e-12 || Math.abs(far.w) < 1e-12) return false;
    const a = new Vector3(near.x / near.w, near.y / near.w, near.z / near.w);
    const b = new Vector3(far.x / far.w, far.y / far.w, far.z / far.w);
    for (const o of this.objects) if (o.hit(a, b)) return true;
    return false;
  }

  dispose() {
    this.map.off("styledata", this.attach);
    try {
      if (this.map.style && this.map.getLayer(SCENE_LAYER_ID)) this.map.removeLayer(SCENE_LAYER_ID);
    } catch {
      // the map itself was removed first; its context and layers are gone already
    }
    this.renderer?.dispose();
    this.renderer = null;
  }
}

const hosts = new WeakMap<MapLibreMap, SceneHost>();

let mercator: Promise<MercatorCoordinateCtor> | null = null;

/** Get or make the host synchronously, so no release can slip in between getting it and using it. */
function hostFor(map: MapLibreMap, Mercator: MercatorCoordinateCtor): SceneHost {
  let h = hosts.get(map);
  if (!h) {
    h = new SceneHost(map, Mercator);
    hosts.set(map, h);
  }
  return h;
}

function releaseHost(h: SceneHost) {
  if (h.size > 0) return;
  hosts.delete(h.map);
  h.dispose();
}

// ---------------------------------------------------------------- shading

const VERT = /* glsl */ `
varying vec3 vWorld;
void main() {
  vec4 w = modelMatrix * vec4(position, 1.0);
  vWorld = w.xyz;
  gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
}`;

// Flat shading from screen derivatives (no normal buffer to keep in sync while dragging),
// turned to face the camera, lit by a fixed soft light from the south west and above.
const FRAG = /* glsl */ `
uniform vec3 uColor;
uniform float uOpacity;
uniform float uContrast;
uniform vec3 uEye;
varying vec3 vWorld;
void main() {
  vec3 n = normalize(cross(dFdx(vWorld), dFdy(vWorld)));
  if (dot(n, uEye - vWorld) < 0.0) n = -n;
  float d = dot(n, normalize(vec3(-0.5, -0.7, 0.9))) * 0.5 + 0.5;
  gl_FragColor = vec4(uColor * mix(1.0 - uContrast, 1.0, d), uOpacity);
}`;

function fillMaterial(eye: { value: Vector3 }) {
  return new ShaderMaterial({
    vertexShader: VERT,
    fragmentShader: FRAG,
    uniforms: {
      uColor: { value: new Color() },
      uOpacity: { value: 0.1 },
      uContrast: { value: 0.35 },
      uEye: eye,
    },
    transparent: true,
    depthWrite: false,
    side: DoubleSide,
  });
}

// ---------------------------------------------------------------- growable buffers

function grow<T extends Float32Array | Uint32Array>(arr: T, need: number, make: (n: number) => T): T {
  if (arr.length >= need) return arr;
  let n = Math.max(64, arr.length);
  while (n < need) n *= 2;
  return make(n);
}

// ---------------------------------------------------------------- one mesh on the map

const EMPTY: MeshData = { positions: [], indices: [], top_indices: 0 };

/**
 * One engine-style mesh: a soft fill (roof, walls and highlighted triangles as three draw
 * groups) plus crisp crease and outline edges. Buffers are reused between updates and only
 * reallocated when a mesh outgrows them.
 */
export class MeshObject {
  readonly group = new Group();
  private readonly fillGeo = new BufferGeometry();
  private readonly edgeGeo = new BufferGeometry();
  private readonly mats: [ShaderMaterial, ShaderMaterial, ShaderMaterial];
  private readonly edgeMat = new LineBasicMaterial({ transparent: true, depthWrite: false });
  private readonly fill: Mesh;
  private readonly edges: LineSegments;
  private pos = new Float32Array(0);
  private idx = new Uint32Array(0);
  private edgePos = new Float32Array(0);
  private disposed = false;

  constructor(private readonly host: SceneHost) {
    this.mats = [fillMaterial(host.eyeUniform), fillMaterial(host.eyeUniform), fillMaterial(host.eyeUniform)];
    this.fill = new Mesh(this.fillGeo, this.mats);
    this.edges = new LineSegments(this.edgeGeo, this.edgeMat);
    for (const o of [this.fill, this.edges]) {
      o.frustumCulled = false;
      o.matrixAutoUpdate = false;
    }
    this.group.matrixAutoUpdate = false;
    this.group.add(this.fill, this.edges);
    host.add(this);
  }

  /** Replace the geometry in place. */
  setData(frame: Frame | null, mesh: MeshData | null, highlight: Highlight | null) {
    if (this.disposed) return;
    const m = mesh ?? EMPTY;
    if (frame) {
      this.host.placement(frame, this.group.matrix);
      this.group.matrixWorld.copy(this.group.matrix);
      this.fill.matrixWorld.copy(this.group.matrix);
      this.edges.matrixWorld.copy(this.group.matrix);
    }
    const nv = m.positions.length;
    const ni = m.indices.length - (m.indices.length % 3);

    // positions
    const pos = grow(this.pos, nv, (n) => new Float32Array(n));
    const idx = grow(this.idx, ni, (n) => new Uint32Array(n));
    const realloc = pos !== this.pos || idx !== this.idx;
    if (realloc) {
      this.fillGeo.dispose(); // frees the old GL buffers; new ones are made on next draw
      this.pos = pos;
      this.idx = idx;
      this.fillGeo.setAttribute("position", new BufferAttribute(pos, 3).setUsage(DynamicDrawUsage));
      this.fillGeo.setIndex(new BufferAttribute(idx, 1).setUsage(DynamicDrawUsage));
    }
    for (let i = 0; i < nv; i++) pos[i] = m.positions[i];

    // indices, reordered into [roof][walls][highlighted]
    const top = Math.min(m.top_indices - (m.top_indices % 3), ni);
    const pick = highlightTest(highlight, m, top);
    let w = 0;
    let nRoof = 0;
    let nWall = 0;
    for (let pass = 0; pass < 3; pass++) {
      for (let t = 0; t < ni; t += 3) {
        const isRoof = t < top;
        const hi = pick ? pick(t, isRoof) : false;
        const cls = hi ? 2 : isRoof ? 0 : 1;
        if (cls !== pass) continue;
        idx[w++] = m.indices[t];
        idx[w++] = m.indices[t + 1];
        idx[w++] = m.indices[t + 2];
      }
      if (pass === 0) nRoof = w;
      if (pass === 1) nWall = w - nRoof;
    }
    this.fillGeo.clearGroups();
    this.fillGeo.addGroup(0, nRoof, 0);
    this.fillGeo.addGroup(nRoof, nWall, 1);
    this.fillGeo.addGroup(nRoof + nWall, ni - nRoof - nWall, 2);
    const pa = this.fillGeo.getAttribute("position") as BufferAttribute | undefined;
    const ia = this.fillGeo.getIndex();
    if (pa && ia) {
      pa.clearUpdateRanges();
      pa.addUpdateRange(0, nv);
      pa.needsUpdate = true;
      ia.clearUpdateRanges();
      ia.addUpdateRange(0, ni);
      ia.needsUpdate = true;
    }
    this.fillGeo.setDrawRange(0, ni);

    // edges
    const segs = creaseEdges(m.positions, m.indices, ni);
    const ep = grow(this.edgePos, segs.length, (n) => new Float32Array(n));
    if (ep !== this.edgePos) {
      this.edgeGeo.dispose();
      this.edgePos = ep;
      this.edgeGeo.setAttribute("position", new BufferAttribute(ep, 3).setUsage(DynamicDrawUsage));
    }
    ep.set(segs);
    const ea = this.edgeGeo.getAttribute("position") as BufferAttribute | undefined;
    if (ea) {
      ea.clearUpdateRanges();
      ea.addUpdateRange(0, segs.length);
      ea.needsUpdate = true;
    }
    this.edgeGeo.setDrawRange(0, segs.length / 3);
    this.host.repaint();
  }

  /** Whether the segment a to b (host metres) crosses a drawn fill triangle of this mesh. */
  hit(a: Vector3, b: Vector3): boolean {
    if (!this.group.visible || this.disposed) return false;
    if (this.mats.every((m) => (m.uniforms.uOpacity.value as number) <= 0)) return false;
    const inv = new Matrix4().copy(this.group.matrix).invert();
    const o = a.clone().applyMatrix4(inv);
    const d = b.clone().applyMatrix4(inv).sub(o);
    const n = this.fillGeo.drawRange.count;
    const p = this.pos;
    const ix = this.idx;
    const v0 = new Vector3(), e1 = new Vector3(), e2 = new Vector3(), q = new Vector3(), s = new Vector3(), r = new Vector3();
    for (let t = 0; t + 2 < n && t + 2 < ix.length; t += 3) {
      // Moller-Trumbore
      v0.fromArray(p, ix[t] * 3);
      e1.fromArray(p, ix[t + 1] * 3).sub(v0);
      e2.fromArray(p, ix[t + 2] * 3).sub(v0);
      q.crossVectors(d, e2);
      const det = e1.dot(q);
      if (Math.abs(det) < 1e-12) continue;
      const f = 1 / det;
      s.subVectors(o, v0);
      const u = f * s.dot(q);
      if (u < 0 || u > 1) continue;
      r.crossVectors(s, e1);
      const v = f * d.dot(r);
      if (v < 0 || u + v > 1) continue;
      const k = f * e2.dot(r);
      if (k >= 0 && k <= 1) return true;
    }
    return false;
  }

  setVisible(v: boolean) {
    if (this.group.visible === v) return;
    this.group.visible = v;
    this.host.repaint();
  }

  setStyle(s: MeshStyle) {
    const [roof, walls, hi] = this.mats;
    const solid = s.look === "solid";
    const set = (mat: ShaderMaterial, color: string, opacity: number) => {
      (mat.uniforms.uColor.value as Color).set(color);
      mat.uniforms.uOpacity.value = opacity;
      mat.uniforms.uContrast.value = s.contrast;
      const opaque = opacity >= 1;
      mat.transparent = !opaque;
      mat.depthWrite = opaque || solid;
      // A design fills the allowed space exactly, so its faces lie on the space's faces, and the
      // floor lines lie on its walls. Same depth flickers in stripes as the camera moves. Push the
      // solid back a little and the translucent space further, so lines win over the solid and
      // the solid over the space, every pixel, every frame.
      mat.polygonOffset = true;
      mat.polygonOffsetFactor = solid ? 1 : 2;
      mat.polygonOffsetUnits = solid ? 2 : 4;
    };
    set(roof, s.color, s.roofOpacity);
    set(walls, s.color, s.wallOpacity);
    set(hi, s.accent, s.highlightOpacity);
    this.edgeMat.color.set(s.edgeColor);
    this.edgeMat.opacity = s.edgeOpacity;
    this.edgeMat.transparent = s.edgeOpacity < 1;
    this.edges.visible = s.edgeOpacity > 0;
    // order inside the layer: solids first, then translucent fills, then edges
    const base = s.order * 10;
    this.fill.renderOrder = base + (solid ? 0 : 5);
    this.edges.renderOrder = base + 8;
    this.host.repaint();
  }

  dispose() {
    if (this.disposed) return;
    this.disposed = true;
    this.host.remove(this);
    this.fillGeo.dispose();
    this.edgeGeo.dispose();
    for (const m of this.mats) m.dispose();
    this.edgeMat.dispose();
    this.host.repaint();
    releaseHost(this.host);
  }
}

/** Whether a screen point on this map falls on any shown 3D shape (a design or the allowed space). */
export function sceneHitAt(map: MapLibreMap, x: number, y: number): boolean {
  return hosts.get(map)?.hit(x, y) ?? false;
}

export async function createMeshObject(map: MapLibreMap): Promise<MeshObject> {
  mercator ??= import("maplibre-gl").then((m) => m.MercatorCoordinate);
  const Mercator = await mercator;
  return new MeshObject(hostFor(map, Mercator));
}

// ---------------------------------------------------------------- helpers

/** Returns a per-triangle test for the highlight, or null when nothing is highlighted. */
function highlightTest(h: Highlight | null, m: MeshData, top: number): ((t: number, isRoof: boolean) => boolean) | null {
  if (!h) return null;
  if (h === "roof") return (_t, r) => r;
  if (h === "walls") return (_t, r) => !r;
  if (h === "steps") {
    // Walls that stand on a lower roof instead of the ground: where the height limit steps.
    const p = m.positions;
    const z = (i: number) => p[i * 3 + 2];
    return (t, r) => !r && Math.min(z(m.indices[t]), z(m.indices[t + 1]), z(m.indices[t + 2])) > 0.05;
  }
  const set = new Set(h.triangles);
  void top;
  return (t) => set.has(t / 3);
}

const CREASE_COS = Math.cos((20 * Math.PI) / 180);

/**
 * Outline and crease edges as line segment positions: edges used by one triangle (the
 * outline), by more than two, or where the two faces meet at more than 20 degrees. Vertices
 * are welded by position (1 mm) so duplicated corners still form one edge.
 */
function creaseEdges(p: ArrayLike<number>, idx: ArrayLike<number>, ni: number): Float32Array {
  const weld = new Map<string, number>();
  const id = new Int32Array(p.length / 3);
  for (let i = 0; i < id.length; i++) {
    const k = `${Math.round(p[i * 3] * 1000)},${Math.round(p[i * 3 + 1] * 1000)},${Math.round(p[i * 3 + 2] * 1000)}`;
    let v = weld.get(k);
    if (v === undefined) weld.set(k, (v = i));
    id[i] = v;
  }
  type E = { a: number; b: number; nx: number; ny: number; nz: number; count: number; keep: boolean };
  const edges = new Map<number, E>();
  const nv = id.length;
  for (let t = 0; t + 2 < ni; t += 3) {
    const i0 = idx[t];
    const i1 = idx[t + 1];
    const i2 = idx[t + 2];
    const ux = p[i1 * 3] - p[i0 * 3];
    const uy = p[i1 * 3 + 1] - p[i0 * 3 + 1];
    const uz = p[i1 * 3 + 2] - p[i0 * 3 + 2];
    const vx = p[i2 * 3] - p[i0 * 3];
    const vy = p[i2 * 3 + 1] - p[i0 * 3 + 1];
    const vz = p[i2 * 3 + 2] - p[i0 * 3 + 2];
    let nx = uy * vz - uz * vy;
    let ny = uz * vx - ux * vz;
    let nz = ux * vy - uy * vx;
    const len = Math.hypot(nx, ny, nz);
    if (len < 1e-9) continue; // degenerate
    nx /= len;
    ny /= len;
    nz /= len;
    for (const [s, e] of [
      [i0, i1],
      [i1, i2],
      [i2, i0],
    ]) {
      const a = Math.min(id[s], id[e]);
      const b = Math.max(id[s], id[e]);
      if (a === b) continue;
      const key = a * nv + b;
      const ex = edges.get(key);
      if (!ex) {
        edges.set(key, { a, b, nx, ny, nz, count: 1, keep: false });
      } else {
        ex.count++;
        // faces may be wound either way: compare the line through the normals
        if (Math.abs(ex.nx * nx + ex.ny * ny + ex.nz * nz) < CREASE_COS) ex.keep = true;
      }
    }
  }
  const out: number[] = [];
  for (const e of edges.values()) {
    if (e.count === 1 || e.count > 2 || e.keep) {
      out.push(p[e.a * 3], p[e.a * 3 + 1], p[e.a * 3 + 2], p[e.b * 3], p[e.b * 3 + 1], p[e.b * 3 + 2]);
    }
  }
  return new Float32Array(out);
}
