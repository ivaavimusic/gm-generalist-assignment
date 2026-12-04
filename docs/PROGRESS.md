# Progress

Clock: started 2026-12-04 16:04 IST, deadline 2026-12-06 16:04 IST. Submit by 15:00 IST on the 6th at the latest.

## Done
- Starter: Next.js + shadcn on Cloudflare, Rust API Worker, hybrid crypto crate, live URLs
- Research: zoning, building rules, site data, geometry spike (`research/`)
- Official BMA data extract for Thonglor and Ekkamai, terms, data notice, licence
- PRD and technical framework (this folder)

## Build order (priority, top first)
| # | Item | Status |
|---|---|---|
| 1 | Engine crate: plot validation, per-edge setbacks, envelope, caps, with tests (port spike after re-running it) | done (28 tests, properties pass on 5,000 random plots, 0.19 ms per analysis) |
| 2 | wasm build + Web Worker bridge in Next.js, live on Cloudflare | done (138 KB gz, live at /engine-check) |
| 3 | Map: top-down MapLibre with BMA buildings in 3D, faded edges | done, live |
| 4 | Drawing: pen, presets, vertex edit, validation warnings | done, live |
| 5 | Road detection from BMA roads, road popover with rules, entry dialog for corner plots | detection and zone lookup done (crates/site, 36 tests); wiring into the browser and UI next |
| 6 | Rules panel with numbers and sources | todo |
| 7 | Envelope in 3D with rule toggles | in progress (agent, branch feat/scene) |
| 8 | Designs A, B, C + checklists + design carousel | engine side in progress (agent, branch feat/designs); carousel todo |
| 9 | Building type carousel (condo, then one more) | todo |
| 10 | Trust: indicative note, estimated tags, zone-boundary warning, attribution | todo |
| 11 | Level 2 detail on designs | todo |
| 12 | Camera: orbit, fly, cinematic | todo |
| 13 | Break-it test pass, mobile pass, performance pass | todo |
| 14 | Submission: repo public, doc, transcripts, founder's own writing | todo |
| 15 | Stretch: street-level walk mode | stretch |

## Audits
- 2026-12-04 engine audit by Codex: 7 findings, all fixed (`docs/audits/2026-12-04-engine-codex.md`)

## Blocked
Nothing.

## Needs the founder
- Write parts 3, 5 and 7 of the submission doc (own words)
- Pick the "best project" link for part 6
- Export transcripts of this session and the next research or planning ones
