"""Collect locked icon/SVG notices locally, retaining known upstream text gaps.

The verified simd_helpers MIT declaration is reported with its missing full text;
it is not fabricated, called a complete license, or a new release-blocking rule.
Unknown gaps, missing provenance, mismatched pins and altered notices still fail.
Successful collection is an audit result, not certification of legal compliance.
"""
from pathlib import Path
import hashlib
import json
import os
import sys
import tomllib


def collect(destination):
    root = Path(__file__).resolve().parent.parent
    lock_bytes = (root / "Cargo.lock").read_bytes()
    packages = tomllib.loads(lock_bytes.decode())["package"]
    registry = Path(os.environ.get("CARGO_HOME", str(Path.home() / ".cargo"))) / "registry/src"
    local = {"polymath-icon-tools": "crates/icon-tools", "polymath-icon-host": "crates/icon-host",
             "polymath-svg-tools": "crates/svg-tools", "polymath-svg-host": "crates/svg-host",
             "zip": "vendor/zip-bounded"}

    def resolve(reference):
        parts = reference.split()
        found = [p for p in packages if p["name"] == parts[0]
                 and (len(parts) == 1 or p["version"] == parts[1])]
        if len(found) != 1:
            raise ValueError("Missing or ambiguous icon dependency: " + reference)
        return found[0]

    pending = [resolve("polymath-icon-host"), resolve("polymath-icon-tools")]
    closure = {}
    while pending:
        package = pending.pop()
        key = (package["name"], package["version"])
        if key in closure:
            continue
        if len(closure) >= 256:
            raise ValueError("Icon notice dependency bound exceeded")
        closure[key] = package
        pending.extend(resolve(ref) for ref in package.get("dependencies", []))

    entries, missing, total = [], [], 0
    for (name, version), package in sorted(closure.items()):
        if package.get("source"):
            candidates = list(registry.glob(f"*/{name}-{version}"))
            if len(candidates) != 1:
                raise ValueError("Missing cached icon dependency: " + name)
            source = candidates[0]
        else:
            if name not in local:
                raise ValueError("Unreviewed local icon dependency: " + name)
            source = root / local[name]
        metadata = tomllib.loads((source / "Cargo.toml").read_text())["package"]
        if (metadata["name"], metadata["version"]) != (name, version):
            raise ValueError("Icon notice package identity mismatch: " + name)
        notices = {p for p in source.rglob("*") if p.is_file() and any(
            token in p.name.upper() for token in ("LICENSE", "LICENCE", "COPYING", "NOTICE", "COPYRIGHT"))}
        if metadata.get("license-file"):
            notices.add(source / metadata["license-file"])
        fallback = None
        provenance = None
        reviewed_cached_license = False
        if name in ("profiling", "profiling-procmacros"):
            fallback = root / "packaging/licenses/profiling"
            provenance = json.loads((fallback / "provenance.json").read_text())
            pin = next(p for p in provenance["packages"] if p["name"] == name)
            vcs = json.loads((source / ".cargo_vcs_info.json").read_text())
            text = (fallback / "LICENSE-MIT").read_bytes()
            if (pin["version"] != version or pin["checksum"] != package.get("checksum")
                    or vcs["git"]["sha1"] != provenance["upstreamRevision"]
                    or hashlib.sha256(text).hexdigest() != provenance["sha256"]):
                raise ValueError("Pinned profiling license provenance changed")
            notices.update(fallback / n for n in ("LICENSE-MIT", "provenance.json"))
        if name == "r-efi" and version in ("5.3.0", "6.0.0"):
            # These releases put their complete MIT text and attribution in
            # AUTHORS, not a LICENSE-named file. Retain the entire upstream file;
            # do not treat arbitrary author lists as complete license texts.
            fallback = root / "packaging/licenses/icon-dependencies" / f"{name}-{version}"
            provenance = json.loads((fallback / "provenance.json").read_text())
            vcs = json.loads((source / ".cargo_vcs_info.json").read_text())
            authors = source / "AUTHORS"
            data = authors.read_bytes()
            if (provenance["name"] != name or provenance["version"] != version
                    or provenance["registryChecksum"] != package.get("checksum")
                    or provenance["declaredLicense"] != metadata.get("license")
                    or provenance["upstreamRevision"] != vcs["git"]["sha1"]
                    or provenance["selectedSuppliedLicense"] != "MIT"
                    or provenance["licenseTextSource"] != "cached-package-file"
                    or provenance["file"] != "AUTHORS"
                    or provenance["bytes"] != len(data)
                    or provenance["sha256"] != hashlib.sha256(data).hexdigest()):
                raise ValueError("Pinned r-efi AUTHORS license provenance changed: " + version)
            notices.update((authors, fallback / "provenance.json"))
            reviewed_cached_license = True
        if (name, version) in (("zune-core", "0.4.12"), ("zune-jpeg", "0.4.21"),
                               ("simd_helpers", "0.1.0")):
            fallback = root / "packaging/licenses/icon-dependencies" / f"{name}-{version}"
            provenance = json.loads((fallback / "provenance.json").read_text())
            vcs = json.loads((source / ".cargo_vcs_info.json").read_text())
            if (provenance["name"] != name or provenance["version"] != version
                    or provenance["registryChecksum"] != package.get("checksum")
                    or provenance["declaredLicense"] != metadata.get("license")
                    or vcs["git"]["sha1"] != provenance["upstreamRevision"]):
                raise ValueError("Pinned icon license provenance changed: " + name)
            if name == "simd_helpers":
                # Preserve the actual upstream declaration. It is not a full MIT
                # license text, and does not resolve the recorded audit finding.
                if provenance.get("status") != "exact-revision-full-license-text-unavailable":
                    raise ValueError("Unreviewed simd_helpers notice status")
                pin = next(p for p in provenance["sourceFiles"] if p["path"] == "Cargo.toml")
                declaration = (source / "Cargo.toml.orig").read_bytes()
                blob = hashlib.sha1(b"blob " + str(len(declaration)).encode() + b"\0" + declaration).hexdigest()
                if blob != pin["gitBlobSha1"] or declaration != (fallback / "UPSTREAM-DECLARATION.toml").read_bytes():
                    raise ValueError("Pinned simd_helpers declaration changed")
                notices.add(fallback / "UPSTREAM-DECLARATION.toml")
            else:
                if provenance.get("selectedSuppliedLicense") != "Zlib":
                    raise ValueError("Unreviewed zune license selection")
                pins = provenance["files"]
                if {p["path"] for p in pins} != {"LICENSE.md", "LICENSE-ZLIB"}:
                    raise ValueError("Unexpected zune license files")
                for pin in pins:
                    notice = fallback / pin["path"]
                    if notice.is_symlink() or not notice.is_file() or notice.stat().st_size > 32768:
                        raise ValueError("Unsafe zune fallback notice")
                    data = notice.read_bytes()
                    blob = hashlib.sha1(b"blob " + str(len(data)).encode() + b"\0" + data).hexdigest()
                    expected_url = ("https://raw.githubusercontent.com/etemesi254/zune-image/"
                                    + provenance["upstreamRevision"] + "/" + pin["path"])
                    if (len(data) != pin["bytes"] or hashlib.sha256(data).hexdigest() != pin["sha256"]
                            or blob != pin["gitBlobSha1"] or pin["sourceUrl"] != expected_url):
                        raise ValueError("Pinned zune license content changed")
                    notices.add(notice)
            notices.add(fallback / "provenance.json")
        if len(notices) > 256:
            raise ValueError("Excessive icon notice files: " + name)
        has_license = reviewed_cached_license or any(any(t in p.name.upper() for t in ("LICENSE", "LICENCE", "COPYING")) for p in notices)
        if not has_license:
            exclusion = None
            if (name, version) in (("r-efi", "5.3.0"), ("r-efi", "6.0.0")):
                parent_version, dependency_version = ("0.3.4", "5.1") if version == "5.3.0" else ("0.4.3", "6")
                parent = closure.get(("getrandom", parent_version))
                parent_sources = list(registry.glob(f"*/getrandom-{parent_version}"))
                if parent is None or len(parent_sources) != 1:
                    raise ValueError("Missing reviewed UEFI dependency parent")
                parent_bytes = (parent_sources[0] / "Cargo.toml").read_bytes()
                parent_metadata = tomllib.loads(parent_bytes.decode())
                condition = 'cfg(all(target_os = "uefi", getrandom_backend = "efi_rng"))'
                branch = parent_metadata.get("target", {}).get(condition, {}).get("dependencies", {}).get("r-efi", {})
                locked_refs = [resolve(ref) for ref in parent.get("dependencies", [])]
                if (branch.get("version") != dependency_version
                        or not any((p["name"], p["version"]) == (name, version) for p in locked_refs)):
                    raise ValueError("Reviewed UEFI dependency branch changed")
                exclusion = {"reason": "UEFI-only entropy branch; inactive for macOS",
                             "parent": "getrandom", "parentVersion": parent_version,
                             "parentRegistryChecksum": parent.get("checksum"),
                             "targetCondition": condition, "dependencyVersion": dependency_version,
                             "parentCargoManifestSha256": hashlib.sha256(parent_bytes).hexdigest(),
                             "source": f"getrandom-{parent_version}/Cargo.toml"}
            known_upstream_absence = ((name, version) == ("simd_helpers", "0.1.0")
                                      and provenance is not None
                                      and provenance.get("status") == "exact-revision-full-license-text-unavailable")
            missing.append({"name": name, "version": version,
                            "macPackagingBlocker": exclusion is None and not known_upstream_absence,
                            "auditFinding": "known-pinned-upstream-absence" if known_upstream_absence else ("inactive-mac-branch" if exclusion else "unreviewed-missing-license-text"),
                            "reason": "No full license text in the cached package or reviewed fallback; declarations are not substitute license texts.",
                            "excludedBranch": exclusion})
        files = []
        for notice in sorted(notices):
            notice_root = fallback if fallback and notice.parent == fallback else source
            if notice.is_symlink() or not notice.resolve().is_relative_to(notice_root.resolve()) or notice.stat().st_size > 2_000_000:
                raise ValueError("Unsafe or excessive icon notice")
            data = notice.read_bytes()
            total += len(data)
            if total > 32 * 1024 * 1024:
                raise ValueError("Icon notice storage bound exceeded")
            relative = Path("bundled-dependencies") / f"{name}-{version}" / notice.relative_to(notice_root)
            target = destination / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            if target.exists():
                if target.is_symlink() or target.read_bytes() != data:
                    raise ValueError("Existing icon notice content differs: " + str(relative))
            else:
                with target.open("xb") as output:
                    output.write(data)
            files.append({"path": str(relative), "sha256": hashlib.sha256(data).hexdigest(), "bytes": len(data)})
        entries.append({"name": name, "version": version, "declaredLicense": metadata.get("license"),
                        "registryChecksum": package.get("checksum"), "hasFullLicenseText": has_license,
                        "licenseTextSource": "reviewed-cached-authors" if reviewed_cached_license else ("reviewed-pinned-fallback" if fallback and has_license else ("cached-package" if has_license else "unavailable")),
                        "files": files})
    result = {"scope": "Conservative locked icon/SVG closure, including locked optional/platform branches; OS fonts are not copied.",
              "cargoLockSha256": hashlib.sha256(lock_bytes).hexdigest(), "packages": entries, "noticeBytes": total,
              "missingLicenseTexts": missing,
              "missingFullLicenseTexts": missing,
              "macPackagingComplete": not any(p["excludedBranch"] is None for p in missing),
              "status": "collected-with-missing-full-license-texts" if missing else "collected",
              "legalComplianceCertified": False,
              "auditNote": "Known pinned upstream absence remains visible for release documentation. Collection success does not certify legal compliance."}
    (destination / "icon-workspace-dependencies.json").write_text(json.dumps(result, indent=2) + "\n")
    if any(p["macPackagingBlocker"] for p in missing):
        raise ValueError("Icon notice audit found unreviewed missing texts; inspect icon-workspace-dependencies.json.")
    return result


if __name__ == "__main__":
    result = collect(Path(sys.argv[1]).resolve())
    print(json.dumps({"status": result["status"], "packages": len(result["packages"]),
                      "noticeBytes": result["noticeBytes"],
                      "missingFullLicenseTexts": len(result["missingFullLicenseTexts"]),
                      "macPackagingComplete": result["macPackagingComplete"]}))
