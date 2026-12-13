"""End to end, in a throwaway repository: init, named git hooks, the stage gate, the stop hook."""

import json
import os
import shutil
import subprocess
import tempfile
import textwrap
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BIN = ROOT / "bin"

SIMPLE = textwrap.dedent("""\
    def total(items):
        return sum(item.price for item in items)
    """)

# Deep nesting: cognitive complexity far above 15.
TANGLED = textwrap.dedent("""\
    def total(items, mode, flag, other):
        result = 0
        for item in items:
            if item.price > 0:
                if mode == "a":
                    for sub in item.parts:
                        if sub and flag:
                            while sub.next:
                                if other or sub.x:
                                    if sub.y and not sub.z:
                                        result += 1
                                    elif sub.w:
                                        result -= 1
                                    else:
                                        result *= 2
                                sub = sub.next
                elif mode == "b" and flag or other:
                    try:
                        result += item.price
                    except ValueError:
                        if flag:
                            result = 0
        return result
    """)


@unittest.skipUnless(shutil.which("km"), "kimün (km) not installed")
class RepoTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="ariki-test-")
        self.data = tempfile.mkdtemp(prefix="ariki-data-")
        self.env = {
            **os.environ,
            "PATH": f"{BIN}:{os.environ['PATH']}",
            "ARIKI_DATA_DIR": self.data,
            "GIT_AUTHOR_NAME": "t",
            "GIT_AUTHOR_EMAIL": "t@example.com",
            "GIT_COMMITTER_NAME": "t",
            "GIT_COMMITTER_EMAIL": "t@example.com",
        }
        self.git("init", "-q", "-b", "main")
        Path(self.tmp, "app.py").write_text(SIMPLE)
        self.git("add", ".")
        self.git("commit", "-qm", "feat: start")
        out = self.sh("ariki", "init", "--agents", "claude,codex,agy,cursor")
        self.assertEqual(out.returncode, 0, out.stderr)
        self.git("add", ".")
        self.assertEqual(self.git("commit", "-qm", "chore: wire ariki").returncode, 0)

    def tearDown(self):
        shutil.rmtree(self.tmp, ignore_errors=True)
        shutil.rmtree(self.data, ignore_errors=True)

    def sh(self, *cmd, stdin=None):
        return subprocess.run(
            cmd, cwd=self.tmp, env=self.env, input=stdin, capture_output=True, text=True, check=False
        )

    def git(self, *args):
        return self.sh("git", *args)

    def test_init_wires_every_agent(self):
        claude = json.loads(Path(self.tmp, ".claude/settings.json").read_text())
        self.assertIn("Stop", claude["hooks"])
        self.assertTrue(Path(self.tmp, ".codex/hooks.json").is_file())
        self.assertIn("ariki-stop", json.loads(Path(self.tmp, ".agents/hooks.json").read_text()))
        self.assertEqual(json.loads(Path(self.tmp, ".cursor/hooks.json").read_text())["version"], 1)
        self.assertEqual(Path(self.tmp, "CLAUDE.md").read_text().strip(), "@AGENTS.md")
        again = self.sh("ariki", "init", "--agents", "claude")
        self.assertEqual(again.returncode, 0)
        claude = json.loads(Path(self.tmp, ".claude/settings.json").read_text())
        self.assertEqual(len(claude["hooks"]["Stop"]), 1, "init must be idempotent")

    def test_commit_message_gate(self):
        Path(self.tmp, "app.py").write_text(SIMPLE + "\n\n# note\n")
        self.git("add", "app.py")
        bad = self.git("commit", "-qm", "changed stuff")
        self.assertNotEqual(bad.returncode, 0)
        self.assertIn("Conventional Commits", bad.stderr)
        self.assertEqual(self.git("commit", "-qm", "docs: add note").returncode, 0)

    def test_stage_gate_blocks_tangled_code_only_when_staged(self):
        Path(self.tmp, "app.py").write_text(TANGLED)
        # Not staged: a commit of something else must pass, the stage is all that counts.
        Path(self.tmp, "README.md").write_text("# app\n")
        self.git("add", "README.md")
        self.assertEqual(self.git("commit", "-qm", "docs: readme").returncode, 0)
        # Staged: now it must fail, naming the function.
        self.git("add", "app.py")
        res = self.git("commit", "-qm", "feat: tangled")
        self.assertNotEqual(res.returncode, 0)
        self.assertIn("cognitive complexity", res.stderr)
        self.assertIn("total", res.stderr)

    def test_stop_hook_returns_the_problems_to_the_agent(self):
        Path(self.tmp, "app.py").write_text(TANGLED)
        payload = json.dumps({"session_id": "s1", "cwd": self.tmp, "stop_hook_active": False})
        res = self.sh("ariki", "hook", "claude", "stop", stdin=payload)
        out = json.loads(res.stdout)
        self.assertEqual(out["decision"], "block")
        self.assertIn("cognitive complexity", out["reason"])
        Path(self.tmp, "app.py").write_text(SIMPLE)
        res = self.sh("ariki", "hook", "claude", "stop", stdin=payload)
        self.assertEqual(res.stdout.strip(), "")

    def test_post_edit_feedback(self):
        Path(self.tmp, "app.py").write_text(TANGLED)
        payload = json.dumps(
            {
                "cwd": self.tmp,
                "tool_name": "Write",
                "tool_input": {"file_path": str(Path(self.tmp, "app.py"))},
            }
        )
        out = json.loads(self.sh("ariki", "hook", "claude", "post-edit", stdin=payload).stdout)
        self.assertEqual(out["decision"], "block")

    def test_statusline_and_stats(self):
        payload = json.dumps(
            {
                "session_id": "s",
                "model": {"display_name": "Opus"},
                "workspace": {"current_dir": self.tmp},
                "context_window": {"used_percentage": 42},
                "cost": {"total_cost_usd": 1.5, "total_lines_added": 30},
            }
        )
        res = self.sh("ariki", "statusline", stdin=payload)
        self.assertIn("ctx 42%", res.stdout)
        self.assertIn("⎇ main", res.stdout)
        stats = json.loads(self.sh("ariki", "stats", "--json").stdout)
        self.assertTrue(stats["events"], "git hooks must be recorded")


if __name__ == "__main__":
    unittest.main()
