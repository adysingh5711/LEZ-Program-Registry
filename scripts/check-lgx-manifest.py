#!/usr/bin/env python3
"""Check that a built .lgx agrees with the module's metadata.json.
Usage: check-lgx-manifest.py <bundle.lgx> <metadata.json>

nix-bundle-lgx copies metadata keys into manifest.json through a hand-written
allowlist (ROUND_TRIP below, from bundle.sh). A key the pinned tool does not know is dropped
without any error. So: (1) every ROUND_TRIP key set in metadata.json must be equal in the manifest;
(2) every metadata key must be classified in ROUND_TRIP or BUILD_ONLY, so a new key forces a decision.
A .lgx is a gzipped tar. Exit 0 on agreement, 1 on mismatch. Pattern from lez-faucet's check, rewritten.
"""
import json, os, sys, tarfile

ROUND_TRIP = ("name", "display_name", "version", "description", "author", "type", "category", "dependencies", "view")
BUILD_ONLY = {  # key: why it is not copied verbatim
    "main": "becomes a variant -> file map",
    "icon": "becomes the basename of the bundled icon",
    "interface": "builder codegen input",
    "codegen": "builder codegen input",
    "nix": "builder derivation input",
    "capabilities": "not in the manifest schema",
    "include": "builder staging input",
    "provides": "QML module wiring, not in the manifest schema",
    "uses": "QML module wiring, not in the manifest schema",
}


def read_manifest(path):
    try:
        with tarfile.open(path, "r:gz") as tar:
            return json.load(tar.extractfile("manifest.json"))
    except (tarfile.TarError, OSError, KeyError, AttributeError) as e:
        sys.exit(f"error: cannot read manifest.json from {path} ({e})")


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    lgx, meta_path = sys.argv[1:]
    manifest = read_manifest(lgx)
    meta = json.load(open(meta_path, encoding="utf-8"))
    bad = []
    for k in ROUND_TRIP:
        if meta.get(k) and manifest.get(k) != meta[k]:  # bundle.sh skips falsy values
            bad.append(f"{k}: metadata has {meta[k]!r}, manifest has {manifest.get(k)!r}")
    bad += [f"{k}: unclassified metadata key, add it to ROUND_TRIP or BUILD_ONLY" for k in meta if k not in ROUND_TRIP and k not in BUILD_ONLY]
    print(f"{os.path.basename(lgx)}: manifestVersion={manifest.get('manifestVersion')}")
    for b in bad:
        print(("::error::" if os.environ.get("GITHUB_ACTIONS") else "FAIL ") + b)
    print("FAIL" if bad else f"PASS: {meta.get('name')} manifest matches {meta_path}")
    sys.exit(1 if bad else 0)


main()
