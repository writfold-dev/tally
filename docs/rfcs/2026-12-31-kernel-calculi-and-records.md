# RFC 2: Ring 0 Pure Kernel Calculi (`tally-kernel`) & Ring 1 Two-Plane Ledger/Records (`tally-records`)

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M1`, `M2`, `M3`, `W1–W8`
- **Budgets:** Ring 0 `crates/tally-kernel` $\approx 3{,}950$ prod Rust SLOC (`5` modules, **25 calibrated Lean 4 theorems**); Ring 1 `crates/tally-records` $\approx 3{,}200$ prod Rust SLOC; full Lean 4 proof + `Tauten.Calibrate` gate **`< 2 minutes`**.

---

## 1. Ring 0: `crates/tally-kernel` (Five Pure Calculi, `~3,950` SLOC, Zero Domain/Harness Nouns)

`crates/tally-kernel` is `#![no_std]`, `#![forbid(unsafe_code)]`, has **zero Cargo dependencies** (`external_deps = []`), zero ambient effects (`effects = []`), zero floats, zero slice indexing, zero panics, zero domain nouns, **zero harness hook names**, and zero `#[expect]`/`#[allow]` attributes.

Every decision in `tally` lives in one of **five** Charon/Aeneas-clean modules (`split = "module"`):

### 1.1 Calculus 1 — `tri_account` (`~400` SLOC, Axiom W3)
Implements conserved host-computed Accounted-Universe Kleene-3 logic, mandatory negative-control sensitivity accounting, and 4-state boundary sensor soak promotion:
- **Core types:**
  - `Tri ::= No | Unknown | Yes` (`and_k`: `No` absorbs; `Unknown` absorbs `Yes`; `Yes ∧_K Yes = Yes`).
  - `Account { total_in_scope: u32, policy_excluded: u32, judged: u32, remainder: u32 }` *(computed strictly by the trusted Ring-2 engine over `Tree ↾ scope` and `policy(base).exclude_globs`; never self-reported by an agent!)*
  - `ControlSummary { required: u32, refused: u32, passed_vacuously: u32, errored: u32, allow_uncontrolled: bool }`
  - `SensorSummary { unmatched: u64, matched_allow: u64, matched_deny: u64, eval_errors: u64, distinct_days: u32 }`
  - `SoakPolicy { min_matched: u64, min_days: u32 }`
- **Conserved universal folding (`fold_universe`):**
  - Checks conservation first: if `judged.checked_add(policy_excluded).and_then(|s| s.checked_add(remainder)) != Some(total_in_scope)`, returns `Tri::Unknown`.
  - Returns `Tri::No` immediately if any judged item is `Tri::No` or `controls.passed_vacuously > 0`.
  - Returns `Tri::Unknown` if `remainder > 0`, `judged == 0`, `controls.errored > 0`, `controls.refused < controls.required`, or **`(!controls.allow_uncontrolled && controls.required == 0)`** (non-vacuous controls mandatory by default!).
  - Returns `Tri::Yes` **iff** conservation holds, `remainder == 0`, `judged > 0`, `all_yes`, `controls.passed_vacuously == 0`, `controls.errored == 0`, `controls.refused == controls.required`, and `(controls.required >= 1 || controls.allow_uncontrolled)`.
- **Admission & Soak predicates:**
  - `admits(t: Tri) -> bool := matches!(t, Tri::Yes)`
  - `can_promote_soak(s: SensorSummary, p: SoakPolicy) -> bool`:
    `p.min_matched > 0 && s.eval_errors == 0 && s.distinct_days >= p.min_days && s.matched_allow.saturating_add(s.matched_deny) >= p.min_matched`
- **5 Calibrated Lean 4 theorems (`TriAccount.lean`):**
  1. `no_absorbs`
  2. `account_conservation_and_non_vacuous_controls`
  3. `unknown_never_admits`
  4. `unmatched_never_satisfies_soak`
  5. `soak_monotone_in_thresholds`

