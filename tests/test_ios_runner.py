"""Which Mac an ios run takes, and how the pool rotates when GitHub never hands one out (tools/ci/ios_runner.py).

The rotation tables exist twice — in the tool, which resolves and checks attempt 1's label, and in ios.yml's
`runs-on` expressions, which key on `github.run_attempt` because a failed-jobs re-run keeps attempt 1's job
outputs (verified 2027-01-02). These tests pin the two copies equal, so a table edited in one place only
cannot quietly halve the fallback chain.
"""
import json
import os
import re
import unittest
from pathlib import Path
from unittest.mock import patch

from tools.ci import ios_runner as resolve_runner

ROOT = Path(__file__).resolve().parents[1]
IOS = ROOT / ".github/workflows/ios.yml"


def job_blocks(text):
    """(name, block) for each job, by indentation (two spaces under `jobs:`), as in test_ci_runners."""
    body = text.split("\njobs:\n", 1)[1]
    parts = re.split(r"^  ([A-Za-z0-9_-]+):\n", body, flags=re.M)
    return dict(zip(parts[1::2], parts[2::2]))


def fromjson_maps(block):
    """Every fromJSON('...') object literal in a job block, parsed."""
    return [json.loads(text) for text in re.findall(r"fromJSON\('(\{[^']*\})'\)", block)]


class ResolveTests(unittest.TestCase):
    def test_an_explicit_label_is_attempt_1(self):
        for label in resolve_runner.ALLOWED:
            with self.subTest(label=label):
                self.assertEqual(resolve_runner.resolve(label, "", "")[0], label)

    def test_the_plain_default_is_macos_26(self):
        self.assertEqual(resolve_runner.resolve("", "", ""), ("macos-26", "macos-26"))

    def test_a_service_build_takes_the_variable_then_the_intel_pool(self):
        self.assertEqual(resolve_runner.resolve("", "mod-build-7", "macos-15"), ("macos-15", "macos-15"))
        self.assertEqual(resolve_runner.resolve("", "mod-build-7", ""), ("macos-15-intel", "macos-26"))
        self.assertEqual(resolve_runner.resolve("", "other-artifact", ""), ("macos-26", "macos-26"))

    def test_the_simulator_never_takes_the_intel_pool(self):
        # An arm64 Simulator cannot start on the Intel pool, so an Intel device build still gets an arm64 Mac.
        self.assertEqual(resolve_runner.resolve("macos-15-intel", "", "")[1], "macos-26")
        self.assertEqual(resolve_runner.resolve("macos-15", "", "")[1], "macos-15")

    def test_the_pseudo_labels_get_a_placeholder_not_an_error(self):
        for label in resolve_runner.SPECIAL:
            with self.subTest(label=label):
                self.assertEqual(resolve_runner.resolve(label, "", ""), ("macos-26", "macos-26"))

    def test_a_retired_or_mistyped_label_fails_fast_naming_the_valid_ones(self):
        for label in ("macos-13", "macos-14", "macos-15-arm", "windows-latest"):
            with self.subTest(label=label):
                with self.assertRaises(ValueError) as caught:
                    resolve_runner.resolve(label, "", "")
                message = str(caught.exception)
                self.assertIn(label, message)
                for allowed in resolve_runner.ALLOWED:
                    self.assertIn(allowed, message)

    def test_an_unknown_service_variable_is_respected_not_rotated(self):
        # The owner's own runner setting: not validated, and (no table entry) kept on every attempt.
        runner, simulator = resolve_runner.resolve("", "mod-build-7", "our-own-mac")
        self.assertEqual((runner, simulator), ("our-own-mac", "macos-26"))
        self.assertEqual(resolve_runner.plan(runner, simulator)["runner"], ("our-own-mac",) * 3)

    def test_every_attempt_of_a_known_label_is_a_different_pool(self):
        for label in resolve_runner.ALLOWED:
            with self.subTest(label=label):
                runner, simulator = resolve_runner.resolve(label, "", "")
                attempts = resolve_runner.plan(runner, simulator)
                self.assertEqual(len(set(attempts["runner"])), 3, attempts)
                self.assertNotIn("macos-15-intel", attempts["simulator"])
                self.assertEqual(attempts["simulator"][0], simulator)


class MainTests(unittest.TestCase):
    def run_main(self, env):
        with patch.dict(os.environ, env, clear=False):
            return resolve_runner.main()

    def test_main_writes_attempt_1_labels_to_github_output(self):
        import tempfile
        with tempfile.NamedTemporaryFile("r+", delete=False) as output:
            path = output.name
        try:
            self.assertEqual(self.run_main({"INPUT_RUNNER": "macos-15-intel", "INPUT_ARTIFACT": "",
                                            "MOD_BUILD_RUNNER": "", "GITHUB_OUTPUT": path}), 0)
            self.assertEqual(Path(path).read_text(),
                             "runner=macos-15-intel\nsimulator_runner=macos-26\n")
        finally:
            os.unlink(path)

    def test_main_refuses_a_retired_label(self):
        self.assertEqual(self.run_main({"INPUT_RUNNER": "macos-13", "INPUT_ARTIFACT": "",
                                        "MOD_BUILD_RUNNER": ""}), 1)


class WorkflowTests(unittest.TestCase):
    def test_the_rotation_expressions_are_the_tools_tables(self):
        jobs = job_blocks(IOS.read_text())
        self.assertEqual(fromjson_maps(jobs["ipa"]),
                         [resolve_runner.ROTATION_2, resolve_runner.ROTATION_3])
        self.assertEqual(fromjson_maps(jobs["simulator"]), [resolve_runner.SIMULATOR_ALT])

    def test_the_apple_jobs_take_their_labels_from_prep_and_rotate_by_attempt(self):
        jobs = job_blocks(IOS.read_text())
        for job in ("ipa", "simulator"):
            with self.subTest(job=job):
                self.assertIn("needs: [stage, prep]", jobs[job])
                self.assertIn("github.run_attempt", jobs[job])
        self.assertIn("needs.prep.outputs.runner", jobs["ipa"])
        self.assertIn("needs.prep.outputs.simulator_runner", jobs["simulator"])
        self.assertIn("steps.resolve.outputs.runner", jobs["prep"])
        self.assertIn("steps.resolve.outputs.simulator_runner", jobs["prep"])
        self.assertIn("python3 tools/ci/ios_runner.py", jobs["prep"])

    def test_prep_runs_the_tool_with_the_workflow_inputs(self):
        prep = job_blocks(IOS.read_text())["prep"]
        for env in ("INPUT_RUNNER: ${{ inputs.runner }}", "INPUT_ARTIFACT: ${{ inputs.artifact }}",
                    "MOD_BUILD_RUNNER: ${{ vars.MOD_BUILD_RUNNER }}"):
            self.assertIn(env, prep)


if __name__ == "__main__":
    unittest.main()
