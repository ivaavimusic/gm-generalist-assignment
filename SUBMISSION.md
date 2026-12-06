# Submission doc (copy into a public Google Doc or Notion page)

Must be viewable by anyone with the link. Parts 3, 5, 7 and the note in part 4 are the founder's own writing; the agent prepares the rest and a fact sheet below to draw from.

1. **Live tool:** https://gm-web.ivaavimusicproductions.workers.dev (open, no sign-in)
2. **Code:** https://github.com/ivaavimusic/gm-generalist-assignment (make public before submitting)
3. **One-pager (your words):** what you built, the calls you made, what you would do next
4. **Raw AI session transcript (your note above the link):** session 1 only (start, research, planning). It is hosted privately on Cloudflare, not in this repo; the link is in the founder's notes, not here, because this file goes public. The note (what the AI missed, how you caught it, how you researched it) is your writing.
5. **Your setup (your words)**
6. **Best project:** link, and which parts were yours
7. **About you (your words).** Site: https://ivaavi.xyz · Resume: https://ivaavi.xyz/resume/Avi_Gaba_Resume.pdf

## Form fields for submit_application
full_name, email (same as start), access_key (shown once, saved outside the repo), phone with country code, current_city,
bangalore_hybrid (Yes / Yes, would relocate / No), linkedin_url, github_url, doc_url, live_url,
repo_url (must be PUBLIC at submit time), resume_url. Optional: x_handle, portfolio_url (https://ivaavi.xyz), project_links, note.

## Before submitting
- [ ] Repo public, README renders, no secrets (`git log -p | grep -i key` clean)
- [ ] Live URL works signed out, on a laptop and a phone
- [ ] Doc and transcript links open for anyone with the link
- [ ] `submit_application`, then `check_submission`

---

## Fact sheet (material for parts 3 and 5, not the write-up itself)

**What it is.** A browser tool for Thonglor and Ekkamai, Bangkok. Draw any plot; it finds the real roads and zone from BMA data, shows the rules with sources, the allowed space in 3D, and three generated designs (full block, slender tower, podium and tower) for condo or office, each with a checklist. Everything updates live while dragging.

**Calls made (all in DECISIONS.md, about 100 entries).** Some of the bigger ones:
- One area done properly (Thonglor and Ekkamai, zones ย.7, ย.9, ย.10) instead of all Bangkok.
- Rules engine in Rust compiled to wasm, so the same tested code runs natively in tests and in the browser.
- Three building size classes (up to 9 m, under 23 m, high-rise), because Thai law changes the rules at those lines.
- Where two zones meet, the stricter one governs. A plot over a road warns but does not block (road lines can be metres off).
- Guessed numbers are tagged "Estimated" in the UI; the tool says "Indicative only" everywhere.
- Scope cut on 5 Dec to what the brief asks: no camera fly-through, no extra architectural detail, no suggested plots.

**What the AI got wrong, and how it was caught.**
- Two independent Codex audits (`docs/audits/`) found 16 real defects across the engine and site code, each fixed with a regression test. Examples: the wider-road height exception applied across the whole plot instead of 60 m along the narrow road; frontage summed across edges of mixed road width, wrongly allowing high-rise; a stricter zone ignored when the plot crossed it only slightly; floor area rounded before the 10,000 m² gate.
- Property tests at 5,000 random plots found a setback hole at reflex corners that no hand-written test hit.
- In the UI: road labels trailed the map because a component animated its position; the designs lagged because they waited for pointer release; a live result for a stale plot briefly showed during drags. Each was found by using the tool, not by tests.

**Numbers.** About 100 Rust tests (unit, property, real-data, break-it), wasm about 200 KB gzipped, a full analysis under 1 ms natively, designs about 25 to 40 ms in the browser.

**What next (candidates).** More of Bangkok, more building types, a parking layout, real setback drawings for submission to the BMA, sharing a plot by link.
