# Research summary (one page)

Full reports with every source: `research/01-zoning.md`, `02-building-rules.md`, `03-site-data-and-map-stack.md`, `04-geometry-and-massing.md`.

## The law in force
- Bangkok Comprehensive Plan B.E. 2556 (2013) is still applied. Its 4th revision is a draft, expected around 2027. The legal mechanism keeping 2556 in force was not found in text (assumption, flagged).
- Zone rules used: ย.7 FAR 5 OSR 6%, ย.9 FAR 7 OSR 4.5%, ย.10 FAR 8 OSR 4%. Confirmed in both the Regulation text and the BMA zone layer.
- OSR is open space as a share of total floor area, at least half permeable.
- Height: at most 2 × the distance to the opposite road edge. Corner or two-road plots use the wider road.
- Setbacks depend on road width and building height (see `TECHNICAL_FRAMEWORK.md` §3).

## Data
- Official BMA public map server: zones with FAR and OSR, roads with right-of-way width, 2569 building survey with heights. Far better than open data (Overture heights 0.17%, road widths about 1%).
- One server refuses non-Thai connections. A second, Cloudflare-fronted server works. Local DNS blocked bangkok.go.th, so the public address was pinned.
- No open land parcel data. Users draw plots.

## Things the AI got wrong or missed, and how we caught them
- Research agents could not reach the BMA map and suggested hand-digitising. Asking for alternate routes found the second BMA host with all three datasets.
- Sub-zone ย.9-4 is FAR 6 in the BMA layer, against FAR 7 in the law. Found by listing distinct values instead of trusting one sample.
- A research agent used another candidate's public repo for this brief as a "source". Spotted from its file list (same stages, AI transcripts), then excluded.
- Next.js 16.5 and Cache Components broke on Cloudflare at runtime though the build passed. Caught by checking the live URL, not the build log.
- A VPN "Thailand" server was really in Singapore. Caught by checking the exit IP's network owner.

## Open questions (shown as assumptions in the tool)
- Which floor areas FAR excludes (parking, shafts, balconies).
- Whether the FAR bonus applies to a private condo.
- Medium-confidence clauses from scrambled Thai text (two-road rule, chamfer length).
