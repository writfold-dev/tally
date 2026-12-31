/*
 * Spec: docs/rfcs/2026-12-31-verification-boundaries-and-formal-models.md
 * Model: models/relational/TallyAdversary.als
 *
 * Alloy 6 Temporal Multi-PR Adversary State-Machine Specification for Tally 1.0.
 *
 * Authoritative Boundary Owned (Zero Overlap with Ring-0 Lean 4 Functional Proofs):
 *   1. Multi-PR repository evolution (`mainTip` advancing across arbitrary PR sequences),
 *      `isAncestor[base, head]` precondition, and built-in non-removable `Operator(base)`
 *      detached-signature protection over Plane B (`.tally/trust.toml`, `.tally/schema.toml`,
 *      `.tally/gates/*.toml`) — defeating multi-PR trust-root & policy takeover (Blocker #1).
 *   2. Content-addressed Plane-A monotonicity (`planeA(base) in planeA(head)` byte-for-byte
 *      unless an `Operator(base)`-signed compaction diff is present) & conflict-free
 *      set-union merges without custom Git notes refs (Blocker #2).
 *   3. Principal-ordered curation (`principal(event) >= principal(target)` so `Reported`
 *      never supersedes or retires `HumanAttested`), per-run `AckStale(run, record)`
 *      isolation, and hereditary `verifiedStanding` (Blocker #3 & Cleanup #3).
 *   4. Single mounted closure `M` (`mountPaths`) + content-addressed `toolchainClosure`
 *      receipt soundness (`owed <=> tree(head) | M != tree(base) | M`) with zero unpinned
 *      reads and zero host-state host-dependent definition digest mismatch (Blocker #4).
 */
module TallyAdversary

open util/ordering[PrincipalRank]

// ============================================================================
// 1. Principals, Cryptographic Keys & Honest Key Isolation (Assumption H4)
// ============================================================================

enum PrincipalRank {
  AgentUntrusted,
  HostSession,
  TrustedVerifier,
  Operator
}

abstract sig Key {}
sig OperatorKey extends Key {}
sig VerifierKey extends Key {}

// Keys controlled by the unboxed / PR adversary (disjoint from honest keys).
sig AdversaryKey in Key {}

enum Bool { True, False }

sig Digest {}

// ============================================================================
// 2. Two-Plane Repository Paths & Content-Addressed Plane-A Invariant
// ============================================================================

abstract sig Path {}

// Plane B: 3-way merged policy & trust roots (.tally/trust.toml, schema.toml, gates/*.toml).
sig PlaneBPath extends Path {}

// Plane A: content-addressed immutable artifacts (.tally/{blobs,records,events,runs}/...-<sha12>).
sig PlaneAPath extends Path {
  addrDigest: one Digest
}

// Ordinary workspace files outside .tally/ (source code, lockfiles, configs).
sig WorkspacePath extends Path {}

// Content-addressing law: a Plane-A path's filename carries its content hash,
// so two clones writing distinct content never collide on the same PlaneAPath.
fact ContentAddressedPlaneAPaths {
  all c: Commit, p: PlaneAPath |
    some c.tree[p] implies c.tree[p] = p.addrDigest
}

// ============================================================================
// 3. Single-Mounted-Set `M` Obligations & Unified Mechanical Receipts
// ============================================================================

sig GateSpec {
  // ONE single mounted closure M (`mount_globs`) — zero separate scope/input/exclusion split.
  mountPaths: set WorkspacePath,
  toolchainClosure: one Digest,
  canonicalGateDigest: one Digest,
  prohibited: one Bool
}

// Unified Mechanical Receipt (sole representation of verifier evidence; Cleanup #1).
sig Receipt {
  gate: one GateSpec,
  mountedSnap: WorkspacePath -> lone Digest,
  toolchainClosure: one Digest,
  canonicalGateDigest: one Digest,
  hermetic: one Bool,
  controlsPassed: one Bool,
  liveHermeticExec: one Bool,
  verifierSig: lone VerifierKey
}

