#!/usr/bin/env python3
"""Cut a small, attributed extract of BMA open map data for one demo area.

Read-only GET requests to the Bangkok Metropolitan Administration's public
ArcGIS server. Keeps only the fields the tool needs. Never requests personal
fields (owner, tax id, residents, address, house number).

Usage: python3 -I scripts/extract_bma.py
Output: web/public/data/thonglor/{zones,roads,buildings}.geojson + meta.json
"""
import json
import pathlib
import subprocess
import urllib.parse
from datetime import date

HOST = "cpudgiapp.bangkok.go.th"
# Local DNS on the founder's network returns 127.0.0.1 for *.bangkok.go.th;
# pin the address public resolvers return (Cloudflare-fronted).
PIN = f"{HOST}:443:203.155.220.243"
BASE = f"https://{HOST}/arcgis/rest/services"

# Demo area: Thonglor / Ekkamai, Watthana district (zone ย.9-19 and neighbours).
BBOX = (100.572, 13.726, 100.596, 13.748)  # lon/lat, about 2.6 x 2.4 km

LAYERS = {
    "zones": ("GI_Platform/BMAGI_Planing/MapServer/1",
              ["LUP_ZONE", "LUP_SUBZON", "LUP_FAR", "LUP_OSR", "LUP_COLOUR"]),
    "roads_pwd": ("ROAD/ROAD_BMA/MapServer/0",
                  ["ROAD_NAME", "ROAD_WIDTH", "SURFACE_WIDTH", "ROAD_LANE"]),
    "roads_district": ("ROAD/ROAD_BMA/MapServer/1",
                       ["ROAD_NAME", "ROAD_WIDTH", "SURFACE_WIDTH", "ROAD_LANE"]),
    "roads_other": ("ROAD/ROAD_BMA/MapServer/2",
                    ["ROAD_NAME", "ROAD_WIDTH", "SURFACE_WIDTH", "ROAD_LANE"]),
    "buildings": ("HID/BUILDING_2569/MapServer/0",
                  ["BL_HEIGHT", "BL_NSTOREY", "BL_TYPE"]),
}
FORBIDDEN = {"BL_OWNER", "BL_TAX_ID", "BL_NRESIDENT", "BL_HOUSENUM", "BL_ADDRESS",
             "BL_VILLNUM", "BL_EMPLOY", "BL_NAME_T", "BL_NAME_E"}

OUT = pathlib.Path(__file__).resolve().parent.parent / "web/public/data/thonglor"


def get(path: str, params: dict) -> dict:
    url = f"{BASE}/{path}/query?{urllib.parse.urlencode(params)}"
    raw = subprocess.run(["curl", "-sS", "-m", "90", "--resolve", PIN, url],
                         check=True, capture_output=True).stdout
    data = json.loads(raw)
    if "error" in data:
        raise RuntimeError(f"{path}: {data['error']}")
    return data


def fetch(path: str, fields: list[str]) -> list[dict]:
    assert not FORBIDDEN & set(fields), "personal field requested"
    envelope = json.dumps({"xmin": BBOX[0], "ymin": BBOX[1], "xmax": BBOX[2],
                           "ymax": BBOX[3], "spatialReference": {"wkid": 4326}})
    feats, offset, page = [], 0, 1000
    while True:
        data = get(path, {
            "where": "1=1", "geometry": envelope, "geometryType": "esriGeometryEnvelope",
            "inSR": 4326, "spatialRel": "esriSpatialRelIntersects",
            "outFields": ",".join(["OBJECTID"] + fields), "outSR": 4326,
            "orderByFields": "OBJECTID", "resultOffset": offset,
            "resultRecordCount": page, "f": "geojson",
        })
        batch = data.get("features", [])
        for f in batch:  # keep only whitelisted properties
            f["properties"] = {k: f["properties"].get(k) for k in fields}
        feats += batch
        if len(batch) < page:
            return feats
        offset += page


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    counts = {}
    roads = []
    for name, (path, fields) in LAYERS.items():
        feats = fetch(path, fields)
        counts[name] = len(feats)
        if name.startswith("roads"):
            for f in feats:
                f["properties"]["agency_layer"] = name
            roads += feats
            continue
        (OUT / f"{name}.geojson").write_text(json.dumps(
            {"type": "FeatureCollection", "features": feats}, ensure_ascii=False))
    (OUT / "roads.geojson").write_text(json.dumps(
        {"type": "FeatureCollection", "features": roads}, ensure_ascii=False))
    meta = {
        "source": "Bangkok Metropolitan Administration (BMA), Department of City Planning "
                  "and Urban Development, public ArcGIS server cpudgiapp.bangkok.go.th",
        "layers": {k: v[0] for k, v in LAYERS.items()},
        "fields_kept": {k: v[1] for k, v in LAYERS.items()},
        "bbox_lonlat": BBOX,
        "retrieved": date.today().isoformat(),
        "counts": counts,
        "licence": "None stated by the BMA. Used with attribution for an indicative, "
                   "non-commercial tool. See DATA-NOTICE.md.",
    }
    (OUT / "meta.json").write_text(json.dumps(meta, ensure_ascii=False, indent=2))
    print(json.dumps(counts))


if __name__ == "__main__":
    main()
