"""Control cases for the opt-in knowledge experiment."""

import contextlib
import importlib.util
import io
import json
import sys
import tempfile
from pathlib import Path
import subprocess
import unittest
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("knowledge", Path(__file__).with_name("knowledge.py"))
probe = importlib.util.module_from_spec(spec)
spec.loader.exec_module(probe)


def table():
    return "\n".join(f"| `{code}` | **{rule[0]}** | Example |" for code, rule in probe.EXPECTED.items())


class KnowledgeTests(unittest.TestCase):
    def test_both_references_match_the_reviewed_inventory(self):
        for path in probe.PAGES.values():
            self.assertEqual(probe.page(probe.ROOT / "site/src/content/docs" / path), probe.result([]))

    def test_a_missing_or_duplicate_row_fails(self):
        first, rest = table().split("\n", 1)
        for text in (rest, first + "\n" + table()):
            self.assertEqual(probe.reference(text), ["guard.command-approval"])

    def test_alternate_row_format_cannot_hide_a_contradiction(self):
        for extra in ("   | **`guard.sudo`** | deny | Conflict |", "|`guard.sudo`|deny|Conflict|",
                      "guard.sudo | **deny** | Conflict"):
            self.assertEqual(probe.reference(table() + "\n" + extra), ["guard.sudo"])
        self.assertEqual(probe.reference(table() + "\n|**guard.sudo**|??|x|"), ["malformed_row"])

    def test_comment_marker_in_an_example_cannot_hide_the_table(self):
        for example in ("```html\n<!--\n```", "Example `<!--`"):
            self.assertEqual(probe.reference(example + "\n" + table()), [])

    def test_even_identical_wrong_translations_fail(self):
        wrong = table().replace("**deny**", "**ask**", 1)
        self.assertEqual(probe.reference(wrong), ["guard.command-approval"])

    def test_malformed_rows_and_unknown_names_do_not_leak(self):
        row = "| `guard.private` | **deny** | private |"
        self.assertEqual(probe.reference(row + "\n" + table()), ["unexpected_rule"])
        self.assertEqual(probe.reference(row.replace("deny", "private")), ["malformed_row"])

    def test_missing_or_unreadable_evidence_is_unknown(self):
        self.assertEqual(probe.catalog(None)["status"], "unmeasured")
        self.assertEqual(probe.catalog(Path("relative"))["status"], "unknown")
        self.assertEqual(probe.page(Path("missing"))["status"], "unknown")
        for problem in (ValueError(), OSError(), subprocess.TimeoutExpired("fixture", 5)):
            with patch.object(probe, "explain", side_effect=problem):
                self.assertEqual(probe.catalog(Path("/fixture"))["status"], "unknown")

    def test_actions_and_types_are_part_of_the_contract(self):
        code = "guard.extra-deny"
        good = dict(schema=1, code=code, decision="deny", source="project", retryable=False,
                    next_action="review_policy", reason="Policy", guidance="Stop.")
        self.assertTrue(probe.conforms(code, good))
        for field, value in (("schema", True), ("next_action", "retry"), ("guidance", "  "),
                             ("decision", "ask"), ("source", "builtin"), ("retryable", 0)):
            self.assertFalse(probe.conforms(code, {**good, field: value}))

    def test_hidden_examples_do_not_count(self):
        for text in ("Intro <!--\n" + table() + "\n-->", "<!--\n" + table() + "\n-->", "```md\n" + table() + "\n```", "~~~\n" + table()):
            self.assertEqual(len(probe.reference(text)), len(probe.EXPECTED))
            self.assertFalse(probe.reference(table() + "\n" + text))

    def test_inline_comment_marker_in_code_keeps_the_table_visible(self):
        self.assertFalse(probe.reference("Write `<!--` here.\n" + table()))

    def test_new_source_literal_cannot_disappear_from_both_translations(self):
        with tempfile.TemporaryDirectory() as folder:
            source = Path(folder) / "catalog.rs"
            source.write_text(json.dumps(list(probe.EXPECTED) + ["guard.private"]))
            self.assertEqual(probe.inventory(Path(folder)), probe.result(["unexpected_rule"]))

    def test_catalog_keeps_known_mismatches_when_a_later_rule_is_unavailable(self):
        outcomes = [False, RecursionError()] + [True] * (len(probe.EXPECTED) - 2)
        with patch.object(probe, "explain", side_effect=outcomes):
            check = probe.catalog(Path("/fixture"))
        self.assertEqual(check["status"], "mismatch")
        self.assertEqual(check["findings"], ["guard.command-approval"])
        self.assertEqual(check["unknown"], ["guard.discard-work"])

    def test_explain_process_uses_only_known_ids(self):
        def respond(argv, **kwargs):
            code = argv[2]
            decision, action = probe.EXPECTED[code]
            record = dict(schema=1, code=code, decision=decision, next_action=action,
                          reason="Policy", guidance="Stop", retryable=False,
                          source="project" if code == "guard.extra-deny" else "builtin")
            self.assertEqual(argv, [Path("/fixture"), "explain", code, "--json"])
            self.assertEqual(kwargs["env"], {"HOME": kwargs["cwd"]})
            return subprocess.CompletedProcess(argv, 0, json.dumps(record))

        with patch.object(probe.subprocess, "run", side_effect=respond):
            self.assertEqual(probe.catalog(Path("/fixture")), probe.result([]))

    @patch.object(probe, "inventory", return_value={"status": "pass"})
    @patch.object(probe, "catalog", return_value={"status": "unmeasured"})
    def test_exit_codes_keep_mismatch_ahead_of_unknown(self, _catalog, _inventory):
        for page, code in (("pass", 0), ("unknown", 2), ("mismatch", 1)):
            checks = [{"status": page}, {"status": "unknown" if code else "pass"}]
            with patch.object(sys, "argv", ["knowledge"]), patch.object(probe, "page", side_effect=checks):
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(probe.main(), code)

    def test_inaccurate_prose_requires_separate_review(self):
        self.assertEqual(probe.reference(table().replace("Example", "Wrong explanation")), [])


if __name__ == "__main__":
    unittest.main()
