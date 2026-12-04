# 03 - Site data and map stack (Bangkok plot-in-3D tool)

Researched 2026-12-04. Confidence: high / medium / low. "UNVERIFIED" = could not confirm in this session.
"Tested" = I ran the request or query myself on 2026-12-04; commands and numbers are given so they can be repeated.

---

## 0. Bottom line

| Need | Primary | Fallback |
|---|---|---|
| Building footprints + heights | Overture Maps buildings (release 2026-11-18.0), pre-cut to a Bangkok PMTiles file on R2 | OSM via Protomaps / OpenFreeMap tiles (same OSM heights, less control) |
| Missing heights | Estimate: `building:levels` x 3 m, else a flagged default; mark every estimate in the data (`height_src`) | Google Open Buildings 2.5D Temporal raster (covers Thailand, but 4 m effective resolution and unvalidated in Asia) |
| Roads | Overture transportation segments, or OSM roads, in PMTiles | OSM Overpass for a small bbox at runtime |
| Road width | Estimate (tags if present, else lanes, else class default, else measured building gap), always labelled | User override |
| Basemap | OpenFreeMap style (no key, no hosting) for the 48 h build; own Protomaps extract on R2 as the upgrade | - |
| Terrain | Ignore (flat) | Terrarium / Copernicus DEM tiles |
| 3D engine | MapLibre GL JS 6.x, fill-extrusion for context buildings, Three.js custom layer (or a second fill-extrusion layer) for the envelope | deck.gl via MapboxOverlay |
| Drawing | Terra Draw + MapLibre adapter | maplibre-gl-terradraw plugin |
| Parcels | Not available openly for Bangkok as far as I could verify. Let the user draw. | - |

The most important finding: **building height data in Bangkok is very sparse in every open source.** Plan for estimated heights everywhere, and design the UI so estimates are visibly different from real tags.

---

## 1. Building footprints with heights

### 1.1 Measured coverage (tested)

I queried the Overture Maps buildings theme directly from its public S3 bucket with DuckDB (release `2026-11-18.0`). Releases currently listed in the bucket: `2026-10-21.0` and `2026-11-18.0`.
Source listing: https://overturemaps-us-west-2.s3.amazonaws.com/?list-type=2&prefix=release/&delimiter=/ (tested, high).

Counts of footprints whose bbox lies fully inside each box (so edge buildings are excluded):

| Area (lon/lat box) | Buildings | with `height` | with `num_floors` | from OSM | from Microsoft | from Google | median height of those with height |
|---|---|---|---|---|---|---|---|
| Sukhumvit (100.55-100.575, 13.725-13.745) | 7,269 | 162 (2.2%) | 1,087 (15%) | 4,237 | 502 | 2,530 | 12 m |
| Sathorn (100.515-100.535, 13.715-13.73) | 6,725 | 11 (0.2%) | 1,636 (24%) | 4,668 | 355 | 1,702 | 114 m |
| Silom (100.52-100.54, 13.72-13.735) | 5,631 | 59 (1.0%) | 2,034 (36%) | 4,665 | 129 | 837 | 8 m |
| Ratchada (100.56-100.58, 13.76-13.785) | 12,868 | 4 (0.03%) | 1,898 (15%) | 6,530 | 842 | 5,496 | 71 m |
| Central Bangkok (100.48-100.62, 13.68-13.82) | 424,039 | 737 (0.17%) | 19,891 (4.7%) | 173,739 | 43,593 | 206,707 | 8 m (max 318 m) |

Source dataset split in the central box (first listed source per feature): Google Open Buildings 206,707 / OpenStreetMap 173,739 / Microsoft ML Buildings 43,593. **All 737 heights and all 19,891 floor counts come from OpenStreetMap-sourced features; the Google and Microsoft features have zero height, floors, or roof shape.** (Tested, high. Esri Community Maps contributed 0 features in these boxes.)

Meaning:
- Fewer than 1 in 500 Bangkok central buildings has a numeric height; about 1 in 20 has a floor count. Even in the best-mapped area (Silom) only about 1 in 3 has floors.
- The footprint data itself is good: about 424k footprints in central Bangkok, with Google/Microsoft ML footprints filling in where OSM is thin. But those ML footprints carry no height at all.
- Caveat: these are Overture's OSM-derived values (Overture snapshots and conflates OSM). Live OSM may be slightly higher. I could not run a matching live Overpass count, see 1.2.

Overture schema and licence: the buildings theme is ODbL (because OSM is included); sources are OSM (highest conflation priority), Esri Community Maps, Microsoft and Google ML footprints and others; features with height >= 900 m are excluded. Source: https://docs.overturemaps.org/guides/buildings/ (high). Required attribution on that page's own map: "OpenStreetMap contributors, OvertureMaps Foundation" (medium, copied from the page's map credit, not from the licensing page).

