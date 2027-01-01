"""Reproduce the public series from a full clone with tags and Kimün 0.55.0.

Run from the repository root with Python 3.12 or newer:
    python3 site/tools/releases.py > releases.csv
    diff site/public/assets/releases.csv releases.csv
"""

import csv
import io
import json
import re
import subprocess
import sys
import tarfile
import tempfile
from pathlib import Path


def git(*args):
    return subprocess.check_output(["git", *args]).decode().strip()


def declared_tests(root):
    tests = re.compile(rb"^\s*#\[test\]", re.M)
    sources = (path for path in Path(root).rglob("*.rs") if not path.is_symlink())
    return sum(len(tests.findall(path.read_bytes())) for path in sources)


def extract(commit, root):
    archive = subprocess.check_output(["git", "archive", commit])
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        tar.extractall(root, filter="data")


def measure(tag):
    commit = git("rev-parse", tag + "^{commit}")
    config = git("rev-parse", commit + ":.kimun.toml")
    with tempfile.TemporaryDirectory() as root:
        extract(commit, root)
        report = json.loads(subprocess.check_output(["km", "score", "--format", "json"], cwd=root))
        count = declared_tests(root)
    return [tag, commit, "0.55.0", config, report["score"], report["total_loc"], count]


def release_tags():
    tags = git("tag", "--merged", "v0.24.1", "--list", "v*", "--sort=version:refname").split()
    stable = re.compile(r"v\d+\.\d+\.\d+")
    return list(filter(stable.fullmatch, tags[tags.index("v0.5.0"):]))


def measurements():
    releases = release_tags()
    if len(releases) != 30 or releases[-1] != "v0.24.1":
        sys.exit("Expected 30 releases. Check local tags and commit history.")
    rows = [measure(tag) for tag in releases]
    if len({row[3] for row in rows}) != 1:
        sys.exit("The Kimün configuration changed within this series.")
    return rows


def main():
    if subprocess.check_output(["km", "--version"]).strip() != b"km 0.55.0":
        sys.exit("Use Kimün 0.55.0 to reproduce this series.")
    rows = measurements()
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["ref", "sha", "km", "config", "score", "loc", "declared"])
    writer.writerows(rows)


if __name__ == "__main__":
    main()
