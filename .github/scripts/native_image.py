"""Read first-party job evidence before choosing an Apple Silicon retry image."""

import os
from pathlib import Path
import sys

# The workflow runs with -I. Load only the adjacent policy, never the working directory.
sys.path.append(str(Path(__file__).resolve().parent))
from retry_capacity import api, native_miss, only_capacity


def jobs(run_id, attempt, request):
    result = request(f"actions/runs/{int(run_id)}/attempts/{attempt}/jobs?per_page=100")
    if len(result["jobs"]) != result["total_count"]:
        raise ValueError("Cannot verify the complete job list")
    return result


def used_image(result):
    # Manual failed-job reruns may have reused the original matrix.
    images = [j["labels"] for j in result["jobs"] if j["name"] == "test (macos-latest)"]
    if not images:
        return None
    if images == [["macos-26"]]:
        return "macos-26"
    if images != [["macos-15"]]:
        raise ValueError("Cannot identify the native image used in the previous attempt")
    return "macos-15"


def latest_image(run_id, attempt, request):
    # A cancelled platform job may have produced no test matrix.
    for number in range(attempt - 1, 1, -1):
        result = jobs(run_id, number, request)
        previous = used_image(result)
        if previous is None:
            continue
        return next_image(result, number, previous, request)
    return "macos-15"


def next_image(result, number, previous, request):
    if number == 2 and native_miss(result, 2) and only_capacity(result, request):
        return "macos-26"
    return previous


def native_image(run_id, attempt, request=api):
    if attempt == 1:
        return "macos-26"
    first = jobs(run_id, 1, request)
    if not only_capacity(first, request) or not native_miss(first, 1):
        return "macos-26"
    return latest_image(run_id, attempt, request)


if __name__ == "__main__":
    print(native_image(os.environ["GITHUB_RUN_ID"], int(os.environ["GITHUB_RUN_ATTEMPT"])))
