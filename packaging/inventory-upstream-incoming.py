#!/usr/bin/env python3
"""Record incoming commits without fetching, modifying checkouts or building.

The reviewed targets are explicit: rerunning never silently moves the goalposts.
Per-feature implementation/validation is maintained separately in batches.json.
"""
import csv
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "upstream-december"


def git(repo, *args):
    return subprocess.check_output(
        ["git", "-C", str(ROOT.parent / repo), *args], text=True
    ).strip()


def main():
    targets = json.loads((OUT / "targets.json").read_text())
    counts = []
    with (OUT / "incoming.csv").open("w", newline="") as stream:
        writer = csv.writer(stream, lineterminator="\n")
        writer.writerow(["repository", "commit", "kind", "subject"])
        for repo in targets["repositories"]:
            lines = git(
                repo["path"], "log", "--reverse", "--topo-order",
                "--format=%H%x09%P%x09%s", f'{repo["base"]}..{repo["target"]}',
            ).splitlines()
            merges = 0
            for line in lines:
                sha, parents, subject = line.split("\t", 2)
                merge = len(parents.split()) > 1
                merges += int(merge)
                writer.writerow([repo["path"], sha, "merge" if merge else "change", subject])
            counts.append({"repository": repo["path"], "commits": len(lines), "merges": merges})
    (OUT / "counts.json").write_text(json.dumps(counts, indent=2) + "\n")
    print(json.dumps(counts, indent=2))


if __name__ == "__main__":
    main()
