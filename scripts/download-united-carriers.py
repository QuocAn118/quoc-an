"""Download United Carriers source assets into public/sites/united-carriers/.

Usage: python -I scripts/download-united-carriers.py
Reads docs/research/united-carriers/{all-urls.json,frames.json}; writes asset-map.json.
"""
import concurrent.futures as cf
import json
import re
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RESEARCH = ROOT / "docs/research/united-carriers"
OUT = ROOT / "public/sites/united-carriers"
UA = {"User-Agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/130 Safari/537.36"}

# Desktop crane = lift-up (even) + rotate (all) + put-container (even); truck = container-truck (even).
SEQUENCES = {"y": ("crane-lift", 2), "k": ("crane-rotate", 1), "T": ("crane-put", 2), "S": ("truck", 2)}


def local_name(url: str) -> str:
    name = urllib.parse.unquote(url.rsplit("/", 1)[-1])
    name = re.sub(r"^[0-9a-f]{24}(%2F|/)?[0-9a-f]{24}_", "", name)  # webflow asset id prefix
    name = re.sub(r"^[0-9a-f]{24}_", "", name)
    name = re.sub(r"^[0-9a-f]{32}_", "", name)  # webflow hash on responsive variants
    name = name.split("/")[-1]
    return re.sub(r"[^A-Za-z0-9._-]+", "-", name).strip("-").lower()


def fetch(url: str, dest: Path) -> tuple[str, str, int]:
    if not dest.exists():
        dest.parent.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(urllib.request.Request(url, headers=UA), timeout=60) as r:
            dest.write_bytes(r.read())
    return url, str(dest.relative_to(ROOT / "public")).replace("\\", "/"), dest.stat().st_size


def main() -> None:
    raw = json.loads((RESEARCH / "all-urls.json").read_text(encoding="utf-8"))
    urls = json.loads(raw) if isinstance(raw, str) else raw
    jobs, seen = [], {}
    for u in urls:
        name = local_name(u)
        if seen.get(name, u) != u:  # same readable name, different file
            stem, dot, ext = name.rpartition(".")
            name = f"{stem}-{len(seen)}.{ext}"
        seen[name] = u
        sub = "fonts" if name.endswith(".woff2") else "video" if name.endswith((".mp4", ".webm")) else "img"
        jobs.append((u, OUT / sub / name))

    frames = json.loads((RESEARCH / "frames.json").read_text(encoding="utf-8"))
    for key, (folder, step) in SEQUENCES.items():
        kept = [f for f in frames[key] if int(re.search(r"\d+$", f["frame"]).group()) % step == 0]
        for i, f in enumerate(kept):
            jobs.append((f["hostedUrl"], OUT / "frames" / folder / f"{i:03d}.avif"))

    mapping, failed = {}, []
    with cf.ThreadPoolExecutor(8) as pool:
        for fut in cf.as_completed([pool.submit(fetch, u, d) for u, d in jobs]):
            try:
                url, path, size = fut.result()
                mapping[url] = {"path": "/" + path, "bytes": size}
            except Exception as e:  # keep going; report at the end
                failed.append(str(e))
    (RESEARCH / "asset-map.json").write_text(json.dumps(mapping, indent=1), encoding="utf-8")
    print(f"ok={len(mapping)} failed={len(failed)}")
    for f in failed:
        print("FAIL", f)
    for key, (folder, _) in SEQUENCES.items():
        print(folder, len(list((OUT / "frames" / folder).glob("*.avif"))))


if __name__ == "__main__":
    main()
