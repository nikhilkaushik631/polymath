#!/usr/bin/env python3
"""Prepare or verify the offline Windows Tectonic runtime using synthetic inputs."""

import argparse
import base64
from concurrent.futures import ThreadPoolExecutor
import hashlib
import importlib.util
import json
import os
from pathlib import Path, PurePosixPath, PureWindowsPath
import re
import shutil
import stat
import subprocess
import tempfile
import time
import zipfile

ROOT = Path(__file__).resolve().parents[1]
SPEC = importlib.util.spec_from_file_location("latex_runtime", ROOT / "packaging/latex-runtime.py")
assert SPEC and SPEC.loader
recipe = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(recipe)

DEFAULT = ROOT / ".toolchains/windows-latex"
TARGET = "x86_64-pc-windows-msvc"
ARCHIVE = f"tectonic-{recipe.VERSION}-{TARGET}.zip"
ARCHIVE_SHA = "f61ce51f0b0ade1015b7de7ef368541c5424e9756ecbd0d7af97d6d48030845f"
URL = recipe.URL.rsplit("/", 1)[0] + "/" + ARCHIVE
BUNDLE_DIGEST = "6ffe055852f8faf66c0acbe1a7fb27f87b869a90bad1204f3bf4d9683f597c7c"
FONT_PATTERN = re.compile(r"(?:cm[a-z]*|msam|msbm|eufm|eufb|eusm|eusb)\d+\.(?:pfb|tfm|vf)$|lm.*\.otf$")
BIB_STYLES = ("plain.bst", "alpha.bst", "abbrv.bst", "unsrt.bst", "plainnat.bst", "abbrvnat.bst", "unsrtnat.bst")
METADATA = {
    "version": recipe.VERSION, "target": TARGET, "archive_url": URL,
    "archive_sha256": ARCHIVE_SHA, "upstream_bundle": recipe.BUNDLE_URL,
}


def download(url, target, limit):
    subprocess.run([
        "curl.exe", "--disable", "--fail", "--silent", "--show-error", "--location",
        "--proto", "=https", "--proto-redir", "=https", "--connect-timeout", "15",
        "--max-time", "120", "--max-filesize", str(limit), "--output", str(target), "--", url,
    ], check=True, timeout=125)
    if not 0 < target.stat().st_size <= limit:
        raise ValueError(f"Unexpected download size: {url}")


def compiler_archive(cache):
    archive = cache / ARCHIVE
    if archive.is_file() and not archive.is_symlink() and recipe.digest(archive) == ARCHIVE_SHA:
        return archive
    with tempfile.TemporaryDirectory(prefix="archive-", dir=cache) as scratch:
        incoming = Path(scratch) / ARCHIVE
        download(URL, incoming, 32 * 1024**2)
        if recipe.digest(incoming) != ARCHIVE_SHA:
            raise ValueError("Official Windows Tectonic archive checksum mismatch")
        os.replace(incoming, archive)
    return archive


def extract_compiler(archive, stage):
    selected = {}
    with zipfile.ZipFile(archive) as package:
        for item in package.infolist():
            original = item.orig_filename
            path = PurePosixPath(original)
            if path.is_absolute() or ".." in path.parts or any(c in original for c in "\\:\x00"):
                raise ValueError(f"Unexpected compiler archive path: {original!r}")
            if item.is_dir() or (path.name.lower() != "tectonic.exe" and path.suffix.lower() != ".dll"):
                continue
            mode = stat.S_IFMT(item.external_attr >> 16) if item.create_system == 3 else 0
            name = path.name.lower()
            if (name in selected or PureWindowsPath(name).is_reserved() or mode not in {0, stat.S_IFREG}
                    or not 0 < item.file_size <= 96 * 1024**2):
                raise ValueError(f"Unexpected compiler archive member: {item.filename}")
            selected[name] = item
        if "tectonic.exe" not in selected:
            raise ValueError("Official Windows archive has no Tectonic executable")
        for name, item in selected.items():
            with package.open(item) as source, (stage / name).open("xb") as target:
                shutil.copyfileobj(source, target)
    return sorted(selected)


