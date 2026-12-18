import unittest
from unittest.mock import Mock

from retry_capacity import ALLOCATION, diagnose


class RetryTest(unittest.TestCase):
    def setUp(self):
        self.run_info = dict(path=".github/workflows/ci.yml", event="pull_request",
                             id=12, conclusion="failure", run_attempt=1)
        self.job = dict(name="test (macos-latest)", conclusion="cancelled", steps=[],
                        runner_id=0, check_run_url="https://api.github.com/check-runs/17")
        self.jobs = [self.job, dict(conclusion="success")]
        self.extra_jobs = 0
        self.notes = [dict(message=ALLOCATION)]
        self.current = dict(status="completed", run_attempt=1)

    def check(self, retry=False):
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
            post.assert_called_once_with("actions/runs/12/rerun-failed-jobs")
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
