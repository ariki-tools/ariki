"""Count admitted samples without accepting text or command data."""
import json
from pathlib import Path
import socket
import signal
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


def request(channel, totals):
    channel.settimeout(0.4)
    try:
        channel.sendall(b"+")
    except OSError:
        return 0
    record(totals, response(channel))
    return 1


def response(channel):
    try:
        result = channel.recv(1)
        return result[0] if result else 62
    except OSError:
        return 62


def receive(server, totals, deadline):
    remaining = deadline - time.monotonic()
    if remaining <= 0:
        raise TimeoutError
    server.settimeout(remaining)
    channel, _ = server.accept()
    with channel:
        if time.monotonic() >= deadline:
            raise TimeoutError
        return request(channel, totals)


def collect(server, totals):
    deadline = time.monotonic() + 600
    admitted = 0
    while admitted < 100:
        admitted += receive(server, totals, deadline)
    return "limit"


def run(server, totals):
    try:
        return collect(server, totals)
    except (TimeoutError, socket.timeout):
        return "expired"
    except OSError:
        if server.fileno() != -1:
            raise
        return "stopped"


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
        # Stop admitting senders without interrupting an accepted result or
        # partially updating its counters. The active read has a deadline.
        previous = signal.signal(signal.SIGINT, lambda *_: server.close())
        try:
            print(str(path), file=sys.stderr, flush=True)
            return run(server, totals)
        finally:
            signal.signal(signal.SIGINT, previous)
