# Technical framework

Pairs with `PRD.md`. Research detail and sources are in `research/01` to `04`.

## 1. Architecture
```
Browser (Next.js on Cloudflare Workers via OpenNext, shadcn UI)
  ├─ Map + 3D: MapLibre GL JS (fill-extrusion for site buildings) + Three.js custom layer (envelope, designs)
  ├─ Drawing: Terra Draw (pen, presets, vertex edit, validation)
  ├─ Engine worker (Web Worker) ── Rust → wasm crate `engine`
  │     plot → setbacks → envelope → designs → checks → meshes
  └─ Static data: /data/thonglor/{zones,roads,buildings}.geojson (BMA extract)
Rust API Worker (gm-api): health, rule metadata, optional server-side check of a result
Crate hybrid-crypto: X25519+ML-KEM-768, Ed25519+ML-DSA-65 (used to sign shareable result links, if built)
```
Cloudflare only. No paid map keys. Base map style from an open source (Protomaps or OpenFreeMap), attribution shown.

## 2. Engine (Rust, crates/engine, compiled to wasm)
Coordinates: WGS84 in, UTM 47N (EPSG:32647) inside via `proj4rs`, meshes sent relative to the plot origin (float32 precision).

Pipeline, each step a pure function with tests:
1. **Validate plot.** Simple polygon, ≤ 24 vertices, area ≥ 100 m², inside demo area. Orientation normalised.
2. **Classify edges.** Road edge (with road id, width, from BMA or user) or neighbour edge. Entry edge chosen by the user on corner plots.
3. **Setbacks per edge.** Method proven in the spike: subtract an edge strip of the edge's own distance plus a disc at each vertex from the plot (`i_overlay` 9.2.1). Result can be several pieces or empty.
4. **Envelope.** Footprint × height limit. Height plane per road: h ≤ 2 × distance to the opposite road edge (Reg 55 cl.44, BMA 2544 cl.49). Corner of two unequal roads or two roads ≤ 60 m apart: use the wider road (Reg 55 cl.45, 46). Also the high-rise and zone caps.
5. **Caps.** Max GFA = FAR × plot area. Open space ≥ OSR × total floor area (OSR is a share of floor area, not plot area). At least half the open space permeable.
6. **Designs.** Strategies A, B, C (PRD §5). Floors stacked at a stated floor-to-floor height. Each floor clipped to the envelope at its own height, so floor areas sum exactly to GFA. Stop at the FAR or height limit.
7. **Checks.** Each rule → pass/fail with value, limit and source id.
8. **Meshes.** Triangulate with `earcutr`. Level 2 detail generated from the same outlines.

Performance budget: setbacks + envelope < 2 ms per pointer move, all designs < 100 ms on release (spike: 0.2 ms and 80 ms, to re-verify). wasm < 300 KB gzipped.

## 3. Rules modelled (first cut, see research/02 rule catalogue for ids)
| Rule | Value or formula | Source | Confidence |
|---|---|---|---|
| FAR | zone value: ย.7 5, ย.9 7, ย.10 8 | Comprehensive Plan 2556, BMA layer | High |
| OSR | ย.7 6%, ย.9 4.5%, ย.10 4% of total floor area | same | High |
| Height plane | ≤ 2 × distance to opposite road edge | Reg 55 cl.44 | High |
| Two roads, corner | use the wider road; length along narrower road ≤ 60 m | Reg 55 cl.45, 46 | Medium |
| Corner chamfer | ≥ 4 m at roads ≥ 3 m wide meeting under 135° | Reg 55 cl.5 | Medium |
| Road setback | road < 6 m: 3 m from centreline. < 10 m: 6 m from centreline. 10 to 20 m: width/10 from edge. > 20 m: 2 m from edge | Reg 55 cl.41 | High |
| Neighbour setback | 2 m (≤ 9 m tall), 3 m (9 to 23 m), 6 m (high-rise ≥ 23 m) | Reg 55 cl.50, Reg 33 | High |
| High-rise access | frontage ≥ 12 m on a road ≥ 10 m | Reg 33 | High |
| Condo size gate | ย.5 to ย.7 condos > 10,000 m² need a 30 m road or station ≤ 500 m | Plan 2556 | High |
| Parking | 1 per unit ≥ 60 m², or 1 per 120 m² for large buildings, the higher | BMA 2544 cl.83 to 88 | High |
| EIA flag | condo ≥ 80 rooms or ≥ 4,000 m² | EIA notification | High |

**Stated assumptions** (no legal source found, shown in the tool as assumptions):
- FAR counts all enclosed floors, parking excluded. To be confirmed, flagged in UI.
- Floor-to-floor 3.0 m residential, 4.5 m podium. Net-to-gross 75%. Average unit 35 m².
- Open space measured against plot minus footprint.
- FAR bonus not applied (shown as "possible +up to 20% if criteria met").

## 4. Data
- BMA extract (Thonglor and Ekkamai): 14,712 buildings (99.4% with height), 141 road segments (125 with width), 9 zone polygons. Script `scripts/extract_bma.py`. Notice `DATA-NOTICE.md`.
- Convert buildings to a compact format for the browser (PMTiles or simplified GeoJSON, gzip) within the size budget.
- Missing height: storeys × 3 m, else 9 m default, tagged "estimated". Missing road width: lanes × 3.25 m plus footpaths, else class default, tagged "estimated".

## 5. UI (shadcn only, panel style)
- Full-screen map, edges faded with a CSS mask in globals.css.
- Floating panels: tools (pen, presets), rules, design carousel, checklist. Sheet on mobile.
- Road click → popover with its width and the rules it creates.
- Corner plot → dialog asking the entry side.
- Camera: orbit, fly (top), cinematic path. Walk mode is a stretch.

## 6. Security and privacy
No accounts, no personal data, plots stay in the browser. No secrets in the repo. If share links are built, sign them with the hybrid signature crate.

## 7. Validation (break-it list, run before submitting)
- Shapes: rectangle, L, trapezoid, triangle, star, dumbbell, very thin sliver, tiny plot, plot crossing a zone boundary, self-intersecting (must be blocked), 24-corner plot.
- Roads: narrow soi (6 m), main road (24 m), corner of unequal roads, no road edge marked.
- Numbers: sum of floor areas = GFA, GFA ≤ FAR × plot area, every design vertex inside the envelope (property test), height ≤ plane everywhere.
- Live: drag a corner continuously, no frame drops on a normal laptop. Change type and road mid-drag.
- Devices: 1440 desktop and 390 phone, light and dark.

## 8. Risks
| Risk | Mitigation |
|---|---|
| Rule wording from scrambled Thai extraction | Medium-confidence rules labelled in UI, cross-check two sources for the key ones |
| FAR exclusions unknown | Stated assumption, flagged |
| Three.js + MapLibre performance | Instanced meshes, simplified site geometry, budget checks |
| Time | Priority order in `PROGRESS.md`, stretch items last |
| Data licence | Founder accepted, small area, attribution, takedown route |

## 9. Rollout
Commit and push, deploy API Worker then web Worker, verify live URL signed out, on a phone. Repo goes public before submitting.
