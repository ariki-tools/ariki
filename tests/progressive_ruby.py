"""Optional integration test with a real Ruby, Prism and RuboCop installation."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def source(first, second):
    return f"""class Palette
  def foreground
    {first}
  end

  def background
    {second}
  end
end
"""


def check(binary, root):
    def run(*args, expected=0):
        result = subprocess.run(args, cwd=root, text=True, capture_output=True)
        if result.returncode != expected:
            raise AssertionError((args, result.stdout, result.stderr))
        return result.stdout + result.stderr

    run("git", "init", "-q", "-b", "test-scope")
    run("git", "config", "user.name", "Test")
    run("git", "config", "user.email", "test@example.org")
    (root / ".ariki.toml").write_text('[gate]\nprogressive_lint = ["rubocop"]\n')
    (root / ".rubocop.yml").write_text(
        "AllCops:\n  DisabledByDefault: true\nStyle/StringLiterals:\n  Enabled: true\n"
    )
    path = root / "palette.rb"
    violation, clean = '"blue"', "'blue'"
    original = source(violation, clean)
    repeated = source(clean, clean)
    path.write_text(original + repeated)
    run("git", "add", ".")
    run("git", "commit", "-qm", "test: establish lint baseline")
    for candidate, code, evidence in [
        ("# title\n" + original, 0, "inherited"),
        (source(clean, clean), 0, "stage: ok"),
        (original.replace("Palette", "Other"), 1, "Style/StringLiterals"),
        (source(clean, violation), 1, "Style/StringLiterals"),
        (source(violation, violation), 1, "Style/StringLiterals"),
    ]:
        path.write_text(candidate + repeated)
        run("git", "add", "palette.rb")
        report = run(binary, "check", "--stage", expected=code)
        if evidence not in report:
            raise AssertionError(report)
        print(evidence)

    path.write_text(repeated + original)
    run("git", "add", "palette.rb")
    moved = run(binary, "check", "--stage", expected=1)
    if "Style/StringLiterals" not in moved:
        raise AssertionError(moved)
    print("reopened class blocked")


if __name__ == "__main__":
    executable = Path(sys.argv[1]).resolve(strict=True)
    with tempfile.TemporaryDirectory() as tmp:
        os.environ.update(HOME=tmp, ARIKI_DATA_DIR=str(Path(tmp) / "state"))
        repo = Path(tmp) / "repo"
        repo.mkdir()
        check(executable, repo)
