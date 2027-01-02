-- tally v1 relational core model (Step 4a, <= 200 lines, <= 6 steps).
sig Path {}
sig BlobHash {}
abstract sig Kind {}
one sig ClaimKind, RefutationKind, RunCkptKind, RunCloseKind extends Kind {}
sig Record { kind: one Kind, parents: set Record, supersedes: set Record, pinPath: lone Path, pinHash: lone BlobHash }
sig Gate { mount: one Path }
abstract sig PinSt {}
one sig PinOk, PinMoved, PinStale, PinGone extends PinSt {}
abstract sig Standing {}
one sig SNo, SUnknown, SYes extends Standing {}
fact PinWellFormed { all r: Record | some r.pinPath iff some r.pinHash }

one sig World {
  base: set Record, baseGates: set Gate, var head: set Record, var headGates: set Gate,
  var tampered: set Record, var live: Path -> lone BlobHash, var moved: Path -> set BlobHash,
  var receipt: Gate -> lone BlobHash, var negCtrlRefused: set Gate,
  var verified: set Record, var admitted: set Gate, var closedHead: set Record
}

fun evalPin[r: Record]: one PinSt {
  no r.pinPath => PinOk
  else no World.live[r.pinPath] => PinGone
  else World.live[r.pinPath] = r.pinHash => PinOk
  else r.pinHash in World.moved[r.pinPath] => PinMoved
  else PinStale
}
pred pinFresh[r: Record] { evalPin[r] in (PinOk + PinMoved) }
pred activeRef[ref: Record] {
  ref in World.head and ref.kind = RefutationKind and pinFresh[ref] and
  not (some r2: World.head | r2.kind = RefutationKind and ref in r2.parents and pinFresh[r2])
}
pred intactRefTargets[t: Record] { some ref: World.head | activeRef[ref] and t in ref.parents }
pred staleRefTargets[t: Record] {
  some ref: World.head | ref.kind = RefutationKind and t in ref.parents and evalPin[ref] = PinStale
}
pred resolved[r: Record] {
  intactRefTargets[r] or
  (some s: World.head | s.kind != RefutationKind and r in s.supersedes and pinFresh[s])
}
fun evalStanding[r: Record]: one Standing {
  (evalPin[r] = PinGone or intactRefTargets[r] or
   (r.kind != RefutationKind and (some a: r.^parents | evalPin[a] = PinGone or intactRefTargets[a])))
    => SNo
  else (pinFresh[r] and not staleRefTargets[r] and r not in r.^parents and
        (r.kind != RefutationKind =>
          (all a: r.^parents | a in World.head and pinFresh[a] and not staleRefTargets[a] and a not in a.^parents)))
    => SYes
  else SUnknown
}