Reproduce (DuckDB 2.0.1, Python): `read_parquet('s3://overturemaps-us-west-2/release/2026-11-18.0/theme=buildings/type=building/*', hive_partitioning=1)` filtered on `bbox.xmin/xmax/ymin/ymax`, region `us-west-2`. Each box query took roughly 10-60 s.

### 1.2 OSM live coverage via Overpass (mostly UNVERIFIED)

I tried to count `building`, `height`, `building:levels` tags live. Public Overpass endpoints were mostly unusable from this machine: `overpass-api.de` timed out, `overpass.kumi.systems` and `overpass.private.coffee` returned "osm3s_base ... No such file", `overpass.openstreetmap.fr` is allow-list only, `maps.mail.ru` returned empty. One mirror (`z.overpass-api.de`) answered one query:
`nwr[building]["building:levels"](13.715,100.515,13.745,100.575)` returned **6,114** (tested, medium - single run; the other queries on that mirror failed with a "server too busy" error). The total-building and `height` counts for the same box failed, so no percentage can be given from live OSM.
**UNVERIFIED: live OSM height/levels percentages per district.** The Overture-derived numbers above are the verified ones.

Overpass fair-use: about 10,000 requests/day and about 1 GB/day on the public servers, heavy users shed first, HTTP 429 when rate-limited, slots shown at `/api/status`. Source: https://dev.overpass-api.de/overpass-doc/en/preface/commons.html (high). Main instance is "community use only; commercial use discouraged": https://wiki.openstreetmap.org/wiki/Overpass_API (high). Conclusion: do not make the browser hit Overpass for the main data path; use it only as an optional single-plot refinement, with a fallback.

### 1.3 OSM tag meaning (for estimation)

- `building:levels` = above-ground levels, excluding roof levels and underground levels. https://wiki.openstreetmap.org/wiki/Key:building:levels (high)
- `height` = ground to highest point, includes roof. Same page (high).
- OSM wiki states renderers assume about 3 m per level when no height tag is present. Same page (high).

### 1.4 Google Open Buildings 2.5D Temporal

- Raster, not vector footprints: per-pixel building presence, building height, fractional building count.
- Coverage includes Thailand (Africa, South Asia, SE Asia, Latin America and Caribbean). Annual 2016-2023. Effective resolution about 4 m (files at 50 cm). Height capped at 100 m, to be used only where presence is confident. **Height accuracy (MAE 1.5 m) was evaluated only in North America, Europe and Japan**, so Bangkok accuracy is unknown. Licence CC BY-4.0 or ODbL (your choice). Access: Earth Engine collection `GOOGLE_Research_open-buildings-temporal_v1`, or GeoTIFFs from Google Cloud Storage.
- Source: https://sites.research.google/gr/open-buildings/temporal/ (high).
- Cap at 100 m is a real problem in Bangkok central (Overture shows up to 318 m; Sathorn median of tagged buildings 114 m), so this is only usable for low and mid-rise estimation.
- Verdict: a research fallback for filling heights of the Google/Microsoft-only footprints. Not a 48-hour path (needs raster download, per-building zonal statistics, then re-tiling). Use only if time remains. UNVERIFIED: file sizes for Bangkok tiles and how to download them without a Google account.

Google Open Buildings v3 footprints (2D) are already inside Overture; no heights there (tested: 0 heights for Google-sourced features).

### 1.5 BMA / Thai open data

- A BMA dataset named `BDCTL_POLYGON` (building construction and use control) is listed on the Thai open data portal; I could not open the page (host certificate error) so **fields, height content, format and licence are UNVERIFIED**. Search result: https://dev.data.go.th/en/dataset/bdctl_polygon (low).
- A 2024-2025 research literature states the open Bangkok footprint layer lacks heights and estimates them from satellite/ML: https://mdpi.com/2072-4292/17/7/1204 (medium, abstract-level from a search snippet; did not read the paper).
- BMA has an open-data executive order (ODI): https://theodi.org/news-and-events/blog/open-bangkok-turning-the-capital-of-thailand-into-an-open-city/ (medium). That does not mean a building-height layer exists.
- OSM wiki Thailand data-sources page says Thai government GIS data is presumed copyrighted and unsuitable for OSM import. https://wiki.openstreetmap.org/wiki/Thailand/Data_sources (high). Applies to OSM import, not necessarily to your own use, but it signals licence risk.
- Result: no verified open Thai government building-height layer. **Needs a human** to check BDCTL_POLYGON in a browser.

### 1.6 Recommendation: footprints and heights

Primary: Overture buildings, Bangkok bbox, converted to PMTiles (see section 3) with these attributes per building: `height` (measured, if any), `num_floors`, `class`, `subtype`, source, plus computed `h_est` and `h_src`.
Fallback: OSM-only buildings through an existing vector tile service. OpenFreeMap exposes layer `building` with fields `render_height`, `render_min_height`, `colour`, `hide_3d` (tested on its TileJSON, high). The Protomaps basemap layer `buildings` exposes `height`, `min_height`, `kind`, `kind_detail` (tested on the extract I made, high). How either computes its height when only levels exist: UNVERIFIED.

