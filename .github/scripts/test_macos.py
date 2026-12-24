"""Exercise runner selection and packaging without downloading toolchains."""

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

    def git(self, *args):
        return subprocess.check_output(
            ["git", *args], cwd=self.root, text=True,
            env=dict(os.environ, HOME=str(self.root), GIT_CONFIG_GLOBAL=os.devnull),
        ).strip()

    def revision(self):
        self.git("add", ".")
        self.git("-c", "user.name=Test", "-c", "user.email=test@example.org",
                 "commit", "-qm", "test: sample tree")
        return self.git("rev-parse", "HEAD")

    def select(self, base, head):
        return subprocess.run(
            ["bash", SCRIPTS / "mac-runner.sh", base, head],
            cwd=self.root, text=True, capture_output=True, check=True,
        ).stdout.strip()

    def test_docs_code_and_renames(self):
        self.git("init", "-q")
        source = self.root / "lib.rs"
        source.write_text("fn sample() {}")
        initial = self.revision()
        (self.root / "docs").mkdir()
        (self.root / "docs/example.md").write_text("Example")
        (self.root / "README.md").write_text("Test")
        docs = self.revision()
        self.assertEqual(self.select(initial, docs), "macos-26-intel")
        source.rename(self.root / "docs/example.rs")
        moved = self.revision()
        self.assertEqual(self.select(initial, moved), "macos-15")
        (self.root / "docs/example.rs").rename(source)
        restored = self.revision()
        self.assertEqual(self.select(moved, restored), "macos-15")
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
