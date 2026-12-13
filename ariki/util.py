"""Small helpers shared by every module: processes, git, output caps."""

from __future__ import annotations

import os
import shutil
import subprocess
from pathlib import Path

DEFAULT_TIMEOUT = 60


def which(name: str) -> str | None:
    return shutil.which(name)


def run(
    cmd: list[str],
    cwd: str | Path | None = None,
    timeout: int = DEFAULT_TIMEOUT,
    stdin: str | None = None,
    env: dict | None = None,
) -> tuple[int, str]:
    """Run a command and return (exit code, stdout+stderr). Never raises."""
    try:
        proc = subprocess.run(
            cmd,
            cwd=cwd,
            input=stdin,
            capture_output=True,
            text=True,
            timeout=timeout,
            env={**os.environ, **(env or {})},
            check=False,
        )
        return proc.returncode, (proc.stdout + proc.stderr).strip()
    except FileNotFoundError:
        return 127, f"{cmd[0]}: not found"
    except subprocess.TimeoutExpired:
        return 124, f"{cmd[0]}: timed out after {timeout}s"


def git(*args: str, cwd: str | Path | None = None) -> str:
    code, out = run(["git", *args], cwd=cwd)
    return out if code == 0 else ""


def repo_root(cwd: str | Path | None = None) -> Path | None:
    out = git("rev-parse", "--show-toplevel", cwd=cwd)
    return Path(out) if out else None


def git_dir(cwd: str | Path | None = None) -> Path | None:
    out = git("rev-parse", "--absolute-git-dir", cwd=cwd)
    return Path(out) if out else None


def has_head(cwd: str | Path | None = None) -> bool:
    return bool(git("rev-parse", "--verify", "-q", "HEAD", cwd=cwd))


def changed_files(cwd: str | Path | None = None, base: str = "HEAD") -> list[str]:
    """Files changed against base (tracked) plus untracked ones, relative to the root."""
    files: set[str] = set()
    if has_head(cwd):
        files.update(git("diff", "--name-only", base, cwd=cwd).splitlines())
    else:
        files.update(git("diff", "--name-only", "--cached", cwd=cwd).splitlines())
    files.update(git("ls-files", "--others", "--exclude-standard", cwd=cwd).splitlines())
    return sorted(f for f in files if f)


def staged_files(cwd: str | Path | None = None) -> list[str]:
    out = git("diff", "--cached", "--name-only", "--diff-filter=ACMR", cwd=cwd)
    return [f for f in out.splitlines() if f]


def cap(text: str, max_lines: int, max_chars: int = 4000) -> str:
    """Trim tool output before it reaches a model: tokens cost money."""
    lines = text.strip().splitlines()
    clipped = lines[:max_lines]
    out = "\n".join(clipped)[:max_chars]
    hidden = len(lines) - len(clipped)
    if hidden > 0:
        out += f"\n… {hidden} more lines (run the check yourself for the full list)"
    return out


def state_dir(cwd: str | Path | None = None) -> Path:
    """Per-repository state, kept inside .git so it is never committed."""
    gd = git_dir(cwd)
    base = gd / "ariki" if gd else Path(cwd or ".") / ".ariki-state"
    base.mkdir(parents=True, exist_ok=True)
    return base


def data_dir() -> Path:
    root = os.environ.get("ARIKI_DATA_DIR") or os.path.join(
        os.environ.get("XDG_DATA_HOME", os.path.expanduser("~/.local/share")), "ariki"
    )
    path = Path(root)
    path.mkdir(parents=True, exist_ok=True)
    return path


def parse_kv(line: str) -> dict[str, str]:
    """Parse km's `--format short` lines: `word key:value key:value`."""
    out: dict[str, str] = {}
    for tok in line.split():
        if ":" in tok:
            k, _, v = tok.partition(":")
            out[k] = v
    return out
