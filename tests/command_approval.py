"""Exercise a real terminal in the disposable checkout and HOME from e2e.rs."""
import os
from pathlib import Path
import pty
import re
import subprocess
import tempfile

if "__file__" in globals() or os.environ.get("ARIKI_DATA_DIR") != str(Path.home()):
    raise SystemExit("Run through cargo test --test e2e approvals_are_interactive")

doctor = ["ariki", "doctor", "--hooks"]


def run(*args, cwd=None):
    return subprocess.run(args, input="", capture_output=True, text=True, cwd=cwd, timeout=20)


def configure(value, cwd=None):
    run("git", "config", "filter.lfs.process", value, cwd=cwd).check_returncode()


def review_id(cwd=None):
    report = run(*doctor, cwd=cwd).stdout
    assert "git-lfs filter-process" not in report
    return re.search(r"--approve-commands ([a-f0-9]{16})", report)[1]


def approve(token, answer):
    master, slave = pty.openpty()
    try:
        os.write(master, (answer + "\n").encode())
        return subprocess.run(doctor + ["--approve-commands", token], stdin=slave,
                              stderr=slave, stdout=subprocess.PIPE, timeout=10).returncode
    finally:
        os.close(master)
        os.close(slave)


for command in ["./tools/fixture", "sh filter", "make clean", "npm run smudge"]:
    configure(command)
    report = run(*doctor).stdout
    assert command not in report
    assert "require review every time" in report and "--approve-commands" not in report
configure("git-lfs filter-process")
token = review_id()
assert run(*doctor, "--approve-commands", token).returncode
assert approve(token, "no")
assert review_id() == token
assert approve(token, "approve") == 0
directory = Path.home() / ".ariki-command-approvals"
record, = directory.iterdir()
assert re.fullmatch("[a-f0-9]{64}", record.read_text())
assert not record.stat().st_mode & 0o077
assert "match your approval" in run(*doctor).stdout
assert run("ariki", "init").returncode == 0
with tempfile.TemporaryDirectory() as other:
    run("git", "init", "-q", cwd=other).check_returncode()
    configure("git-lfs filter-process", other)
    assert review_id(other) != token

run("git", "config", "hook.fixture.command", "echo curl").check_returncode()
assert "download tool" in run(*doctor).stdout
assert run("ariki", "init").returncode
run("git", "config", "--unset", "hook.fixture.command").check_returncode()
configure("git-lfs filter-process --skip")
assert review_id() != token
assert approve(token, "approve")
run(*doctor, "--forget-commands").check_returncode()
assert not record.exists()
run(*doctor, "--forget-commands").check_returncode()
configure("git-lfs filter-process")
assert review_id() == token
with tempfile.TemporaryDirectory() as outside:
    directory.rmdir()
    directory.symlink_to(outside)
    assert approve(token, "approve")
    assert not list(Path(outside).iterdir())