### 1.2 Calculus 2 — `witness` (`~750` SLOC, Axiom W1)
Evaluates the Closed Pin Algebra $\Pi$, 4-way `SlicePin` matching (`Stale != Refuted`), and dual timeless/live evaluation modes:
- **Closed Pin Algebra (`Pin`) & Dual Evaluation Mode (`EvalMode`):**
  - `EvalMode ::= TimelessVerify | LiveAt { now_ms: u64 }`
  - `SlicePin { repo_tag: u32, path_tag: u64, byte_lo: u32, byte_hi: u32, line_lo: u32, line_hi: u32, h_blob: Digest32, h_slice: Digest32 }`
  - `TreePin { repo_tag: u32, globs_hash: Digest32, h_tree: Digest32 }`
  - `RecordPin { id_tag: u64, h_blob: Digest32 }`
  - `BlobPin { uri_tag: u64, h_sha256: Digest32, t_obs_ms: u64, ttl_ms: u64 }`
  - `ProductPin(PinIdx, PinIdx)` *(arena-indexed DAG node in `no_std` slices)*
- **Exact `SliceObs` $\to$ `Structural` Classification (`eval_slice_obs`):**
  - Target file absent and 0 unique relocation $\implies$ `Structural::Gone` (`Tri::No`).
  - Target file present and (`blob_sha_eq` **OR** `slice_at_bounds_sha_eq`) $\implies$ **`Structural::Intact`** (`Tri::Yes`) — unrelated edits elsewhere in the file keep `SlicePin` `Intact`!
  - Exact slice bytes relocated with `match_count == 1` $\implies$ **`Structural::Moved { new_path_tag, new_byte_lo, new_byte_hi, new_line_lo, new_line_hi }`** (`Tri::Yes`, with `repin_advisory = true`).
  - File present and `match_count > 1` $\implies$ `Structural::AmbiguousDuplicate` (`Tri::Unknown`, *Stale*).
  - File present and `match_count == 0` (e.g., `cargo fmt` or edited slice) $\implies$ `Structural::Modified` (`Tri::Unknown`, *Stale — never falsely `Refuted`!*).
  - Missing object in `GIT_NO_LAZY_FETCH=1` ODB $\implies$ `Structural::PromisorMissing` (`Tri::Unknown`).
- **Dual-Mode `(Structural × Temporal × EvalMode) -> Tri` Homomorphism:**
  - Under `EvalMode::TimelessVerify`, wall-clock TTL expiry (`Expired | ClockSkew` or expired confirmation with `sha_eq: true`) normalizes to `Temporal::Timeless`, making `tally verify(base, head)` strictly time-independent, while `ConfirmedNotModified { sha_eq: false, .. }` still evaluates to `Tri::No`.
  - Under `EvalMode::LiveAt { now_ms }`, `Expired` and `ClockSkew` evaluate to `Tri::Unknown` (*Stale*).
  - Verdict mapping:
    - `(Intact | Moved{..}, Timeless | WithinTtl{..} | ConfirmedNotModified{sha_eq: true, within_ttl: true}) => Tri::Yes`
    - `(Gone, _) | (_, ConfirmedNotModified{sha_eq: false, ..}) => Tri::No`
    - All remaining states (`Modified`, `AmbiguousDuplicate`, `PromisorMissing`, `Cycle`, live `Expired`, `ClockSkew`) `=> Tri::Unknown`
  - `eval_pin(ProductPin(a, b), mode) = and_k(eval_pin(a, mode), eval_pin(b, mode))`
- **5 Calibrated Lean 4 theorems (`Witness.lean`):**
  6. `slice_pin_unrelated_edit_stays_intact`
  7. `unique_relocation_moves_to_yes_and_modified_is_stale_unknown`
  8. `confirmed_not_modified_renews_iff_sha_eq`
  9. `product_pin_homomorphism`
  10. `timeless_verify_clock_independent`

