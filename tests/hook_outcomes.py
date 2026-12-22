"""Offline research probe for Codex hook/completed notifications. See RFC 0006."""

import json
import re
import sys

EVENTS = set("""preModelRequest postModelRequest preToolUse permissionRequest
postToolUse preCompact postCompact sessionStart sessionEnd userPromptSubmit
subagentStart subagentStop stop interrupt""".split())
SOURCES = set("""system user project mdm sessionFlags plugin cloudRequirements
cloudManagedConfig legacyManagedConfigFile legacyManagedConfigMdm""".split())
OUTCOMES = {"completed", "failed", "blocked", "stopped"}
MAX_LINE = 256 * 1024


def label(value, choices):
    return value if isinstance(value, str) and value in choices else "unknown"


def number(value):
    return value if type(value) is int and 0 <= value < 2**63 else None


def reported_code(entries):
    if not isinstance(entries, list):
        return None
    errors = [e for e in entries if isinstance(e, dict) and e.get("kind") == "error"]
    if len(errors) != 1 or not isinstance(errors[0].get("text"), str):
        return None
    match = re.fullmatch(r"hook exited with code ([1-9][0-9]{0,2})", errors[0]["text"])
    if match and int(match[1]) <= 255:
        return int(match[1])
    return None


def summarize(message):
    if not isinstance(message, dict) or message.get("method") != "hook/completed":
        return None
    params = message.get("params")
    run = params.get("run") if isinstance(params, dict) else None
    if not isinstance(run, dict):
        raise ValueError
    status = label(run.get("status"), OUTCOMES)
    return {
        "event": label(run.get("eventName"), EVENTS),
        "source": label(run.get("source"), SOURCES),
        "order": number(run.get("displayOrder")),
        "status": status,
        "duration_ms": number(run.get("durationMs")),
        "reported_exit_code": reported_code(run.get("entries")) if status == "failed" else None,
    }


def read_stream(stream):
    while True:
        line = stream.readline(MAX_LINE + 1)
        if not line:
            return
        if len(line) > MAX_LINE:
            raise ValueError
        result = summarize(json.loads(line))
        if result is not None:
            print(json.dumps(result), flush=True)


if __name__ == "__main__":
    try:
        read_stream(sys.stdin.buffer)
    except (ValueError, RecursionError):
        sys.exit("Invalid or oversized notification. Input omitted.")
