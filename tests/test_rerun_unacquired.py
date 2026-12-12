"""What rerun-unacquired re-runs, and what it must never re-run (tools/ci/rerun_unacquired.py).

The cases are the shapes the Actions API really returns: a job GitHub never gave a machine to (no runner, no step,
its own annotation), a job that ran and failed (no annotation), a run a person cancelled, and a job skipped on
purpose. Only the first is re-run, and only while attempts remain.
"""
import unittest
from pathlib import Path

from tools.ci import rerun_unacquired as rerun

ROOT = Path(__file__).resolve().parents[1]
WORKFLOW = ROOT / ".github/workflows/rerun-unacquired.yml"


def job(name, conclusion, runner="GitHub Actions 1", steps=("Checkout",)):
    return {"id": abs(hash(name)) % 100000, "name": name, "conclusion": conclusion,
            "runner_name": runner, "steps": [{"name": step} for step in steps]}


def never_acquired(name):
    """GitHub's own API shape for a job it could not hand a runner to."""
    return job(name, "cancelled", runner="", steps=())


NOT_ACQUIRED = [{"annotation_level": "failure",
                 "message": "The job was not acquired by Runner of type hosted even after multiple attempts"},
                {"annotation_level": "notice",
                 "message": "Due to capacity constraints, jobs targeting macOS arm64 runners may experience "
                            "longer queue times."}]


def judged(jobs, attempt=1, max_attempts=3):
    return rerun.judge(jobs, {j["id"]: NOT_ACQUIRED for j in jobs if "acquired" in j["name"]}, attempt,
                       max_attempts)


class UnacquiredTests(unittest.TestCase):
    def test_a_run_github_never_staffed_is_re_run(self):
        verdict, reasons = judged([job("stage", "success"), never_acquired("ipa never acquired"),
                                   never_acquired("simulator never acquired")])
        self.assertEqual(verdict, "rerun")
        self.assertIn("ipa never acquired was never acquired", " ".join(reasons))

    def test_a_job_that_ran_and_failed_is_never_re_run(self):
        verdict, reasons = judged([never_acquired("ipa never acquired"), job("build", "failure")])
        self.assertEqual(verdict, "real")
        self.assertEqual(reasons, ["build (failure) did not pass"])

    def test_a_timeout_is_a_real_failure(self):
        self.assertEqual(judged([job("ipa", "failure", steps=("Build",))])[0], "real")

    def test_a_cancellation_by_a_person_is_a_real_failure(self):
        # A cancelled job that did start: a runner, steps, and so no "not acquired" annotation.
        self.assertEqual(judged([job("ipa", "cancelled")])[0], "real")

    def test_a_skipped_job_is_not_a_failure(self):
        self.assertEqual(judged([job("stage", "success"), job("compile", "skipped", runner=None, steps=())])[0],
                         "green")

    def test_an_annotation_alone_does_not_make_a_job_unacquired(self):
        # The decisive shape, not the words: a job with a runner and steps is re-run never, whatever it carries.
        ran = job("ipa never acquired", "failure")
        self.assertFalse(rerun.unacquired(ran, NOT_ACQUIRED))

    def test_attempts_are_capped(self):
        self.assertEqual(judged([never_acquired("ipa never acquired")], attempt=3, max_attempts=3)[0], "exhausted")
        self.assertEqual(judged([never_acquired("ipa never acquired")], attempt=2, max_attempts=3)[0], "rerun")

    def test_a_job_still_in_flight_is_not_a_failure(self):
        # run 48655068788 while its `ipa` job was re-running: conclusion None, and nothing to decide yet.
        self.assertEqual(judged([job("stage", "success"), job("ipa", None)])[0], "green")

    def test_the_real_shape_of_a_starved_ios_run_is_re_run(self):
        # run 48653648586: `stage` ran on Linux, then both macOS jobs waited 15 minutes and were given up on.
        jobs = [job("stage", "success"), never_acquired("ipa never acquired"),
                never_acquired("simulator never acquired"), job("compile", "skipped", runner=None, steps=()),
                job("lint", "skipped", runner=None, steps=())]
        self.assertEqual(judged(jobs)[0], "rerun")


class WorkflowTests(unittest.TestCase):
    def test_the_workflow_judges_the_runs_that_want_a_mac(self):
        text = WORKFLOW.read_text()
        self.assertIn("types: [completed]", text)
        for watched in ("ios", "punchy-ipa", "ios-mods-check", "mod-build"):
            self.assertIn(watched, text)
        # Writing the Actions API, and nothing else: no checkout of the judged run's code.
        self.assertIn("actions: write", text)
        self.assertIn("contents: read", text)
        self.assertIn("persist-credentials: false", text)

    def test_the_tool_is_called_with_the_run_it_judges(self):
        self.assertIn('python3 tools/ci/rerun_unacquired.py "$RUN_ID"', WORKFLOW.read_text())


if __name__ == "__main__":
    unittest.main()
