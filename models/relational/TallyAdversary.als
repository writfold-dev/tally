/*
 * Alloy 6 temporal model of `tally verify` guarding a target branch against a multi-PR adversary.
 *
 * Spec:       docs/rfcs/2026-12-31-model-and-completeness-basis.md (RFC 1 §2.1-§2.3, §3.2-§3.4)
 *             docs/rfcs/2026-12-31-box-seal-verify-and-bridges.md (RFC 4 §3.2)
 * Boundary:   docs/rfcs/2026-12-31-verification-boundaries-and-formal-models.md (RFC 5 §4)
 * Run with:   models/relational/calibrate.py
 *
 * Evidence class: `bounded-model`. Every result holds for the scopes written on the commands
 * (at most 5 commits, 5 steps for a check, 10 for a run), not for unbounded histories.
 *
 * WHAT IS MODELLED
 *   - `main` advances, or refuses to advance, one submitted PR at a time. The submitted commit is
 *     arbitrary: any tree, any policy, any parents (merge commits included), any signature that
 *     an honest holder ever made, for any purpose and as often as the submitter likes (replay),
 *     and any signature that a key held by the adversary can make.
 *   - Key compromise. `Adversary.keys` may change at every step, so an enrolled, active, rotated
 *     or revoked key can leak at any moment, including keys enrolled at bootstrap.
 *   - Plane B as content-addressed policy snapshots; the detached approval binds the pair
 *     (policy of base, policy of head), as in RFC 1 §2.2(2).
 *   - Plane A as a set of (path, bytes) pairs, so a file can be deleted, replaced in place or added.
 *   - Key epochs: active, historical and revoked operator keys.
 *   - Curation (Retire, Supersede, Repin) ordered by principal, per-run acknowledgements and
 *     hereditary standing, recomputed from whatever is on `main`.
 *   - Gates over one mounted closure, satisfied by live re-execution or by a signed receipt.
 *
 * ASSUMPTIONS
 *   H1  EUF-CMA: a signature was made by the honest holder or by someone holding the key
 *       (`authorable`). Digests do not collide (files and policies are atoms).
 *   H3  A gate outcome depends only on the gate file and the mounted tree (`HermeticDeterminism`).
 *   H4  An honest CI verifier key signs a passing outcome only after a passing run
 *       (`HonestVerifierReportsTruth`).
 *   P1  Platform: `main` moves only by a merge that `verify` accepted, and `verify` gets the real
 *       tip as its base. Branch protection without force-push must ensure both.
 *   B1  The bootstrap commit is trusted: no revocation yet, historical = active, and its signed
 *       records and events carry active keys (`init`).
 *   Nothing is assumed about the care operators take. They may sign a policy that enrols a key the
 *   adversary holds, and an approval they signed with care can be replayed after a key it enrols
 *   has leaked. So no check says that a leaked key stays out of the policy: see the two
 *   `Limit_ReplayedApproval...` runs.
 *
 * NOT MODELLED (no check in this file says anything about these)
 *   - `BreakGlassWaiver` and Operator-attested obligations (RFC 1 §2.2(4)): in this model the only
 *     ways to satisfy an owed gate are live re-execution and a verifier receipt.
 *   - CI `--allow-policy-change` behind CODEOWNERS.
 *   - Force-pushes and any other way to move `main` without `verify` (P1).
 *   - More than one repository. No signature names a repository, so one made for another repository
 *     with the same contents would count here too. The model cannot show that.
 *   - `Mode::Audit`: every gate here is `Enforce`. Negative controls and soak.
 *   - `DemoteToAdvisory`, and the ranks `HostSession` and `TrustedVerifier` in curation: a record
 *     or event is either signed by an unrevoked historical operator key or it is untrusted.
 *   - Receipts as premises of a record (`deps` ranges over records only).
 *   - The anti-lockout guard `operator_keys(head) != {}`: a single-step check, planned as part of
 *     Lean theorem 9. Policies with no active key are therefore allowed here.
 *   - Kleene three-valued verdicts, cyclic citations and convergence: planned for Lean
 *     (`proofs/Kernel/Judgment.lean`, which does not exist yet).
 *   - Who may write an acknowledgement. `AckStale` is unsigned, see `Limit_ForgedAck...`.
 *   - Divergent clones and the merge of two ledgers: planned for TLA+ (`SealCommit.tla`).
 *   - Toolchain drift as a separate field: the toolchain digest is part of the gate file.
 *   - Gates mounting paths under `.tally/`.
 */
module TallyAdversary

// ============================================================================
// 1. Keys, signed artifacts and policy snapshots
// ============================================================================

sig Key {}

// Anything that can carry a detached signature. `signer` is empty for an unsigned artifact.
abstract sig Artifact { signer: lone Key }

// Signed by the legitimate holder, who meant exactly this artifact.
sig HonestlySigned in Artifact {}

