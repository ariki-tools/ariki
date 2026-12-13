"""Static checks, from the cheapest to the widest.

Tier 0  one edited file      linters + km cogcom of that file           (milliseconds)
Tier 1  the change           the stage (pre-commit) or the working
                             changes (agent stop): each touched file,
                             as it will be committed, against HEAD      (sub-second)
Tier 2  the project          full kimün against the base of the push   (seconds, see gates.py)
"""

from __future__ import annotations

import json
import shutil
import subprocess
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

from .util import git, has_head, run, state_dir, which

# extension -> list of (tool, argv prefix). Files are appended to the argv.
LINTERS: dict[str, list[tuple[str, list[str]]]] = {
    ".py": [
        ("ruff", ["ruff", "check", "--quiet", "--output-format", "concise"]),
        ("ruff", ["ruff", "format", "--check", "--quiet"]),
    ],
    ".js": [("biome", ["biome", "lint", "--max-diagnostics=20"])],
    ".sh": [("shellcheck", ["shellcheck", "-f", "gcc"])],
    ".bash": [("shellcheck", ["shellcheck", "-f", "gcc"])],
    ".go": [("gofmt", ["gofmt", "-l"])],
    ".rs": [("rustfmt", ["rustfmt", "--check", "--edition", "2024"])],
    ".rb": [("rubocop", ["rubocop", "--format", "emacs", "--force-exclusion"])],
    ".dart": [("dart", ["dart", "format", "--output=none", "--set-exit-if-changed"])],
    ".yml": [("actionlint", ["actionlint", "-oneline"])],
    "Dockerfile": [("hadolint", ["hadolint"])],
}
for _ext in (".ts", ".tsx", ".jsx", ".mjs", ".cjs", ".json", ".jsonc", ".css"):
    LINTERS[_ext] = LINTERS[".js"]
LINTERS[".yaml"] = LINTERS[".yml"]

KIMUN_CONFIG = ".kimun.toml"


@dataclass
class Result:
    ok: bool = True
    problems: list[str] = field(default_factory=list)  # fail the gate
    notes: list[str] = field(default_factory=list)  # informative

    def fail(self, msg: str) -> None:
        self.ok = False
        self.problems.append(msg)

    def extend(self, other: Result) -> None:
        self.ok = self.ok and other.ok
        self.problems += other.problems
        self.notes += other.notes


def _linter_key(path: str) -> str:
    name = Path(path).name
    if name == "Dockerfile" or name.startswith("Dockerfile."):
        return "Dockerfile"
    suffix = Path(path).suffix
    if suffix in (".yml", ".yaml") and "/.github/workflows/" not in f"/{path}":
        return ""  # actionlint only knows workflows
    return suffix


def lint(root: Path, files: list[str]) -> Result:
    """Run the linters that are installed over the files that exist, grouped per tool."""
    res = Result()
    groups: dict[tuple, list[str]] = {}
    for f in files:
        if not (root / f).is_file():
            continue
        for tool, argv in LINTERS.get(_linter_key(f), []):
            if which(tool):
                groups.setdefault((tool, tuple(argv)), []).append(f)
    for (tool, argv), group in groups.items():
        code, out = run([*argv, *group], cwd=root, timeout=60)
        if code != 0 and out:
            res.fail(f"[{tool}] " + out.replace("\n", f"\n[{tool}] "))
        elif code != 0:
            res.fail(f"[{tool}] failed on: {' '.join(group)}")
    return res


def secrets_staged(root: Path) -> Result:
    res = Result()
    if not which("gitleaks"):
        res.notes.append("gitleaks not installed: secrets not scanned")
        return res
    code, out = run(
        ["gitleaks", "git", "--pre-commit", "--staged", "--no-banner", "--redact", "--log-level", "warn"],
        cwd=root,
        timeout=60,
    )
    if code == 1:
        res.fail("[gitleaks] secret in the stage:\n" + out)
    return res


def secrets_files(root: Path, files: list[str]) -> Result:
    res = Result()
    if not which("gitleaks"):
        return res
    for f in files:
        if (root / f).is_file():
            code, out = run(
                ["gitleaks", "dir", f, "--no-banner", "--redact", "--log-level", "warn"], cwd=root, timeout=30
            )
            if code == 1:
                res.fail(f"[gitleaks] secret in {f}:\n{out}")
    return res


# ---------------------------------------------------------------- kimün, one file


def km_functions(root: Path, path: str, cfg: dict) -> Result:
    """Tier 0: functions of one file above the cognitive complexity limit."""
    res = Result()
    if not which("km") or not (root / path).is_file():
        return res
    limit = cfg["gate"]["cognitive_max"]
    code, out = run(["km", "cogcom", path, "--format", "json"], cwd=root, timeout=20)
    if code != 0:
        return res
    try:
        entries = json.loads(out)
    except json.JSONDecodeError:
        return res
    for entry in entries:
        for fn in entry.get("functions", []):
            if fn.get("complexity", 0) > limit:
                res.fail(
                    f"{entry['path']}:{fn['start_line']} {fn['name']}: cognitive "
                    f"complexity {fn['complexity']} > {limit}. Extract or flatten it."
                )
    return res


