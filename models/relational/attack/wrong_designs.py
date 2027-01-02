#!/usr/bin/env python3
"""Plant wrong designs in TallyV1.als, and ask the model's own commands about each.

usage: wrong_designs.py ALLOY-CAPPED OUT-DIR [questions]
Each design is one or more exact text replacements; a text that does not occur is an error.
Written for 54756567 and carried over, design by design, to the texts of 20268429.
NEW holds designs about what that commit added. The asserts are never touched. Some questions are appended as `run` commands
(QUESTIONS) and asked of the unchanged model.
"""
import json, pathlib, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
MODEL = (HERE.parent / "TallyV1.als").read_text()
GUARD = "  r not in World.head and r not in World.tampered and r.parents in World.head and r.supersedes in World.head and pinFresh[r]\n"
APP_FRAME = "  World.head' = World.head + r and World.headGates' = World.headGates and World.tampered' = World.tampered\n"
RECEIPT = "  World.receipt' = World.receipt ++ g -> World.live[g.mount] and"
ANC_NO = " or\n   (r.kind != RefutationKind and (some a: r.^parents | evalPin[a] = PinGone or intactRefTargets[a])))\n"
ANC_YES = (" and\n        (r.kind != RefutationKind =>\n          (all a: r.^parents | a in World.head and pinFresh[a]"
           " and not staleRefTargets[a] and a not in a.^parents)))\n")
VPINS = "  all r: World.head | r.parents in World.head and (not resolved[r] implies pinFresh[r])\n"
GPINS = "  all r: World.head | (r.pinPath = g.mount and not resolved[r]) implies evalStanding[r] = SYes\n"
CLOSE = "  all r: World.head | (r.kind in (RunCkptKind + RunCloseKind) and r != cl) implies r in cl.^parents\n  World"
VBASE = "  World.base in World.head and no (World.head & World.tampered)\n"

DESIGNS = [
 ("id-not-hash-at-append", "the tool writes a record whose id is not its hash",
  [(APP_FRAME, APP_FRAME.replace("= World.tampered\n", "= World.tampered + r\n"))]),
 ("verify-skips-hash", "verify does not compare id and hash",
  [(VBASE, "  World.base in World.head\n")]),
 ("append-missing-parent", "record accepts a parent that is not in the store",
  [(GUARD, GUARD.replace(" and r.parents in World.head", ""))]),
 ("verify-missing-parent", "verify does not look for missing parents",
  [(VPINS, VPINS.replace("r.parents in World.head and ", ""))]),
 ("append-self-cycle", "record accepts itself as a parent",
  [(GUARD, GUARD.replace("r.parents in World.head", "r.parents in World.head + r"))]),
 ("verify-not-monotone", "verify does not compare base and head",
  [("  World.base in World.head and no (", "  no (")]),
 ("verify-trusts-a-flag", "verify passes when any negative control was recorded (a caller's flag)",
  [(VBASE + VPINS, "  some World.negCtrlRefused or (World.base in World.head and no (World.head & World.tampered) and\n"
    "  (all r: World.head | r.parents in World.head and (not resolved[r] implies pinFresh[r])))\n")]),
 ("pin-ok-on-changed-bytes", "a changed slice is classed Ok",
  [("  else PinStale\n", "  else PinOk\n")]),
 ("staleness-not-propagated", "standing ignores every ancestor",
  [(ANC_NO, ")\n"), (ANC_YES, ")\n")]),
 ("gate-unmet-obligation", "gate check does not compare the receipt with the live bytes",
  [("World.receipt[g] = World.live[g.mount] and g in World.negCtrlRefused\n  all", "g in World.negCtrlRefused\n  all")]),
 ("gate-vacuous-control", "gate check does not ask for a negative control",
  [(" and g in World.negCtrlRefused\n" + GPINS, "\n" + GPINS)]),
 ("receipt-without-a-run", "gate run may write a receipt with any digest it likes",
  [(RECEIPT, "  (some h: BlobHash | World.receipt' = World.receipt ++ g -> h) and")]),
 ("gate-of-base-not-asked", "gate check looks only at the gates of the head",
  [(" and World.baseGates in World.headGates and g in (World.baseGates", " and g in (World.baseGates")]),
 ("close-wins", "a run is called closed although a checkpoint stands beside the close",
  [(CLOSE, "  World")]),
 ("run-never-closes", "a run can never be published as closed",
  [("pred PublishRunClosed[cl: Record] {\n", "pred PublishRunClosed[cl: Record] {\n  some none\n")]),
 ("verify-always-refuses", "verify can never pass",
  [("pred VerifyRange {\n", "pred VerifyRange {\n  some none\n")]),
 ("gate-always-refuses", "gate check can never admit",
  [("pred GateCheck[g: Gate] {\n", "pred GateCheck[g: Gate] {\n  some none\n")]),
]

NEW = [
 ("verify-ignores-pins", "verify does not look at pins", [(VPINS, "  all r: World.head | r.parents in World.head\n")]),
 ("gate-ignores-records", "gate check looks at no record", [(GPINS, "")]),
 ("anything-is-resolved", "each record counts as resolved", [("  intactRefTargets[r] or\n  (some s", "  some World or intactRefTargets[r] or\n  (some s")]),
 ("stale-superseder-resolves", "a superseding record with a stale or gone pin still resolves",
  [("r in s.supersedes and pinFresh[s]", "r in s.supersedes")]),
 ("refuted-refutation-resolves", "a refutation that was itself refuted still resolves",
  [(" and pinFresh[ref] and\n  not (some r2: World.head | r2.kind = RefutationKind and ref in r2.parents and pinFresh[r2])", " and pinFresh[ref]")]),
 ("close-beside-a-close", "a close that never saw the other close is enough",
  [(CLOSE, CLOSE.replace("(RunCkptKind + RunCloseKind)", "RunCkptKind"))]),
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
-- QA: the file of a pin is gone, the claim is superseded by a record without any pin, and verify passes.
run QA_GonePinSupersededByNothing {
  eventually (some r, s: World.verified | evalPin[r] = PinGone and not intactRefTargets[r] and
    r in s.supersedes and no s.pinPath)
} for 4 but 1..6 steps
-- QB: the superseding record is itself refuted, and verify passes over the stale claim.
run QB_RefutedSupersederStillResolves {
  eventually (some r, s: World.verified | not pinFresh[r] and not intactRefTargets[r] and
    r in s.supersedes and intactRefTargets[s] and (all x: World.head | r in x.supersedes implies x = s))
} for 4 but 1..6 steps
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
    for name, what, edits in [] if only_questions else DESIGNS + NEW:
        text = MODEL
        for old, new in edits:
            assert text.count(old) == 1, (name, text.count(old), old)
            text = text.replace(old, new)
        r = ask(alloy, out, name, text)
        seen = [k for k, v in r.items() if k.startswith("O") and v == "SAT"]
        run_red = any(v == "UNSAT" for k, v in r.items() if not k.startswith("O"))
        print(json.dumps({"design": name, "what": what, "refused_by": seen, "only_the_run_is_red": run_red and not seen}), flush=True)
    print(json.dumps({"questions": ask(alloy, out, "questions", MODEL + QUESTIONS)}), flush=True)

main()
