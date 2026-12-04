## Findings

**High — Invalid plots can show fit designs.** [designs-context.tsx](/Users/avigaba/Documents/Development/general-machines/web/src/components/designs/designs-context.tsx:120) sends the resolved plot to `designs()` without the demo-area bounds added to the main analysis. A plot just east of the boundary produced `outside_area` in the shipped wasm, while the UI’s design request produced three fit buildings. Pass the bounds to designs and show results only when the current plot’s main analysis succeeds; hide retained massing when it fails.

**High — Disabled rules can leak into native designs and checklists.** [designs.rs](/Users/avigaba/Documents/Development/general-machines/crates/engine/src/designs.rs:738) accepts envelopes from public `analyse_with`/`analyse_full`. With `RoadPlane` off, a design can rise above the actual road-height limit; [checks.rs](/Users/avigaba/Documents/Development/general-machines/crates/engine/src/checks.rs:315) then omits that check and reports a pass. Require an all-rules analysis for design generation and validation.

**Medium — Exploration can display an obsolete rule result.** [view-context.tsx](/Users/avigaba/Documents/Development/general-machines/web/src/components/rules/view-context.tsx:44) publishes a completed exploration call without matching it to the current plot and switches. Turn the road-height rule off, back on, then turn a setback off before the first call returns: its unrestricted-height shell can appear for the setback-only state. Match replies to a request key, invalidate old results, and send the same bounds and building type as the main analysis.

**Medium — Retained designs are mixed with new inputs.** [designs-panel.tsx](/Users/avigaba/Documents/Development/general-machines/web/src/components/designs/designs-panel.tsx:133) draws the latest resolved outline and zone figures with the previous design result while an update runs. Dragging across zones can show the old massing with the new zone’s FAR; switching Condo to Office can label a retained condo design “Office.” Keep each result paired with the input that produced it and display that pair until the replacement arrives.

**Medium — An office checklist can pass a false numeric limit.** [checks.rs](/Users/avigaba/Documents/Development/general-machines/crates/engine/src/checks.rs:293) reports a 10,000 m² bound for a 15,000 m² office on a qualifying ย.9 road, then overrides the check to `pass: true`. Represent the satisfied road or station condition, or report that the zone has no resulting floor-area cap.

**Medium — A fit office can contain no office floor.** [designs.rs](/Users/avigaba/Documents/Development/general-machines/crates/engine/src/designs.rs:446) accepts a nonempty stack even when a ย.7 office’s 1,000 m² cap is consumed by its lobby. It can return a passing “office” design with zero office area. Reject candidates without requested-use space or search a smaller ground plate that leaves room for an office floor.

**Medium — A site warning hides the replacement notice.** [plot-status.tsx](/Users/avigaba/Documents/Development/general-machines/web/src/components/draw/plot-status.tsx:27) appends the existing-building count only when status is `ok`. On a plot with an estimated road width, buildings can disappear from the map while the status omits that they are being replaced. Append the count alongside non-error site warnings.

## Checked and found correct

The wasm `designs_json` path clears `disabled_rules`, and `live_json` omits them from its resolved design input. Office open-space percentages, floor heights, parking estimates, and the estimated EIA flag follow the stated decisions; the default type remains Condo. Plot drag history coalesces pointer movement, and typing in fields or popovers bypasses plot shortcuts. Phone panels allow one open panel while retaining desktop preferences.

The bounds failure was reproduced against the shipped wasm. TypeScript and `git diff --check` passed. The Rust findings were traced through code; runtime Rust tests were not run for this review.

---

## Resolution (Claude, 2026-12-05)

Audit by Codex (gpt-6-sol, medium) of everything merged after the 4 Dec audits: building type, rule toggles, undo, live designs, phone layout, site overlay. All seven findings were checked against the code and were real. All are fixed.

| # | Finding | Fix | Test |
|---|---|---|---|
| H1 | Designs shown for a plot the main analysis refuses (outside the demo area) | Designs get the same demo-area bounds, and the panel and 3D show no designs while the plot is refused | `break_it.rs` refusal cases; checked in the browser |
| H2 | Public `analyse_with` / `analyse_full` with rules off could feed designs and checks | `Analysis.all_rules` (not serialised); `designs` returns every strategy unfit, "Designs need every rule switched on", for an analysis made with any rule off | `audit_rules_off_analysis_gives_no_designs` |
| M3 | A slow toggle reply could show for newer switches or another plot | The live runner hands back the request each reply belongs to; only the newest request's reply is shown. The toggle call also sends the demo bounds and building type | typecheck, browser |
| M4 | Kept designs drawn with the newer plot's figures, FAR and type label | The designs state keeps the input each result was made from; the panel uses that input's plot, zone FAR and type until the next result arrives | typecheck, browser |
| M5 | Office over the free size on a qualifying road showed "at most 10,000 m²" as a pass | Above the free size with no cap, the check is the road condition itself: road width against the needed width, in metres | `audit_open_office_check_shows_the_road_not_a_false_limit` |
| M6 | A fit office could have no office floor (all lobby) | A one-storey building counts its floor as the main use (entrance inside); any building with no floor of its use is unfit, "Only a lobby fits under the zone's limit for this use" | `audit_fit_office_has_office_floors`, `y7_office_limits` |
| M7 | Replaced-building note dropped when a site warning showed | The note joins any non-error status | browser |

`PROPTEST_CASES=1000 cargo test --release`: 118 passed, 0 failed. Clippy `-D warnings`, typecheck and lint clean.
