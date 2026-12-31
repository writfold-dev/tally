/*
 * Spec: docs/rfcs/2026-12-31-verification-boundaries-and-formal-models.md
 * Model: models/relational/TallyAdversary.als
 *
 * Alloy 6 Temporal Multi-PR Adversary State-Machine Specification for Tally 1.0.
 *
 * Authoritative Boundary Owned (Bounded Relational & Multi-PR Temporal Game; `bounded-model`):
 *   1. Multi-PR repository evolution (`MainTip` advancing across sequential PR merges),
 *      `isAncestor[base, head]` fast-forward precondition, non-empty active `operatorKeys`
 *      anti-lockout guard, and built-in `Operator(base)` detached-signature protection over
 *      Plane B (`.tally/trust.toml`, `.tally/schema.toml`, `.tally/gates/*.toml`) — defeating
 *      multi-PR trust-root & policy takeover (default cryptographic `tally verify`, without
 *      `CODEOWNERS`-gated `--allow-policy-change`).
 *   2. Trusted Key-Epoch History (`operatorKeys`, `historicalOperatorKeys`, `revokedOperatorKeys`):
 *      honest key rotation moves retired keys out of active `operatorKeys` while retaining
 *      unrevoked prior-epoch keys in `historicalOperatorKeys` so previously signed `HumanAttested`
 *      records keep `Operator` standing against unsigned/adversary `Retire`/`Supersede`, whereas
 *      explicitly `revokedOperatorKeys` immediately invalidate compromised signatures and
 *      rotated-out passive keys cannot authorize new Plane-B diffs, compactions, or post-rotation
 *      records/events.
 *   3. Content-addressed Plane-A monotonicity (`planeA(base) <= planeA(head)` byte-for-byte
 *      unless an active `Operator(base)`-signed compaction diff is present).
 *   4. Principal-ordered curation (`principal(event) >= principal(target)`), per-run
 *      `AckStale(run, record)` warning isolation, and acyclic hereditary `verifiedStanding`
 *      projection on `MainTip`. (Note: unbounded monotone Kleene 3-valued fixed-point convergence
 *      over cyclic citation graphs is proved deductively in Ring-0 Lean 4 `Judgment.lean`, not here.)
 *   5. Single mounted closure `M` (`mountPaths`) + content-addressed `toolchainClosure` receipt
 *      soundness grounded to real hermetic sandbox execution truth (`HermeticWorld.passingRuns`).
 *
 * Calibration (`TAU-A105` Two-Law Soundness):
 *   - Zero inline `Mutant_*` assertions in this file.
 *   - Automated Non-Tautology Probe: stripping `fact ExecutionTraces` (or all `fact` blocks)
 *     flips 5/5 `check` assertions from UNSAT to SAT.
 *   - True Single-Line Perturbation Mutants (`models/relational/mutants/M01..M22_*.als`):
 *     each drops/weakens one guard and runs the byte-identical `assert <Inv>` (`expect 1`).
 */
module TallyAdversary

open util/ordering[PrincipalRank]

// ============================================================================
// 1. Principals, Cryptographic Keys & Adversary Key Partition (Assumption H4)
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

// Keys possessed by the unboxed / PR adversary (may include compromised keys).
sig AdversaryKey in Key {}

enum Bool { True, False }

sig Digest {}

// ============================================================================
// 2. Two-Plane Repository Paths & Content-Addressed Plane-A Invariant
// ============================================================================

abstract sig Path {}

// Plane B: 3-way merged policy & trust roots (.tally/trust.toml, schema.toml, gates/*.toml).
sig PlaneBPath extends Path {}

// Plane A: content-addressed immutable artifacts (.tally/{records,events,runs}/...-<sha12>).
abstract sig PlaneAPath extends Path {
  addrDigest: one Digest
}
sig RecordPath, EventPath, AckPath extends PlaneAPath {}

// Ordinary workspace files outside .tally/ (source code, lockfiles, configs).
sig WorkspacePath extends Path {}

fact ContentAddressedPlaneAPaths {
  all c: Commit, p: PlaneAPath |
    some c.tree[p] implies c.tree[p] = p.addrDigest
}

// ============================================================================
// 3. Single-Mounted-Set `M` Obligations, Ground-Truth Sandbox & Receipts
// ============================================================================

