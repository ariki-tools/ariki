"""Disposable Codex inventory experiment. No profile reuse or trust writes."""

import json
import os
from pathlib import Path
import signal
import subprocess
import tempfile

from hook_outcomes import MAX_LINE, candidate, location, summarize


def exchange(client, request):
    print(json.dumps(request), file=client.stdin, flush=True)
    if "id" not in request:
        return
    while True:
        raw = client.stdout.readline(MAX_LINE + 1)
        if not raw or len(raw) > MAX_LINE:
            raise ValueError
        message = json.loads(raw)
        if message.get("id") == request["id"]:
            return message["result"]


def inventory(client, repo):
    request = dict(method="hooks/list", id=2, params=dict(cwds=[str(repo)]))
    row, = exchange(client, request)["data"]
    if row["cwd"] != str(repo) or row["warnings"] or row["errors"]:
        raise ValueError
    return row["hooks"]


def check(client, repo, manifest):
    info = dict(clientInfo=dict(name="ariki_probe", version="1"),
                capabilities=dict(experimentalApi=True))
    exchange(client, dict(method="initialize", id=1, params=info))
    exchange(client, dict(method="initialized"))
    hooks = inventory(client, repo)
    positions = []
    for hook in hooks:
        if (hook["sourcePath"] != str(manifest) or hook["source"] != "user"
                or hook["eventName"] != "sessionStart" or hook["trustStatus"] != "untrusted"
                or hook["enabled"] is not True):
            raise ValueError
        positions.append(location(hook))
    if positions != [{"group": 0, "handler": i} for i in range(2)]:
        raise ValueError
    print("Codex inventory: two untrusted SessionStart handlers", positions)
    for hook in hooks:
        run = {k: hook[k] for k in ("source", "sourcePath", "eventName", "displayOrder", "handlerType")}
        run.update(status="failed", entries=[dict(kind="error", text="hook exited with code 5")])
        message = dict(method="hook/completed", params=dict(run=run))
        if candidate(run, hooks) is not None:
            raise ValueError
        print("Synthetic event against untrusted inventory:", summarize(message), "candidate: none")
    print("Inventory only. Dispatch and enforcement unverified.")


def timeout(*_):
    raise TimeoutError


def probe(root):
    home, repo = root / "home", root / "repo"
    manifest = home / ".codex" / "hooks.json"
    manifest.parent.mkdir(parents=True)
    repo.mkdir()
    handlers = [dict(type="command", command=f"exit {code}") for code in (0, 5)]
    group = dict(matcher="startup", hooks=handlers)
    manifest.write_text(json.dumps(dict(hooks=dict(SessionStart=[group]))))
    env = dict(PATH=os.environ["PATH"], HOME=str(home), CODEX_HOME=str(manifest.parent),
               XDG_CONFIG_HOME=str(home / ".config"))
    with subprocess.Popen(["codex", "app-server"], cwd=repo, env=env,
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                          stderr=subprocess.DEVNULL, text=True) as client:
        try:
            signal.alarm(15)
            check(client, repo, manifest)
        finally:
            signal.alarm(0)
            client.kill()


if __name__ == "__main__":
    signal.signal(signal.SIGALRM, timeout)
    try:
        with tempfile.TemporaryDirectory() as folder:
            probe(Path(folder).resolve())
    except (OSError, ValueError, KeyError, TypeError, AttributeError, RecursionError):
        raise SystemExit("Inconclusive Codex inventory. Details omitted.") from None
