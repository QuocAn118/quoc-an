"""Build the hero globe's dot/airport/flight data from the source bundle + world-atlas land-110m.

Usage: python -I scripts/build-globe-data.py
Writes public/sites/united-carriers/globe.json: {dots: [[lat,lng],...], airports: [...], flights: [...]}.
"""
import json
import math
import re
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "docs/research/united-carriers/source/my-flights.js"
OUT = ROOT / "public/sites/united-carriers/globe.json"
LAND_URL = "https://unpkg.com/world-atlas@2.0.2/land-110m.json"
TILE_DEG = 1.2  # source: tileDeg 1.2 on desktop


def js_object(src: str, name: str) -> dict:
    start = src.index(name + "={") + len(name) + 1
    depth = 0
    for i in range(start, len(src)):
        depth += {"{": 1, "}": -1}.get(src[i], 0)
        if depth == 0:
            body = src[start : i + 1]
            break
    body = body.replace("!0", "true").replace("!1", "false")
    body = re.sub(r"([{,])(\w+):", r'\1"\2":', body)
    body = re.sub(r":(-?)\.(\d)", r":\g<1>0.\2", body)  # .5955 -> 0.5955
    return json.loads(body)


def decode_topology(topo: dict) -> list[list[list[tuple[float, float]]]]:
    """Return land polygons as lists of rings of (lng, lat)."""
    sx, sy = topo["transform"]["scale"]
    tx, ty = topo["transform"]["translate"]
    arcs = []
    for arc in topo["arcs"]:
        x = y = 0
        pts = []
        for dx, dy in arc:
            x += dx
            y += dy
            pts.append((x * sx + tx, y * sy + ty))
        arcs.append(pts)

    def ring(idx: list[int]) -> list[tuple[float, float]]:
        out: list[tuple[float, float]] = []
        for a in idx:
            pts = arcs[a] if a >= 0 else arcs[~a][::-1]
            out.extend(pts[1:] if out else pts)
        return out

    polys = []
    for geom in topo["objects"]["land"]["geometries"]:
        shapes = geom["arcs"] if geom["type"] == "MultiPolygon" else [geom["arcs"]]
        for shape in shapes:
            polys.append([ring(r) for r in shape])
    return polys


def inside(lng: float, lat: float, rings: list[list[tuple[float, float]]]) -> bool:
    hit = False
    for r in rings:  # even-odd across outer ring + holes
        j = len(r) - 1
        for i in range(len(r)):
            xi, yi = r[i]
            xj, yj = r[j]
            if (yi > lat) != (yj > lat) and lng < (xj - xi) * (lat - yi) / (yj - yi) + xi:
                hit = not hit
            j = i
    return hit


def main() -> None:
    src = SRC.read_text(encoding="utf-8")
    airports = js_object(src, "I")["airports"]
    flights = js_object(src, "B")["flights"]

    with urllib.request.urlopen(LAND_URL, timeout=60) as r:
        polys = decode_topology(json.loads(r.read()))
    boxes = [
        (min(p[0] for p in rs[0]), max(p[0] for p in rs[0]), min(p[1] for p in rs[0]), max(p[1] for p in rs[0]), rs)
        for rs in polys
    ]

    dots = []
    lat = -90 + TILE_DEG / 2
    while lat < 90:
        step = TILE_DEG / max(math.cos(math.radians(lat)), 0.05)  # even spacing on the sphere
        lng = -180 + step / 2
        while lng < 180:
            if any(x0 <= lng <= x1 and y0 <= lat <= y1 and inside(lng, lat, rs) for x0, x1, y0, y1, rs in boxes):
                dots.append([round(lat, 2), round(lng, 2)])
            lng += step
        lat += TILE_DEG

    data = {
        "dots": dots,
        "airports": [{"label": a["country"], "lat": float(a["lat"]), "lng": float(a["lng"])} for a in airports],
        "flights": [[f["startLat"], f["startLng"], f["endLat"], f["endLng"]] for f in flights],
    }
    OUT.write_text(json.dumps(data, separators=(",", ":")), encoding="utf-8")
    print(f"dots={len(dots)} airports={len(airports)} flights={len(flights)} bytes={OUT.stat().st_size}")
    # self-check: known land / ocean points
    assert any(inside(2.35, 48.85, rs) for *_, rs in boxes), "Paris should be land"
    assert not any(inside(-30, 0, rs) for *_, rs in boxes), "mid-Atlantic should be ocean"


if __name__ == "__main__":
    main()