Height rule, with labels (this is my proposed design, not a sourced standard):
1. `height` tag present: use it, `h_src = "measured_osm"`.
2. else `num_floors` present: `num_floors x 3.0 m` (OSM wiki default of about 3 m/level), `h_src = "estimated_levels"`. Note Bangkok commercial floors are often taller than 3 m, so keep the 3.0 m as a documented, user-editable constant. UNVERIFIED: typical Bangkok floor-to-floor height.
3. else: default by footprint area/neighbourhood, `h_src = "assumed_default"` (e.g. a flat 9-12 m low-rise, 4-5 storeys, for most mid-city buildings). The only evidence for a default in this research is the 8 m median of the tagged Overture buildings in central Bangkok, which is biased because mappers tag notable buildings. Treat any default as low confidence and show it in a lighter/hatched colour with a legend entry "estimated height".
4. In the UI: show a tooltip "Height: 42 m (from OSM tag)" vs "Height: ~12 m (assumed - no data)". Allow the user to override the height of neighbouring buildings, and of tall towers in particular, because wrong tall neighbours matter most for a massing study.

---

## 2. Roads and widths

### 2.1 What exists (tested)

Overture transportation segments in the central box (subtype `road`): **79,952 segments**. Of these, only **903 (1.1%) have a `width_rules` entry**; 5,547 have `road_flags`. By class: residential 33,736 (404 with width), service 20,858 (56), footway 8,838, secondary 3,665 (28), primary 3,357 (0 with width), tertiary 2,812 (114), motorway 432 (0), trunk 45 (0). (Tested, high.)
The Overture segment schema columns I observed include `width_rules`, `road_surface`, `road_flags`, `speed_limits`, `subclass_rules` and no `lanes` column. So lane counts are not in Overture segments (high, from `DESCRIBE` output).

Protomaps basemap `roads` layer: has `kind`, `kind_detail`, `oneway`, `is_bridge`, `is_tunnel`, `name` etc. but **no width and no lanes** fields (tested on the extract, high). OpenFreeMap `transportation` layer: `class`, `subclass`, `oneway`, `brunnel`, `surface`... no width/lanes (tested, high). So for widths you need your own road extraction.

OSM `lanes` and `width` coverage on Bangkok roads: **UNVERIFIED** (Overpass unavailable, see 1.2). Do not assume. Given Overture's 1.1% `width_rules` figure (which is mostly sourced from OSM), expect `width` to be rare.

### 2.2 Estimating road width (proposed methods, not sourced standards)

Use this order and store `w_src`:
1. `width` tag / Overture `width_rules`: `w_src = "tagged"`.
2. `lanes` tag (needs OSM extraction): `lanes x 3.0-3.5 m` plus shoulder/footpath allowance: `w_src = "estimated_lanes"`. UNVERIFIED which lane width fits Bangkok.
3. Measured gap: for the road centreline near the plot, cast perpendicular rays left and right from sample points every ~10 m to the nearest building footprint edge; take the median of (left + right) distances. This gives the building-face-to-building-face width (public right-of-way plus any front setback), `w_src = "measured_gap"`. It over-estimates legal right-of-way (setbacks) and breaks where the street is open (canals, parks, car parks). Cap or discard samples with no hit within about 40 m. This is doable client-side with Turf (`@turf/turf` 7.5.1) in a few hundred lines.
4. Class default (primary/secondary/tertiary/residential/service), `w_src = "default_by_class"`; lowest confidence.
Always show the estimate and let the user type the real right-of-way. The legal measure used by the Building Control Act is the **public road width (right-of-way)**, which is not the paved width. This matters because the gap method returns something larger.

### 2.3 Which road a plot "faces"

Proposed algorithm (standard geometry, no source needed):
1. Take each edge of the drawn polygon. Skip edges that touch other buildings/plots (not measurable without cadastre, so just use all edges).
2. For each edge, find roads whose centreline is within ~30 m of the edge midpoint (Turf `nearestPointOnLine`) and where the road's closest point projects within the edge's extent, and the road runs roughly parallel (angle within about 30 degrees).
3. The "frontage" is the edge or edges with the nearest drivable road (exclude footway, steps, path, cycleway, service where a better road exists); if two different roads qualify (corner plot), list both and compute the larger-width road as the one used by rules that need "the widest adjacent road", but let the user pick.
4. Always display "Facing: Sukhumvit Rd (est. 28 m, measured gap)" and a button to change.

### 2.4 Regulation context (outside this track, flagged for a human)

