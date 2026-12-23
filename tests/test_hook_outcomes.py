"""Synthetic cases only. No Codex process, model request or user profile."""

import io
import json
import unittest
from contextlib import redirect_stdout

from hook_outcomes import MAX_LINE, candidate, read_stream, summarize


def notification(status, **fields):
    run = dict(eventName="postToolUse", source="user", status=status,
               displayOrder=2, durationMs=7, entries=[], executionMode="sync",
               handlerType="command", id="private", scope="turn", startedAt=0,
               sourcePath="/private/hooks.json")
    run.update(fields)
    return dict(method="hook/completed", params=dict(run=run, threadId="private"))


def error(text):
    return dict(kind="error", text=text)


class Outcomes(unittest.TestCase):
    def test_failure_is_distinct_from_a_policy_block(self):
        for code in [1, 5, 255]:
            entries = [error(f"hook exited with code {code}")]
            result = summarize(notification("failed", entries=entries))
            self.assertEqual(result, dict(status="failed", reported_exit_code=code,
                                          event="postToolUse", source="user",
                                          duration_ms=7, order=2))
            for status in ("blocked", "stopped", "completed"):
                result = summarize(notification(status, entries=entries))
                self.assertEqual(result["status"], status)
                self.assertIsNone(result["reported_exit_code"])

    def test_unknown_or_ambiguous_codes(self):
        one = error("hook exited with code 1")
        for entries in [[], [one, one], [error("hook exited with code 256")],
                        [error("private hook exited with code 1")], [error(5)],
                        [dict(kind="feedback", text=one["text"])]]:
            result = summarize(notification("failed", entries=entries))
            self.assertIsNone(result["reported_exit_code"])

    def test_no_untrusted_strings_or_invalid_numbers_in_output(self):
        message = notification("private", source="private", eventName="private",
                               durationMs=True, displayOrder=-1, sourcePath="/private",
                               statusMessage="private", entries=[error("private")])
        self.assertEqual(summarize(message), dict(status="unknown", source="unknown",
                                                 event="unknown", duration_ms=None,
                                                 order=None, reported_exit_code=None))

    def test_stream_ignores_other_methods_and_preserves_two_outcomes(self):
        messages = [dict(method="hook/started"), notification("blocked"),
                    dict(method="other"), notification("failed")]
        data = "\n".join(map(json.dumps, messages)).encode()
        with redirect_stdout(io.StringIO()) as output:
            read_stream(io.BytesIO(data))
        results = [json.loads(line) for line in output.getvalue().splitlines()]
        self.assertEqual([r["status"] for r in results], ["blocked", "failed"])

    def test_snapshot_reports_only_manifest_coordinates(self):
        run = notification("failed")["params"]["run"]
        h = dict(run, enabled=True, trustStatus="trusted",
                 key="/private/hooks.json:post_tool_use:2:1")
        self.assertEqual(candidate(run, [h]), {"group": 2, "handler": 1})
        self.assertIsNone(candidate(run, [h, h]))
        for change in [dict(enabled=False), dict(trustStatus="modified"),
                       dict(trustStatus="untrusted"), dict(sourcePath="/other/hooks.json"),
                       dict(displayOrder=True), dict(source="plugin"), dict(handlerType="agent"),
                       dict(eventName="preToolUse"), dict(key="/private/hooks.json:stop:0:1"),
                       dict(key="/private/hooks.json:post_tool_use:2:1\nprivate")]:
            with self.subTest(change=change):
                self.assertIsNone(candidate(run, [dict(h, **change)]))

    def test_inventory_stream_excludes_private_fields_and_rejects_diagnostics(self):
        event = notification("failed")
        hook = dict(event["params"]["run"], enabled=True, trustStatus="trusted",
                    key="/private/hooks.json:post_tool_use:2:0")
        row = dict(hooks=[hook], errors=[], warnings=[], cwd="/private")
        data = (json.dumps(row) + "\n" + json.dumps(event)).encode()
        with redirect_stdout(io.StringIO()) as output:
            read_stream(io.BytesIO(data), with_inventory=True)
        self.assertNotIn("private", output.getvalue())
        self.assertEqual(json.loads(output.getvalue())["candidate"], {"group": 2, "handler": 0})
        row["errors"].append("private")
        with self.assertRaises(ValueError):
            read_stream(io.BytesIO(json.dumps(row).encode()), with_inventory=True)

    def test_session_start_same_duration_reversed_completions(self):
        events = []
        hooks = []
        for index, status in enumerate(("completed", "failed")):
            entries = [error("hook exited with code 5")] if index else []
            events.append(notification(status, eventName="sessionStart", displayOrder=index,
                                       durationMs=4, id=str(index), entries=entries))
            hooks.append(dict(eventName="sessionStart", displayOrder=index, source="user",
                              sourcePath="/private/hooks.json", handlerType="command",
                              enabled=True, trustStatus="trusted",
                              key=f"/private/hooks.json:session_start:0:{index}"))
        row = dict(hooks=hooks, errors=[], warnings=[])
        data = "\n".join(map(json.dumps, [row, *reversed(events)])).encode()
        with redirect_stdout(io.StringIO()) as output:
            read_stream(io.BytesIO(data), with_inventory=True)
        results = [json.loads(line) for line in output.getvalue().splitlines()]
        self.assertEqual([(r["candidate"], r["status"], r["reported_exit_code"]) for r in results],
                         [({"group": 0, "handler": 1}, "failed", 5),
                          ({"group": 0, "handler": 0}, "completed", None)])

    def test_reject_bad_input(self):
        for data in (b"private", b"x" * (MAX_LINE + 1), b'{"method":"hook/completed"}'):
            with self.assertRaises(ValueError):
                read_stream(io.BytesIO(data))


if __name__ == "__main__":
    unittest.main()
