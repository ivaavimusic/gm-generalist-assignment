# Data notice

This repository and the live tool include a small extract of public map data
published by the **Bangkok Metropolitan Administration (BMA), Department of City
Planning and Urban Development** (สำนักการวางผังและพัฒนาเมือง กรุงเทพมหานคร).

## What is included

Files in `web/public/data/thonglor/`, one demo area around Thonglor and Ekkamai,
Watthana district, Bangkok (bounding box 100.572, 13.726 to 100.596, 13.748).

| File | BMA layer | Fields kept |
|---|---|---|
| `zones.geojson` | Bangkok Comprehensive Plan, land-use designation map (GI_Platform/BMAGI_Planing, layer 1) | zone, sub-zone, FAR, OSR, colour |
| `roads.geojson` | BMA roads (ROAD/ROAD_BMA, layers 0 to 2) | road name, right-of-way width, surface width, lanes |
| `buildings.geojson` | BMA building survey 2569 (HID/BUILDING_2569) | footprint, height, storeys, building type |

`meta.json` records the exact layers, the date retrieved and feature counts.
`scripts/extract_bma.py` is the script that produced the files.

## What is not included

- **No personal data.** Owner names, tax IDs, addresses, house numbers, resident
  and employee counts exist in the source layers and were never requested.
- No data outside the one demo area.

## Licence and status

- The BMA does not state a licence for this data. It is used here with
  attribution, for an indicative, non-commercial demonstration.
- The code in this repository is MIT licensed (see `LICENSE`). **That licence
  does not cover the BMA data.** All rights in the data remain with the BMA.
- The zoning layer is a digital copy of the map annexed to the Ministerial
  Regulation for the Bangkok Comprehensive Plan B.E. 2556. The legally binding
  map is the annexed one, not this copy.

## Known issues in the source data

- Sub-zone ย.9-4 is recorded with FAR 6 and OSR 5, while the Regulation text
  gives zone ย.9 FAR 7 and OSR 4.5. The tool flags this rather than choosing.
- About 0.6% of buildings in the extract have no height. The tool marks their
  height as estimated.
- Some road segments have no recorded width. The tool marks widths it estimates.

## Removal

If you represent the BMA and want this data removed, open an issue on this
repository and it will be taken down promptly.