- Bangkok Post: height capped at 23 m where the access soi is under 10 m wide, and such buildings limited to 10,000 sq m. https://www.bangkokpost.com/business/news/1676200/high-rises-skirt-law-to-spring-up-in-narrow-sois (medium; news, single source).
- A Bangkok planning presentation lists extra-large building conditions on roads of at least 10/12/16/30 m right-of-way or within 500 m of MRT: https://fr.slideshare.net/shrdcinfo/urban-management-policy-training-bangkok-city-presentation (low; slides, read only via a search snippet).
- Tilleke & Gibbins on commercial building area limits by road width (300 sq m on 16 m roads, 500 sq m on 30 m roads in the snippet): https://www.tilleke.com/insights/new-approach-commercial-building-rules-bangkok/3/ (low-medium; snippet only).
- FAR depends on the zone from the Bangkok Comprehensive Plan, not only on road width. Hearsay from a Thai paper snippet (low).
- I could **not** confirm any "height <= 2 x road width" rule or a FAR-by-road-width table. UNVERIFIED. A Thai planning lawyer or architect must confirm rules before the tool displays "allowed" envelopes. Present envelopes as indicative.

---

## 3. Delivering data to the browser without a server

### 3.1 Options compared

| Route | Verdict |
|---|---|
| Overpass at runtime | Rate limits and flaky (see 1.2). Optional only. |
| Overture GeoParquet queried in browser (DuckDB-WASM) | Works in principle; heavy (WASM plus range reads on a large partitioned dataset), not tested. UNVERIFIED in-browser. I did verify DuckDB can query it server-side from a laptop. |
| Overture ready-made PMTiles | I probed two guessed URLs (`tiles.overturemaps.org`, and `overturemaps-tiles-us-west-2-beta.s3...`) and both failed (404/NoSuchBucket). **UNVERIFIED whether an official Overture buildings PMTiles exists.** Do not rely on it. |
| **Pre-build own PMTiles from Overture (recommended)** | Build once on laptop: DuckDB -> GeoJSON lines -> tippecanoe -> `bangkok-buildings.pmtiles` -> R2. tippecanoe not installed here (UNVERIFIED install; it is available on Homebrew in general). Output size UNVERIFIED (estimate: tens of MB for about 0.4-1.5 M buildings with a few attributes). |
| Protomaps extract of the OSM basemap | Verified and fast, see 3.2, but only OSM buildings with raw OSM height. |

### 3.2 Protomaps PMTiles extract (tested)

- Daily build exists: `https://build.protomaps.com/20261201.pmtiles`, HTTP 200, `content-length: 139983903117` (about 140 GB; Protomaps docs say "roughly 120 gigabytes", so the figure grows). Basemap schema `version 4.15.2`, built with planetiler 0.10.2, zoom 0-15, attribution OpenStreetMap. Docs: https://docs.protomaps.com/basemaps/downloads (high).
- Tool: `go-pmtiles` v1.31.2 (GitHub release, Darwin arm64), `pmtiles extract INPUT OUTPUT --bbox=minLon,minLat,maxLon,maxLat [--maxzoom=N]`. Docs: https://docs.protomaps.com/pmtiles/cli (high).
- I ran `pmtiles extract https://build.protomaps.com/20261201.pmtiles OUT --bbox=...` (tested):

| bbox | maxzoom | tiles | archive size | requests |
|---|---|---|---|---|
| Central Bangkok 100.48,13.68,100.62,13.82 | 15 (default) | 297 | **12.6 MB** (actually written) | 34 |
| Metro 100.30,13.50,100.90,14.00 (dry run) | 14 | 968 | 22 MB | 50 |
| Metro 100.30,13.50,100.90,14.00 (dry run) | 15 | 3,646 | **46 MB** | 56 |

- The central extract is saved at `/Users/avigaba/Documents/Development/general-machines/research/data-samples/bangkok-central-protomaps.pmtiles` (12.6 MB; metadata checked: layers include `buildings` with `height`, `min_height`; `roads`; bounds as above).
- Note: the central extract was cut at the default max zoom (15). Protomaps docs say each added zoom roughly doubles size.
- Protomaps asks users not to hotlink (copy to own storage); URLs "may change". Licence: ODbL Produced Work, OpenStreetMap attribution required. https://docs.protomaps.com/basemaps/downloads (high).

### 3.3 Host in Cloudflare R2

- R2 supports HTTP Range requests and the Protomaps docs recommend it; no egress fees, only per-request fees (each tile read is one GET). CORS is required if the app is on a different domain: allowed methods GET and HEAD, allowed headers `range` and `if-match`, exposed header `etag`, max age 3000 s; apply in dashboard or with `wrangler r2 bucket cors set`. Upload with rclone (`--s3-chunk-size=256M`) or `pmtiles upload`. Source: https://docs.protomaps.com/pmtiles/cloud-storage (high).
- Browser side: `npm i pmtiles` (4.5.0), then `maplibregl.addProtocol("pmtiles", new Protocol().tile)` and a source `url: "pmtiles://https://<r2-public-domain>/bangkok.pmtiles"`; register once at startup. https://docs.protomaps.com/pmtiles/maplibre (high).
- Serving from a custom domain on the same zone as the app avoids CORS and gets edge caching. UNVERIFIED in this session (Cloudflare docs not fetched). R2 pricing/free tier: UNVERIFIED (not fetched).

