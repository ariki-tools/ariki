"""How each agent CLI talks to its hooks: what arrives on stdin, what must be answered.

Claude Code and Codex share one dialect; Antigravity (agy) and Cursor have their own.
Supporting a new CLI means a parser and the answers here, and an installer in wiring.py.
"""

from __future__ import annotations

import re
from dataclasses import dataclass, field

from . import guard

AGENTS = ("claude", "codex", "agy", "cursor")
EVENTS = ("session-start", "pre-tool", "post-edit", "stop")
SHELL_TOOLS = {"Bash", "Shell", "shell", "run_command", "run_terminal_cmd", "exec_command"}


@dataclass
class Event:
    agent: str
    kind: str
    cwd: str = ""
    session: str = ""
    tool: str = ""
    command: str = ""
    files: list[str] = field(default_factory=list)
    continuation: bool = False


# ---------------------------------------------------------------- parsing


def _first_str(d: dict, keys: tuple[str, ...]) -> str:
    for k in keys:
        v = d.get(k)
        if isinstance(v, str) and v:
            return v
    return ""


_PATCH_FILE = re.compile(r"^\*\*\* (?:Add|Update|Delete) File: (.+)$|^\*\*\* Move to: (.+)$", re.MULTILINE)


def patch_files(patch: str) -> list[str]:
    """Files named by a Codex apply_patch envelope."""
    return [a or b for a, b in _PATCH_FILE.findall(patch or "")]


def _tool_targets(ev: Event, tool_input: dict, command_keys: tuple, path_keys: tuple) -> None:
    """Fill the command (shell tools) or the files (edit tools) of an event."""
    if not isinstance(tool_input, dict):
        return
    if ev.tool in SHELL_TOOLS:
        ev.command = _first_str(tool_input, command_keys)
    elif ev.tool == "apply_patch":
        ev.files = patch_files(_first_str(tool_input, ("command", "input", "patch")))
    else:
        path = _first_str(tool_input, path_keys)
        ev.files = [path] if path else []


def _parse_claude_like(ev: Event, data: dict) -> None:
    ev.cwd, ev.session = data.get("cwd", ""), data.get("session_id", "")
    ev.tool = data.get("tool_name", "")
    _tool_targets(
        ev, data.get("tool_input") or {}, ("command", "cmd"), ("file_path", "notebook_path", "path")
    )
    ev.continuation = bool(data.get("stop_hook_active"))


def _parse_agy(ev: Event, data: dict) -> None:
    ws = data.get("workspacePaths") or [""]
    ev.cwd, ev.session = data.get("cwd") or ws[0], data.get("conversationId", "")
    call = data.get("toolCall") or {}
    ev.tool = call.get("name", "")
    _tool_targets(
        ev,
        call.get("args") or {},
        ("CommandLine", "command", "commandLine", "cmd"),
        ("TargetFile", "AbsolutePath", "file_path", "filePath", "path"),
    )
    ev.continuation = bool(data.get("continuationActive"))


def _parse_cursor(ev: Event, data: dict) -> None:
    roots = data.get("workspace_roots") or [""]
    ev.cwd, ev.session = data.get("cwd") or roots[0], data.get("conversation_id", "")
    ev.command = data.get("command", "")
    ev.tool = "shell" if ev.command else ("edit" if data.get("file_path") else "")
    ev.files = [data["file_path"]] if data.get("file_path") else []
    ev.continuation = int(data.get("loop_count") or 0) > 0


PARSERS = {
    "claude": _parse_claude_like,
    "codex": _parse_claude_like,
    "agy": _parse_agy,
    "cursor": _parse_cursor,
}


def parse(agent: str, kind: str, data: dict) -> Event:
    ev = Event(agent, kind)
    PARSERS[agent](ev, data)
    return ev


# ---------------------------------------------------------------- answering


def answer_pre_tool(agent: str, v: guard.Verdict) -> dict | None:
    if v.decision == "allow":
        return {"decision": "allow"} if agent == "agy" else None
    reason = f"ariki [{v.rule}]: {v.reason}"
    if agent == "claude" or agent == "codex":
        decision = v.decision
        if agent == "codex" and decision == "ask":  # Codex hooks cannot ask
            decision, reason = "deny", reason + " Ask the user to run it if it is really needed."
        return {
            "hookSpecificOutput": {
                "hookEventName": "PreToolUse",
                "permissionDecision": decision,
                "permissionDecisionReason": reason,
            }
        }
    if agent == "agy":
        return {"decision": v.decision, "reason": reason}
    if agent == "cursor":
        return {"permission": v.decision, "user_message": reason, "agent_message": reason}
    return None


def answer_feedback(agent: str, kind: str, text: str) -> dict | None:
    """Feed findings back to the model, in each CLI's own way."""
    if not text:
        return None
    if kind == "post-edit":
        if agent == "claude":
            return {"decision": "block", "reason": text}
        if agent == "codex":
            return {"hookSpecificOutput": {"hookEventName": "PostToolUse", "additionalContext": text}}
        return None  # agy and cursor have no channel here; the stop gate repeats it
    if kind == "stop":
        if agent in ("claude", "codex"):
            return {"decision": "block", "reason": text}
        if agent == "agy":
            return {"decision": "continue", "reason": text}
        if agent == "cursor":
            return {"followup_message": text}
    if kind == "session-start" and agent in ("claude", "codex"):
        return {"hookSpecificOutput": {"hookEventName": "SessionStart", "additionalContext": text}}
    return None
