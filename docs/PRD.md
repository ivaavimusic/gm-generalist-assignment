# PRD · Bangkok plot feasibility tool

Status: approved by the founder, 2026-12-04. Deadline 2026-12-06 16:04 IST (10:34 UTC).
Source of truth for scope. Rules and data detail live in `TECHNICAL_FRAMEWORK.md` and `research/`.

## 1. Problem
A developer in Bangkok owns a plot. Before paying an architect they want to know what they can build on it: how big, how tall, and what it might look like. The answer depends on zone rules and building law spread across Thai documents.

## 2. Goal
A browser tool. Draw a plot, set its roads and entry, pick a building type, and instantly see the rules that apply, the space the building may fill, and at least two designs that fit, each with a pass/fail checklist, in 3D among the real buildings and roads.

## 3. Brief requirements (all must pass, graders will try to break them)
| # | Requirement | How we meet it |
|---|---|---|
| R1 | Input: plot, location or zone, road it faces, building type | Draw on map, zone read from BMA zone polygons, road edges and entry picked by the user, type carousel |
| R2 | Output: the rules that apply (FAR, open space, setbacks, height) | Rules panel with numbers and sources |
| R3 | The space the building is allowed to fill | 3D envelope, each rule toggles visibly |
| R4 | At least two designs that fit, each with pass/fail checklist | Three massing strategies, generated, with checklists |
| R5 | One zone done properly | Demo area Thonglor and Ekkamai (ย.9 primary, ย.7 and ย.10 also present) |
| R6 | Any plot shape | Freehand pen, presets, vertex edit. Any simple polygon |
| R7 | Accurate: follows the real outline, each rule changes it, floor areas add up | Rust geometry engine, per-floor areas summed, property tests |
| R8 | Real site: actual buildings and roads in 3D | BMA building survey (heights) and BMA roads (widths) |
| R9 | Live: change plot, road or type and everything updates, no reload | Engine in a Web Worker, envelope per frame, designs on release |
| R10 | Finished: smooth on a normal laptop, client-ready | Performance budget, panel house style, empty and error states |

## 4. User flow
1. **Arrive.** Clean top-down map of the demo area. The four edges fade and blur, like a curved surface. A short one-line hint.
2. **Make a plot.** Pen tool (click points) or a preset shape (rectangle, L, trapezoid), then drag corners and edges to resize. A few suggested plots on real open lots are one-click shortcuts. The selected plot is highlighted. The zone under it is shown.
3. **Set the roads.** Edges that touch a road are detected and the road width is filled from BMA data (editable). Clicking a road shows its basic rules (width, front setback, height limit it creates).
4. **Corner plots.** If two or more edges face roads, ask which side the entry is on. The law uses the wider road for height, the entry drives where the front of the design faces.
5. **Pick a building type.** Horizontal carousel of types (condo first, one more if time allows).
6. **See results, live.** Rules panel, 3D envelope with rule toggles, and a carousel of at least two generated designs. Selecting one places it on the plot in 3D with its checklist and numbers.
7. **Explore.** Orbit and fly camera, and a cinematic fly-through of the area. Street-level walk mode is a stretch goal.
8. **Change anything at any time.** Plot, road, entry or type, and everything updates. Not a one-way wizard.

## 5. Design strategies (generated, never pre-made models)
- **A. Full block.** The buildable outline extruded floor by floor. Most floor area.
- **B. Slender tower.** Largest clean rectangle that fits, stacked tall. More open space.
- **C. Podium and tower.** Low wide base, narrower tower above.
Each shows floors, height, gross floor area, FAR used, open space, estimated units and parking, and a checklist. A strategy that cannot fit says why.

Detail level 2 (architectural massing): floor slabs, glass bands, central lift and stair core, balcony strips, rooftop, base columns, podium parking levels. No rooms or interiors (out of scope).

## 6. Plot rules
- Any simple polygon. Concave and star shapes are fine. If setbacks remove everything, say "no buildable area" and why.
- Blocked: self-intersecting outlines, with a live warning while drawing.
- Limits: at most 24 corners, at least 100 m², inside the demo area. Warn if it overlaps existing buildings or a road.

## 7. Trust and safety (founder decision)
- Always-visible "Indicative only" note linking to `/terms`.
- "Estimated" tag on any height or road width we had to guess.
- Warning when a plot is near a zone boundary or in a zone with a known data conflict.
- Attribution to the BMA on the map. No personal data is ever loaded.

## 8. Non-goals
Room or unit layouts, interiors, permits, cost estimates, other cities, user accounts, saving to a server.

## 9. Style
Panel house style, shadcn components only (no custom components until needed, tokens not per-component styles), minimal, mobile responsive, Rust where possible, Cloudflare only, hybrid post-quantum crypto where crypto is used.

## 10. Success
- Every R1 to R10 row passes our own break-it test list (see `TECHNICAL_FRAMEWORK.md` validation).
- A stranger can make a plot and understand the result within one minute, on a laptop and a phone.
- Submission doc complete with all seven parts before the deadline, with buffer.