### 3.4 Basemap styles, licence, attribution

- **OpenFreeMap** (tested): TileJSON `https://tiles.openfreemap.org/planet` returns 200, tiles path currently `.../planet/20261122_124456_pt/{z}/{x}/{y}.pbf`; style `https://tiles.openfreemap.org/styles/liberty` returns 200. Styles offered: Positron, Bright, Liberty, Dark, Fiord, 3D. Credit shown: "OpenFreeMap (c) OpenMapTiles Data from OpenStreetMap". The quick-start page states no usage limit for normal map use and asks heavy savers to sponsor; it states no licence terms there (so check openfreemap.org terms: UNVERIFIED). https://openfreemap.org/quick_start/ (medium). Pro: zero hosting, no key. Con: third-party dependency, and the tile URL embeds a build date that rotates (always load via the TileJSON/style, never hard-code the path).
- **Protomaps basemap style** from your own R2 file: needs the `@protomaps/basemaps` style package plus glyphs/sprites hosted somewhere. UNVERIFIED in this session (not fetched or tested). Fine as an upgrade.
- Attribution to show in the map footer: "(c) OpenStreetMap contributors" always; add "Overture Maps Foundation" for Overture-derived buildings; add "OpenFreeMap / OpenMapTiles" if using that style.

---

## 4. Elevation and terrain

- Bangkok is extremely flat: reported 0.5-2 m above mean sea level; Bangkok Post 50 cm to 2 m; IGES paper 1-2 m for the Lower Chao Phraya basin. https://www.iges.or.jp/en/publication_documents/pub/peer/en/1203/IRES_Vol.6-2_307.pdf and https://bangkokpost.com/print/640784 (medium; read only via search snippets). Subsidence up to about 2-3 cm/year is reported (medium).
- Conclusion: **ignore terrain**. Put the base at y = 0 and buildings extruded from 0. The error from terrain is smaller than the error in the height estimates. Flag for elevated roads/expressways and bridges: buildings under or beside them are unaffected, but `min_height` parts (bridges) may look odd; hide `building:part` bridges. UNVERIFIED as a real problem.
- If needed later: AWS Terrain tiles (Terrarium PNG) at `https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{z}/{x}/{y}.png`; tested one tile returned 200 (33 KB, high) - licence/attribution UNVERIFIED; Copernicus DEM 30 m COG on S3, tested one tile `Copernicus_DSM_COG_10_N13_00_E100_00_DEM.tif` returned 200, 29.7 MB (high for existence). MapLibre can consume Terrarium raster-dem for terrain; not tested.

---

## 5. 3D in the browser

### 5.1 Versions on npm (queried live 2026-12-04, registry.npmjs.org `/latest`)

| Package | Version | Licence |
|---|---|---|
| maplibre-gl | 6.20.0 (published 2026-11-27); dist-tags also `latest-5` = 5.24.1, `next` = 6.0.0-22 | BSD-3-Clause |
| three | 0.187.0 | MIT |
| deck.gl | 9.4.2 (also @deck.gl/mapbox 9.4.2) | MIT |
| cesium | 1.148.1 | Apache-2.0 |
| terra-draw | 1.40.0 | MIT |
| terra-draw-maplibre-gl-adapter | 1.5.0 (peer: maplibre-gl >=4, terra-draw ^1.0.0) | MIT |
| @watergis/maplibre-gl-terradraw | 1.17.0 | MIT |
| @mapbox/mapbox-gl-draw | 1.5.2 | ISC |
| pmtiles | 4.5.0 | BSD-3-Clause |
| @turf/turf | 7.5.1 | MIT |
| next | 16.5.0 | MIT |
| @opennextjs/cloudflare | 1.20.19 | MIT |

All high (tested).

### 5.2 Bundle sizes (measured from CDN files, gzip -9)

- maplibre-gl 6.20.0: `dist/maplibre-gl.mjs` 1.12 MB raw / **301 KB gzip**; worker `maplibre-gl-worker.mjs` 557 KB raw / **159 KB gzip** (about 460 KB gzip total).
- three 0.187.0 `three.module.min.js`: 392 KB raw / **89 KB gzip** (whole library; tree-shaking will cut it).
- deck.gl 9.4.2 `dist.min.js` (whole bundle): 2.09 MB raw / **580 KB gzip** (a tree-shaken app with a few layers will be smaller; not measured).
- cesium 1.148.1 `Build/Cesium/Cesium.js`: 6.1 MB raw / **1.78 MB gzip**, plus separately served Workers/Assets/Widgets folders (not measured).
- terra-draw 1.40.0 `terra-draw.module.js`: 280 KB raw / **51 KB gzip**.
- pmtiles 4.5.0 `pmtiles.js`: 20 KB raw / 8 KB gzip.
All high (measured).

### 5.3 Comparison

