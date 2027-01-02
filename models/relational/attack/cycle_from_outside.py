#!/usr/bin/env python3
"""The charter's outside actor writes files. Give the model that step, change nothing else, and ask
whether verify passes over a parent cycle. usage: cycle_from_outside.py OUT.als"""
import pathlib, sys
m = (pathlib.Path(__file__).resolve().parent.parent / "TallyV1.als").read_text()
step = """pred OutsidePutRecord[r: Record] {
  r not in World.head
  World.head' = World.head + r and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and no World.closedHead'
}

pred Stutter {"""
assert m.count("pred Stutter {") == 1 and m.count("AppendRecord[r] or Repair") == 1
m = m.replace("pred Stutter {", step).replace("AppendRecord[r] or Repair", "AppendRecord[r] or OutsidePutRecord[r] or Repair")
m += "\nrun VerifyPassesOverACycle { eventually some r: World.verified | r in r.^parents } for 4 but 1..6 steps\n"
pathlib.Path(sys.argv[1]).write_text(m)
