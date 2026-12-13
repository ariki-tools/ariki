"""The gates: what must hold before an agent stops, before a commit, before a push."""

from __future__ import annotations

import json
import re
import time
from pathlib import Path

from . import checks
from .checks import Result
from .util import changed_files, git, has_head, run, staged_files, state_dir, which

ZERO = "0" * 40


def _save_status(root: Path, name: str, res: Result, seconds: float) -> None:
    """Last result of each gate, read by the status line."""
    path = state_dir(root) / "status.json"
    try:
        data = json.loads(path.read_text())
    except (OSError, json.JSONDecodeError):
        data = {}
    data[name] = {
        "ok": res.ok,
        "problems": len(res.problems),
        "at": time.time(),
        "seconds": round(seconds, 2),
    }
    path.write_text(json.dumps(data))


def _finish(root: Path, name: str, res: Result, started: float) -> Result:
    _save_status(root, name, res, time.time() - started)
    return res


# ---------------------------------------------------------------- tier 1


def working_changes(root: Path, cfg: dict) -> Result:
    """What the agent changed and has not committed: run when it says it is done."""
    started = time.time()
    files = changed_files(root)
    res = Result()
    if not files:
        return res
    if cfg["checks"]["linters"]:
        res.extend(checks.lint(root, files))
    if cfg["checks"]["secrets"]:
        res.extend(checks.secrets_files(root, files))
    res.extend(checks.km_snapshot_gate(root, files, "worktree", cfg))
    return _finish(root, "change", res, started)


def pre_commit(root: Path, cfg: dict) -> Result:
    """Only the stage: exactly what this commit will contain."""
    started = time.time()
    files = staged_files(root)
    res = Result()
    if not files:
        return res
    partial = set(git("diff", "--name-only", cwd=root).splitlines()) & set(files)
    if partial:
        res.notes.append("partly staged (linters read the working copy): " + ", ".join(sorted(partial)))
    if cfg["checks"]["secrets"]:
        res.extend(checks.secrets_staged(root))
    if cfg["checks"]["linters"]:
        res.extend(checks.lint(root, files))
    res.extend(checks.km_snapshot_gate(root, files, "index", cfg))
    return _finish(root, "stage", res, started)


def commit_msg(root: Path, msg_file: str, cfg: dict) -> Result:
    res = Result()
    if not cfg["commit"]["conventional"]:
        return res
    first = ""
    for line in Path(msg_file).read_text().splitlines():
        if line.strip() and not line.startswith("#"):
            first = line.strip()
            break
    if re.match(r"^(Merge|Revert|fixup!|squash!|amend!)", first):
        return res
    types = "|".join(cfg["commit"]["types"])
    if not re.match(rf"^({types})(\([\w./-]+\))?!?: \S", first):
        res.fail(
            f"commit message must follow Conventional Commits: `type(scope): summary` "
            f"with type in {types}. Got: {first!r}"
        )
    elif len(first) > 100:
        res.fail(f"first line is {len(first)} chars; keep it under 100")
    return res


# ---------------------------------------------------------------- tier 2

DEFAULT_BRANCHES = ("origin/HEAD", "origin/main", "origin/master", "main", "master")


def _merge_base(root: Path, rev: str, refs: tuple[str, ...]) -> str:
    for ref in refs:
        base = git("merge-base", rev, ref, cwd=root)
        if base:
            return base
    return ""


def _base_from_push(root: Path, line: str) -> str:
    """One line of pre-push stdin: `<local ref> <local sha> <remote ref> <remote sha>`."""
    parts = line.split()
    if len(parts) != 4 or parts[1] == ZERO:
        return ""
    local_sha, remote_sha = parts[1], parts[3]
    if remote_sha != ZERO and run(["git", "cat-file", "-e", remote_sha], cwd=root)[0] == 0:
        return remote_sha
    return _merge_base(root, local_sha, DEFAULT_BRANCHES)