| | MapLibre fill-extrusion | MapLibre + Three.js custom layer | deck.gl (MapboxOverlay, interleaved) | CesiumJS |
|---|---|---|---|---|
| Extruded context buildings from PMTiles | Native. `fill-extrusion-height`/`-base` support data-driven expressions (since GL JS 0.27.0 per style spec). Best fit for tiled data | Possible but you must parse and mesh tiles yourself | Possible with a TileLayer plus SolidPolygonLayer or GeoJsonLayer (`extruded: true`, `getElevation`) | Needs 3D Tiles or GeoJSON; heavy |
| Custom envelope mesh (setbacks, stepped, sloped) | Stack several extrusions with `base`/`height` per tier; no sloped roofs or angled planes (flat tops only) | Full freedom: arbitrary meshes, transparency, wireframe, shadows | Polygon extrusion only, or SimpleMeshLayer/ScenegraphLayer | Full, but heavy |
| Picking | `queryRenderedFeatures` / click events (standard MapLibre API; not re-verified this session) | Own raycasting with Three.js | `pickObject` etc. available on the overlay (verified in docs) | Built in |
| Draw polygons on map | Yes, via Terra Draw | Same | Same, Terra Draw runs on the base map | Different API; no maplibre adapter |
| Laptop performance with about 100k buildings in view | Good (GPU extrusion from tiles; tiles limit what is loaded) | Depends on your code | Good, but you carry a bigger bundle | Heavy |
| Gzip bundle | MapLibre only, about 460 KB with worker | MapLibre + about 90 KB Three | MapLibre + up to about 580 KB | 1.78 MB+ |
| Next.js/Cloudflare fit | Client-only component (`dynamic(..., {ssr:false})`) | Same | Same | Same, plus static asset hosting for Workers/assets folders |

Verified specifics:
- fill-extrusion properties: `fill-extrusion-height`, `-base`, `-color`, `-opacity` (data-driven opacity not supported), `-vertical-gradient`, `-pattern`; where extrusions overlap only the nearest surface is drawn (so a transparent envelope over opaque buildings has limits). https://maplibre.org/maplibre-style-spec/layers/ (high).
- deck.gl MapboxOverlay: interleaved mode shares the base map's GL context and places layers using `beforeId`; the page documents Mapbox GL JS API and links a separate MapLibreOverlay page (I did not read it). Interleaving not supported with WebGL1-only base maps. https://deck.gl/docs/api-reference/mapbox/mapbox-overlay (high for what it says; MapLibre 6.x compatibility UNVERIFIED).
- deck.gl SolidPolygonLayer: `extruded: true`, `getElevation`, `pickable`. https://deck.gl/docs/api-reference/layers/solid-polygon-layer (high).
- MapLibre custom layer + Three.js: the official example exists but I could not open its page (404 on the guessed URL), so exact API for v6 is UNVERIFIED. The `CustomLayerInterface` exists in MapLibre in general (medium, background knowledge, not verified this session).
- OpenNext for Cloudflare: Next.js 16 (all minors) and latest 15 supported; Node.js runtime on Workers; worker size limit 3 MiB (free) / 10 MiB (paid), gzip-compressed size. https://opennext.js.org/cloudflare (high). A client-only MapLibre bundle is served as static assets, so the Worker size limit should not apply to it (UNVERIFIED but standard).

### 5.4 Recommended architecture

- **MapLibre GL JS 6.x** + `pmtiles` protocol, basemap from OpenFreeMap (48 h build) or own PMTiles.
- Context buildings: one `fill-extrusion` layer from the Bangkok buildings PMTiles, `fill-extrusion-height: ["coalesce", ["get","height"], ["get","h_est"]]`, colour by `h_src` so estimated heights look different (e.g. measured = solid grey, estimated = lighter/tinted).
- Envelope: start with a **second fill-extrusion layer from GeoJSON** (one polygon per tier, with `base` and `height`), which is 1-2 hours of work and picks up lighting, camera and depth sorting for free. Only if the design needs sloped planes (e.g. daylight-angle envelopes) or transparency does it make sense to add a **Three.js custom layer** (+about 90 KB gzip). This is my recommendation, not verified benchmarking.
- Draw: Terra Draw.
- Geometry maths: Turf modules (`area`, `buffer`, `nearestPointOnLine`) - import individual `@turf/*` packages rather than `@turf/turf`.
- App shell: client-only React page. For Cloudflare, prefer a **static export or plain Vite SPA served from Workers static assets / Pages** plus R2 for tiles. Use Next.js + `@opennextjs/cloudflare` only if you need server routes. Rationale: fewer moving parts in 48 h (opinion).
- Not recommended: CesiumJS (1.78 MB gzip, no benefit on flat terrain, no easy fit with OSM footprints). deck.gl is a reasonable alternative if you need many analytical overlays, but it duplicates what MapLibre already does for this scope.

---

## 6. Drawing the plot

