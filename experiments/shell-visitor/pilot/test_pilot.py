"""Run with python3 -IBS test_pilot.py /absolute/path/to/pilot_worker."""
import fcntl
import json
import os
from pathlib import Path
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
WORKER = Path(sys.argv.pop(1)).resolve()
sys.path.append(str(HERE))
import collector


def command(root, *args):
    if args == ("sample",):
        return ["/bin/sh", str(root / "sample.sh")]
    return [sys.executable, "-IBS", str(root / "pilot.py"), *args]


def start(root, agent="codex"):
    process = subprocess.Popen(command(root, "start", agent), cwd="/", env={},
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    endpoint = process.stderr.readline().decode().strip()
    if not endpoint:
        process.wait(timeout=2)
        raise AssertionError("pilot failed to start")
    return process, endpoint


def sample(root, endpoint, payload):
    options = dict(cwd="/", timeout=3, env={"ARIKI_PILOT": endpoint}, capture_output=True)
    if len(payload) > 4096 or not Path(endpoint).is_socket():
        run = subprocess.run(command(root, "sample"), input=payload, **options)
    else:
        run = checked_sample(root, payload, options)
    return run.returncode, run.stdout, run.stderr


def checked_sample(root, payload, options):
    read_fd, write_fd = os.pipe()
    with os.fdopen(read_fd, "rb") as reader:
        with os.fdopen(write_fd, "wb") as writer:
            writer.write(payload)
        run = subprocess.run(command(root, "sample"), stdin=reader, **options)
        if reader.read(1):
            raise AssertionError("sample was not read before the admission deadline")
    return run


def stop(process):
    process.send_signal(signal.SIGINT)
    out, err = process.communicate(timeout=3)
    assert process.returncode == 0 and not err
    return json.loads(out)


class Pilot(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for name in ("pilot.py", "sample.sh", "collector.py"):
            shutil.copy(HERE / name, self.root)
        shutil.copy(WORKER, self.root / "pilot_worker")

    def begin(self, agent="codex"):
        process, endpoint = start(self.root, agent)
        self.addCleanup(self.reap, process)
        return process, endpoint

    @staticmethod
    def reap(process):
        if process.poll() is None:
            process.kill()
            process.wait(timeout=2)

    def test_private_and_silent(self):
        process, endpoint = self.begin()
        event = b'{"tool_name":"exec_command","tool_input":{"cmd":"scan private_marker"}}'
        for payload in [event, b"invalid", b"x" * 16385]:
            self.assertEqual(sample(self.root, endpoint, payload), (0, b"", b""))
        summary = stop(process)
        self.assertEqual(summary["counts"]["compared"], 1, summary)
        self.assertEqual(summary["counts"]["unmeasured"], 2)
        self.assertNotIn("private_marker", json.dumps(summary))
        self.assertFalse(Path(endpoint).exists())
        self.assertEqual(sample(self.root, endpoint, event), (0, b"", b""))

    def test_disabled_and_linked_worker(self):
        self.assertEqual(sample(self.root, "", b""), (0, b"", b""))
        binary = self.root / "pilot_worker"
        binary.unlink()
        binary.symlink_to(WORKER)
        run = subprocess.run(command(self.root, "start", "codex"), capture_output=True,timeout=2)
        self.assertEqual((run.returncode,run.stdout,run.stderr), (2,b"",b""))

    def test_timeout_is_not_a_decision(self):
        process, endpoint = self.begin()
        child = subprocess.Popen(command(self.root, "sample"), env={"ARIKI_PILOT": endpoint},
                                 stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        self.addCleanup(self.reap, child)
        self.assertEqual(child.wait(timeout=3), 0)
        self.assertEqual(child.communicate(), (b"", b""))
        counts = stop(process)["counts"]
        self.assertEqual((counts["timeout"], counts["compared"]), (1, 0))

    def test_all_input_shapes(self):
        inputs = {
            "claude": {"tool_name":"Bash","tool_input":{"command":"scan"}},
            "codex": {"tool_name":"exec_command","tool_input":{"cmd":"scan"}},
            "cursor": {"command":"scan"},
            "agy": {"toolCall":{"name":"run_command","args":{"CommandLine":"scan"}}},
        }
        for agent, event in inputs.items():
            process, endpoint = self.begin(agent)
            self.assertEqual(sample(self.root, endpoint, json.dumps(event).encode()), (0,b"",b""))
            report = stop(process)
            self.assertEqual(report["agent"],agent)
            self.assertEqual(report["counts"]["unchanged"],1, report)
            self.assertEqual(report["end"],"stopped")

    def test_limits(self):
        totals = collector.counters()
        with patch.object(collector, "receive", return_value=True) as receive:
            self.assertEqual(collector.collect(None, totals),"limit")
            self.assertEqual(receive.call_count,100)
        with patch.object(collector.time, "monotonic", side_effect=[5,605]):
            self.assertEqual(collector.run(None, totals),"expired")

    def test_bad_permissions_and_untrusted_paths(self):
        self.root.chmod(0o755)
        run = subprocess.run(command(self.root, "start", "codex"), capture_output=True, timeout=2)
        self.assertEqual(run.returncode, 2)
        self.root.chmod(0o700)
        self.assertEqual(sample(self.root, "/tmp/other/codex", b""), (0, b"", b""))

    def test_busy_sampler_drops_without_consuming_stdin(self):
        process, endpoint = self.begin()
        with open(self.root / "pilot_worker", "rb") as busy:
            fcntl.flock(busy, fcntl.LOCK_EX | fcntl.LOCK_NB)
            self.assert_unread(endpoint)
        self.assertEqual(stop(process)["counts"], collector.counters())
        self.assert_unread(endpoint)
        self.assert_unread("")

    def assert_unread(self, endpoint):
        read_fd, write_fd = os.pipe()
        with os.fdopen(read_fd,"rb") as reader:
            with os.fdopen(write_fd,"wb") as writer:
                writer.write(b"sentinel")
            run = subprocess.run(command(self.root,"sample"),stdin=reader,capture_output=True,
                                 env={"ARIKI_PILOT":endpoint},timeout=2)
            self.assertEqual((run.returncode,run.stdout,run.stderr),(0,b"",b""))
            self.assertEqual(reader.read(),b"sentinel")

    def test_suspended_collector_does_not_block_senders(self):
        process, endpoint = self.begin()
        process.send_signal(signal.SIGSTOP)
        try:
            for _ in range(5):
                self.assert_unread(endpoint)
        finally:
            process.send_signal(signal.SIGCONT)
        stop(process)

    def test_oversized_pipe_finishes_writing(self):
        process, endpoint = self.begin()
        child = subprocess.Popen(command(self.root,"sample"),env={"ARIKI_PILOT":endpoint},
                                 stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
        self.addCleanup(self.reap, child)
        child.stdin.write(b"x" * 131072)
        child.stdin.flush()
        self.assertEqual(child.communicate(timeout=3), (b"",b""))
        self.assertEqual(stop(process)["counts"]["unmeasured"],1)

    def test_missing_observer_cannot_block_the_guard(self):
        launcher = self.root / "sample.sh"
        invocation = 'if [ -f "$1" ]; then /bin/sh "$1"; fi; exit 0'
        launcher.unlink()
        run = subprocess.run(["/bin/sh","-c",invocation,"pilot",launcher],
                             capture_output=True,timeout=2)
        self.assertEqual((run.returncode, run.stdout, run.stderr), (0,b"",b""))

    def test_stop_finishes_an_admitted_sample(self):
        process, endpoint = self.begin()
        with socket.socket(socket.AF_UNIX) as channel:
            channel.settimeout(2)
            channel.connect(endpoint)
            self.assertEqual(channel.recv(1), b"+")
            process.send_signal(signal.SIGINT)
            channel.sendall(bytes([42]))
        out, err = process.communicate(timeout=3)
        self.assertEqual((process.returncode,err),(0,b""))
        result = json.loads(out)
        self.assertEqual(result["end"],"stopped")
        self.assertEqual(result["counts"]["allow_to_deny"],1)
        self.assertEqual(result["counts"]["compared"],1)

    def test_abandoned_request_does_not_take_a_slot(self):
        totals = collector.counters()
        server, peer = socket.socketpair()
        peer.close()
        with server:
            self.assertEqual(collector.request(server, totals),0)
        self.assertEqual(totals,collector.counters())

    def test_result_bytes(self):
        totals = collector.counters()
        for code in range(40,63):
            collector.record(totals,code)
        self.assertEqual(totals["compared"], 20)
        self.assertEqual(totals["unresolved"], 10)
        self.assertEqual(totals["shadow_over_20ms"], 10)
        self.assertEqual(totals["failed"], 1)


if __name__ == "__main__":
    unittest.main()
