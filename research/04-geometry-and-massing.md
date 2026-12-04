# 04 - Geometry and massing algorithms (Rust to WASM)

Track: geometry core for the Bangkok condo envelope tool. Date of research: 2026-12-04.
Spike code (working, compiled, tested): `/Users/avigaba/wt/geometry-spike/` (workspace: `engine/` pure Rust core, `wasm/` wasm-bindgen wrapper, `wasmcheck/` compile-to-wasm proof for every candidate crate, `out/` generated JS+wasm and the node smoke test `out/run.mjs`). Toolchain: rustc 1.95.0, wasm32-unknown-unknown, wasm-bindgen CLI 0.2.130. wasm-opt and wasm-pack are NOT installed (so sizes below are without wasm-opt).

All numbers marked "measured" came from running the spike on this Mac. Anything I did not run is in the Unverified list at the end. Regulation numbers (FAR 6, 2x road rule, 50 % coverage, 12 m road, 3.2 m floor height) are placeholders for the spike, not Bangkok law. That is another track's job.

---------------------------------------------------------------------

## 0. Recommended stack (one screen)

| Need | Pick | Why / evidence |
|---|---|---|
| Boolean ops (difference, union, intersect) | `i_overlay` 9.2.1 | Pure Rust, float API, compiled to wasm32, did all the work in the spike. |
| Triangulation for meshes | `earcutr` 0.5.0 | Port of mapbox/earcut, handles holes, compiled to wasm32, used in the spike. Fallbacks: `spade` 2.15.1 (constrained Delaunay), `lyon_tessellation` 1.0.23. All three compile to wasm32. |
| Projection | `proj4rs` 0.3.1 (pure Rust) | Compiled to wasm32; UTM 47N works; round trip error 1e-14 deg. |
| Area / geodesic check | `geo` 0.34.0 (`GeodesicArea`, pure Rust via geographiclib-rs) | Compiled to wasm32; used to measure projection error. Keep it out of the hot wasm bundle (use only if needed; see size). |
| Per-edge setback | OWN code on top of i_overlay (strip + vertex disc subtraction, section 1) | No crate offers per-edge distances. 60 lines. Property tested. |
| Uniform inset (cross-check only) | `geo-buffer` 0.2.0 (straight skeleton) | Single distance only. Matched my uniform result exactly (1882.9 m2 on the L plot). |
| Arc-aware offset (optional) | `cavalier_contours` 0.9.0 | Compiled to wasm32; uniform offset only; I did not benchmark it. |
| Property tests | `proptest` 1.12.0 | 300 cases per property passed (section 5). |
| wasm packaging | `wasm-bindgen` =0.2.130, `--target web`, load inside a Web Worker | Built and executed under node (section 6). |

---------------------------------------------------------------------

## 1. Per-edge variable setback of an arbitrary polygon

### 1.1 What the options really do

1. `geo-buffer` 0.2.0 (straight skeleton based): public API is `buffer_polygon(&Polygon, distance: f64)`, `buffer_polygon_rounded`, `buffer_multi_polygon...` and skeleton-to-linestring helpers. ONE distance for the whole polygon. Cannot do road 6 m / side 3 m / rear 4 m. Also depends on an older `geo` 0.24.1 (two geo versions end up in the tree). Measured on the L plot, uniform -3 m: mitre version 1881.0 m2, rounded version 1882.9 m2.
   Source: https://docs.rs/geo-buffer/0.2.0/geo_buffer/ , https://github.com/1011-git/geo-buffer
2. `cavalier_contours` 0.9.0: parallel offset of a polyline (supports arcs), uniform distance per call. Per-edge distances are not part of the API as far as I read. Compiled to wasm32 OK. https://docs.rs/cavalier_contours/0.9.0/cavalier_contours/
3. Weighted (per-edge speed) straight skeleton: this is the "textbook" way to get mitred per-edge setbacks. I found no Rust crate that does it (UNVERIFIED that none exists; CGAL has one in C++). Not recommended for 48 h.
4. Half-plane intersection of inward-shifted edge lines: exact and trivial, but ONLY valid for convex plots (an L-shape breaks it). Fine as a fast path / cross-check.
5. RECOMMENDED: subtract a "forbidden zone" from the plot with a boolean engine. Plot minus the union of, for each edge i, (a) a rectangle strip of width d_i on the inward side of the edge, and (b) a disc of radius d_i at both endpoints. Result = { x in plot : distance(x, edge_i) >= d_i for every i }.