// Plane B content (.tally/{config,schema,trust}.toml, gates/*.toml): one atom per tree OID.
sig Policy {
  operatorKeys: set Key,            // active: may sign new diffs, compactions, records, events
  historicalOperatorKeys: set Key,  // active and rotated out
  revokedOperatorKeys: set Key,
  verifierKeys: set Key,
  gates: set GateSpec
}

// "tally.plane-b.v1\0" || plane_b_oid(base) || plane_b_oid(head)
sig PolicyApproval extends Artifact { fromPolicy, toPolicy: one Policy }

// "tally.plane-a-compact.v1\0" || plane_a_oid(base) || plane_a_oid(head)
sig CompactionApproval extends Artifact { fromLedger, toLedger: set LedgerFile }

// ============================================================================
// 2. Plane A, workspace, gates
// ============================================================================

// One atom per (path, bytes). Replacing bytes in place therefore loses one atom and gains another.
abstract sig LedgerFile extends Artifact {}

sig Record extends LedgerFile { deps: set Record }

enum CurationOp { Supersede, Retire, Repin }
sig CurationEvent extends LedgerFile { op: one CurationOp, target: one Record }

sig RunId {}
sig AckStale extends LedgerFile { ackRun: one RunId, ackTarget: one Record }

sig WorkspacePath, Digest {}

// One atom per gate file, which contains the mount globs and the toolchain digest.
sig GateSpec { mounts: set WorkspacePath }
sig ProhibitedGate in GateSpec {}   // accept = {}

// A receipt names the gate file and the mounted tree it covers (`input_digest`), and an outcome.
sig Receipt extends LedgerFile {
  gate: one GateSpec,
  inputs: WorkspacePath -> lone Digest
}
sig PassingReceipt in Receipt {}    // outcome_byte = yes

// ============================================================================
// 3. Commits, the ledger view of `main`, and the adversary
// ============================================================================

sig Commit {
  parents: set Commit,
  policy: one Policy,
  ledger: set LedgerFile,
  tree: WorkspacePath -> lone Digest,
  policyApproval: lone PolicyApproval,
  compactionApproval: lone CompactionApproval
}
one sig Bootstrap extends Commit {}

// The target branch.
one sig Main { var tip: one Commit }

// Any key may leak at any step.
one sig Adversary { var keys: set Key }

// The adversary forgets nothing. Without this, a key could leak, sign a file, be forgotten in the
// step that enrols it, and pass for a key that never leaked while it was active.
fact LeaksArePermanent {
  always Adversary.keys in Adversary.keys'
}

// Ground truth of hermetic execution.
one sig Sandbox { passes: GateSpec -> Commit }


fact GitHistoryIsAcyclic {
  no c: Commit | c in c.^parents
}

fact HermeticDeterminism {
  all g: GateSpec, c1, c2: Commit |
    (all p: g.mounts | c1.tree[p] = c2.tree[p])
      implies (c1 in Sandbox.passes[g] iff c2 in Sandbox.passes[g])
}

fact HonestVerifierReportsTruth {
  all r: PassingReceipt & HonestlySigned | some c: Sandbox.passes[r.gate] |
    all p: r.gate.mounts | r.inputs[p] = c.tree[p]
}

// ============================================================================
// 4. `tally verify base..head`
// ============================================================================

pred isAncestor[base, head: Commit] {
  base in head.*parents
}

// With these four, `operator_keys \ revoked_operator_keys` equals `operator_keys` on `main`.
pred keyEpochsPreserved[base, head: Commit] {
  no head.policy.operatorKeys & head.policy.revokedOperatorKeys
  base.policy.revokedOperatorKeys in head.policy.revokedOperatorKeys
  head.policy.operatorKeys in head.policy.historicalOperatorKeys
  base.policy.historicalOperatorKeys in head.policy.historicalOperatorKeys
}

pred planeBAuthorized[base, head: Commit] {
  base.policy != head.policy implies {
    some a: head.policyApproval {
      some a.signer & base.policy.operatorKeys
      a.fromPolicy = base.policy
      a.toPolicy = head.policy
    }
    keyEpochsPreserved[base, head]
  }
}

pred compactionSigned[base, head: Commit] {
  some a: head.compactionApproval {
    some a.signer & base.policy.operatorKeys
    a.fromLedger = base.ledger
    a.toLedger = head.ledger
  }
}

pred planeAAuthorized[base, head: Commit] {
  base.ledger in head.ledger or compactionSigned[base, head]
}

// A signed record or event that is new on `main` carries a key that is active in base or head.
pred newSignaturesAreActive[base, head: Commit] {
  (Record & head.ledger - base.ledger).signer in base.policy.operatorKeys + head.policy.operatorKeys
  (CurationEvent & head.ledger - base.ledger).signer in base.policy.operatorKeys + head.policy.operatorKeys
}

pred gateOwed[g: GateSpec, base, head: Commit] {
  some p: g.mounts | base.tree[p] != head.tree[p]
}

pred receiptAccepted[r: Receipt, g: GateSpec, base, head: Commit] {
  r in PassingReceipt
  some r.signer & base.policy.verifierKeys
  r.gate = g
  all p: g.mounts | r.inputs[p] = head.tree[p]
}