### 1.3 Calculus 3 — `judgment` (`~950` SLOC, Axioms W1, W2, W4, W8)
Evaluates universal open-schema `Judgment` DAGs via **Tarjan SCC condensation**, `RecordLifecycle` standing, and total `RunStatus` join-semilattices:
- **Explicit Ring-0 Types (Zero Domain Nouns):**
  - `SubjectTag(u64)` (lowered from canonical `SubjectKey ::= PathPrefix | SymbolSlug`).
  - `Principal ::= AgentUntrusted | HostSession { session_tag: u64 } | TrustedVerifier { key_tag: u64 } | Operator { key_tag: u64 }`
  - `Modality ::= Reported | Witnessed | Mechanical | HumanAttested` (4 discrete non-promotable channels).
  - `Polarity ::= Affirmative | Negative`
  - `RecordLifecycle ::= Draft | Active | Retired | Superseded { by_ids: &[u64] }` *(non-empty sorted set in arena slice; join order `Draft < Active < Retired < Superseded(S1 ∪ S2)`)*
  - `lifecycle_tri(Draft) = Unknown`, `lifecycle_tri(Active) = Yes`, `lifecycle_tri(Retired | Superseded{..}) = No`.
  - `JudgmentNode { id_tag: u64, kind_tag: u32, polarity: Polarity, subjects: &[SubjectTag], principal: Principal, modality: Modality, lifecycle: RecordLifecycle, pins: &[PinIdx], deps: &[u64], def_digest: Digest32, account: Account, v0: Tri }`
- **Order-Independent Tarjan SCC Condensation + Topological Kleene-3 Fold (`eval_judgment_dag`):**
  - Runs iterative Tarjan SCC decomposition over `JudgmentNode` arena slices to partition $V$ into topological SCCs without recursion or heap allocation.
  - Folds condensation DAG bottom-up:
    - Non-cyclic singleton $\{u\}$: `and_k(lifecycle_tri(u.lifecycle), and_k(u.v0, and_k(eval_pins(u), fold_deps(u))))`.
    - Cyclic SCC ($|\text{SCC}| \ge 2$ or self-loop $(u, u) \in E$): assigns every $u \in \text{SCC}$ the exact component value `and_k(Tri::Unknown, and_k(meet_all_local_in_scc, meet_all_external_exits_of_scc))` — guaranteeing **100% permutation invariance**, `Cycle != Yes`, and full `Tri::No` absorption across cycles!
- **Total `RunStatus` Join-Semilattice & Unconditional Abandon:**
  - `RunStatus ::= Open | Active | Closed | Abandoned { reasons: &[u64] } | Sealed { seals: &[u64] }`
  - Total rank join (`join_run_status`): `Open < Active < Closed < Abandoned(R1 ∪ R2) < Sealed(S1 ∪ S2)` — associative, commutative, idempotent, zero LWW timestamp tie-breaking!
  - Every `Run` requires `subjects.len() >= 1`, and `admit_abandon(status)` returns `true` for every unsealed status (`Open | Active | Closed | Abandoned`) regardless of unmet obligations or local hygiene flags.
- **5 Calibrated Lean 4 theorems (`Judgment.lean`):**
  11. `cycle_fold_order_independent`
  12. `citation_cycle_and_transitive_rot_sound`
  13. `non_active_lifecycle_never_yields_yes`
  14. `semilattice_join_laws`
  15. `abandon_unconditional_and_run_never_keyless`

### 1.4 Calculus 4 — `admission` (`~900` SLOC, Axioms W2, W3, W5)
Implements zero-trust `verify_range` (`verify_soundness`), unified `{Mutate, Seal, Egress}` boundary admission, single-tree `BreakGlassWaiver`, and domain-agnostic post-cut witness checking:
- **Core types (Zero Harness Nouns!):**
  - `Boundary ::= Mutate | Seal | Egress`
  - `ModalitySet(u8)` (`ModalitySet::EMPTY` = unconditional prohibition $\bot$).
  - `Mode ::= Enforce | Audit`
  - `Stratum ::= RemediationAndRead | BoundaryEffect(Boundary)`
  - `ReceiptAuth ::= Unauthenticated | LiveHermeticExec | SignedByTrustedVerifier { key_tag: u64 }`
  - `CandidateReceipt { gate_id: u64, def_digest: Digest32, pin_sha: Digest32, hermetic: bool, auth: ReceiptAuth, account: Account, controls: ControlSummary }`
  - `SignedAttestation { gate_id: u64, def_digest: Digest32, pin_sha: Digest32, operator_key_tag: u64, sig_valid: bool }`
  - `BreakGlassWaiver { gate_id: u64, base_def_digest: Digest32, head_content_tree_sha: Digest32, operator_key_tag: u64, sig_valid: bool }`
  - `TraceEntry ::= DirectRead { pin_digest: Digest32, observed_at_cut: u32 } | DelegatedRead { child_session_tag: u64, pin_digest: Digest32, merged_at_cut: u32 }`
  - `SensorEvent ::= Unmatched | MatchedAllow | MatchedDeny { enforced: bool } | EvalError`