### 1.2 Method 5 in detail (what I built)

```rust
// engine/src/lib.rs (abridged). plot must be CCW; d[i] belongs to edge p[i] -> p[i+1].
pub fn setback(plot: &[Pt], d: &[f64]) -> Multi {
    let p = ccw(plot.to_vec());
    let n = p.len();
    let mut forbidden: Multi = vec![];
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let l = (dx * dx + dy * dy).sqrt();
        let nrm = [-dy / l, dx / l];              // inward normal for a CCW ring
        let back = 1.0;                            // push the base 1 m OUTSIDE the plot: avoids coincident-edge slivers
        forbidden.push(vec![vec![
            [a[0]-nrm[0]*back, a[1]-nrm[1]*back], [b[0]-nrm[0]*back, b[1]-nrm[1]*back],
            [b[0]+nrm[0]*d[i], b[1]+nrm[1]*d[i]], [a[0]+nrm[0]*d[i], a[1]+nrm[1]*d[i]],
        ]]);
    }
    // discs at EVERY vertex for both adjacent edges, 64-gon circumscribed (never under-forbids)
    for i in 0..n { for r in [d[(i + n - 1) % n], d[i]] { /* push 64-gon of radius r/cos(pi/64) at p[i] */ } }
    let plot_m: Multi = vec![vec![p]];
    // overlapping CCW shapes under FillRule::NonZero behave as one union region
    plot_m.overlay(&forbidden, OverlayRule::Difference, FillRule::NonZero)   // i_overlay::float::single::SingleFloatOverlay
}
```

Semantics this gives: "every point of the buildable area is at least d_i (Euclidean) from edge segment i". That is the conservative reading (rounded corners at reflex vertices, slightly rounded at blunt convex corners). A mitred reading (offset lines meeting in a sharp corner) is a different, slightly less conservative legal interpretation. Which one the Bangkok rules want is for a human to confirm (listed below).

A bug the property test caught (keep this lesson): my first version put discs only at reflex vertices. proptest found a counter-example within seconds: at a blunt convex corner where the two edges have very different setbacks (4.8 m vs 1 m) a point can be < 4.8 m from the long edge's end but outside its strip. Fix: discs at all vertices.

### 1.3 Spike results (measured, release build, native)

| Plot | Setbacks per edge (road edge first) | Plot area | Buildable area | Time |
|---|---|---|---|---|
| Trapezoid (0,0)(40,0)(32,60)(6,60) | [6, 3, 4, 3] | 1980.0 | 1336.3 m2 | ~0.3 ms |
| L-shape (0,0)(60,0)(60,25)(25,25)(25,70)(0,70) | [6, 3, 3, 3, 4, 3] | 2625.0 | 1701.9 m2 | ~0.2 ms |
| L-shape uniform 3 m (mine vs geo-buffer rounded) | all 3 | 2625.0 | 1882.9 vs 1882.9 | match |
| 10 x 8 m plot, 6 m all round | | 80 | 0 polygons (plot vanishes) | returns empty Vec |
| Dumbbell: two 30 x 30 blocks joined by a 3 m neck, 2 m setback | | | 2 polygons (neck disappears, plot splits) | returns 2 shapes |

In wasm (V8 under node, opt-level z, no wasm-opt): 1000 calls of `setback_flat` on the L plot took 217.8 ms, so 0.22 ms per call.

### 1.4 Failure modes and how to handle them