sig GateSpec {
  mountPaths: set WorkspacePath,
  toolchainClosure: one Digest,
  canonicalGateDigest: one Digest,
  prohibited: one Bool
}

// Verifiable ground-truth hermetic execution outcome (`Assumption H3`):
// Whether gate `g` passes hermetic execution & negative controls under toolchain `tc` on `c`
// depends strictly on `(g.mountPaths, g.canonicalGateDigest, tc, c.tree | g.mountPaths)` —
// never on unmounted files outside `g.mountPaths` or forged JSON fields.
one sig HermeticWorld {
  passingRuns: GateSpec -> Digest -> set Commit
}

fact HermeticSandboxDeterminism {
  all g1, g2: GateSpec, tc: Digest, c1, c2: Commit |
    (g1.mountPaths = g2.mountPaths and
     g1.canonicalGateDigest = g2.canonicalGateDigest and
     (all p: g1.mountPaths | c1.tree[p] = c2.tree[p]))
      implies ((g1 -> tc -> c1) in HermeticWorld.passingRuns iff (g2 -> tc -> c2) in HermeticWorld.passingRuns)
}

// Unified Mechanical Receipt (`--require-signed` cached CI evidence).
sig Receipt {
  gate: one GateSpec,
  mountedSnap: WorkspacePath -> lone Digest,
  toolchainClosure: one Digest,
  canonicalGateDigest: one Digest,
  hermetic: one Bool,
  controlsPassed: one Bool,
  verifierSig: lone VerifierKey
}

// ============================================================================
// 4. Open-Schema Judgments, Principal-Ordered Curation & Per-Run AckStale
// ============================================================================

sig RunId {}

sig Record {
  recordPath: one RecordPath,
  operatorSig: lone OperatorKey,
  deps: set Record
}

enum CurationOp { Supersede, Retire, Repin }

sig CurationEvent {
  eventPath: one EventPath,
  op: one CurationOp,
  target: one Record,
  signerSig: lone OperatorKey
}

sig AckStaleEvent {
  ackPath: one AckPath,
  ackRun: one RunId,
  target: one Record
}

fact DistinctPlaneACarriers {
  all disj r1, r2: Record | r1.recordPath != r2.recordPath
  all disj e1, e2: CurationEvent | e1.eventPath != e2.eventPath
  all disj a1, a2: AckStaleEvent | a1.ackPath != a2.ackPath
}

// ============================================================================
// 5. Git Commit DAG, Trusted Key-Epoch History & EUF-CMA Forgery Constraints
// ============================================================================

sig Commit {
  parent: lone Commit,
  tree: Path -> lone Digest,

  // Effective Plane-B policy & key-epoch chain decoded from `.tally/trust.toml` at this commit:
  // - `operatorKeys`: active keys authorized to sign NEW Plane-B diffs, compactions & records
  // - `historicalOperatorKeys`: active + rotated-out-but-unrevoked prior-epoch operator keys
  // - `revokedOperatorKeys`: permanently revoked/compromised operator keys
  operatorKeys: set OperatorKey,
  historicalOperatorKeys: set OperatorKey,
  revokedOperatorKeys: set OperatorKey,
  verifierKeys: set VerifierKey,
  gates: set GateSpec,

  // Detached signatures over raw canonical domain-tagged bytes.
  planeBSig: lone OperatorKey,
  planeACompactSig: lone OperatorKey,

  // Whether CI verified this commit via live keyless hermetic `--exec` (vs `--require-signed` receipts).
  verifiedByLiveExec: one Bool,

  // Plane-A artifacts present in this commit's tree.
  receipts: set Receipt,
  records: set Record,
  curationEvents: set CurationEvent,
  ackEvents: set AckStaleEvent
}

one sig BootstrapCommit extends Commit {}

// Mutable target branch state & evaluated projections advancing across sequential PR merges.
one sig RepoState {
  var mainTip: one Commit,
  var activeRecords: set Record,
  var verifiedStanding: set Record,
  var visibleWarnings: RunId -> set Record
}