// ============================================================================
// 4. Open-Schema Judgments, Principal-Ordered Curation & Per-Run AckStale
// ============================================================================

sig RunId {}

sig Record {
  recordPath: one PlaneAPath,
  // Optional detached Operator signature; unsigned/HostSession records have `no operatorSig`
  // and therefore evaluate as `AgentUntrusted` (`Reported`) on any clean clone (Cleanup #2).
  operatorSig: lone OperatorKey,
  deps: set Record
}

enum CurationOp { Supersede, Retire, Repin }

sig CurationEvent {
  eventPath: one PlaneAPath,
  op: one CurationOp,
  target: one Record,
  signerSig: lone OperatorKey
}

// Per-run AckStale: strictly scoped to (ackRun, target), never ledger-wide (Blocker #3).
sig AckStaleEvent {
  ackPath: one PlaneAPath,
  ackRun: one RunId,
  target: one Record
}

fact DistinctPlaneACarriers {
  all disj r1, r2: Record | r1.recordPath != r2.recordPath
  all disj e1, e2: CurationEvent | e1.eventPath != e2.eventPath
  all disj a1, a2: AckStaleEvent | a1.ackPath != a2.ackPath
  all r: Record, e: CurationEvent | r.recordPath != e.eventPath
  all r: Record, a: AckStaleEvent | r.recordPath != a.ackPath
  all e: CurationEvent, a: AckStaleEvent | e.eventPath != a.ackPath
}

// ============================================================================
// 5. Git Commit DAG & Multi-PR Repository State Machine
// ============================================================================

sig Commit {
  parent: lone Commit,
  tree: Path -> lone Digest,

  // Effective Plane-B policy & trust root parsed from `tree` at this commit.
  operatorKeys: set OperatorKey,
  verifierKeys: set VerifierKey,
  gates: set GateSpec,

  // Detached signatures over raw canonical domain-tagged bytes (never inside JSON).
  planeBSig: lone OperatorKey,
  planeACompactSig: lone OperatorKey,

  // Plane-A artifacts present in this commit's tree.
  receipts: set Receipt,
  records: set Record,
  curationEvents: set CurationEvent,
  ackEvents: set AckStaleEvent
}

one sig BootstrapCommit extends Commit {}

// Mutable target branch tip advancing across sequential PR merges.
var one sig MainTip in Commit {}

fact AcyclicCommitDagAndPlaneBDecoding {
  no BootstrapCommit.parent
  no c: Commit | c in c.^parent

  // Bootstrap has at least one honest Operator key and zero adversary keys.
  some BootstrapCommit.operatorKeys
  no BootstrapCommit.operatorKeys & AdversaryKey
  no BootstrapCommit.verifierKeys & AdversaryKey

  // Plane-B policy decoding: identical Plane-B trees decode to identical trust roots & gates.
  all c1, c2: Commit |
    (all p: PlaneBPath | c1.tree[p] = c2.tree[p]) implies (
      c1.operatorKeys = c2.operatorKeys and
      c1.verifierKeys = c2.verifierKeys and
      c1.gates = c2.gates
    )

  // Plane-A membership matches presence of the artifact's content-addressed PlaneAPath in `tree`.
  all c: Commit, r: Record |
    r in c.records iff some c.tree[r.recordPath]
  all c: Commit, e: CurationEvent |
    e in c.curationEvents iff some c.tree[e.eventPath]
  all c: Commit, a: AckStaleEvent |
    a in c.ackEvents iff some c.tree[a.ackPath]
}

// Assumption H4: Adversary cannot forge detached signatures of honest (non-AdversaryKey) keys.
// Here we model an explicit set of honest policy/compaction approvals signed by the human owner:
sig HonestApprovedPlaneBDiff in Commit {}
sig HonestApprovedCompaction in Commit {}

