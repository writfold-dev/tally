#!/usr/bin/env python3
"""The same questions put to the model at 2026842, which drops the pins from both asserts.

usage: wrong_designs_2026842.py MODEL ALLOY-CAPPED OUT-DIR   (MODEL: TallyV1.als of that commit)
"""
import json, pathlib, subprocess, sys

DESIGNS = [
 ("unchanged", []),
 ("verify does not look at pins at all", [(" and (not resolved[r] implies pinFresh[r])", "")]),
 ("a changed slice is classed Ok", [("  else PinStale\n", "  else PinOk\n")]),
 ("gate check looks at no record: stale, gone and refuted are all admitted",
  [("  all r: World.head | (r.pinPath = g.mount and not resolved[r]) implies evalStanding[r] = SYes\n", "")]),
 ("anything is called resolved", [("  intactRefTargets[r] or\n  (some s", "  some World or intactRefTargets[r] or\n  (some s")]),
 ("verify does not compare base and head", [("  World.base in World.head and no (", "  no (")]),
 ("gate check does not ask for a negative control", [(" and g in World.negCtrlRefused\n  all", "\n  all")]),
 ("gate run may write a receipt with any digest", [("  World.receipt' = World.receipt ++ g -> World.live[g.mount] and",
   "  (some h: BlobHash | World.receipt' = World.receipt ++ g -> h) and")]),
]
QUESTIONS = """
run BaseIsEverNonEmpty { eventually some World.base } for 4 but 1..6 steps
run DeletedThenVerified {
  eventually (some r: Record | r in World.verified and OutsideDropRecord[r] and
    after eventually (VerifyRange and r not in World.head and some World.head))
} for 4 but 1..6 steps
"""
text0, alloy, out = pathlib.Path(sys.argv[1]).read_text(), sys.argv[2], pathlib.Path(sys.argv[3]).resolve()
for i, (name, edits) in enumerate(DESIGNS):
    text = text0
    for old, new in edits:
        assert text.count(old) == 1, (name, text.count(old))
        text = text.replace(old, new)
    d = out / str(i)
    d.mkdir(parents=True, exist_ok=True)
    (d / "m.als").write_text(text + QUESTIONS)
    p = subprocess.run([alloy, "exec", "-f", "-t", "none", "-o", str(d / "o"), str(d / "m.als")], capture_output=True, text=True)
    res = {}
    for line in (p.stdout + p.stderr).replace("\b", " ").splitlines():
        w = line.split()
        if len(w) > 3 and w[1] in ("check", "run"):
            res[w[2]] = next(x for x in w if x in ("SAT", "UNSAT"))
    assert len(res) == 9, p.stderr[-800:]
    print(json.dumps({"design": name, "checks red": [k for k, v in res.items() if k[:2] in ("O1", "O2", "O3") and v == "SAT"],
                      "runs empty": [k for k, v in res.items() if k[:2] not in ("O1", "O2", "O3") and v == "UNSAT"]}), flush=True)
