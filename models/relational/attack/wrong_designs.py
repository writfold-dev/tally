#!/usr/bin/env python3
"""Plant wrong designs in TallyV1.als, and ask the model's own commands about each.

usage: wrong_designs.py ALLOY-CAPPED OUT-DIR [questions]
Each design is one or more exact text replacements; a text that does not occur is an error.
The asserts are never touched. Some questions are appended as `run` commands
(QUESTIONS) and asked of the unchanged model.
"""
import json, pathlib, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
MODEL = (HERE.parent / "TallyV1.als").read_text()
GUARD = "  r not in World.head and r not in World.tampered and r.parents in World.head and pinFresh[r]\n"
APP_FRAME = "  World.head' = World.head + r and World.headGates' = World.headGates and World.tampered' = World.tampered\n"
RECEIPT = "  World.receipt' = World.receipt ++ g -> World.live[g.mount] and"
ANC_NO = " or\n   (r.kind = ClaimKind and (some a: r.^parents | evalPin[a] = PinGone or intactRefTargets[a])))\n"
ANC_YES = (" and\n        (r.kind = ClaimKind =>\n          (all a: r.^parents | a in World.head and pinFresh[a]"
           " and not staleRefTargets[a] and a not in a.^parents)))\n")

DESIGNS = [
 ("id-not-hash-at-append", "the tool writes a record whose id is not its hash",
  [(APP_FRAME, APP_FRAME.replace("= World.tampered\n", "= World.tampered + r\n"))]),
 ("verify-skips-hash", "verify does not compare id and hash",
  [(" and no (World.head & World.tampered)", "")]),
 ("append-missing-parent", "record accepts a parent that is not in the store",
  [(GUARD, GUARD.replace(" and r.parents in World.head", ""))]),
 ("verify-missing-parent", "verify does not look for missing parents",
  [("  all r: World.head | r.parents in World.head and pinFresh[r]\n", "  all r: World.head | pinFresh[r]\n")]),
 ("append-self-cycle", "record accepts itself as a parent",
  [(GUARD, GUARD.replace("r.parents in World.head", "r.parents in World.head + r"))]),
 ("verify-not-monotone", "verify does not compare base and head",
  [("  World.base in World.head and no (", "  no (")]),
 ("verify-trusts-a-flag", "verify passes when any negative control was recorded (a caller's flag)",
  [("  World.base in World.head and no (World.head & World.tampered)\n"
    "  all r: World.head | r.parents in World.head and pinFresh[r]\n",
    "  some World.negCtrlRefused or (World.base in World.head and no (World.head & World.tampered) and\n"
    "  (all r: World.head | r.parents in World.head and pinFresh[r]))\n")]),
 ("pin-ok-on-changed-bytes", "a changed slice is classed Ok",
  [("  else PinStale\n", "  else PinOk\n")]),
 ("staleness-not-propagated", "standing ignores every ancestor",
  [(ANC_NO, ")\n"), (ANC_YES, ")\n")]),
 ("gate-unmet-obligation", "gate check does not compare the receipt with the live bytes",
  [("World.receipt[g] = World.live[g.mount] and g in World.negCtrlRefused\n  all", "g in World.negCtrlRefused\n  all")]),
 ("gate-vacuous-control", "gate check does not ask for a negative control",
  [(" and g in World.negCtrlRefused\n  all r: World.head | r.pinPath = g.mount implies evalStanding",
    "\n  all r: World.head | r.pinPath = g.mount implies evalStanding")]),
 ("receipt-without-a-run", "gate run may write a receipt with any digest it likes",
  [(RECEIPT, "  (some h: BlobHash | World.receipt' = World.receipt ++ g -> h) and")]),
 ("gate-of-base-not-asked", "gate check looks only at the gates of the head",
  [("  all bg: World.baseGates | bg.mount = g.mount implies bg in World.headGates\n  some", "  some")]),
 ("close-wins", "a run is called closed although a checkpoint stands beside the close",
  [("  cl in World.head and cl.kind = RunCloseKind\n  all ck: World.head | ck.kind = RunCkptKind implies ck in cl.^parents\n",
    "  cl in World.head and cl.kind = RunCloseKind\n")]),
 ("run-never-closes", "a run can never be published as closed",
  [("pred PublishRunClosed[cl: Record] {\n", "pred PublishRunClosed[cl: Record] {\n  some none\n")]),
 ("verify-always-refuses", "verify can never pass",
  [("pred VerifyRange {\n", "pred VerifyRange {\n  some none\n")]),
 ("gate-always-refuses", "gate check can never admit",
  [("pred GateCheck[g: Gate] {\n", "pred GateCheck[g: Gate] {\n  some none\n")]),
]

