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

## During the clock (build)

- **Local metres from a tangent plane, not UTM 47N.** The framework planned proj4rs and UTM 47N. The engine instead converts longitude and latitude to metres around the plot with the WGS84 radii at that latitude (`crates/engine/src/frame.rs`). Why: error under 1 mm across a few hundred metres, true ground distances (UTM scale near 100.6 E is off by up to 0.04%), no dependency, smaller wasm. Revisit if: plots ever span kilometres.
- **Rules apply per height class, to the whole building.** Low (up to 9 m), Mid (over 9, under 23 m), High (23 m or more, or 10,000 m2 or more). Each class gets its own setbacks and its own allowed space, because the law sets the neighbour and road distances by the height of the whole building (Reg 55 cl.50, Reg 33 cl.4), not floor by floor. High is only offered when the high-rise access rule (12 m frontage on a road of 10 m or more) is met. Frontage is the total length of plot edges on one road, so an extra corner along the front does not break it.
- **Road setback uses the stricter rule for every class.** The "6 m from the centreline on roads under 10 m" rule (S-02) exempts small houses only, so it is applied to all condo designs. BMA 2544 cl.55 (1 m all round, 2 m above 15 m) is also applied to road edges; Mid uses 2 m because a Mid building may pass 15 m. The plot boundary is assumed to be the road edge (road width = distance to the far side).
- **Height plane with several roads.** Roads of unequal width that meet or lie within 60 m: the wider road's plane is used (Reg 55 cl.45, 46). It is higher than the narrower road's plane everywhere the narrower road would be the nearest, so this is exact, not an approximation. Roads not covered by that rule all apply and the lowest plane governs (conservative; the law says "nearest road to the building", which depends on the design).
- **Road plane floor.** In a concave plot, part of the plot can lie behind the line of its own road edge. There the plane would go below the road-edge value, so each road plane is floored at 2 x road width. Found by the property tests.
- **Open space floor of 30% of the plot for residential.** The building law gives 30% "of the plot" (BMA 52) or "of the largest floor" (Reg 55 cl.33). We use the plot, which is the stricter reading in almost every case, and take the larger of this and the zoning OSR (share of total floor area). Half the open space must be permeable.
- **Corner chamfer.** A 4 m cut where two roads of 3 m or more meet under 135 degrees (Reg 55 cl.5) is removed from the buildable area, not from the plot area used for FAR.
- **Map data as a compact delta-encoded file, not PMTiles or FlatGeobuf.** `scripts/compact_bma.py` turns the 8 MB buildings GeoJSON into `buildings.bin.json` (integer coordinates at 6 decimals, about 0.11 m, delta-encoded, height only): 900 KB raw, 350 KB gzipped, decoded in about 30 ms in the browser. One small area does not need tiles, and a plain JSON file needs no extra library. Originals are kept. Missing heights (95 of 14,712) use 9 m and carry `est = 1`. Revisit if: the area grows past a few districts (then PMTiles).
- **MapLibre GL JS 5.24.1, not 6.x.** 6.21.0 was published the same day we installed it; 5.24.1 is the maintained 5.x line with a stable custom-layer API for the Three.js envelope. Loaded with a dynamic import so it never ships in the first page bundle. Revisit if: we need a 6.x feature.
- **Base map is OpenFreeMap Positron turned to pure greys in code.** No key, open data. Every paint colour is converted to its grey value; dark mode inverts those greys in place (`setPaintProperty`) instead of loading a second style, so layers other features add (plot, 3D envelope) survive a theme change. The base map's own building layer is hidden because the BMA footprints replace it. If the base style cannot be reached the map still shows the BMA data on a plain background.
- **Zone labels are one point per zone inside the demo area,** computed in the data script, because polygon labels in MapLibre repeat on every tile. The label shows the zone code with Arabic digits (ย.9), the sub-zone stays in the data.
- **Map CSS sits outside the Tailwind layers** in `globals.css`, because MapLibre's own stylesheet is unlayered and would otherwise win. The edge fade is a mask on the map canvas only, so the attribution and controls stay sharp.
