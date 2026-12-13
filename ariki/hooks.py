"""One dispatcher for every agent CLI: `ariki hook <agent> <event>`.

The adapter turns each CLI's JSON into an Event, the policy below decides, and the
adapter writes the answer that CLI understands. Policy lives in one place.

Events: session-start, pre-tool (a shell command), post-edit (a file was written), stop.
"""

from __future__ import annotations

import json
import sys
import time
from pathlib import Path

from . import checks, config, gates, guard, telemetry
from .adapters import AGENTS, EVENTS, Event, answer_feedback, answer_pre_tool, parse  # noqa: F401
from .util import cap, repo_root, state_dir

# ---------------------------------------------------------------- policy


def _rel(root: Path, path: str) -> str:
    p = Path(path)
    try:
        return str(p.resolve().relative_to(root.resolve())) if p.is_absolute() else path
    except ValueError:
        return ""


def _session_context(root: Path, cfg: dict) -> str:
    grade = ""
    try:
        cached = json.loads((state_dir(root) / "project-score.json").read_text())
        if cached.get("score") is not None:
            grade = f" Project health (kimün) at HEAD: {cached['grade']} ({cached['score']:.1f})."
    except (OSError, json.JSONDecodeError, KeyError):
        pass
    return (
        "ariki quality gates are on."
        + grade
        + f" Each edit is checked (linters, cognitive complexity ≤ {cfg['gate']['cognitive_max']});"
        " when you finish, your changes are gated against HEAD; commits gate only the stage;"
        " pushes run full kimün. Never bypass hooks (--no-verify). Prefer `km <cmd> --format short`."
    )


def _stop_budget_ok(root: Path, session: str, limit: int = 3) -> bool:
    """Never trap an agent: after `limit` blocked stops in a row, let it stop."""
    path = state_dir(root) / "stop-attempts.json"
    try:
        data = json.loads(path.read_text())
    except (OSError, json.JSONDecodeError):
        data = {}
    n = data.get(session, 0) + 1
    data[session] = n
    path.write_text(json.dumps(data))
    return n <= limit


def _reset_stop_budget(root: Path, session: str) -> None:
    path = state_dir(root) / "stop-attempts.json"
    try:
        data = json.loads(path.read_text())
        data.pop(session, None)
        path.write_text(json.dumps(data))
    except (OSError, json.JSONDecodeError):
        pass


Decision = tuple[dict | None, str, str]  # (answer for the CLI, decision, rule or detail)


def _on_pre_tool(ev: Event, root: Path | None, cfg: dict) -> Decision:
    v = guard.check_command(ev.command, cfg) if ev.command else guard.ALLOW
    return answer_pre_tool(ev.agent, v), v.decision, v.rule


def _on_session_start(ev: Event, root: Path, cfg: dict) -> Decision:
    if not cfg["hooks"]["session_context"]:
        return None, "skip", ""
    return answer_feedback(ev.agent, ev.kind, _session_context(root, cfg)), "context", ""


def _on_post_edit(ev: Event, root: Path, cfg: dict) -> Decision:
    if not cfg["hooks"]["post_edit"]:
        return None, "skip", ""
    files = [f for f in (_rel(root, p) for p in ev.files) if f]
    res = checks.Result()
    if cfg["checks"]["linters"]:
        res.extend(checks.lint(root, files))
    for f in files:
        res.extend(checks.km_functions(root, f, cfg))
    if res.ok:
        return None, "ok", ",".join(files)
    text = cap(
        "ariki found problems in what you just wrote; fix them now:\n" + "\n".join(res.problems),
        cfg["hooks"]["max_feedback_lines"],
    )
    return answer_feedback(ev.agent, ev.kind, text), "fail", "edit." + (files[0] if files else "")


def _on_stop(ev: Event, root: Path, cfg: dict) -> Decision:
    if not cfg["hooks"]["stop_gate"]:
        return None, "skip", ""
    res = gates.working_changes(root, cfg)
    if res.ok:
        _reset_stop_budget(root, ev.session)
        return None, "ok", ""
    if not _stop_budget_ok(root, ev.session):
        return None, "gave-up", "stop.budget"
    text = cap(
        "ariki gate: your changes are not ready to commit. Fix these, then finish:\n"
        + "\n".join(res.problems),
        cfg["hooks"]["max_feedback_lines"],
    )
    return answer_feedback(ev.agent, ev.kind, text), "block", "stop.gate"


HANDLERS = {"session-start": _on_session_start, "post-edit": _on_post_edit, "stop": _on_stop}


def decide(ev: Event, root: Path | None, cfg: dict) -> Decision:
    if ev.kind == "pre-tool":
        return _on_pre_tool(ev, root, cfg)
    if root is None:
        return None, "skip", "not a git repository"
    handler = HANDLERS.get(ev.kind)
    return handler(ev, root, cfg) if handler else (None, "skip", f"unknown event {ev.kind}")


def main(agent: str, kind: str) -> int:
    started = time.time()
    raw = sys.stdin.read()
    try:
        data = json.loads(raw) if raw.strip() else {}
    except json.JSONDecodeError:
        data = {}
    ev = parse(agent, kind, data)
    root = repo_root(ev.cwd or None)
    cfg = config.load(root)
    try:
        out, decision, rule = decide(ev, root, cfg)
    except Exception as err:  # noqa: BLE001 — a broken hook must not break the agent: fail open, loudly
        print(f"ariki hook error ({agent} {kind}): {err}", file=sys.stderr)
        out, decision, rule = None, "error", type(err).__name__
    if out is not None:
        print(json.dumps(out))
    telemetry.record(
        agent,
        kind,
        repo=str(root or ""),
        session=ev.session,
        tool=ev.tool,
        decision=decision,
        rule=rule,
        duration_ms=int((time.time() - started) * 1000),
        detail=ev.command[:300] if decision in ("deny", "ask") else "",
        enabled=cfg["telemetry"]["enabled"],
    )
    return 0