# ---------------------------------------------------------------- kimün, a snapshot


def _materialize(root: Path, files: list[str], source: str, dest: Path) -> list[str]:
    """Write the files as they are in `source` (index | worktree | a git ref) under dest."""
    written = []
    for f in files:
        if source == "worktree":
            src = root / f
            if not src.is_file():
                continue
            data = src.read_bytes()
        else:
            spec = f":{f}" if source == "index" else f"{source}:{f}"
            code, _ = run(["git", "cat-file", "-e", spec], cwd=root)
            if code != 0:
                continue
            data = subprocess.run(["git", "show", spec], cwd=root, capture_output=True, check=False).stdout
        target = dest / f
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        written.append(f)
    cfg_file = root / KIMUN_CONFIG
    if cfg_file.is_file():
        shutil.copy(cfg_file, dest / KIMUN_CONFIG)
    return written


def _file_scores(directory: Path) -> dict[str, float]:
    code, out = run(["km", "score", str(directory), "--format", "json", "--bottom", "100000"], timeout=60)
    if code != 0:
        return {}
    try:
        data = json.loads(out)
    except json.JSONDecodeError:
        return {}
    return {e["path"].removeprefix("./"): e["score"] for e in data.get("needs_attention", [])}


def _functions(directory: Path) -> dict[tuple[str, str], int]:
    code, out = run(["km", "cogcom", str(directory), "--format", "json", "--top", "100000"], timeout=60)
    if code != 0:
        return {}
    try:
        data = json.loads(out)
    except json.JSONDecodeError:
        return {}
    return {
        (e["path"].removeprefix("./"), fn["name"]): fn["complexity"]
        for e in data
        for fn in e.get("functions", [])
    }


def project_score(root: Path) -> float | None:
    """Score of the project at HEAD, cached per commit (it only changes when HEAD does)."""
    head = git("rev-parse", "HEAD", cwd=root)
    cache = state_dir(root) / "project-score.json"
    try:
        cached = json.loads(cache.read_text())
        if cached.get("head") == head:
            return cached.get("score")
    except (OSError, json.JSONDecodeError):
        pass
    code, out = run(["km", "score", "--format", "json", "--bottom", "1"], cwd=root, timeout=120)
    if code != 0:
        return None
    try:
        data = json.loads(out)
    except json.JSONDecodeError:
        return None
    cache.write_text(json.dumps({"head": head, "score": data.get("score"), "grade": data.get("grade")}))
    return data.get("score")


def _measure(root: Path, files: list[str], source: str) -> tuple[dict, dict, dict, dict]:
    """File scores and function complexities of `files` in `source` and at HEAD."""
    with tempfile.TemporaryDirectory(prefix="ariki-") as tmp:
        new_dir, old_dir = Path(tmp, "new"), Path(tmp, "old")
        new_dir.mkdir()
        old_dir.mkdir()
        if not _materialize(root, files, source, new_dir):
            return {}, {}, {}, {}
        if has_head(root):
            _materialize(root, files, "HEAD", old_dir)
        return _file_scores(new_dir), _file_scores(old_dir), _functions(new_dir), _functions(old_dir)


def _judge_files(res: Result, new: dict, old: dict, floor: float, tol: float) -> None:
    for path, score in sorted(new.items()):
        before = old.get(path)
        if before is None:
            if score < floor - tol:
                res.fail(f"{path}: new file scores {score:.1f}, below the project's {floor:.1f}")
        elif score < before - tol and score < floor:
            res.fail(f"{path}: {before:.1f} → {score:.1f}, worse and below the project's {floor:.1f}")
        elif abs(score - before) >= 0.1:
            res.notes.append(f"{path}: {before:.1f} → {score:.1f}")


def _judge_functions(res: Result, new: dict, old: dict, limit: int) -> None:
    for (path, name), cc in sorted(new.items()):
        was = old.get((path, name))
        if cc > limit and (was is None or cc > was):
            what = "new function" if was is None else f"was {was}"
            res.fail(
                f"{path} {name}: cognitive complexity {cc} > {limit} ({what}). "
                "Extract helpers or flatten the nesting."
            )


def km_snapshot_gate(root: Path, files: list[str], source: str, cfg: dict) -> Result:
    """Tier 1: the touched files as `source` has them, against HEAD, file by file.

    A file fails when it got worse and ends below the project score; a new file fails
    when it starts below it. A function fails when it crosses the cognitive limit or
    grows while above it. Untouched files and deletions can never fail this gate.
    """
    res = Result()
    if not which("km"):
        res.notes.append("km not installed: kimün gate skipped (cargo install kimun)")
        return res
    if not files:
        return res
    new_s, old_s, new_f, old_f = _measure(root, files, source)
    floor = (project_score(root) if has_head(root) else None) or 0.0
    _judge_files(res, new_s, old_s, floor, cfg["gate"]["commit_tolerance"])
    _judge_functions(res, new_f, old_f, cfg["gate"]["cognitive_max"])
    return res
