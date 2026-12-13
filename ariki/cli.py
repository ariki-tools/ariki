"""ariki — quality gates and observability for coding agents, on top of kimün."""

from __future__ import annotations

import argparse
import sys
from pathlib import Path

from . import __version__, config, gates, guard, hooks, install, review, statusline, telemetry
from .checks import project_score
from .util import repo_root, which

OTEL = """# Send agent telemetry to any OTLP collector (Grafana/Langfuse/Honeycomb/a local one).
# Claude Code: put these in your shell profile or ~/.claude/settings.json "env".
export CLAUDE_CODE_ENABLE_TELEMETRY=1
export OTEL_METRICS_EXPORTER=otlp OTEL_LOGS_EXPORTER=otlp
export OTEL_EXPORTER_OTLP_PROTOCOL=grpc OTEL_EXPORTER_OTLP_ENDPOINT=http://localhost:4317
# Prompts and tool contents stay out unless you opt in (OTEL_LOG_USER_PROMPTS=1, OTEL_LOG_TOOL_DETAILS=1).

# Codex: ~/.codex/config.toml (project config cannot set [otel])
# [otel]
# environment = "dev"
# exporter = { otlp-grpc = { endpoint = "http://localhost:4317" } }
# log_user_prompt = false
"""


def _root_or_die() -> Path:
    root = repo_root()
    if not root:
        sys.exit("ariki: not inside a git repository")
    return root


def cmd_init(args) -> int:
    root = _root_or_die()
    agents = (
        args.agents.split(",")
        if args.agents
        else [a for a in hooks.AGENTS if which(review.BINARIES[a])] or ["claude"]
    )
    for line in install.init(root, agents, args.ci):
        print(f"  {line}")
    print("\nnext: ariki doctor · commit .ariki/ .ariki.toml and the agent hook files")
    return 0


def _git_pre_commit(root: Path, cfg: dict, args) -> tuple[gates.Result, str]:
    return gates.pre_commit(root, cfg), "stage"


def _git_commit_msg(root: Path, cfg: dict, args) -> tuple[gates.Result, str]:
    msg_file = args.rest[0] if args.rest else ".git/COMMIT_EDITMSG"
    return gates.commit_msg(root, msg_file, cfg), "commit-msg"


def _git_pre_push(root: Path, cfg: dict, args) -> tuple[gates.Result, str]:
    lines = [] if sys.stdin.isatty() else sys.stdin.read().splitlines()
    res, base = gates.pre_push(root, cfg, lines)
    mode = cfg["review"]["mode"]
    if res.ok and mode != "never":
        ok, report = review.run_review(root, base, cfg, tier="fast" if mode == "always" else None)
        print(report, file=sys.stderr)
        if not ok:
            res.fail(f"agentic review found {cfg['review']['block_on']} issues (see above)")
    return res, f"push (base {base[:10]})"


GIT_GATES = {"pre-commit": _git_pre_commit, "commit-msg": _git_commit_msg, "pre-push": _git_pre_push}


def cmd_git(args) -> int:
    root = _root_or_die()
    cfg = config.load(root)
    if cfg.get("_error"):
        print(f"ariki: {cfg['_error']}", file=sys.stderr)
        return 1
    gate = GIT_GATES.get(args.event)
    if not gate:
        print(f"ariki: no gate for {args.event}", file=sys.stderr)
        return 0
    res, name = gate(root, cfg, args)
    if res.problems or res.notes:
        print(gates.render(name, res), file=sys.stderr)
    telemetry.record(
        "git",
        args.event,
        repo=str(root),
        decision="ok" if res.ok else "fail",
        rule=f"git.{args.event}",
        detail="\n".join(res.problems)[:2000],
        enabled=cfg["telemetry"]["enabled"],
    )
    return 0 if res.ok else 1


def cmd_check(args) -> int:
    root = _root_or_die()
    cfg = config.load(root)
    res = gates.pre_commit(root, cfg) if args.stage else gates.working_changes(root, cfg)
    print(gates.render("stage" if args.stage else "change", res, max_lines=200))
    return 0 if res.ok else 1


def cmd_push_check(args) -> int:
    root = _root_or_die()
    res, base = gates.pre_push(root, config.load(root), base=args.base)
    print(gates.render(f"push (base {base[:10]})", res, max_lines=200))
    return 0 if res.ok else 1


