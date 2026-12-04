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
| `envelope.rs` | Height limit = lowest of the road planes (2 x distance to the far side of the road, floored at 2 x road width) and the class cap. A narrower road at a corner is switched off for 60 m along the narrower road from the corner (a line square to the narrow edge, `Beyond`) and applies again past it; two near-parallel roads within 60 m use a line 60 m in from the wider road. A `Beyond` line past the sixth is dropped and its plane then applies everywhere (safe side). `slice(z)` gives the exact floor plate allowed at height z. `cells()` splits the footprint into pieces with one planar roof each |
| `caps.rs` | Max floor area = FAR x plot area (FAR at most 10 for high-rise), and by class: Low and Mid stay under 10,000 m² (extra-large), High at most 30,000 m² unless an 18 m road. Open space needed = the larger of OSR x floor area and 30% of the plot. Half of it permeable |
| `mesh.rs` | Exact triangle mesh of the allowed space: planar roof per cell, walls split wherever the governing limit changes |
| `lib.rs` | `analyse(site, bounds)`: runs the pipeline, picks road planes (wider road at corners and within 60 m), checks high-rise access (longest continuous frontage on one road where every edge is 10 m or wider, at least 12 m; an edge with a `frontage` under its length counts only that many metres and does not join its neighbours), returns warnings |

Rules in force: road setbacks S-02 to S-04 plus BMA 55 all-round space, neighbour setbacks S-06, S-07, S-10, height plane H-02 to H-04, chamfer S-05, high-rise access T-03, high-rise FAR ceiling T-05, open space O-01 and O-03, zoning FAR, OSR and permeable share.

**Tests.** `cargo test -p engine --release`
- `tests/audit_designs_site.rs`, 6 tests from the designs and site audit (unrounded 10,000 m² gate, partial frontage and its JSON, 45 degree corner, off-grid rectangle, 1,500 m plot under 200 ms).
- `tests/rules.rs`, 30 tests (4 added from the audit): each rule worked by hand (setback tables, rectangle footprints, dumbbell split, chamfer area, single road plane, wider-road corner, far-apart roads, narrow soi and short frontage blocking high-rise, clockwise input mapping, caps, local frame scale, mesh roof area).
- `tests/props.rs`, 2 property tests on random star-shaped (often concave) plots with random roads: the setback region is inside the plot, every corner of it respects every edge distance, every comfortably legal point is kept; envelope slices shrink with height, stay in the footprint and never exceed the height limit; mesh roof area equals footprint area and no vertex is above the limit. Run with `PROPTEST_CASES=5000` before a release (passes).
- Speed: `cargo run -p engine --release --example timing`. 0.19 ms for a full analysis and three meshes of an L-shaped corner plot (budget 2 ms).

**Known limits.**
- The plot boundary is taken as the road edge; road width means distance to the far side.
- One road id per road; edges with the same id share a width (the largest given).
- Same-plot building spacing (S-11, S-12) is not modelled. Parking, unit counts and the condo size gate in ย.7 are in the designs (section 8).

## 2. Browser bridge (`crates/engine-wasm`, `web/public/engine`, `web/src/lib/engine.ts`)

- `engine-wasm` exposes `analyse_json(input) -> output` and `designs_json(input) -> output` (section 8), all JSON strings. Input takes the plot in longitude and latitude; the bridge picks the plot centre as origin and returns everything in metres plus the `frame` to convert back (`toLonLat` in `engine.ts`).
- Build: `cd web && npm run engine:build` (runs `scripts/build_engine_wasm.sh`, wasm-bindgen 0.2.130, web target). Output in `web/public/engine/` is committed, so a web deploy needs no Rust toolchain. Size 197 KB gzipped with designs and the site lookup (budget 300 KB).
- Build: `cd web && npm run engine:build` (runs `scripts/build_engine_wasm.sh`, wasm-bindgen 0.2.130, web target). Output in `web/public/engine/` is committed, so a web deploy needs no Rust toolchain. Size 167 KB gzipped with designs (budget 300 KB).
- `worker.js` is a module Web Worker served as a static asset (no bundler wasm setup). `engine.ts` gives typed results, `analyse()` returning a promise, and `createLiveAnalyser()`, which keeps only the newest input while a call is running so dragging never queues up stale work.
- Errors come back as `{ ok: false, error: { code, ... } }` with the same codes as `PlotError`.
- Edges: `{ kind: "neighbour" }` or `{ kind: "road", road, width, frontage? }`. `frontage` (optional, metres) is how much of the edge actually runs along the road, as one stretch; left out means the whole edge, so older inputs work unchanged. `site::Site::engine_edges` fills it from the matched coverage when it is under the edge length. Only high-rise access (T-03) uses it.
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

## 5. Plot drawing (`web/src/components/draw`)

