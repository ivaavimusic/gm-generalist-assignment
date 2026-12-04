#!/usr/bin/env python3
"""Make small browser files from the BMA extract for the map.

Reads web/public/data/thonglor/{buildings,roads,zones}.geojson (kept as they
are) and writes, next to them:

  buildings.bin.json  compact buildings: integer, delta-encoded rings
  roads.min.geojson   road centrelines, name and right-of-way width only
  zones.min.geojson   zone outlines, zone code (Arabic digits), FAR, OSR, plus one
                      label point per zone inside the demo area (property label = 1)

buildings.bin.json format (version 1), decoded by
web/src/components/map/decode-buildings.ts:

  {
    "v": 1,
    "q": 1000000,          # coordinate units per degree (6 decimals, about 0.11 m)
    "o": [lon0, lat0],     # origin in units
    "b": [                 # one entry per footprint polygon
      [h, ring, ring...]   # h = height in decimetres; negative = estimated
    ]                      # ring = [x, y, dx, dy, dx, dy, ...] in units,
  }                        # first point relative to the origin, closing point dropped

Missing height uses 9 m and is marked estimated (est = 1 after decoding).

Usage: python3 -I scripts/compact_bma.py
"""
import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent.parent
DATA = ROOT / "web" / "public" / "data" / "thonglor"
Q = 1_000_000
DEFAULT_HEIGHT_M = 9.0
THAI_DIGITS = str.maketrans("๐๑๒๓๔๕๖๗๘๙", "0123456789")


def q(v):
    return int(round(v * Q))


def clean_ring(ring):
    """Quantise, drop the closing point, repeated points and straight-line points."""
    pts = []
    for lon, lat in ring:
        p = (q(lon), q(lat))
        if not pts or pts[-1] != p:
            pts.append(p)
    if len(pts) > 1 and pts[0] == pts[-1]:
        pts.pop()
    changed = True
    while changed and len(pts) > 3:
        changed = False
        for i in range(len(pts)):
            a, b, c = pts[i - 1], pts[i], pts[(i + 1) % len(pts)]
            cross = (b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])
            if cross == 0:
                pts.pop(i)
                changed = True
                break
    return pts if len(pts) >= 3 else None


def polygons(geom):
    if geom["type"] == "Polygon":
        return [geom["coordinates"]]
    if geom["type"] == "MultiPolygon":
        return geom["coordinates"]
    return []


def buildings():
    src = json.loads((DATA / "buildings.geojson").read_text())
    feats = src["features"]
    x0 = min(q(c[0]) for f in feats for p in polygons(f["geometry"]) for r in p for c in r)
    y0 = min(q(c[1]) for f in feats for p in polygons(f["geometry"]) for r in p for c in r)
    out, est = [], 0
    for f in feats:
        h = f["properties"].get("BL_HEIGHT")
        estimated = h is None or h <= 0
        if estimated:
            h = DEFAULT_HEIGHT_M
        hd = max(1, int(round(h * 10)))
        for poly in polygons(f["geometry"]):
            rings = []
            for ring in poly:
                pts = clean_ring(ring)
                if pts is None:
                    continue
                flat = [pts[0][0] - x0, pts[0][1] - y0]
                for (ax, ay), (bx, by) in zip(pts, pts[1:]):
                    flat += [bx - ax, by - ay]
                rings.append(flat)
            if not rings:
                continue
            est += estimated
            out.append([-hd if estimated else hd, *rings])
    doc = {"v": 1, "q": Q, "o": [x0, y0], "b": out}
    (DATA / "buildings.bin.json").write_text(json.dumps(doc, separators=(",", ":")))
    return len(out), est


def round_coords(c):
    if isinstance(c[0], (int, float)):
        return [round(c[0], 6), round(c[1], 6)]
    return [round_coords(x) for x in c]


def roads():
    src = json.loads((DATA / "roads.geojson").read_text())
    feats = []
    for i, f in enumerate(src["features"]):
        p = f["properties"]
        feats.append({
            "type": "Feature",
            "id": i,
            "geometry": {"type": f["geometry"]["type"],
                         "coordinates": round_coords(f["geometry"]["coordinates"])},
            "properties": {"name": p.get("ROAD_NAME"), "width": p.get("ROAD_WIDTH")},
        })
    doc = {"type": "FeatureCollection", "features": feats}
    (DATA / "roads.min.geojson").write_text(
        json.dumps(doc, separators=(",", ":"), ensure_ascii=False))
    return len(feats)


BBOX = (100.572, 13.726, 100.596, 13.748)  # demo area, same as extract_bma.py


def _inside(x, y, rings):
    hit = False
    for ring in rings:
        for (ax, ay), (bx, by) in zip(ring, ring[1:]):
            if (ay > y) != (by > y) and x < ax + (y - ay) * (bx - ax) / (by - ay):
                hit = not hit
    return hit


def _edge_dist(x, y, rings):
    k = 111_320 * 0.97  # metres per degree, near enough at 13.7 N
    best = float("inf")
    for ring in rings:
        for (ax, ay), (bx, by) in zip(ring, ring[1:]):
            dx, dy = bx - ax, by - ay
            t = 0.0 if dx == dy == 0 else max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy)))
            best = min(best, ((ax + t * dx - x) ** 2 + (ay + t * dy - y) ** 2) ** 0.5 * k)
    return best


def label_point(geom):
    """One label per zone: the grid point inside the zone and the demo area that is furthest
    from the zone edge and the area edge, so labels do not repeat on every map tile."""
    polys = polygons(geom)
    best, at = -1.0, None
    n = 60
    for i in range(1, n):
        for j in range(1, n):
            x = BBOX[0] + (BBOX[2] - BBOX[0]) * i / n
            y = BBOX[1] + (BBOX[3] - BBOX[1]) * j / n
            for rings in polys:
                if _inside(x, y, rings):
                    box = min(x - BBOX[0], BBOX[2] - x, y - BBOX[1], BBOX[3] - y) * 111_320 * 0.97
                    d = min(_edge_dist(x, y, rings), box)
                    if d > best:
                        best, at = d, [round(x, 6), round(y, 6)]
    return at


def zones():
    src = json.loads((DATA / "zones.geojson").read_text())
    feats = []
    for i, f in enumerate(src["features"]):
        p = f["properties"]
        feats.append({
            "type": "Feature",
            "id": i,
            "geometry": {"type": f["geometry"]["type"],
                         "coordinates": round_coords(f["geometry"]["coordinates"])},
            "properties": {
                "zone": (p.get("LUP_ZONE") or "").translate(THAI_DIGITS),
                "subzone": (p.get("LUP_SUBZON") or "").translate(THAI_DIGITS),
                "far": p.get("LUP_FAR"),
                "osr": p.get("LUP_OSR"),
            },
        })
    for f in list(feats):
        at = label_point(src["features"][f["id"]]["geometry"])
        if at:
            feats.append({"type": "Feature", "id": 100 + f["id"],
                          "geometry": {"type": "Point", "coordinates": at},
                          "properties": {**f["properties"], "label": 1}})
    doc = {"type": "FeatureCollection", "features": feats}
    (DATA / "zones.min.geojson").write_text(
        json.dumps(doc, separators=(",", ":"), ensure_ascii=False))
    return len(feats)


if __name__ == "__main__":
    n, est = buildings()
    print(f"buildings: {n} footprints, {est} with estimated height")
    print(f"roads: {roads()}")
    print(f"zones: {zones()}")
    for name in ("buildings.bin.json", "roads.min.geojson", "zones.min.geojson"):
        print(f"{name}: {(DATA / name).stat().st_size / 1024:.0f} KB")
