# Project rules
- Cloudflare only for hosting and backend (Workers, D1, R2, KV, Durable Objects, Workers AI). No Vercel.
- UI: shadcn/ui only. Do not create custom components until a shadcn one cannot do it. Never restyle a component; change tokens in `web/src/app/globals.css`.
- Style: panel house style (skill `panel-ui`). Minimal, clean, mobile responsive. No em dashes or colons in user-facing copy, no emojis in UI.
- Rust wherever possible (crates/). Shared logic in crates, compiled to wasm for the browser if needed.
- Crypto: hybrid only (X25519+ML-KEM-768, Ed25519+ML-DSA-65). See `crates/hybrid-crypto`.
- Write every unclear call into DECISIONS.md with the reason.
- Never put secrets in the repo.
