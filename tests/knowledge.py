"""Offline RFC 0012 experiment. No agent, installation, or default gate."""

import argparse
import json
from pathlib import Path
import re
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PAGES = {"en": "docs", "es": "es/docs"}
# Independent expectations catch two equally stale translations.
EXPECTED = {
    "guard.command-approval": ("deny", "user_review"),
    "guard.discard-work": ("ask", "review_changes"),
    "guard.extra-deny": ("deny", "review_policy"),
    "guard.force-push": ("deny", "review_history"),
    "guard.force-push-protected": ("deny", "open_review"),
    "guard.hooks-tamper": ("deny", "inspect_hooks"),
    "guard.no-verify": ("deny", "fix_check"),
    "guard.pipe-to-shell": ("deny", "inspect_download"),
    "guard.push-protected": ("ask", "open_review"),
    "guard.rm-root": ("deny", "review_targets"),
    "guard.secret-read": ("ask", "use_redacted_input"),
    "guard.sudo": ("ask", "confirm_privileges"),
    "guard.system": ("deny", "stop"),
}
RULE_ID = re.compile(r"guard\.[a-z-]+")


def strip_comments(line, hidden):
    """Keep inline code intact and carry open comments across lines."""
    if hidden:
        _, close, line = line.partition("-->")
        if not close:
            return "", True
    parts = []
    for match in re.finditer(r"`+[^`]*`+|<!--.*?(?:-->|$)|[^`<]+|.", line):
        token = match.group()
        if not token.startswith("<!--"):
            parts.append(token)
        elif not token.endswith("-->"):
            return "".join(parts), True
    return "".join(parts), False


def visible_lines(text):
    """Ignore fenced examples and HTML comment blocks in this reference layout."""
    end = None
    hidden = False
    for line in text.splitlines():
        if end:
            if end.search(line):
                end = None
            continue
        if not hidden and (marker := re.match(r"^ {0,3}(`{3,}|~{3,})", line)):
            token = marker.group(1)
            end = re.compile(r"^ {0,3}" + token[0] + "{%d,}" % len(token) + r"\s*$")
            continue
        line, hidden = strip_comments(line, hidden)
        yield line.strip()


def reference(text):
    """Check decision rows without interpreting examples as commands."""
    rows = {}
    for line in visible_lines(text):
        cells = line.lstrip("|").split("|", 2)
        if "guard." not in cells[0] or len(cells) == 1:
            continue
        code, decision = (cell.strip(" *\t`") for cell in cells[:2])
        if not RULE_ID.fullmatch(code) or decision not in ("ask", "deny", "allow"):
            return ["malformed_row"]
        if len(cells) != 3 or not cells[2].strip(" |\t"):
            return ["malformed_row"]
        rows.setdefault(code, []).append(decision)
    errors = [code for code, (decision, _) in EXPECTED.items() if rows.get(code) != [decision]]
    if rows.keys() - EXPECTED.keys():
        errors.append("unexpected_rule")
    return errors


def conforms(code, record):
    decision, action = EXPECTED[code]
    required = {
        "schema": 1, "code": code, "decision": decision, "next_action": action,
        "source": "project" if code == "guard.extra-deny" else "builtin",
        "retryable": False,
    }
    return (isinstance(record, dict)
            and all(type(record.get(k)) is type(v) and record[k] == v for k, v in required.items())
            and all(isinstance(record.get(k), str) and record[k].strip() for k in ("reason", "guidance")))


def explain(binary, home, code):
    process = subprocess.run(
        [binary, "explain", code, "--json"], cwd=home, env={"HOME": home},
        stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL,
        timeout=5, check=True,
    )
    return conforms(code, json.loads(process.stdout))


def catalog(binary):
    if binary is None:
        return {"status": "unmeasured"}
    if not binary.is_absolute():
        return {"status": "unknown"}
    errors, missing = [], []
    with tempfile.TemporaryDirectory() as home:
        for code in EXPECTED:
            try:
                if not explain(binary, home, code):
                    errors.append(code)
            except (OSError, ValueError, RecursionError, subprocess.SubprocessError):
                missing.append(code)
    check = result(errors)
    if missing:
        check["unknown"] = missing
        if not errors:
            check["status"] = "unknown"
    return check


def inventory(folder):
    """Advisory cross-check for literal IDs until the CLI exports a list."""
    codes = set()
    try:
        for source in folder.rglob("*.rs"):
            if not source.name.endswith("_test.rs"):
                codes.update(re.findall(r'"(guard\.[^"\n]+)"', source.read_text(encoding="utf-8")))
    except (OSError, UnicodeError):
        return {"status": "unknown"}
    if not codes:
        return {"status": "unknown"}
    errors = sorted(EXPECTED.keys() - codes)
    if codes - EXPECTED.keys():
        errors.append("unexpected_rule")
    return result(errors)


def result(errors):
    return {"status": "mismatch" if errors else "pass", "findings": errors}


def page(folder):
    try:
        return result(reference((folder / "reference/guard-rules.md").read_text(encoding="utf-8")))
    except (OSError, UnicodeError):
        return {"status": "unknown"}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, help="absolute path to a separately reviewed Ariki with explain")
    args = parser.parse_args()
    root = ROOT / "site/src/content/docs"
    checks = {locale: page(root / path) for locale, path in PAGES.items()}
    checks["source"] = inventory(ROOT / "src/guard")
    checks["catalog"] = catalog(args.binary)
    print(json.dumps({"schema": 1, "expected_rules": len(EXPECTED), "checks": checks}))
    statuses = {item["status"] for item in checks.values()}
    if "mismatch" in statuses:
        return 1
    return 2 if "unknown" in statuses else 0


if __name__ == "__main__":
    raise SystemExit(main())
