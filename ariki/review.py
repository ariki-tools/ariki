"""Agentic review, routed by risk: spend model tokens only where static analysis is not enough.

risk  <  risk_fast   → static gates only (no tokens)
risk  <  risk_deep   → one agent, fast model
risk  >= risk_deep   → a panel: every configured agent, deep model, in parallel

The same prompt goes to every CLI in headless, read-only mode; their answers are kept
under .git/ariki/reviews/<timestamp>/ and summarized.
"""

from __future__ import annotations

import fnmatch
import re
import time
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

from . import telemetry
from .util import git, parse_kv, run, state_dir, which

BINARIES = {"claude": "claude", "codex": "codex", "agy": "agy", "cursor": "cursor-agent"}

PROMPT = """You are a senior reviewer. Review ONLY the diff below for defects that matter:
security (injection, secrets, authz, unsafe deserialization), correctness (logic, edge
cases, concurrency, error handling), performance (N+1, quadratic loops, needless I/O),
maintainability (complexity, duplication, misleading names) and token cost when the code
calls a model. Static analysis already ran; do not repeat style nits.

Answer one finding per line, most severe first, exactly:
SEVERITY path:line — problem — fix
with SEVERITY in CRITICAL, HIGH, MEDIUM, LOW. If nothing matters, answer exactly: LGTM

Static context:
{context}

Diff:
{diff}
"""


@dataclass
class Risk:
    score: int
    tier: str
    reasons: list[str] = field(default_factory=list)


def _numstat(root: Path, base: str) -> tuple[int, list[str]]:
    lines, files = 0, []
    for row in git("diff", "--numstat", base, cwd=root).splitlines():
        parts = row.split("\t")
        if len(parts) == 3:
            lines += sum(int(n) for n in parts[:2] if n.isdigit())
            files.append(parts[2])
    return lines, files


def _is_sensitive(path: str, markers: list[str]) -> bool:
    low = path.lower()
    return any(m.lower() in low or fnmatch.fnmatch(path, f"*{m}") for m in markers)


def _km_line(root: Path, argv: list[str]) -> str:
    code, out = run(["km", *argv, "--format", "short"], cwd=root, timeout=120)
    return out.splitlines()[-1] if code == 0 and out else ""


def _km_factors(root: Path, base: str) -> tuple[list[tuple[int, str]], list[str]]:
    """Risk from kimün: callers left without tests, and the drop in score."""
    if not which("km"):
        return [], []
    factors, context = [], []
    impact = _km_line(root, ["impact", "--since-ref", base])
    if impact:
        context.append(impact)
        unprotected = int(parse_kv(impact).get("unprotected", "0") or 0)
        factors.append((min(15, unprotected * 3), f"{unprotected} callers without tests"))
    diff = _km_line(root, ["score", "diff", "--git-ref", base])
    if diff:
        context.append(diff)
        try:
            delta = float(parse_kv(diff).get("delta", "0"))
        except ValueError:
            delta = 0.0
        factors.append((min(15, int(-delta * 5) + 1) if delta < 0 else 0, f"kimün score {delta:+.2f}"))
    return factors, context


