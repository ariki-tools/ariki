"""Agent CLI hook files: merge ariki's entries, keep everything else.

Each installer replaces only entries that already call `ariki hook`, so it is idempotent
and never clobbers what the user or other tools put there.
"""

from __future__ import annotations

import json
import shutil
import time
from pathlib import Path


def _load_json(path: Path) -> dict:
    if path.is_file():
        try:
            return json.loads(path.read_text() or "{}")
        except json.JSONDecodeError:
            backup = path.with_suffix(path.suffix + f".bak-{int(time.time())}")
            shutil.copy(path, backup)
            return {}
    return {}


def _write_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n")


def _is_ours(entry) -> bool:
    return "ariki hook" in json.dumps(entry)


def _merge_groups(existing: list, ours: list) -> list:
    kept = [g for g in existing if not _is_ours(g)]
    return kept + ours


def _cmd(agent: str, event: str, timeout: int, **extra) -> dict:
    return {"type": "command", "command": f"ariki hook {agent} {event}", "timeout": timeout, **extra}


def claude_hooks() -> dict:
    return {
        "SessionStart": [
            {"matcher": "startup|resume|clear|compact", "hooks": [_cmd("claude", "session-start", 10)]}
        ],
        "PreToolUse": [{"matcher": "Bash", "hooks": [_cmd("claude", "pre-tool", 10)]}],
        "PostToolUse": [
            {"matcher": "Edit|Write|MultiEdit|NotebookEdit", "hooks": [_cmd("claude", "post-edit", 60)]}
        ],
        "Stop": [{"hooks": [_cmd("claude", "stop", 180, statusMessage="ariki: gating your changes")]}],
    }


def codex_hooks() -> dict:
    return {
        "SessionStart": [{"matcher": "startup|resume", "hooks": [_cmd("codex", "session-start", 10)]}],
        "PreToolUse": [{"matcher": "^(Bash|exec_command|shell)$", "hooks": [_cmd("codex", "pre-tool", 10)]}],
        "PostToolUse": [{"matcher": "^(apply_patch|Edit|Write)$", "hooks": [_cmd("codex", "post-edit", 60)]}],
        "Stop": [{"hooks": [_cmd("codex", "stop", 180, statusMessage="ariki: gating your changes")]}],
    }


def install_claude(root: Path, log: list[str]) -> None:
    path = root / ".claude" / "settings.json"
    data = _load_json(path)
    hooks = data.setdefault("hooks", {})
    for event, groups in claude_hooks().items():
        hooks[event] = _merge_groups(hooks.get(event, []), groups)
    allow = data.setdefault("permissions", {}).setdefault("allow", [])
    for rule in ("Bash(km:*)", "Bash(ariki:*)"):
        if rule not in allow:
            allow.append(rule)
    _write_json(path, data)
    log.append("claude: hooks in .claude/settings.json (session-start, pre-tool, post-edit, stop)")


def install_codex(root: Path, log: list[str]) -> None:
    path = root / ".codex" / "hooks.json"
    data = _load_json(path)
    hooks = data.setdefault("hooks", {})
    for event, groups in codex_hooks().items():
        hooks[event] = _merge_groups(hooks.get(event, []), groups)
    _write_json(path, data)
    log.append("codex: hooks in .codex/hooks.json (trust them once with /hooks in codex)")


def install_agy(root: Path, log: list[str]) -> None:
    path = root / ".agents" / "hooks.json"
    data = {k: v for k, v in _load_json(path).items() if not k.startswith("ariki-")}
    data["ariki-guard"] = {"PreToolUse": [{"matcher": "run_command", "hooks": [_cmd("agy", "pre-tool", 10)]}]}
    data["ariki-edit"] = {
        "PostToolUse": [
            {
                "matcher": "write_file|edit_file|write_to_file|replace_file_content",
                "hooks": [_cmd("agy", "post-edit", 60)],
            }
        ]
    }
    data["ariki-stop"] = {"Stop": [_cmd("agy", "stop", 180)]}
    _write_json(path, data)
    log.append("agy: hooks in .agents/hooks.json (check with /hooks in agy)")


def install_cursor(root: Path, log: list[str]) -> None:
    path = root / ".cursor" / "hooks.json"
    data = _load_json(path)
    data.setdefault("version", 1)
    hooks = data.setdefault("hooks", {})
    plan = {"beforeShellExecution": "pre-tool", "afterFileEdit": "post-edit", "stop": "stop"}
    for event, ours in plan.items():
        kept = [h for h in hooks.get(event, []) if not _is_ours(h)]
        hooks[event] = kept + [{"command": f"ariki hook cursor {ours}"}]
    _write_json(path, data)
    log.append("cursor: hooks in .cursor/hooks.json (project level; user level is unreliable in the CLI)")


INSTALLERS = {"claude": install_claude, "codex": install_codex, "agy": install_agy, "cursor": install_cursor}
