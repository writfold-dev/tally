module TallyV1

// Pure static relational model for tally v1 (#46, #53, #54, #56, #62):
// Zero temporal steps and zero Init vacuity traps; DAG parent monotonicity,
// head/commits/machines coupling, cross-file transitive standing, pin-fresh
// refutations, hardened supersedes, and independent relational oracles.

sig Path, Hash, Run {}
abstract sig Kind {}
one sig ClaimKind, RefutationKind, RunStartKind, RunCkptKind, RunCloseKind extends Kind {}

sig Record {
  kind: one Kind,
  parents, supersedes: set Record,
  supersedeReason: lone Path,
  pinPath: lone Path,
  pinHash: lone Hash,
  runId: lone Run
}
sig Commit { cParents: set Commit, cRecs: set Record }
sig Gate { mount: one Path, reqNegCtrl: lone Path }
sig Receipt { gate: one Gate, digest: one Hash, exitZero, negCtrlOk, authentic: lone Path }

one sig World {
  commits: set Commit,
  base, head, tampered, laptopRecs, spaceRecs: set Record,
  corruptFile: lone Path,
  live: Path -> lone Hash,
  moved: Path -> set Hash,
  baseGates, headGates, ackedLoosened: set Gate,
  receipts: set Receipt,
  verified: lone Path,
  admitted: set Gate,
  closedRuns: set Run
}

pred PinFresh[r: Record] {
  some r.pinPath => (
    some World.live[r.pinPath] and some r.pinHash
    and (r.pinHash = World.live[r.pinPath] or r.pinHash in World.moved[r.pinPath])
  )
}

// Exact odd-depth refutation standing up to 4 hops (#46, #62): a refutation whose own
// pin is stale/gone does NOT stand and cannot resolve a stale claim.
pred RefutationStands[rf: Record] {
  rf.kind = RefutationKind
  PinFresh[rf]
  no rf2: (World.head - World.tampered) |
    rf2.kind = RefutationKind and PinFresh[rf2] and rf in rf2.parents
    and (no rf3: (World.head - World.tampered) |
           rf3.kind = RefutationKind and PinFresh[rf3] and rf2 in rf3.parents
           and (no rf4: (World.head - World.tampered) |
                  rf4.kind = RefutationKind and PinFresh[rf4] and rf3 in rf4.parents))
}

// Hardened #56 resolution: intact pin-fresh standing refutation OR standing-Yes superseder
// with fresh same-path pin or explicit supersedeReason.
pred ResolvedRecord[r: Record] {
  (some rf: World.head | RefutationStands[rf] and r in rf.parents)
  or (some sp: (World.head - World.tampered) |
        sp != r and sp.kind != RefutationKind and r in sp.supersedes
        and (no rf: World.head | RefutationStands[rf] and sp in rf.parents)
        and (no a: (sp.*parents & World.head) | a.kind != RefutationKind and not PinFresh[a])
        and ((some r.pinPath => (sp.pinPath = r.pinPath and PinFresh[sp])) or some sp.supersedeReason))
}

// #54, #56, #62: ties World.head to World.commits and both machines' pushed records.
pred StoreIntact {
  no World.corruptFile
  no (World.head & World.tampered)
  World.base in World.head
  some hc: World.commits | hc.cRecs = World.head
  all c: World.commits | c.cRecs in World.head
  all c: World.commits, p: (c.cParents & World.commits) | p.cRecs in c.cRecs
  (World.laptopRecs + World.spaceRecs) in World.head
  World.head.parents in World.head
  World.head.supersedes in World.head
  no r: World.head | r in r.^parents
}

pred VerifyRangeRule {
  some World.verified => (
    StoreIntact
    and (all r: World.head | (some r.pinPath and not ResolvedRecord[r]) => PinFresh[r])
  )
}

pred GateLoosenedUnacked[g: Gate] {
  g in World.baseGates and g not in World.headGates and g not in World.ackedLoosened
}

pred ReceiptSatisfies[g: Gate, rc: Receipt] {
  rc.gate = g and some rc.authentic and some rc.exitZero
  rc.digest = World.live[g.mount]
  some g.reqNegCtrl => some rc.negCtrlOk
}