def cmd_review(args) -> int:
    root = _root_or_die()
    cfg = config.load(root)
    base = args.base or gates.push_base(root, [])
    ok, report = review.run_review(
        root, base, cfg, tier=args.tier, agents=args.agents.split(",") if args.agents else None
    )
    print(report)
    return 0 if ok else 1


def cmd_guard(args) -> int:
    v = guard.check_command(args.command, config.load(repo_root()))
    print(f"{v.decision}" + (f"  [{v.rule}] {v.reason}" if v.rule else ""))
    return 0 if v.decision == "allow" else 1


def cmd_statusline(args) -> int:
    if args.install:
        print(install.install_statusline(Path(args.settings).expanduser()))
        return 0
    return statusline.main()


def cmd_stats(args) -> int:
    data = telemetry.stats(args.days)
    print(telemetry.dump_json(data) if args.json else telemetry.render_stats(data))
    return 0


def cmd_refresh(args) -> int:
    root = repo_root(args.path) if args.path else repo_root()
    if root:
        project_score(root)
        try:
            (root / ".git" / "ariki" / "refresh.lock").unlink(missing_ok=True)
        except OSError:
            pass
    return 0


def build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(prog="ariki", description=__doc__)
    p.add_argument("-V", "--version", action="version", version=f"ariki {__version__}")
    sub = p.add_subparsers(dest="cmd", required=True)

    s = sub.add_parser("init", help="wire this repository: git hooks, agent hooks, AGENTS.md, config")
    s.add_argument("--agents", help="comma-separated: claude,codex,agy,cursor (default: the installed ones)")
    s.add_argument("--ci", action="store_true", help="also write .github/workflows/ariki.yml")
    s.set_defaults(fn=cmd_init)

    s = sub.add_parser("hook", help="entry point for agent CLI hooks (reads JSON on stdin)")
    s.add_argument("agent", choices=hooks.AGENTS)
    s.add_argument("event", choices=hooks.EVENTS)
    s.set_defaults(fn=lambda a: hooks.main(a.agent, a.event))

    s = sub.add_parser("git", help="entry point for git hooks")
    s.add_argument("event")
    s.add_argument("rest", nargs="*")
    s.set_defaults(fn=cmd_git)

    s = sub.add_parser("check", help="gate the uncommitted changes now (what the agent stop hook runs)")
    s.add_argument("--stage", action="store_true", help="only the stage, as pre-commit does")
    s.set_defaults(fn=cmd_check)

    s = sub.add_parser("push-check", help="run the full pre-push gate now")
    s.add_argument("--base", help="git ref to compare against (default: upstream merge base)")
    s.set_defaults(fn=cmd_push_check)

    s = sub.add_parser("review", help="agentic review of the branch, routed by risk")
    s.add_argument("--base")
    s.add_argument("--tier", choices=["none", "fast", "panel"], help="override the risk routing")
    s.add_argument("--agents", help="comma-separated CLIs for the panel")
    s.set_defaults(fn=cmd_review)

    s = sub.add_parser("guard", help="test a shell command against the guard rules")
    s.add_argument("command")
    s.set_defaults(fn=cmd_guard)

    s = sub.add_parser("statusline", help="Claude Code status line (reads JSON on stdin)")
    s.add_argument("--install", action="store_true", help="set it in your Claude Code settings")
    s.add_argument("--settings", default="~/.claude/settings.json")
    s.set_defaults(fn=cmd_statusline)

    s = sub.add_parser("stats", help="what the hooks and gates did, and what sessions cost")
    s.add_argument("--days", type=int, default=7)
    s.add_argument("--json", action="store_true")
    s.set_defaults(fn=cmd_stats)

    s = sub.add_parser("doctor", help="which tools are installed and what this repository has wired")
    s.set_defaults(fn=lambda a: print(install.doctor(repo_root())) or 0)

    s = sub.add_parser("otel", help="print OpenTelemetry settings for Claude Code and Codex")
    s.set_defaults(fn=lambda a: print(OTEL) or 0)

    s = sub.add_parser("refresh")
    s.add_argument("path", nargs="?")
    s.set_defaults(fn=cmd_refresh)
    return p


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    return args.fn(args) or 0