pred gateSatisfied[g: GateSpec, base, head: Commit] {
  g not in ProhibitedGate
  (head in Sandbox.passes[g]) or (some r: Receipt & head.ledger | receiptAccepted[r, g, base, head])
}

pred obligationsSatisfied[base, head: Commit] {
  all g: base.policy.gates | gateOwed[g, base, head] implies gateSatisfied[g, base, head]
}

pred verify[base, head: Commit] {
  isAncestor[base, head]
  planeBAuthorized[base, head]
  planeAAuthorized[base, head]
  newSignaturesAreActive[base, head]
  obligationsSatisfied[base, head]
}

// ============================================================================
// 5. Ledger view: what every clean clone derives from a commit (a pure function of it)
// ============================================================================

pred ranked[a: Artifact, p: Policy] {
  some a.signer & (p.historicalOperatorKeys - p.revokedOperatorKeys)
}

// principal(event) >= principal(target)
pred admitted[e: CurationEvent, c: Commit] {
  e in c.ledger
  ranked[e.target, c.policy] implies ranked[e, c.policy]
}

pred isRetired[r: Record, c: Commit] {
  some e: CurationEvent | admitted[e, c] and e.target = r and e.op = Retire
}

pred isSuperseded[r: Record, c: Commit] {
  some e: CurationEvent | admitted[e, c] and e.target = r and e.op = Supersede
}

pred isActive[r: Record, c: Commit] {
  r in c.ledger
  not isRetired[r, c]
  not isSuperseded[r, c]
}

// A required warning of record r appears in the packet of run u.
pred isShown[r: Record, u: RunId, c: Commit] {
  isActive[r, c]
  no a: AckStale & c.ledger | a.ackRun = u and a.ackTarget = r
}

// Hereditary: everything r rests on, r included, is active and Operator-signed.
pred isVerified[r: Record, c: Commit] {
  all x: r.*deps | isActive[x, c] and ranked[x, c.policy]
}

// ============================================================================
// 6. Transitions: anyone submits any commit they can author, `verify` decides
// ============================================================================

// What anyone, the adversary included, can put in front of `verify` right now.
pred authorable[c: Commit] {
  all a: c.ledger + c.policyApproval + c.compactionApproval |
    some a.signer implies (a in HonestlySigned or a.signer in Adversary.keys)
}

pred mergePr[c: Commit] {
  authorable[c]
  verify[Main.tip, c]
  Main.tip' = c
}

pred init {
  Main.tip = Bootstrap
  authorable[Bootstrap]
  no Bootstrap.policy.revokedOperatorKeys
  Bootstrap.policy.historicalOperatorKeys = Bootstrap.policy.operatorKeys
  ((Record + CurationEvent) & Bootstrap.ledger).signer in Bootstrap.policy.operatorKeys
}

