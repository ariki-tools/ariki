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


def location(hook):
    """Return numeric manifest coordinates only for known JSON key shapes."""
    path = hook.get("sourcePath")
    event = label(hook.get("eventName"), EVENTS)
    key = hook.get("key")
    if not isinstance(path, str) or not path.endswith("/hooks.json") or event == "unknown":
        return None
    token = re.sub(r"[A-Z]", lambda m: "_" + m[0].lower(), event)
    prefix = f"{path}:{token}:"
    if not isinstance(key, str) or not key.startswith(prefix):
        return None
    match = re.fullmatch(r"([0-9]{1,6}):([0-9]{1,6})", key[len(prefix):])
    if match:
        return {"group": int(match[1]), "handler": int(match[2])}
    return None


def candidate(run, inventory):
    """A hint for a single snapshot, never proof of process identity."""
    event = label(run.get("eventName"), EVENTS)
    source = label(run.get("source"), SOURCES)
    order = number(run.get("displayOrder"))
    if source == "unknown" or event == "unknown" or order is None:
        return None
    matches = [h for h in inventory if isinstance(h, dict)
               and h.get("eventName") == event and h.get("source") == source
               and h.get("sourcePath") == run.get("sourcePath")
               and number(h.get("displayOrder")) == order
               and h.get("handlerType") == run.get("handlerType") == "command"]
    if len(matches) != 1:
        return None
    hook = matches[0]
    if hook.get("enabled") is not True or hook.get("trustStatus") not in ("managed", "trusted"):
        return None
    return location(hook)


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


def read_stream(stream, with_inventory=False):
    inventory = None
    if with_inventory:
        first = stream.readline(MAX_LINE + 1)
        if len(first) > MAX_LINE:
            raise ValueError
        row = json.loads(first)
        if (not isinstance(row, dict) or row.get("errors") != [] or row.get("warnings") != []
                or not isinstance(row.get("hooks"), list)
                or not all(isinstance(h, dict) for h in row["hooks"])):
            raise ValueError
        inventory = row["hooks"]
    while True:
        line = stream.readline(MAX_LINE + 1)
        if not line:
            return
        if len(line) > MAX_LINE:
            raise ValueError
        message = json.loads(line)
        result = summarize(message)
        if result is not None:
            if inventory is not None:
                result["candidate"] = candidate(message["params"]["run"], inventory)
            print(json.dumps(result), flush=True)


if __name__ == "__main__":
    try:
        if sys.argv[1:] not in ([], ["--inventory"]):
            sys.exit("Usage: hook_outcomes.py [--inventory]")
        read_stream(sys.stdin.buffer, with_inventory=bool(sys.argv[1:]))
    except (ValueError, RecursionError):
        sys.exit("Invalid or oversized notification. Input omitted.")