- Plot vanishes: result is an empty list. UI must show "no buildable area, setbacks exceed plot".
- Narrow neck: result splits into several polygons (tested). All downstream code must take a MultiPolygon, never a single ring. Also filter slivers: drop shapes with area under ~1 m2 or minimum width under the smallest useful building width (min width check = erode by w/2 then check non-empty; use the same strip/disc trick or geo-buffer).
- Self-intersecting user polygon: reject BEFORE calling (check with a simple O(n^2) segment test, or run i_overlay `Union` with `FillRule::EvenOdd` and compare area). Not implemented in the spike. A hand-drawn polygon will do this all the time, so it is mandatory in the product.
- Orientation: the spike asserts CCW. Wrapper must normalise winding and reorder the per-edge distance array if it reverses the ring (my `setback` has a leftover reversal line that does NOT reorder `d`; fix before use).
- Coincident edges: pushing the strip base 1 m outside the plot removed sliver artefacts. Keep it.
- Coordinate precision (important, measured): `i_overlay` float API quantises to an integer grid derived from the bounding box of ALL inputs. My first height half-plane helper was a 20 km wide polygon; precision dropped to about 2e-5 m and my "inside envelope" checks failed at 1e-6. Shrinking the helper to about 2x the site bbox gave about 1e-7 m. Rule: keep inputs in a local frame (subtract a site origin) and never feed huge helper polygons. Test tolerances: 1e-5 m distance, 1e-4 m2 area.
- Acute / reflex corners: disc approximation is circumscribed (conservative, up to 0.12 % larger forbidden radius with 64 sides).

---------------------------------------------------------------------

## 2. Area, centroid, orientation: sphere vs projection