pred Init {
  no World.base and no World.head and no World.tampered and World.headGates = World.baseGates
  no World.moved and no World.receipt and no World.negCtrlRefused
  no World.verified and no World.admitted and no World.closedHead
}
pred AppendRecord[r: Record] {
  r not in World.head and r not in World.tampered and r.parents in World.head and r.supersedes in World.head and pinFresh[r]
  World.head' = World.head + r and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and no World.closedHead'
}
pred RunGate[g: Gate] {
  some World.live[g.mount]
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt ++ g -> World.live[g.mount] and World.negCtrlRefused' = World.negCtrlRefused + g
  no World.verified' and no World.admitted' and World.closedHead' = World.closedHead
}
pred VerifyRange {
  World.base in World.head and no (World.head & World.tampered)
  all r: World.head | r.parents in World.head and (not resolved[r] implies pinFresh[r])
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  World.verified' = World.head and World.admitted' = World.admitted and World.closedHead' = World.closedHead
}
pred RepairRecord[r: Record] {
  r in (World.head & World.tampered)
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered - r
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and World.closedHead' = World.closedHead
}
pred GateCheck[g: Gate] {
  no (World.head & World.tampered) and World.baseGates in World.headGates and g in (World.baseGates + World.headGates)
  some World.live[g.mount] and World.receipt[g] = World.live[g.mount] and g in World.negCtrlRefused
  all r: World.head | (r.pinPath = g.mount and not resolved[r]) implies evalStanding[r] = SYes
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  World.verified' = World.verified and World.admitted' = World.admitted + g and World.closedHead' = World.closedHead
}
pred PublishRunClosed[cl: Record] {
  cl in World.head and cl.kind = RunCloseKind
  all r: World.head | (r.kind in (RunCkptKind + RunCloseKind) and r != cl) implies r in cl.^parents
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  World.verified' = World.verified and World.admitted' = World.admitted and World.closedHead' = cl
}
pred OutsideEditFile[p: Path, h: BlobHash] {
  World.live[p] != h
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live ++ p -> h and World.moved' = World.moved - p -> BlobHash
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and World.closedHead' = World.closedHead
}
pred OutsideShiftSlice[p: Path, h: BlobHash, kept: BlobHash] {
  World.live[p] != h and kept = World.live[p]
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live ++ p -> h and World.moved' = World.moved ++ p -> kept
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and World.closedHead' = World.closedHead
}
pred OutsideDeleteFile[p: Path] {
  some World.live[p]
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live - p -> BlobHash and World.moved' = World.moved - p -> BlobHash
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and World.closedHead' = World.closedHead
}
pred OutsideDropHeadGate[g: Gate] {
  g in World.headGates
  World.head' = World.head and World.headGates' = World.headGates - g and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and World.closedHead' = World.closedHead
}
pred OutsideTamperRecord[r: Record] {
  r in World.head
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered + r
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and no World.closedHead'
}
pred OutsideDropRecord[r: Record] {
  r in World.head
  World.head' = World.head - r and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted' and no World.closedHead'
}
pred Stutter {
  World.head' = World.head and World.headGates' = World.headGates and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  World.verified' = World.verified and World.admitted' = World.admitted and World.closedHead' = World.closedHead
}
fact Trace {
  Init
  always (
    (some r: Record | AppendRecord[r] or RepairRecord[r] or PublishRunClosed[r] or OutsideTamperRecord[r] or OutsideDropRecord[r]) or
    (some g: Gate | RunGate[g] or GateCheck[g] or OutsideDropHeadGate[g]) or VerifyRange or
    (some p: Path, h: BlobHash | OutsideEditFile[p, h]) or
    (some p: Path, h: BlobHash, kept: BlobHash | OutsideShiftSlice[p, h, kept]) or
    (some p: Path | OutsideDeleteFile[p]) or Stutter
  )
}

-- Independent oracles (disjoint from mechanism helpers for M7 separation).
assert O1_AcyclicAndVerifyHonest {
  always (
    (no r: World.head | r in r.^parents) and
    (all r: World.verified | r not in World.tampered and r.parents in World.verified)
  )
}
assert O2_GateAdmissionSound {
  always (
    all g: World.admitted |
      no (World.head & World.tampered) and World.baseGates in World.headGates and
      some World.live[g.mount] and World.receipt[g] = World.live[g.mount] and g in World.negCtrlRefused
  )
}
assert O3_RunMergeDeterministic {
  always (
    all cl: World.closedHead |
      cl in World.head and cl.kind = RunCloseKind and
      (all r: World.head | (r.kind in (RunCkptKind + RunCloseKind) and r != cl) implies r in cl.^parents)
  )
}

check O1_AcyclicAndVerifyHonest for 4 but 1..6 steps expect 0
check O2_GateAdmissionSound for 4 but 1..6 steps expect 0
check O3_RunMergeDeterministic for 4 but 1..6 steps expect 0
run Controllable_EditThenResolveVerify { eventually (some r: World.head | some r.pinPath and World.live[r.pinPath] != r.pinHash and r in World.verified) } for 3 but 1..5 steps expect 1
run HappyPath_GateAdmit { eventually (some g: Gate | g in World.admitted and some World.head) } for 3 but 1..5 steps expect 1
run Controllable_RepairCorruptRecord { eventually (some World.tampered and eventually (no World.tampered and some World.verified)) } for 3 but 1..5 steps expect 1
run HappyPath_RunClosed { eventually (some World.closedHead and some ck: World.head | ck.kind = RunCkptKind) } for 3 but 1..5 steps expect 1