- **Zero-Trust `verify_obligation_at_base` (`verify_soundness`):**
  For any diff-owed `Mode::Enforce` obligation $g$ loaded from `policy(base)`:
  1. If `g.accept.is_empty()`, returns `Deny` ($\bot$; even `BreakGlassWaiver` cannot override `accept = ∅` unless `policy(base)` is amended in its own PR where `g` was not yet prohibiting `.tally/gates/`, or via `g.allow_break_glass` for broken verifier scripts).
  2. Accepts via **`Mechanical`** iff `"mechanical" ∈ g.accept` and there exists $r \in \text{receipts}$ with `r.hermetic == true`, `r.gate_id == g.id`, `r.def_digest == g.base_def_digest`, `r.pin_sha == head_scope_pin_sha`, `matches!(r.auth, LiveHermeticExec | SignedByTrustedVerifier{..})` (verified against `TrustRoot(base).verifier_keys`), and `fold_universe(r.account, r.controls) == Tri::Yes`. **Unsigned or `hermetic == false` receipts are unconditionally rejected!**
  3. Accepts via **`HumanAttested`** iff `"human_attested" ∈ g.accept` and there exists a `SignedAttestation` matching `(g.id, g.base_def_digest, head_scope_pin_sha)` with `sig_valid == true` under `TrustRoot(base).operator_keys`.
  4. Accepts via **`BreakGlassWaiver`** (for broken verifier/control at `base`) iff `g.accept != ∅` and there exists a `BreakGlassWaiver` matching `(g.id, g.base_def_digest, head_content_tree_sha)` with `sig_valid == true` under `TrustRoot(base).operator_keys` (emitting `AcceptedWithBreakGlassWaiver`).
- **Domain-Agnostic Post-Cut Witness Laws:**
  - `is_live_direct_witnessed(pin_digest, current_cut, trace)` holds **iff** there exists `TraceEntry::DirectRead { pin_digest: d, observed_at_cut }` with `d == pin_digest && observed_at_cut >= current_cut`.
  - `DelegatedRead` never satisfies `is_live_direct_witnessed` (checked only when `WitnessPolicy.accept_delegated == true`), and `ContextCut(k)` advances `current_cut = max(current_cut, k)` without touching durable records.
- **5 Calibrated Lean 4 theorems (`Admission.lean`):**
  16. `verify_soundness`
  17. `pr_adversary_cannot_forge_verify`
  18. `more_obligations_never_admit_more`
  19. `live_direct_witness_requires_post_cut_read_and_distinct_delegation`
  20. `stratified_no_deadlock`

### 1.5 Calculus 5 — `packet_provenance` (`~950` SLOC, Axioms W2, W5, W6, W7)
Implements liveness-preserving context projection ($\pi_W$), `$TALLY_OUTBOX` `Reported`-only promotion, `box`/`seal` membrane plans, and rebase-surviving `why path:line`:
- **Liveness-Preserving Projector (`project_packet`):**
  - `CurationState ::= Unacknowledged | AcknowledgedAtCurrentDrift | DemotedToAdvisory`
  - Strict tier order:
    1. `Tier::RequiredGoalAndSubjects`
    2. `Tier::RequiredOwedObligationsAndMutateHygiene`
    3. `Tier::RequiredUnackedStalePremisesInScope` *(only `Active` stale/invalidated premises with `curation == Unacknowledged`!)*
    4. `Tier::RequiredActiveNegativeJudgmentsInScope` *(only `Active` `Negative` items with `curation == Unacknowledged`!)*
    5. `Tier::OptionalBackgroundContext` *(fresh `Active` items, `AcknowledgedAtCurrentDrift` stale items, `DemotedToAdvisory` historical negatives, latest checkpoint)*
  - Transitions `Repin` (restoring `Yes`), `AckStale`, `DemoteToAdvisory`, `Supersede`, and `Retire` strictly move items out of Tiers 3–4 so fixed budgets always recover `complete == true` (`omitted_required == 0`).
