# Decisions

Every call made when something was unclear, with the reason. Newest at the bottom.
Format: **Call.** Why. Alternatives. Revisit if.

## Before the clock (setup)

- **Hosting is Cloudflare only.** Next.js runs on Workers through OpenNext, the API is a Rust Worker, storage is D1, R2 and KV, realtime is Durable Objects, models are Workers AI. One vendor, one deploy tool (wrangler), no cold glue.
- **Next.js App Router, TypeScript, Tailwind 4, shadcn/ui.** No custom components until a shadcn one cannot do the job. Look changes go in `web/src/app/globals.css` tokens, never into a single component.
- **Panel house style** (white rounded panels on a grey frame, serif display, mono labels). Mobile first, checked at 390px and 1440px.
- **Three.js only if the brief needs 3D.** Not installed until then, so the bundle stays small.
- **Rust where possible.** The API is a Rust Worker (workers-rs). Heavy or shared logic goes in a crate and compiles to wasm for the browser too.
- **Crypto is hybrid post-quantum.** Key exchange is X25519 + ML-KEM-768 joined with HKDF-SHA256. Signatures are Ed25519 + ML-DSA-65, both must verify. Why both: if either family is broken the other still protects us. Caveat: the RustCrypto ML-KEM and ML-DSA crates are not independently audited, so this is a demonstration, not a production claim.

- **Next.js pinned to 16.4.5, Cache Components off.** Next 16.5.0 failed at runtime on Cloudflare (OpenNext could not load a manifest), and Cache Components are not supported on Cloudflare yet. Revisit when the adapter catches up.

## During the clock (research)

- **Official BMA data, one small area.** The BMA's public ArcGIS server (cpudgiapp.bangkok.go.th, Cloudflare-fronted) has the comprehensive-plan zones with FAR and OSR, roads with right-of-way widths, and a 2569 building survey with heights. Coverage in the demo area: 99.4% of 14,712 buildings have height, 125 of 141 road segments have width. Open data (Overture, OSM) had 0.17% heights and about 1% road widths, too sparse for "accurate". The other BMA host (3d-cpd) refused non-Thai connections, and the local network's DNS returns 127.0.0.1 for bangkok.go.th, so we pinned the public address. Read-only, no personal fields.
- **Licence risk accepted (founder's call).** BMA states no licence. We ship only one area (Thonglor and Ekkamai), only needed fields, with attribution, TERMS.md, DATA-NOTICE.md, a takedown route and in-tool warnings. Code is MIT, data excluded.
- **Demo area Thonglor and Ekkamai.** Inside it are ย.7 (FAR 5), ย.9 (FAR 7) and ย.10 (FAR 8), all from the same data, so users get real zone options in one neighbourhood. Main roads have official widths (Thonglor 24 m, Ekkamai 19.5 m, sois about 6 m).
- **Source conflict flagged, not resolved silently.** Sub-zone ย.9-4 is FAR 6, OSR 5 in the BMA layer while the Regulation text says ย.9 is FAR 7, OSR 4.5. Not in our demo area, recorded in DATA-NOTICE.md.
- **We did not use another candidate's public repository** for this same brief. A research agent read one doc in it for a lead on the BMA service name before we recognised what it was. No code, rules, data or designs were taken from it.
