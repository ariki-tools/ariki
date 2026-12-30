"""Select native macOS tests from both sides of every change."""

import json
import subprocess
import sys


def content_only(path):
    return path.startswith((b"site/", b"brand/", b"docs/")) or (
        b"/" not in path and path.endswith(b".md")
    )


def platforms(base, head, native="macos-26"):
    if native not in ("macos-26", "macos-15"):
        raise ValueError("Expected a native Apple Silicon image")
    changes = subprocess.check_output([
        "git", "diff", "--no-ext-diff", "--no-renames", "--name-only", "-z",
        f"{base}...{head}", "--",
    ])
    paths = changes.split(b"\0")[:-1]
    docs = bool(paths) and all(map(content_only, paths))
    entries = [
        {"context": "ubuntu-latest", "os": "ubuntu-latest"},
        {"context": "macos-latest", "os": "macos-26-intel" if docs else native},
    ]
    if any(p.startswith((b".github/scripts/", b".github/workflows/")) for p in paths):
        entries.append({"context": "macos-intel", "os": "macos-26-intel"})
    return {"include": entries}


if __name__ == "__main__":
    print(json.dumps(platforms(*sys.argv[1:])))
