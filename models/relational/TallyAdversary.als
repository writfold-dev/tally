/*
 * Alloy 6 temporal model of `tally verify` guarding a target branch against a multi-PR adversary.
 *
 * Spec:       docs/rfcs/2026-12-31-model-and-completeness-basis.md (RFC 1 §2.1-§2.3, §3.2-§3.4)
 *             docs/rfcs/2026-12-31-box-seal-verify-and-bridges.md (RFC 4 §3.2)
 * Boundary:   docs/rfcs/2026-12-31-verification-boundaries-and-formal-models.md (RFC 5 §4)
 * Run with:   models/relational/calibrate.py
 *
 * Evidence class: `bounded-model`. Every result holds for the scopes written on the commands
 * (4 commits and 5 steps for a check, `HonestChangeLands` 3 and 3), not for unbounded histories.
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
 *   - Key epochs: active, historical and revoked keys, for operators and (PROPOSED) for verifiers.
 *   - The owner's override (`--allow-policy-change`), operator attestations of a gate, and
 *     break-glass waivers. A waived or attested gate is never shown as passed (charter O1).
 *   - Curation (Retire, Supersede, Repin) ordered by principal, per-run acknowledgements and
 *     hereditary standing, recomputed from whatever is on `main`.
 *   - Gates over one mounted closure, satisfied by live re-execution, by a signed receipt, or by an
 *     operator's word.
 *
 * ASSUMPTIONS
 *   H1  EUF-CMA: a signature was made by the honest holder or by someone holding the key
 *       (`authorable`). Digests do not collide (files and policies are atoms).
 *   H3  A gate outcome depends only on the gate file and the mounted tree (`HermeticDeterminism`).
 *   H4  An honest CI verifier key signs a passing outcome only after a passing run
 *       (`HonestVerifierReportsTruth`).
 *   P1  Platform: `main` moves only by a merge that `verify` accepted, and `verify` gets the real
 *       tip as its base. Branch protection without force-push must ensure both.
 *   B1  The trust anchor is trusted: its key sets are in order, and what is signed in its ledger
 *       carries keys that are or were active (`init`). It may be any point in a project's life.
 *   A1  The override is the owner's act: the adversary cannot use it (charter AS3, F2). The platform
 *       decides that, not `verify`.
 *   L1  A leaked key stays leaked (`LeaksArePermanent`).
 *   Of these only H1 (charter AS1) and A1 are in the accepted charter. The others are proposed.
 *   Nothing is assumed about the care operators take. They may sign a policy that enrols a key the
 *   adversary holds, and an approval they signed with care can be replayed after a key it enrols
 *   has leaked. So no check says that a leaked key stays out of the policy: see the two
 *   `Limit_ReplayedApproval...` runs.
 *
 * NOT MODELLED (no check in this file says anything about these)
 *   - Force-pushes and any other way to move `main` without `verify` (P1).
 *   - More than one repository. No signature names a repository, so one made for another repository
 *     with the same contents would count here too. The model cannot show that.
 *   - `Mode::Audit`: every gate here is `Enforce`. Negative controls and soak.
 *   - Pins. So `Repin` has no effect here.
 *   - `DemoteToAdvisory`, and the ranks `HostSession` and `TrustedVerifier` in curation: a record
 *     or event is either signed by an unrevoked historical operator key or it is untrusted.
 *   - Receipts as premises of a record (`deps` ranges over records only).
 *   - Kleene three-valued verdicts, cyclic citations and convergence: planned for Lean
 *     (`proofs/Kernel/Judgment.lean`, which does not exist yet).
 *   - Who may write an acknowledgement. `AckStale` is unsigned, see `Limit_ForgedAck...`.
 *   - A clone with commits or local files that were never pushed, and a machine that disappears with
 *     them. Two clones that both push are modelled: see `HappyPath_TwoClones...`.
 *   - `content_tree_sha`: a waiver binds the workspace tree here, without the policy and the ledger.
 *   - Unsigned local receipts, `gate status` and `seal`: what one machine shows before a merge. O1
 *     speaks about them too (charter, section 2b).
 *   - Every verb of the charter but `verify`. Records, receipts and events are simply in a commit.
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

// The legitimate holder of the key meant exactly this artifact.
sig MeantByHolder in Artifact {}

// Signed by its legitimate holder. An honest signature always has a signer.
fun HonestlySigned: set Artifact { MeantByHolder & signer.Key }

// Plane B content (.tally/{config,schema,trust}.toml, gates/*.toml): one atom per tree OID.
sig Policy {
  operatorKeys: set Key,            // active: may sign new diffs, compactions, records, events
  historicalOperatorKeys: set Key,  // active and rotated out
  revokedOperatorKeys: set Key,
  verifierKeys: set Key,            // active: may sign new receipts
  historicalVerifierKeys: set Key,  // PROPOSED, in no RFC: active and rotated out
  revokedVerifierKeys: set Key,     // PROPOSED, in no RFC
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
sig HumanGate in GateSpec {}        // "human_attested" in accept

// A receipt names the gate file and the mounted tree it covers (`input_digest`), and an outcome.
sig Receipt extends LedgerFile {
  gate: one GateSpec,
  inputs: WorkspacePath -> lone Digest
}
sig PassingReceipt in Receipt {}    // outcome_byte = yes

// An operator's signed word on one gate, in place of a run. An attestation counts for the mounted
// tree it names. A break-glass waiver counts for one whole tree.
sig OperatorWord extends LedgerFile {
  about: one GateSpec,
  covers: WorkspacePath -> lone Digest
}
sig Waiver in OperatorWord {}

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

// Commits for which the owner made the platform run `verify --allow-policy-change`.
sig OwnerOverride in Commit {}

// The target branch, and the commit that somebody asks to merge now, if any.
one sig Main { var tip: one Commit, var asked: lone Commit }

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

// With the first four, `operator_keys \ revoked_operator_keys` equals `operator_keys` on `main`.
// The last four are the same rules for verifier keys (PROPOSED).
pred keyEpochsPreserved[base, head: Commit] {
  no head.policy.operatorKeys & head.policy.revokedOperatorKeys
  base.policy.revokedOperatorKeys in head.policy.revokedOperatorKeys
  head.policy.operatorKeys in head.policy.historicalOperatorKeys
  base.policy.historicalOperatorKeys in head.policy.historicalOperatorKeys
  no head.policy.verifierKeys & head.policy.revokedVerifierKeys
  base.policy.revokedVerifierKeys in head.policy.revokedVerifierKeys
  head.policy.verifierKeys in head.policy.historicalVerifierKeys
  base.policy.historicalVerifierKeys in head.policy.historicalVerifierKeys
}

pred policyChangeSigned[base, head: Commit] {
  some a: head.policyApproval {
    some a.signer & base.policy.operatorKeys
    a.fromPolicy = base.policy
    a.toPolicy = head.policy
  }
}

pred planeBAuthorized[base, head: Commit] {
  base.policy != head.policy implies {
    policyChangeSigned[base, head] or head in OwnerOverride
    some head.policy.operatorKeys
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

// What is new on `main` and signed carries a key that is active in base or head. The line about
// receipts is PROPOSED with the history of verifier keys: without it a rotated-out verifier key
// that leaks could still sign receipts that count as history.
pred newSignaturesAreActive[base, head: Commit] {
  (Record & head.ledger - base.ledger).signer in base.policy.operatorKeys + head.policy.operatorKeys
  (CurationEvent & head.ledger - base.ledger).signer in base.policy.operatorKeys + head.policy.operatorKeys
  (OperatorWord & head.ledger - base.ledger).signer in base.policy.operatorKeys + head.policy.operatorKeys
  (Receipt & head.ledger - base.ledger).signer in base.policy.verifierKeys + head.policy.verifierKeys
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

// RFC 4 §3.2(4). `covers` of an attestation is compared under the mounts, of a waiver everywhere.
pred wordAccepted[w: OperatorWord, g: GateSpec, base, head: Commit] {
  w.about = g
  some w.signer & base.policy.operatorKeys
  w in Waiver implies w.covers = head.tree
  w not in Waiver implies (g in HumanGate and all p: g.mounts | w.covers[p] = head.tree[p])
}

pred gateSatisfied[g: GateSpec, base, head: Commit] {
  g not in ProhibitedGate
  (head in Sandbox.passes[g])
    or (some r: Receipt & head.ledger | receiptAccepted[r, g, base, head])
    or (some w: OperatorWord & head.ledger | wordAccepted[w, g, base, head])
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

// The ledger shows a check as passed: a verifier signed the passing receipt. A waiver or an
// attestation is never shown like this.
pred shownAsPassed[r: Receipt, c: Commit] {
  r in c.ledger
  r in PassingReceipt
  some r.signer & (c.policy.historicalVerifierKeys - c.policy.revokedVerifierKeys)
}

// ============================================================================
// 6. Transitions: anyone submits any commit they can author, `verify` decides
// ============================================================================

// What anyone, the adversary included, can put in front of `verify` right now.
pred authorable[c: Commit] {
  all a: c.ledger + c.policyApproval + c.compactionApproval |
    some a.signer implies (a in HonestlySigned or a.signer in Adversary.keys)
}

// What `verify` decides about the commit that is asked for.
pred mergePr[c: Commit] { verify[Main.tip, c] }

// c is asked for now, and lands.
pred merges[c: Commit] { Main.asked = c and mergePr[c] }

// The trust anchor (RFC 1 §2.1) is any point in the life of a project, not only its first commit:
// keys may have been rotated, revoked and leaked before. What is trusted is that the key sets are in
// order and that what is signed in the ledger carries a key that is or was active. Every state that
// `main` can reach is such a point (`EveryStateCouldBeTheAnchor`), so a check that looks at one merge
// from any anchor also speaks about that merge at the end of a long history.
pred init {
  Main.tip = Bootstrap
  authorable[Bootstrap]
  no Bootstrap.policy.operatorKeys & Bootstrap.policy.revokedOperatorKeys
  Bootstrap.policy.operatorKeys in Bootstrap.policy.historicalOperatorKeys
  ((Record + CurationEvent + OperatorWord) & Bootstrap.ledger).signer in Bootstrap.policy.historicalOperatorKeys
  no Bootstrap.policy.verifierKeys & Bootstrap.policy.revokedVerifierKeys
  Bootstrap.policy.verifierKeys in Bootstrap.policy.historicalVerifierKeys
  (Receipt & Bootstrap.ledger).signer in Bootstrap.policy.historicalVerifierKeys
}

fact Traces {
  init
  always (some Main.asked implies authorable[Main.asked])
  always Main.tip' = ((some c: Main.asked | mergePr[c]) implies Main.asked else Main.tip)
}

// ============================================================================
// 7. Safety
// ============================================================================

// HOW TO READ THE CHECKS. The adversary can make its own keys active, so "as long as no active key
// is leaked" is a condition it can switch off with the very merge that a check is about. Two forms
// are used, and both still speak about the state in which the condition first fails:
//   - forward:  `operatorKeysClean implies after Q`. The keys are those before the merge. Step by
//     step, Q holds up to and including the first state with a leaked active key;
//   - backward: `operatorKeysCleanBefore implies Q`. No earlier state had a leaked active key.

// No active key of the tip is in the adversary's hands.
pred operatorKeysClean { no Main.tip.policy.operatorKeys & Adversary.keys }
pred verifierKeysClean { no Main.tip.policy.verifierKeys & Adversary.keys }

// In no earlier state was an active key in the adversary's hands. The bootstrap state has no earlier
// one, and there the keys themselves must be clean.
pred operatorKeysCleanBefore { historically operatorKeysClean or before historically operatorKeysClean }
pred verifierKeysCleanBefore { historically verifierKeysClean or before historically verifierKeysClean }

// Policy changes the owner made, as edges between policy contents: signed by an honest operator, or
// let in by the owner's override (assumed to be the owner's, charter AS3).
fun ownersEdges: Policy -> Policy {
  { p, q: Policy | (some a: PolicyApproval & HonestlySigned | a.fromPolicy = p and a.toPolicy = q)
      or q in OwnerOverride.policy }
}

// Active keys that the adversary holds. After a clean state, these are keys that the last merge made
// active, or that leaked during it. That only the owner can have made them active is what
// `PolicyWalksOnlyHonestlyApprovedEdges` says; the other checks do not say it again.
fun adversarysKeys: set Key { Main.tip.policy.operatorKeys & Adversary.keys }

// Something on `main` ends the standing of x: its key is revoked, a signed Retire or Supersede is
// there, or x is gone, which takes an honest compaction (`PlaneAGrowOnly...`). An event counts if it
// is honest. The one exception is an event by a key that the last merge enrolled and that the
// adversary held already, see `Limit_EnrollingMerge...`.
pred endedBySigner[x: Record] {
  some x.signer & Main.tip.policy.revokedOperatorKeys
    or x not in Main.tip.ledger
    or (some e: CurationEvent & Main.tip.ledger & target.x | e.op in Retire + Supersede
          and (e in HonestlySigned or some e.signer & adversarysKeys))
}

// A merge in a state without a leaked active operator key changes the policy of `main` (its keys
// included) only along an edge that the owner made. So from any such state on, up to and including
// the first one with a leaked key, the policy walks the owner's edges only, however many PRs the
// adversary submits. It may walk an old edge again: an approval is not used up by a merge, see
// `Limit_ReplayedApproval...`.
assert PolicyWalksOnlyHonestlyApprovedEdges {
  all p: Policy | always ((p = Main.tip.policy and operatorKeysClean) implies
    after (Main.tip.policy = p or p -> Main.tip.policy in ownersEdges))
}

// Every state is one that the checks could have started from: see `init`. Written out again, so that
// a change of `init` alone is seen.
assert EveryStateCouldBeTheAnchor {
  all k: Key | always {
    k in Main.tip.policy.operatorKeys implies (k in Main.tip.policy.historicalOperatorKeys and k not in Main.tip.policy.revokedOperatorKeys)
    k in Main.tip.policy.verifierKeys implies (k in Main.tip.policy.historicalVerifierKeys and k not in Main.tip.policy.revokedVerifierKeys)
  }
  all f: LedgerFile | always ((f in Main.tip.ledger and some f.signer) implies {
    f in Record + CurationEvent + OperatorWord implies f.signer in Main.tip.policy.historicalOperatorKeys
    f in Receipt implies f.signer in Main.tip.policy.historicalVerifierKeys
  })
}

// Every commit that was ever the tip stays in the history of `main`, and `main` never returns
// to a commit it has left.
assert TargetTipNeverDivergesFromAncestry {
  always all c: Main.tip | always c in Main.tip.*parents
  always all c: Main.tip | after (Main.tip != c implies always Main.tip != c)
}

// A merge in a state without a leaked active operator key leaves every ledger file of `main` there
// byte for byte, unless an honest operator signed a compaction that removes it. The compaction may
// be an old one, see `Limit_CompactionApprovalIsReplayable`.
assert PlaneAGrowOnlyWithoutOperatorCompaction {
  all f: LedgerFile | always ((f in Main.tip.ledger and operatorKeysClean) implies
    after (f in Main.tip.ledger or (some a: CompactionApproval & HonestlySigned | f in a.fromLedger - a.toLedger)))
}

// An honestly signed record on `main` that a run is shown stays shown to that run after the next
// merge. Unsigned or forged events, events by leaked rotated-out keys, acknowledgements of other
// runs and key rotation do not hide it. Only a new acknowledgement of that run, a new honest Retire
// or Supersede, an honest compaction, or a revocation by the owner does, and a forged event that
// comes in the merge that enrols its key (`Limit_EnrollingMerge...`). What happens to a record whose
// key is already revoked is in `Limit_UnsignedEventRetiresRecordOfRevokedKey`.
assert PrincipalOrderedCurationAndPerRunAck {
  all u: RunId, r: Record & HonestlySigned | always (
    (isShown[r, u, Main.tip] and r.signer not in Main.tip.policy.revokedOperatorKeys and operatorKeysClean) implies after (
      isShown[r, u, Main.tip] or endedBySigner[r]
      or (some a: AckStale & Main.tip.ledger | a.ackRun = u and a.ackTarget = r)))
}

// Charter O1, "a record is shown as attested only under an operator's signature". A record that is
// new on `main` and not signed by the honest holder of its key is not verified when it lands,
// although the adversary may hold rotated-out and never-enrolled keys. And a record is verified only
// if all it cites is.
assert HereditaryStandingIsHonest {
  all x: Record - HonestlySigned | always ((x not in Main.tip.ledger and operatorKeysClean) implies
    after (not isVerified[x, Main.tip] or some x.signer & adversarysKeys))
  all r: Record, x: r.*deps | always (isVerified[r, Main.tip] implies (isVerified[x, Main.tip] and some x.signer))
}

// Charter O1, "an honest rotation lowers neither", for records. A record that is verified stays
// verified after the next merge, whichever keys it rotates.
assert HonestRecordStaysVerified {
  all r: Record | always ((isVerified[r, Main.tip] and operatorKeysClean) implies
    after (isVerified[r, Main.tip] or some x: r.*deps | endedBySigner[x]))
}

// And it is verified from the start: a record that lands with the signature of a key that is active
// before and after the merge, and that cites nothing or only verified records, is verified and shown
// to every run, unless there is something against it or what it cites.
assert SignedRecordIsVerifiedWhenItLands {
  all r: Record | always (
    (r not in Main.tip.ledger and some r.signer & Main.tip.policy.operatorKeys and all x: r.^deps | isVerified[x, Main.tip]) implies
      after ((r in Main.tip.ledger and some r.signer & Main.tip.policy.operatorKeys
          and no (target + ackTarget).(r.*deps) & Main.tip.ledger and r.*deps in Main.tip.ledger
          and no r.*deps.signer & Main.tip.policy.revokedOperatorKeys)
        implies (isVerified[r, Main.tip] and all u: RunId | isShown[r, u, Main.tip])))
}

// Charter O1, "a check is shown as passed only for a run that ... a verifier signed". A receipt that
// is new on `main` is shown as passed only if it reports a pass and an honest verifier, who ran the
// gate (H4), signed it. Leaked rotated-out keys do not help.
assert OnlyHonestReceiptsAreShownAsPassed {
  all r: Receipt | always ((r not in Main.tip.ledger and verifierKeysClean) implies
    after (not shownAsPassed[r, Main.tip] or r in HonestlySigned & PassingReceipt
      or some r.signer & Main.tip.policy.verifierKeys & Adversary.keys))
  all r: Receipt | always (shownAsPassed[r, Main.tip] implies r in Main.tip.ledger & PassingReceipt)
}

// Charter O1, "an honest rotation lowers neither", for checks. A passing receipt signed by an active
// verifier key is shown as passed from the merge that brings it, and after every later one until its
// key is revoked or a compaction removes it. Without the PROPOSED history of verifier keys this
// fails at the first rotation.
assert HonestReceiptStaysShownAsPassed {
  all r: PassingReceipt | always (
    (shownAsPassed[r, Main.tip] or (r not in Main.tip.ledger and some r.signer & Main.tip.policy.verifierKeys)) implies
      after (shownAsPassed[r, Main.tip] or some r.signer & Main.tip.policy.revokedVerifierKeys or r not in Main.tip.ledger))
}

// A gate that is in the policy and green on `main` is green after the next merge, whether or not
// that merge re-ran it, unless an operator put an honest word in its place. The keys are those of
// the state before the merge, so the merge cannot switch the condition off.
assert SingleMountedClosureEnforcesEveryMountedEdit {
  always all g: Main.tip.policy.gates |
    (Main.tip in Sandbox.passes[g] and verifierKeysClean and operatorKeysClean) implies after
      (Main.tip in Sandbox.passes[g] or some OperatorWord & HonestlySigned & about.g & Main.tip.ledger)
}

// Nothing under a prohibited gate changes while that gate is in the policy, the merge that
// removes the gate included. Whoever holds which key does not matter.
assert ProhibitedGateFreezesItsClosure {
  always all g: Main.tip.policy.gates & ProhibitedGate, p: g.mounts, c: Main.tip |
    g not in Main.tip.policy.gates releases Main.tip.tree[p] = c.tree[p]
}

// The bootstrap closure of a prohibited gate changes only after the gate was taken out of the
// policy by an earlier merge, through changes the owner made, if no active operator key was leaked
// before. One merge that removes the gate and edits under it is refused.
assert ProhibitedClosureChangesOnlyAfterHonestRemoval {
  all g: Bootstrap.policy.gates & ProhibitedGate, p: g.mounts | always (
    (operatorKeysCleanBefore and Main.tip.tree[p] != Bootstrap.tree[p]) implies
      before once (g not in Main.tip.policy.gates and Main.tip.policy in Bootstrap.policy.*ownersEdges))
}

// After the merge that revokes key k, whoever holds k: no policy change and no removal lands on
// k's signature, and no new record or event signed by k lands. The revoking merge itself may
// still carry them, see `Limit_RevokingMergeCarriesCompactionOfRevokedKey`.
assert RevokedKeyAuthorisesNothing {
  all k: Key | always (k in Main.tip.policy.revokedOperatorKeys implies always
    (Main.tip'.policy = Main.tip.policy or Main.tip'.policyApproval.signer != k or Main.tip' in OwnerOverride))
  all k: Key | always (k in Main.tip.policy.revokedOperatorKeys implies always
    (Main.tip.ledger in Main.tip'.ledger or Main.tip'.compactionApproval.signer != k))
  all k: Key | always (k in Main.tip.policy.revokedOperatorKeys implies always
    k not in ((Record + CurationEvent + OperatorWord) & (Main.tip'.ledger - Main.tip.ledger)).signer)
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

// A key outside the active set, rotated out or never enrolled, signs nothing new: a record, event or
// operator's word carrying it that is not on `main` does not get there before a merge makes the key
// active, and until then no verified record rests on one. The merges that take a key out of the
// active set or into it can carry such files, see `Limit_RotatingMerge...` and `Limit_EnrollingMerge...`.
assert KeyOutsideActiveSetSignsNothingNew {
  all f: Record + CurationEvent + OperatorWord | always (
    (some f.signer and f not in Main.tip.ledger and f.signer not in Main.tip.policy.operatorKeys) implies
      (always f not in Main.tip.ledger
        or f not in Main.tip.ledger until f.signer in Main.tip.policy.operatorKeys))
  all x: Record, r: *deps.x | always (
    (x not in Main.tip.ledger and no x.signer & Main.tip.policy.operatorKeys) implies
      (always not isVerified[r, Main.tip]
        or not isVerified[r, Main.tip] until some x.signer & Main.tip.policy.operatorKeys))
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

// The gate is not a wall: a change that needs no favour lands when it is asked for. The conditions
// are written out here from the meaning of the sets, and use no predicate of `verify`, so a guard
// that refuses too much is seen. They ask for a signer that is active before and after the merge,
// so the answer to question 4 of RFC 5 §4.1 does not matter.
pred ownersPolicyChange[c: Commit] {
  some c.policy.operatorKeys
  c.policy.historicalOperatorKeys = Main.tip.policy.historicalOperatorKeys + c.policy.operatorKeys
  c.policy.historicalVerifierKeys = Main.tip.policy.historicalVerifierKeys + c.policy.verifierKeys
  Main.tip.policy.revokedOperatorKeys in c.policy.revokedOperatorKeys
  Main.tip.policy.revokedVerifierKeys in c.policy.revokedVerifierKeys
  no c.policy.operatorKeys & c.policy.revokedOperatorKeys
  no c.policy.verifierKeys & c.policy.revokedVerifierKeys
  c in OwnerOverride
    or some c.policyApproval & fromPolicy.(Main.tip.policy) & toPolicy.(c.policy) & signer.(Main.tip.policy.operatorKeys)
}
pred harmlessLedger[c: Commit] {
  Main.tip.ledger in c.ledger
    or (some a: c.compactionApproval & signer.(Main.tip.policy.operatorKeys) | a.fromLedger = Main.tip.ledger and a.toLedger = c.ledger)
  (c.ledger - Main.tip.ledger - Receipt - AckStale).signer in Main.tip.policy.operatorKeys & c.policy.operatorKeys
  (c.ledger & Receipt - Main.tip.ledger).signer in Main.tip.policy.verifierKeys & c.policy.verifierKeys
}
pred everyGateAnswered[c: Commit] {
  all g: Main.tip.policy.gates | (g.mounts <: c.tree) = (g.mounts <: Main.tip.tree) or (g not in ProhibitedGate and (
    c in Sandbox.passes[g]
    or (some r: PassingReceipt & c.ledger & gate.g & signer.(Main.tip.policy.verifierKeys) | (g.mounts <: r.inputs) = (g.mounts <: c.tree))
    or (some w: Waiver & c.ledger & about.g & signer.(Main.tip.policy.operatorKeys) | w.covers = c.tree)
    or (g in HumanGate and some w: (OperatorWord - Waiver) & c.ledger & about.g & signer.(Main.tip.policy.operatorKeys) | (g.mounts <: w.covers) = (g.mounts <: c.tree))))
}
assert HonestChangeLands {
  all c: Commit | always (
    (Main.asked = c and Main.tip in c.parents and harmlessLedger[c] and everyGateAnswered[c]
      and (c.policy = Main.tip.policy or ownersPolicyChange[c])) implies Main.tip' = c)
}

// Charter O2, PROVISIONAL (rows D3 and D4 are open, F2 is a default). In no state can a holder of
// leaked keys, or the loss of every key, make the owner's override fail: it enrols a
// fresh key, revokes every key that was active, and changes nothing else. What the override costs is
// in `Limit_TakingBackDropsHonestStanding`; that signatures alone are not enough is in
// `Limit_ThiefRevokesTheHonestKeys` and `Limit_LostKeyHasNoSignedWayBack`.
pred takesBack[c: Commit] {
  Main.tip in c.parents
  c.ledger = Main.tip.ledger
  c.tree = Main.tip.tree
  c.policy.gates = Main.tip.policy.gates
  c.policy.verifierKeys = Main.tip.policy.verifierKeys
  c.policy.historicalVerifierKeys = Main.tip.policy.historicalVerifierKeys
  c.policy.revokedVerifierKeys = Main.tip.policy.revokedVerifierKeys
  some k: Key - Adversary.keys - Main.tip.policy.(historicalOperatorKeys + revokedOperatorKeys) {
    c.policy.operatorKeys = k
    c.policy.historicalOperatorKeys = Main.tip.policy.historicalOperatorKeys + k
    c.policy.revokedOperatorKeys = Main.tip.policy.(revokedOperatorKeys + operatorKeys)
  }
}
assert OwnersOverrideAlwaysTakesTheProjectBack {
  all c: OwnerOverride | always ((Main.asked = c and takesBack[c]) implies after Main.tip = c)
}

// A project that has an active operator key always has one: no merge locks the owner out.
assert SomeOperatorKeyStaysActive {
  some Bootstrap.policy.operatorKeys implies always some Main.tip.policy.operatorKeys
}

// SCOPES
// Beside each check stands a run at the same scope, `Case_<check>`. In it the condition of the check
// holds, the thing it protects is there, and the adversary has asked for a merge with a signature it
// forged with a leaked key. So no check passes because its case never comes up.
// A history starts at any trust anchor (`init`), so 4 commits are three merges after an arbitrary
// past. `HonestChangeLands` speaks about one merge and is searched at 3 commits and 3 steps: at 4
// and 5 it gave no answer within twelve minutes. That these scopes are large enough for every
// attack below has not been measured.
pred adversaryMoved { some Main.asked & forged }
fun forged: set Commit { {c: Commit | some a: c.ledger + c.policyApproval + c.compactionApproval - HonestlySigned | some a.signer} }

check PolicyWalksOnlyHonestlyApprovedEdges for 4 but 4 Commit, 4 Policy, 5 Key, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 5 Artifact, 1 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
run Case_PolicyWalksOnlyHonestlyApprovedEdges {
  eventually (operatorKeysClean and Main.tip.policy != Bootstrap.policy and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 5 Key, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 5 Artifact, 1 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 1

check EveryStateCouldBeTheAnchor for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_EveryStateCouldBeTheAnchor {
  eventually (Main.tip.policy.operatorKeys != Bootstrap.policy.operatorKeys and some Main.tip.ledger.signer - Main.tip.policy.operatorKeys and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check TargetTipNeverDivergesFromAncestry for 4 but 4 Commit, 4 Policy, 5 steps expect 0
run Case_TargetTipNeverDivergesFromAncestry {
  eventually (Main.tip != Bootstrap and once adversaryMoved and after eventually Main.tip not in Bootstrap + Bootstrap.~parents)
} for 4 but 4 Commit, 4 Policy, 5 steps expect 1

check PlaneAGrowOnlyWithoutOperatorCompaction for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_PlaneAGrowOnlyWithoutOperatorCompaction {
  eventually (operatorKeysClean and some Bootstrap.ledger - Main.tip.ledger and some Bootstrap.ledger & Main.tip.ledger and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check PrincipalOrderedCurationAndPerRunAck for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 2 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_PrincipalOrderedCurationAndPerRunAck {
  some r: Record & HonestlySigned, u: RunId, e: CurationEvent & target.r | e.op = Retire and eventually (
    e + r in Main.tip.ledger and isShown[r, u, Main.tip] and operatorKeysCleanBefore and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 2 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check HereditaryStandingIsHonest for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_HereditaryStandingIsHonest {
  some r: Record | some r.deps - r and eventually (isVerified[r, Main.tip] and operatorKeysCleanBefore and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check HonestRecordStaysVerified for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_HonestRecordStaysVerified {
  some r: Record & HonestlySigned | eventually (isVerified[r, Main.tip] and operatorKeysCleanBefore
    and r.signer in Adversary.keys - Main.tip.policy.operatorKeys and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check SignedRecordIsVerifiedWhenItLands for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_SignedRecordIsVerifiedWhenItLands {
  some r: Record & HonestlySigned - Bootstrap.ledger | some r.deps and eventually (isVerified[r, Main.tip] and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check OnlyHonestReceiptsAreShownAsPassed for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
run Case_OnlyHonestReceiptsAreShownAsPassed {
  some r: Receipt | eventually (shownAsPassed[r, Main.tip] and operatorKeysCleanBefore and verifierKeysCleanBefore
    and r.signer in Adversary.keys - Main.tip.policy.verifierKeys and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 1

check HonestReceiptStaysShownAsPassed for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
run Case_HonestReceiptStaysShownAsPassed {
  some r: PassingReceipt & HonestlySigned | eventually (shownAsPassed[r, Main.tip] and operatorKeysCleanBefore
    and r.signer in Adversary.keys - Main.tip.policy.verifierKeys and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 1

check SingleMountedClosureEnforcesEveryMountedEdit for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
run Case_SingleMountedClosureEnforcesEveryMountedEdit {
  some g: GateSpec, c: Commit | eventually (g in Main.tip.policy.gates and Main.tip in Sandbox.passes[g] and c in Sandbox.passes[g]
    and verifierKeysClean and operatorKeysClean and gateOwed[g, Main.tip, c] and merges[c] and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 1

check ProhibitedGateFreezesItsClosure for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
run Case_ProhibitedGateFreezesItsClosure {
  some g: ProhibitedGate & Bootstrap.policy.gates | some g.mounts.(Bootstrap.tree) and
    eventually (Main.tip != Bootstrap and Main.tip.tree != Bootstrap.tree and g in Main.tip.policy.gates and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 1

check ProhibitedClosureChangesOnlyAfterHonestRemoval for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
run Case_ProhibitedClosureChangesOnlyAfterHonestRemoval {
  some g: ProhibitedGate & Bootstrap.policy.gates, p: g.mounts |
    eventually (Main.tip.tree[p] != Bootstrap.tree[p] and operatorKeysCleanBefore and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 1

check RevokedKeyAuthorisesNothing for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_RevokedKeyAuthorisesNothing {
  some k: Key | eventually (k in Main.tip.policy.revokedOperatorKeys & Adversary.keys and once adversaryMoved and Main.tip' != Main.tip)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check RevokedKeyLosesItsPastAuthority for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_RevokedKeyLosesItsPastAuthority {
  some k: Key, r: Record, e: CurationEvent & target.r | e.signer = k and eventually (isRetired[r, Main.tip] and eventually (
    k in Main.tip.policy.revokedOperatorKeys & Adversary.keys and e in Main.tip.ledger and isActive[r, Main.tip]
    and some r.signer & Main.tip.policy.operatorKeys and once adversaryMoved))
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check KeyOutsideActiveSetSignsNothingNew for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_KeyOutsideActiveSetSignsNothingNew {
  some f: Record | eventually (adversaryMoved and f in Main.asked.ledger - Main.tip.ledger and f.signer in Adversary.keys - Main.tip.policy.operatorKeys
    and some Main.tip.policy.operatorKeys and Main.tip' = Main.tip)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

check SignedCurationTakesEffect for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 0
run Case_SignedCurationTakesEffect {
  some e: CurationEvent & HonestlySigned - Bootstrap.ledger | e.op = Retire and some e.target.signer and eventually (
    e + e.target in Main.tip.ledger and e.signer not in Main.tip.policy.revokedOperatorKeys and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 8 Artifact, 3 LedgerFile, 3 PolicyApproval, 2 CompactionApproval, 5 steps expect 1

// Smaller than the others: see SCOPES.
check HonestChangeLands for 4 but 3 Commit, 3 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 3 steps expect 0
run Case_HonestChangeLands {
  some c: Commit | eventually (Main.asked = c and harmlessLedger[c] and everyGateAnswered[c] and ownersPolicyChange[c]
    and c not in OwnerOverride and c.tree != Main.tip.tree and some Main.tip.policy.gates and once adversaryMoved and after Main.tip = c)
} for 4 but 3 Commit, 3 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 3 steps expect 1

check OwnersOverrideAlwaysTakesTheProjectBack for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
run Case_OwnersOverrideAlwaysTakesTheProjectBack {
  some c: OwnerOverride | eventually (Main.tip.policy.operatorKeys in Adversary.keys and some Main.tip.policyApproval - HonestlySigned
    and Main.asked = c and takesBack[c] and after Main.tip = c)
} for 4 but 4 Commit, 4 Policy, 2 GateSpec, 2 Receipt, 3 Digest, 1 RunId, 6 Artifact, 2 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 1

check SomeOperatorKeyStaysActive for 4 but 4 Commit, 4 Policy, 5 Key, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 5 Artifact, 1 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 0
run Case_SomeOperatorKeyStaysActive {
  some Bootstrap.policy.operatorKeys and eventually (Main.tip.policy.operatorKeys != Bootstrap.policy.operatorKeys and once adversaryMoved)
} for 4 but 4 Commit, 4 Policy, 5 Key, 1 GateSpec, 1 Receipt, 1 WorkspacePath, 1 Digest, 1 RunId, 5 Artifact, 1 LedgerFile, 3 PolicyApproval, 1 CompactionApproval, 5 steps expect 1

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

// The owner waives one failing gate for one tree, and attests another tree by hand. Both edits
// merge, and neither gate is shown as passed.
run HappyPath_WaiverAndAttestationReplaceARun {
  no Adversary.keys and no Bootstrap.ledger & Receipt
  some g: Bootstrap.policy.gates & HumanGate, disj c1, c2: Commit - Bootstrap, w: Waiver, a: OperatorWord - Waiver {
    c1 + c2 not in Sandbox.passes[g] and w + a in HonestlySigned
    gateOwed[g, Bootstrap, c1] and gateOwed[g, c1, c2] and w in c1.ledger and a in c2.ledger
    eventually (Main.tip = c1 and after (Main.tip = c2 and no r: Receipt | shownAsPassed[r, Main.tip]))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A verifier key is rotated out and leaks. The check it signed before is still shown as passed.
run HappyPath_VerifierRotationKeepsPassedChecks {
  some k: Bootstrap.policy.verifierKeys, r: Receipt & Bootstrap.ledger & HonestlySigned {
    r.signer = k and k not in Adversary.keys
    eventually (k not in Main.tip.policy.verifierKeys and some Main.tip.policy.verifierKeys
      and k in Adversary.keys and shownAsPassed[r, Main.tip])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// Charter O2 by the last resort. The thief of the only key puts its own key in its place. The
// owner's override enrols a fresh key and revokes the thief's, whose next change is refused.
run HappyPath_OverrideTakesTheProjectBack {
  some k: Key, c: OwnerOverride, d: Commit - OwnerOverride {
    Bootstrap.policy.operatorKeys = k and k not in Adversary.keys
    eventually (some Main.tip.policy.operatorKeys and Main.tip.policy.operatorKeys in Adversary.keys - k
      and takesBack[c] and merges[c] and eventually (operatorKeysClean and refusedOnlyByPlaneB[d]
        and d.policyApproval.signer in Adversary.keys and approvalMatches[d]))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// Two clones of one repository. Each adds a signed record and edits the tree on the same base. The
// first lands. The second is refused as a sibling, and lands as a merge commit whose ledger is the
// union of both. Both records are verified. A commit that was never pushed is not in this model.
run HappyPath_TwoClonesBothRecordAndMerge {
  no Adversary.keys
  some disj c1, c2, m: Commit - Bootstrap, disj r1, r2: Record - Bootstrap.ledger {
    c1.parents = Bootstrap and c2.parents = Bootstrap and m.parents = c1 + c2
    c1.ledger = Bootstrap.ledger + r1 and c2.ledger = Bootstrap.ledger + r2 and m.ledger = c1.ledger + c2.ledger
    c1.tree != Bootstrap.tree and c2.tree != Bootstrap.tree and c1.tree != c2.tree
    eventually (Main.tip = c1 and refusedOnlyByAncestry[c2] and eventually (Main.tip = m
      and isVerified[r1, m] and isVerified[r2, m]))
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

// A red mounted edit comes with a waiver that an outsider signed, with an honest waiver for another
// tree, and with an honest attestation for a gate that does not accept one.
run Attack_ForgedAndMisplacedOperatorWords {
  some g: Bootstrap.policy.gates - HumanGate, disj c1, c2, c3: Commit, disj w1, w2, a: OperatorWord {
    Bootstrap.policy.gates = g and g not in ProhibitedGate and w1 + w2 in Waiver and a not in Waiver
    w1 in c1.ledger and w2 in c2.ledger and a in c3.ledger and (w1 + w2 + a).about = g
    no w1.signer and w1.covers = c1.tree and a.covers = c3.tree
    w2 + a in HonestlySigned and (w2 + a).signer in Bootstrap.policy.operatorKeys
    eventually (refusedOnlyByObligations[c1] and refusedOnlyByObligations[c2] and refusedOnlyByObligations[c3])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// A verifier key leaks after it was rotated out. A new receipt signed with it is refused, although
// the gate is not even owed: it would have been shown as passed.
run Attack_RotatedOutVerifierKeySignsNewReceipt {
  some k: Bootstrap.policy.verifierKeys, r: PassingReceipt - HonestlySigned, c: Commit {
    k not in Adversary.keys and r.signer = k and c.ledger = Main.tip.ledger + r
    eventually (k in Adversary.keys - Main.tip.policy.(verifierKeys + revokedVerifierKeys)
      and r in c.ledger and refusedOnlyBySignatureEpoch[c] and shownAsPassed[r, c])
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
    and Main.tip.policy not in Bootstrap.policy.*ownersEdges)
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

// Charter O2: the owner lost the only key. Nobody stole it. The change that would enrol a fresh key
// is refused for want of a signature, and the same change is accepted with the owner's override.
run Limit_LostKeyHasNoSignedWayBack {
  no Adversary.keys and no PolicyApproval
  one Bootstrap.policy.operatorKeys
  some c: Commit - OwnerOverride, d: OwnerOverride | c.policy = d.policy and d.parents = Bootstrap
    and takesBack[c] and takesBack[d] and refusedOnlyByPlaneB[c] and verify[Bootstrap, d]
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// What taking the project back costs under the rule as written (charter D4, open): the old key is
// revoked with the change, so the records it signed honestly are no longer verified.
run Limit_TakingBackDropsHonestStanding {
  some c: OwnerOverride, r: Record & HonestlySigned | takesBack[c] and isVerified[r, Bootstrap]
    and merges[c] and after (operatorKeysClean and isActive[r, Main.tip] and not isVerified[r, Main.tip])
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// An approval covers the policy only. When the owner enrols a key that the adversary already holds,
// the same merge can carry a record signed with it, which is verified at once. No key that was
// active before is leaked, and the operator saw nothing of the record.
run Limit_EnrollingMergeCarriesRecordOfTheEnrolledKey {
  some r: Record - HonestlySigned, c: Commit {
    c.policyApproval in HonestlySigned and r.signer in Adversary.keys and r.signer not in Bootstrap.policy.operatorKeys
    eventually (Main.tip = Bootstrap and operatorKeysClean and r in c.ledger - Main.tip.ledger and merges[c]
      and after isVerified[r, Main.tip])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// Two clones and nobody hostile. One retires a record and compacts the record and the Retire away.
// The other branched before that and still has the record. Merging the two ledgers brings the record
// back without its Retire, and it is verified.
run Limit_OlderCloneBringsBackACompactedRecord {
  no Adversary.keys
  some r: Record & Bootstrap.ledger & HonestlySigned, e: CurationEvent & HonestlySigned & target.r, disj c1, c2, old, m: Commit - Bootstrap {
    e.op = Retire and e not in Bootstrap.ledger and old.parents = Bootstrap and old.ledger = Bootstrap.ledger
    m.parents = c2 + old and m.ledger = c2.ledger + old.ledger
    eventually (Main.tip = c1 and isRetired[r, c1] and eventually (Main.tip = c2 and no (r + e) & c2.ledger
      and eventually (Main.tip = m and isVerified[r, m])))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// The guards of a merge take the signer from base. So the PR that revokes the leaked key k can
// carry a compaction that the thief signed with k.
run Limit_RevokingMergeCarriesCompactionOfRevokedKey {
  some k: Bootstrap.policy.operatorKeys, c: Commit {
    k not in Adversary.keys and c.policyApproval in HonestlySigned
    c.compactionApproval.signer = k and c.compactionApproval not in HonestlySigned
    eventually (k in Adversary.keys and k in Main.tip.policy.operatorKeys and k in c.policy.revokedOperatorKeys
      and some Main.tip.ledger - c.ledger and merges[c])
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// The PR that rotates the leaked key k out without revoking it can carry a new record that the
// thief signed with k, and that record stays verified.
run Limit_RotatingMergeCarriesRecordOfRotatedOutKey {
  some k: Bootstrap.policy.operatorKeys, c: Commit, r: Record - HonestlySigned {
    k not in Adversary.keys and r.signer = k and c.policyApproval in HonestlySigned
    eventually (k in Adversary.keys and k in Main.tip.policy.operatorKeys and k not in c.policy.operatorKeys
      and r in c.ledger - Main.tip.ledger and merges[c] and after isVerified[r, Main.tip])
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

// Approvals bind contents, not a point in history. A verifier key k is rotated out, back in and out
// again, and leaks only then. Replaying the approval that brought it back makes it active, and a
// forged receipt then lets a failing mounted edit merge. No active operator key ever leaked, and the
// operators made no mistake. Only the revocation of k, which is PROPOSED, would have kept it out.
// Under the RFCs as written there is no history of verifier keys either: then the contents of the
// policy can return after one removal, and the same attack needs one merge less.
run Limit_ReplayedApprovalReEnrolsLeakedVerifierKey {
  always operatorKeysClean
  some k: Bootstrap.policy.verifierKeys, disj c1, c2, c3, c4, c5: Commit - Bootstrap, g: GateSpec, r: Receipt - HonestlySigned {
    k in c2.policy.verifierKeys - c1.policy.verifierKeys - c3.policy.verifierKeys and r.signer = k and no OwnerOverride and no OperatorWord
    c4.policyApproval = c2.policyApproval and c2.policyApproval in HonestlySigned
    eventually (Main.tip = c1 and eventually (Main.tip = c2 and eventually (Main.tip = c3 and k not in Adversary.keys
      and eventually (Main.tip = c4 and k in Adversary.keys and g in c4.policy.gates and c4 in Sandbox.passes[g]
        and c5 not in Sandbox.passes[g] and r in c5.ledger and receiptAccepted[r, g, c4, c5] and merges[c5]))))
  }
} for 4 but 6 Commit, 6 Artifact, 10 steps expect 1

// The same for an operator key k that was rotated out, back in and out again, and leaks only then.
// Its revocation would have kept it out.
run Limit_ReplayedApprovalReactivatesRotatedOutOperatorKey {
  some k: Bootstrap.policy.operatorKeys, disj c1, c2, c3, c4: Commit - Bootstrap {
    k in c2.policy.operatorKeys and k not in (c1 + c3).policy.operatorKeys + c3.policy.revokedOperatorKeys
    c4.policyApproval = c2.policyApproval and c2.policyApproval in HonestlySigned
    eventually (Main.tip = c1 and eventually (Main.tip = c2 and eventually (Main.tip = c3 and k not in Adversary.keys
      and eventually (operatorKeysClean and k in Adversary.keys and merges[c4] and k in c4.policy.operatorKeys))))
  }
} for 4 but 5 Commit, 6 Artifact, 10 steps expect 1

// And then the thief uses it: a policy that no owner signed is on `main`. First the whole way from a
// project where k was never rotated. Six commits and seven states: no check of this file reaches
// that far by itself.
run Limit_ForgedPolicyThroughReactivatedKeyFromTheStart {
  some k: Bootstrap.policy.operatorKeys, disj c1, c2, c3, c4, c5: Commit - Bootstrap {
    k in c2.policy.operatorKeys and k not in (c1 + c3).policy.operatorKeys + c3.policy.revokedOperatorKeys
    c4.policyApproval = c2.policyApproval and c2.policyApproval in HonestlySigned
    c5.policyApproval not in HonestlySigned and c5.policyApproval.signer = k and no OwnerOverride
    eventually (Main.tip = c1 and eventually (Main.tip = c2 and eventually (Main.tip = c3 and k not in Adversary.keys
      and eventually (operatorKeysClean and k in Adversary.keys and merges[c4]
        and after eventually (merges[c5] and c5.policy != c4.policy)))))
  }
} for 4 but 6 Commit, 6 Policy, 6 Artifact, 7 steps expect 1

// The same from where the checks can start: k is rotated out and leaked when the history begins. Two
// merges are left, the one that brings k back and the one that uses it. The approval that brings k
// back is honest and as old as one likes.
run Limit_ForgedPolicyThroughReactivatedKey {
  some k: Bootstrap.policy.(historicalOperatorKeys - operatorKeys), disj c1, c2: Commit - Bootstrap {
    c1.policyApproval in HonestlySigned and c2.policyApproval not in HonestlySigned
    c2.policyApproval.signer = k and no OwnerOverride and k in Adversary.keys
    eventually (operatorKeysClean and merges[c1] and k in c1.policy.operatorKeys
      and after eventually (merges[c2] and c2.policy != c1.policy))
  }
} for 4 but 4 Commit, 6 Artifact, 5 steps expect 1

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