- **`$TALLY_OUTBOX` Host Promoter (`promote_outbox_entry`):**
  - Maps any staged `OutboxDraft` emitted inside `tally box` strictly to `PromotedRecord { principal: Principal::AgentUntrusted, modality: Modality::Reported, sig_valid: false }`, rejecting any staged receipt/waiver/policy mutation.
- **Membrane & Provenance Calculi (`box_plan`, `admit_seal`, `resolve_why`):**
  - `box_plan`: verifies `.git`, `commondir`, and `.tally/` are `MountMode::ReadOnly`, host keys/credentials are unmounted, and `$TALLY_OUTBOX` is the sole writable ledger-staging mount.
  - `admit_seal`: verifies parent-tip CAS (`shown_parent == now_parent`), clean local `Mutate` hygiene, `policy_digest` match, and `Boundary::Seal` obligation satisfaction.
  - `resolve_why`: resolves `Current(HunkMatch) | MovedByContent(HunkMatch) | MovedByHop(HunkMatch) | Unrecorded` from commit trailers / `refs/tally/seals` / `.tally/blobs/` hunk digests.
- **5 Calibrated Lean 4 theorems (`PacketProvenance.lean`):**
  21. `packet_respects_budget_and_tier_dominance`
  22. `packet_liveness_under_resolution`
  23. `outbox_promotion_never_escalates_modality`
  24. `box_plan_ro_ledger_and_outbox_isolation`
  25. `admit_seal_cas_and_provenance_sound`

---

## 2. Ring 1: `crates/tally-records` (`~3,200` SLOC, Two-Plane Ledger, Offline Ed25519 & Persisted Wire Contracts)

`crates/tally-records` is locked to `effects = []`, `allowed_deps = ["tally_kernel"]`, pure offline Ed25519 verification (`ed25519-dalek`, zero OpenSSL, zero `"net"`), and zero domain/harness nouns.

### 2.1 Two-Plane On-Disk Git Layout (`.tally/` + `refs/tally/seals`) & Non-Git XDG State

