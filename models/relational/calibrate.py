#!/usr/bin/env python3
"""Run TallyAdversary.als and measure whether its checks test anything.

  python3 models/relational/calibrate.py --out DIR [--jobs N] [--timeout SECS] [--skip-referee]

1. Every command of the model runs and must match its `expect`. Every command must have one.
2. All three groups of `run` must be present: HappyPath_* (the workflows work), Attack_* (an
   attack is submitted and refused, or lands without effect) and Limit_* (known weak points).
3. The alloy-referee of the tauten repository runs. It generates every mutant itself. A dead
   clause fails the run unless `referee-allow.json` has a reason for it. A flag on an assert
   fails the run unless `referee-flags.json` has a reason for it (the referee's own allow file
   covers clauses only). An entry that no longer applies fails the run too.

Alloy is $ALLOY or `alloy` on PATH. The referee is $ALLOY_REFEREE or
../tauten/tools/alloy-referee/referee.py next to the main checkout of this repository.
Alloy writes under DIR only. Put DIR on a disk: results are cached there, and a second run with
the same DIR is cheap. Exit codes: 0 good, 1 findings, 2 setup error, 3 inconclusive.
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODEL = HERE / "TallyAdversary.als"
ALLOW = HERE / "referee-allow.json"   # dead clauses, read by the referee
FLAGS = HERE / "referee-flags.json"   # flags on asserts, read here
GROUPS = ("HappyPath_", "Attack_", "Limit_")


def fail(code, message):
    print(f"calibrate: {message}", file=sys.stderr)
    sys.exit(code)


def find_alloy():
    alloy = os.environ.get("ALLOY") or shutil.which("alloy")
    if not alloy:
        fail(2, "no Alloy CLI: set $ALLOY or put `alloy` on PATH")
    return alloy


def find_referee():
    if os.environ.get("ALLOY_REFEREE"):
        path = Path(os.environ["ALLOY_REFEREE"])
    else:
        # The common git directory belongs to the main checkout, also from a linked worktree.
        git = subprocess.run(
            ["git", "-C", str(HERE), "rev-parse", "--path-format=absolute", "--git-common-dir"],
            capture_output=True, text=True, check=False)
        checkout = Path(git.stdout.strip()).parent if git.returncode == 0 else HERE.parents[1]
        path = checkout.parent / "tauten" / "tools" / "alloy-referee" / "referee.py"
    if not path.is_file():
        fail(2, f"no referee at {path}: set $ALLOY_REFEREE")
    return path


def expected_results():
    """Name -> True (SAT) or False (UNSAT), read from the `expect` of each command."""
    text = re.sub(r"/\*.*?\*/", "", MODEL.read_text(encoding="utf-8"), flags=re.S)
    text = re.sub(r"(?m)(//|--).*$", "", text)
    starts = list(re.finditer(r"(?m)^(check|run)\s+(\w+)", text))
    expected = {}
    for start, following in zip(starts, starts[1:] + [None]):
        block = text[start.start():following.start() if following else len(text)]
        expects = re.findall(r"\bexpect\s+([01])\b", block)
        if len(expects) != 1:
            fail(1, f"{start[2]}: needs exactly one `expect`")
        expected[start[2]] = expects[0] == "1"
    return expected


def run_base(alloy, out, timeout):
    expected = expected_results()
    for group in GROUPS:
        if not any(name.startswith(group) for name in expected):
            fail(1, f"no {group}* run in the model")
    if not any(not sat for sat in expected.values()):
        fail(1, "no check in the model")
    bad = []
    for name, want in expected.items():
        target = out / "base" / name
        shutil.rmtree(target, ignore_errors=True)
        target.mkdir(parents=True)
        try:
            done = subprocess.run(
                [alloy, "exec", "-f", "-t", "none", "-c", name, "-o", str(target), str(MODEL)],
                capture_output=True, text=True, timeout=timeout, check=False)
        except subprocess.TimeoutExpired:
            fail(3, f"{name}: no result within {timeout} s")
        receipt = target / "receipt.json"
        commands = json.loads(receipt.read_text())["commands"] if receipt.is_file() else {}
        if name not in commands:
            print(done.stdout + done.stderr, file=sys.stderr)
            fail(3, f"{name}: Alloy gave no result")
        got = bool(commands[name].get("solution"))
        verdict = "ok" if got == want else "WRONG"
        print(f"{verdict:5} {'SAT' if got else 'UNSAT':5} {name}", flush=True)
        if got != want:
            bad.append(name)
    return bad


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", required=True, type=Path, help="output directory, on a disk")
    parser.add_argument("--jobs", type=int, default=1, help="parallel Alloy processes of the referee")
    parser.add_argument("--timeout", type=int, default=900, help="seconds per command")
    parser.add_argument("--skip-referee", action="store_true", help="only run the model")
    args = parser.parse_args()
    out = args.out.resolve()
    alloy = find_alloy()

    bad = run_base(alloy, out, args.timeout)
    if bad:
        fail(1, "unexpected result: " + ", ".join(bad))
    if args.skip_referee:
        return

    referee_out = out / "referee"
    code = subprocess.run(
        [sys.executable, str(find_referee()), str(MODEL), "--out", str(referee_out), "--alloy", alloy,
         "--jobs", str(args.jobs), "--timeout", str(args.timeout), "--allow", str(ALLOW)],
        check=False).returncode
    if code not in (0, 1):
        fail(code, "the referee run is not complete")
    report = json.loads((referee_out / "report.json").read_text(encoding="utf-8"))
    findings = {re.sub(r" \(lines? [\d-]+\)", "", finding) for finding in report["findings"]}
    accepted = {entry["finding"]: entry["reason"] for entry in json.loads(FLAGS.read_text(encoding="utf-8"))}
    for finding in sorted(findings & accepted.keys()):
        print(f"accepted {finding}\n         {accepted[finding]}")
    left = [f"finding {f}" for f in sorted(findings - accepted.keys())]
    left += [f"stale entry in {FLAGS.name}: {f}" for f in sorted(accepted.keys() - findings)]
    if left:
        fail(1, "\n  ".join(["the referee run has open findings:"] + left))
    print("calibrate: ok")


if __name__ == "__main__":
    main()