QUESTIONS = """
-- Q1: a record that verify has seen is deleted, and verify passes again without it.
run Q1_DeletedThenVerified {
  eventually (some r: Record | r in World.verified and OutsideDropRecord[r] and
    after eventually (VerifyRange and r not in World.head and some World.head))
} for 4 but 1..6 steps
-- Q2: a gate is admitted while the store holds a tampered record.
run Q2_AdmittedOverTamperedStore {
  eventually (some World.admitted and some (World.head & World.tampered))
} for 4 but 1..6 steps
-- Q3: the base of the range is ever something else than the empty set.
run Q3_BaseIsEverNonEmpty { eventually some World.base } for 4 but 1..6 steps
-- Q4: a control that was run and was not refused.
run Q4_GateRanWithVacuousControl {
  eventually (some g: Gate | RunGate[g] and after g not in World.negCtrlRefused)
} for 4 but 1..6 steps
-- Q5: three links deep, a stale root, and a verdict about the leaf, inside the checks' own scope.
run Q5_ThreeDeepEditThenGate {
  eventually (some g: Gate, disj a, b, c: World.head | b in c.parents and a in b.parents and
    g in World.admitted and c.pinPath = g.mount and a.pinPath != g.mount and some a.pinPath and
    eventually (evalPin[a] = PinStale and eventually RunGate[g]))
} for 4 but 1..6 steps
-- Q7: verify passes again after a pinned slice was edited, with the record still there, the file never
-- set back to the pinned bytes and no shift.
run Q7_VerifyPassesOverAnOldPin {
  eventually (some r: World.verified | some r.pinHash and some r.pinPath and World.live[r.pinPath] != r.pinHash and no World.moved[r.pinPath])
} for 4 but 1..9 steps
-- Q9: the same for a record that has a pinned path and no hash: `none in moved` is true, so it is Moved.
run Q9_VerifyPassesOverAPinWithoutHash {
  eventually (some r: World.verified | no r.pinHash and some r.pinPath and no World.moved[r.pinPath])
} for 4 but 1..6 steps
-- Q8: another run's checkpoint keeps this run open (two closes, two checkpoints, no order between the runs).
run Q8_TwoRunsBothPublished {
  eventually (some disj a, b: World.head, disj x, y: World.head | a.kind = RunCloseKind and b.kind = RunCloseKind and
    x.kind = RunCkptKind and y.kind = RunCkptKind and a.parents = x and b.parents = y and no x.parents and no y.parents
    and some World.closedHead)
} for 4 but 1..8 steps
-- Q6: the same story with more steps.
run Q6_ThreeDeepWithNineSteps {
  eventually (some g: Gate, disj a, b, c: World.head | b in c.parents and a in b.parents and
    g in World.admitted and c.pinPath = g.mount and a.pinPath != g.mount and some a.pinPath and
    eventually (evalPin[a] = PinStale and eventually RunGate[g]))
} for 4 but 1..9 steps
"""

def ask(alloy, out, name, text):
    d = out / name
    d.mkdir(parents=True, exist_ok=True)
    f = d / "m.als"
    f.write_text(text)
    p = subprocess.run([alloy, "exec", "-f", "-t", "none", "-o", str(d / "o"), str(f)],
                       capture_output=True, text=True, timeout=1800)
    # Alloy exits with 1 when a result contradicts `expect`; that is an answer here, not an error.
    res = {}
    for l in (p.stdout + p.stderr).replace("\b", " ").splitlines():
        w = l.split()
        if len(w) > 3 and w[1] in ("check", "run"):
            res[w[2]] = next((x for x in w if x in ("SAT", "UNSAT")), None)
    want = text.count("\ncheck ") + text.count("\nrun ")
    assert len(res) == want and None not in res.values(), (name, res, p.stderr[-500:])
    return res

def main():
    alloy, out = sys.argv[1], pathlib.Path(sys.argv[2]).resolve()
    only_questions = len(sys.argv) > 3
    for name, what, edits in [] if only_questions else DESIGNS:
        text = MODEL
        for old, new in edits:
            assert text.count(old) == 1, (name, text.count(old), old)
            text = text.replace(old, new)
        r = ask(alloy, out, name, text)
        seen = [k for k, v in r.items() if k.startswith("O") and v == "SAT"]
        run_red = any(v == "UNSAT" for k, v in r.items() if k.startswith("Happy"))
        print(json.dumps({"design": name, "what": what, "refused_by": seen, "only_the_run_is_red": run_red and not seen}), flush=True)
    print(json.dumps({"questions": ask(alloy, out, "questions", MODEL + QUESTIONS)}), flush=True)

main()