def push_base(root: Path, stdin_lines: list[str]) -> str:
    """Where the commits being pushed start: the remote tip, or the default branch."""
    for line in stdin_lines:
        base = _base_from_push(root, line)
        if base:
            return base
    base = _merge_base(root, "HEAD", ("@{upstream}", *DEFAULT_BRANCHES[:3]))
    if base:
        return base
    return "HEAD~1" if git("rev-parse", "-q", "--verify", "HEAD~1", cwd=root) else "HEAD"


def _km(res: Result, root: Path, label: str, argv: list[str], timeout: int = 300) -> str:
    """Run one km gate; return its last line when it passed, record the failure otherwise."""
    code, out = run(["km", *argv], cwd=root, timeout=timeout)
    if code != 0:
        res.fail(
            f"[km {label}] "
            + (out.splitlines()[-1] if out else f"exit {code}")
            + f"\n  reproduce: km {' '.join(argv)}"
        )
        return ""
    return out.splitlines()[-1] if out else ""


def _kimun_full(res: Result, root: Path, base: str, g: dict) -> None:
    short = ["--format", "short"]
    score = _km(
        res,
        root,
        "score",
        [
            "score",
            "--trend",
            base,
            "--fail-if-worse",
            "--gate-tolerance",
            str(g["push_tolerance"]),
            "--fail-below",
            g["fail_below"],
            *short,
        ],
    )
    if score:
        res.notes.append(score)
    _km(res, root, "dups", ["dups", "--max-dup-ratio", str(g["max_dup_ratio"]), *short])
    optional = [
        (
            g["infra_fail_on"],
            "infra",
            ["infra", "smells", "--since-ref", base, "--fail-on", ",".join(g["infra_fail_on"])],
        ),
        (g["dead_doc_refs"], "docs refs", ["docs", "refs", "--since-ref", base, "--fail-on-dead"]),
        (
            g["context_max_tokens"],
            "docs context",
            ["docs", "context", "--max-tokens", str(g["context_max_tokens"])],
        ),
    ]
    for enabled, label, argv in optional:
        if enabled:
            _km(res, root, label, [*argv, *short])
    code, impact = run(["km", "impact", "--since-ref", base, *short], cwd=root)
    if code == 0 and impact:
        res.notes.append(impact.splitlines()[-1])


def _project_commands(res: Result, root: Path, cfg: dict) -> None:
    for key in ("lint", "test"):
        cmd = cfg["checks"].get(key)
        if not cmd:
            continue
        code, out = run(["sh", "-c", cmd], cwd=root, timeout=1800)
        if code != 0:
            res.fail(f"[{key}] `{cmd}` failed:\n" + "\n".join(out.splitlines()[-25:]))


def pre_push(
    root: Path, cfg: dict, stdin_lines: list[str] | None = None, base: str | None = None
) -> tuple[Result, str]:
    """Full kimün against the base of the push, plus the project's own lint and tests."""
    started = time.time()
    res = Result()
    base = base or push_base(root, stdin_lines or [])
    if git("status", "--porcelain", "--untracked-files=no", cwd=root):
        res.notes.append("working tree has uncommitted changes: km measures the working tree")
    if not which("km"):
        res.notes.append("km not installed: kimün gate skipped")
    elif has_head(root):
        _kimun_full(res, root, base, cfg["gate"])
    _project_commands(res, root, cfg)
    return _finish(root, "push", res, started), base


def render(name: str, res: Result, max_lines: int = 40) -> str:
    head = f"ariki {name}: {'ok' if res.ok else 'FAILED'}"
    lines = [head]
    lines += [f"  ✗ {p}" for p in res.problems]
    lines += [f"  · {n}" for n in res.notes]
    text = "\n".join(lines)
    all_lines = text.splitlines()
    if len(all_lines) > max_lines:
        text = "\n".join(all_lines[:max_lines]) + f"\n  … {len(all_lines) - max_lines} more lines"
    return text
