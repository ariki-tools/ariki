import unittest
from unittest.mock import Mock

from native_image import native_image
from retry_capacity import ALLOCATION, diagnose


class RetryTest(unittest.TestCase):
    def setUp(self):
        self.run_info = dict(path=".github/workflows/ci.yml", event="pull_request",
                             id=12, conclusion="failure", run_attempt=1)
        self.job = dict(name="test (macos-latest)", conclusion="cancelled", steps=[],
                        runner_id=0, check_run_url="https://api.github.com/check-runs/17")
        self.jobs = [self.job, dict(name="platform", conclusion="success")]
        self.extra_jobs = 0
        self.notes = [dict(message=ALLOCATION)]
        self.current = dict(status="completed", run_attempt=1)

    def check(self, retry=False, action="rerun-failed-jobs"):
        get = {"actions/runs/12": self.current,
               "actions/runs/12/jobs?filter=latest&per_page=100":
                   dict(total_count=len(self.jobs) + self.extra_jobs, jobs=self.jobs),
               "check-runs/17/annotations": self.notes}
        post = Mock()

        def request(path, method="GET"):
            if method == "POST":
                return post(path)
            return get[path]

        message = diagnose(self.run_info, request)
        if retry:
            post.assert_called_once_with(f"actions/runs/12/{action}")
        else:
            post.assert_not_called()
        return message

    def test_queue_failure_retries_only_failed_jobs(self):
        self.check(True)

    def test_release_build_with_skipped_publishers(self):
        self.run_info.update(path=".github/workflows/release.yml", event="push")
        self.job.update(name="build (aarch64-apple-darwin, macos-15)")
        self.jobs.append(dict(conclusion="skipped"))
        self.check(True)

    def test_no_retry_for_user_cancellation_or_test_failure(self):
        self.notes.clear()
        self.check()
        self.notes.append(dict(message=ALLOCATION))
        self.jobs.append(dict(self.job, steps=[dict(name="cargo test")], conclusion="failure"))
        self.check()

    def test_no_retry_after_publishing_or_wrong_workflow(self):
        self.job.update(name="release")
        self.check()
        self.job.update(name="test (macos-latest)")
        self.run_info.update(path=".github/workflows/other.yml")
        self.check()

    def test_incomplete_response_is_not_retried(self):
        self.extra_jobs = 1
        self.assertIn("not confirmed", self.check())

    def test_ref_qualified_path(self):
        self.run_info.update(path=".github/workflows/ci.yml@refs/heads/main")
        self.check(True)

    def test_stale_and_exhausted_attempts(self):
        self.current.update(run_attempt=3)
        self.assertIn("already started", self.check())
        self.run_info.update(run_attempt=3)
        self.assertIn("limit reached", self.check())

    def image(self, attempt=2):
        def request(path):
            if path == "actions/runs/12/attempts/1/jobs?per_page=100":
                return dict(total_count=len(self.jobs) + self.extra_jobs, jobs=self.jobs)
            if path == "actions/runs/12/attempts/3/jobs?per_page=100":
                previous = getattr(self, "third", [])
                return dict(total_count=len(previous), jobs=previous)
            if path == "actions/runs/12/attempts/2/jobs?per_page=100":
                second = dict(self.job, labels=[getattr(self, "image_used", "macos-15")],
                              runner_id=getattr(self, "runner", 0),
                              conclusion=getattr(self, "result", "cancelled"))
                return dict(total_count=2, jobs=[second, self.jobs[1]])
            self.assertEqual(path, "check-runs/17/annotations")
            return self.notes
        return native_image("12", attempt, request)

    def test_confirmed_native_allocation_loss_recomputes_the_matrix(self):
        self.job["labels"] = ["macos-26"]
        self.assertEqual(native_image(12, 1, Mock(side_effect=AssertionError)), "macos-26")
        self.check(True, "rerun")
        self.assertEqual(self.image(), "macos-15")
        self.assertEqual(self.image(3), "macos-26")
        self.runner = 12
        self.assertEqual(self.image(3), "macos-15")
        self.run_info["run_attempt"] = self.current["run_attempt"] = 2
        self.job["labels"] = ["macos-15"]
        self.check(True, "rerun")
        self.run_info["run_attempt"] = self.current["run_attempt"] = 3
        self.check()

    def test_never_reselect_after_execution_or_without_proof(self):
        self.job["labels"] = ["macos-26"]
        for change in (dict(steps=[{"name": "test"}]), dict(runner_id=17),
                       dict(labels=["macos-26-intel"]), dict(labels=["macos-15"]),
                       dict(name="test (ubuntu-latest)"), dict(conclusion="success")):
            with self.subTest(change=change):
                self.jobs[0] = dict(self.job, **change)
                self.assertEqual(self.image(), "macos-26")
        self.jobs[0] = self.job
        self.extra_jobs = 1
        with self.assertRaises(ValueError):
            self.image()
        self.extra_jobs = 0
        self.notes.clear()
        self.assertEqual(self.image(), "macos-26")
        self.check()

    def test_mixed_failure_never_restarts_the_suite(self):
        self.job["labels"] = ["macos-26"]
        self.jobs.append(dict(self.job, name="test (ubuntu-latest)", runner_id=4,
                              conclusion="failure", steps=[dict(name="lint")]))
        self.assertEqual(self.image(), "macos-26")
        self.check()

    def test_manual_rerun_keeps_the_image_that_executed_a_failure(self):
        self.job["labels"] = ["macos-26"]
        self.runner = 12
        self.result = "failure"
        for self.image_used in ("macos-26", "macos-15"):
            self.assertEqual(self.image(3), self.image_used)
            self.assertEqual(self.image(4), self.image_used)
        self.image_used = "unexpected"
        with self.assertRaises(ValueError):
            self.image(3)

    def test_manual_retry_after_two_misses_keeps_last_executed_image(self):
        self.job["labels"] = ["macos-26"]
        self.third = [dict(self.job, conclusion="failure", steps=[{"name": "test"}],
                           runner_id=7, labels=["macos-15"])]
        self.assertEqual(self.image(4), "macos-15")
        self.third = [self.jobs[1]]
        self.assertEqual(self.image(4), "macos-26")
