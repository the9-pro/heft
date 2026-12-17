"""Write latest.json, the update manifest of a release (contract: docs/UPDATES.md).

Run by .github/workflows/release.yml after every artifact in DIST has its .minisig:
    python3 tools/release-manifest.py --dist dist --version 0.2.0 --tag v0.2.0 \
        --repo the9-pro/heft --notes notes.md --windows-codesigned false --macos-codesigned false
"""

import argparse
import datetime
import hashlib
import json
import pathlib

# platform key -> (file the updater installs, its format)
PLATFORMS = {
    "windows-x86_64": ("Heft-windows-x64.exe", "exe"),
    "macos-aarch64": ("Heft-macos-arm64.zip", "app-zip"),
    "macos-x86_64": ("Heft-macos-x64.zip", "app-zip"),
}


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--dist", required=True)
    ap.add_argument("--version", required=True)
    ap.add_argument("--tag", required=True)
    ap.add_argument("--repo", required=True)
    ap.add_argument("--notes", required=True)
    ap.add_argument("--windows-codesigned", required=True)
    ap.add_argument("--macos-codesigned", required=True)
    a = ap.parse_args()

    dist = pathlib.Path(a.dist)
    base = f"https://github.com/{a.repo}/releases/download/{a.tag}"
    codesigned = {"windows": a.windows_codesigned == "true", "macos": a.macos_codesigned == "true"}
    platforms = {}
    for key, (name, fmt) in PLATFORMS.items():
        f = dist / name
        if not f.exists():
            continue  # an optional build (macOS x64) may be missing
        data = f.read_bytes()
        platforms[key] = {
            "url": f"{base}/{name}",
            "name": name,
            "format": fmt,
            "size": len(data),
            "sha256": hashlib.sha256(data).hexdigest(),
            "signature": (dist / f"{name}.minisig").read_text(encoding="utf-8"),
            "codesigned": codesigned[key.split("-")[0]],
        }

    manifest = {
        "schema": 1,
        "product": "The9Pro Heft",
        "version": a.version,
        "tag": a.tag,
        "prerelease": "-" in a.version,
        "pub_date": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "release_url": f"https://github.com/{a.repo}/releases/tag/{a.tag}",
        "notes": pathlib.Path(a.notes).read_text(encoding="utf-8").strip(),
        "platforms": platforms,
    }
    out = dist / "latest.json"
    out.write_text(json.dumps(manifest, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{out}: {', '.join(platforms)}")


if __name__ == "__main__":
    main()