- Terra Draw 1.40.0 with its MapLibre adapter 1.5.0 (pinned). Pen tool (click corners, click the first corner to finish), presets (rectangle 40 x 30 m, L shape 44 x 44 m with a 22 m notch, trapezoid 44 and 28 m by 32 m) placed at the map centre with a zoom to the plot, then the shape controls below.
- One plot at a time: finishing a new outline replaces the old one.
- Blocked while drawing or editing, with a live message: outlines that cross themselves and more than 24 corners. Everything else the engine checks (minimum 100 m², very short edges) is reported in plain words from the engine result (`messages.ts`).
- State: `PlotProvider` holds the corners (lon, lat), what lies beyond each edge, and the zone. `AnalysisProvider` runs the engine once per change with the newest-input-wins analyser and shares the result with every panel (`useLiveAnalysisContext`).
- Presets are rounded to 8 decimals (about 1 mm) because Terra Draw refuses coordinates with more than 9.
- Floating panels sit in `.map-overlay` (global rule in `globals.css`): top left on desktop, along the top on phones clear of the map buttons.
- Tested in the browser: each preset gives its exact area (1,200, 1,452 and 1,152 m²), pen drawing replaces the plot, a crossing click is refused with the message, phone width works.
- Roads and zone are found automatically (section 9); the zone falls back to ย.9 only outside the zone data.
### Workspace UI (4 Dec evening, founder feedback)

- Left tool rail (top left, like Canva): icons only, labels slide out on hover with a fine pointer or on keyboard focus. Select and edit, Draw, Rectangle, L shape, Trapezoid, Clear, light and dark switch.
- Selected plot gets a small action bar above it and handles on it: see "Shape controls" below.
- Status is one quiet line at the bottom centre (drawing hint, problem, or plot area). The rules panel sits on the right.
- Map view: isometric by default (pitch 55, bearing -17 so the main sois run up the screen, 12 degree lens so walls stay near parallel). A 3D or top view button sits under the map buttons; the compass resets north only and keeps the tilt. Ctrl or Cmd + drag tilts and rotates, Safari two-finger rotate turns the view, Option + two-finger scroll rotates and tilts in any browser. Bearing is unbounded so the view turns a full 360.
- The map edge fades into `--map-edge` (grey in light mode, near black in dark).

### Shape controls (4 Dec night, founder feedback: "like Canva or Figma")

Files: `geometry.ts` (local metres, frame box, rotate, scale), `use-transform-gestures.ts` (pointer gestures), `transform-overlay.tsx` (the handles), `plot-actions.tsx` (the bar), styles under "handles on the selected plot" in `globals.css`. `rotate.ts` is folded into `geometry.ts`.

- Terra Draw now only draws (pen), renders and selects the plot. Everything else is an HTML overlay placed with `map.project`, written through `setOutline` (same validation as drawing), so the outline still has one home and the engine, rules panel and 3D envelope get every change live.
- **Frame.** A thin frame in the plot's own orientation, 16 px off the plot (22 px on touch). Orientation is the smallest-area rectangle when the plot appears, then it only changes by rotating. A badge under it shows the size, for example "40.0 × 30.0 m".
- **Size.** Square handles on the frame. Corners scale evenly (Shift frees the proportions), sides stretch one way (Shift keeps proportions), Alt scales about the centre. All in local metres with the engine's frame formula.
- **Rotate.** Just outside each frame corner the cursor becomes a rotate arrow; dragging turns the plot about the frame centre, measured on the ground. Shift snaps to 15 degrees. The badge shows the angle while turning. The bar keeps the 15 degree buttons.
- **Corners.** Round dot on every corner with a 28 px hit area (40 px on touch), highlight on hover. Dragging moves only that corner and it rests where released; the two edges beside it show their lengths while dragging. Smaller dot mid edge pulls out a new corner. Click or tap a corner to pick it, then "Delete corner" in the bar, or Delete, or right click.
- **Move.** Drag inside the plot. 6 px before it starts, so a click never nudges; once moving, the plot stays under the pointer.
- **Exact numbers.** Width, depth and angle boxes in the bar (640 px and wider), applied on Enter or on leaving the box.
- **Tested in the browser** with scripted pointer events on the real handles, at three views (tilt 55 turn -17, flat turn 40, tilt 60 turn 130), mouse and touch pointer types:
  - Rectangle 40 x 30 scaled 2x from a frame corner: 80.0 x 60.0 m, status 4,800 m² (4x), opposite corner did not move at all.
  - Side handle +10 m: 90.0 x 60.0. Shift on a corner, +10 m one way: 90.0 x 70.0.
  - Rotate a quarter turn: edge lengths 90 and 70 before and after (within 2 mm), area unchanged. Shift rotate lands on a multiple of 15.
  - Corner dragged by (37, -23) px, grabbed off centre: rests within 0.02 px of the release point, the other corners unchanged to the last digit, no change 400 ms later.
  - Click on a corner or on the plot without moving: outline identical. Drag inside by (80, -50) px: the grabbed point moved (80.0, -50.0) px, edges still 40 and 30.
  - Mid edge drag: 5 corners, new corner within 0.01 px of release. Delete corner from the bar: back to the exact starting outline. Right click stops at 3 corners.
  - Corner dragged across the far edge: stays at the last allowed place, status says the outline cannot cross itself, clears on release.
  - Fields: 55.5 and 20 give 55.5 x 20.0 m and 1,110 m²; angle 30 turns it; letters are ignored.
  - 390 px wide with touch events: corner within 0.01 px, scale and the bar's drag-to-rotate work, the bar fits.
- Not yet: handles are not reachable by keyboard alone (the number boxes and rotate buttons are).

### Undo, redo and keys (5 Dec)