```text
.tally/
  # --- PLANE B: Mutable Policy & Trust Roots (Git 3-way merged; verify loads from <base>!) ---
  config.toml                                   # Repo settings, mounted offline repos, max_blob_bytes, default budget
  schema.toml                                   # Open user-defined [[kinds]] & [[link_types]]
  trust.toml                                    # Authorized offline Ed25519 / SSH public keys (verifier_keys, operator_keys)
  gates/<slug>.toml                             # Unified Obligations ({mutate, seal, egress}, scope, inputs, exclude_globs, controls)

  # --- PLANE A: Conflict-Free Set-Union Semilattice (Immutable / Append-Only Content-Addressed Files!) ---
  blobs/sha256/<ab>/<sha256>.blob               # Portable CAS: cited BlobPin payloads (<= max_blob_bytes) & -U0 seal hunk tables
  records/<kind>/<slug>.md                      # Immutable Active Judgments (supersedes = [...] written in NEW record's file!)
  events/<YYYY-MM>/<op>-<hash8>.json            # <=16KiB LedgerEvent: SnapshotMeta, ConfirmedNotModified, Retire, Repin, AckStale, BreakGlassWaiver
  runs/<YYYY-MM>/<run_id>/
    0000-open-<hash8>.json                      # <=16KiB RunEvent::Open (subjects: NonEmptySet<SubjectKey>)
    0001-attach-<hash8>.json                    # <=16KiB RunEvent::AttachSession (session_id)
    0002-receipt-<gate>-<hash8>.json            # <=16KiB RunEvent::Receipt (hermetic, env_digest, toolchain_digest, spool_shas, ed25519_sig)
    0003-seal-<hash8>.json                      # <=16KiB RunEvent::Seal (parent_oid, content_tree_sha, hunks_blob_sha256 — ZERO self-hash!)
    0004-abandon-<hash8>.json                   # <=16KiB RunEvent::Abandon (reason) or RunEvent::Close

refs/tally/seals                                # Post-commit Git notes ref mapping finalized commit_oid -> signed SealAttestation

.git/tally/                                     # Derived local state (inside commondir; shared across 16 worktrees!)
  indexes/index-<head_tally_tree_sha>.sqlite    # Immutable RO FTS5/trigram snapshot looked up directly by HEAD:.tally tree OID (NO CURRENT!)
  outbox/<run_id>/<seq>-<hash8>.json            # $TALLY_OUTBOX staging written inside tally box -> promoted strictly as Reported
  worktrees/<run_id>/                           # Reversible candidate worktrees W_cand
  scratch/                                      # Ephemeral hermetic negative-control & gate workspaces

$XDG_STATE_HOME/tally/                          # Non-Git local state (zero git status pollution; NEVER used for portable BlobPins!)
  spool/sha256/<ab>/<sha256>.log                # Non-cited ephemeral >16KiB verifier stdout/stderr spill logs ONLY
  telemetry/<repo_id>/<YYYY-MM>.jsonl           # O_APPEND <=4096B HookEventRow 4-state sensor stream
  traces/<repo_id>/<session_id>.jsonl           # Session-local DirectRead / DelegatedRead / ContextCut(k) witness trace
```

### 2.2 Open `.tally/schema.toml` & `.tally/trust.toml` Contracts

```toml
# .tally/schema.toml — 100% user-defined domain vocabulary
schema = "tally.schema.v1"

[[kinds]]
slug = "architecture"
require_pins_when_active = true
allowed_modalities = ["reported", "witnessed", "mechanical", "human_attested"]

[[link_types]]
rel = "refines"
from_kinds = ["*"]
to_kinds = ["*"]
acyclic = true
```

```toml
# .tally/trust.toml — Offline Ed25519 / OpenSSH public keys (anchored at policy(base)!)
schema = "tally.trust.v1"

[[verifier_keys]]
id = "ci-linux-x64"
pubkey = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI..."

[[operator_keys]]
id = "owner-workstation"
pubkey = "ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAI..."
```

- Every `RunEvent`, `LedgerEvent`, and `OutboxEntry` carries `#[tauten::persisted]` and **`#[tauten::refined(byte_len <= 16384, serde)]`**, referencing `.tally/blobs/` for hunk tables or `$XDG_STATE_HOME/tally/spool/` for ephemeral stdout/stderr so no event ever exceeds 16 KiB.

### 2.3 `#[tauten::persisted]` Streaming JSONL (`Stream<Rec<s>>`) & `collet.loc.v1`

1. **Zero outer array envelopes:** Every `--jsonl` verb emits one self-contained `#[tauten::persisted]` JSON object per `\n`-terminated line (`JudgmentRow`, `DriftRow`, `ImpactRow`, `RunStateRow`, `WitnessVerdictRow`, `GateStandingRow`, `HookEventRow`, `SnapshotMetaRow`, `ProvenanceRow`, `PacketRecord`, `VerifyVerdictRow`, `GcActionRow`, `DoctorCheckRow`), locked in `tauten-persisted.lock` (`TAU-P001`, `TAU-P002`).
2. **Explicit audit fields on wire rows:** `GateStandingRow` and `VerifyVerdictRow` expose `hermetic: bool`, `auth_kind`, `uncontrolled: bool`, and `break_glass_waiver: Option<WaiverRef>` so weakened controls or break-glass overrides are never silent.
3. **Native `collet.loc.v1` (`--locs`):** `tally stale --locs`, `tally find --locs`, `tally impact --locs`, and `tally why --locs` emit `ColletLocV1` (`path`, `line`, `col`, `label`, `severity`) for zero-retype `seam --locate=nul | __collet_edit_loc` handoffs ($k = 2$).
