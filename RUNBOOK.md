# Runbook for the 48 hours

Rules: start only in a fresh Claude Code session you can export. Never call start_assignment without the founder's explicit yes. Save the access key the moment it appears (outside the repo).

## Timeline (48h)
- 0:00 to 2:00  read the brief, write the plan and the first DECISIONS entries, do not code yet
- 2:00 to 6:00  walking skeleton live on Cloudflare (UI + API + the one core feature, ugly but deployed)
- 6:00 to 36:00 build, deploy often, mobile check each step, sleep in there
- 36:00 to 42:00 polish, empty and error states, performance
- 42:00 to 46:00 write-up, doc, public repo, export transcripts
- 46:00 to 47:00 submit, run check_submission, verify every link signed out
- last hour: buffer only

## Commands
- Web dev: `cd web && npm run dev`
- Web preview on Workers runtime: `cd web && npm run preview`
- Web deploy: `cd web && npm run deploy`
- API build: `cd crates/api && worker-build --release`
- API deploy: `cd crates/api && npx wrangler deploy` (deploy API first, the web Worker binds to it)
- Tests: `cargo test` (Rust), `cd web && npm run typecheck && npm run lint`

## Live (placeholder, deployed 2026-12-04)
- Web: https://gm-web.ivaavimusicproductions.workers.dev
- API: https://gm-api.ivaavimusicproductions.workers.dev (`/health`, `/pq/suite`)

## First time on Cloudflare
`npx wrangler login` (needs the founder). Check `npx wrangler whoami`.

## Before submit
- [ ] repo is public (`gh repo edit --visibility public --accept-visibility-change-consequences`)
- [ ] no secrets in git history
- [ ] live URL opens signed out, on a phone
- [ ] doc is viewable by anyone
- [ ] resume link works signed out
- [ ] transcripts exported

## Engine (Rust to wasm)
- Rebuild after any change in `crates/engine`: `cd web && npm run engine:build` (writes `web/public/engine/`, committed so a web deploy needs no Rust toolchain)
- Live check page: https://gm-web.ivaavimusicproductions.workers.dev/engine-check