Files: `use-plot-history.ts` (the history), `use-plot-shortcuts.ts` (every plot key, one keydown handler), `restore` in `use-plot-drawing.ts`.

- **What is remembered.** Outline, edge overrides (road or neighbour, widths), zone override and entry side, plus the frame angle so undoing a rotation turns the frame back. Last 50 steps.
- **One step per finished action.** The history watches the plot state, so every edit counts wherever it comes from: preset, pen plot, clear or delete, rotate buttons, typed W, D and Angle, delete corner, road and neighbour switches, width, entry side. A drag (move, corner, new corner, scale, rotate) holds the history from its first movement and lets go on release, so it is one step. Repeats of the same outline (Terra Draw echoing it back, within the 8 decimal rounding) are not steps. A new pen plot sets its outline in the same update as the reset of the old edits, so it is one step too.
- **Undo and redo** put the snapshot back through Terra Draw: `setOutline` when the plot is there, a fresh feature when the plot was deleted, `clear` when the snapshot has no plot. Undo leaves the pen if it is out. A new action clears redo.
- **Buttons.** Undo and Redo at the start of the plot bar, and in the left rail (so redo still works after undoing a plot away, when the bar is gone). Disabled when there is nothing to undo or redo, and during a drag.
- **Keys.** Cmd or Ctrl + Z undo; Cmd or Ctrl + Shift + Z and Ctrl + Y redo. Delete or Backspace removes the picked corner, or else the selected plot. Escape lets go of the picked corner, or else of the plot (Terra Draw's own Escape is off). All ignored while typing in a field or inside a popover, which keep their own keys.
- **Tested in the browser** (scripted, port 3627): Rectangle, rotate left twice, undo twice gives the exact starting outline and angle 0, redo once gives the first rotation and angle -15. A 7 frame corner drag undoes in one step. Typed width 55 undoes to 40 and redoes. Road switch on edge 1 undoes and redoes. Delete and Backspace remove the plot and Cmd + Z brings it back. Backspace and Cmd + Z inside the W box leave the plot alone. Pen plot over a rectangle undoes to the rectangle and redoes to the pen plot. Six undos from six actions reach no plot.

### Phones (5 Dec, R10)

Screens up to 639 px wide (`PHONE_QUERY` in `web/src/lib/use-media.ts`, the same width as the CSS). Desktop is unchanged: a 1440x900 screenshot of the same state matches main pixel for pixel. All styling is one block at the end of `globals.css`; no shadcn component was restyled.

- **Panels are a bottom sheet.** Rules and Designs sit as two folded bars at the bottom (Designs first). Tapping a bar, or swiping up on it, opens that panel up to 70% of the map with its own scroll (the header stays put); tapping or swiping down folds it. One open at a time. On phones the panels always start folded and their state is not saved, so the desktop memory in `localStorage` is left alone (`usePanelOpen` in `components/panels`). No modal: the map above the sheet still pans, zooms and edits.
- **Status line rides on top of the sheet.** On phones `PlotStatus` renders as the first row of `.map-overlay`, so it always sits just above the bars. `useSheetHeight` in `plot-workspace.tsx` measures the sheet (status included), sets `--sheet-h` on the map panel (the attribution sits above it) and passes the height as `inset` to the plot bar and the zone chip, which stay above the sheet.
- **Tool rail is a row at the top**, 40 px buttons, labels hidden. At 390 px all nine tools fit; on narrower phones the row scrolls sideways. The map's zoom buttons are hidden (pinch zooms); the compass and the 3D or top switch move under the row at 40 px. The terms note moves to the top left under the row.
- **Plot bar** is icons only (Delete plot keeps an aria label), every button 40 px. W, D and Angle boxes stay hidden on phones, the drag-to-rotate button stays. While a panel is open, the plot bar and zone chip step aside; the handles stay.
- **Zone chip** goes under the plot bar while it fits above the sheet, otherwise just above the bar.
- **Touch targets.** Road labels keep their look and get an unseen 40 px tap area; entry side buttons are 40 px. Corner, midpoint, scale and rotate handles already had finger sized hit areas (`pointer: coarse`).
- **Copy.** The empty state says "pick a shape above" on phones; with a finger the pen hint says "Tap to add corners".
- **Tested at 390x844** (own browse instance, port 3657 dev server): Rectangle on Thonglor, rules open and scroll inside, designs open (rules folds), pick B, fold, nothing overlaps. Touch pointer events (scripted, `pointerType: "touch"`): corner drag moves one corner, a drag inside the plot moves it, a tap outside deselects and a tap inside selects again, swipe up and down on a bar opens and folds it (a click right after a swipe is ignored). Two finger map gestures are MapLibre's own and the second finger still cancels a plot drag (`use-transform-gestures.ts`).

## 6. Site data (`crates/site`, Rust)

Turns a drawn plot (longitude and latitude) into the engine's inputs from the official BMA extract, so the user only draws. No file access; the caller passes the GeoJSON text. Builds for `wasm32-unknown-unknown`; wired into the browser through `engine-wasm` (section 9).

| Module | Job |
|---|---|
| `data.rs` | Parses `roads.geojson` (LineString or MultiLineString centrelines) and `zones.geojson` (Polygon or MultiPolygon). Thai numerals to Arabic, OSR percent to a fraction, width estimate for missing widths, joins records of one road into one road id |
| `roads.rs` | Per edge: is there a centreline parallel to it, outside it, about half the road width away, along enough of it. Each centreline segment is clipped to the stretch whose offset lies in the band before it counts. Returns road id, BMA record, name, width, whether estimated, measured offset, coverage, `frontage` (longest continuous matched stretch), angle, confidence. Also the distinct roads with their edges and matched frontage. Separately, any road centreline running more than 1 m into the plot gives a "plot overlaps road" warning, matched or not |
| `zones.rs` | Area share of the plot in each zone polygon (with holes), the governing zone (lowest FAR among every zone the plot crosses by more than a 1 mm sliver along its outline), boundary and source-conflict warnings |
| `thai.rs` | Thai digits, road-name keys |
| `lib.rs` | `SiteData::from_geojson(roads, zones)`, `SiteData::analyse(plot) -> Site`. `Site` holds edges, roads, `needs_entry_choice` (two or more roads), zone, zone shares, warnings, and converts to `engine::SiteInput` |

**Tests.** `cargo test -p site --release`
- 31 unit tests (5 from the designs and site audit: partial frontage, offset band clipping, narrower duplicate wins, road through the plot, sliver in a stricter zone): parsing and width rules, name keys, road at half width, clockwise input, too far or inside, skewed roads, partial overlap, corner plot, one road in two records, duplicate records, overlap and estimate warnings, zone share, crossing (stricter used), near boundary, same-rule sub-zones, holes, outside, ย.9-4 conflict.
- 3 property tests: a road along a random side of a random rotated rectangle is found with its width and no other side is marked; a road beyond the tolerance is never found; the result follows the corners when the start corner or winding changes.
- 7 tests on the real extract: loads 141 roads and 9 zones (16 estimated widths); a plot on Thonglor finds the 24 m road on its front edge only, zone ย.9-19 (FAR 7, OSR 4.5%) and runs through `engine::analyse` with high-rise allowed; a corner of Thonglor and Soi 23 finds both roads and asks for the entry; a lot 50 m back finds no road; a detection sweep (a plot beside every straight centreline stretch of 40 m or more, both sides, 1,606 plots) finds the right road 100% of the time at the ideal offset, 1.5 m nearer and 3 m farther, and 5.7% when set 9 m back; a zone sweep (2,548 plots on a 50 m grid) finds a zone for every plot, 74 crossing and 71 near-boundary warnings; speed 0.013 ms per plot (budget is per pointer move).

**Known limits.**
- The centreline data is the reference; plot outlines are not snapped to it. A plot drawn well into the road gets a "plot overlaps road" warning, nothing more.
- Width is the right of way of the matched record; road widening lines (planned widths) are not modelled.
- Confidence is a heuristic (coverage x angle fit x offset fit), not a probability.
- Only the ย.1 to ย.10 Regulation values are known for the source-conflict check.
## 7. 3D layer (`web/src/components/scene`)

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

## 8. Designs (`crates/engine/src/designs.rs`, `checks.rs`, `massing.rs`)

Three generated designs per plot (PRD section 5), each with a pass or fail checklist. Built from the analysis (allowed space per height class), never from pre-made shapes.

| Strategy | How it is made |
|---|---|
| A Full block | The allowed outline itself, floor by floor. If the ground footprint would leave less open space than the rules need, it is cut by a straight line parallel to the entry road (front or back, whichever gives more floor area) |
| B Slender tower | Largest clean rectangle that fits (sides 8 to 40 m, plate at most 1,200 m² and 40% of the plot), searched at four heights so it can sit deeper in the plot where the road plane allows more floors, facing the entry road unless another angle gives 3% more |
| C Podium and tower | The full-block ground plate as a podium (lobby plus 1 to 3 parking levels at 4.5 m, sized at 1 car per 120 m², 30 m² of parking floor per car), and a rectangular tower 3 m in from the podium edge, at most 60% of the podium |

- **Floors.** 3.0 m floor to floor (4.5 m podium). Each floor is the strategy's plate clipped to `Envelope::slice` at the floor's own top, so each floor follows the road planes exactly. Floors are added until the floor area cap (FAR, the class cap, the ย.5 to ย.7 size gate) or the height limit stops them; the last floor is trimmed onto the cap. Every cap, the class and every check use the exact geometric floor areas (`Floor::exact`, not sent). Reported floor areas are cut down to the 0.01 m² below, and the reported total is their sum, so the column adds up and never overstates; Low and Mid keep the exact total at least 0.01 m² under 10,000.
- **Height class.** Each strategy is generated in every allowed class (Low, Mid, High). The finished design is held to the rules of the class it falls under by its own height and floor area (23 m or 10,000 m² makes it High). The passing design with the most floor area wins; ties keep the less strict class. `generated_in` says which allowed space it came from.
- **Checklist** (`checks.rs`), each with value, limit and rule id: floor area ratio (FAR, T-05 when the high-rise ceiling bites), floor area under 10,000 m² for Low and Mid (T-02), high-rise road access (T-03, 18 m road over 30,000 m²), ย.5 to ย.7 size gate (Z-GATE), zoning open space (OSR), 30% open space (O-01, O-03 for High), room for the permeable half (PERM), road height plane on every floor vertex (H-02 or H-04), height class (H-06), setback per edge measured from every floor outline segment to that plot edge (S-02 to S-10), and inside the allowed space on every floor by boolean difference (ENV). Checks are computed from the finished floors, not from how they were made.
- **Numbers per design.** Floors (z0, z1, use, area, outline), height, floor area, FAR, ground footprint, open space and its share, open space and permeable area needed, estimated units and parking (P-01 to P-03), large building, extra-large and EIA flags (T-01, T-02, T-06), and why the stack stopped.
- **Mesh.** Floor slabs as extruded prisms (earcutr), consecutive equal floors merged into one prism, roofs first. Floor outlines are sent too, for detail level 2.
- **Rectangles** (`massing.rs`). Port of the spike's raster search, improved: a cell is free only when no plot edge passes through it (exact raster), O(n) histogram stack, angles modulo 90 degrees, then each side is grown to the exact boundary and the result is verified with a boolean difference. Each part of a region has its own grid; if nothing reaches the 8 m minimum on the grid, the search reruns one cell short and checks the minimum after growing. Bounded for huge plots: at most 400 cells across (coarser cells beyond about 280 m, refined by growing), and the scan stops at the first full 40 m (46 m for the podium search) square. `cargo run --release -p engine --example huge_plot`: 500 to 1,500 m squares about 10 ms, a 1,500 m thin L about 0.4 s.
- **Bridge.** `designs_json` in `crates/engine-wasm` (same input as `analyse_json`, plus `entry_edge` in input order and `near_station`); worker op `"designs"`; `designs()` and the `Design` types in `web/src/lib/engine.ts`. Edge indices in the output are CCW, like the analysis. `/engine-check` lists the three designs with their pass counts.

**Tests.** `cargo test -p engine --release`
- `tests/designs.rs`, 7 tests with numbers worked by hand: 40 x 30 m on a 24 m road (A 16 floors of 504 m² plus a 335.99 m² top floor = 8,399.99 m², FAR 7, 169 units, 70 cars), L-shape on a 6 m soi (Mid only, 5 floors of 1,994.99 m² under 10,000 m²; tower 24 x 40 m to 21 m), corner plot (13,999.99 m², per-edge setbacks, entry side switch), ย.7 size gate with and without a station, plots that cannot fit and their reasons, mesh merging, exact rectangle fit.
- `tests/designs_props.rs`: random star-shaped plots, roads, zones (ย.7, ย.9, ย.10), entry sides and station flags. Every design passes its own checklist, and independently: floor areas sum to the total and match their outlines, class matches height and area, floor area under the class cap (strictly when exclusive) and the zone FAR, size gate, open space, floors stacked at 3.0 or 4.5 m, every floor inside its slice, every vertex under the height limit and outside every setback, upper floors never overhang the ground floor, tower 3 m inside the podium, mesh in range. Passes at `PROPTEST_CASES=2000`.
- Speed: `cargo run -p engine --release --example timing` prints a results table for the three sample plots. All three designs: 5 to 10 ms native for typical plots, about 75 ms for the worst random plots seen; 20 to 45 ms in wasm (Node). JSON about 20 KB per plot. wasm 167 KB gzipped (budget 300 KB).

**Known limits.**
- Plates are the outline or rectangles; no L or courtyard towers, no stepped tower setbacks beyond what the road plane cuts.
- Parking is a count, not a layout; the podium checks capacity only as an estimate (`parking_capacity`). FAR counts parking floors (conservative, exclusion unverified).
- Same-plot building spacing (S-11, S-12), fire-engine access strip (T-04, S-15) and lift counts are not checked.
- Station distance is an input flag; the map does not compute it yet.
- A floor can come back as two touching pieces split along a 60 m step line (a seam inside the building, harmless; the outline is still exact).

## 9. Designs on the map (`web/src/components/designs`)

The three designs from section 8, live in the app: a carousel under the rules panel, the picked design as a solid massing on the plot, its numbers and its checklist.

- **When they run.** `DesignsProvider` calls `designs()` only when the plot has settled (PRD R9, "envelope per frame, designs on release"): on pointer release (16 ms later, so the gesture's final outline lands first), or 150 ms after the last change when no pointer is held (typed sizes, rotate buttons, keys). Inputs are compared by value, so the drawing tool writing the same outline twice does not run them twice. One run at a time, newest input wins. Mounted inside `ViewProvider` in `page.tsx`.
- **While the plot changes.** The cards keep the last numbers, dimmed, with a quiet "Updating" in the header. The solid massing hides (it was made for the old outline) and the allowed space shows at full strength, live per frame as before. On release the new designs replace the old ones in one step.
- **Carousel.** shadcn Carousel (Embla), about two cards visible with the third peeking, swipe on phones, drag or arrow keys on desktop. Each card: letter and name, height and floors, floor area and FAR used, and "11 of 11 checks" (red when any fail). A design that cannot fit says "Does not fit" and the engine's reason in plain words. Tap a card to place it, tap again to remove it.
- **Placed design.** `DesignScene` renders the allowed space (`PlotEnvelope`, faint while a design is placed) and the design mesh with `MeshLayer look="solid"` in the designs' own `frame`. Floor lines: the engine merges equal floors into one prism, so a second `MeshLayer` draws a 2 cm band around every floor outline (2 cm off the wall), with no fill and only its edges, which gives one crisp line per floor. Picking a design switches the rules panel and the allowed space to the class the design is held to.
- **Numbers and checklist.** Floors (and how many are parking), height, floor area against the cap, FAR used against the zone, open space (m², share, needed), estimated units and parking. The checklist is a shadcn Collapsible, open by default only when something fails; failing checks first, each with pass or fail, value, limit ("at least 6 m") and the rule source.
- **Phones.** Under 640 px the overlay is the bottom area; the designs card moves above the rules there, because it is the result and the rules list is long.
- **Checked** (4 Dec, dev build, Chromium, M4): numbers in the cards match `/engine-check` exactly for its sample plot (A 17 floors 51.0 m 8,368 m² FAR 7.00, B 18 floors 54.0 m, C 27 floors 87.0 m 7,089 m² FAR 5.93, all 11 of 11). Ground floor of the placed design sits 3.0 m inside every edge of a 40 x 30 m plot with 3 m setbacks (projected corners compared with the plot ring). Release to designs on screen 50 to 90 ms (engine 15 to 20 ms of that); exactly one run per release, none while held. Switching designs makes no engine call (one or two frames).
- **Dev hooks.** `window.__gmDesignsResult` (last result) and `window.__gmDesigns` (release to shown times), development only.
- **Not yet.** Entry side and the near-station flag are not passed (defaults: widest road, no station) until the roads work adds them to the plot state. No level 2 detail (glass, cores, balconies).
## 10. Roads and zone in the browser (`crates/engine-wasm/src/live.rs`, `web/src/components/site`)

The plot's roads and zone are found from the BMA data on every change and fill the engine inputs before it runs, in one worker call. The user can correct any edge.

- **Bridge.** `site_init(roads, zones)` loads the full BMA extract once (the worker fetches `/data/thonglor/roads.geojson` and `zones.geojson` beside the wasm). `live_json({ plot, overrides, zone, fallback_zone, entry })` runs `SiteData::analyse`, merges the user's choices and runs the analysis, returning `{ ok, site, input, analysis }`. `site_json(plot)` gives the lookup alone. Worker ops `"live"` and `"site"` (`repeat` for timing); TS `live()`, `siteLookup()`, `createLiveSite()` and the `Site`, `ResolvedInput`, `EdgeInfo` types in `engine.ts`.
- **Merging.** Per edge: the user's edge if set (a width edit on a detected road keeps the detected edge and changes only its width), else the detected road from `Site::engine_edges()`, else a neighbour. Zone: the user's, else the BMA zone (`engine_zone()`), else the fallback. Entry: the user's pick if it is a road edge, else the engine's `default_entry` mapped to input order. `info` says where each edge came from and whether its width is estimated.
- **State.** `usePlot()`: `ring`, `overrides`, `zoneOverride`, `entry`, `setOverrides`, `setZone`, `setEntry`, `resetEdits` (called when a new plot is drawn or placed). `useLiveAnalysisContext()`: `result`, `site`, `input` (pass to `designs()`), `ms`, `failed`.
- **On the map** (`SiteOverlay`, mounted in `PlotWorkspace`). Road edges drawn as a 6 px line (`gm-site-road`), with a label (short name and width) beside each. Every edge has an invisible 18 px hit line (`gm-site-edge-hit`) and an anchor button (keyboard reachable). Clicking a label or an edge opens a Popover: name, a road or neighbour switch, the width (editable, Estimated tag), the setback and the height at the building line for the class in the rules panel, and "Use map data" to undo. Under the plot: the zone chip (for example "ย.9-19 · FAR 7") and, when two or more roads touch the plot, an "Entry on" toggle, one per road, default the widest.
- **Status and rules.** Site warnings in plain words through the status line (`messages.ts`, `statusMessage`), filtered by what the user set. Rules rows show the sub-zone, the road that governs the height (name and width), and an Estimated badge on height, road setback and high-rise access when the width was estimated.

**Tests.** `cargo test -p engine-wasm --release`: 5 tests on the real extract (Thonglor plot finds the 24 m road on edge 0, zone ย.9-19, FAR 7, high-rise allowed; user width, hand-marked road and entry win; a turned-off road gives no entry; a hand-set zone wins; outside the data uses the fallback; a two-corner plot still answers; `site_json`).

**Checked in the browser** (dev server, Chromium, scripted pen clicks):
- 30 x 35 m on Thonglor: one road edge, สุขุมวิท 55 (ซอยทองหล่อ) 24 m, zone ย.9-19 FAR 7 (open space 4.5%), High-rise tab on, height up to 106.02 m, popover front setback 6 m and 60 m at the building line (2 x (24 + 6)).
- Corner of Thonglor and Soi Thonglor 23 (25 x 30 m): two road edges, 24 m and 6 m, "Entry on" with both, default Thonglor; picking the soi sticks. Height note says the wider road governs (96 m).
- Back lot 50 m behind Thonglor: no road edge, status "No road found along this plot, tap an edge to mark one", High-rise off. Marking an edge from the map gives a 6 m Estimated road (3 m setback, 18 m at the building line); typing 12 m clears the tag, turns High-rise on (6 m, 36 m). Kept after a rotate, cleared by drawing a new plot.
- Timing: lookup 0.18 ms per call in the worker (2,000 runs, JSON in and out), live call 1.5 ms median against 1.3 ms for the analysis alone, data load 40 ms once.

**Known limits.**
- On phones the rules sheet covers the lower half of the map; the zone chip and entry choice under the plot can sit beneath it until the map is panned.
- Popovers stay where they opened while the map moves (they close on the next press outside).
- Road labels use the Thai official name; no English names in the BMA data.
- No zone picker in the UI yet (`setZone` exists).

## 11. Rule toggles (`analyse_with`, `web/src/components/rules/rule-toggles.tsx`)

PRD R3 and R7: switch a rule off and the 3D allowed space recomputes live without it, so the user sees what that rule takes away.

- **Engine.** `analyse_with(input, bounds, &RuleSet)`; `analyse` is `analyse_with` with `RuleSet::default()` (every rule on). Rules (`EnvelopeRule`, JSON snake_case): `road_setback` (S-02 to S-04, S-09, S-10 on road edges, set to 0), `neighbour_setback` (S-06, S-07, S-10, set to 0), `corner_cut` (S-05 chamfer), `road_plane` (H-02 to H-04 planes), `height_cap` (9 m, under 23 m). Validation, high-rise access, floor area and open space caps do not change. When no height rule is left (High with `road_plane` off, or Low and Mid with both height rules off) the space gets one flat `no_limit` limit at 1.5 times the full-rules top, at least 20 m above it (`OPEN_SKY_RATIO`, `OPEN_SKY_MIN`), so it can be drawn. `full_top(env)` is the top of the mesh (high side of an H-04 step).
- **Bridge.** Optional `disabled_rules: EnvelopeRule[]` on `live_json` and `analyse_json` input, default none. `designs_json` clears it, and the `input` that `live_json` returns never carries it, so designs and checklists always follow every rule.
- **Web.** `ViewProvider` (`rules/view-context.tsx`) holds `off` and `setRule`, and runs a second latest-wins `live` call with `disabled_rules` while any rule is off (`explore`). The main live analysis, rules rows, designs and checklists stay on the full rules. `PlotEnvelope` draws the full allowed space as before plus `explore` in the accent colour, so the part a rule takes away shows as a blue shell around it. `RuleToggles` under the rules list: one shadcn `Switch` per rule that shapes this plot and class (road height limit and road setback with a road, size class height for Low and Mid, neighbour setback with a neighbour edge, corner cut with two road edges meeting), a line with the height and ground area without them, and "Designs always follow every rule". Switches reset when the plot is deleted (ring goes to null). Layout in `globals.css` (`.rule-toggles`).

**Tests.** `crates/engine/tests/toggles.rs`: property test (120 cases by default, `PROPTEST_CASES` overrides) that every rule on equals `analyse` byte for byte in JSON, and that each rule off alone and all off together contain the full space (footprint, six slices, height at every footprint vertex, mesh top), with the same caps and access and a finite drawn top; unit tests that each rule changes what it should, that the corner cut fills the corner, and that the rule names parse. `engine-wasm` `disabled_rules_change_only_the_allowed_space`: an empty list gives the same `live_json` reply, the returned `input` is unchanged and has no toggles, and `designs_json` gives the same designs with every rule listed. Also checked once: `analyse` output (JSON, meshes, max height) for 300 random sites is byte for byte the same as on `origin/main` before the change.

**Checked in the browser** (dev server, Chromium, 40 x 30 m rectangle on Ekkamai 19.5 m, High-rise and Under 23 m tabs): road height limit off shows the space going straight up, cut off at 160.5 m (full rules 107 m); road setback off widens it to the road edge (612 against 504 m² of ground); neighbour setback off widens it on three sides (1,020 m², up to 119 m); size class height off on Under 23 m lifts the 22.99 m box to the road plane (up to 113 m). Each switch back on restores the view (screenshots differ only in a map label). Designs A to C (60, 63, 93 m, 11 of 11 checks) are the same with rules off. Deleting the plot turns every switch back on.

**Known limits.**
- Corner cut shows whenever two road edges meet; the engine also needs both roads 3 m wide and the corner under 135 degrees, so on some corners the switch changes nothing.
- `Envelope::max_height` can report the low side of an H-04 step when overlay rounding puts the top vertex on the step line (seen with a road setback off on a narrow-road corner). Unchanged here because designs use it; the toggle tests and the no-limit ceiling use `full_top` instead.
## 12. Building type (`crates/engine/src/rules.rs`, `checks.rs`, `designs.rs`, `web/src/components/designs`)

PRD R1: the input includes a building type. Two types: Condo (the default, everything before this was a condo) and Office.

- **Engine.** `BuildingType { Condo, Office }` (serde `"condo"`, `"office"`, default condo). `analyse_as(input, bounds, type)` puts it on the `Analysis`; `analyse` is `analyse_as(.., Condo)`. Designs and checks read it from the analysis. In JSON it is `building_type` on the `analyse_json` and `designs_json` input and on the `live_json` input, echoed in `input.building_type`; left out it is condo, so old JSON reads as before.
- **What changes for an office.**

| | Condo | Office | Source |
|---|---|---|---|
| Floor to floor | 3.0 m | 4.0 m (Estimated) | Condo stated assumption; office 3.00 m clear (Reg 55 cl.22) plus about 1 m of slab and services, our assumption |
| Upper floor use | residential | office | |
| Open space floor | 30% of the plot | 10% of the plot | Reg 55 cl.33, BMA 2544 cl.52, Reg 33 cl.6 |
| Units | 75% net, 35 m² each | none | |
| Parking | 1 per unit of 60 m² or more, 1 per 120 m² for large buildings, the higher | 1 per 60 m² from 300 m², or 1 per 120 m² for large buildings, the higher | BMA 2544 cl.83(6), 84(6), 84(16) |
| Podium parking levels sized for | 1 car per 120 m² of the cap | 1 car per 60 m² | |
| Zone use check | Z-GATE, ย.5 to ย.7 over 10,000 m² needs a 30 m road or a station | Z-USE, ย.7 over 1,000 m² needs a 16 m road or a station and is never over 10,000 m²; ย.9 over 10,000 m² needs a 16 m road or a station; ย.10 the same with 12 m | City plan 2556 cl.12 to 14, 14(13), 16(10), 17(10), 36 |
| Other zones | as before | designs do not fit, "Office rules for this zone are not in the tool yet" | |
| EIA flag | 80 units or 4,000 m² | 10,000 m² (Estimated) | ONEP; office threshold is our assumption |

  The allowed space (setbacks, height planes, classes) is the same for both. The zone use limit caps the floor area the designs aim for (like the condo gate) and is also checked, so a design never passes silently over it. `checks::use_limit(analysis, near_station)` gives the limit; it is on every design (`use_limit`) and in the analysis output.
- **New fields.** Design: `building_type`, `eia_estimated`, `use_limit`; `estimates.office_area`, `estimates.parking_by_use`. Analysis: `building_type`, `use_limit`. Floor use `"office"`. Unfit code `use_not_modelled`. Podium designs whose podium alone takes the whole cap now say "The podium uses all the floor area allowed, so no tower fits above it" (seen with the 1,000 m² ย.7 office limit).
- **UI.** A shadcn Tabs at the top of the Designs panel, Condo and Office, same as the rules panel's class tabs. The type lives in `usePlot().buildingType` (kept across plots, not an undo step) and goes into the live call, so the rules panel (open space, an "Office use" row) and the designs both update on the click. Numbers list: an office has no Units row, the Floors row says "4 m floor to floor" with an Estimated tag, parking says "1 car per 60 m²", a new "Environment report" row (Estimated for offices). A card whose floor area the zone's office rule caps carries "Office limit for this zone". The folded panel reads "Office · A Full block · 96.0 m" or "Office · 3 designs, open to pick one".

**Tests.** `crates/engine/tests/building_type.rs` (7): condo output is byte for byte what origin/main gave for nine condo plots (fingerprint of the designs JSON with the new fields removed); a missing type is condo and gives the same JSON; office floors are 4 m, parking 1 per 60 m² and higher than the condo's, no units, 10% open space check, Z-USE present and Z-GATE absent; ย.9 office capped at 10,000 m² on a 12 m road, not near a station or on 24 m; ย.10 opens at 12 m; ย.7 office on a soi stops at 1,000 m² (podium says why) and on Thonglor at 10,000 m²; an office in an unread zone does not fit. `designs_props.rs` now draws condo or office at random and checks the office limits, the type's open space and floor heights from the geometry. `engine-wasm`: type in and out of `designs_json`, `analyse_json` and `live_json`.

**Checked in the browser** (port 3637, own browse instance): Rectangle on the Thonglor test spot (Ekkamai, ย.10-8). Condo A 60 m, 20 floors, 9,600 m², about 194 units, 80 cars, EIA needed. Office A 96 m, 24 floors, 9,600 m², no units, about 160 cars, 12 of 12 checks with Z-USE, the rules panel shows "Office use · any size". Plot moved to a soi in ย.7-16: office designs stop at 1,000 m² (8 to 12 m), each card says "Office limit for this zone", Z-USE "Office over 1,000 m² needs a 16 m road or a station within 500 m"; switching back to Condo gives 21 m and 5,712 m² with the 30% open space check. Tabs fit at 390 px.

**Known limits.**
- Station distance is not known in the browser (`near_station` false), so the "or a station within 500 m" half of each zone rule never opens there.
- Office open space at ground level only. BMA 2544 cl.52(6) and (7) ask non-residential buildings over 2 storeys or 8 m for a 12 m wide space to the road and side space; not modelled (garbled text, medium confidence).
- Floor area for the zone's office limit is the gross floor area (the plan says "พื้นที่ประกอบการ", business floor area); counting parking in it is the safe side.

## Audits

| Date | Scope | Auditor | Result |
|---|---|---|---|
| 2026-12-04 | Engine, wasm bridge, worker | Codex gpt-6-sol, medium | 7 findings, all confirmed and fixed with regression tests; 1 more found while fixing. See `docs/audits/2026-12-04-engine-codex.md` |
| 2026-12-04 | Designs, site data | Codex | 9 findings, all confirmed and fixed with regression tests. See `docs/audits/2026-12-04-designs-site-codex.md` |
