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
