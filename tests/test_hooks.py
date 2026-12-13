import unittest

from ariki import config, hooks
from ariki.guard import Verdict

CFG = config.load(None)
DENY = Verdict("deny", "guard.no-verify", "no")


class ParseTest(unittest.TestCase):
    def test_claude_bash(self):
        ev = hooks.parse(
            "claude",
            "pre-tool",
            {"session_id": "s", "cwd": "/r", "tool_name": "Bash", "tool_input": {"command": "ls"}},
        )
        self.assertEqual((ev.command, ev.session, ev.cwd), ("ls", "s", "/r"))

    def test_claude_edit(self):
        ev = hooks.parse("claude", "post-edit", {"tool_name": "Edit", "tool_input": {"file_path": "/r/a.py"}})
        self.assertEqual(ev.files, ["/r/a.py"])

    def test_codex_apply_patch(self):
        patch = (
            "*** Begin Patch\n*** Update File: src/a.rs\n@@\n-x\n+y\n*** Add File: src/b.rs\n+z\n"
            "*** Update File: old.rs\n*** Move to: new.rs\n*** End Patch"
        )
        ev = hooks.parse("codex", "post-edit", {"tool_name": "apply_patch", "tool_input": {"command": patch}})
        self.assertEqual(ev.files, ["src/a.rs", "src/b.rs", "old.rs", "new.rs"])

    def test_agy(self):
        ev = hooks.parse(
            "agy",
            "pre-tool",
            {
                "conversationId": "c",
                "workspacePaths": ["/w"],
                "toolCall": {"name": "run_command", "args": {"CommandLine": "git push -f"}},
            },
        )
        self.assertEqual((ev.command, ev.cwd, ev.session), ("git push -f", "/w", "c"))
        ev = hooks.parse("agy", "stop", {"continuationActive": True})
        self.assertTrue(ev.continuation)

    def test_cursor(self):
        ev = hooks.parse("cursor", "pre-tool", {"command": "ls", "cwd": "/c", "conversation_id": "k"})
        self.assertEqual((ev.command, ev.cwd), ("ls", "/c"))
        ev = hooks.parse("cursor", "stop", {"status": "completed", "loop_count": 1})
        self.assertTrue(ev.continuation)


class AnswerTest(unittest.TestCase):
    def test_deny_per_agent(self):
        self.assertEqual(
            hooks.answer_pre_tool("claude", DENY)["hookSpecificOutput"]["permissionDecision"], "deny"
        )
        self.assertEqual(hooks.answer_pre_tool("agy", DENY)["decision"], "deny")
        self.assertEqual(hooks.answer_pre_tool("cursor", DENY)["permission"], "deny")

    def test_codex_cannot_ask(self):
        out = hooks.answer_pre_tool("codex", Verdict("ask", "guard.sudo", "root"))
        self.assertEqual(out["hookSpecificOutput"]["permissionDecision"], "deny")

    def test_allow_is_silent_except_agy(self):
        self.assertIsNone(hooks.answer_pre_tool("claude", Verdict()))
        self.assertIsNone(hooks.answer_pre_tool("cursor", Verdict()))
        self.assertEqual(hooks.answer_pre_tool("agy", Verdict()), {"decision": "allow"})

    def test_stop_feedback(self):
        self.assertEqual(hooks.answer_feedback("claude", "stop", "x"), {"decision": "block", "reason": "x"})
        self.assertEqual(hooks.answer_feedback("agy", "stop", "x"), {"decision": "continue", "reason": "x"})
        self.assertEqual(hooks.answer_feedback("cursor", "stop", "x"), {"followup_message": "x"})
        self.assertIsNone(hooks.answer_feedback("claude", "stop", ""))

    def test_pre_tool_decision_end_to_end(self):
        ev = hooks.parse(
            "claude",
            "pre-tool",
            {"tool_name": "Bash", "tool_input": {"command": "git commit --no-verify -m x"}},
        )
        out, decision, rule = hooks.decide(ev, None, CFG)
        self.assertEqual((decision, rule), ("deny", "guard.no-verify"))
        self.assertIn("ariki", out["hookSpecificOutput"]["permissionDecisionReason"])


if __name__ == "__main__":
    unittest.main()