def inspect_imports(stage, binaries):
    dumpbin = shutil.which("dumpbin.exe")
    if not dumpbin:
        vswhere = Path(os.environ["ProgramFiles(x86)"]) / "Microsoft Visual Studio/Installer/vswhere.exe"
        instance = Path(subprocess.check_output([
            str(vswhere), "-latest", "-products", "*", "-requires",
            "Microsoft.VisualStudio.Component.VC.Tools.x86.x64", "-property", "installationPath",
        ], text=True, timeout=15).strip())
        version = (instance / "VC/Auxiliary/Build/Microsoft.VCToolsVersion.default.txt").read_text().strip()
        dumpbin = str(instance / f"VC/Tools/MSVC/{version}/bin/Hostx64/x64/dumpbin.exe")
    system = Path(os.environ["SystemRoot"]) / "System32"
    result = {}
    for name in binaries:
        headers = subprocess.check_output([dumpbin, "/nologo", "/headers", str(stage / name)], text=True, timeout=15)
        if not re.search(r"^\s*8664 machine\s+\(x64\)", headers, re.MULTILINE):
            raise ValueError(f"Expected an x64 runtime binary: {name}")
        output = subprocess.check_output([dumpbin, "/nologo", "/dependents", str(stage / name)], text=True, timeout=15)
        imports = sorted({dll.lower() for dll in re.findall(r"^\s*([a-z0-9_.-]+\.dll)\s*$",
                                                            output, re.IGNORECASE | re.MULTILINE)})
        for dll in imports:
            if dll not in binaries and not dll.startswith(("api-ms-win-", "ext-ms-win-")) and not (system / dll).is_file():
                raise ValueError(f"{name} has a missing DLL import: {dll}")
        result[name] = imports
    return result


def fixture_directory(seed):
    seed.mkdir()
    (seed / "references.bib").write_text(recipe.BIB, encoding="utf-8", newline="\n")
    for variant in recipe.VARIANTS:
        (seed / f"{variant}.tex").write_text(recipe.seed_text(variant), encoding="utf-8", newline="\n")


def run_tex(executable, seed, output, bundle, env, fixture, *, offline, log):
    # Tectonic treats a Windows drive prefix as a URL scheme.
    location = bundle.as_uri() if isinstance(bundle, Path) else bundle
    return subprocess.run([
        str(executable), "--untrusted", "--color", "never", "--keep-logs",
        *(["--only-cached"] if offline else []), "--bundle", location, "--outdir", str(output), fixture,
    ], cwd=seed, env=env, stdout=log, stderr=subprocess.STDOUT, timeout=90 if offline else 480)


def resource_fingerprint(inventory):
    return hashlib.sha256(json.dumps(inventory, sort_keys=True).encode()).hexdigest()


def warm_bundle(executable, stage, work, cache, log):
    seed, output = work / "warm", work / "warm-output"
    fixture_directory(seed)
    output.mkdir()
    cache_dir = cache / "build-cache"
    env = dict(os.environ, TECTONIC_CACHE_DIR=str(cache_dir), TECTONIC_UNTRUSTED_MODE="1")
    for variant in recipe.VARIANTS:
        run_tex(executable, seed, output, recipe.BUNDLE_URL, env, f"{variant}.tex",
                offline=False, log=log).check_returncode()
    data = cache_dir / "bundles/data"
    indexes = list(data.glob("*.index"))
    if len(indexes) != 1 or indexes[0].stem != BUNDLE_DIGEST:
        raise ValueError("Tectonic cached an unexpected upstream resource bundle")
    index = indexes[0]
    cache_files = data / index.stem
    names = {line.rsplit(" ", 2)[0] for line in index.read_text(encoding="utf-8").splitlines()}
    extras = sorted({name for name in names if FONT_PATTERN.fullmatch(name)} | (names & set(BIB_STYLES)))

    def cache_resource(name):
        if not (cache_files / name).is_file():
            subprocess.run([str(executable), "-X", "bundle", "cat", name], env=env, cwd=seed,
                           stdout=subprocess.DEVNULL, stderr=log, check=True, timeout=90)

    with ThreadPoolExecutor(max_workers=3) as pool:
        for offset in range(0, len(extras), 3):
            list(pool.map(cache_resource, extras[offset:offset + 3]))
    if any(not (cache_files / name).is_file() for name in extras):
        raise ValueError("The complete font and bibliography resource set was not cached")
    resources = sorted(path for path in cache_files.iterdir() if path.is_file() and path.name != "SHA256SUM")
    inventory = [receipt(path, cache_files) for path in resources]
    fingerprint = resource_fingerprint(inventory)
    with zipfile.ZipFile(stage / "resources.zip", "w", compression=zipfile.ZIP_DEFLATED) as bundle:
        for path in resources:
            item = zipfile.ZipInfo(path.name, date_time=(1980, 1, 1, 0, 0, 0))
            item.compress_type = zipfile.ZIP_DEFLATED
            item.external_attr = 0o100644 << 16
            bundle.writestr(item, path.read_bytes())
        bundle.writestr("SHA256SUM", fingerprint + "\n")
    return {
        "upstream_bundle": recipe.BUNDLE_URL, "upstream_digest": index.stem,
        "subset_digest": fingerprint, "files": inventory,
        "notice": "Unmodified TeX support files retain their component notices. This is a selected offline subset.",
    }


