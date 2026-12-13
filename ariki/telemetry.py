"""Local, private observability: every hook, gate and review lands in one SQLite file.

Nothing leaves the machine. `ariki stats` reads it; anyone can query it with sqlite3.
"""

from __future__ import annotations

import json
import sqlite3
import time
from pathlib import Path

from .util import data_dir

SCHEMA = """
CREATE TABLE IF NOT EXISTS events (
  ts REAL NOT NULL, agent TEXT, event TEXT, repo TEXT, session TEXT,
  tool TEXT, decision TEXT, rule TEXT, duration_ms INTEGER, detail TEXT
);
CREATE INDEX IF NOT EXISTS events_ts ON events(ts);
CREATE TABLE IF NOT EXISTS sessions (
  session TEXT PRIMARY KEY, agent TEXT, repo TEXT, model TEXT,
  cost_usd REAL, input_tokens INTEGER, output_tokens INTEGER,
  cache_read_tokens INTEGER, context_pct REAL, lines_added INTEGER,
  lines_removed INTEGER, started REAL, updated REAL
);
"""


def _db_path() -> Path:
    return data_dir() / "ariki.db"


def connect() -> sqlite3.Connection:
    con = sqlite3.connect(_db_path(), timeout=2)
    con.executescript(SCHEMA)
    return con


def record(
    agent: str,
    event: str,
    *,
    repo: str = "",
    session: str = "",
    tool: str = "",
    decision: str = "",
    rule: str = "",
    duration_ms: int = 0,
    detail: str = "",
    enabled: bool = True,
) -> None:
    if not enabled:
        return
    try:
        with connect() as con:
            con.execute(
                "INSERT INTO events VALUES (?,?,?,?,?,?,?,?,?,?)",
                (time.time(), agent, event, repo, session, tool, decision, rule, duration_ms, detail[:2000]),
            )
    except sqlite3.Error:
        pass  # observability must never break the agent


def snapshot_session(data: dict, agent: str, repo: str) -> None:
    """Upsert the totals the Claude Code status line receives."""
    sid = data.get("session_id")
    if not sid:
        return
    cost = data.get("cost") or {}
    ctx = data.get("context_window") or {}
    usage = ctx.get("current_usage") or {}
    now = time.time()
    try:
        with connect() as con:
            con.execute(
                """INSERT INTO sessions VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?)
                   ON CONFLICT(session) DO UPDATE SET model=excluded.model,
                   cost_usd=excluded.cost_usd, input_tokens=excluded.input_tokens,
                   output_tokens=excluded.output_tokens,
                   cache_read_tokens=excluded.cache_read_tokens,
                   context_pct=excluded.context_pct, lines_added=excluded.lines_added,
                   lines_removed=excluded.lines_removed, updated=excluded.updated""",
                (
                    sid,
                    agent,
                    repo,
                    (data.get("model") or {}).get("id", ""),
                    cost.get("total_cost_usd") or 0,
                    ctx.get("total_input_tokens") or 0,
                    ctx.get("total_output_tokens") or 0,
                    usage.get("cache_read_input_tokens") or 0,
                    ctx.get("used_percentage") or 0,
                    cost.get("total_lines_added") or 0,
                    cost.get("total_lines_removed") or 0,
                    now,
                    now,
                ),
            )
    except sqlite3.Error:
        pass


def _pct(values: list[int], p: float) -> int:
    if not values:
        return 0
    values = sorted(values)
    return values[min(len(values) - 1, int(len(values) * p))]


BLOCKING = ("deny", "block", "fail", "ask")


def _aggregate(rows: list) -> tuple[dict, dict]:
    by_event: dict[str, dict] = {}
    rules: dict[str, int] = {}
    for agent, event, decision, rule, dur in rows:
        slot = by_event.setdefault(f"{agent}:{event}", {"count": 0, "blocked": 0, "durations": []})
        slot["count"] += 1
        slot["durations"].append(dur or 0)
        slot["blocked"] += decision in BLOCKING
        if rule:
            rules[rule] = rules.get(rule, 0) + 1
    events = {
        k: {
            "count": v["count"],
            "blocked": v["blocked"],
            "p50_ms": _pct(v["durations"], 0.5),
            "p95_ms": _pct(v["durations"], 0.95),
        }
        for k, v in sorted(by_event.items())
    }
    return events, dict(sorted(rules.items(), key=lambda kv: -kv[1]))


def _session_row(row: tuple) -> dict:
    agent, model, repo, n, cost, inp, out, cache, added = (v or 0 for v in row)
    return {
        "agent": agent,
        "model": model,
        "repo": Path(repo or "").name,
        "sessions": n,
        "cost_usd": round(cost, 2),
        "input_tokens": inp,
        "output_tokens": out,
        "cache_read_tokens": cache,
        "lines_added": added,
        "usd_per_100_lines": round(100 * cost / added, 2) if added else None,
    }


def stats(days: int = 7) -> dict:
    since = time.time() - days * 86400
    with connect() as con:
        rows = con.execute(
            "SELECT agent, event, decision, rule, duration_ms FROM events WHERE ts >= ?", (since,)
        ).fetchall()
        sess = con.execute(
            """SELECT agent, model, repo, COUNT(*), SUM(cost_usd), SUM(input_tokens),
                      SUM(output_tokens), SUM(cache_read_tokens), SUM(lines_added)
               FROM sessions WHERE updated >= ? GROUP BY agent, model, repo
               ORDER BY SUM(cost_usd) DESC""",
            (since,),
        ).fetchall()
    events, rules = _aggregate(rows)
    return {"days": days, "events": events, "rules": rules, "sessions": [_session_row(r) for r in sess]}


def render_stats(data: dict) -> str:
    out = [f"ariki · last {data['days']} days", "", "Hooks and gates"]
    out.append(f"  {'agent:event':32} {'runs':>6} {'blocked':>8} {'p50 ms':>7} {'p95 ms':>7}")
    for key, v in data["events"].items():
        out.append(f"  {key:32} {v['count']:>6} {v['blocked']:>8} {v['p50_ms']:>7} {v['p95_ms']:>7}")
    if data["rules"]:
        out += ["", "What fired most (rule → times)"]
        out += [f"  {r:40} {n:>5}" for r, n in list(data["rules"].items())[:15]]
    if data["sessions"]:
        out += ["", "Spend (from the status line)"]
        out.append(f"  {'agent':8} {'model':22} {'repo':18} {'n':>3} {'USD':>8} {'$/100 lines':>11}")
        for s in data["sessions"]:
            per = "-" if s["usd_per_100_lines"] is None else f"{s['usd_per_100_lines']:.2f}"
            out.append(
                f"  {s['agent']:8} {s['model'][:22]:22} {s['repo'][:18]:18} "
                f"{s['sessions']:>3} {s['cost_usd']:>8.2f} {per:>11}"
            )
    return "\n".join(out)


def dump_json(data: dict) -> str:
    return json.dumps(data, indent=2)
