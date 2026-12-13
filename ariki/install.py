"""`ariki init`: wire a repository. Idempotent, and it never clobbers what is there.

- git: named hooks (git >= 2.54) in a versioned .ariki/hooks.gitconfig, included from
  .git/config, so they run next to lefthook, husky, just or anything else.
- agents: merges ariki's entries into each CLI's project hook file, replacing only
  entries that already call `ariki hook`.
- context: AGENTS.md as the single source, CLAUDE.md importing it.
"""

from __future__ import annotations

import json
import re
import shutil
import time
from pathlib import Path

from .util import git, run, which
from .wiring import INSTALLERS, _load_json, _write_json

TEMPLATES = Path(__file__).parent / "templates"

HOOK_EVENTS = {"pre-commit": "ariki-stage", "commit-msg": "ariki-commit-msg", "pre-push": "ariki-push"}

GIT_HOOK_SCRIPT = """#!/bin/sh
# Managed by `ariki init`. Called by the named git hooks in .ariki/hooks.gitconfig.
event="$1"; shift
if ! command -v ariki >/dev/null 2>&1; then
  echo "ariki not installed: skipping $event (CI still checks)." >&2
  exit 0
fi
exec ariki git "$event" "$@"
"""


def _git_version() -> tuple[int, int]:
    m = re.search(r"(\d+)\.(\d+)", git("--version"))
    return (int(m.group(1)), int(m.group(2))) if m else (0, 0)


# ---------------------------------------------------------------- git


def install_git_hooks(root: Path, log: list[str]) -> None:
    cfg_file = root / ".ariki" / "hooks.gitconfig"
    cfg_file.parent.mkdir(exist_ok=True)
    body = [
        "# Managed by `ariki init`. Named git hooks (git >= 2.54): they run alongside",
        "# any other hook manager. Enable with: git config include.path ../.ariki/hooks.gitconfig",
    ]
    for event, name in HOOK_EVENTS.items():
        body += [f'[hook "{name}"]', f"\tevent = {event}", f"\tcommand = sh .ariki/git-hook {event}"]
    cfg_file.write_text("\n".join(body) + "\n")
    script = cfg_file.parent / "git-hook"
    script.write_text(GIT_HOOK_SCRIPT)
    script.chmod(0o755)
    log.append(f"wrote {cfg_file.relative_to(root)}")
    if _git_version() >= (2, 54):
        include = "../.ariki/hooks.gitconfig"
        if include not in git("config", "--local", "--get-all", "include.path", cwd=root).splitlines():
            git("config", "--local", "--add", "include.path", include, cwd=root)
            log.append("git: included .ariki/hooks.gitconfig (named hooks)")
        else:
            log.append("git: named hooks already included")
        return
    # Older git: classic hook files, only where nothing else lives.
    hooks_path = git("config", "core.hooksPath", cwd=root)
    hooks_dir = (root / hooks_path) if hooks_path else Path(git("rev-parse", "--git-path", "hooks", cwd=root))
    if not hooks_dir.is_absolute():
        hooks_dir = root / hooks_dir
    hooks_dir.mkdir(parents=True, exist_ok=True)
    for event in HOOK_EVENTS:
        target = hooks_dir / event
        if target.exists() and "ariki" not in target.read_text(errors="ignore"):
            log.append(f'git {_git_version()}: {target} exists; add this line to it: ariki git {event} "$@"')
            continue
        target.write_text(
            f"#!/bin/sh\n# managed by ariki\ncommand -v ariki >/dev/null 2>&1 || exit 0\n"
            f'exec ariki git {event} "$@"\n'
        )
        target.chmod(0o755)
        log.append(f"git: wrote {target}")


# ---------------------------------------------------------------- context and config

TEST_COMMANDS = [  # (marker file, command), first match wins
    ("Cargo.toml", "cargo test --quiet"),
    ("go.mod", "go test ./..."),
    ("pyproject.toml", "python -m pytest -q"),
    ("pytest.ini", "python -m pytest -q"),
    ("mix.exs", "mix test"),
    ("pubspec.yaml", "dart test"),
    ("Gemfile", "bundle exec rake test"),
    ("justfile", "just test"),
    ("Justfile", "just test"),
]


def _node_test(root: Path) -> str:
    pkg = root / "package.json"
    try:
        scripts = json.loads(pkg.read_text()).get("scripts", {})
    except (OSError, json.JSONDecodeError):
        return ""
    if "test" not in scripts:
        return ""
    bun = (root / "bun.lock").exists() or (root / "bun.lockb").exists()
    return "bun run test" if bun else "npm test --silent"


def detect_test_command(root: Path) -> str:
    node = _node_test(root)
    if node:
        return node
    return next((cmd for marker, cmd in TEST_COMMANDS if (root / marker).is_file()), "")