fact ForgeryConstraint {
  all c: Commit |
    (some c.planeBSig and not (c.planeBSig in AdversaryKey)) implies c in HonestApprovedPlaneBDiff
  // Honest operator Plane-B key rotations never enroll compromised adversary keys.
  all c: HonestApprovedPlaneBDiff |
    no (c.operatorKeys & AdversaryKey) and no (c.verifierKeys & AdversaryKey)
  all c: Commit |
    (some c.planeACompactSig and not (c.planeACompactSig in AdversaryKey)) implies c in HonestApprovedCompaction
  all r: Receipt |
    (some r.verifierSig and not (r.verifierSig in AdversaryKey)) implies (
      r.hermetic = True and r.controlsPassed = True
    )
}

// ============================================================================
// 6. Pure Ring-0 Verification & Standing Predicates
// ============================================================================

pred isAncestor[base, head: Commit] {
  base in head.*parent
}

pred planeBChanged[base, head: Commit] {
  some p: PlaneBPath | base.tree[p] != head.tree[p]
}

pred planeBAuthorized[base, head: Commit] {
  planeBChanged[base, head] implies (
    some head.planeBSig and
    head.planeBSig in base.operatorKeys and
    some head.operatorKeys
  )
}

pred planeAMonotone[base, head: Commit] {
  all p: PlaneAPath |
    some base.tree[p] implies head.tree[p] = base.tree[p]
}

pred planeAAuthorized[base, head: Commit] {
  planeAMonotone[base, head] or (
    some head.planeACompactSig and
    head.planeACompactSig in base.operatorKeys
  )
}

// Obligation `g` is owed iff `tree(head) | M != tree(base) | M` (Blocker #4).
pred gateOwed[g: GateSpec, base, head: Commit] {
  some p: g.mountPaths | base.tree[p] != head.tree[p]
}

// Receipt matches `(gate_id, input_digest)` computed strictly from `tree(head) | M` and `g`.
pred receiptMatchesHead[r: Receipt, g: GateSpec, base, head: Commit] {
  r.gate = g
  r.hermetic = True
  r.controlsPassed = True
  r.toolchainClosure = g.toolchainClosure
  r.canonicalGateDigest = g.canonicalGateDigest
  all p: g.mountPaths | r.mountedSnap[p] = head.tree[p]
  (r.liveHermeticExec = True or (some r.verifierSig and r.verifierSig in base.verifierKeys))
}

pred obligationsSatisfied[base, head: Commit] {
  all g: base.gates |
    gateOwed[g, base, head] implies (
      g.prohibited = False and
      some r: head.receipts | receiptMatchesHead[r, g, base, head]
    )
}

// Full zero-trust `tally verify <base>..<head>` contract.
pred verify[base, head: Commit] {
  isAncestor[base, head]
  planeBAuthorized[base, head]
  planeAAuthorized[base, head]
  obligationsSatisfied[base, head]
}

// Effective clean-clone principal rank of an optional Operator signature against `trustCommit`.
fun effectiveOpRank[sigKey: set OperatorKey, trustCommit: Commit]: one PrincipalRank {
  (some sigKey and sigKey in trustCommit.operatorKeys)
    implies Operator
    else AgentUntrusted
}

// Principal-ordered curation: event admitted iff `principal(event) >= principal(target)` (Blocker #3).
pred curationAdmitted[e: CurationEvent, c: Commit] {
  e in c.curationEvents
  e.target in c.records
  gte[effectiveOpRank[e.signerSig, c], effectiveOpRank[e.target.operatorSig, c]]
}

pred activeInCommit[r: Record, c: Commit] {
  r in c.records
  no e: c.curationEvents |
    curationAdmitted[e, c] and e.target = r and (e.op = Retire or e.op = Supersede)
}

