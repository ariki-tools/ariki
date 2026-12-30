"""Exercise runner selection and packaging without downloading toolchains."""

import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest


SCRIPTS = Path(__file__).resolve().parent


class MacBuildTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)

    def isolated(self):
        env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
        return dict(env, HOME=str(self.root), GIT_CONFIG_GLOBAL=os.devnull)

    def git(self, *args):
        return subprocess.check_output(
            ["git", *args], cwd=self.root, text=True,
            env=self.isolated(),
        ).strip()

    def revision(self):
        self.git("add", ".")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.org",
                 "commit", "-qm", "test: sample tree")
        return self.git("rev-parse", "HEAD")

    def select(self, base, head, *options):
        raw = subprocess.check_output(
            ["python3", "-I", SCRIPTS / "ci_matrix.py", base, head, *options],
            cwd=self.root, env=self.isolated(), stderr=subprocess.PIPE,
        )
        rows = json.loads(raw)["include"]
        self.assertEqual(rows[0]["os"], "ubuntu-latest")
        self.assertEqual(rows[1]["context"], "macos-latest")
        return [item["os"] for item in rows[1:]]

    def test_pipeline_changes_exercise_both_macs(self):
        self.git("init", "-q")
        (self.root / "a.md").write_text("sample")
        base = self.revision()
        workflows = self.root / ".github/workflows"
        workflows.mkdir(parents=True)
        (workflows / "ci.yml").write_text("name: ci")
        head = self.revision()
        self.assertEqual(self.select(base, head), ["macos-26", "macos-26-intel"])
        self.assertEqual(self.select(base, head, "macos-15"), ["macos-15", "macos-26-intel"])
        for invalid in ("", "ubuntu-latest", "macos-26-intel", "self-hosted"):
            with self.assertRaises(subprocess.CalledProcessError):
                self.select(base, head, invalid)

    def test_docs_code_and_renames(self):
        self.git("init", "-q")
        source = self.root / "lib.rs"
        source.write_text("fn sample() {}")
        initial = self.revision()
        (self.root / "docs").mkdir()
        (self.root / "docs/example.md").write_text("Example")
        (self.root / "README.md").write_text("Test")
        docs = self.revision()
        self.assertEqual(self.select(initial, docs), ["macos-26-intel"])
        self.assertEqual(self.select(initial, docs, "macos-15"), ["macos-26-intel"])
        source.rename(self.root / "docs/example.rs")
        moved = self.revision()
        self.assertEqual(self.select(initial, moved), ["macos-26"])
        (self.root / "docs/example.rs").rename(source)
        restored = self.revision()
        self.assertEqual(self.select(moved, restored), ["macos-26"])
        with self.assertRaises(subprocess.CalledProcessError):
            self.select("missing", docs)

    def build(self, target, arch):
        commands = {
            "rustc": "echo 'host: x86_64-apple-darwin'",
            "xcrun": 'if [ "$1" = lipo ]; then echo "$ARCH"; fi',
            "cargo": 'echo "$*" > cargo-args',
        }
        for name, body in commands.items():
            file = self.root / name
            file.write_text("#!/bin/sh\n" + body + "\n")
            file.chmod(0o755)
        return subprocess.run(
            ["bash", SCRIPTS / "build-target.sh", target], cwd=self.root,
            env=dict(os.environ, PATH=f"{self.root}:{os.environ['PATH']}", ARCH=arch),
            capture_output=True, text=True,
        )

    def test_only_verified_arm_payload_passes(self):
        target = "aarch64-apple-darwin"
        result = self.build(target, "arm64")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual((self.root / "cargo-args").read_text().strip(),
                         "build --locked --release --target " + target)
        self.assertNotEqual(self.build(target, "x86_64").returncode, 0)
        self.assertNotEqual(self.build(target, "").returncode, 0)

    def test_unexpected_cross_target_stops_before_build(self):
        self.assertNotEqual(self.build("aarch64-unknown-linux-gnu", "arm64").returncode, 0)
        self.assertFalse((self.root / "cargo-args").exists())
