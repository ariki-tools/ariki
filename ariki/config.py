"""Configuration: built-in defaults, overridden by .ariki.toml at the repository root."""

from __future__ import annotations

import copy
import tomllib
from pathlib import Path

DEFAULTS: dict = {
    "gate": {
        # pre-commit / stop hook: files the change touches may not end below the project score
        "commit_tolerance": 0.5,
        # pre-push: whole-project gate against the base of the push
        "push_tolerance": 0.01,
        "fail_below": "B",
        "max_dup_ratio": 5.0,
        "infra_fail_on": ["hard-coded-secret", "empty-password", "ci-permissions"],
        "context_max_tokens": 12000,
        "cognitive_max": 15,
        "dead_doc_refs": True,
    },
    "hooks": {
        "post_edit": True,
        "stop_gate": True,
        "session_context": True,
        "max_feedback_lines": 20,
    },
    "guard": {
        "block_no_verify": True,
        "block_force_push": True,
        "protected_branches": ["main", "master"],
        "block_push_to_protected": False,
        "ask_destructive": True,
        "ask_secrets": True,
        "extra_deny": [],
    },
    "commit": {
        "conventional": True,
        "types": [
            "feat",
            "fix",
            "docs",
            "style",
            "refactor",
            "perf",
            "test",
            "build",
            "ci",
            "chore",
            "revert",
            "bump",
        ],
    },
    "checks": {
        # commands run before push, e.g. test = "cargo test --quiet"
        "test": "",
        "lint": "",
        "linters": True,
        "secrets": True,
    },
    "review": {
        # never | auto (route by risk) | always
        "mode": "auto",
        "agents": ["claude"],
        "risk_fast": 25,
        "risk_deep": 60,
        "block_on": "critical",
        "timeout": 600,
        "max_diff_chars": 60000,
        "sensitive_paths": [
            "auth",
            "security",
            "crypto",
            "secret",
            "password",
            "token",
            "migration",
            "infra",
            ".github/workflows",
            "Dockerfile",
            ".tf",
            "k8s",
            "helm",
            "payment",
            "billing",
        ],
        "models": {
            "claude": {"fast": "haiku", "deep": "opus"},
            "codex": {"fast": "", "deep": ""},
            "agy": {"fast": "", "deep": ""},
            "cursor": {"fast": "", "deep": ""},
        },
    },
    "telemetry": {"enabled": True},
}


def _merge(base: dict, over: dict) -> dict:
    for key, value in over.items():
        if isinstance(value, dict) and isinstance(base.get(key), dict):
            _merge(base[key], value)
        else:
            base[key] = value
    return base


def load(root: Path | None) -> dict:
    cfg = copy.deepcopy(DEFAULTS)
    if root:
        path = root / ".ariki.toml"
        if path.is_file():
            try:
                with path.open("rb") as fh:
                    _merge(cfg, tomllib.load(fh))
            except tomllib.TOMLDecodeError as err:
                cfg["_error"] = f".ariki.toml: {err}"
    return cfg
