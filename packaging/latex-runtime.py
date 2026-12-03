#!/usr/bin/env python3
"""Provision/verify Polymath's small offline Tectonic runtime (never user documents).

Preparation explicitly downloads pinned public compiler/TeX support files. Runtime
compilation uses the resulting ZIP and --only-cached, with no network access needed.
"""
import argparse
from concurrent.futures import ThreadPoolExecutor
import re
import hashlib
import json
import os
import platform
from pathlib import Path
import subprocess
import tarfile
import tempfile
import urllib.request
import zipfile

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT.parent.parent / "installers/tectonic"
VERSION = "0.17.0"
ARCHIVE = "tectonic-0.17.0-aarch64-apple-darwin.tar.gz"
ARCHIVE_SHA = "a3f1cac7c5678f01661a92212f58480ae3b0634115d880dbc59e2953ded45667"
URL = "https://github.com/tectonic-typesetting/tectonic/releases/download/tectonic%400.17.0/" + ARCHIVE
BUNDLE_URL = "https://relay.fullyjustified.net/default_bundle_v33.tar"
SEED = r"""\documentclass{article}
\usepackage{amsmath,amssymb,geometry,graphicx,xcolor,hyperref,booktabs,longtable,array,enumitem,listings,fontspec,natbib}
\geometry{margin=1in}
\title{Polymath LaTeX validation}\author{Synthetic test}
\begin{document}\maketitle
\section{Mathematics} $\alpha+\beta=\gamma$, $\frac{a}{b}$, $x_i^{j^2}$,
$\mathbb{R}\mathfrak{g}\boldsymbol{\alpha}$.
{\small Small $\frac{x}{y}$.} {\Large Large $a_i^2$.} \textbf{Bold} \textit{Italic} \textsf{Sans} \texttt{Mono}.
\[\int_0^1x^2\,dx=\frac13 \qquad \begin{pmatrix}1&2\\3&4\end{pmatrix}\]
\begin{itemize}\item Local document compilation.\end{itemize}
\begin{tabular}{lr}\toprule Item & Value\\\midrule Test & 42\\\bottomrule\end{tabular}
\begin{lstlisting}[language=Python]
print("Polymath")
\end{lstlisting}
\href{https://example.com}{Link}. A citation \citep{polymath}.
\bibliographystyle{plainnat}\bibliography{references}\end{document}
"""
BIB = "@book{polymath, author={Polymath}, title={Synthetic validation}, year={2026}, publisher={Local test}}\n"
VARIANTS = ["article", "article11", "article12", "report", "book"]


def seed_text(variant):
    documentclass = {"article11": "[11pt]{article}", "article12": "[12pt]{article}"}.get(variant, "{" + variant + "}")
    return SEED.replace("\\documentclass{article}", "\\documentclass" + documentclass)


LICENSE_URLS = {
    "Tectonic-MIT.txt": "https://raw.githubusercontent.com/tectonic-typesetting/tectonic/tectonic%400.17.0/LICENSE",
    "LaTeX-LPPL-1.3c.txt": "https://www.latex-project.org/lppl/lppl-1-3c.txt",
    "TeX-Live-COPYING.txt": "https://tug.org/texlive/LICENSE.TL",
    "Tectonic-Cargo.lock": "https://raw.githubusercontent.com/tectonic-typesetting/tectonic/tectonic%400.17.0/Cargo.lock",
}