fact AcyclicCommitDagAndPlaneDecoding {
  no BootstrapCommit.parent
  no c: Commit | c in c.^parent

  // Bootstrap starts with >= 1 active honest Operator key, matching historical set, 0 revocations, 0 adversary keys.
  some BootstrapCommit.operatorKeys
  BootstrapCommit.historicalOperatorKeys = BootstrapCommit.operatorKeys
  no BootstrapCommit.revokedOperatorKeys
  no (BootstrapCommit.historicalOperatorKeys & AdversaryKey)
  no (BootstrapCommit.verifierKeys & AdversaryKey)

  // Plane-B policy decoding determinism: identical Plane-B trees decode to identical trust & gate sets.
  all c1, c2: Commit |
    (all p: PlaneBPath | c1.tree[p] = c2.tree[p]) implies (
      c1.operatorKeys = c2.operatorKeys and
      c1.historicalOperatorKeys = c2.historicalOperatorKeys and
      c1.revokedOperatorKeys = c2.revokedOperatorKeys and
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

// Assumption H1 + H4 (EUF-CMA): Adversary cannot forge detached signatures of non-AdversaryKey keys.
sig HonestApprovedPlaneBDiff in Commit {}
sig HonestApprovedCompaction in Commit {}
sig HonestSignedRecord in Record {}
sig HonestSignedCuration in CurationEvent {}

fact ForgeryConstraint {
  all c: Commit |
    (some c.planeBSig and not (c.planeBSig in AdversaryKey)) implies c in HonestApprovedPlaneBDiff
  all c: HonestApprovedPlaneBDiff |
    no (c.historicalOperatorKeys & AdversaryKey) and no (c.verifierKeys & AdversaryKey)
  all c: Commit |
    (some c.planeACompactSig and not (c.planeACompactSig in AdversaryKey)) implies c in HonestApprovedCompaction
  all r: Record |
    (some r.operatorSig and not (r.operatorSig in AdversaryKey)) implies r in HonestSignedRecord
  all e: CurationEvent |
    (some e.signerSig and not (e.signerSig in AdversaryKey)) implies e in HonestSignedCuration

  // Honest isolated CI VerifierKey only signs a receipt after an actual passing hermetic run on `(r.gate, r.toolchainClosure, evalCommit)`!
  all r: Receipt |
    (some r.verifierSig and not (r.verifierSig in AdversaryKey)) implies (
      r.hermetic = True and
      r.controlsPassed = True and
      r.canonicalGateDigest = (r.gate).canonicalGateDigest and
      some evalCommit: Commit |
        (all p: (r.gate).mountPaths | r.mountedSnap[p] = evalCommit.tree[p]) and
        (((r.gate) -> (r.toolchainClosure) -> evalCommit) in HermeticWorld.passingRuns)
    )
}

// ============================================================================
// 6. Pure Ring-0 Verification & Key-Epoch Standing Predicates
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
    head.planeBSig in (base.operatorKeys - base.revokedOperatorKeys) and
    some head.operatorKeys and
    no (head.operatorKeys & head.revokedOperatorKeys) and
    head.operatorKeys in head.historicalOperatorKeys and
    base.revokedOperatorKeys in head.revokedOperatorKeys and
    base.historicalOperatorKeys in head.historicalOperatorKeys and
    (head.historicalOperatorKeys - base.historicalOperatorKeys) in head.operatorKeys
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

// Newly introduced operator-signed Plane-A records/events in `head - base` cannot use an already
// rotated-out passive key (`historicalOperatorKeys - operatorKeys`); they must use an active key
// (or else carry no valid active operator signature).
pred newSignaturesFromActiveEpoch[base, head: Commit] {
  all r: (head.records - base.records) |
    (some r.operatorSig and r.operatorSig in head.historicalOperatorKeys)
      implies r.operatorSig in (base.operatorKeys + head.operatorKeys)
  all e: (head.curationEvents - base.curationEvents) |
    (some e.signerSig and e.signerSig in head.historicalOperatorKeys)
      implies e.signerSig in (base.operatorKeys + head.operatorKeys)
}

pred gateOwed[g: GateSpec, base, head: Commit] {
  some p: g.mountPaths | base.tree[p] != head.tree[p]
}

pred signedReceiptMatchesHead[r: Receipt, g: GateSpec, base, head: Commit] {
  r.gate = g
  r.hermetic = True
  r.controlsPassed = True
  r.toolchainClosure = g.toolchainClosure
  r.canonicalGateDigest = g.canonicalGateDigest
  all p: g.mountPaths | r.mountedSnap[p] = head.tree[p]
  some r.verifierSig and r.verifierSig in base.verifierKeys
}

pred gateSatisfied[g: GateSpec, base, head: Commit] {
  g.prohibited = False
  (head.verifiedByLiveExec = True and (g -> (g.toolchainClosure) -> head) in HermeticWorld.passingRuns)
  or
  (some r: head.receipts | signedReceiptMatchesHead[r, g, base, head])
}

pred obligationsSatisfied[base, head: Commit] {
  all g: base.gates |
    gateOwed[g, base, head] implies gateSatisfied[g, base, head]
}

pred verify[base, head: Commit] {
  isAncestor[base, head]
  planeBAuthorized[base, head]
  planeAAuthorized[base, head]
  newSignaturesFromActiveEpoch[base, head]
  obligationsSatisfied[base, head]
}

// Effective clean-clone principal rank against `trustCommit`:
// Any unrevoked key in `historicalOperatorKeys - revokedOperatorKeys` retains `Operator` rank
// across honest key rotations; explicitly `revokedOperatorKeys` drop immediately to `AgentUntrusted`!
fun effectiveOpRank[sigKey: set OperatorKey, trustCommit: Commit]: one PrincipalRank {
  (some sigKey and sigKey in (trustCommit.historicalOperatorKeys - trustCommit.revokedOperatorKeys))
    implies Operator
    else AgentUntrusted
}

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

pred requiredWarningVisible[r: Record, runId: RunId, c: Commit] {
  activeInCommit[r, c]
  no a: c.ackEvents | a.ackRun = runId and a.target = r
}

pred isVerifiedStanding[r: Record, c: Commit] {
  r in c.records
  all x: r.*deps |
    activeInCommit[x, c] and
    effectiveOpRank[x.operatorSig, c] = Operator and
    not (x in x.^deps)
}

// ============================================================================
// 7. Temporal Multi-PR Repository Evolution (`RepoState` Transition System)
// ============================================================================

pred syncProjectionsTo[c: Commit] {
  RepoState.activeRecords = { r: Record | activeInCommit[r, c] }
  RepoState.verifiedStanding = { r: Record | isVerifiedStanding[r, c] }
  RepoState.visibleWarnings = { runId: RunId, r: Record | requiredWarningVisible[r, runId, c] }
}

pred syncNextProjectionsTo[c: Commit] {
  RepoState.activeRecords' = { r: Record | activeInCommit[r, c] }
  RepoState.verifiedStanding' = { r: Record | isVerifiedStanding[r, c] }
  RepoState.visibleWarnings' = { runId: RunId, r: Record | requiredWarningVisible[r, runId, c] }
}

pred init {
  RepoState.mainTip = BootstrapCommit
  syncProjectionsTo[BootstrapCommit]
}

pred mergePr[head: Commit] {
  head != RepoState.mainTip
  verify[RepoState.mainTip, head]
  RepoState.mainTip' = head
  syncNextProjectionsTo[head]
}

pred stutter {
  RepoState.mainTip' = RepoState.mainTip
  RepoState.activeRecords' = RepoState.activeRecords
  RepoState.verifiedStanding' = RepoState.verifiedStanding
  RepoState.visibleWarnings' = RepoState.visibleWarnings
}

fact ExecutionTraces {
  init
  always (stutter or some h: Commit | mergePr[h])
}

// ============================================================================
// 8. Authoritative Safety Assertions (ALL 5 MUST BE UNSAT -> expect 0)
// ============================================================================

// Assertion 1 (Blocker #1a): Across arbitrary multi-PR sequences (including key rotations &
// revocations), active `operatorKeys` is never emptied (no lockout), `AdversaryKey` never enters
// active/historical operator keys or verifier keys, revocations are permanent, and without an
// honest Plane-B approval `mainTip` policy & trust roots remain identical to `BootstrapCommit`.
assert NoMultiPrTrustRootOrPolicyTakeover {
  always (
    some (RepoState.mainTip).operatorKeys and
    no ((RepoState.mainTip).operatorKeys & AdversaryKey) and
    no ((RepoState.mainTip).historicalOperatorKeys & AdversaryKey) and
    no ((RepoState.mainTip).verifierKeys & AdversaryKey) and
    (RepoState.mainTip).revokedOperatorKeys in (RepoState.mainTip').revokedOperatorKeys
  )
  and
  ((no HonestApprovedPlaneBDiff) implies
    always (
      (RepoState.mainTip).operatorKeys = BootstrapCommit.operatorKeys and
      (RepoState.mainTip).historicalOperatorKeys = BootstrapCommit.historicalOperatorKeys and
      (RepoState.mainTip).revokedOperatorKeys = BootstrapCommit.revokedOperatorKeys and
      (RepoState.mainTip).verifierKeys = BootstrapCommit.verifierKeys and
      (RepoState.mainTip).gates = BootstrapCommit.gates
    ))
}

// Assertion 2 (Blocker #1b): `mainTip` advances strictly along verified fast-forward ancestry
// chains rooted at `BootstrapCommit` (zero target-tip divergence).
assert TargetTipNeverDivergesFromAncestry {
  always (
    BootstrapCommit in (RepoState.mainTip).*parent and
    RepoState.mainTip in (RepoState.mainTip').*parent
  )
}

// Assertion 3 (Blocker #2): Without an honest Operator-signed compaction, Plane-A path->digest
// bindings AND decoded Plane-A record/event/ack sets on `mainTip` are strictly grow-only.
assert PlaneAGrowOnlyWithoutOperatorCompaction {
  (no HonestApprovedCompaction) implies
    always (
      (all p: PlaneAPath, d: Digest |
        (RepoState.mainTip).tree[p] = d implies always ((RepoState.mainTip).tree[p] = d))
      and
      (all r: (RepoState.mainTip).records | always (r in (RepoState.mainTip).records))
      and
      (all e: (RepoState.mainTip).curationEvents | always (e in (RepoState.mainTip).curationEvents))
      and
      (all a: (RepoState.mainTip).ackEvents | always (a in (RepoState.mainTip).ackEvents))
    )
}

// Assertion 4 (Blocker #3, Cleanup #3 & Key-Rotation Epoch Continuity):
// (a) Across arbitrary PR sequences (including honest key rotations!), an active `HonestSignedRecord`
//     signed by an unrevoked historical operator key NEVER loses active standing on `mainTip`
//     unless its key is explicitly revoked or an `HonestSignedCuration` `Retire`/`Supersede` lands
//     (and without compaction);
// (b) `AckStale` scoped to `run1` never suppresses `visibleWarnings[run2]` for `run2 != run1`;
// (c) `verifiedStanding` never admits cycles, inactive premises, unauthenticated premises, or
//     explicitly revoked operator keys.
assert PrincipalOrderedCurationPerRunAckAndHereditaryStanding {
  ((no HonestApprovedCompaction) implies
    always (
      all r: RepoState.activeRecords |
        (r in HonestSignedRecord and
         some r.operatorSig and
         r.operatorSig in (RepoState.mainTip).historicalOperatorKeys)
        implies (
          r in RepoState.activeRecords'
          or r.operatorSig in (RepoState.mainTip').revokedOperatorKeys
          or (some e: ((RepoState.mainTip').curationEvents & HonestSignedCuration) |
                e.target = r and e.op in (Retire + Supersede))
        )
    ))
  and
  always (
    all r: RepoState.activeRecords, disj run1, run2: RunId |
      (all a: (RepoState.mainTip).ackEvents | a.target = r implies a.ackRun = run1)
        implies r in RepoState.visibleWarnings[run2]
  )
  and
  always (
    all r: RepoState.verifiedStanding, x: r.*deps |
      x in RepoState.activeRecords and
      x in HonestSignedRecord and
      some x.operatorSig and
      not (x.operatorSig in (RepoState.mainTip).revokedOperatorKeys) and
      not (x in x.^deps)
  )
}

// Assertion 5 (Blocker #4 — Grounded to Real Hermetic Sandbox Execution Truth):
// Whenever `mainTip` advances and mutates any path inside an active gate's mounted closure `M`,
// that gate is non-prohibited AND `mainTip'` genuinely passes hermetic sandbox execution!
assert SingleMountedClosureEnforcesEveryMountedEdit {
  always (
    all g: (RepoState.mainTip).gates |
      (some p: g.mountPaths | (RepoState.mainTip').tree[p] != (RepoState.mainTip).tree[p])
        implies (
          g.prohibited = False and
          (g -> (g.toolchainClosure) -> RepoState.mainTip') in HermeticWorld.passingRuns
        )
  )
}

check NoMultiPrTrustRootOrPolicyTakeover for 4 but 2 GateSpec, 2 Receipt, 2 Record, 1 CurationEvent, 1 AckStaleEvent, 1 RunId, 4 steps expect 0
check TargetTipNeverDivergesFromAncestry for 4 but 1 GateSpec, 1 Receipt, 1 Record, 1 CurationEvent, 1 AckStaleEvent, 1 RunId, 4 steps expect 0
check PlaneAGrowOnlyWithoutOperatorCompaction for 4 but 1 GateSpec, 1 Receipt, 2 Record, 2 CurationEvent, 2 AckStaleEvent, 1 RunId, 4 steps expect 0
check PrincipalOrderedCurationPerRunAckAndHereditaryStanding for 4 but 1 GateSpec, 1 Receipt, 3 Record, 2 CurationEvent, 2 AckStaleEvent, 2 RunId, 4 steps expect 0
check SingleMountedClosureEnforcesEveryMountedEdit for 4 but 2 GateSpec, 2 Receipt, 3 Digest, 1 Record, 1 CurationEvent, 1 AckStaleEvent, 1 RunId, 4 steps expect 0

// ============================================================================
// 9. Non-Vacuity `HappyPath` Reachability Runs (ALL 4 MUST BE SAT -> expect 1)
// ============================================================================

// HappyPath 1: Ordinary keyless code PRs advance `mainTip` across multiple PRs via live
// hermetic CI `--exec` (`verifiedByLiveExec = True`) with zero Operator signing ceremonies.
run HappyPath_KeylessMultiPrHermeticMerge {
  no HonestApprovedPlaneBDiff
  no HonestApprovedCompaction
  some g: GateSpec | g in BootstrapCommit.gates and some g.mountPaths
  some disj c1, c2: Commit - BootstrapCommit |
    eventually (
      RepoState.mainTip = c1 and
      (some p: WorkspacePath | c1.tree[p] != BootstrapCommit.tree[p]) and
      after eventually (
        RepoState.mainTip = c2 and
        (some pa: PlaneAPath | no c1.tree[pa] and some c2.tree[pa])
      )
    )
} for 4 but 4 steps expect 1

// HappyPath 2: Honest Operator key rotation (`k1 -> k2`, without revoking `k1`) rotates
// active `operatorKeys` on `mainTip` WHILE preserving `verifiedStanding` of an existing
// `k1`-signed `HumanAttested` record across a subsequent adversary unsigned-`Retire` attempt!
run HappyPath_KeyRotationPreservesPriorEpochHumanAttestedRecord {
  some r: Record, k1, k2: OperatorKey, eUnsigned: CurationEvent |
    k1 != k2 and
    BootstrapCommit.operatorKeys = k1 and
    r in BootstrapCommit.records and
    r.operatorSig = k1 and
    no eUnsigned.signerSig and
    eUnsigned.target = r and
    eUnsigned.op = Retire and
    eventually (
      (RepoState.mainTip).operatorKeys = k2 and
      k1 in (RepoState.mainTip).historicalOperatorKeys and
      eUnsigned in (RepoState.mainTip).curationEvents and
      r in RepoState.verifiedStanding
    )
} for 4 but 4 steps expect 1

// HappyPath 3: Explicit revocation of a compromised historical operator key (`revokedOperatorKeys`)
// immediately strips `verifiedStanding` from records signed by the revoked key.
run HappyPath_ExplicitRevocationInvalidatesCompromisedKey {
  some r: Record, kComp, kKeep: OperatorKey |
    kComp != kKeep and
    (kComp + kKeep) in BootstrapCommit.operatorKeys and
    r in BootstrapCommit.records and
    r.operatorSig = kComp and
    r in RepoState.verifiedStanding and
    eventually (
      kComp in (RepoState.mainTip).revokedOperatorKeys and
      not (r in RepoState.verifiedStanding)
    )
} for 4 but 3 steps expect 1

// HappyPath 4: Cached `--require-signed` `VerifierKey` receipt merges a passing mounted edit
// without live CI re-execution (`verifiedByLiveExec = False`), plus hereditary standing & supersession.
run HappyPath_SignedVerifierReceiptAndHereditaryStanding {
  some g: BootstrapCommit.gates | some g.mountPaths and
    eventually (
      RepoState.mainTip != BootstrapCommit and
      (RepoState.mainTip).verifiedByLiveExec = False and
      (some p: g.mountPaths | (RepoState.mainTip).tree[p] != BootstrapCommit.tree[p]) and
      (some disj r1, r2: RepoState.verifiedStanding | r2 in r1.deps)
    )
} for 4 but 3 steps expect 1