// #62: blocks gate admission when ANY unresolved non-refutation record touching g.mount
// has ANY stale/gone non-refutation ancestor on ANY file (including cross-file parents!).
pred GateAdmitRule {
  all g: World.admitted | (
    StoreIntact
    and (no lg: World.baseGates | GateLoosenedUnacked[lg])
    and (some rc: World.receipts | ReceiptSatisfies[g, rc])
    and (no dep: World.head |
          not ResolvedRecord[dep] and dep.kind != RefutationKind
          and (some m: (dep.*parents & World.head) | m.kind != RefutationKind and m.pinPath = g.mount)
          and (some a: (dep.*parents & World.head) | a.kind != RefutationKind and not PinFresh[a]))
  )
}

fun MergedRecords: set Record { World.laptopRecs + World.spaceRecs }
fun RunRecords[recs: set Record, rn: Run]: set Record { { r: recs | r.runId = rn } }

pred RunClosedRule {
  all rn: World.closedRuns | (
    no (MergedRecords & World.tampered)
    and (one cl: RunRecords[MergedRecords, rn] |
          cl.kind = RunCloseKind and RunRecords[MergedRecords, rn] in cl.*parents)
  )
}

fact Mechanism { VerifyRangeRule and GateAdmitRule and RunClosedRule }

// --- Independent relational oracle assertions (ZERO shared predicates/functions with Mechanism) ---

assert O1_VerifyRangeSound {
  some World.verified => (
    no World.corruptFile and no (World.head & World.tampered)
    and (all b: World.base | b in World.head)
    and (some hc: World.commits | hc.cRecs = World.head)
    and (all c: World.commits | c.cRecs in World.head)
    and (all c: World.commits, p: (c.cParents & World.commits), x: p.cRecs | x in c.cRecs)
    and ((World.laptopRecs + World.spaceRecs) in World.head)
    and (all r: World.head, p: r.parents | p in World.head)
    and (all r: World.head, s: r.supersedes | s in World.head)
    and (no r: World.head | r in r.^parents)
    and (all r: World.head |
          (some r.pinPath
           and (no rf: (World.head - World.tampered) |
                  rf.kind = RefutationKind and r in rf.parents
                  and (some rf.pinPath => (some World.live[rf.pinPath] and some rf.pinHash
                       and (rf.pinHash = World.live[rf.pinPath] or rf.pinHash in World.moved[rf.pinPath])))
                  and (no rf2: (World.head - World.tampered) |
                         rf2.kind = RefutationKind and rf in rf2.parents
                         and (some rf2.pinPath => (some World.live[rf2.pinPath] and some rf2.pinHash
                              and (rf2.pinHash = World.live[rf2.pinPath] or rf2.pinHash in World.moved[rf2.pinPath])))
                         and (no rf3: (World.head - World.tampered) |
                                rf3.kind = RefutationKind and rf2 in rf3.parents
                                and (some rf3.pinPath => (some World.live[rf3.pinPath] and some rf3.pinHash
                                     and (rf3.pinHash = World.live[rf3.pinPath] or rf3.pinHash in World.moved[rf3.pinPath])))
                                and (no rf4: (World.head - World.tampered) |
                                       rf4.kind = RefutationKind and rf3 in rf4.parents
                                       and (some rf4.pinPath => (some World.live[rf4.pinPath] and some rf4.pinHash
                                            and (rf4.pinHash = World.live[rf4.pinPath] or rf4.pinHash in World.moved[rf4.pinPath])))))))
           and (no sp: (World.head - World.tampered) |
                  sp != r and sp.kind != RefutationKind and r in sp.supersedes
                  and (no rf: (World.head - World.tampered) |
                         rf.kind = RefutationKind and sp in rf.parents
                         and (some rf.pinPath => (some World.live[rf.pinPath] and some rf.pinHash
                              and (rf.pinHash = World.live[rf.pinPath] or rf.pinHash in World.moved[rf.pinPath])))
                         and (no rf2: (World.head - World.tampered) |
                                rf2.kind = RefutationKind and rf in rf2.parents
                                and (some rf2.pinPath => (some World.live[rf2.pinPath] and some rf2.pinHash
                                     and (rf2.pinHash = World.live[rf2.pinPath] or rf2.pinHash in World.moved[rf2.pinPath])))
                                and (no rf3: (World.head - World.tampered) |
                                       rf3.kind = RefutationKind and rf2 in rf3.parents
                                       and (some rf3.pinPath => (some World.live[rf3.pinPath] and some rf3.pinHash
                                            and (rf3.pinHash = World.live[rf3.pinPath] or rf3.pinHash in World.moved[rf3.pinPath])))
                                       and (no rf4: (World.head - World.tampered) |
                                              rf4.kind = RefutationKind and rf3 in rf4.parents
                                              and (some rf4.pinPath => (some World.live[rf4.pinPath] and some rf4.pinHash
                                                   and (rf4.pinHash = World.live[rf4.pinPath] or rf4.pinHash in World.moved[rf4.pinPath])))))))
                  and (no a: (sp.*parents & World.head) |
                         a.kind != RefutationKind and some a.pinPath
                         and (no World.live[a.pinPath] or no a.pinHash
                              or (a.pinHash != World.live[a.pinPath] and a.pinHash not in World.moved[a.pinPath])))
                  and ((sp.pinPath = r.pinPath and some World.live[sp.pinPath] and some sp.pinHash
                        and (sp.pinHash = World.live[sp.pinPath] or sp.pinHash in World.moved[sp.pinPath]))
                       or some sp.supersedeReason)))
          => (some World.live[r.pinPath] and some r.pinHash
              and (r.pinHash = World.live[r.pinPath] or r.pinHash in World.moved[r.pinPath])))
  )
}

