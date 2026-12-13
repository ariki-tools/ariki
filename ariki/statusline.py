"""Claude Code status line: what the session costs and whether the code is ready to ship.

Line 1, the session: model · context used · cost · prompt cache hit · rate limits
Line 2, the code:    branch and changes · kimün grade · last result of each gate

It must answer in milliseconds, so it only reads caches; a stale kimün score is
refreshed in the background and shows up on the next render.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import time
from pathlib import Path

from . import telemetry
from .util import data_dir, git, repo_root, state_dir

RESET, DIM, RED, YELLOW, GREEN, CYAN = "\033[0m", "\033[2m", "\033[31m", "\033[33m", "\033[32m", "\033[36m"


def _color(value: float | None, warn: float, bad: float, text: str) -> str:
    if value is None:
        return text
    col = RED if value >= bad else YELLOW if value >= warn else GREEN
    return f"{col}{text}{RESET}"


def _session_line(d: dict) -> str:
    parts = [f"{CYAN}{(d.get('model') or {}).get('display_name', '?')}{RESET}"]
    effort = (d.get("effort") or {}).get("level")
    if effort:
        parts[0] += f"{DIM}/{effort}{RESET}"
    ctx = (d.get("context_window") or {}).get("used_percentage")
    if ctx is not None:
        parts.append(_color(ctx, 60, 80, f"ctx {ctx:.0f}%"))
    cost = (d.get("cost") or {}).get("total_cost_usd")
    if cost is not None:
        parts.append(f"${cost:.2f}")
    cache = (d.get("prompt_cache") or {}).get("hit_ratio")
    if cache is not None:
        pct = cache * 100 if cache <= 1 else cache
        parts.append(_color(100 - pct, 30, 60, f"cache {pct:.0f}%"))
    limits = d.get("rate_limits") or {}
    for key, label in (("five_hour", "5h"), ("seven_day", "7d")):
        used = (limits.get(key) or {}).get("used_percentage")
        if used is not None:
            parts.append(_color(used, 70, 90, f"{label} {used:.0f}%"))
    return f" {DIM}·{RESET} ".join(parts)


def _gate_badge(name: str, g: dict | None) -> str:
    if not g:
        return f"{DIM}{name} –{RESET}"
    if g.get("ok"):
        return f"{GREEN}{name} ✓{RESET}"
    return f"{RED}{name} ✗{g.get('problems', '')}{RESET}"


def _refresh_in_background(root: Path) -> None:
    lock = state_dir(root) / "refresh.lock"
    try:
        if lock.exists() and time.time() - lock.stat().st_mtime < 120:
            return
        lock.touch()
        subprocess.Popen(
            [sys.executable, "-m", "ariki", "refresh", str(root)],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
            start_new_session=True,
            env={**os.environ, "PYTHONPATH": str(Path(__file__).resolve().parent.parent)},
        )
    except OSError:
        pass


def _code_line(root: Path) -> str:
    branch = git("rev-parse", "--abbrev-ref", "HEAD", cwd=root) or "∅"
    dirty = len(git("status", "--porcelain", cwd=root).splitlines())
    parts = [f"⎇ {branch}" + (f" {YELLOW}±{dirty}{RESET}" if dirty else "")]
    sd = state_dir(root)
    head = git("rev-parse", "HEAD", cwd=root)
    try:
        cached = json.loads((sd / "project-score.json").read_text())
    except (OSError, json.JSONDecodeError):
        cached = {}
    if cached.get("score") is not None:
        stale = cached.get("head") != head
        txt = f"km {cached['grade']} {cached['score']:.1f}" + ("…" if stale else "")
        parts.append(_color(100 - cached["score"], 13, 27, txt))
        if stale:
            _refresh_in_background(root)
    elif head:
        parts.append(f"{DIM}km …{RESET}")
        _refresh_in_background(root)
    try:
        status = json.loads((sd / "status.json").read_text())
    except (OSError, json.JSONDecodeError):
        status = {}
    parts += [_gate_badge(n, status.get(n)) for n in ("change", "stage", "push")]
    return f" {DIM}·{RESET} ".join(parts)


def _throttled_snapshot(d: dict, root: Path | None) -> None:
    sid = d.get("session_id")
    if not sid:
        return
    mark = data_dir() / "statusline.last"
    try:
        if mark.exists() and time.time() - mark.stat().st_mtime < 30:
            return
        mark.touch()
    except OSError:
        return
    telemetry.snapshot_session(d, "claude", str(root or ""))


def main() -> int:
    try:
        d = json.loads(sys.stdin.read() or "{}")
    except json.JSONDecodeError:
        d = {}
    cwd = (d.get("workspace") or {}).get("current_dir") or d.get("cwd") or os.getcwd()
    root = repo_root(cwd)
    lines = [_session_line(d)]
    if root:
        lines.append(_code_line(root))
    print("\n".join(lines))
    _throttled_snapshot(d, root)
    return 0
