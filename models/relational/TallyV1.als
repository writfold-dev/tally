-- tally v1 relational core model (Step 4a, <= 165 lines, <= 6 steps).
sig Path {}
sig BlobHash {}
abstract sig Kind {}
one sig ClaimKind, RefutationKind extends Kind {}
sig Record { kind: one Kind, parents: set Record, pinPath: lone Path, pinHash: lone BlobHash }
sig Gate { mount: one Path }
abstract sig PinSt {}
one sig PinOk, PinMoved, PinStale, PinGone extends PinSt {}
abstract sig Standing {}
one sig SNo, SUnknown, SYes extends Standing {}

one sig World {
  base: set Record,
  var head: set Record,
  var tampered: set Record,
  var live: Path -> lone BlobHash,
  var moved: Path -> set BlobHash,
  var receipt: Gate -> lone BlobHash,
  var negCtrlRefused: set Gate,
  var verified: set Record,
  var admitted: set Gate
}

-- Mechanism helpers (used strictly by tool transition steps).
fun evalPin[r: Record]: one PinSt {
  no r.pinPath => PinOk
  else no World.live[r.pinPath] => PinGone
  else World.live[r.pinPath] = r.pinHash => PinOk
  else r.pinHash in World.moved[r.pinPath] => PinMoved
  else PinStale
}
pred pinFresh[r: Record] { evalPin[r] in (PinOk + PinMoved) }
pred intactRefTargets[t: Record] {
  some ref: World.head | ref.kind = RefutationKind and t in ref.parents and pinFresh[ref]
}
pred staleRefTargets[t: Record] {
  some ref: World.head | ref.kind = RefutationKind and t in ref.parents and evalPin[ref] = PinStale
}
fun evalStanding[r: Record]: one Standing {
  (evalPin[r] = PinGone or intactRefTargets[r] or
   (r.kind = ClaimKind and (some a: r.^parents | evalPin[a] = PinGone or intactRefTargets[a])))
    => SNo
  else (pinFresh[r] and not staleRefTargets[r] and r not in r.^parents and
        (r.kind = ClaimKind =>
          (all a: r.^parents | a in World.head and pinFresh[a] and not staleRefTargets[a] and a not in a.^parents)))
    => SYes
  else SUnknown
}

pred Init {
  no World.base and no World.head and no World.tampered
  no World.moved and no World.receipt and no World.negCtrlRefused
  no World.verified and no World.admitted
}

pred AppendRecord[r: Record] {
  r not in World.head and r not in World.tampered and r.parents in World.head and pinFresh[r]
  World.head' = World.head + r
  World.tampered' = World.tampered and World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted'
}

pred RunGate[g: Gate] {
  some World.live[g.mount]
  World.head' = World.head and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt ++ g -> World.live[g.mount]
  World.negCtrlRefused' = World.negCtrlRefused + g
  no World.verified' and no World.admitted'
}

pred VerifyRange {
  World.base in World.head and no (World.head & World.tampered)
  all r: World.head | r.parents in World.head and pinFresh[r]
  World.head' = World.head and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  World.verified' = World.head and World.admitted' = World.admitted
}

pred GateCheck[g: Gate] {
  some World.live[g.mount] and World.receipt[g] = World.live[g.mount] and g in World.negCtrlRefused
  all r: World.head | r.pinPath = g.mount implies evalStanding[r] = SYes
  World.head' = World.head and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  World.verified' = World.verified and World.admitted' = World.admitted + g
}

pred OutsideEditFile[p: Path, h: BlobHash] {
  World.live[p] != h
  World.head' = World.head and World.tampered' = World.tampered
  World.live' = World.live ++ p -> h and World.moved' = World.moved - p -> BlobHash
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted'
}

pred OutsideShiftSlice[p: Path, h: BlobHash, kept: BlobHash] {
  World.live[p] != h and kept = World.live[p]
  World.head' = World.head and World.tampered' = World.tampered
  World.live' = World.live ++ p -> h and World.moved' = World.moved ++ p -> kept
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted'
}

pred OutsideDeleteFile[p: Path] {
  some World.live[p]
  World.head' = World.head and World.tampered' = World.tampered
  World.live' = World.live - p -> BlobHash and World.moved' = World.moved - p -> BlobHash
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted'
}

pred OutsideTamperRecord[r: Record] {
  r in World.head
  World.head' = World.head and World.tampered' = World.tampered + r
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted'
}

pred OutsideDropRecord[r: Record] {
  r in World.head
  World.head' = World.head - r and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  no World.verified' and no World.admitted'
}

pred Stutter {
  World.head' = World.head and World.tampered' = World.tampered
  World.live' = World.live and World.moved' = World.moved
  World.receipt' = World.receipt and World.negCtrlRefused' = World.negCtrlRefused
  World.verified' = World.verified and World.admitted' = World.admitted
}

fact Trace {
  Init
  always (
    (some r: Record | AppendRecord[r] or OutsideTamperRecord[r] or OutsideDropRecord[r]) or
    (some g: Gate | RunGate[g] or GateCheck[g]) or
    VerifyRange or
    (some p: Path, h: BlobHash | OutsideEditFile[p, h]) or
    (some p: Path, h: BlobHash, kept: BlobHash | OutsideShiftSlice[p, h, kept]) or
    (some p: Path | OutsideDeleteFile[p]) or
    Stutter
  )
}

-- Independent oracles (disjoint from mechanism helpers for M7 separation).
assert O1_AcyclicAndVerifyHonest {
  always (
    (no r: World.head | r in r.^parents) and
    (all r: World.verified |
      r not in World.tampered and
      r.parents in World.verified and
      (some r.pinPath => (some World.live[r.pinPath] and (World.live[r.pinPath] = r.pinHash or r.pinHash in World.moved[r.pinPath]))))
  )
}

assert O2_GateAdmissionSound {
  always (
    all g: World.admitted |
      some World.live[g.mount] and World.receipt[g] = World.live[g.mount] and g in World.negCtrlRefused and
      (all r: World.head | r.pinPath = g.mount implies (
        (World.live[g.mount] = r.pinHash or r.pinHash in World.moved[g.mount]) and
        (no ref: World.head | ref.kind = RefutationKind and r in ref.parents and
          (no ref.pinPath or (some World.live[ref.pinPath] and (World.live[ref.pinPath] = ref.pinHash or ref.pinHash in World.moved[ref.pinPath]))))))
  )
}

check O1_AcyclicAndVerifyHonest for 4 but 1..6 steps expect 0
check O2_GateAdmissionSound for 4 but 1..6 steps expect 0

run HappyPath_AppendVerifyAndAdmit {
  eventually (some g: Gate | g in World.admitted and some World.verified)
} for 3 but 1..5 steps expect 1
