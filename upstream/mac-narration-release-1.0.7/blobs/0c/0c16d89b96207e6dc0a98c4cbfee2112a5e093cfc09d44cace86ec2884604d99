#!/usr/bin/env python3
"""Build a source-only frozen-target candidate without touching live checkouts.

No Cargo invocation. Conflicts retain target source and are recorded separately.
The one network operation fetches the exact required winit object into this stage.
"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tarfile
import tempfile
import tomllib


HOST = Path(__file__).resolve().parents[1]
LIVE = HOST.parent
WINIT_TARGET = "60d49bec0ab21a0f085dd0f89587771d42fdeda4"
WINIT_BASE = "a517b3846ee8457d84ee4975110bfda6797c44dc"
SELECTED = {"reader", "writer", "sheets", "slides", "lightcraft", "framework/craft-libs", "framework/egui", "framework/craft-i18n"}
OMIT = {".git", "target", "dist", "artifacts", "node_modules", "__pycache__", ".venv", "venv", ".cache"}


def run(*args, cwd=None, check=True):
    return subprocess.run(args, cwd=cwd, check=check, stdout=subprocess.PIPE, stderr=subprocess.PIPE)


def git(repo, *args):
    return run("git", "-C", str(repo), *args).stdout


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read_toml(path):
    # Match test-upstream-crate.py: Cargo accepts TOML 1.1 trailing inline commas.
    tokens = re.compile(r'"""[\s\S]*?"""|\x27\x27\x27[\s\S]*?\x27\x27\x27|"(?:\\.|[^"\\])*"|\x27[^\x27]*\x27|#[^\n]*|,(?=\s*})')
    text = tokens.sub(lambda match: "" if match.group() == "," else match.group(), path.read_text())
    return tomllib.loads(text)


def excluded(name):
    # build.rs and source directories named build are meaningful, unlike caches.
    return bool(set(Path(name).parts) & OMIT)


def payload(path):
    if path.is_symlink():
        return os.fsencode(os.readlink(path)), "120000"
    if path.is_file():
        return path.read_bytes(), "100755" if path.stat().st_mode & 0o111 else "100644"
    return None, None


def put(path, data, mode):
    path.parent.mkdir(parents=True, exist_ok=True)
    if path.is_symlink() or path.is_file():
        path.unlink()
    if data is None:
        return
    if mode == "120000":
        path.symlink_to(os.fsdecode(data))
    else:
        path.write_bytes(data)
        path.chmod(0o755 if mode == "100755" else 0o644)


def tree(repo, rev):
    result = {}
    for row in git(repo, "ls-tree", "-rz", rev).split(b"\0"):
        if row:
            header, name = row.split(b"\t", 1)
            mode, kind, oid = header.decode().split()
            result[os.fsdecode(name)] = (mode, kind, oid)
    return result


def blob(repo, item):
    return git(repo, "cat-file", "blob", item[2]) if item and item[1] == "blob" else None


def archive(repo, rev, dest):
    dest.mkdir(parents=True, exist_ok=False)
    proc = subprocess.Popen(["git", "-C", str(repo), "archive", "--format=tar", rev], stdout=subprocess.PIPE)
    with tarfile.open(fileobj=proc.stdout, mode="r|") as stream:
        for member in stream:
            if not excluded(member.name):
                stream.extract(member, dest, filter="data")
    if proc.wait():
        raise RuntimeError(f"git archive failed: {repo} {rev}")


def listed(repo):
    return {os.fsdecode(p) for p in git(repo, "ls-files", "-co", "--exclude-standard", "-z").split(b"\0") if p}


def copy_host(dest):
    names = listed(HOST)
    # Retain ignored referenced vendor source too. Never follow directory symlinks.
    names.update(str(p.relative_to(HOST)) for p in (HOST / "vendor").rglob("*") if p.is_file() or p.is_symlink())
    records = []
    for name in sorted(names):
        if excluded(name):
            continue
        data, mode = payload(HOST / name)
        if data is None:
            continue
        put(dest / name, data, mode)
        records.append({"path": name, "sha256": digest(data), "mode": mode, "bytes": len(data)})
    return records


def reconcile(stage, name, repo, base, target, local_root=None):
    local_root = local_root or repo
    before, after = tree(repo, base), tree(repo, target)
    candidate = stage / name
    archive(repo, target, candidate)
    evidence = stage / "_review" / name
    evidence.mkdir(parents=True, exist_ok=True)
    records, conflicts = [], []
    if local_root == repo:
        (evidence / "status.z").write_bytes(git(repo, "status", "--porcelain=v1", "-z"))
        (evidence / "working.patch").write_bytes(git(repo, "diff", "--binary", base))
        (evidence / "index.patch").write_bytes(git(repo, "diff", "--cached", "--binary"))
        names = {os.fsdecode(p) for p in git(repo, "diff", "--name-only", "-z", base).split(b"\0") if p}
        names.update(os.fsdecode(p) for p in git(repo, "ls-files", "--others", "--exclude-standard", "-z").split(b"\0") if p)
    else:
        names = set(before) | {str(p.relative_to(local_root)) for p in local_root.rglob("*") if p.is_file() or p.is_symlink()}
    for rel in sorted(names):
        if excluded(rel):
            records.append({"path": rel, "status": "preserved-in-live-excluded-artifact"})
            continue
        local, local_mode = payload(local_root / rel)
        original = blob(repo, before.get(rel))
        wanted = blob(repo, after.get(rel))
        base_mode = before.get(rel, (None,))[0]
        target_mode = after.get(rel, (None,))[0]
        if (local, local_mode) == (original, base_mode):
            continue
        rec = {"path": rel, "local_sha256": digest(local) if local is not None else None, "base_sha256": digest(original) if original is not None else None, "target_sha256": digest(wanted) if wanted is not None else None, "local_mode": local_mode, "base_mode": base_mode, "target_mode": target_mode}
        # Originals are plain evidence blobs, even when the original was a symlink.
        if local is not None:
            put(evidence / "preserved" / rel, local, "100644")
        if (wanted, target_mode) == (original, base_mode):
            put(candidate / rel, local, local_mode)
            rec["status"] = "local-applied"
        elif (local, local_mode) == (wanted, target_mode):
            rec["status"] = "already-upstream"
        elif all(d is not None and b"\0" not in d for d in (local, original, wanted)) and "120000" not in (local_mode, base_mode, target_mode):
            with tempfile.TemporaryDirectory(prefix="merge-", dir=evidence) as tmp:
                paths = [Path(tmp) / part for part in ("local", "base", "target")]
                for path, data in zip(paths, (local, original, wanted)):
                    path.write_bytes(data)
                merged = run("git", "merge-file", "--stdout", "--diff3", *map(str, paths), check=False)
            if merged.returncode == 0:
                put(candidate / rel, merged.stdout, local_mode if local_mode != base_mode else target_mode)
                rec["status"] = "three-way-merged"
            else:
                rec["status"] = "conflict-target-retained"
                rec["merge_exit"] = merged.returncode
                put(evidence / "conflicts" / (rel + ".merge"), merged.stdout, "100644")
        else:
            rec["status"] = "conflict-target-retained"
        if rec["status"].startswith("conflict"):
            for suffix, data in (("base", original), ("local", local), ("target", wanted)):
                if data is not None:
                    put(evidence / "conflicts" / (rel + "." + suffix), data, "100644")
            conflicts.append({"repository": name, **rec})
        records.append(rec)
    (evidence / "files.json").write_text(json.dumps(records, indent=2) + "\n")
    return {"repository": name, "base": base, "target": target, "overlays": len(records), "conflicts": len(conflicts)}, conflicts


def normalize_paths(stage):
    packages = {}
    for root in (stage / "framework/craft-libs", stage / "framework/egui"):
        for manifest in root.rglob("Cargo.toml"):
            info = read_toml(manifest)
            if "name" in info.get("package", {}):
                packages[info["package"]["name"]] = manifest.parent
    packages["winit"] = stage / "framework/winit"
    changes = []
    errors = []
    for root in [stage / name for name in sorted(SELECTED)] + [stage / "polymath"]:
        for manifest in root.rglob("Cargo.toml"):
            old = manifest.read_text()
            lines = []
            for line in old.splitlines(keepends=True):
                match = re.match(r'(\s*)([\w-]+)\s*=\s*\{(.*)\}(\s*(?:#.*)?)$', line.rstrip("\n"))
                if match:
                    fields = match[3]
                    shared_git = re.search(r'git\s*=\s*"https://github.com/storytold/(craft-libs|egui(?:\.git)?|winit(?:\.git)?)"', fields)
                    legacy_path = re.search(r'path\s*=\s*"[^"]*framework/craft-libs-legacy/[^\"]*"', fields)
                    if shared_git or legacy_path:
                        alias = re.search(r'package\s*=\s*"([^"]+)"', fields)
                        package = alias[1] if alias else match[2]
                        if package not in packages:
                            errors.append({"manifest": str(manifest.relative_to(stage)), "package": package})
                        else:
                            fields = re.sub(r'(?:git|rev|branch|tag|path)\s*=\s*"[^"]*"\s*,?\s*', '', fields)
                            relative = os.path.relpath(packages[package], manifest.parent)
                            line = f'{match[1]}{match[2]} = {{ path = "{relative}", {fields.strip().rstrip(",")} }}{match[4]}\n'
                lines.append(line)
            new = ''.join(lines)
            if new != old:
                manifest.write_text(new)
                changes.append(str(manifest.relative_to(stage)))
    config = stage / "polymath/.cargo/config.toml"
    text = config.read_text()
    text = re.sub(r'^target-dir\s*=.*$', f'target-dir = "{LIVE.parent / "reader/target"}"', text, flags=re.M)
    text = re.sub(r'^CRAFT_I18N_DIR\s*=.*$', f'CRAFT_I18N_DIR = {{ value = "{stage / "framework/craft-i18n"}", relative = false }}', text, flags=re.M)
    config.write_text(text)
    # Parse every changed manifest immediately: normalization is mechanical, not compilation.
    for rel in changes:
        read_toml(stage / rel)
    return {"changed_manifests": changes, "unresolved_packages": errors}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--destination", type=Path, default=HOST / "artifacts/full-upstream")
    parser.add_argument("--finalize", action="store_true", help="Finish only normalization after a failed materialization; preserve existing stage files")
    args = parser.parse_args()
    stage = args.destination.resolve()
    if args.finalize:
        receipt = stage / "manifest.json"
        manifest = json.loads(receipt.read_text())
        if manifest["status"] != "failed-partial-stage-preserved" or not (stage / "framework/winit/Cargo.toml").exists():
            raise SystemExit("Finalize requires a failed stage with all source exports present")
        manifest["dependency_paths"] = normalize_paths(stage)
        # Validate all root manifests, including ones changed before the interrupted pass.
        for name in SELECTED | {"polymath", "framework/winit"}:
            root_manifest = stage / name / "Cargo.toml"
            if root_manifest.exists():
                read_toml(root_manifest)
        manifest.pop("error", None)
        manifest["source_bytes"] = sum(p.lstat().st_size for p in stage.rglob("*") if p.is_file() and not p.is_symlink())
        manifest["status"] = "staged-needs-conflict-and-api-reconciliation"
        receipt.write_text(json.dumps(manifest, indent=2) + "\n")
        print(json.dumps({"candidate": str(stage), "status": manifest["status"], "source_bytes": manifest["source_bytes"], "conflicts": len(manifest["conflicts"])}), flush=True)
        return
    if stage.exists():
        raise SystemExit(f"Refusing to overwrite existing stage: {stage}")
    stage.mkdir(parents=True)
    (stage / "_review").mkdir()
    manifest = {"status": "materializing", "source_only": True, "live_root": str(LIVE), "candidate": str(stage), "repositories": [], "conflicts": []}
    receipt = stage / "manifest.json"
    receipt.write_text(json.dumps(manifest, indent=2) + "\n")
    specs = json.loads((HOST / "docs/upstream-december/targets.json").read_text())["repositories"]
    try:
        for spec in specs:
            if spec["path"] not in SELECTED:
                continue
            summary, conflicts = reconcile(stage, spec["path"], LIVE / spec["path"], spec["base"], spec["target"])
            manifest["repositories"].append(summary)
            manifest["conflicts"].extend(conflicts)
            print(json.dumps(summary), flush=True)
        host_records = copy_host(stage / "polymath")
        (stage / "_review/host-files.json").write_text(json.dumps(host_records, indent=2) + "\n")
        bare = stage / "_review/winit-source.git"
        run("git", "init", "--bare", str(bare))
        for revision, source in ((WINIT_TARGET, "https://github.com/storytold/winit.git"), (WINIT_BASE, str(Path.home() / ".cargo/git/db/winit-0b02aa607dc0343f"))):
            run("git", "-C", str(bare), "fetch", "--no-tags", "--depth=1", source, revision)
        actual = git(bare, "rev-parse", WINIT_TARGET).decode().strip()
        if actual != WINIT_TARGET:
            raise RuntimeError("winit target object did not match")
        summary, conflicts = reconcile(stage, "framework/winit", bare, WINIT_BASE, WINIT_TARGET, LIVE / "framework/winit")
        manifest["repositories"].append(summary)
        manifest["conflicts"].extend(conflicts)
        manifest["dependency_paths"] = normalize_paths(stage)
        manifest["source_bytes"] = sum(p.lstat().st_size for p in stage.rglob("*") if p.is_file() and not p.is_symlink())
        manifest["status"] = "staged-needs-conflict-and-api-reconciliation"
    except Exception as error:
        manifest["status"] = "failed-partial-stage-preserved"
        manifest["error"] = str(error)
        raise
    finally:
        receipt.write_text(json.dumps(manifest, indent=2) + "\n")
        (stage / "_review/conflicts.json").write_text(json.dumps(manifest["conflicts"], indent=2) + "\n")
    print(json.dumps({"candidate": str(stage), "status": manifest["status"], "source_bytes": manifest["source_bytes"], "conflicts": len(manifest["conflicts"])}), flush=True)


if __name__ == "__main__":
    main()