def assess(root: Path, base: str, cfg: dict) -> tuple[Risk, str, str]:
    """(risk, diff text, static context) of HEAD and the working tree against base."""
    rcfg = cfg["review"]
    lines, files = _numstat(root, base)
    sensitive = [f for f in files if _is_sensitive(f, rcfg["sensitive_paths"])]
    factors = [
        (min(30, lines // 20), f"{lines} lines changed"),
        (min(15, int(len(files) * 1.5)), f"{len(files)} files"),
        (25 if sensitive else 0, f"sensitive paths: {', '.join(sensitive[:4])}"),
    ]
    km_factors, context = _km_factors(root, base)
    factors += km_factors
    score = min(100, sum(points for points, _ in factors))
    reasons = [f"{why} (+{points})" for points, why in factors if points]
    tier = "panel" if score >= rcfg["risk_deep"] else "fast" if score >= rcfg["risk_fast"] else "none"
    diff = git("diff", "--unified=3", base, cwd=root)
    limit = rcfg["max_diff_chars"]
    if len(diff) > limit:
        diff = diff[:limit] + f"\n… diff truncated at {limit} chars"
    return Risk(score, tier, reasons), diff, "\n".join(context)


def command(agent: str, model: str, prompt: str) -> list[str]:
    """Headless, read-only invocation of each CLI."""
    if agent == "claude":
        cmd = ["claude", "-p", prompt, "--permission-mode", "plan", "--output-format", "text"]
    elif agent == "codex":
        cmd = ["codex", "exec", "--sandbox", "read-only", "--skip-git-repo-check", prompt]
    elif agent == "agy":
        cmd = ["agy", "-p", prompt, "--mode", "plan", "--output-format", "text"]
    elif agent == "cursor":
        cmd = ["cursor-agent", "-p", prompt, "--output-format", "text"]
    else:
        raise ValueError(agent)
    if model:
        cmd += ["--model", model] if agent != "codex" else ["-m", model]
    return cmd


_SEVERITY = re.compile(r"^\W*(CRITICAL|HIGH|MEDIUM|LOW)\b", re.MULTILINE)


def severities(text: str) -> dict[str, int]:
    out: dict[str, int] = {}
    for sev in _SEVERITY.findall(text):
        out[sev] = out.get(sev, 0) + 1
    return out


ORDER = ["LOW", "MEDIUM", "HIGH", "CRITICAL"]


def _run_agents(root: Path, agents: list[str], model_key: str, prompt: str, cfg: dict) -> tuple[list, Path]:
    rcfg = cfg["review"]
    outdir = state_dir(root) / "reviews" / time.strftime("%Y%m%d-%H%M%S")
    outdir.mkdir(parents=True, exist_ok=True)

    def one(agent: str) -> tuple[str, int, str, float]:
        model = (rcfg["models"].get(agent) or {}).get(model_key, "")
        started = time.time()
        code, out = run(command(agent, model, prompt), cwd=root, timeout=rcfg["timeout"])
        (outdir / f"{agent}.md").write_text(out)
        return agent, code, out, time.time() - started

    with ThreadPoolExecutor(max_workers=len(agents)) as pool:
        return list(pool.map(one, agents)), outdir


def _verdict(code: int, out: str, sev: dict[str, int]) -> str:
    if code != 0:
        return f"error (exit {code})"
    if not sev:
        return "LGTM" if out.strip().endswith("LGTM") else "no structured findings"
    ranked = sorted(sev.items(), key=lambda kv: -ORDER.index(kv[0]))
    return ", ".join(f"{n} {s}" for s, n in ranked)


def _summarize(results: list, tier: str, root: Path, cfg: dict) -> tuple[bool, list[str]]:
    block_on = cfg["review"]["block_on"].upper()
    block_at = ORDER.index(block_on) if block_on in ORDER else len(ORDER)
    passes, lines, details = True, [], []
    for agent, code, out, secs in results:
        sev = severities(out)
        blocking = any(ORDER.index(s) >= block_at for s in sev)
        passes = passes and not blocking
        lines.append(f"  {agent:7} {secs:5.1f}s  {_verdict(code, out, sev)}")
        findings = [ln.strip() for ln in out.splitlines() if _SEVERITY.match(ln)]
        if findings:
            details += [f"\n  [{agent}]"] + [f"  {f}" for f in findings[:15]]
        telemetry.record(
            agent,
            "review",
            repo=str(root),
            decision="fail" if blocking else "ok",
            rule=f"review.{tier}",
            duration_ms=int(secs * 1000),
            detail=str(sev),
            enabled=cfg["telemetry"]["enabled"],
        )
    return passes, lines + details


def run_review(
    root: Path, base: str, cfg: dict, tier: str | None = None, agents: list[str] | None = None
) -> tuple[bool, str]:
    """Returns (passes, report). Passes unless a finding reaches review.block_on."""
    risk, diff, context = assess(root, base, cfg)
    tier = tier or risk.tier
    header = [f"ariki review: risk {risk.score}/100 → {tier}"] + [f"  · {r}" for r in risk.reasons]
    if tier == "none" or not diff.strip():
        return True, "\n".join(header + ["  static gates are enough for this change"])
    wanted = agents or cfg["review"]["agents"]
    available = [a for a in wanted if which(BINARIES.get(a, a))]
    if not available:
        return True, "\n".join(header + [f"  no agent CLI found among {wanted}; skipped"])
    if tier == "fast":
        available = available[:1]
    prompt = PROMPT.format(context=context or "(none)", diff=diff)
    results, outdir = _run_agents(root, available, "fast" if tier == "fast" else "deep", prompt, cfg)
    passes, lines = _summarize(results, tier, root, cfg)
    return passes, "\n".join(header + lines + [f"\n  full answers: {outdir}"])
