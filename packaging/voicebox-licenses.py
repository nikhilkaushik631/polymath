#!/usr/bin/env python3
"""Preserve installed Python dependency notices without importing ML packages."""

import argparse
import hashlib
import importlib.metadata
import json
from pathlib import Path
import re
import shutil


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("site_packages", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    site = args.site_packages.resolve(strict=True)
    output = args.output.resolve()
    if output.exists():
        raise SystemExit(f"Refusing to replace existing notice collection: {output}")
    notices = []
    distributions = []
    total = 0
    for dist in sorted(importlib.metadata.distributions(path=[str(site)]),
                       key=lambda item: item.metadata.get("Name", "").lower()):
        name = dist.metadata.get("Name", "unknown")
        directory = re.sub(r"[^A-Za-z0-9._-]", "_", f"{name}-{dist.version}")
        copied = []
        for entry in dist.files or []:
            parts = Path(str(entry)).parts
            # Installed bytecode is not a notice and includes build-specific
            # timestamps, even when its parent module is named `licenses`.
            if "__pycache__" in parts or Path(str(entry)).suffix.lower() in (".pyc", ".pyo"):
                continue
            if not any(re.match(r"^(licen[cs]es?|copying|notices?)(?:[._-]|$)", part,
                                re.IGNORECASE) for part in parts):
                continue
            source = Path(dist.locate_file(entry)).resolve()
            if not source.is_relative_to(site) or not source.is_file():
                continue
            relative = source.relative_to(site)
            size = source.stat().st_size
            if size > 8 * 1024 * 1024 or total + size > 128 * 1024 * 1024:
                raise SystemExit(f"Notice size exceeds collection bounds: {relative}")
            destination = output / "distributions" / directory / relative
            destination.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, destination)
            total += size
            copied.append(str(destination.relative_to(output)))
            notices.append({"path": copied[-1], "bytes": size,
                            "sha256": hashlib.sha256(destination.read_bytes()).hexdigest()})
        if not copied:
            metadata = dist.read_text("METADATA") or ""
            size = len(metadata.encode("utf-8"))
            if size > 8 * 1024 * 1024 or total + size > 128 * 1024 * 1024:
                raise SystemExit(f"Metadata size exceeds collection bounds: {name}")
            metadata_path = output / "metadata-without-separate-notices" / f"{directory}.METADATA"
            metadata_path.parent.mkdir(parents=True, exist_ok=True)
            metadata_path.write_text(metadata)
            total += size
        distributions.append({
            "name": name, "version": dist.version,
            "license_expression": dist.metadata.get("License-Expression"),
            "license": dist.metadata.get("License"),
            "license_classifiers": [value for value in dist.metadata.get_all("Classifier", [])
                                    if value.startswith("License ::")],
            "notice_files": copied,
        })
    output.mkdir(parents=True, exist_ok=True)
    manifest = {"collection": "Installed build environment; may include build-only dependencies",
                "distribution_count": len(distributions), "notice_count": len(notices),
                "notice_bytes": sum(item["bytes"] for item in notices),
                "distributions": distributions, "files": notices}
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({key: manifest[key] for key in
                      ("distribution_count", "notice_count", "notice_bytes")}))


if __name__ == "__main__":
    main()