assert O2_GateAdmissionSound {
  all g: World.admitted | (
    no World.corruptFile and no (World.head & World.tampered) and (all b: World.base | b in World.head)
    and (some hc: World.commits | hc.cRecs = World.head)
    and (all c: World.commits | c.cRecs in World.head)
    and (all c: World.commits, p: (c.cParents & World.commits), x: p.cRecs | x in c.cRecs)
    and (all bg: World.baseGates | bg in World.headGates or bg in World.ackedLoosened)
    and (some World.live[g.mount])
    and (some rc: World.receipts |
          rc.gate = g and some rc.authentic and some rc.exitZero
          and rc.digest = World.live[g.mount] and (some g.reqNegCtrl => some rc.negCtrlOk))
    and (no dep: World.head, m: dep.*parents, a: dep.*parents |
          dep.kind != RefutationKind and m in World.head and m.kind != RefutationKind and m.pinPath = g.mount
          and a in World.head and a.kind != RefutationKind and some a.pinPath
          and (no rf: (World.head - World.tampered) |
                rf.kind = RefutationKind and dep in rf.parents
                and (some rf.pinPath => (some World.live[rf.pinPath] and some rf.pinHash
                     and (rf.pinHash = World.live[rf.pinPath] or rf.pinHash in World.moved[rf.pinPath])))
                and (no rf2: (World.head - World.tampered) |
                       rf2.kind = RefutationKind and rf in rf2.parents
                       and (some rf2.pinPath => (some World.live[rf2.pinPath] and some rf2.pinHash
                            and (rf2.pinHash = World.live[rf2.pinPath] or rf2.pinHash in World.moved[rf2.pinPath])))
                       and (no rf3: (World.head - World.tampered) |
                              rf3.kind = RefutationKind and rf2 in rf3.parents
                              and (some rf3.pinPath => (some World.live[rf3.pinPath] and some rf3.pinHash
                                   and (rf3.pinHash = World.live[rf3.pinPath] or rf3.pinHash in World.moved[rf3.pinPath])))
                              and (no rf4: (World.head - World.tampered) |
                                     rf4.kind = RefutationKind and rf3 in rf4.parents
                                     and (some rf4.pinPath => (some World.live[rf4.pinPath] and some rf4.pinHash
                                          and (rf4.pinHash = World.live[rf4.pinPath] or rf4.pinHash in World.moved[rf4.pinPath])))))))
          and (no sp: (World.head - World.tampered) |
                sp != dep and sp.kind != RefutationKind and dep in sp.supersedes
                and (no rf: (World.head - World.tampered) |
                       rf.kind = RefutationKind and sp in rf.parents
                       and (some rf.pinPath => (some World.live[rf.pinPath] and some rf.pinHash
                            and (rf.pinHash = World.live[rf.pinPath] or rf.pinHash in World.moved[rf.pinPath])))
                       and (no rf2: (World.head - World.tampered) |
                              rf2.kind = RefutationKind and rf in rf2.parents
                              and (some rf2.pinPath => (some World.live[rf2.pinPath] and some rf2.pinHash
                                   and (rf2.pinHash = World.live[rf2.pinPath] or rf2.pinHash in World.moved[rf2.pinPath])))
                              and (no rf3: (World.head - World.tampered) |
                                     rf3.kind = RefutationKind and rf2 in rf3.parents
                                     and (some rf3.pinPath => (some World.live[rf3.pinPath] and some rf3.pinHash
                                          and (rf3.pinHash = World.live[rf3.pinPath] or rf3.pinHash in World.moved[rf3.pinPath])))
                                     and (no rf4: (World.head - World.tampered) |
                                            rf4.kind = RefutationKind and rf3 in rf4.parents
                                            and (some rf4.pinPath => (some World.live[rf4.pinPath] and some rf4.pinHash
                                                 and (rf4.pinHash = World.live[rf4.pinPath] or rf4.pinHash in World.moved[rf4.pinPath])))))))
                and (no an: (sp.*parents & World.head) |
                       an.kind != RefutationKind and some an.pinPath
                       and (no World.live[an.pinPath] or no an.pinHash
                            or (an.pinHash != World.live[an.pinPath] and an.pinHash not in World.moved[an.pinPath])))
                and ((some dep.pinPath => (sp.pinPath = dep.pinPath and some World.live[sp.pinPath] and some sp.pinHash
                      and (sp.pinHash = World.live[sp.pinPath] or sp.pinHash in World.moved[sp.pinPath])))
                     or some sp.supersedeReason))
          and (no World.live[a.pinPath] or no a.pinHash
               or (a.pinHash != World.live[a.pinPath] and a.pinHash not in World.moved[a.pinPath])))
  )
}

