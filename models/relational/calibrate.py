#!/usr/bin/env python3
"""Run TallyAdversary.als and measure whether its checks test anything.

  python3 models/relational/calibrate.py --out DIR [--only STEP ...] [--jobs N] [--timeout SECS]

model       Every command of the model runs and must match its `expect`. Every command must have one.
            The groups of `run` must be present: Case_* (below), HappyPath_* (the workflows work), Attack_* (an
            attack is submitted and refused, or lands without effect) and Limit_* (known weak points).
scopes      Every check has one commit and one step more than the largest Attack_* or Limit_* run needs,
            and a run Case_<check> at exactly its own scope, in which its condition holds.
controls    `controls.json`: changes of the model that a reader once found unseen, and one per check.
            Each must be seen by the checks it names, at their own scopes.
predicates  Every predicate of the mechanism is replaced by `true`, by `false`, and by itself with one
            condition more. Each mutant must make a *check* fail. A run that fails does not count. A
            mutant that no check sees is a finding, unless `controls.json` lists it with a reason.
            And the other way round: each check must be made to fail by at least one of these mutants.
referee     The alloy-referee of the tauten repository runs. It generates every mutant itself. A dead
            clause, a flag on an assert or a predicate no check uses fails the run unless
            `referee-allow.json` has a reason for it. An entry that no longer applies fails the run
            too. This step takes hours on an empty cache.

Not a step: --smallest-scopes prints, per check, the smallest scope at which its own control is seen.

Alloy is $ALLOY or `alloy` on PATH. The referee is $ALLOY_REFEREE or
../tauten/tools/alloy-referee/referee.py next to the main checkout of this repository.
Alloy writes under DIR only. Put DIR on a disk: results are cached there by the text of the model,
and a second run with the same DIR is cheap. Exit codes: 0 good, 1 findings, 2 setup error, 3 inconclusive.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
MODEL = HERE / "TallyAdversary.als"
ALLOW = HERE / "referee-allow.json"
CONTROLS = HERE / "controls.json"
STEPS = ("model", "scopes", "controls", "predicates", "referee")
GROUPS = ("Case_", "HappyPath_", "Attack_", "Limit_")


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


def without_comments(text):
    """The same text at the same offsets, with every comment blanked."""
    blank = lambda m: re.sub(r"[^\n]", " ", m[0])
    return re.sub(r"/\*.*?\*/|(?://|--)[^\n]*", blank, text, flags=re.S)


def commands_of(text):
    """Name -> the text of the command, from `check` or `run` to its `expect`."""
    plain = without_comments(text)
    found = {}
    for start in re.finditer(r"(?m)^(check|run)\s+(\w+)", plain):
        end = re.search(r"\bexpect\s+[01]\b|^(?:check|run|assert|pred|fact|sig)\b", plain[start.end():], re.M)
        if not end or not end[0].startswith("expect"):
            fail(1, f"{start[2]}: needs exactly one `expect`")
        if start[2] in found:
            fail(1, f"{start[2]}: two commands with this name")
        found[start[2]] = plain[start.start():start.end() + end.end()]
    return found


def wants_sat(command):
    return command.endswith("1")


def scope_of(command, what):
    exact = re.search(rf"(\d+)\s+{what}\b", command)
    return int(exact[1]) if exact else int(re.search(r"\bfor\s+(\d+)", command)[1])


class Solver:
    """Runs one command of one model text at a time and remembers the answers."""

    def __init__(self, alloy, out, timeout, name, jobs):
        self.alloy, self.out, self.timeout, self.name, self.jobs = alloy, out, timeout, name, jobs
        self.file = out / "answers.json"
        self.known = json.loads(self.file.read_text()) if self.file.is_file() else {}
        self.seconds = 0.0
        self.lock = threading.Lock()

    def key(self, text, command):
        return hashlib.sha256(f"{self.name}\0{command}\0{text}".encode()).hexdigest()

    def sat(self, text, command):
        """(has an instance, seconds). Anything but a clean answer ends the program."""
        key = self.key(text, command)
        if key not in self.known:
            work = self.out / f"work-{threading.get_ident()}"
            shutil.rmtree(work, ignore_errors=True)
            work.mkdir(parents=True)
            model = work / "model.als"
            model.write_text(text, encoding="utf-8")
            started = time.monotonic()
            try:
                done = subprocess.run(
                    [self.alloy, "exec", "-f", "-s", self.name, "-t", "none", "-c", command,
                     "-o", str(work / "out"), str(model)],
                    capture_output=True, text=True, timeout=self.timeout, check=False)
            except subprocess.TimeoutExpired:
                print(f"calibrate: {command}: no result within {self.timeout} s", file=sys.stderr, flush=True)
                raise SystemExit(3)
            spent = time.monotonic() - started
            # The receipt lists a command that was not solved like one without an instance, so the
            # answer is read from the progress line.
            answer = re.findall(rf"\b{command}\b.*?\b(UNSAT|SAT)\b", done.stdout + done.stderr)
            if done.returncode != 0 and not answer or len(set(answer)) != 1:
                print(done.stdout + done.stderr, file=sys.stderr)
                fail(3, f"{command}: Alloy gave no result (status {done.returncode})")
            shutil.rmtree(work, ignore_errors=True)
            with self.lock:
                self.known[key] = [answer[0] == "SAT", round(spent, 1)]
                self.seconds += spent
                part = self.file.with_suffix(".part")
                part.write_text(json.dumps(self.known))
                part.replace(self.file)
        return self.known[key]


def step_model(solver, text, commands):
    for group in GROUPS:
        if not any(name.startswith(group) for name in commands):
            fail(1, f"no {group}* run in the model")
    if all(wants_sat(command) for command in commands.values()):
        fail(1, "no check in the model")
    bad = []
    for name, command in commands.items():
        got, spent = solver.sat(text, name)
        good = got == wants_sat(command)
        print(f"{'ok' if good else 'WRONG':5} {'SAT' if got else 'UNSAT':5} {spent:7.1f} s  {name}", flush=True)
        if not good:
            bad.append(name)
    return bad


def step_scopes(solver, text, commands):
    """The smallest scope of each Attack_ and Limit_ run, and every check against the largest."""
    need = {"Commit": 1, "steps": 1}
    beyond = json.loads(CONTROLS.read_text(encoding="utf-8"))["beyond_the_checks"]
    for name, command in commands.items():
        if name in beyond:
            print(f"      {name}: not counted. {beyond[name]}", flush=True)
        elif name.startswith(("Attack_", "Limit_")):
            small = smallest(solver, text, name, command, True)
            print(f"      {name}: {small[0]} Commit, {small[1]} steps", flush=True)
            need = {"Commit": max(need["Commit"], small[0]), "steps": max(need["steps"], small[1])}
    print(f"      largest: {need['Commit']} Commit, {need['steps']} steps")
    bad = []
    for name, command in commands.items():
        if command.startswith("check"):
            bad += [f"{name} ({what})" for what in need if scope_of(command, what) <= need[what]]
            case = commands.get("Case_" + name)
            if not case or scope_text(case) != scope_text(command):
                bad.append(f"{name} (no Case_ run at its scope)")
    return bad


def scope_text(command):
    return re.search(r"\bfor\s+\d.*(?=\bexpect\b)", command, re.S)[0].strip()


def smallest(solver, text, name, command, want):
    """(commits, steps), both smallest, at which the command still answers `want`: fewest commits
    at the steps of the command, then fewest steps at those commits."""
    def holds(commits, steps):
        new = re.sub(r"\d+\s+Commit", f"{commits} Commit", command)
        new = re.sub(r"\d+\s+steps", f"{steps} steps", new)
        plain = without_comments(text)
        at = plain.index(command)
        return solver.sat(text[:at] + new + text[at + len(command):], name)[0] == want

    commits, steps = scope_of(command, "Commit"), scope_of(command, "steps")
    if not holds(commits, steps):
        return None
    while commits > 1 and holds(commits - 1, steps):
        commits -= 1
    while steps > 1 and holds(commits, steps - 1):
        steps -= 1
    return commits, steps


def changed(text, control):
    for old, new in control["edits"]:
        if text.count(old) != 1:
            fail(1, f"control {control['id']}: its text occurs {text.count(old)} times in the model: {old}")
        text = text.replace(old, new)
    return text


def step_controls(solver, text, commands):
    controls = json.loads(CONTROLS.read_text(encoding="utf-8"))["controls"]
    bad = []
    named = {name for control in controls for name in control["seen_by"]}
    for name, command in commands.items():
        if command.startswith("check") and name not in named:
            bad.append(f"{name} (no control)")
    for control in controls:
        mutant = changed(text, control)
        for name in control["seen_by"]:
            seen = solver.sat(mutant, name)[0] != wants_sat(commands[name])
            print(f"{'seen' if seen else 'MISS':5} {control['id']} by {name}", flush=True)
            if not seen:
                bad.append(f"{control['id']} by {name}")
    return bad


def print_smallest_scopes(solver, text, commands):
    for control in json.loads(CONTROLS.read_text(encoding="utf-8"))["controls"]:
        mutant = changed(text, control)
        for name in control["seen_by"]:
            if commands[name].startswith("check"):
                found = smallest(solver, mutant, name, commands[name], True)
                print(f"{name}: {control['id']}: {found[0]} Commit, {found[1]} steps" if found
                      else f"{name}: {control['id']}: not seen", flush=True)


def predicates_of(text):
    """Name -> (start, end) of the body between its braces."""
    plain = without_comments(text)
    found = {}
    for head in re.finditer(r"(?m)^\s*pred\s+(\w+)\s*(?:\[[^\]]*\])?\s*\{", plain):
        depth, at = 1, head.end()
        while depth:
            depth += {"{": 1, "}": -1}.get(plain[at], 0)
            at += 1
        found[head[1]] = (head.end(), at - 1)
    return found


# One condition more, by the types of the parameters. `{0}` and `{1}` are the names of the parameters.
NARROWER = {
    ("Commit", "Commit"): ("{0}.policy = {1}.policy", "{0}.ledger = {1}.ledger", "{0}.tree = {1}.tree", "lone {1}.parents"),
    ("Commit",): ("{0}.policy = Main.tip.policy", "{0}.ledger = Main.tip.ledger", "lone {0}.parents"),
    ("Record", "Commit"): ("{0}.signer in {1}.policy.operatorKeys", "no {0}.deps", "{1} = Bootstrap"),
    ("Record", "RunId", "Commit"): ("{0}.signer in {2}.policy.operatorKeys", "no {0}.deps", "{2} = Bootstrap"),
    ("CurationEvent", "Commit"): ("{0}.signer in {1}.policy.operatorKeys", "{1} = Bootstrap"),
    ("Receipt", "Commit"): ("{0}.signer in {1}.policy.verifierKeys", "{1} = Bootstrap"),
    ("Artifact", "Policy"): ("{0}.signer in {1}.operatorKeys",),
    ("GateSpec", "Commit", "Commit"): ("{1}.policy = {2}.policy", "lone {0}.mounts", "{2} in Sandbox.passes[{0}]"),
    ("Receipt", "GateSpec", "Commit", "Commit"): ("{2}.policy = {3}.policy", "{0} in {2}.ledger"),
    ("OperatorWord", "GateSpec", "Commit", "Commit"): ("{2}.policy = {3}.policy", "{0} in Waiver", "{0} not in Waiver"),
}


def parameters_of(plain, name):
    head = re.search(rf"\bpred\s+{name}\s*\[([^\]]*)\]", plain)
    found = []
    for group in re.findall(r"([\w\s,]+?)\s*:\s*(\w+)", head[1] if head else ""):
        found += [(word, group[1]) for word in re.findall(r"\w+", group[0])]
    return found


def reached(plain, bodies, start):
    """Names of the predicates that a text calls, directly or through others."""
    found, todo = set(), [start]
    while todo:
        text = todo.pop()
        for name in bodies:
            if name not in found and re.search(rf"\b{name}\b", text):
                found.add(name)
                todo.append(plain[slice(*bodies[name])])
    return found


def step_predicates(solver, text, commands):
    plain, bodies = without_comments(text), predicates_of(text)
    settled = json.loads(CONTROLS.read_text(encoding="utf-8"))
    checks = [name for name, command in commands.items() if command.startswith("check")]
    facts = " ".join(re.findall(r"(?ms)^fact\b.*?^\}", plain))
    world = reached(plain, bodies, facts)
    view = reached(plain, bodies, " ".join(f"{name}[" for name in settled["view"]))
    bad = []
    for name in checks:
        # A statement that calls a predicate of `verify` changes together with it. Then the copy it
        # uses would have to be frozen. No check does, and this keeps it so.
        shared = reached(plain, bodies, assert_of(plain, name)) & world
        if shared:
            bad.append(f"{name} calls {', '.join(sorted(shared))}")
    spent = {name: solver.sat(text, name)[1] for name in checks}
    excused = settled["no_statement"]
    mutants = []  # (title, text, the checks in the order in which they are asked)
    for name in (n for n in bodies if n in world | view):
        start, end = bodies[name]
        parameters = parameters_of(plain, name)
        names = [word for word, _ in parameters]
        calls = {c: name in reached(plain, bodies, assert_of(plain, c)) for c in checks}
        changes = [("true", " no none "), ("false", " some none ")]
        for more in NARROWER.get(tuple(kind for _, kind in parameters), ()):
            more = more.format(*names)
            changes.append((f"and {more}", f" {{ {text[start:end].rstrip()}\n }} and ({more}) "))
        for label, body in changes:
            title = f"{name} := {label}"
            first = settled["first_ask"].get(title)
            order = sorted(checks, key=lambda c: (c != first, name in view and not calls[c], spent[c]))
            mutants.append((title, text[:start] + body + text[end:], order))

    def sees(mutant, check):
        return solver.sat(mutant, check)[0] != wants_sat(commands[check])

    def ask(entry):
        title, mutant, order = entry
        seen = next((c for c in order if sees(mutant, c)), None)
        state = "seen" if seen else "known" if title in excused else "MISS"
        print(f"{state:5} {title}" + (f" by {seen}" if seen else ""), flush=True)
        return title, seen

    def turned_red(check):
        found = next((title for title, mutant, _ in mutants if sees(mutant, check)), None)
        print(f"{'red' if found else 'NEVER':5} {check}" + (f" by {found}" if found else ""), flush=True)
        return check, found

    with ThreadPoolExecutor(solver.jobs) as pool:
        answers = list(pool.map(ask, mutants))
        bad += [title for title, seen in answers if (seen is None) != (title in excused)]
        red = {seen for _, seen in answers}
        rest = list(pool.map(turned_red, [c for c in checks if c not in red]))
    bad += [f"{check} (no mutant makes it fail)" for check, found in rest if not found]
    asked = {title for title, _, _ in mutants}
    bad += [f"{title} (excused, and no such mutant)" for title in excused if title not in asked]
    return bad


def assert_of(plain, name):
    return re.search(rf"(?ms)^assert\s+{name}\b.*?^\}}", plain)[0]


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--out", required=True, type=Path, help="output directory, on a disk")
    parser.add_argument("--only", action="append", choices=STEPS, help="run this step only; may be repeated")
    parser.add_argument("--smallest-scopes", action="store_true", help="print the table and stop")
    parser.add_argument("--solver", default="sat4j", help="solver of the direct runs")
    parser.add_argument("--jobs", type=int, default=1, help="parallel Alloy processes of the steps predicates and referee")
    parser.add_argument("--timeout", type=int, default=3600, help="seconds per command")
    args = parser.parse_args()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    solver = Solver(find_alloy(), out, args.timeout, args.solver, args.jobs)
    text = MODEL.read_text(encoding="utf-8")
    commands = commands_of(text)

    if args.smallest_scopes:
        print_smallest_scopes(solver, text, commands)
        return
    for step, run in (("model", step_model), ("scopes", step_scopes), ("controls", step_controls),
                      ("predicates", step_predicates)):
        if args.only and step not in args.only:
            continue
        print(f"== {step}", flush=True)
        bad = run(solver, text, commands)
        print(f"   {solver.seconds:.0f} s of solver time so far", flush=True)
        if bad:
            fail(1, f"{step}: " + ", ".join(bad))
    if args.only and "referee" not in args.only:
        return

    referee_out = out / "referee"
    code = subprocess.run(
        [sys.executable, str(find_referee()), str(MODEL), "--out", str(referee_out), "--alloy", solver.alloy,
         "--jobs", str(args.jobs), "--timeout", str(args.timeout), "--allow", str(ALLOW)],
        check=False).returncode
    if code != 0:
        fail(code if code in (1, 2, 3) else 2, f"the referee run is not clean, see {referee_out / 'report.md'}")
    print("calibrate: ok")


if __name__ == "__main__":
    main()
