# Implementation notes

What is built, where the code is, how it works, how it is tested, and what it does not do yet.
Updated with every build-order item in `PROGRESS.md`. Plain-language "why" for each judgement call is in `DECISIONS.md`. Independent audits are in `docs/audits/`.

## 1. Engine (`crates/engine`, Rust)

Pure functions, no I/O. Input is a plot in local metres plus what lies beyond each edge (neighbour or a road with an id and a width) and the zone (FAR, OSR). Output is, for each building height class, the setbacks, the buildable footprint, the 3D height limit and the floor area and open space caps.

| Module | Job |
|---|---|
| `frame.rs` | Longitude and latitude to local metres around the plot (WGS84 tangent plane, under 1 mm error at plot scale) |
| `validate.rs` | Plot checks: 3 to 24 corners, finite, no edge under 5 cm, no self-intersection (including touching and fold-backs), area at least 100 m², optional demo-area bounds. Reorients to counter-clockwise and keeps `edge_src` so per-edge inputs follow |
| `rules.rs` | Every rule value with its research id. Height classes Low (up to 9 m), Mid (under 23 m, capped at 22.99 m), High (23 m or more, or 10,000 m² or more) |
| `setback.rs` | Per-edge setback region: plot minus a band on both sides of each edge and discs at each corner (so exactly the points closer than the setback to that edge), minus 4 m corner chamfers where two roads meet under 135 degrees |
| `envelope.rs` | Height limit = lowest of the road planes (2 x distance to the far side of the road, floored at 2 x road width) and the class cap. A narrower road at a corner is switched off within 60 m of the wider road (`Beyond`) and applies again past it. `slice(z)` gives the exact floor plate allowed at height z. `cells()` splits the footprint into pieces with one planar roof each |
| `caps.rs` | Max floor area = FAR x plot area (FAR at most 10 for high-rise), and by class: Low and Mid stay under 10,000 m² (extra-large), High at most 30,000 m² unless an 18 m road. Open space needed = the larger of OSR x floor area and 30% of the plot. Half of it permeable |
| `mesh.rs` | Exact triangle mesh of the allowed space: planar roof per cell, walls split wherever the governing limit changes |
| `lib.rs` | `analyse(site, bounds)`: runs the pipeline, picks road planes (wider road at corners and within 60 m), checks high-rise access (longest continuous frontage on one road where every edge is 10 m or wider, at least 12 m), returns warnings |

Rules in force: road setbacks S-02 to S-04 plus BMA 55 all-round space, neighbour setbacks S-06, S-07, S-10, height plane H-02 to H-04, chamfer S-05, high-rise access T-03, high-rise FAR ceiling T-05, open space O-01 and O-03, zoning FAR, OSR and permeable share.

**Tests.** `cargo test -p engine --release`
- `tests/rules.rs`, 30 tests (4 added from the audit): each rule worked by hand (setback tables, rectangle footprints, dumbbell split, chamfer area, single road plane, wider-road corner, far-apart roads, narrow soi and short frontage blocking high-rise, clockwise input mapping, caps, local frame scale, mesh roof area).
- `tests/props.rs`, 2 property tests on random star-shaped (often concave) plots with random roads: the setback region is inside the plot, every corner of it respects every edge distance, every comfortably legal point is kept; envelope slices shrink with height, stay in the footprint and never exceed the height limit; mesh roof area equals footprint area and no vertex is above the limit. Run with `PROPTEST_CASES=5000` before a release (passes).
- Speed: `cargo run -p engine --release --example timing`. 0.19 ms for a full analysis and three meshes of an L-shaped corner plot (budget 2 ms).

**Known limits.**
- The plot boundary is taken as the road edge; road width means distance to the far side.
- One road id per road; edges with the same id share a width (the largest given).
- Same-plot building spacing (S-11, S-12), parking, unit counts and the condo size gate in ย.7 are not in the engine yet (they belong to designs, item 8).

## 2. Browser bridge (`crates/engine-wasm`, `web/public/engine`, `web/src/lib/engine.ts`)

- `engine-wasm` exposes `analyse_json(input) -> output`, both JSON strings. Input takes the plot in longitude and latitude; the bridge picks the plot centre as origin and returns everything in metres plus the `frame` to convert back (`toLonLat` in `engine.ts`).
- Build: `cd web && npm run engine:build` (runs `scripts/build_engine_wasm.sh`, wasm-bindgen 0.2.130, web target). Output in `web/public/engine/` is committed, so a web deploy needs no Rust toolchain. Size 138 KB gzipped (budget 300 KB).
- `worker.js` is a module Web Worker served as a static asset (no bundler wasm setup). `engine.ts` gives typed results, `analyse()` returning a promise, and `createLiveAnalyser()`, which keeps only the newest input while a call is running so dragging never queues up stale work.
- Errors come back as `{ ok: false, error: { code, ... } }` with the same codes as `PlotError`.
- Live check page: `/engine-check` (sample 40 x 30 m plot on a 24 m road). The time shown there (about 5 to 10 ms) includes worker messaging, JSON in and out, and the first-call warm-up of the wasm. The engine itself is about 0.2 ms; JSON will be trimmed when the map sends updates on every pointer move.

## 3. Web app shell (`web/`)

- Next.js 16.4.5 on Cloudflare Workers through OpenNext. shadcn components only, looks set by tokens in `web/src/app/globals.css`.
- Layout (founder decision, 2026-12-04): the grey frame with its thin border and rounded white panels runs to the screen edges. No side hatch pattern, no side gutter.
- Deploy: `cd web && npm run deploy`. It deletes `.next` and `.open-next` first, because a cached build once shipped old CSS.

