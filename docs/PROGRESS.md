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
| 4 | Drawing: pen, presets, vertex edit, validation warnings | done, live (left rail, Figma-like frame: scale, rotate, corner edit, exact size, delete) |
| 5 | Road detection from BMA roads, road popover with rules, entry dialog for corner plots | done, live (roads and zone in the browser, road popover with editable width, entry choice, zone chip, warnings) |
| 6 | Rules panel with numbers and sources | done, live (right panel, per class, short notes and sources) |
| 7 | Envelope in 3D with rule toggles | done, live (road height limit, size class height, road and neighbour setbacks, corner cut) |
| 8 | Designs A, B, C + checklists + design carousel | done, live (A, B, C carousel, placed design in 3D with floor lines, checklist, units and parking) |
| 9 | Building type input (condo and office) | done, live (office rules from City plan 2556 for ย.7, ย.9, ย.10) |
| 10 | Trust: indicative note, estimated tags, zone-boundary warning, attribution | done, live (plus road overlap warning, replaced buildings shown) |
| 11 | Level 2 detail on designs | cut (not in the brief, founder 5 Dec) |
| 12 | Camera: orbit, fly, cinematic | orbit done (Cmd drag, trackpad, 3D and top toggle); fly and cinematic cut |
| 13 | Break-it test pass, mobile pass, performance pass | done, live (break-it tests on real data, phone bottom sheet, live designs about 40 ms) |
| 14 | Submission: repo public, doc, transcripts, founder's own writing | todo |
| 15 | Stretch: street-level walk mode | cut |

## Audits
- 2026-12-05 final audit (Codex gpt-6-sol medium) of type, toggles, undo, phone, live designs: 7 findings, all fixed (`docs/audits/2026-12-05-final-codex.md`).
- 2026-12-04 designs and site audit by Codex: 9 findings (4 high), fixes in progress (agent, feat/auditfix)
- 2026-12-04 engine audit by Codex: 7 findings, all fixed (`docs/audits/2026-12-04-engine-codex.md`)

## Also done
- Isometric default view with 3D or top toggle, Cmd or Ctrl drag tilt and rotate, trackpad rotate
- Map loading screen and error state, arrival hint, always-visible Indicative only note, light and dark switch
- 5 Dec polish: GM logo and tab icon, Share (image and PDF report), Controls window, drag arrows on W, D and Angle, click the building to select the plot, building slides with a moved plot, greyed design cards for another size, zone shading by floor area with a legend

## Blocked
Nothing.

## Needs the founder
- Write parts 3, 5 and 7 of the submission doc (own words)
- Pick the "best project" link for part 6
- Export transcripts of this session and the next research or planning ones