| Option | Version | Notes |
|---|---|---|
| **Terra Draw** + `terra-draw-maplibre-gl-adapter` | 1.40.0 / 1.5.0 | Actively maintained; library-agnostic (adapter supports MapLibre GL JS v4/5 per README; the adapter's npm peer range is `maplibre-gl >=4`, so v6 is permitted by the peer range but not tested by me) |
| `@watergis/maplibre-gl-terradraw` | 1.17.0 | Ready-made MapLibre control wrapping Terra Draw; not examined in detail |
| `@mapbox/mapbox-gl-draw` | 1.5.2 | Works with MapLibre only via style patches (needs CSS class renames); older, unverified for v6; avoid |

Terra Draw capabilities (from its guides, https://raw.githubusercontent.com/JamesLMilner/terra-draw/main/guides/4.MODES.md, high):
- Modes: polygon, rectangle, angled-rectangle, freehand, circle, linestring, point and others, plus a select mode.
- **Vertex editing**: select mode supports draggable features, draggable coordinates, midpoints (add vertex by dragging a midpoint, midpoints themselves draggable), insert/delete coordinates, plus scaling/rotating/resizing options.
- **Snapping**: polygon mode can snap to coordinates (`toCoordinate`) or line segments (`toLine`) of features in the same mode, plus `toCustom` (any function) and `toFeature`; also degree/angle snapping. Snapping is among Terra Draw features, but "As of writing you can snap between features in the same mode" - so snapping to the OSM building outlines or road centrelines needs `toCustom` fed from queried MapLibre features (extra work, UNVERIFIED how well it performs).
- **Validation**: built-in `ValidateMinAreaSquareMeters`, `ValidateMaxAreaSquareMeters`, `ValidateNotSelfIntersecting`.
- **Area calculation**: not provided as a general API (only the min/max-area validators use it internally). Use `@turf/area` (geodesic, square metres) and display it; convert to rai/ngan/wah (1 rai = 1,600 m2, 1 ngan = 400 m2, 1 sq wah = 4 m2; these are standard Thai units from my background knowledge, not fetched here - low-medium) next to m2.
- GeoJSON features come out of the store; save as GeoJSON in localStorage/URL.

Recommendation: **Terra Draw** with polygon mode (snapping on, `ValidateNotSelfIntersecting`) and select mode (draggable coordinates and midpoints), then `@turf/area`. Also accept GeoJSON/KML paste/upload for users who already have the plot outline (not researched; trivial with Turf).

---

## 7. Cadastral parcels (Department of Lands)

Finding: **I could not verify any openly licensed, bulk, Bangkok-wide parcel dataset.** What I found:
- The Thai open data portal lists some Department of Lands datasets, e.g. parcels for Samut Songkhram province (https://data.go.th/en/dataset/landparcel-samutsongkhram) and a WMS of public-benefit land parcels (น.ส.ล.) for 77 provinces, listed with CC BY (https://data.go.th/en/dataset/nsl-dol). I could not open either page (HTTP 403 from my fetch), so formats and licence are only from a search summary (low). Public-benefit parcels are a niche subset, not ordinary private plots.
- A registry entry says the DOL runs a geoportal `portal.dol.go.th` with OGC WMS/WFS/WMTS and "open" access mode; the host answered 302 redirects when I curled it, and I did not get a capabilities document. Whether Bangkok private parcels are served, and under what licence, is UNVERIFIED (low).
- DOL's LandsMaps viewer exists as a public viewer; I found no terms of use permitting bulk reuse (low). A 2026 tender suggests DOL licenses Google Maps for it.
- A 2015 Open Knowledge index rated Thai cadastral data as not open; this may be out of date.
- OSM wiki says government GIS data is presumed copyrighted. https://wiki.openstreetmap.org/wiki/Thailand/Data_sources (high).
- A source.coop repository "smartmaps/sugi" (UN Smart Maps / JICA study) mentions Thai parcels; page returned 200, contents UNVERIFIED.

Plain statement: for the 48-hour build, assume **no open parcel data**. The user draws the plot (or pastes a GeoJSON polygon, or later enters a title-deed number if a licensed source is arranged). Show area in m2 and in rai/ngan/wah. Add a disclaimer that the drawn shape is not a surveyed boundary.

---

## 8. Unverified / needs a human

1. Live OSM coverage (percent of buildings with `height` / `building:levels`, and roads with `lanes` / `width`) in Sukhumvit, Sathorn, Silom, Ratchada: public Overpass endpoints failed. Re-run from a normal network with `out count;`. (One data point: 6,114 building ways/relations with `building:levels` in 13.715-13.745 N, 100.515-100.575 E.)
2. Contents, fields, licence of BMA `BDCTL_POLYGON` and the DOL parcel datasets on data.go.th and portal.dol.go.th. Open them in a browser; ask DOL (ltpo@dol.go.th was suggested by a search result, medium) about terms.
3. Whether any official Overture-hosted buildings PMTiles exists. If not, the pipeline is DuckDB -> tippecanoe -> PMTiles; tippecanoe not installed or tested here; resulting file size unknown.
4. How OpenFreeMap and Protomaps derive `render_height` / `height` when only levels exist; and OpenFreeMap's terms for production use.
5. Protomaps basemap style hosting (glyphs/sprites) from your own R2.
6. R2 pricing and free-tier limits; custom-domain/CORS behaviour (docs not fetched).
7. MapLibre GL JS 6.x custom layer API with Three.js 0.187 (example page not reachable); deck.gl `MapboxOverlay` compatibility with MapLibre 6.x; Terra Draw MapLibre adapter with maplibre-gl 6.x (peer range allows it; not run).
8. Legal rules: any height-to-road-width ratio, FAR by zone, the 23 m / 10 m soi rule, and which "road width" is legally measured. Needs a Thai architect/lawyer. Present envelopes as indicative only.
9. Typical Bangkok floor-to-floor height and a sensible default height for untagged buildings (the 3 m/level and 8 m median are weak proxies).
10. Google Open Buildings Temporal: accuracy in Bangkok (validated only in N. America, Europe, Japan) and practical download route.
11. Thai area-unit conversions (rai/ngan/wah) were from background knowledge; confirm.

---

## 9. Source list

- Overture S3 listing (tested): https://overturemaps-us-west-2.s3.amazonaws.com/?list-type=2&prefix=release/&delimiter=/
- Overture buildings guide: https://docs.overturemaps.org/guides/buildings/
- Google Open Buildings 2.5D Temporal: https://sites.research.google/gr/open-buildings/temporal/
- Overpass fair use: https://dev.overpass-api.de/overpass-doc/en/preface/commons.html
- OSM wiki Overpass instances: https://wiki.openstreetmap.org/wiki/Overpass_API
- OSM wiki building:levels / height: https://wiki.openstreetmap.org/wiki/Key:building:levels
- OSM wiki Thailand data sources: https://wiki.openstreetmap.org/wiki/Thailand/Data_sources
- Protomaps downloads: https://docs.protomaps.com/basemaps/downloads
- Protomaps CLI: https://docs.protomaps.com/pmtiles/cli
- Protomaps cloud storage (R2): https://docs.protomaps.com/pmtiles/cloud-storage
- PMTiles with MapLibre: https://docs.protomaps.com/pmtiles/maplibre
- Protomaps build file (tested): https://build.protomaps.com/20261201.pmtiles
- go-pmtiles releases: https://github.com/protomaps/go-pmtiles/releases
- OpenFreeMap quick start: https://openfreemap.org/quick_start/ ; TileJSON https://tiles.openfreemap.org/planet ; style https://tiles.openfreemap.org/styles/liberty
- MapLibre style spec layers: https://maplibre.org/maplibre-style-spec/layers/
- deck.gl MapboxOverlay: https://deck.gl/docs/api-reference/mapbox/mapbox-overlay ; SolidPolygonLayer https://deck.gl/docs/api-reference/layers/solid-polygon-layer
- OpenNext Cloudflare: https://opennext.js.org/cloudflare
- Terra Draw: https://github.com/JamesLMilner/terra-draw ; modes guide https://raw.githubusercontent.com/JamesLMilner/terra-draw/main/guides/4.MODES.md
- npm registry (versions): https://registry.npmjs.org/<package>/latest ; bundle files via https://cdn.jsdelivr.net/npm/
- Terrain tiles (tested): https://s3.amazonaws.com/elevation-tiles-prod/terrarium/10/814/482.png ; Copernicus DEM tile (tested) https://copernicus-dem-30m.s3.amazonaws.com/Copernicus_DSM_COG_10_N13_00_E100_00_DEM/Copernicus_DSM_COG_10_N13_00_E100_00_DEM.tif
- Elevation of Bangkok: https://www.iges.or.jp/en/publication_documents/pub/peer/en/1203/IRES_Vol.6-2_307.pdf ; https://bangkokpost.com/print/640784
- Thai open data (unopened): https://data.go.th/en/dataset/landparcel-samutsongkhram ; https://data.go.th/en/dataset/nsl-dol ; https://dev.data.go.th/en/dataset/bdctl_polygon
- Bangkok building rules (snippets): https://www.bangkokpost.com/business/news/1676200/high-rises-skirt-law-to-spring-up-in-narrow-sois ; https://www.tilleke.com/insights/new-approach-commercial-building-rules-bangkok/3/
- Bangkok height estimation research: https://mdpi.com/2072-4292/17/7/1204
- ODI on Open Bangkok: https://theodi.org/news-and-events/blog/open-bangkok-turning-the-capital-of-thailand-into-an-open-city/
- Files made: `/Users/avigaba/Documents/Development/general-machines/research/data-samples/bangkok-central-protomaps.pmtiles` (12.6 MB). Scratch tools (DuckDB venv, pmtiles binary) are in `~/wt/venv-research` and `~/wt/pmt`, outside the project.
