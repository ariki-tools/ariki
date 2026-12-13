"""Rules checked before an agent runs a shell command.

Each rule returns a Verdict: allow (no opinion), ask (a human decides) or deny.
The point is not to sandbox the agent (use the CLI's sandbox, or Sage, for that):
it is to keep the agent from skipping the quality gates or destroying work.
"""

from __future__ import annotations

import re
from dataclasses import dataclass


@dataclass
class Verdict:
    decision: str = "allow"  # allow | ask | deny
    rule: str = ""
    reason: str = ""


ALLOW = Verdict()

# Split a command line into the pieces a shell would run separately.
_SEGMENTS = re.compile(r"\|\||&&|;|\n|\|(?!\|)")


def _segments(command: str) -> list[str]:
    return [s.strip() for s in _SEGMENTS.split(command) if s.strip()]


def _git_sub(seg: str) -> tuple[str, str] | None:
    """('commit', rest) for `git -c x=y commit -m ...`; None when not git."""
    m = re.match(r"^(?:\w+=\S+\s+)*(?:command\s+)?git\b(.*)$", seg)
    if not m:
        return None
    rest = m.group(1)
    # skip global options and their values
    tokens = rest.split()
    i = 0
    while i < len(tokens) and tokens[i].startswith("-"):
        i += 2 if tokens[i] in ("-c", "-C", "--git-dir", "--work-tree") else 1
    if i >= len(tokens):
        return None
    return tokens[i], " ".join(tokens[i + 1 :])


def _no_verify(command: str, seg: str, git_sub: tuple[str, str] | None) -> Verdict | None:
    if git_sub and "--no-verify" in seg:
        return Verdict(
            "deny",
            "guard.no-verify",
            "Quality gates are mandatory: do not pass --no-verify. "
            "Fix what the hook reports, then commit again.",
        )
    if (
        git_sub
        and git_sub[0] == "commit"
        and re.search(r"(^|\s)-[a-zA-Z]*n[a-zA-Z]*(\s|$)", _strip_quoted(git_sub[1]))
    ):
        return Verdict(
            "deny", "guard.no-verify", "`git commit -n` skips the hooks. Fix what the hook reports instead."
        )
    if re.search(r"core\.hooksPath|HUSKY=0|ARIKI_SKIP|LEFTHOOK=0|SKIP_HOOKS", command):
        return Verdict(
            "deny", "guard.hooks-tamper", "Do not disable or redirect git hooks; they are the quality gate."
        )
    return None


def _strip_quoted(text: str) -> str:
    return re.sub(r"\"[^\"]*\"|'[^']*'", "''", text)


def _force_push(seg: str, git_sub, cfg: dict) -> Verdict | None:
    if not git_sub or git_sub[0] != "push":
        return None
    args = _strip_quoted(git_sub[1])
    lease = "--force-with-lease" in args or "--force-if-includes" in args
    forced = re.search(r"(^|\s)(--force|-[a-zA-Z]*f[a-zA-Z]*)(\s|$)", args) or re.search(
        r"\s\+\S", " " + args
    )
    protected = cfg["guard"]["protected_branches"]
    to_protected = any(re.search(rf"(^|[\s:/]){re.escape(b)}(\s|$)", args) for b in protected)
    if forced and not lease and cfg["guard"]["block_force_push"]:
        return Verdict(
            "deny",
            "guard.force-push",
            "Force push rewrites shared history. Use --force-with-lease on your own branch, or ask the user.",
        )
    if (forced or lease) and to_protected:
        return Verdict("deny", "guard.force-push-protected", f"Never rewrite {', '.join(protected)}.")
    if to_protected and cfg["guard"]["block_push_to_protected"]:
        return Verdict(
            "ask",
            "guard.push-protected",
            "Pushing straight to a protected branch: open a pull request instead?",
        )
    return None


_DESTRUCTIVE = [
    (
        r"^git\s+(reset\s+--hard|clean\s+-[a-zA-Z]*f|checkout\s+--\s+\.|restore\s+(--\S+\s+)*\.(\s|$)|stash\s+(drop|clear))",
        "ask",
        "guard.discard-work",
        "This discards uncommitted work.",
    ),
    (r"^(sudo\s+)?(curl|wget)\b[^|]*$", None, "", ""),  # plain download: fine
    (r"^(sudo|doas)\s", "ask", "guard.sudo", "Runs with root privileges."),
    (
        r"\b(chmod\s+(-R\s+)?777|mkfs\.|dd\s+if=.*\s+of=/dev/)",
        "deny",
        "guard.system",
        "System-level destructive command refused.",
    ),
]