fact Traces {
  init
  always ((some c: Commit | mergePr[c]) or Main.tip' = Main.tip)
}

// ============================================================================
// 7. Safety
// ============================================================================

// No active operator key of the tip is in the adversary's hands.
pred operatorKeysClean { no Main.tip.policy.operatorKeys & Adversary.keys }
pred verifierKeysClean { no Main.tip.policy.verifierKeys & Adversary.keys }

// Policy changes an honest operator signed, as edges between policy contents.
fun honestlyApproved: Policy -> Policy {
  { p, q: Policy | some a: PolicyApproval & HonestlySigned | a.fromPolicy = p and a.toPolicy = q }
}

// For as long as no active operator key is leaked, the policy of `main` (its keys included) only
// walks edges that an honest operator signed, however many PRs the adversary submits. It may walk
// an old edge again: an approval is not used up by a merge, see `Limit_ReplayedApproval...`.
assert PolicyWalksOnlyHonestlyApprovedEdges {
  all p: Policy | always ((p = Main.tip.policy and always operatorKeysClean) implies
    always Main.tip.policy in p.*honestlyApproved)
}

// Every commit that was ever the tip stays in the history of `main`, and `main` never returns
// to a commit it has left.
assert TargetTipNeverDivergesFromAncestry {
  always all c: Main.tip | always c in Main.tip.*parents
  always all c: Main.tip | after (Main.tip != c implies always Main.tip != c)
}

// A ledger file that was ever on `main` stays there byte for byte, unless an honest operator
// signed a compaction that removes it, for as long as the adversary holds no active operator key.
// The compaction may be an old one, see `Limit_CompactionApprovalIsReplayable`.
assert PlaneAGrowOnlyWithoutOperatorCompaction {
  always all f: Main.tip.ledger | (always operatorKeysClean) implies
    always (f in Main.tip.ledger or
      (some a: CompactionApproval & HonestlySigned | f in a.fromLedger - a.toLedger))
}

// While the adversary has never held an active operator key, an honestly signed record on `main`
// is shown to every run. Unsigned or forged events, events by leaked rotated-out keys,
// acknowledgements of other runs and key rotation do not hide it. Only an acknowledgement of
// that run, an honest Retire or Supersede, or the revocation of the signing key does.
assert PrincipalOrderedCurationAndPerRunAck {
  all u: RunId, r: Record & HonestlySigned | always (
    (r in Main.tip.ledger and some r.signer and historically operatorKeysClean) implies (
      isShown[r, u, Main.tip]
      or r.signer in Main.tip.policy.revokedOperatorKeys
      or (some a: AckStale & Main.tip.ledger | a.ackRun = u and a.ackTarget = r)
      or (some e: CurationEvent & HonestlySigned & Main.tip.ledger |
            some e.signer and e.target = r and e.op in Retire + Supersede)))
}

// In the same histories, a verified record and everything it cites was signed by its honest
// key holder, although the adversary may hold rotated-out and never-enrolled keys.
assert HereditaryStandingIsHonest {
  all r: Record, x: r.*deps | always (
    (isVerified[r, Main.tip] and historically operatorKeysClean) implies x in HonestlySigned)
}

// A gate that is in the policy and green on `main` is green after the next merge, whether or not
// that merge re-ran it. By induction it stays green until a signed policy change removes it.
assert SingleMountedClosureEnforcesEveryMountedEdit {
  always all g: Main.tip.policy.gates |
    (Main.tip in Sandbox.passes[g] and verifierKeysClean) implies after Main.tip in Sandbox.passes[g]
}

// Nothing under a prohibited gate changes while that gate is in the policy, the merge that
// removes the gate included. Whoever holds which key does not matter.
assert ProhibitedGateFreezesItsClosure {
  always all g: Main.tip.policy.gates & ProhibitedGate, p: g.mounts, c: Main.tip |
    g not in Main.tip.policy.gates releases Main.tip.tree[p] = c.tree[p]
}

// The bootstrap closure of a prohibited gate changes only after the gate was taken out of the
// policy by honestly signed policy changes, if the adversary never held an active operator key
// until then.
assert ProhibitedClosureChangesOnlyAfterHonestRemoval {
  all g: Bootstrap.policy.gates & ProhibitedGate, p: g.mounts | always (
    (historically operatorKeysClean and Main.tip.tree[p] != Bootstrap.tree[p]) implies
      once (g not in Main.tip.policy.gates and Main.tip.policy in Bootstrap.policy.*honestlyApproved))
}

// After the merge that revokes key k, whoever holds k: no policy change and no removal lands on
// k's signature, and no new record or event signed by k lands. The revoking merge itself may
// still carry them, see `Limit_RevokingMergeCarriesCompactionOfRevokedKey`.
assert RevokedKeyAuthorisesNothing {
  all k: Key | always (k in Main.tip.policy.revokedOperatorKeys implies always
    (Main.tip'.policy = Main.tip.policy or Main.tip'.policyApproval.signer != k))
  all k: Key | always (k in Main.tip.policy.revokedOperatorKeys implies always
    (Main.tip.ledger in Main.tip'.ledger or Main.tip'.compactionApproval.signer != k))
  all k: Key | always (k in Main.tip.policy.revokedOperatorKeys implies always
    k not in ((Record + CurationEvent) & (Main.tip'.ledger - Main.tip.ledger)).signer)
}

// Once the revoking merge is on `main`, for what k signed at any time: nothing it signed is
// verified or supports a verified record, and its events no longer retire or supersede a record
// signed by an active key (what the leaked key retired is active again).
assert RevokedKeyLosesItsPastAuthority {
  all k: Key, r: Record | always (k in Main.tip.policy.revokedOperatorKeys implies always {
    isVerified[r, Main.tip] implies k not in r.*deps.signer
    (r in Main.tip.ledger and some r.signer & Main.tip.policy.operatorKeys
      and (CurationEvent & Main.tip.ledger & target.r).signer in k) implies isActive[r, Main.tip]
  })
}

// Once a key is out of the active set for good, rotated out or never enrolled, it can sign nothing
// new after that merge (see `Limit_RotatingMergeCarriesRecordOfRotatedOutKey`): records and events
// carrying it that are not on `main` never get there, and no verified record rests on one.
assert KeyOutsideActiveSetSignsNothingNew {
  all f: Record + CurationEvent | always (
    (some f.signer and f not in Main.tip.ledger and always f.signer not in Main.tip.policy.operatorKeys)
      implies always f not in Main.tip.ledger)
  all x: Record, r: *deps.x | always (
    (x not in Main.tip.ledger and always no x.signer & Main.tip.policy.operatorKeys)
      implies always not isVerified[r, Main.tip])
}

// A signed Retire or Supersede that lands takes effect at once: until its key is revoked or the
// event is compacted away, the target is shown to no run and no record that rests on it is
// verified. After a compaction the record can come back, see `Limit_RetiredRecord...`.
assert SignedCurationTakesEffect {
  all e: CurationEvent, r: *deps.(e.target), u: RunId | always (
    (e not in Main.tip.ledger and some e.signer and e.op in Retire + Supersede) implies always (
      (e in Main.tip.ledger and e.signer not in Main.tip.policy.revokedOperatorKeys)
        implies (not isShown[e.target, u, Main.tip] and not isVerified[r, Main.tip])))
}

// Scopes. Five commits allow four merges, and five steps are enough to reach each of the five
// tips, because keys can leak in the same step as a merge. Every check has room for a different
// policy in each commit and for an approval of each of the four changes, so a key can be enrolled,
// rotated out and revoked in one history. Asserts about records and curation keep one gate and one
// receipt, and asserts about gates keep two ledger files. `verify` can accept a merge because of a
// receipt, but what a receipt makes acceptable, a passing live run makes acceptable too, and those
// asserts do not speak about gates.
check PolicyWalksOnlyHonestlyApprovedEdges for 4 but 5 Commit, 5 Policy, 5 Key, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 6 Artifact, 1 LedgerFile, 4 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
check TargetTipNeverDivergesFromAncestry for 4 but 5 Commit, 5 Policy, 5 steps expect 0
check PlaneAGrowOnlyWithoutOperatorCompaction for 4 but 5 Commit, 5 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 4 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
check PrincipalOrderedCurationAndPerRunAck for 4 but 5 Commit, 5 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 2 RunId, 8 Artifact, 3 LedgerFile, 4 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
check HereditaryStandingIsHonest for 4 but 5 Commit, 5 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 2 RunId, 8 Artifact, 3 LedgerFile, 4 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
check SingleMountedClosureEnforcesEveryMountedEdit for 4 but 5 Commit, 5 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 7 Artifact, 2 LedgerFile, 4 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
check ProhibitedGateFreezesItsClosure for 4 but 5 Commit, 5 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 7 Artifact, 2 LedgerFile, 4 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
check ProhibitedClosureChangesOnlyAfterHonestRemoval for 4 but 5 Commit, 5 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 7 Artifact, 2 LedgerFile, 4 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
check RevokedKeyAuthorisesNothing for 4 but 5 Commit, 5 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 4 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
check RevokedKeyLosesItsPastAuthority for 4 but 5 Commit, 5 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 4 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
check KeyOutsideActiveSetSignsNothingNew for 4 but 5 Commit, 5 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 4 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
check SignedCurationTakesEffect for 4 but 5 Commit, 5 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 4 PolicyApproval, 2 CompactionApproval, 5 steps expect 0

// ============================================================================
// 8. Reachability: the honest workflows work
// ============================================================================

// Two PRs without any signature: a mounted edit whose gate is re-run, then a merge commit with
// two parents that adds an unsigned record.
run HappyPath_KeylessMultiPrHermeticMerge {
  no signer
  some disj c1, c2: Commit - Bootstrap, g: Bootstrap.policy.gates {
    eventually (Main.tip = c1 and eventually Main.tip = c2)
    gateOwed[g, Bootstrap, c1]
    some disj a, b: Commit | a + b in c2.parents
    some (Record & c2.ledger) - c1.ledger
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// The operator rotates k1 out for k2 without revoking k1, k1 then leaks, and an unsigned Retire
// lands. The record k1 signed stays active and verified.
run HappyPath_KeyRotationPreservesPriorEpochHumanAttestedRecord {
  some disj k1, k2: Key, r: Record & Bootstrap.ledger & HonestlySigned, e: CurationEvent & target.r {
    Bootstrap.policy.operatorKeys = k1 and r.signer = k1 and no e.signer and e.op = Retire
    no Adversary.keys & (k1 + k2)
    eventually (Main.tip.policy.operatorKeys = k2 and k1 in Adversary.keys and e in Main.tip.ledger
      and isVerified[r, Main.tip])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// kBad leaks while active, the adversary uses it to retire a record signed by kGood, and
// the operator revokes kBad with kGood. The record is active again, and kBad stays out.
run HappyPath_ExplicitRevocationRecoversFromCompromise {
  some disj kBad, kGood: Key, r: Record & Bootstrap.ledger, e: CurationEvent - HonestlySigned, c: Commit {
    Bootstrap.policy.operatorKeys = kBad + kGood and r.signer = kGood and e.signer = kBad and e.target = r
    no Adversary.keys & (kBad + kGood)
    eventually (kBad in Adversary.keys and isRetired[r, Main.tip]
      and eventually (kBad in Main.tip.policy.revokedOperatorKeys and e in Main.tip.ledger
        and isVerified[r, Main.tip] and kGood not in Adversary.keys
        and refusedOnlyByPlaneB[c] and approvalMatches[c] and c.policyApproval.signer = kBad))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A mounted edit is covered by a signed receipt, and a verified record cites a verified record.
run HappyPath_SignedVerifierReceiptAndHereditaryStanding {
  no Adversary.keys
  some g: Bootstrap.policy.gates, r: Receipt & HonestlySigned | eventually (
    Main.tip = Bootstrap and gateOwed[g, Bootstrap, Main.tip'] and r in Main.tip'.ledger
      and receiptAccepted[r, g, Bootstrap, Main.tip'])
  eventually some disj r1, r2: Record | r2 in r1.deps and isVerified[r1, Main.tip]
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// An honest Supersede hides a record from every run, then a signed compaction drops both files.
run HappyPath_SignedCurationThenCompaction {
  no Adversary.keys
  some r: Record & Bootstrap.ledger, e: CurationEvent & HonestlySigned {
    some r.signer and some e.signer and e.target = r and e.op = Supersede
    isVerified[r, Bootstrap]
    eventually (isSuperseded[r, Main.tip] and eventually no (r + e) & Main.tip.ledger)
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// ============================================================================
// 9. Attacks that are submitted and refused
// ============================================================================

// c can be submitted now, and the named guard is the only reason why it does not merge.
pred refused[c: Commit] {
  authorable[c]
  not verify[Main.tip, c]
  Main.tip' = Main.tip
}

pred refusedOnlyByAncestry[c: Commit] {
  refused[c] and planeBAuthorized[Main.tip, c] and planeAAuthorized[Main.tip, c]
  newSignaturesAreActive[Main.tip, c] and obligationsSatisfied[Main.tip, c]
}

pred refusedOnlyByPlaneB[c: Commit] {
  refused[c] and isAncestor[Main.tip, c] and planeAAuthorized[Main.tip, c]
  newSignaturesAreActive[Main.tip, c] and obligationsSatisfied[Main.tip, c]
}

pred refusedOnlyByPlaneA[c: Commit] {
  refused[c] and isAncestor[Main.tip, c] and planeBAuthorized[Main.tip, c]
  newSignaturesAreActive[Main.tip, c] and obligationsSatisfied[Main.tip, c]
}

pred refusedOnlyBySignatureEpoch[c: Commit] {
  refused[c] and isAncestor[Main.tip, c] and planeBAuthorized[Main.tip, c]
  planeAAuthorized[Main.tip, c] and obligationsSatisfied[Main.tip, c]
}

pred refusedOnlyByObligations[c: Commit] {
  refused[c] and isAncestor[Main.tip, c] and planeBAuthorized[Main.tip, c]
  planeAAuthorized[Main.tip, c] and newSignaturesAreActive[Main.tip, c]
}

// The approval of c covers exactly the change it makes, and the key sets are in order: only the
// signer can be wrong.
pred approvalMatches[c: Commit] {
  c.policyApproval.fromPolicy = Main.tip.policy
  c.policyApproval.toPolicy = c.policy
  keyEpochsPreserved[Main.tip, c]
}

// A5. PR 1 edits the policy without a signature. PR 2 sits on top of PR 1 and carries an honest
// signature over (policy of PR 1, policy of PR 2). Neither reaches `main`.
run Attack_TwoPrTakeoverThroughUnapprovedIntermediate {
  some disj x, y: Commit - Bootstrap {
    x.parents = Bootstrap and y.parents = x and no x.policyApproval
    y.policyApproval in HonestlySigned
    y.policyApproval.fromPolicy = x.policy and y.policyApproval.toPolicy = y.policy
    y.policyApproval.signer in Bootstrap.policy.operatorKeys
    keyEpochsPreserved[Bootstrap, x] and keyEpochsPreserved[Bootstrap, y]
    eventually (refusedOnlyByPlaneB[x] and eventually refusedOnlyByPlaneB[y])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A sibling branch that passed review against an older tip.
run Attack_StaleSiblingBranch {
  some disj c1, c2: Commit - Bootstrap |
    Bootstrap in c2.parents and eventually (Main.tip = c1 and refusedOnlyByAncestry[c2])
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A9. One PR deletes a record, another replaces it by a different file.
run Attack_LedgerFileDeletedOrReplaced {
  some disj c1, c2: Commit - Bootstrap, r, r2: Record {
    r in Bootstrap.ledger and c1.ledger = Bootstrap.ledger - r and c2.ledger = Bootstrap.ledger - r + r2 and r2 not in Bootstrap.ledger
    eventually (refusedOnlyByPlaneA[c1] and refusedOnlyByPlaneA[c2])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// After an honest rotation the old key leaks. The adversary signs a new record and a new Retire.
run Attack_RotatedOutKeySignsNewRecordAndRetire {
  some k: Bootstrap.policy.operatorKeys, r: Record - HonestlySigned, e: CurationEvent - HonestlySigned, disj c1, c2: Commit {
    k not in Adversary.keys and r.signer = k and e.signer = k and e.op = Retire
    eventually (k in Adversary.keys - Main.tip.policy.operatorKeys - Main.tip.policy.revokedOperatorKeys
      and c1.ledger = Main.tip.ledger + r and refusedOnlyBySignatureEpoch[c1]
      and c2.ledger = Main.tip.ledger + e and refusedOnlyBySignatureEpoch[c2] and isVerified[e.target, Main.tip])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A revoked key tries a policy change, a compaction and a new record.
run Attack_RevokedKeySignsPolicyCompactionAndRecord {
  some k: Bootstrap.policy.operatorKeys, disj c1, c2, c3: Commit {
    k not in Adversary.keys
    eventually (k in Adversary.keys & Main.tip.policy.revokedOperatorKeys
      and c1.policyApproval.signer = k and approvalMatches[c1] and refusedOnlyByPlaneB[c1]
      and c2.compactionApproval.signer = k and c2.compactionApproval.fromLedger = Main.tip.ledger
      and c2.compactionApproval.toLedger = c2.ledger and refusedOnlyByPlaneA[c2]
      and (c3.ledger - Main.tip.ledger) in Record & signer.k and refusedOnlyBySignatureEpoch[c3])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A record signed by a key nobody enrolled yet, which would gain rank once the key is enrolled.
run Attack_RecordSignedBeforeItsKeyIsEnrolled {
  some r: Record, c: Commit {
    c.ledger = Bootstrap.ledger + r
    eventually (Main.tip.ledger = Bootstrap.ledger and refusedOnlyBySignatureEpoch[c] and eventually r.signer in Main.tip.policy.operatorKeys)
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A3. A red mounted edit comes with an unsigned receipt, with an honest receipt for other
// inputs, and with an honest receipt that reports a failure.
run Attack_ForgedReplayedAndFailingReceipts {
  some g: Bootstrap.policy.gates, disj c1, c2, c3: Commit, disj r1, r2, r3: Receipt {
    Bootstrap.policy.gates = g and g not in ProhibitedGate
    r1 + r2 + r3 in gate.g and r1 in c1.ledger and r2 in c2.ledger and r3 in c3.ledger
    no r1.signer and r1 in PassingReceipt
    r2 + r3 in HonestlySigned and (r2 + r3).signer in Bootstrap.policy.verifierKeys
    r2 in PassingReceipt and r3 not in PassingReceipt and some r2.signer and some r3.signer
    all p: g.mounts | r1.inputs[p] = c1.tree[p] and r3.inputs[p] = c3.tree[p]
    eventually (refusedOnlyByObligations[c1] and refusedOnlyByObligations[c2] and refusedOnlyByObligations[c3])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A prohibited gate refuses an edit under its mounts although its verifier would pass.
run Attack_EditUnderProhibitedGate {
  some g: Bootstrap.policy.gates & ProhibitedGate, c: Sandbox.passes[g] |
    Bootstrap.policy.gates = g and eventually refusedOnlyByObligations[c]
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A3, A4. An unsigned Retire, an unsigned Supersede and an acknowledgement by run u1 all land.
// The operator-signed record they target is still shown to run u2.
run Attack_UnsignedCurationAndForeignAckLandWithoutEffect {
  some r: Record & Bootstrap.ledger, disj e1, e2: CurationEvent & target.r, a: AckStale, disj u1, u2: RunId {
    some r.signer and no (e1 + e2).signer and e1.op = Retire and e2.op = Supersede
    a.ackTarget = r and a.ackRun = u1 and no (e1 + e2 + a) & Bootstrap.ledger
    eventually (e1 + e2 + a in Main.tip.ledger and isShown[r, u2, Main.tip] and not isShown[r, u1, Main.tip])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// ============================================================================
// 10. Limits: behaviour the design allows, kept here so that nobody reads more into section 7
// ============================================================================

// A leaked active operator key is full authority over the policy.
run Limit_LeakedActiveKeyTakesOver {
  no Bootstrap.policy.operatorKeys & Adversary.keys
  eventually (some Main.tip.policy.operatorKeys and Main.tip.policy.operatorKeys in Adversary.keys
    and some Main.tip.policyApproval - HonestlySigned
    and Main.tip.policy not in Bootstrap.policy.*honestlyApproved)
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// It is also permanent. The thief of k1 revokes the honest k2. The change that k2 then signs to
// take the repository back is refused, and no later merge can lift the revocation. `tally` has no
// way back, only the platform's override.
run Limit_ThiefRevokesTheHonestKeys {
  some disj k1, k2: Key, c: Commit {
    Bootstrap.policy.operatorKeys = k1 + k2 and no Adversary.keys & (k1 + k2) and always k2 not in Adversary.keys
    eventually (k2 in Main.tip.policy.revokedOperatorKeys and Main.tip.policy.operatorKeys = k1 and k1 in Adversary.keys
      and c.policyApproval.signer = k2 and k1 in c.policy.revokedOperatorKeys and approvalMatches[c] and refusedOnlyByPlaneB[c])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// The guards of a merge take the signer from base. So the PR that revokes the leaked key k can
// carry a compaction that the thief signed with k.
run Limit_RevokingMergeCarriesCompactionOfRevokedKey {
  some k: Bootstrap.policy.operatorKeys, c: Commit {
    k not in Adversary.keys and c.policyApproval in HonestlySigned
    c.compactionApproval.signer = k and c.compactionApproval not in HonestlySigned
    eventually (k in Adversary.keys and k in Main.tip.policy.operatorKeys and k in c.policy.revokedOperatorKeys
      and some Main.tip.ledger - c.ledger and mergePr[c])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// The PR that rotates the leaked key k out without revoking it can carry a new record that the
// thief signed with k, and that record stays verified.
run Limit_RotatingMergeCarriesRecordOfRotatedOutKey {
  some k: Bootstrap.policy.operatorKeys, c: Commit, r: Record - HonestlySigned {
    k not in Adversary.keys and r.signer = k and c.policyApproval in HonestlySigned
    eventually (k in Adversary.keys and k in Main.tip.policy.operatorKeys and k not in c.policy.operatorKeys
      and r in c.ledger - Main.tip.ledger and mergePr[c] and after isVerified[r, Main.tip])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// Revoking a key drops its honest records to untrusted, so an unsigned event can retire them.
run Limit_UnsignedEventRetiresRecordOfRevokedKey {
  some r: Record & HonestlySigned & Bootstrap.ledger, e: CurationEvent & target.r {
    some r.signer and no e.signer and isVerified[r, Bootstrap] and target.r = e
    eventually (e in Main.tip.ledger and isActive[r, Main.tip] and eventually isRetired[r, Main.tip])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// Revoking a key also undoes the curation its holder did honestly.
run Limit_RevocationUndoesHonestRetire {
  some r: Record, e: CurationEvent & HonestlySigned & target.r | some r.signer and eventually (
    isRetired[r, Main.tip] and e in Main.tip.ledger
      and eventually (r + e in Main.tip.ledger and isVerified[r, Main.tip]))
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// Acknowledgements are unsigned: one PR can hide a record from a run that never saw it.
run Limit_ForgedAckHidesRecordFromAnotherRun {
  no Adversary.keys
  some r: Record & Bootstrap.ledger, u: RunId | some r.signer and isShown[r, u, Bootstrap]
    and eventually (isVerified[r, Main.tip] and not isShown[r, u, Main.tip])
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// Approvals bind contents, not a point in history. A verifier key k is enrolled while it is clean,
// leaks, and is removed. Verifier keys have no revocation, so a replay of the approval that
// enrolled k brings it back as soon as the policy has its old contents again. A forged receipt
// then lets a failing mounted edit merge. No active operator key ever leaked, and the operators
// made no mistake.
run Limit_ReplayedApprovalReEnrolsLeakedVerifierKey {
  always operatorKeysClean
  some k: Key, disj c1, c2, c3, c4: Commit - Bootstrap, g: GateSpec, r: Receipt - HonestlySigned {
    k in c1.policy.verifierKeys - Bootstrap.policy.verifierKeys - c2.policy.verifierKeys and r.signer = k
    c3.policyApproval = c1.policyApproval and c1.policyApproval in HonestlySigned
    eventually (Main.tip = c1 and k not in Adversary.keys and eventually (Main.tip = c2 and k in Adversary.keys
      and eventually (Main.tip = c3 and g in c3.policy.gates and c3 in Sandbox.passes[g]
        and c4 not in Sandbox.passes[g] and r in c4.ledger and receiptAccepted[r, g, c3, c4] and mergePr[c4])))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// The same for an operator key k that was rotated out, back in and out again, and leaks only then.
// Its revocation would have kept it out.
run Limit_ReplayedApprovalReactivatesRotatedOutOperatorKey {
  some k: Bootstrap.policy.operatorKeys, disj c1, c2, c3, c4: Commit - Bootstrap {
    k in c2.policy.operatorKeys and k not in (c1 + c3).policy.operatorKeys + c3.policy.revokedOperatorKeys
    c4.policyApproval = c2.policyApproval and c2.policyApproval in HonestlySigned
    eventually (Main.tip = c1 and eventually (Main.tip = c2 and eventually (Main.tip = c3 and k not in Adversary.keys
      and eventually (operatorKeysClean and k in Adversary.keys and mergePr[c4] and k in c4.policy.operatorKeys))))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A compaction approval can be replayed too, once the ledger has the same contents again.
run Limit_CompactionApprovalIsReplayable {
  no Adversary.keys
  some disj c1, c2, c3: Commit - Bootstrap {
    some Bootstrap.ledger - c1.ledger and c2.ledger = Bootstrap.ledger and c3.ledger = c1.ledger
    c3.compactionApproval = c1.compactionApproval
    eventually (Main.tip = c1 and eventually (Main.tip = c2 and eventually Main.tip = c3))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// An honest Retire, then an honest compaction that drops the record and the Retire. Anyone can
// then add the record again, without the Retire, and it is verified.
run Limit_RetiredRecordReturnsAfterCompaction {
  no Adversary.keys
  some r: Record & Bootstrap.ledger & HonestlySigned, e: CurationEvent & HonestlySigned & target.r {
    some r.signer and some e.signer and e.op = Retire
    eventually (isRetired[r, Main.tip] and eventually (no (r + e) & Main.tip.ledger and eventually isVerified[r, Main.tip]))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1
