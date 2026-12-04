# Bangkok plot feasibility tool

Draw a plot in Thonglor or Ekkamai (Bangkok) and see, live, what you may build on it: the rules that apply, the space a building may fill in 3D, and three generated designs that fit, each with a pass or fail checklist, among the real buildings and roads.

Live: https://gm-web.ivaavimusicproductions.workers.dev

## What it does
- **Plot.** Draw with the pen or start from a rectangle, L or trapezoid. Move, resize, rotate, drag corners, type exact sizes. Undo and redo. Any simple outline up to 24 corners; crossing outlines, tiny plots and plots outside the demo area are refused with a reason.
- **Roads and zone.** Each edge is matched to the BMA road centrelines (name and width). The zone and its floor area ratio come from the BMA city plan polygons. Every road edge can be changed by hand; corner plots ask which road the entry is on.
- **Rules.** Floor area, open space, permeable ground, setbacks from roads and neighbours, the height plane set by road width, and the high-rise access test. Each with its source clause. Three building size classes (up to 9 m, under 23 m, high-rise).
- **Allowed space in 3D.** The envelope follows the real outline; each rule can be switched off to see what it takes away.
- **Designs.** Full block, slender tower, podium and tower, for condo or office, generated from the allowed space (never pre-made models). Floors, height, floor area, FAR used, open space, units and parking, and a checklist where failures come first.
- **Trust.** "Indicative only" note and terms, "Estimated" tags on guessed road widths and heights, warnings near zone boundaries, on data conflicts and when a plot covers a road, buildings replaced by the plot outlined and counted.

## How it is built
| Part | Where | Notes |
|---|---|---|
| Geometry and rules engine | `crates/engine` (Rust) | Plot validation, per-edge setbacks, height planes, envelopes, designs, checks |
| Site lookup | `crates/site` (Rust) | Road matching, zone lookup, warnings, on the BMA extract |
| Browser bridge | `crates/engine-wasm` | Compiled to wasm (about 200 KB gzipped), runs in a Web Worker, newest input wins |
| Web app | `web/` | Next.js, shadcn/ui, MapLibre, Terra Draw, three.js custom layer |
| Hosting | Cloudflare Workers | `npm run deploy` in `web/` |

Details: `docs/IMPLEMENTATION.md`. Scope: `docs/PRD.md`. Research on the rules: `research/`.

## Tests
```
cargo test --release          # engine, site, wasm bridge, break-it list
cd web && npm run typecheck && npm run lint
```
Property tests check that every design vertex stays inside the allowed space and under every height plane, that floor areas add up to the total, and that the total never exceeds the cap. `crates/engine-wasm/tests/break_it.rs` runs the break-it list (odd shapes, refusals, slivers, zone boundaries) through the same calls the browser makes, on the real data.

## Decisions and audits
- Every unclear call, with its reason: `DECISIONS.md`.
- Independent audits and how each finding was resolved: `docs/audits/`.

## Data, terms and licence
- Data: a small extract from the Bangkok Metropolitan Administration's public map server, with attribution. See `DATA-NOTICE.md`.
- Terms of use: `TERMS.md`, also at `/terms` on the live site. The tool is indicative only, not legal advice.
- Code licence: MIT (`LICENSE`). The licence does not cover the BMA data.
