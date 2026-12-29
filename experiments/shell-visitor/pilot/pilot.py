"""Local, opt-in side observer. Never install this in place of the guard."""
import os
from pathlib import Path
import stat
import subprocess
import resource
import sys

AGENTS = ("claude", "codex", "cursor", "agy")
ROOT = Path(__file__).parent


def owned(path):
    info = path.lstat()
    if info.st_uid != os.getuid():
        raise PermissionError
    return info


def safe_file(name):
    info = owned(ROOT / name)
    return stat.S_ISREG(info.st_mode) and info.st_nlink == 1 and not info.st_mode & 0o022


def trusted():
    names = ("pilot.py", "collector.py", "sample.sh", "pilot_worker")
    if owned(ROOT).st_mode != stat.S_IFDIR | 0o700:
        return False
    return all(map(safe_file, names))


def limits():
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
    if sys.platform.startswith("linux"):
        cap = 64 * 1024 * 1024
        resource.setrlimit(resource.RLIMIT_AS, (cap, cap))


def check_worker():
    trial = subprocess.run(
        [ROOT / "pilot_worker", "cursor"], cwd="/", env={},
        input=b'{"command":"scan"}', stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL, preexec_fn=limits, timeout=3,
    )
    return trial.returncode in (40, 50)


def start(agent):
    if agent not in AGENTS or not trusted():
        return 2
    if not check_worker():
        return 2
    sys.path.append(str(ROOT))
    import collector
    collector.start(agent)
    return 0


def main(args):
    if not all((sys.flags.isolated, sys.flags.no_site, sys.flags.dont_write_bytecode)):
        return 2
    if len(args) != 2 or args[0] != "start":
        return 2
    try:
        return start(args[1])
    except (OSError, ValueError, KeyboardInterrupt, ImportError, subprocess.SubprocessError):
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