def digest(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def verify(runtime):
    manifest = json.loads((runtime / "manifest.json").read_text())
    for entry in manifest["files"]:
        relative = Path(entry["path"])
        if relative.is_absolute() or ".." in relative.parts:
            raise SystemExit("Invalid runtime manifest path")
        path = runtime / relative
        if path.is_symlink() or not path.is_file() or digest(path) != entry["sha256"]:
            raise SystemExit(f"LaTeX runtime checksum mismatch or missing file: {path}")
    with zipfile.ZipFile(runtime / "resources.zip") as archive:
        if archive.testzip() is not None or "SHA256SUM" not in archive.namelist():
            raise SystemExit("Invalid LaTeX resource ZIP")
    print(f"Verified Tectonic {manifest['version']}: {len(manifest['files'])} runtime files")


def prepare(runtime):
    if platform.system() != "Darwin" or platform.machine() not in {"arm64", "aarch64"}:
        raise SystemExit("This runtime preparation currently targets Apple Silicon macOS only")
    runtime.mkdir(parents=True, exist_ok=True)
    archive = runtime / ARCHIVE
    if not archive.exists():
        urllib.request.urlretrieve(URL, archive)
    if digest(archive) != ARCHIVE_SHA:
        raise SystemExit("Official Tectonic archive checksum mismatch")
    with tarfile.open(archive) as package:
        members = package.getmembers()
        if len(members) != 1 or members[0].name != "tectonic" or not members[0].isfile():
            raise SystemExit("Unexpected compiler archive entries")
        package.extractall(runtime, filter="data")
    seed = runtime / "seed"
    out = seed / "out"
    out.mkdir(parents=True, exist_ok=True)
    (seed / "references.bib").write_text(BIB)
    for variant in VARIANTS:
        (seed / f"{variant}.tex").write_text(seed_text(variant))
    env = dict(os.environ, TECTONIC_CACHE_DIR=str(runtime / "build-cache"), TECTONIC_UNTRUSTED_MODE="1")
    with (seed / "warm.log").open("w") as log:
        for variant in VARIANTS:
            subprocess.run([str(runtime / "tectonic"), "--untrusted", "--keep-logs", "--bundle", BUNDLE_URL,
                            "--outdir", str(out), str(seed / f"{variant}.tex")], env=env, check=True,
                           stdout=log, stderr=subprocess.STDOUT, timeout=1200)
    # The default bundle's content-addressed cache keeps original support bytes.
    data = runtime / "build-cache/bundles/data"
    indexes = list(data.glob("*.index"))
    if len(indexes) != 1:
        raise SystemExit("Expected one pinned upstream resource bundle")
    # Include complete standard font families, not only glyph sizes touched by
    # the smoke fixture (inline fractions need cmmi7, for example).
    font_pattern = re.compile(r"(?:cm[a-z]*|msam|msbm|eufm|eufb|eusm|eusb)\d+\.(?:pfb|tfm|vf)$|lm.*\.otf$")
    names = [line.rsplit(" ", 2)[0] for line in indexes[0].read_text().splitlines()]
    extras = [name for name in names if font_pattern.fullmatch(name)]
    extras += [name for name in ["plain.bst", "alpha.bst", "abbrv.bst", "unsrt.bst", "plainnat.bst", "abbrvnat.bst", "unsrtnat.bst"] if name in names]
    def cache_resource(name):
        if not (data / indexes[0].stem / name).exists():
            subprocess.run([str(runtime / "tectonic"), "-X", "bundle", "cat", name],
                           env=env, cwd=seed, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
                           check=True, timeout=90)
    with ThreadPoolExecutor(max_workers=8) as pool:
        list(pool.map(cache_resource, extras))
    files = sorted((data / indexes[0].stem).iterdir())
    files = [p for p in files if p.is_file() and p.name != "SHA256SUM"]
    inventory = [{"path": p.name, "bytes": p.stat().st_size, "sha256": digest(p)} for p in files]
    fingerprint = hashlib.sha256(json.dumps(inventory, sort_keys=True).encode()).hexdigest()
    staged_zip = runtime / "resources.staging.zip"
    with zipfile.ZipFile(staged_zip, "w", compression=zipfile.ZIP_DEFLATED) as z:
        for p in files:
            item = zipfile.ZipInfo(p.name, date_time=(1980, 1, 1, 0, 0, 0))
            item.compress_type = zipfile.ZIP_DEFLATED
            item.external_attr = 0o100644 << 16
            z.writestr(item, p.read_bytes())
        z.writestr("SHA256SUM", fingerprint + "\n")
    os.replace(staged_zip, runtime / "resources.zip")
    licenses = runtime / "licenses"
    licenses.mkdir(exist_ok=True)
    for name, url in LICENSE_URLS.items():
        urllib.request.urlretrieve(url, licenses / name)
    (licenses / "RESOURCE-MANIFEST.json").write_text(json.dumps({
        "upstream_bundle": BUNDLE_URL, "upstream_digest": indexes[0].stem,
        "subset_digest": fingerprint, "files": inventory,
        "notice": "Unmodified TeX support files; individual copyright/license notices remain in their headers. This is a selected offline subset, not a full TeX Live distribution."
    }, indent=2) + "\n")
    with tempfile.TemporaryDirectory(prefix="polymath-latex-verify-") as tmp:
        scratch = Path(tmp)
        (scratch / "references.bib").write_text(BIB)
        for variant in VARIANTS:
            (scratch / f"{variant}.tex").write_text(seed_text(variant))
        isolated = dict(os.environ, TECTONIC_CACHE_DIR=str(scratch / "cache"), TECTONIC_UNTRUSTED_MODE="1")
        for variant in VARIANTS:
            subprocess.run([str(runtime / "tectonic"), "--untrusted", "--only-cached", "--bundle",
                            str(runtime / "resources.zip"), "--outdir", str(scratch), str(scratch / f"{variant}.tex")],
                           env=isolated, check=True, timeout=90)
            if not (scratch / f"{variant}.pdf").read_bytes().startswith(b"%PDF-"):
                raise SystemExit("Offline compiler did not produce a PDF")
    payload = [runtime / "tectonic", runtime / "resources.zip", *sorted(licenses.iterdir())]
    manifest = {
        "version": VERSION, "target": "aarch64-apple-darwin", "archive_url": URL,
        "archive_sha256": ARCHIVE_SHA, "upstream_bundle": BUNDLE_URL,
        "offline_seed": "article (10/11/12pt), report, book + AMS math, geometry, graphicx, xcolor, hyperref, tables, lists, listings, fontspec and natbib/plainnat",
        "files": [{"path": str(p.relative_to(runtime)), "bytes": p.stat().st_size, "sha256": digest(p)} for p in payload],
    }
    (runtime / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    verify(runtime)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=["prepare", "verify"])
    parser.add_argument("--runtime", type=Path, default=DEFAULT)
    args = parser.parse_args()
    (prepare if args.mode == "prepare" else verify)(args.runtime.resolve())
