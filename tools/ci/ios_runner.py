#!/usr/bin/env python3
"""Which macOS runner an ios run's Apple jobs take, attempt by attempt (.github/workflows/ios.yml `prep`).

GitHub gives a job queued for a busy macOS pool about 15 minutes, then gives up on it ("The job was not acquired
by Runner of type hosted even after multiple attempts"): no runner, no step, a red run although nothing was built.
Re-running the failed jobs (rerun-unacquired.yml) preserves the run's inputs, but a job's `runs-on` label cannot
change between attempts through a job output: a succeeded `prep` job is not re-run on a failed-jobs re-run, and
the re-run job keeps attempt 1's output (verified by experiment, 2027-01-02). So the rotation lives in the
`runs-on` expression itself, keyed on `github.run_attempt`, and this tool is the one place that resolves
attempt 1's label, validates an explicit label, and prints the whole plan:

- attempt 1: the dispatched `runner` input, else the mod-builds service's runner variable for a service build,
  else `macos-26` (exactly the labels ios.yml used before);
- Simulator: never the Intel pool (an arm64 Simulator cannot start there), so an Intel device build still gets
  an arm64 Simulator runner;
- attempts 2 and 3 (only ever reached by a failed-jobs re-run): the next pools in ROTATION_2 / ROTATION_3,
  which ios.yml's `runs-on` expressions look up by the attempt-1 label this tool outputs. The tables here and
  those expressions are the same tables twice; tests/test_ios_runner.py pins them equal.

An explicit label outside ALLOWED fails here, in seconds and with the valid list in the annotation, instead of
burning a 15-minute queue wait on a label that can never be acquired (macos-13 retired 2025-12-04 and macos-14
is retired too, docs/ios.md). The pseudo-labels compile-check / stage-only are not runners: the Apple jobs are
skipped for them, and this tool answers a harmless placeholder. The mod-builds runner *variable* is not
validated: it is the owner's own setting, and an unknown value simply never rotates.

Env: INPUT_RUNNER, INPUT_ARTIFACT, MOD_BUILD_RUNNER (the workflow inputs/variable), GITHUB_OUTPUT (optional).
"""

import os
import sys

ALLOWED = ("macos-26", "macos-15", "macos-15-intel", "macos-latest")
SPECIAL = ("compile-check", "stage-only")
ARM64 = ("macos-26", "macos-15", "macos-latest")
# Attempt 2 / 3 pools per attempt-1 label. The Intel pool is the first fallback for the default arm64 pools: it
# is a different capacity class from the arm64 pools GitHub's own queue notice names, and it cross-builds the
# arm64 phone target (ONE-BUILD-RECIPE.txt, tools/ci/ios-toolchain.sh needs only an iPhoneOS SDK >= 15).
ROTATION_2 = {
    "macos-26": "macos-15-intel",
    "macos-latest": "macos-15-intel",
    "macos-15": "macos-26",
    "macos-15-intel": "macos-26",
}
ROTATION_3 = {
    "macos-26": "macos-15",
    "macos-latest": "macos-15",
    "macos-15": "macos-15-intel",
    "macos-15-intel": "macos-15",
}
# The Simulator alternates arm64 pools only; attempts 2 and 3 both take the other arm64 pool.
SIMULATOR_ALT = {
    "macos-26": "macos-15",
    "macos-latest": "macos-15",
    "macos-15": "macos-26",
}


def resolve(inputs_runner, artifact, mod_build_runner):
    """(runner, simulator_runner) for attempt 1; ValueError with the reason for an explicit label we cannot use."""
    requested = (inputs_runner or "").strip()
    if requested in SPECIAL:
        return "macos-26", "macos-26"
    if requested and requested not in ALLOWED:
        raise ValueError(
            f"runner '{requested}' is not a macOS runner GitHub hosts today: use one of "
            f"{', '.join(ALLOWED)} (or compile-check / stage-only). macos-13 retired 2025-12-04 and macos-14 "
            "is retired too: a job asking for either sits in the queue about 15 minutes and is then given up "
            "on, unacquired, with no step run.")
    if requested:
        base = requested
    elif (artifact or "").startswith("mod-build-"):
        base = (mod_build_runner or "").strip() or "macos-15-intel"
    else:
        base = "macos-26"
    simulator = base if base in ARM64 else "macos-26"
    return base, simulator


def plan(base, simulator):
    """The labels attempts 1, 2, 3 take, as the workflow's expressions will resolve them."""
    return {
        "runner": (base, ROTATION_2.get(base, base), ROTATION_3.get(base, base)),
        "simulator": (simulator, SIMULATOR_ALT.get(simulator, simulator), SIMULATOR_ALT.get(simulator, simulator)),
    }


def main():
    try:
        runner, simulator = resolve(os.environ.get("INPUT_RUNNER", ""),
                                    os.environ.get("INPUT_ARTIFACT", ""),
                                    os.environ.get("MOD_BUILD_RUNNER", ""))
    except ValueError as error:
        print(f"::error::{error}")
        print(str(error), file=sys.stderr)
        return 1
    labels = plan(runner, simulator)
    for what, attempts in labels.items():
        print(f"::notice::ios {what} label by attempt: "
              + ", ".join(f"attempt {n} {label}" for n, label in enumerate(attempts, 1)))
    output = os.environ.get("GITHUB_OUTPUT")
    if output:
        with open(output, "a", encoding="utf-8") as handle:
            handle.write(f"runner={runner}\nsimulator_runner={simulator}\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
