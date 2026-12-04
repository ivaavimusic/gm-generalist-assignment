# Handoff · start of the build sessions

Written 2026-12-04 at the end of the research and planning session. Read this first, then `docs/PRD.md`, `docs/TECHNICAL_FRAMEWORK.md`, `docs/PROGRESS.md`, `docs/IMPLEMENTATION.md` (what is built and how).

## Situation
- 48-hour assignment for General Machines. Clock started 2026-12-04 16:04 IST, **deadline 2026-12-06 16:04 IST (10:34 UTC)**. Aim to submit by 15:00 IST on the 6th.
- The task: browser tool, draw a Bangkok plot, set roads and entry, pick building type, see rules, the 3D allowed space and at least two generated designs with pass/fail checklists, live, among the real buildings. Full brief summary in `docs/PRD.md`.
- The founder makes every product decision. Recommend, do not decide for them.

## Where things are
| What | Where |
|---|---|
| Repo (private until submission) | github.com/ivaavimusic/gm-generalist-assignment, local `~/Documents/Development/general-machines` |
| Live web | https://gm-web.ivaavimusicproductions.workers.dev (`/terms` live) |
| Live API | https://gm-api.ivaavimusicproductions.workers.dev |
| Plan and research | `docs/`, `research/01` to `04` |
| Decisions log | `DECISIONS.md` (add every unclear call, with why) |
| BMA data extract | `web/public/data/thonglor/`, script `scripts/extract_bma.py`, notice `DATA-NOTICE.md` |
| Geometry spike (proven setback, envelope, massing code) | `~/wt/geometry-spike/` (outside the repo). Re-run its tests before porting |
| Candidate details and access key | Local only: Claude project memory and `~/.gm-assignment/` (never commit, never print the key) |
| Project rules | `CLAUDE.md` |

## Start here (step 1 of PROGRESS.md)
1. Re-run the spike in `~/wt/geometry-spike/` and confirm its tests pass.
2. Create `crates/engine` (Rust, add to the workspace) and port: plot validation, per-edge setbacks (`i_overlay` strips + vertex discs), envelope with the road height plane, FAR and OSR caps. Tests first, including property tests.
3. Build to wasm (web target), load it in a Web Worker in `web/`, prove it runs on the live Cloudflare deploy.
Then continue down the build order in `docs/PROGRESS.md` and tick items there.

## Rules to keep
- Cloudflare only (no Vercel). Next.js is pinned to 16.4.5 and Cache Components are off: 16.5 crashed on Workers at runtime. Deploy the API Worker before the web Worker. Check the live URL after every deploy, not just the build.
- shadcn components only, no custom components until needed, never restyle a component: change tokens in `web/src/app/globals.css`. Panel house style (skill `panel-ui`). Mobile responsive. Check 1440 and 390 wide, light and dark.
- Copy rules: no em dashes, no colons in user-facing copy, no emojis.
- Rust wherever possible. Hybrid crypto only (`crates/hybrid-crypto`).
- Designs are generated from the plot and rules. Never pre-made models. Detail level 2, no interiors.
- Trust items are requirements: indicative note, estimated tags, zone-boundary warning, BMA attribution.
- Never request personal fields from BMA layers. The BMA host needs the pinned address (see the script) because local DNS blocks bangkok.go.th.
- Do not use or open the other candidate's public repo for this brief (see `DECISIONS.md`).
- Commit and push at least every 30 minutes. Work in `~/wt/` for any scratch clones, never `/tmp`.

## Transcripts
- Session 1 (start, research, planning) is exported to `transcripts/01-start-research-planning.txt` (readable) and `.raw.jsonl` (raw). The folder is git-ignored because it holds personal details. Publishing it (repo, gist or drive link) is the founder's call at submission.

## Submission reminders (founder's part)
- Parts 3, 5 and 7 of the doc are the founder's own writing. The agent can review and submit, not author.
- Part 4 wants the raw transcripts of the first sessions (the start, research and planning), not coding sessions. The research-and-planning session that wrote this file is the first one.
- Before submitting: repo public, live URL works signed out, every doc link viewable by anyone, then `submit_application` and `check_submission`.