def install_context(root: Path, log: list[str]) -> None:
    agents_md, claude_md = root / "AGENTS.md", root / "CLAUDE.md"
    if not agents_md.exists() and not claude_md.exists():
        agents_md.write_text((TEMPLATES / "AGENTS.md").read_text())
        log.append("wrote AGENTS.md (fill in the blanks; keep it under ~200 lines)")
    if agents_md.exists() and not claude_md.exists():
        claude_md.write_text("@AGENTS.md\n")
        log.append("wrote CLAUDE.md → @AGENTS.md (one source of truth)")
    elif claude_md.exists() and not agents_md.exists():
        log.append(
            "CLAUDE.md exists without AGENTS.md: consider moving it to AGENTS.md and "
            "leaving `@AGENTS.md` in CLAUDE.md, so every agent reads the same rules"
        )


def install_config(root: Path, log: list[str]) -> None:
    target = root / ".ariki.toml"
    if not target.exists():
        text = (TEMPLATES / "ariki.toml").read_text()
        test = detect_test_command(root)
        text = text.replace('test = ""', f'test = "{test}"')
        target.write_text(text)
        log.append(f"wrote .ariki.toml (test command: {test or 'none detected'})")
    if which("km") and not (root / ".kimun.toml").exists():
        code, _ = run(["km", "init", "--yes"], cwd=root, timeout=120)
        log.append(
            "wrote .kimun.toml (km init, calibrated to this code)"
            if code == 0
            else "km init failed; run it yourself"
        )


def install_ci(root: Path, log: list[str]) -> None:
    target = root / ".github" / "workflows" / "ariki.yml"
    if target.exists():
        log.append("ci: .github/workflows/ariki.yml exists, left alone")
        return
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text((TEMPLATES / "ci.yml").read_text())
    log.append("ci: wrote .github/workflows/ariki.yml (full kimün on every pull request)")


def init(root: Path, agents: list[str], ci: bool) -> list[str]:
    log: list[str] = []
    install_config(root, log)
    install_git_hooks(root, log)
    for agent in agents:
        INSTALLERS[agent](root, log)
    install_context(root, log)
    if ci:
        install_ci(root, log)
    return log


# ---------------------------------------------------------------- status line and doctor


def install_statusline(settings: Path) -> str:
    data = _load_json(settings)
    if settings.exists():
        shutil.copy(settings, settings.with_suffix(f".json.bak-{int(time.time())}"))
    previous = data.get("statusLine")
    data["statusLine"] = {"type": "command", "command": "ariki statusline", "padding": 0}
    _write_json(settings, data)
    return f"status line set in {settings}" + (f" (was: {previous.get('command')})" if previous else "")


TOOLS = [
    ("km", ["km", "--version"], "required · cargo install kimun | brew install lnds/kimun/kimun"),
    ("git", ["git", "--version"], "required · named hooks need 2.54+"),
    ("claude", ["claude", "--version"], "agent"),
    ("codex", ["codex", "--version"], "agent · npm i -g @openai/codex"),
    ("agy", ["agy", "--version"], "agent"),
    ("cursor-agent", ["cursor-agent", "--version"], "agent · hooks need a 2026 build"),
    ("lonko", ["lonko", "--version"], "TUI to watch Claude Code sessions · github.com/lnds/lonko"),
    ("gitleaks", ["gitleaks", "version"], "secrets in the stage"),
    ("shellcheck", ["shellcheck", "--version"], "shell"),
    ("ruff", ["ruff", "--version"], "python"),
    ("biome", ["biome", "--version"], "js/ts/json/css"),
    ("rubocop", ["rubocop", "--version"], "ruby"),
    ("actionlint", ["actionlint", "--version"], "github workflows"),
    ("hadolint", ["hadolint", "--version"], "dockerfiles"),
    ("semgrep", ["semgrep", "--version"], "optional deep SAST in CI"),
]


def doctor(root: Path | None) -> str:
    out = ["tools"]
    for name, cmd, note in TOOLS:
        if which(cmd[0]):
            _, ver = run(cmd, timeout=10)
            first = ver.splitlines()[0][:40] if ver else "?"
            out.append(f"  ✓ {name:13} {first:42} {note}")
        else:
            out.append(f"  ✗ {name:13} {'missing':42} {note}")
    if root:
        out.append(f"\nrepository {root}")
        inc = "../.ariki/hooks.gitconfig" in git("config", "--get-all", "include.path", cwd=root)
        checks = [
            ("named git hooks included", inc),
            (".ariki.toml", (root / ".ariki.toml").exists()),
            (".kimun.toml", (root / ".kimun.toml").exists()),
            ("AGENTS.md", (root / "AGENTS.md").exists()),
            ("claude hooks", "ariki hook" in _text(root / ".claude/settings.json")),
            ("codex hooks", "ariki hook" in _text(root / ".codex/hooks.json")),
            ("agy hooks", "ariki hook" in _text(root / ".agents/hooks.json")),
            ("cursor hooks", "ariki hook" in _text(root / ".cursor/hooks.json")),
        ]
        out += [f"  {'✓' if ok else '·'} {name}" for name, ok in checks]
        if inc:
            listed = git("hook", "list", "pre-commit", cwd=root)
            if listed:
                out.append("  pre-commit runs: " + ", ".join(listed.split()))
    return "\n".join(out)


def _text(path: Path) -> str:
    try:
        return path.read_text()
    except OSError:
        return ""
