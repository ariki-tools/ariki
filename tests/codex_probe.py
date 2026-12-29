"""Opt-in Codex inventory and Ariki adapter experiment. See RFC 0004."""

import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile


def request(server, method, params, number=None):
    message = dict(method=method, params=params)
    if number is not None:
        message["id"] = number
    print(json.dumps(message), file=server.stdin, flush=True)
    if number is None:
        return
    for line in server.stdout:
        reply = json.loads(line)
        if reply.get("id") == number:
            if "error" in reply:
                raise RuntimeError(f"Codex rejected {method}")
            return reply["result"]
    raise RuntimeError(f"Codex closed before answering {method}")


def timeout(*_):
    raise TimeoutError("Codex inventory timed out")


def inventory(repo, env):
    client = dict(name="ariki_probe", version="0.1.0")
    init = dict(clientInfo=client, capabilities=dict(experimentalApi=True))
    with subprocess.Popen(
        ["codex", "app-server"], env=env, cwd=repo, text=True,
        stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
    ) as server:
        try:
            signal.alarm(20)
            request(server, "initialize", init, 1)
            request(server, "initialized", {})
            result = request(server, "hooks/list", dict(cwds=[str(repo)]), 2)
        finally:
            signal.alarm(0)
            server.kill()
    row, = result["data"]
    if row["cwd"] != str(repo) or row["errors"] or row["warnings"]:
        raise RuntimeError("Inconclusive Codex inventory")
    return row["hooks"]


def inspect_scope(hooks, manifest):
    entries = [h for h in hooks if Path(h["sourcePath"]) == manifest]
    if not entries:
        return "absent"
    if len(entries) != 1 or entries[0]["eventName"] != "preToolUse":
        raise RuntimeError("Unexpected event or duplicate registration")
    hook = entries[0]
    return hook["trustStatus"] if hook["enabled"] else "disabled"


def adapter(repo, env, marker):
    payload = dict(cwd=str(repo), hook_event_name="PreToolUse", tool_name="Bash",
                   tool_input=dict(command=f"echo {marker}"))
    result = subprocess.run(
        ["ariki", "hook", "codex", "pre-tool"], cwd=repo, env=env,
        input=json.dumps(payload), text=True, capture_output=True, check=True, timeout=10,
    )
    return json.loads(result.stdout)["hookSpecificOutput"] if result.stdout.strip() else {}


def probe(root):
    home, repo = root / "home", root / "repo"
    user = home / ".codex" / "hooks.json"
    project = repo / ".codex" / "hooks.json"
    env = dict(PATH=os.environ["PATH"], HOME=str(home), CODEX_HOME=str(user.parent),
               ARIKI_DATA_DIR=str(root / "data"), XDG_CONFIG_HOME=str(home / ".config"))
    source = Path(__file__).resolve().parents[1] / ".codex" / "hooks.json"
    groups = json.loads(source.read_text())["hooks"]["PreToolUse"]
    group, = groups
    handler, = group["hooks"]
    if handler["type"] != "command" or handler["command"] != "ariki hook codex pre-tool":
        raise RuntimeError("Review the changed PreToolUse fixture")
    user.parent.mkdir(parents=True)
    project.parent.mkdir(parents=True)
    fixture = json.dumps({"hooks": {"PreToolUse": groups}})
    subprocess.run(["git", "init", "-q", "-b", "feature"], cwd=repo, env=env, check=True)
    for binary in ("codex", "ariki"):
        subprocess.run([binary, "--version"], cwd=repo, env=env, check=True, timeout=10)
    project.write_text(fixture)
    print("Project only:", inspect_scope(inventory(repo, env), project))
    user.write_text(fixture)
    hooks = inventory(repo, env)
    control = inspect_scope(hooks, user)
    print("Both scopes: user =", control, "project =", inspect_scope(hooks, project))
    if control == "absent":
        raise RuntimeError("Missing user control")
    (repo / ".ariki.toml").write_text('[guard]\nextra_deny = ["probe_denied"]\n')
    if adapter(repo, env, "probe_allowed"):
        raise RuntimeError("Unexpected response to allowed input")
    denied = adapter(repo, env, "probe_denied")
    if (denied.get("hookEventName") != "PreToolUse"
            or denied.get("permissionDecision") != "deny"
            or "[guard.extra-deny]" not in denied.get("permissionDecisionReason", "")
            or "probe_denied" in denied.get("permissionDecisionReason", "")):
        raise RuntimeError("Missing rule-specific denial")
    print("Synthetic Bash input: no objection / rule-specific denial")


if __name__ == "__main__":
    print("Live dispatch and enforcement: unverified", flush=True)
    signal.signal(signal.SIGALRM, timeout)
    with tempfile.TemporaryDirectory() as directory:
        probe(Path(directory).resolve())
