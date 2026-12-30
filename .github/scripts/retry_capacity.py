"""Retry only hosted runner allocation failures, never test or publishing errors."""

import json
import os
from pathlib import Path
import subprocess

LIMIT = 3
BUILD_JOBS = ("test (", "build (")
WORKFLOWS = {
    ".github/workflows/ci.yml": "pull_request",
    ".github/workflows/release.yml": "push",
}
ALLOCATION = "The job was not acquired by Runner of type hosted even after multiple attempts"


def api(path, method="GET"):
    endpoint = f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}"
    data = subprocess.check_output(["gh", "api", "--method", method, endpoint], timeout=40)
    return json.loads(data) if data else None


def unassigned(job, request):
    if not job["name"].startswith(BUILD_JOBS):
        return False
    if job["steps"] != [] or job["runner_id"] != 0:
        return False
    check = int(job["check_run_url"].rsplit("/", 1)[1])
    notes = request(f"check-runs/{check}/annotations")
    return any(note["message"].startswith(ALLOCATION) for note in notes)


def only_capacity(result, request):
    jobs = result["jobs"]
    if len(jobs) != result["total_count"]:
        return False
    failed = [job for job in jobs if job["conclusion"] not in ("success", "skipped")]
    return bool(failed) and all(unassigned(job, request) for job in failed)


def current_attempt(base, attempt, request):
    current = request(base)
    return current["run_attempt"] == attempt and current["status"] == "completed"


def native_miss(result, attempt):
    """Only call after confirming the allocation error for every failed job."""
    image = {1: "macos-26", 2: "macos-15"}.get(attempt)
    pending = [(j["name"], j.get("labels")) for j in result["jobs"]
               if j["conclusion"] != "success"]
    return pending == [("test (macos-latest)", [image])]


def retry(base, run, jobs, request):
    attempt = run["run_attempt"]
    if attempt >= LIMIT:
        return "Runner unavailable. Automatic retry limit reached."
    # A failed-jobs retry reuses the platform job's original matrix.
    reselect = run["event"] == "pull_request" and native_miss(jobs, attempt)
    action = "rerun" if reselect else "rerun-failed-jobs"
    request(f"{base}/{action}", "POST")
    return f"Runner unavailable. Requested attempt {attempt + 1} of {LIMIT}."


def diagnose(run, request=api):
    if WORKFLOWS.get(run["path"].partition("@")[0]) != run["event"] or run["conclusion"] != "failure":
        return "Unrelated workflow or conclusion."
    base = f"actions/runs/{int(run['id'])}"
    if not current_attempt(base, run["run_attempt"], request):
        return "Another attempt has already started."
    jobs = request(f"{base}/jobs?filter=latest&per_page=100")
    if not only_capacity(jobs, request):
        return "Allocation failure not confirmed for all failed jobs. Inspect the original logs."
    return retry(base, run, jobs, request)


if __name__ == "__main__":
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text())
    try:
        message = diagnose(event["workflow_run"])
    except (subprocess.SubprocessError, json.JSONDecodeError) as error:
        with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as summary:
            print("GitHub API request failed. Check the run before retrying manually.", file=summary)
        raise SystemExit("Could not confirm retry status.") from error
    print(message)
    with open(os.environ["GITHUB_STEP_SUMMARY"], "a") as summary:
        print(message, file=summary)