def run_offline_checks(executable, stage, work, log):
    seed, output = work / "offline fixtures", work / "offline output"
    fixture_directory(seed)
    output.mkdir()
    (seed / "inline.tex").write_text(
        r"\documentclass{article}\begin{document}Inline $\frac{a_i}{\beta^2}$.\end{document}",
        encoding="utf-8",
    )
    chapter = seed / "chapters"
    chapter.mkdir()
    (chapter / "chapter.tex").write_text("Synthetic relative chapter.", encoding="utf-8")
    (chapter / "pixel.png").write_bytes(base64.b64decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+ip1sAAAAASUVORK5CYII="
    ))
    (seed / "relative.tex").write_text(
        r"\documentclass[12pt]{report}\usepackage{graphicx}\begin{document}"
        r"\input{chapters/chapter.tex}\includegraphics{chapters/pixel.png}\end{document}",
        encoding="utf-8",
    )
    (seed / "invalid.tex").write_text(
        r"\documentclass{article}\begin{document}\unknownPolymathCommand\end{document}",
        encoding="utf-8",
    )
    checks = []
    env = dict(os.environ, TECTONIC_CACHE_DIR=str(work / "offline-cache"), TECTONIC_UNTRUSTED_MODE="1")
    for variant in [*recipe.VARIANTS, "inline", "relative", "invalid"]:
        print(f"Offline fixture: {variant}", flush=True)
        started = time.monotonic()
        result = run_tex(executable, seed, output, stage / "resources.zip", env, f"{variant}.tex",
                         offline=True, log=log)
        pdf = output / f"{variant}.pdf"
        if variant == "invalid":
            if result.returncode == 0 or pdf.exists():
                raise ValueError("Invalid LaTeX syntax unexpectedly produced a PDF")
        else:
            result.check_returncode()
            if not pdf.read_bytes().startswith(b"%PDF-"):
                raise ValueError(f"Offline fixture did not produce a PDF: {variant}")
        checks.append({"fixture": variant, "returncode": result.returncode,
                       "seconds": round(time.monotonic() - started, 3)})
    return checks


def receipt(path, base):
    return {"path": path.relative_to(base).as_posix(), "bytes": path.stat().st_size,
            "sha256": recipe.digest(path)}


def write_json(path, data):
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8", newline="\n")


