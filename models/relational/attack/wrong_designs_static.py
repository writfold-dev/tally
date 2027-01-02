#!/usr/bin/env python3
"""The same 17 + 6 wrong designs, put to the model of c347493, which has no steps.

usage: wrong_designs_static.py ALLOY-CAPPED OUT-DIR [DESIGN ...]
A design that is about a step (None) cannot be written in this model. The asserts are never touched.
NEW: designs about what this model says for the first time. QUESTIONS: runs on the unchanged model.
"""
import json, pathlib, subprocess, sys
MODEL = (pathlib.Path(__file__).resolve().parent.parent / "TallyV1.als").read_text()
TAMP = "  no (World.head & World.tampered)\n  World.base in World.head\n"
BASE = "  World.base in World.head\n  all c: World.commits, p: (c.cParents & World.commits) | p.cRecs in c.cRecs\n"
FRESH = "    and (r.pinHash = World.live[r.pinPath] or r.pinHash in World.moved[r.pinPath])\n  )\n}\n\n// Exact"
CLOSE = " and RunRecords[MergedRecords, rn] in cl.*parents"
VR = "    StoreIntact\n    and (all r: World.head | (some r.pinPath"
OLD = [
 ("id-not-hash-at-append", None),
 ("verify-skips-hash", [(TAMP, "  World.base in World.head\n")]),
 ("append-missing-parent", None),
 ("verify-missing-parent", [("  World.head.parents in World.head\n", "")]),
 ("append-self-cycle", None),
 ("verify-not-monotone", [(BASE, "")]),
 ("verify-trusts-a-flag", [(VR, "    (StoreIntact or some World.receipts.negCtrlOk)\n    and (all r: World.head | (some r.pinPath")]),
 ("pin-ok-on-changed-bytes", [(FRESH, "  )\n}\n\n// Exact")]),
 ("staleness-not-propagated", [("(some a: (dep.*parents & World.head) |\n                a.kind", "(some a: dep |\n                a.kind")]),
 ("gate-unmet-obligation", [("  rc.digest = World.live[g.mount]\n  some g", "  some g")]),
 ("gate-vacuous-control", [("  some g.reqNegCtrl => some rc.negCtrlOk\n", "")]),
 ("receipt-without-a-run", [("some rc.authentic and some rc.exitZero\n  rc.digest", "some rc.exitZero\n  rc.digest")]),
 ("gate-of-base-not-asked", [("    and (no lg: World.baseGates | GateLoosenedUnacked[lg])\n", "")]),
 ("close-wins", [(CLOSE, "")]),
 ("run-never-closes", [("fact Mechanism { ", "fact Mechanism { no World.closedRuns and ")]),
 ("verify-always-refuses", [("fact Mechanism { ", "fact Mechanism { no World.verified and ")]),
 ("gate-always-refuses", [("fact Mechanism { ", "fact Mechanism { no World.admitted and ")]),
]
ADDED = [
 ("verify-ignores-pins", [("    and (all r: World.head | (some r.pinPath and not ResolvedRecord[r]) => PinFresh[r])\n", "")]),
 ("gate-ignores-records", [("    and (no dep: World.head |\n", "    and (no dep: none |\n")]),
 ("anything-is-resolved", [("  (some rf: World.head | RefutationStands[rf] and r in rf.parents)\n", "  some World or (some rf: World.head | RefutationStands[rf] and r in rf.parents)\n")]),
 ("stale-superseder-resolves", [("(sp.pinPath = r.pinPath and PinFresh[sp])", "(sp.pinPath = r.pinPath)"),
    ("        and (no a: (sp.*parents & World.head) | a.kind != RefutationKind and not PinFresh[a])\n", "")]),
 ("refuted-refutation-resolves", [("(some rf: World.head | RefutationStands[rf] and r in rf.parents)\n  or", "(some rf: World.head | rf.kind = RefutationKind and r in rf.parents)\n  or")]),
 ("close-beside-a-close", [(CLOSE, " and (RunRecords[MergedRecords, rn] - kind.RunCloseKind) in cl.*parents"), ("(one cl: RunRecords", "(some cl: RunRecords")]),
]
NEW = [
 ("dag-parents-not-compared", [("  all c: World.commits, p: (c.cParents & World.commits) | p.cRecs in c.cRecs\n", "")]),
 ("verify-accepts-a-damaged-file", [("  no World.corruptFile\n", "")]),
 ("verify-accepts-a-cycle", [("  no r: World.head | r in r.^parents\n", "")]),
 ("supersede-target-missing", [("  World.head.supersedes in World.head\n", "")]),
 ("superseder-without-pin-or-reason", [("        and ((some r.pinPath => (sp.pinPath = r.pinPath and PinFresh[sp])) or some sp.supersedeReason))\n", "  )\n")]),
 ("refuted-superseder-resolves", [("        and (no rf: World.head | RefutationStands[rf] and sp in rf.parents)\n", "")]),
 ("failed-receipt-counts", [("some rc.authentic and some rc.exitZero\n  rc.digest", "some rc.authentic\n  rc.digest")]),
 ("run-over-tampered-records", [("    no (MergedRecords & World.tampered)\n    and (one", "    (one")]),
]
QUESTIONS = """
// The charter refuses each of these. SAT means that the model accepts it.
run Q_GateWithAStaleParentInAnotherFile {
  some g: World.admitted, d, a: World.head | d.kind = ClaimKind and a.kind = ClaimKind and a in d.parents
    and d.pinPath = g.mount and PinFresh[d] and some a.pinPath and a.pinPath != g.mount and not PinFresh[a]
    and no supersedes and no kind.RefutationKind
} for 4
run Q_AStaleRefutationResolves {
  some r, rf: World.head | some World.verified and r.kind = ClaimKind and some r.pinPath and not PinFresh[r]
    and rf.kind = RefutationKind and r in rf.parents and some rf.pinPath and not PinFresh[rf] and no supersedes
} for 4
run Q_HeadDropsARecordOfACommit {
  some World.verified and some c: World.commits | some (c.cRecs - World.head)
} for 4
run Q_MergeDropsTheRecordsOfAMachine {
  some World.verified and some (World.spaceRecs - World.head) and some World.closedRuns
} for 4
"""
def ask(alloy, d, text):
    d.mkdir(parents=True, exist_ok=True)
    (d / "m.als").write_text(text)
    p = subprocess.run([alloy, "exec", "-f", "-t", "none", "-o", str(d / "o"), str(d / "m.als")], capture_output=True, text=True, timeout=1800)
    res = {}
    for line in (p.stdout + p.stderr).replace("\b", " ").splitlines():
        w = line.split()
        if len(w) > 3 and w[1] in ("check", "run"):
            res[w[2]] = next((x for x in w if x in ("SAT", "UNSAT")), None)
    want = text.count("\ncheck ") + text.count("\nrun ")
    assert len(res) == want and None not in res.values(), (res, p.stderr[-900:])
    return res
def main():
    alloy, out = sys.argv[1], pathlib.Path(sys.argv[2]).resolve()
    only = sys.argv[3:]
    for group, designs in (("old", OLD), ("added", ADDED), ("new", NEW)):
        for name, edits in designs:
            if only and name not in only:
                continue
            if edits is None:
                print(json.dumps({"group": group, "design": name, "cannot be written": True}), flush=True)
                continue
            text = MODEL
            for a, b in edits:
                assert text.count(a) == 1, (name, text.count(a), a)
                text = text.replace(a, b)
            r = ask(alloy, out / name, text)
            print(json.dumps({"group": group, "design": name, "checks red": [k for k, v in r.items() if k[0] == "O" and v == "SAT"],
                              "runs empty": [k for k, v in r.items() if k[0] != "O" and v == "UNSAT"]}), flush=True)
    print(json.dumps(ask(alloy, out / "questions", MODEL + QUESTIONS)))
main()