Recommendation: project the drawn lon/lat polygon into UTM zone 47N (EPSG:32647) with `proj4rs`, subtract a local origin (the plot's first vertex or centroid), do ALL geometry in metres in that local frame, and divide areas by k^2 (point scale factor) only if you want to be strict.

Spike (measured, `examples/proj.rs`): a 100 x 60 m plot near 13.7367 N, 100.5610 E.

- Projected UTM47 area 5994.40 m2 vs `geo` geodesic (ellipsoid) area 5994.97 m2: relative difference -9.5e-5 (0.0095 %, about 0.57 m2 on a 6000 m2 plot).
- Edge length: UTM 100.01368 m vs geodesic 100.01842 m, scale factor 0.9999526.
- Round trip lon/lat -> UTM -> lon/lat error about 1e-14 deg.
- 10 000 transforms took 1.17 ms (0.12 us each).
- UTM 47N has central meridian 99 E; Bangkok at about 100.5 E is 1.5 deg away, so the scale factor is about 0.99995 (UTM scale is 0.9996 on the central meridian and passes through 1.0 about 180 km out; this matches the measurement).
- Grid convergence: UTM "north" differs from true north by about 0.35 deg here (the edge that was 100 m due east gained 0.65 m in northing). Matters only for north arrow / sun studies, not for plot geometry.

Conclusion: 0.01 % area error is below any survey accuracy of a hand-drawn polygon, and far below the 1 % inaccuracy of the user's clicks. UTM (or even a local equirectangular tangent plane) is enough. Do not do spherical-excess area (`geo` ChamberlainDuquette) in the product; it is worse than UTM here and adds nothing. Keep `GeodesicArea` as a test oracle only.

Crate choice: `proj4rs` 0.3.1 (pure Rust port of PROJ.4) compiled to wasm32 and ran. Alternative with zero dependencies: a hand-written Krueger series transverse Mercator (about 40 lines, accurate to sub-mm inside a UTM zone). I did not write it; proj4rs is already good (UNVERIFIED how much it adds to the wasm size, see section 6; if it is heavy, do the projection in TypeScript with `proj4` npm or hand-written, since the projection is only done once per plot edit, and keep the Rust engine purely metric and dependency-light).

Floating-point note for rendering: UTM coordinates here are about (668782, 1519153). A float32 vertex (Three.js, WebGL) near 1.5e6 has resolution about 0.125 m, which visibly jitters walls. Always send meshes in the local frame (origin at the plot) and position the group with a double-precision offset, or use MapLibre custom layer origin tricks.

---------------------------------------------------------------------

## 3. Distance-dependent height limits to a 3D envelope solid

Rule modelled: `h(x) = min(Hmax, k * (w + s(x)))` where `s(x)` is the inward distance from the road edge line (`dot(x - a, n)`), `w` = distance from the road edge to the opposite road edge (road width), `k` = slope (2 for the "2 x distance" rule). That is a plane through the opposite road edge rising at slope k, clipped by a flat roof at Hmax. If several roads bound the plot: `h = min over roads` (a min of planes is a roof-like concave surface; per-floor slicing below handles it unchanged because each floor cut is an intersection of half-planes).

### 3.1 Two ways to build the solid

A. Exact sloped solid (nice for the "envelope" render):
1. footprint F = setback region.
2. Split F with the line `s = (Hmax / k) - w` into the sloped part and the flat-roof part (two i_overlay ops).
3. Triangulate each part with earcut (`earcutr::earcut(&flat_coords, &hole_indices, 2)`); lift every vertex to `z = h(x,y)`. Because h is linear in the sloped region, a planar triangulation lifted this way is exact (no extra vertices needed).
4. Walls: for each boundary edge, split at the `s = s_cap` crossing, then emit a vertical quad from z=0 to `h(endpoint)` for each piece (each piece is a planar trapezoid).
Spike result: L plot envelope mesh = 132 vertices, 76 triangles; trapezoid = 36 vertices, 20 triangles; max z = 120 (Hmax). Implemented as `envelope_mesh()`.

B. Stepped slicing (what the massing uses, and what makes "floor areas add up"): floor j has top at `z_j = (j+1) * ftf`. Its allowed region is `F intersect {s >= z_j/k - w}` (one half-plane). So the stepped solid is a stack of floor plates, each = plate ∩ half-plane(z_top). Each floor gets its own polygon and its own area. This is also exactly the thing a legal checker wants (each floor's top must be at or below the limit at every vertex of that floor's plate).

Helper:
```rust
pub fn halfplane_ge(&self, z: f64, bbox: (Pt, Pt)) -> Multi { /* big quad on the side s >= s_at(z); keep it ~2x bbox, see precision note */ }
```

### 3.2 Which meshing crates compile to wasm32 (measured: `cargo build --release --target wasm32-unknown-unknown -p wasmcheck` linking each crate's API)

| Crate | Version | wasm32 build |
|---|---|---|
| earcutr | 0.5.0 | OK, used in spike |
| spade | 2.15.1 | OK (`DelaunayTriangulation::<Point2<f64>>::default()`, insert) |
| lyon_tessellation | 1.0.23 | OK (FillTessellator on a Path) |
| i_overlay | 9.2.1 | OK |
| geo | 0.34.0 | OK |
| geo-buffer | 0.2.0 | OK |
| cavalier_contours | 0.9.0 | OK |
| proj4rs | 0.3.1 | OK |

Choice: earcut for flat floors (fast, tiny, handles holes). If earcut ever produces bad triangles on a nasty polygon (it is a heuristic and can fail on near-degenerate input; UNVERIFIED how it behaves on i_overlay output, but i_overlay output is clean and non-self-intersecting), use `spade` constrained Delaunay as the fallback. `lyon` is a good fit only if you later need curved edges.

For Three.js: build one BufferGeometry per design from the per-floor polygons: top and bottom caps via earcut, walls as quads per ring edge. Convert f64 to f32 AFTER subtracting the local origin. Compute normals in JS (`computeVertexNormals`) or emit flat normals from Rust.

---------------------------------------------------------------------

## 4. Massing generation

### 4.1 Data model (floor-by-floor, so totals are exact by construction)

```rust
pub struct Floor  { pub z0: f64, pub z1: f64, pub shape: Multi }   // polygon(s) of this floor
pub struct Design { pub name: String, pub floors: Vec<Floor> }
impl Design { pub fn gfa(&self) -> f64 { self.floors.iter().map(|f| multi_area(&f.shape)).sum() } }
```
The reported total GFA is literally the sum of the per-floor areas, and the UI should print the same per-floor numbers, so "the floor areas add up" cannot drift. For a legally printed table, round each floor to 0.01 m2 first and define the total as the sum of the rounded values (so the printed column adds up to the printed total with no rounding disagreement). In the spike the JSON test confirmed `sum(floor.area) == design.gfa` to within 1e-2 (JSON prints 4 decimals).

### 4.2 Fitting a rectangle into an arbitrary envelope

Used: "oriented largest rectangle by raster search". For each candidate angle theta:
1. Rotate the envelope by -theta so the rectangle becomes axis-aligned.
2. Rasterise on a grid of `cell` metres (spike: 1 m). A cell is free only if its 4 corners and centre are inside (conservative).
3. Maximal-area rectangle in the binary grid by the histogram method (row-by-row column heights). The spike uses a simple O(nx^2) scan per row; production should use the O(nx) stack version (standard "largest rectangle in histogram"). Optional caps on each side (`wcap`, `dcap`) are applied inside the scan, which is how a slab (depth cap 22 m) or tower plate (max 45 m) is obtained.
4. Candidate angles: every envelope edge direction (mod 180 deg) plus a sweep every 5 deg. Pick the angle with the biggest area.
5. EXACT verify: rectangle minus envelope via i_overlay must have area < 1e-6; otherwise shrink 1 % and retry (max 40 times). This turns a heuristic raster into a guaranteed-inside result.

Why not the exact algorithms: the exact largest empty axis-parallel rectangle in a polygon is classic computational geometry (Naamad, Lee, Hsu 1984; Daniels, Milenkovic, Roth 1997; I know these from memory, UNVERIFIED titles/venues) and is overkill; rotating calipers gives the min-area bounding box of a convex set, not the largest inscribed one. Raster + exact verification is simple, robust on concave plots and fast enough (measured below).

Measured cost: `gen_designs` (3 designs, 1 m cell, all edge angles + 5 deg sweep): trapezoid 11.7 ms, L-plot 45.8 ms native; in wasm 78 ms for the L plot including JSON (first call, after warm-up should be less). Production tuning: use the O(nx) histogram stack, cache the rotated rasters, use a 2 m cell while dragging and 0.5 m cell on release, and prune angles (road-parallel first).

### 4.3 Floors and FAR

For floor j (0 = ground): `plate_j = design_footprint_j ∩ halfplane(top of floor j)`; add floors while (cumulative GFA + plate_j area <= FAR x plot area) and (top <= height limit at all plate vertices, which the half-plane clip enforces). The loop ends at the first floor that no longer fits (area under 1 m2 or over the FAR cap), so GFA never exceeds the FAR cap. Utilisation is reported (FAR achieved / FAR cap). To hit the FAR cap exactly, make the last floor partial: clip it with a half-plane whose offset is found by bisection (area is monotone in the offset). I did NOT implement the partial top floor; utilisation was 5.86 to 5.99 of 6.0 in the spike.

### 4.4 Three design options (implemented, `gen_designs`)

| Option | Recipe | Intent |
|---|---|---|
| A Tower (max FAR) | biggest rectangle in the envelope, sides capped at 45 m, ground coverage capped at max_cov; stack floors until FAR or height stops it | highest GFA |
| B Slab / bar (low-rise, more open space) | biggest rectangle with depth capped at 22 m and ground coverage capped at 35 %; at most 8 floors | open space, low height, usually well under FAR cap |
| C Podium + tower | podium = biggest rectangle (coverage capped), 4 floors; tower = biggest rectangle (side cap 35 m) inside the podium shrunk 3 m on every side (reuse of `setback()`); tower floors continue above the podium until FAR or height stops it | typical Bangkok condo shape, mixed use podium |

Measured results (all three passed all checks, `inside_envelope`, `height_ok`, `far_ok`, `cov_ok`):

| Plot | Design | Floors | Height | GFA | FAR (cap 6) | Open space ratio |
|---|---|---|---|---|---|---|
| Trapezoid | A tower | 12 | 38.4 m | 11611.1 | 5.86 | 0.51 |
| Trapezoid | B slab | 8 | 25.6 m | 5544.0 | 2.80 | 0.65 |
| Trapezoid | C podium+tower | 22 | 70.4 m | 11856.3 | 5.99 | 0.50 |
| L-shape | A tower | 21 | 67.2 m | 15678.0 | 5.97 | 0.69 |
| L-shape | B slab | 8 | 25.6 m | 7350.0 | 2.80 | 0.65 |
| L-shape | C podium+tower | 35 | 112.0 m | 12020.6 | 4.58 | 0.60 |

(Trapezoid tower A stops at 12 floors because the sloped rule shrinks the plate to nothing above 38.4 m, i.e. height-limited; this is the correct behaviour, the UI should say "limited by height rule at the chosen road width".)

Known weaknesses: the stack stops when a floor disappears; no stepped set-backs inside the tower beyond the height-rule clipping; no rotation preferring road alignment (angles tie-break by area only); no unit layout/core/corridor logic; the three designs can end up similar on some plots (add a diversity check: reject a design whose footprint overlaps another by more than ~80 %).

---------------------------------------------------------------------

## 5. Verification / property testing

Tooling: `proptest` 1.12.0 (https://docs.rs/proptest/1.12.0/proptest/). Test file: `engine/tests/props.rs`. Generators: random star-shaped simple polygons (5 to 9 vertices, random radii 18..40 m around a centre, jittered angles) with random setbacks 1..5 m. 300 cases each, release build, 24.7 s total, both passed.

Properties:
1. Setback region is inside the plot: `area(region - plot) < 1e-4`.
2. Every vertex of the region has distance to edge i at least `d_i - 1e-4` for ALL edges (polygon distance by point-to-segment).
3. Completeness: a 2 m grid of points that are inside the plot and at least `d_i + 0.05` from every edge must lie inside the region (catches over-erosion).
4. For each generated design (random k in 1..3, FAR in 2..8): all floors inside the envelope (`area(floor - envelope) < 1e-4`), every floor-vertex `z_top <= h(vertex)`, `GFA <= FAR x plot`, ground coverage `<= cap`, minimum distance slack to the plot edges `> -1e-4`, and `sum(floor areas) == gfa()` to 1e-9.

What it found: the blunt-corner bug in 1.2 (property 2). The 20 km helper precision problem in 1.4 was found by the demo checks, not proptest.

Add later: random plot generator with concavities (star-shaped excludes deep notches/L shapes; add random orthogonal polygons), an independent oracle (`geo` `Euclidean` distance, or sampling many points and brute-force check), snapshot (insta) tests for the L and trapezoid, and fuzz with `cargo-fuzz` for panics on garbage input. Always run the same property tests against the wasm build in node as a final smoke test (done for one case in `out/run.mjs`).

---------------------------------------------------------------------

## 6. Rust to wasm packaging for Next.js on Cloudflare

### 6.1 Build recipe that worked

```toml
# workspace Cargo.toml
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true   # WARNING: wasm-bindgen warned that strip=true removes target_features; prefer strip=false then run wasm-opt
```
```bash
cargo build --release --target wasm32-unknown-unknown -p wasm
wasm-bindgen --target web --out-dir out target/wasm32-unknown-unknown/release/wasm.wasm
# then, once binaryen is installed:  wasm-opt -Oz out/wasm_bg.wasm -o out/wasm_bg.wasm
```
Measured size (engine + i_overlay + earcutr + wasm-bindgen glue, no geo, no proj4rs, no serde_json, no wasm-opt): raw `wasm_bg.wasm` 212 325 bytes, gzip -9 71 810 bytes, JS glue 9 KB. `wasm-bindgen` CLI must match the crate (`=0.2.130` pinned in Cargo.toml; the installed CLI is 0.2.130). wasm-pack is not installed and not needed; the two commands above are the whole pipeline. (wasm-pack and the rustwasm GitHub org were reportedly archived/wound down in 2025: UNVERIFIED; do not depend on wasm-pack.)

Exports in the spike (`/Users/avigaba/wt/geometry-spike/wasm/src/lib.rs`):
- `setback_flat(plot_xy: &[f64], setbacks: &[f64]) -> Vec<f64>`: typed-array in, typed-array out, no JSON. For every pointer move.
- `designs_json(plot_xy, setbacks, road_edge, road_width, k, hmax, far, max_cov, ftf) -> String`: heavier call, returns envelope plus 3 designs with per-floor rings and areas. JSON string built by hand (no serde_json) to keep size down.

Node smoke test (`out/run.mjs`, `initSync` with the web-target glue): `setback_flat` 0.22 ms/call; `designs_json` on the L plot 78 ms, 3 designs, all `pass=true`, 5265 bytes of JSON, per-floor areas sum to GFA.

### 6.2 Target: `web` vs `bundler`

Use `--target web` and fetch the .wasm yourself. Reasons: no bundler plugin needed (the `bundler` target needs webpack `asyncWebAssembly` / Next config tweaks, and Next 15/16 with Turbopack or OpenNext on Cloudflare adds uncertainty), and the .wasm can be a plain static asset in `public/` or imported with `new URL('./wasm_bg.wasm', import.meta.url)`. I tested only the `web` target under node, not inside Next.js (UNVERIFIED in Next).

### 6.3 Keep the UI smooth

- Run the engine inside a dedicated Web Worker (`new Worker(new URL('./geo.worker.ts', import.meta.url), { type: 'module' })`), in a client-only module (`'use client'`, dynamic import with `ssr: false` or construct the Worker inside `useEffect`). The worker calls `init({ module_or_path: wasmUrl })` once.
- Pointer-move path: send `Float64Array` with `postMessage(buf, [buf.buffer])` (transfer, no copy). Use a "latest wins" pattern: the main thread sends at most one request per animation frame and ignores replies with an old sequence number. At 0.22 ms per setback call you can compute on every pointermove; the draw is the bottleneck, not the engine.
- Tiered work: (1) every pointer move: `setback_flat` only (envelope outline). (2) on pointer-up or after ~150 ms idle: `designs_json` (45-80 ms). (3) while dragging, if designs must stay live, use a 2 m raster cell.
- Return geometry as typed arrays; build Three.js `BufferGeometry` from them off the engine thread where possible.
- MapLibre: use a custom layer or convert the local-frame metres back to lon/lat for GeoJSON `fill-extrusion` (the extrusion layer supports a single `base`/`height` per feature, so one feature per floor works for stepped shapes). MapLibre doc not read in this research (UNVERIFIED).

### 6.4 Cloudflare

Browser-side wasm needs nothing from the Worker: ship the .wasm as a static asset (Workers Static Assets / Pages) and the file is fetched by the user's browser. If you later want the engine on the server inside a Worker, Workers allow importing a precompiled `.wasm` module but forbid runtime compilation from bytes (`WebAssembly.compile` of arbitrary bytes is blocked; UNVERIFIED current status), and there are script size limits (the free plan number I remember is 3 MB compressed, paid 10 MB; UNVERIFIED, see Cloudflare limits page). At 72 KB gzip we are far below. Recommendation: client-only for this build.

---------------------------------------------------------------------

## 7. Recommended algorithm per step (summary for the build plan)

1. Input: draw polygon in map (lon/lat) -> `proj4rs` UTM 47N -> subtract origin -> CCW ring + per-edge setback array -> validate (simple polygon, area, no near-duplicate vertices).
2. Setback: strips + vertex discs minus via i_overlay, MultiPolygon out (1.2). Empty result -> message.
3. Height envelope: planar rule `h = min(Hmax, k(w+s))`, mesh by split + earcut + lift, plus per-floor half-plane clipping (3.1).
4. Massing: oriented raster max-rectangle with exact verify, three recipes A/B/C, floor-by-floor stack to FAR and height (4).
5. Checks: inside envelope (area difference), per-vertex height, per-vertex distance to each edge, FAR, coverage, open space ratio, GFA = sum(floors); display pass/fail per check.
6. Test: proptest suite above, run natively in CI; one node smoke test against the wasm.
7. Ship: wasm-bindgen web target in a Web Worker; typed arrays on the hot path.

---------------------------------------------------------------------

## 8. Sources (URLs; every one returned HTTP 200 on 2026-12-04, which proves the page exists, not that I read all of it)

Crate docs and repos I used or compiled:
- i_overlay 9.2.1: https://docs.rs/i_overlay/9.2.1/i_overlay/ , https://github.com/iShape-Rust/iOverlay (API read from the crate source in ~/.cargo registry)
- geo 0.34.0: https://docs.rs/geo/0.34.0/geo/ , GeodesicArea: https://docs.rs/geo/0.34.0/geo/algorithm/geodesic_area/trait.GeodesicArea.html
- geo-buffer 0.2.0: https://docs.rs/geo-buffer/0.2.0/geo_buffer/ , https://github.com/1011-git/geo-buffer (signatures read from source)
- cavalier_contours 0.9.0: https://docs.rs/cavalier_contours/0.9.0/cavalier_contours/ , https://github.com/jbuckmccready/cavalier_contours
- proj4rs 0.3.1: https://docs.rs/proj4rs/0.3.1/proj4rs/ , https://github.com/3liz/proj4rs
- earcutr 0.5.0: https://docs.rs/earcutr/0.5.0/earcutr/ , https://github.com/donbright/earcutr ; original earcut: https://github.com/mapbox/earcut
- spade 2.15.1: https://docs.rs/spade/2.15.1/spade/ , https://github.com/Stoeoef/spade
- lyon_tessellation 1.0.23: https://docs.rs/lyon_tessellation/1.0.23/lyon_tessellation/
- proptest 1.12.0: https://docs.rs/proptest/1.12.0/proptest/
- wasm-bindgen: https://github.com/rustwasm/wasm-bindgen , deployment guide https://rustwasm.github.io/docs/wasm-bindgen/reference/deployment.html ; wasm-pack https://github.com/rustwasm/wasm-pack ; binaryen (wasm-opt) https://github.com/WebAssembly/binaryen
- Cargo profiles: https://doc.rust-lang.org/cargo/reference/profiles.html
- Straight skeleton background: https://en.wikipedia.org/wiki/Straight_skeleton (the underlying papers, Aichholzer et al. 1995 and Felkel and Obdrzalek 1998, are cited from memory: UNVERIFIED)
- EPSG:32647 definition: https://epsg.io/32647
- Web Workers: https://developer.mozilla.org/en-US/docs/Web/API/Web_Workers_API/Using_web_workers
- Cloudflare wasm and limits: https://developers.cloudflare.com/workers/runtime-apis/webassembly/ , https://developers.cloudflare.com/workers/platform/limits/ ; OpenNext for Cloudflare: https://opennext.js.org/cloudflare

Crate versions that compiled (from Cargo.lock): geo 0.34.0 (plus geo 0.24.1 pulled in by geo-buffer), i_overlay 9.2.1 (i_shape 5.0.0, i_float 5.0.0), geo-buffer 0.2.0, cavalier_contours 0.9.0, proj4rs 0.3.1, earcutr 0.5.0, spade 2.15.1, lyon_tessellation 1.0.23, proptest 1.12.0, wasm-bindgen 0.2.130, geographiclib-rs 0.2.7. rustc 1.95.0.

---------------------------------------------------------------------

## 9. Unverified / needs a human

1. Setback semantics: should "distance to boundary" be Euclidean (what I built, conservative round corners) or mitred offset lines? And is the setback measured from the plot line or from a road widening line / road centre? A planner or the regulations track must confirm.
2. Height rule semantics: I modelled `h = k * (distance from the opposite road edge)` with a flat plane. Real Bangkok rules (which edge, which road, 2:1 slope measured how, adjacent-road exceptions, effect of the roof level) are not verified here.
3. FAR, open space ratio and coverage definitions (what counts toward GFA: parking, balconies, cores, mechanical floors; OSR defined on plot or on floor area) are placeholders. The GFA in the spike is simply the sum of floor-plate polygon areas.
4. Whether `i_overlay` float results stay robust for tens of thousands of random cases; only 300 cases per property were run, with star-shaped polygons only (no deep concavities or holes).
5. Polygon validity checking (self-intersection) and min-width sliver filtering are described but NOT implemented.
6. Partial top floor to hit FAR exactly: described, not implemented.
7. Raster search is O(nx^2 ny) in the spike (fast enough at about 50 ms, but replace with the O(nx ny) histogram stack); wasm timing was measured once on node, not in browsers (Safari/Firefox untested).
8. Next.js integration (Turbopack vs webpack, OpenNext on Cloudflare, Worker + wasm URL handling) was NOT tested; only node `initSync` was. wasm-opt gains (usually 10 to 20 % smaller; my estimate) not measured. Add `serde_json`, `proj4rs` or `geo` and the size will grow: not measured.
9. MapLibre `fill-extrusion` per-floor strategy and any projection-origin handling in a custom 3D layer: not read, not tested.
10. Status of the rustwasm organisation / wasm-pack (reported archived in 2025) and the Cloudflare module size and runtime-compile limits: from memory, check the live docs.
11. The cited papers (Aichholzer 1995, Felkel and Obdrzalek 1998, Naamad/Lee/Hsu 1984, Daniels/Milenkovic/Roth 1997) were cited from memory without opening them.
12. The spike's `setback()` has a leftover `ccw()` call that would reverse the ring without reordering `d` if a clockwise ring were passed (an assertion rejects that input today). Fix when productionising.