## 4. Map (`web/src/components/map`, `scripts/compact_bma.py`)

- Home page is a full-size MapLibre GL JS map of Thonglor and Ekkamai in one white panel inside the grey frame. Starts top-down (pitch 0) on the demo area; the camera cannot leave the area plus about 450 m. Drag with the right mouse button or two fingers to tilt and turn; the compass button resets.
- **Layers** (ids are stable, later features can rely on them): `bma-buildings` (fill-extrusion, height from `h` in metres, `est = 1` when the height was missing and 9 m is used), `bma-roads` (thin centrelines, properties `name` and `width` = right-of-way in metres, feature id = index), `bma-zones` (dashed outlines, properties `zone`, `subzone`, `far`, `osr`), `bma-zones-label` (one label per zone). Sources have the same ids as their layers.
- **Base map**: OpenFreeMap Positron (no key), recoloured to greys in `base-style.ts`; dark mode inverts the greys in place. Attribution shows OpenFreeMap, OpenMapTiles, OpenStreetMap and the BMA.
- **Edges** fade and blur (`.map-stage` rules in `globals.css`): a mask on the canvas plus a blurred overlay at the edges. Controls and attribution sit above it.
- **Using the map from another feature**: wrap in `<MapProvider>` (the home page does) and call `useMap()` from `@/components/map`. It returns `null` until the map has loaded with the BMA layers, then the MapLibre `Map`. Add sources, layers or a custom 3D layer to it; theme changes recolour in place and do not remove them. `DEMO_BBOX` and `LAYER` are exported too. In development the map is also on `window.__gmMap`.
- **Data**: `python3 -I scripts/compact_bma.py` regenerates `buildings.bin.json` (900 KB, 350 KB gzipped), `roads.min.geojson` (155 KB, 32 KB gzipped) and `zones.min.geojson` (44 KB) from the original BMA files, which are kept. Format notes are in the script header; the decoder is `decode-buildings.ts`.
- **Speed**: MapLibre is a separate chunk loaded after first paint. Rotating at pitch 60 over all 14,712 buildings ran at 60 fps (worst frame 19 ms) at 1440 x 900 and 390 x 844 on an M4 laptop in Chromium.
- **Not yet**: no drawing tools, no road popover, no theme toggle on the page (it follows the system setting).

## 5. 3D layer (`web/src/components/scene`)

- **What it does.** Draws engine meshes (the allowed space now, designs later) in 3D in their true place among the BMA buildings, hidden correctly behind taller buildings. One MapLibre custom layer, `gm-scene`, with one Three.js renderer on the map's own WebGL context (`renderingMode: "3d"`, shared depth). Three.js (0.187.0, about 133 KB gzipped) is loaded with a dynamic import only when the first mesh is shown.
- **Using it** (inside `<MapProvider>`, nothing appears in the DOM):
  - `<EnvelopeLayer analysis visibleClass highlight? style? showPlot? />`. `analysis` is the engine result (pass a new one on every pointer move). `visibleClass` is `"low" | "mid" | "high"`, an array of them, or `null`. `highlight` is `"roof" | "walls" | "steps" | { triangles }`, for all classes or per class (`{ high: "steps" }`). `style` overrides per class (for example a fainter ghost of another class). `showPlot` (default true) draws the plot outline and its road edges as MapLibre lines.
  - `<MeshLayer frame mesh visible? look? highlight? style? />` for any engine-style mesh: `positions` in local metres (x east, y north, z up) around `frame`, `indices`, `top_indices` (the first part is the roof, 0 if none). `look` is `"volume"` (translucent fill and crisp edges, the allowed space) or `"solid"` (opaque, for designs). Designs can use one `MeshLayer` per part (floors, core, glass), each with its own `style.color`.
  - `<PlotOutlineLayer analysis visible? />` on its own; layer ids in `PLOT_LAYER`.
- **Placement.** The frame origin goes through `MercatorCoordinate.fromLngLat`; x and y use the frame's metres per degree, z uses `meterInMercatorCoordinateUnits()`. MapLibre's matrix times the origin matrix is multiplied in float64 on the CPU, so the GPU only sees metres near the plot.
- **Live updates.** Each mesh keeps its `BufferGeometry` and typed arrays; an update copies the new numbers in, reorders the triangles into roof, walls and highlighted groups, recomputes the outline and crease edges, and asks the map for one repaint. Buffers grow by doubling, so a drag does not allocate GPU memory. Everything is freed on unmount.
- **Look.** Translucent fill (roof a little stronger than walls), flat shading from screen derivatives so triangle winding does not matter, 1 px edges. Colours come from `--scene-ink`, `--scene-solid` and `--scene-accent` in `globals.css` and follow light and dark mode.
- **Check page.** `/scene-check`: a 40 x 50 m plot on Thonglor (24 m road) and a 40 x 110 m corner plot with a 6 m soi, tabs for the class, a "Height steps" highlight, a "Plot check" kerb drawn by the 3D layer over the MapLibre outline, and a "Live test" that changes the plot depth every frame through `createLiveAnalyser`.
- **Speed.** Live test in Chromium on an M4 laptop at 1440 x 900, dev build: 60 fps, worst frame 17 ms, 60 engine results drawn a second.
- **Not yet.** No shadows. Edges are 1 px WebGL lines (no thick lines). The mesh is not pickable (no hover or click on faces). Only the mercator projection is supported (the map does not use globe).

## Audits

| Date | Scope | Auditor | Result |
|---|---|---|---|
| 2026-12-04 | Engine, wasm bridge, worker | Codex gpt-6-sol, medium | 7 findings, all confirmed and fixed with regression tests; 1 more found while fixing. See `docs/audits/2026-12-04-engine-codex.md` |
