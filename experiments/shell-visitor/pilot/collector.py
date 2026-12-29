"""Count admitted samples without accepting text or command data."""
import json
from pathlib import Path
import socket
import sys
import tempfile
import time

KINDS = ("unchanged", "allow_to_ask", "allow_to_deny", "ask_to_deny", "weaker")


def counters():
    names = (*KINDS, "compared", "unresolved", "shadow_over_20ms",
             "unmeasured", "timeout", "failed")
    return dict.fromkeys(names, 0)


def record(totals, code):
    if 40 <= code < 60:
        flags, kind = divmod(code - 40, 5)
        totals[KINDS[kind]] += 1
        totals["compared"] += 1
        totals["unresolved"] += flags & 1
        totals["shadow_over_20ms"] += flags >> 1
    else:
        totals[{60: "unmeasured", 61: "timeout"}.get(code, "failed")] += 1


def request(channel):
    channel.settimeout(0.4)
    try:
        channel.sendall(b"+")
        result = channel.recv(1)
        return result[0] if result else 62
    except OSError:
        return 62


def receive(server, totals, deadline):
    remaining = deadline - time.monotonic()
    if remaining <= 0:
        return False
    server.settimeout(remaining)
    try:
        channel, _ = server.accept()
    except socket.timeout:
        return False
    with channel:
        if time.monotonic() >= deadline:
            return False
        record(totals, request(channel))
    return True


def collect(server, totals):
    deadline = time.monotonic() + 600
    try:
        for _ in range(100):
            if not receive(server, totals, deadline):
                return "expired"
    except KeyboardInterrupt:
        return "stopped"
    return "limit"


def start(agent):
    totals = counters()
    with tempfile.TemporaryDirectory(prefix="ariki-pilot-", dir="/tmp") as folder:
        reason = listen(Path(folder) / agent, totals)
    report = {"schema": 1, "agent": agent, "policy": "defaults",
              "end": reason, "counts": totals}
    print(json.dumps(report))


def listen(path, totals):
    with socket.socket(socket.AF_UNIX) as server:
        server.bind(str(path))
        server.listen(1)
        print(str(path), file=sys.stderr, flush=True)
        return collect(server, totals)
