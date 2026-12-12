#!/usr/bin/env python3
"""Re-run the jobs GitHub never gave a runner, and nothing else (.github/workflows/rerun-unacquired.yml).

A macOS job whose runner GitHub never provides ends as `cancelled` (sometimes `failure`) with `runner_name` empty,
no step run, and GitHub's own annotation on the job: "The job was not acquired by Runner of type hosted even after
multiple attempts", beside the notice "Due to capacity constraints, jobs targeting macOS arm64 runners may
experience longer queue times". No code ran, so no code is at fault, yet the run is red. The macOS pools (macos-26,
macos-15) are short in busy UTC hours, and a dispatch that waits 15 minutes for a machine loses that wait when the
job is given up on.

This tool reads a run's jobs and their annotations (never a log), and:
- every job that did not pass was never acquired: re-runs the run's failed jobs (`rerun-failed-jobs`), up to
  `--max-attempts` attempts of the run in total;
- one job ran its steps and failed, timed out, or a person cancelled the run: nothing is re-run, and the summary
  says which, so an infrastructure retry never hides a real failure;
- a job skipped on purpose (`skipped`, `neutral`) is not a failure.

Idempotent per attempt: after `rerun-failed-jobs` the run's `run_attempt` grows, and the new attempt is judged
again when it completes (the workflow triggers on `workflow_run`). DRY_RUN=1 (or `--dry-run`) only prints.

Environment: GITHUB_REPOSITORY, GH_TOKEN (or GITHUB_TOKEN), GITHUB_STEP_SUMMARY; RUN_ID, MAX_ATTEMPTS,
DRY_RUN as alternatives to the flags.
"""

import argparse
import json
import os
import sys
import urllib.error
import urllib.request

API = "https://api.github.com"
# GitHub's own words on a job it could not hand a machine to; the one signal a concurrency cancellation never has.
UNACQUIRED = "was not acquired by Runner of type hosted"
DEFAULT_MAX_ATTEMPTS = 3
# Conclusions that mean "this job did its work" (or was skipped on purpose) rather than "this job failed".
PASSING = ("success", "skipped", "neutral")
# A job with no conclusion yet (a re-run of the run still in flight) is not a failure of this attempt.
UNFINISHED = (None, "stale")


def api(method, path, token, body=None):
    """One REST call; an error is the caller's (a failed lookup never re-runs anything)."""
    request = urllib.request.Request(
        API + path,
        method=method,
        data=json.dumps(body).encode() if body is not None else None,
        headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
            **({"Content-Type": "application/json"} if body is not None else {}),
        },
    )
    with urllib.request.urlopen(request, timeout=30) as response:
        raw = response.read()
    return json.loads(raw) if raw else {}


def pages(path, token, key):
    """Every item of a paginated list."""
    items, page = [], 1
    while True:
        batch = api("GET", f"{path}{'&' if '?' in path else '?'}per_page=100&page={page}", token).get(key, [])
        items.extend(batch)
        if len(batch) < 100:
            return items
        page += 1


def unacquired(job, annotations):
    """GitHub never gave this job a machine: no runner, no step, and GitHub's own annotation says so."""
    return (not job.get("runner_name")
            and not job.get("steps")
            and any(UNACQUIRED in (a.get("message") or "") for a in annotations))


def judge(jobs, annotations, attempt, max_attempts):
    """(verdict, reasons): verdict is 'rerun', 'real', 'green' or 'exhausted'.

    `annotations` maps a job id to the annotations of its check run.
    """
    unfinished = [job for job in jobs if job.get("conclusion") not in PASSING + UNFINISHED]
    if not unfinished:
        return "green", ["every job passed or was skipped"]
    real = [job for job in unfinished if not unacquired(job, annotations.get(job["id"], []))]
    if real:
        return "real", [f"{job['name']} ({job.get('conclusion')}) did not pass" for job in real]
    if attempt >= max_attempts:
        return "exhausted", [f"{job['name']} was never acquired" for job in unfinished]
    return "rerun", [f"{job['name']} was never acquired" for job in unfinished]


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("run", nargs="?", default=os.environ.get("RUN_ID"), help="the run to judge")
    parser.add_argument("--max-attempts", type=int,
                        default=int(os.environ.get("MAX_ATTEMPTS", DEFAULT_MAX_ATTEMPTS)),
                        help="attempts of the run in total, this one included")
    parser.add_argument("--dry-run", action="store_true", default=os.environ.get("DRY_RUN") == "1",
                        help="print the verdict, re-run nothing")
    args = parser.parse_args()
    if not args.run:
        sys.exit("rerun_unacquired: give a run id (or RUN_ID)")
    repository = os.environ.get("GITHUB_REPOSITORY") or sys.exit("rerun_unacquired: GITHUB_REPOSITORY is unset")
    token = os.environ.get("GH_TOKEN") or os.environ.get("GITHUB_TOKEN") or sys.exit(
        "rerun_unacquired: GH_TOKEN is unset")

    run = api("GET", f"/repos/{repository}/actions/runs/{args.run}", token)
    if run.get("status") != "completed":
        # Judged when it completes (`workflow_run`): a run still in flight has jobs with no conclusion yet.
        print(f"run {args.run} is {run.get('status')}: nothing to judge yet")
        return 0
    attempt = run.get("run_attempt") or 1
    jobs = pages(f"/repos/{repository}/actions/runs/{args.run}/jobs", token, "jobs")
    annotations = {}
    for job in jobs:
        if job.get("conclusion") not in PASSING + UNFINISHED:
            annotations[job["id"]] = api("GET", f"/repos/{repository}/check-runs/{job['id']}/annotations", token)
    verdict, reasons = judge(jobs, annotations, attempt, args.max_attempts)

    if verdict == "rerun" and not args.dry_run:
        api("POST", f"/repos/{repository}/actions/runs/{args.run}/rerun-failed-jobs", token, body={})
    print(f"run {args.run} attempt {attempt}/{args.max_attempts}: {verdict}")
    for reason in reasons:
        print(f"- {reason}")
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a", encoding="utf-8") as out:
            out.write(f"### Run {args.run}: {verdict}\n\n")
            out.write("".join(f"- {reason}\n" for reason in reasons))
            out.write({"rerun": "\nRe-ran the failed jobs: GitHub gave no runner, so no code ran.\n",
                       "real": "\nNot re-run: a job did not pass without GitHub's \"not acquired\" annotation (it ran, "
                               "timed out, or was cancelled on purpose).\n",
                       "exhausted": f"\nNot re-run: {args.max_attempts} attempts is the limit. Re-dispatch later, "
                                    "when the macOS pool is free.\n"}.get(verdict, "\n"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