_PIPE_TO_SHELL = re.compile(r"\b(curl|wget)\b[^|;&]*\|\s*(sudo\s+)?(ba|z|da|k)?sh\b")
_SECRET_READ = re.compile(
    r"\b(cat|less|more|head|tail|bat|grep|rg|cp|scp|curl|base64|xxd|strings|open)\b[^|;&]*"
    r"(?<![\w.-])(\.env(?!\.(example|sample|template|dist))(\.[\w-]+)?|id_rsa|id_ed25519|id_ecdsa|"
    r"\.aws/credentials|\.npmrc|\.pypirc|\.netrc|\.git-credentials|\.docker/config\.json|"
    r"\.kube/config|credentials\.json|service-account[\w-]*\.json)\b"
)


_PRECIOUS = {
    "/",
    "/*",
    "~",
    "~/",
    "~/*",
    "$HOME",
    "$HOME/",
    "${HOME}",
    ".git",
    ".git/",
    "*",
    ".",
    "./",
    "..",
    "../",
}


def _rm_precious(seg: str) -> Verdict | None:
    tokens = seg.split()
    if tokens and tokens[0] in ("sudo", "doas"):
        tokens = tokens[1:]
    if not tokens or tokens[0] != "rm":
        return None
    flags = [t for t in tokens[1:] if t.startswith("-")]
    recursive = any(t == "--recursive" or (not t.startswith("--") and re.search("[rR]", t)) for t in flags)
    targets = [t.strip("'\"") for t in tokens[1:] if not t.startswith("-")]
    if recursive and any(t in _PRECIOUS for t in targets):
        return Verdict("deny", "guard.rm-root", "Recursive delete of /, ~, ., .git or *: refused.")
    return None


_ORDER = {"allow": 0, "ask": 1, "deny": 2}


def _worse(a: Verdict, b: Verdict | None) -> Verdict:
    return b if b and _ORDER[b.decision] > _ORDER[a.decision] else a


def _whole_line(command: str, cfg: dict) -> Verdict:
    """Rules that look at the full command line, pipes included."""
    for pattern in cfg["guard"].get("extra_deny", []):
        if re.search(pattern, command):
            return Verdict("deny", "guard.extra-deny", f"Blocked by .ariki.toml rule: {pattern}")
    if _PIPE_TO_SHELL.search(command):
        return Verdict(
            "deny",
            "guard.pipe-to-shell",
            "Piping a download into a shell runs unreviewed code. Download, read, then run.",
        )
    if cfg["guard"]["ask_secrets"] and _SECRET_READ.search(command):
        return Verdict(
            "ask",
            "guard.secret-read",
            "Reads a credentials file; its contents would enter the model context.",
        )
    return ALLOW


def _destructive(seg: str, cfg: dict) -> Verdict | None:
    for pattern, decision, rule, reason in _DESTRUCTIVE:
        if not re.search(pattern, seg):
            continue
        if decision is None:
            return None
        if decision == "ask" and not cfg["guard"]["ask_destructive"]:
            continue
        return Verdict(decision, rule, reason)
    return None


def _one_segment(command: str, seg: str, cfg: dict) -> Verdict | None:
    """Rules for one command of the line (between ;, &&, || and pipes)."""
    sub = _git_sub(seg)
    found = _no_verify(command, seg, sub) if cfg["guard"]["block_no_verify"] else None
    return found or _force_push(seg, sub, cfg) or _rm_precious(seg) or _destructive(seg, cfg)


def check_command(command: str, cfg: dict) -> Verdict:
    """The verdict for one shell command line: the most severe rule that matches."""
    if not command:
        return ALLOW
    worst = _whole_line(command, cfg)
    if worst.rule == "guard.extra-deny":
        return worst
    for seg in _segments(command):
        worst = _worse(worst, _one_segment(command, seg, cfg))
    return worst