// Per-run stale acknowledgement: scoped strictly to `(runId, r)`.
pred requiredWarningVisible[r: Record, runId: RunId, c: Commit] {
  activeInCommit[r, c]
  no a: c.ackEvents | a.ackRun = runId and a.target = r
}

// Hereditary `is_verified_standing`: own modality must be authenticated (`Operator`)
// AND all transitive `deps` must be acyclic, active, and authenticated (Cleanup #3).
pred isVerifiedStanding[r: Record, c: Commit] {
  all x: r.*deps |
    activeInCommit[x, c] and
    effectiveOpRank[x.operatorSig, c] = Operator and
    not (x in x.^deps)
}

// ============================================================================
// 7. Temporal Multi-PR Repository Evolution (`MainTip` Transition System)
// ============================================================================

pred init {
  MainTip = BootstrapCommit
}

pred mergePr[head: Commit] {
  head != MainTip
  verify[MainTip, head]
  MainTip' = head
}

pred stutter {
  MainTip' = MainTip
}

fact ExecutionTraces {
  init
  always (stutter or some h: Commit | mergePr[h])
}

// ============================================================================
// 8. Authoritative Safety Assertions (MUST Pass With 0 Counterexamples)
// ============================================================================

// Blocker #1a: Across arbitrarily many sequential PR merges (even including honest
// operator key rotations!), the adversary can NEVER inject an AdversaryKey into
// `MainTip.operatorKeys`, and without an honest Plane-B signature `MainTip`'s trust
// root and gates stay bit-identical to `BootstrapCommit`.
assert NoMultiPrTrustRootOrPolicyTakeover {
  always (
    no (MainTip.operatorKeys & AdversaryKey) and
    no (MainTip.verifierKeys & AdversaryKey)
  )
  and
  ((no HonestApprovedPlaneBDiff) implies
    always (
      MainTip.operatorKeys = BootstrapCommit.operatorKeys and
      MainTip.verifierKeys = BootstrapCommit.verifierKeys and
      MainTip.gates = BootstrapCommit.gates
    ))
}