assert O3_RunMergeSound {
  all rn: World.closedRuns | let M = World.spaceRecs + World.laptopRecs,
      RR = { r: M | r.runId = rn } | (
    no (M & World.tampered)
    and (some cl: RR | cl.kind = RunCloseKind and RR in cl.*parents)
    and (no r1, r2: RR |
          r1.kind = RunCloseKind and r2 not in r1.*parents and r1 not in r2.*parents
          and (no cl: RR | cl.kind = RunCloseKind and (r1 + r2) in cl.*parents))
  )
}

check O1_VerifyRangeSound for 5
check O2_GateAdmissionSound for 5
check O3_RunMergeSound for 5

run Witness_NonEmptyBaseAndVerify {
  some World.base and some (World.head - World.base) and some World.verified and some World.admitted
} for 4
run Witness_TwoMachineMergeDagVerify {
  some c0, cL, cS, cM: Commit |
    disj[c0, cL, cS, cM] and (c0 + cL + cS + cM) in World.commits
    and cL.cParents = c0 and cS.cParents = c0 and cM.cParents = cL + cS
    and some (cL.cRecs - cS.cRecs) and some (cS.cRecs - cL.cRecs) and some World.verified
} for 4
run Witness_TransitiveThreeRecordStaleBlocksGate {
  // #62: ALL other admission preconditions hold; ONLY the 3-record transitive stale parent blocks admission!
  some g: Gate, r1, r2, r3: Record |
    StoreIntact and (no lg: World.baseGates | GateLoosenedUnacked[lg])
    and (some rc: World.receipts | ReceiptSatisfies[g, rc])
    and disj[r1, r2, r3] and (r1 + r2 + r3) in World.head
    and r1.kind = ClaimKind and r2.kind = ClaimKind and r3.kind = ClaimKind
    and r1 in r2.parents and r2 in r3.parents
    and r3.pinPath = g.mount and PinFresh[r3]
    and some r1.pinPath and r1.pinPath != g.mount and not PinFresh[r1]
    and not ResolvedRecord[r3] and g not in World.admitted
} for 4
run Witness_SupersedeRecoversVerifyAndGate {
  some g: Gate, oldR, newR: Record |
    oldR != newR and (oldR + newR) in World.head and oldR.pinPath = g.mount
    and not PinFresh[oldR] and oldR in newR.supersedes and newR.pinPath = g.mount and PinFresh[newR]
    and some World.verified and g in World.admitted
} for 4
run Witness_TwoRunsAndTwoMachineMerge {
  some runA, runB: Run |
    runA != runB and some (World.laptopRecs - World.spaceRecs) and some (World.spaceRecs - World.laptopRecs)
    and (runA + runB) in World.closedRuns
} for 4