def verify(runtime):
    manifest = json.loads((runtime / "manifest.json").read_text(encoding="utf-8"))
    if any(manifest.get(key) != value for key, value in METADATA.items()):
        raise ValueError("Tectonic runtime manifest does not match the Windows release pin")
    expected = {"tectonic.exe", "resources.zip", "licenses/RESOURCE-MANIFEST.json",
                "validation.json", *(f"licenses/{name}" for name in recipe.LICENSE_URLS)}
    seen = set()
    for item in manifest["files"]:
        name = item["path"]
        if name in seen or (name not in expected and not re.fullmatch(r"[a-z0-9_.-]+\.dll", name)):
            raise ValueError(f"Unexpected runtime manifest path: {name}")
        path = runtime / name
        if path.is_symlink() or not path.is_file() or receipt(path, runtime) != item:
            raise ValueError(f"Missing or invalid Tectonic runtime file: {path}")
        seen.add(name)
    if not expected <= seen:
        raise ValueError("Tectonic runtime manifest is missing required files")
    resources = json.loads((runtime / "licenses/RESOURCE-MANIFEST.json").read_text(encoding="utf-8"))
    if resources["upstream_bundle"] != recipe.BUNDLE_URL or resources["upstream_digest"] != BUNDLE_DIGEST:
        raise ValueError("Tectonic resource manifest does not match the upstream bundle pin")
    inventory = resources["files"]
    fingerprint = resource_fingerprint(inventory)
    if fingerprint != resources["subset_digest"]:
        raise ValueError("Tectonic resource fingerprint mismatch")
    with zipfile.ZipFile(runtime / "resources.zip") as archive:
        names = [item["path"] for item in inventory]
        if len(archive.namelist()) != len(set(names)) + 1 or set(archive.namelist()) != {*names, "SHA256SUM"}:
            raise ValueError("Tectonic ZIP inventory mismatch")
        if archive.read("SHA256SUM") != (fingerprint + "\n").encode():
            raise ValueError("Tectonic ZIP fingerprint mismatch")
        for item in inventory:
            member = archive.getinfo(item["path"])
            if member.file_size != item["bytes"] or hashlib.sha256(archive.read(member)).hexdigest() != item["sha256"]:
                raise ValueError(f"Invalid Tectonic support resource: {item['path']}")
    print(f"Verified Windows Tectonic {recipe.VERSION}, {len(inventory)} support files: {runtime}")
    for name in ("tectonic.exe", "resources.zip"):
        print(f"{name}: {receipt(runtime / name, runtime)}")


def prepare(runtime):
    if os.name != "nt":
        raise ValueError("Windows Tectonic preparation requires Windows")
    if runtime.exists():
        verify(runtime)
        return
    cache = runtime.with_name(runtime.name + "-cache")
    cache.mkdir(parents=True, exist_ok=True)
    archive = compiler_archive(cache)
    log_path = cache / "preparation.log"
    print(f"Tectonic preparation log: {log_path}", flush=True)
    with tempfile.TemporaryDirectory(prefix="tectonic-stage-", dir=runtime.parent) as scratch:
        work = Path(scratch)
        stage = work / "runtime"
        stage.mkdir()
        binaries = extract_compiler(archive, stage)
        imports = inspect_imports(stage, binaries)
        licenses = stage / "licenses"
        licenses.mkdir()
        for name, url in recipe.LICENSE_URLS.items():
            download(url, licenses / name, 512 * 1024)
        with log_path.open("ab") as log:
            resources = warm_bundle(stage / "tectonic.exe", stage, work, cache, log)
            write_json(licenses / "RESOURCE-MANIFEST.json", resources)
            checks = run_offline_checks(stage / "tectonic.exe", stage, work, log)
        write_json(stage / "validation.json", {"offline_checks": checks, "dll_imports": imports})
        payload = [*(stage / name for name in binaries), stage / "resources.zip",
                   stage / "validation.json", *sorted(licenses.iterdir())]
        write_json(stage / "manifest.json", {**METADATA, "files": [receipt(path, stage) for path in payload]})
        verify(stage)
        stage.rename(runtime)
    print(f"Prepared Windows Tectonic runtime: {runtime}")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("prepare", "verify"))
    parser.add_argument("--runtime", type=Path, default=DEFAULT)
    args = parser.parse_args()
    try:
        (prepare if args.mode == "prepare" else verify)(args.runtime.resolve())
    except (OSError, ValueError, KeyError, zipfile.BadZipFile, subprocess.SubprocessError) as error:
        raise SystemExit(f"Tectonic runtime {args.mode} failed: {error}") from error