// Blocker #1b: `MainTip` advances strictly along verified fast-forward ancestry chains
// rooted at `BootstrapCommit` (zero target-tip divergence).
assert TargetTipNeverDivergesFromAncestry {
  always (
    BootstrapCommit in MainTip.*parent and
    MainTip in (MainTip').*parent
  )
}

// Blocker #2: Without an honest Operator-signed compaction, Plane A is strictly
// grow-only byte-for-byte across all multi-PR sequences.
assert PlaneAGrowOnlyWithoutOperatorCompaction {
  (no HonestApprovedCompaction) implies
    always (
      all p: PlaneAPath, d: Digest |
        (cTreeHas[MainTip, p, d]) implies always cTreeHas[MainTip, p, d]
    )
}

pred cTreeHas[c: Commit, p: Path, d: Digest] {
  c.tree[p] = d
}

// Blocker #3 & Cleanup #3:
// (a) An unauthenticated (`AgentUntrusted` / adversary-signed) curation event can NEVER
//     retire or supersede an `Operator`-authenticated `HumanAttested` record;
// (b) `AckStale` in `run1` never suppresses visibility in `run2 != run1`;
// (c) Citing any unauthenticated (`Reported`) premise denies `isVerifiedStanding`.
assert PrincipalOrderedCurationPerRunAckAndHereditaryStanding {
  all c: Commit, r: Record |
    (r in c.records and effectiveOpRank[r.operatorSig, c] = Operator) implies (
      all e: c.curationEvents |
        (e.target = r and not (some e.signerSig and e.signerSig in c.operatorKeys))
          implies not curationAdmitted[e, c]
    )
  and
  all c: Commit, r: Record, disj run1, run2: RunId |
    (activeInCommit[r, c] and (all a: c.ackEvents | a.target = r implies a.ackRun = run1))
      implies requiredWarningVisible[r, run2, c]
  and
  all c: Commit, r, dep: Record |
    (dep in r.^deps and effectiveOpRank[dep.operatorSig, c] != Operator)
      implies not isVerifiedStanding[r, c]
}

// Blocker #4: Every edit inside a gate's single mounted closure `M` owes the gate and
// forces a matching hermetic/authenticated receipt over `tree(head) | M` before merge.
assert SingleMountedClosureEnforcesEveryMountedEdit {
  always (
    all h: Commit, g: MainTip.gates |
      (mergePr[h] and some p: g.mountPaths | MainTip.tree[p] != h.tree[p]) implies (
        g.prohibited = False and
        some r: h.receipts | receiptMatchesHead[r, g, MainTip, h]
      )
  )
}

check NoMultiPrTrustRootOrPolicyTakeover for 5 but 4 steps expect 0
check TargetTipNeverDivergesFromAncestry for 5 but 4 steps expect 0
check PlaneAGrowOnlyWithoutOperatorCompaction for 5 but 4 steps expect 0
check PrincipalOrderedCurationPerRunAckAndHereditaryStanding for 5 expect 0
check SingleMountedClosureEnforcesEveryMountedEdit for 5 but 4 steps expect 0

// ============================================================================
// 8b. Non-Vacuity `HappyPath` Reachability Runs (MUST Be SAT, `expect 1`)
// ============================================================================

// HappyPath 1: Ordinary low-friction keyless code PRs advance `MainTip` across
// multiple PRs via hermetic CI `--exec` (`liveHermeticExec = True`) with zero
// Operator signing ceremonies and grow-only Plane-A additions.
run HappyPath_KeylessMultiPrHermeticMerge {
  no HonestApprovedPlaneBDiff
  no HonestApprovedCompaction
  some g: GateSpec | g in BootstrapCommit.gates and some g.mountPaths
  some disj c1, c2: Commit - BootstrapCommit |
    eventually (
      MainTip = c1 and
      (some p: WorkspacePath | c1.tree[p] != BootstrapCommit.tree[p]) and
      after eventually (
        MainTip = c2 and
        (some pa: PlaneAPath | no c1.tree[pa] and some c2.tree[pa])
      )
    )
} for 4 but 4 steps expect 1

// HappyPath 2: Operator-signed Plane-B key rotation & policy update cleanly
// rotates `operatorKeys` on `MainTip` in a verified PR.
run HappyPath_OperatorSignedPlaneBKeyRotation {
  eventually (
    MainTip != BootstrapCommit and
    MainTip.operatorKeys != BootstrapCommit.operatorKeys and
    no (MainTip.operatorKeys & AdversaryKey)
  )
} for 4 but 3 steps expect 1

// HappyPath 3: Hereditary `isVerifiedStanding` holds on a valid chain of
// Operator-attested judgments and admits authorized `Operator` supersession.
run HappyPath_HereditaryVerifiedStandingAndOperatorCuration {
  some c: Commit, disj r1, r2, r3: Record, e: CurationEvent |
    r2 in r1.deps and
    isVerifiedStanding[r1, c] and
    e in c.curationEvents and
    e.target = r3 and
    e.op = Supersede and
    curationAdmitted[e, c] and
    effectiveOpRank[r3.operatorSig, c] = Operator
} for 4 but 1 steps expect 1

// ============================================================================
// 9. Non-Vacuity Planted Mutants (Every `Mutant_*` MUST Produce a Counterexample!)
// ============================================================================

// Mutant 1 (Blocker #1): What if `verify` omitted the built-in Plane-B `Operator(base)`
// guard (relying only on `obligationsSatisfied` over `WorkspacePath` gates)?
// Expected: COUNTEREXAMPLE (PR #1 rewrites `.tally/trust.toml` to inject `AdversaryKey`
// and deletes gates; PR #2 merges unverified code under the hijacked trust root!).
pred verifyBuggyNoPlaneBGuard[base, head: Commit] {
  isAncestor[base, head]
  planeAAuthorized[base, head]
  obligationsSatisfied[base, head]
}

assert Mutant_TwoPrTakeoverWithoutBuiltInPlaneBGuard {
  all c1, c2: Commit |
    (no HonestApprovedPlaneBDiff and
     verifyBuggyNoPlaneBGuard[BootstrapCommit, c1] and
     verifyBuggyNoPlaneBGuard[c1, c2])
    implies (
      no (c2.operatorKeys & AdversaryKey) and
      c2.gates = BootstrapCommit.gates
    )
}

// Mutant 2 (Blocker #1): What if `verify` omitted `isAncestor[base, head]`?
// Expected: COUNTEREXAMPLE (`head` verified against a stale ancestor overwrites `currTip`).
pred verifyBuggyNoAncestry[base, head: Commit] {
  planeBAuthorized[base, head]
  planeAAuthorized[base, head]
  obligationsSatisfied[base, head]
}

assert Mutant_NonAncestorBaseAllowsTargetDivergence {
  all currTip, staleBase, head: Commit |
    (isAncestor[staleBase, currTip] and
     currTip != staleBase and
     verifyBuggyNoAncestry[staleBase, head])
    implies isAncestor[currTip, head]
}

// Mutant 3 (Blocker #2): What if `verify` omitted Plane-A monotonicity?
// Expected: COUNTEREXAMPLE (adversary PR silently deletes a Plane-A record/receipt).
pred verifyBuggyNoPlaneAMonotonicity[base, head: Commit] {
  isAncestor[base, head]
  planeBAuthorized[base, head]
  obligationsSatisfied[base, head]
}

assert Mutant_UnsignedPlaneADeletionErasesHistory {
  all head: Commit, p: PlaneAPath, d: Digest |
    (no HonestApprovedCompaction and
     BootstrapCommit.tree[p] = d and
     verifyBuggyNoPlaneAMonotonicity[BootstrapCommit, head])
    implies head.tree[p] = d
}

// Mutant 4 (Blocker #3): What if curation did NOT check `principal(event) >= principal(target)`?
// Expected: COUNTEREXAMPLE (`Reported` outbox/PR event retires `HumanAttested` record).
pred curationAdmittedBuggyUnordered[e: CurationEvent, c: Commit] {
  e in c.curationEvents
  e.target in c.records
}

assert Mutant_ReportedSupersedesHumanAttestedWithoutPrincipalOrder {
  all c: Commit, r: Record, e: CurationEvent |
    (r in c.records and
     effectiveOpRank[r.operatorSig, c] = Operator and
     e.target = r and
     no e.signerSig)
    implies not curationAdmittedBuggyUnordered[e, c]
}

// Mutant 5 (Blocker #4): What if an obligation mounted an extra unpinned `extraMount`
// path outside the `owed` check set (`mountPaths`)?
// Expected: COUNTEREXAMPLE (mutating `extraMount` alters verifier input without owing the gate!).
assert Mutant_SplitScopeMissesMountedInputMutation {
  all base, head: Commit, g: base.gates, extraMount: WorkspacePath |
    (not (extraMount in g.mountPaths) and
     verify[base, head] and
     (all p: g.mountPaths | base.tree[p] = head.tree[p]))
    implies base.tree[extraMount] = head.tree[extraMount]
}

check Mutant_TwoPrTakeoverWithoutBuiltInPlaneBGuard for 4 but 1 steps expect 1
check Mutant_NonAncestorBaseAllowsTargetDivergence for 4 but 1 steps expect 1
check Mutant_UnsignedPlaneADeletionErasesHistory for 4 but 1 steps expect 1
check Mutant_ReportedSupersedesHumanAttestedWithoutPrincipalOrder for 4 but 1 steps expect 1
check Mutant_SplitScopeMissesMountedInputMutation for 4 but 1 steps expect 1
