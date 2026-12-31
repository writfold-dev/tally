# RFC 2: Ring 0 Pure Kernel Calculi (`tally-kernel`) & Ring 1 Content-Addressed Two-Plane Ledger (`tally-records`)

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Multi-PR Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M1`, `M2`, `M3`, `W1–W8`
- **Scale Bands & Budgets:** Ring 0 `crates/tally-kernel` `~3k–5k` advisory prod Rust SLOC (`5` modules, **14 substantive calibrated Lean 4 theorems**); Ring 1 `crates/tally-records` compact pure codecs & detached Ed25519/`SSHSIG` verifier; full Lean 4 proof + `Tauten.Calibrate` gate **`< 2 minutes`**.

---

## 1. Ring 0: `crates/tally-kernel` (Five Pure Calculi, Zero Domain/Harness Nouns, Zero index/lowlink SCC Bloat)

`crates/tally-kernel` is `#![no_std]`, `#![forbid(unsafe_code)]`, has **zero Cargo dependencies** (`external_deps = []`), zero ambient effects (`effects = []`), zero floats, zero slice indexing, zero panics, zero domain nouns, **zero harness hook names**, and zero `#[expect]`/`#[allow]` attributes.

Every decision in `tally` lives in one of **five** Charon/Aeneas-clean modules (`split = "module"`):

### 1.1 Calculus 1 — `tri_account` (Axiom W3: Honest Multi-Target `Account`, Controls & 4-State Soak)
Drops the fake single-command conservation tautology and tracks `Account` strictly where `tally` enumerates multiple concrete targets ($N$ pins in `stale`, $C$ negative controls in `gate run`):
- **Core types:**
  - `Tri ::= No | Unknown | Yes` (`and_k`: `No` absorbs; `Unknown` absorbs `Yes`; `Yes ∧_K Yes = Yes`).
  - `MultiTargetAccount { total_targets: u32, judged: u32, remainder: u32 }` *(valid iff `judged.checked_add(remainder) == Some(total_targets)`; `remainder > 0` forces `Tri::Unknown`)*.
  - `ControlSummary { total_controls: u32, refused: u32, passed_vacuously: u32, errored: u32, allow_uncontrolled: bool }`
  - `ExecVerdict ::= ExitZero | ExitNonZero | TimedOut`
  - `SensorSummary { unmatched: u64, matched_allow: u64, matched_deny: u64, eval_errors: u64, distinct_days: u32 }`
  - `SoakPolicy { min_matched: u64, min_days: u32 }`
- **Decision functions:**
  - `fold_multi_target(acct: MultiTargetAccount, any_no: bool, all_yes: bool) -> Tri`: returns `No` if `any_no`; else requires `judged + remainder == total_targets && remainder == 0 && all_yes` for `Yes`, returning `Unknown` otherwise.
  - `eval_gate_outcome(exec: ExecVerdict, controls: ControlSummary) -> Tri`:
    - Returns `Tri::No` if `matches!(exec, ExitNonZero)` or `controls.passed_vacuously > 0`.
    - Returns `Tri::Unknown` if `matches!(exec, TimedOut)`, `controls.errored > 0`, `controls.refused != controls.total_controls`, or `(!controls.allow_uncontrolled && controls.total_controls == 0)`.
    - Returns `Tri::Yes` **iff** `matches!(exec, ExitZero)`, `controls.passed_vacuously == 0`, `controls.errored == 0`, `controls.refused == controls.total_controls`, and `(controls.total_controls >= 1 || controls.allow_uncontrolled)`.
  - `can_promote_soak(s: SensorSummary, p: SoakPolicy) -> bool`:
    `p.min_matched > 0 && s.eval_errors == 0 && s.distinct_days >= p.min_days && s.matched_allow.saturating_add(s.matched_deny) >= p.min_matched`
- **Substantive Calibrated Lean 4 Theorems (`TriAccount.lean`, 2 theorems):**
  1. `multi_target_account_and_controls_non_vacuous`
  2. `soak_promotion_rejects_vacuous_and_errored_streams`

### 1.2 Calculus 2 — `witness` (Axioms W1, W2: Same-Path 4-Way `SlicePin`, Dual `EvalMode` & Interval Witness)
Evaluates the Closed Pin Algebra $\Pi$, restricts `Moved -> Yes` strictly to same-path or verified Git renames, and checks interval-containment post-cut `DirectRead` witnesses:
- **Closed Pin Algebra (`Pin`) & Dual Evaluation Mode (`EvalMode`):**
  - `EvalMode ::= TimelessVerify | LiveAt { now_ms: u64 }`
  - `SlicePin { repo_tag: u32, path_tag: u64, byte_lo: u32, byte_hi: u32, line_lo: u32, line_hi: u32, h_blob: Digest32, h_slice: Digest32 }`
  - `TreePin { repo_tag: u32, globs_hash: Digest32, h_tree: Digest32 }`
  - `RecordPin { id_tag: u64, h_blob: Digest32 }`
  - `BlobPin { uri_tag: u64, h_sha256: Digest32, t_obs_ms: u64, ttl_ms: u64 }`
  - `ProductPin(PinIdx, PinIdx)`
- **Same-Path / Verified-Rename 4-Way `SliceObs` $\to$ `Structural` (`eval_slice_obs`):**
  - Target `path` absent and `verified_git_rename == None` $\implies$ **`Structural::Gone` (`Tri::No`)** — even if identical slice bytes exist in an unrelated file, test fixture, or doc!
  - Effective target file (`path`, or `renamed_path` when `verified_git_rename == Some(renamed_path)`) present:
    - Same path and (`blob_sha_eq` **OR** `slice_at_bounds_sha_eq`) $\implies$ **`Structural::Intact` (`Tri::Yes`)**.
    - Exact non-empty `h_slice` matches uniquely (`match_count_in_target_file == 1`) within that same path or verified Git-renamed path $\implies$ **`Structural::Moved { new_path_tag, new_byte_lo, new_byte_hi, new_line_lo, new_line_hi }` (`Tri::Yes`)**.
    - `match_count_in_target_file > 1` $\implies$ `Structural::AmbiguousDuplicate` (`Tri::Unknown`, *Stale*).
    - `match_count_in_target_file == 0` $\implies$ `Structural::Modified` (`Tri::Unknown`, *Stale — never falsely `Refuted`!*).
  - Missing object in offline `GIT_NO_LAZY_FETCH=1` ODB $\implies$ `Structural::PromisorMissing` (`Tri::Unknown`).
- **Dual-Mode `(Structural × Temporal × EvalMode) -> Tri` & Interval Witness Laws:**
  - `EvalMode::TimelessVerify` checks `.tally/blobs/` payload integrity (`blob_present_and_sha_eq`) and ignores wall-clock `ttl_ms` / `now_ms`.
  - `EvalMode::LiveAt { now_ms }` maps `Expired | ClockSkew` to `Tri::Unknown`, extending TTL via real-bytes-hashed `ConfirmedNotModified { computed_sha_eq: true, t_obs_ms }`.
  - **Interval-Containment Post-Cut Witness (`is_live_direct_witnessed`):**
    - `TraceEntry ::= DirectRead { repo_tag: u32, path_tag: u64, blob_digest: Digest32, byte_lo: u32, byte_hi: u32, observed_at_cut: u32 } | DelegatedRead { child_session_tag: u64, repo_tag: u32, path_tag: u64, blob_digest: Digest32, byte_lo: u32, byte_hi: u32, merged_at_cut: u32 }`
    - A `SlicePin` with `[lo, hi)` on `(repo_tag, path_tag, h_blob)` is live-direct-witnessed at `current_cut` **iff** `lo <= hi` and there exists a `DirectRead` on `(repo_tag, path_tag, h_blob)` with **`a <= lo && hi <= b && observed_at_cut >= current_cut`** (so reading a whole file `[0, len)` covers every slice in that file!).
    - `advance_cut(current_cut: u32) -> Option<u32>` increments **`current_cut.checked_add(1)`** (`current_cut' = current_cut + 1`), invalidating all pre-cut reads uniformly across RFC 2 and RFC 3.
- **Substantive Calibrated Lean 4 Theorems (`Witness.lean`, 3 theorems):**
  3. `slice_pin_intact_on_disjoint_edit_and_same_path_move_only`
  4. `timeless_verify_clock_independent`
  5. `direct_witness_interval_containment_and_monotone_cut`

### 1.3 Calculus 3 — `judgment` (Axioms W1, W2, W4: Unified Nodes, Principal Order, Hereditary Standing & Monotone Kleene Fixpoint)
Replaces iterative SCC stack (`~450` SLOC) with **25-line monotone Kleene fixed-point iteration** over the flat information CPO ($\mathsf{Unknown} \sqsubseteq_{\text{info}} \{\mathsf{No}, \mathsf{Yes}\}$):
- **Unified Ring-0 DAG Node & Principal Authority Order:**
  - `PrincipalRank ::= AgentUntrusted < HostSession < TrustedVerifier < Operator`
  - `NodeKind ::= AuthoredJudgment { kind_tag: u32, modality: AuthoredModality } | MechanicalReceipt { gate_id: u64, input_digest: Digest32 }` where `AuthoredModality ::= Reported | Witnessed | HumanAttested` *(zero dual Mechanical Judgment vs Receipt split!)*.
  - **Clean-Clone `effective_principal` & Historical Key-Epoch Continuity:** Because `HostSession` carries no portable cryptographic key, `effective_principal(Witnessed, CleanCloneVerify) = AgentUntrusted` (`Reported`); `HumanAttested` (and signed curation events) carrying a detached signature valid under `historical_operator_keys \ revoked_operator_keys` evaluate as `Operator` (preserving `Operator` rank across routine honest key rotations while immediately invalidating explicitly `revoked_operator_keys`, and requiring active `operator_keys` on newly added records/events in `verify_range`), and an authenticated `MechanicalReceipt` evaluates as `TrustedVerifier`.
  - **Principal-Ordered Curation (`admit_curation_event`):** Any `Supersede`, `Retire`, `Repin`, or `DemoteToAdvisory` delta `e` targeting `J` is admitted **iff** `e.effective_principal >= J.effective_principal`.
  - **`RecordLifecycle` Semilattice & Softened `Superseded` Standing:**
    - `RecordLifecycle ::= Draft | Active | Superseded { by_ids: &[u64] } | Retired` (`Draft < Active < Superseded(S1 ∪ S2) < Retired`).
    - `lifecycle_tri(Active) = Tri::Yes`, **`lifecycle_tri(Draft | Superseded{..}) = Tri::Unknown`** (*Stale — review/re-pin needed, never permanent `No`!*), **`lifecycle_tri(Retired) = Tri::No`**.
- **Monotone Kleene Fixed-Point Iteration (`eval_judgment_dag`):**
  - Computes intrinsic local verdict $\ell(u) = \mathsf{lifecycle\_tri}(u) \wedge_K v_0(u) \wedge_K \mathsf{eval\_pins}(u)$.
  - Initializes $x^{(0)}[u] = \mathsf{Tri::Unknown}$ for all $u \in 0..N$ and iterates up to $N$ synchronous rounds:
    $$x^{(t+1)}[u] = \ell(u) \wedge_K \bigwedge_{(u, w) \in E} x^{(t)}[w] \quad (\text{empty } \textstyle\bigwedge_\emptyset = \mathsf{Tri::Yes})$$
    stopping early when $x^{(t+1)} = x^{(t)}$.
  - **Hereditary `is_verified_standing` Fixed Point:** Initializes `ver[u] = false` and iterates up to $N$ rounds:
    $$\text{ver}^{(t+1)}[u] = (x^*[u] == \mathsf{Tri::Yes}) \;\wedge\; \mathsf{own\_authenticated\_verified}(u) \;\wedge\; \forall (u, w) \in E.\ \text{ver}^{(t)}[w]$$
    so citing *any* `Reported` or `Witnessed` premise keeps `is_verified_standing == false` (*advisory*).
- **Total `RunStatus` Join-Semilattice & Unconditional Abandon:**
  - `RunStatus ::= Open < Active < Closed < Abandoned { reasons: &[u64] } < Sealed { seals: &[u64] }`; non-empty `subjects`; `admit_abandon` holds unconditionally for all unsealed states.
- **Substantive Calibrated Lean 4 Theorems (`Judgment.lean`, 3 theorems):**
  6. `kleene_fixpoint_unique_and_order_independent`
  7. `hereditary_verified_standing_and_principal_curation_guard`
  8. `semilattice_join_laws_and_unconditional_abandon`

### 1.4 Calculus 4 — `admission` (Axioms W3, W5: Multi-PR Ancestry, Built-In Plane-B/Plane-A Guards & Single Mounted Closure $M$)
Implements the complete multi-PR zero-trust `verify_range` decision core:
- **Core types (Zero Harness Nouns, Zero 3-Way Scope Split!):**
  - `Boundary ::= Mutate | Seal | Egress`, `Mode ::= Enforce | Audit`, `Stratum ::= RemediationAndRead | BoundaryEffect(Boundary)`
  - `RangeFacts { is_ancestor: bool, plane_b_changed: bool, plane_b_operator_sig_valid: bool, allow_policy_change_flag: bool, head_has_operator_keys: bool, plane_a_monotone: bool, plane_a_compact_operator_sig_valid: bool, head_content_tree_sha: Digest32 }`
  - `GateObligation { gate_id: u64, boundary: Boundary, mode: Mode, accept: ModalitySet, mounted_tree_changed: bool, expected_input_digest: Digest32, allow_uncontrolled: bool }`
    *(where `expected_input_digest = sha256("tally.input.v1\0" || tree(head) ↾ M_g || toolchain_closure_digest || canonical_gate_toml)` and `mounted_tree_changed = (tree(head) ↾ M_g != tree(base) ↾ M_g)`!)*
  - `ReceiptEvidence { gate_id: u64, input_digest: Digest32, hermetic: bool, auth: ReceiptAuth, exec: ExecVerdict, controls: ControlSummary }`
  - `BreakGlassWaiver { gate_id: u64, head_content_tree_sha: Digest32, operator_sig_valid: bool }`
- **Complete `verify_range` Contract:**
  1. **Ancestry Precondition:** Refuses immediately (`Deny::NonAncestorBase`) if `!facts.is_ancestor`.
  2. **Built-In Non-Removable Plane-B Protection:** If `facts.plane_b_changed`, requires `facts.head_has_operator_keys && (facts.plane_b_operator_sig_valid || facts.allow_policy_change_flag)` (`Deny::UnauthorizedPlaneBPolicyChange`).
  3. **Built-In Plane-A Monotonicity:** Requires `facts.plane_a_monotone || facts.plane_a_compact_operator_sig_valid` (`Deny::NonMonotonePlaneAHistory`).
  4. **Single-Closure $M$ Obligation Check:** For every `Mode::Enforce` obligation $g \in \mathsf{policy}(\text{base})$ with `g.mounted_tree_changed`:
     - Refuses if `g.accept.is_empty()` ($\bot$).
     - Admits iff either:
       - `"mechanical" ∈ g.accept` and some `r` has `r.gate_id == g.gate_id`, `r.input_digest == g.expected_input_digest`, `r.hermetic == true`, `matches!(r.auth, LiveHermeticExec | SignedByTrustedVerifier{..})`, and `eval_gate_outcome(r.exec, r.controls) == Tri::Yes`; **OR**
       - `"human_attested" ∈ g.accept` and an `Operator(base)`-authenticated attestation matches `(g.gate_id, g.expected_input_digest)`; **OR**
       - An `Operator(base)`-authenticated `BreakGlassWaiver` matches `(g.gate_id, facts.head_content_tree_sha)` (returning `AllowWithBreakGlass`).
- **Substantive Calibrated Lean 4 Theorems (`Admission.lean`, 3 theorems):**
  9. `verify_soundness_and_ancestry_plane_guards`
  10. `unauthenticated_adversary_cannot_weaken_policy_or_forge_verify`
  11. `stratified_remediation_no_deadlock`

### 1.5 Calculus 5 — `packet_provenance` (Axioms W2, W6, W7: Per-Run `AckStale` Projector, Allowlist `box_plan` & Non-Circular `seal`/`why`)
- **Per-Run Liveness Projector (`project_packet`):**
  - Evaluates item curation for active `target_run_id`: an active stale or negative item enters `Optional` Tier 5 if `demoted_globally` **or** `acked_runs.contains(target_run_id)`; otherwise it remains in `Required` Tiers 3–4! Thus `AckStale(run_1, J)` restores packet liveness for `run_1` while keeping `J` visible in `Required` Tiers 3–4 for every future cold session `run_2 != run_1` until `J` is genuinely re-pinned, superseded, or retired!
- **Allowlist `box_plan` & Hardened `$TALLY_OUTBOX` Promoter:**
  - `box_plan` verifies root is `RootMode::EmptyTmpfsAllowlist`, rejects any mount outside `{CandidateWorktree, ReadOnlyToolchainClosure, ReadOnlyTallyDir, ReadOnlyGitPointerAndCommonDir, WritableOutbox, EphemeralTmpAndMinimalDev}`, and requires `MountMode::ReadOnly` on `.git` (including linked-worktree `.git` pointer file!), `commondir`, and `.tally/`.
  - `promote_outbox_entry` requires `entry.is_regular_nofollow && entry.nlink == 1 && entry.byte_len <= 16384 && drained_count <= max_outbox_files`, stamping output unconditionally as `(PrincipalRank::AgentUntrusted, AuthoredModality::Reported)`.
- **Non-Circular `admit_seal` & Trailer-Driven `resolve_why`:**
  - `content_tree_sha` hashes `tree(head) \ {.tally/runs/**, .tally/events/**}`, remaining invariant when `RunEvent::Seal` or `BreakGlassWaiver` is written.
  - `resolve_why` resolves `Current | MovedByContent | MovedByHop | Unrecorded` purely from rebase-native `Tally-*` commit trailers and `.tally/blobs/` hunk manifests (zero custom Git notes refs!).
- **Substantive Calibrated Lean 4 Theorems (`PacketProvenance.lean`, 3 theorems):**
  12. `packet_budget_dominance_and_per_run_liveness`
  13. `allowlist_box_plan_ro_git_pointer_and_outbox_non_escalation`
  14. `admit_seal_cas_and_non_circular_content_tree_provenance`

---

## 2. Ring 1: `crates/tally-records` (Content-Addressed Two-Plane Ledger, Detached Signatures & Persisted Wire Schemas)

`crates/tally-records` is locked to `effects = []`, `allowed_deps = ["tally_kernel"]`, pure offline detached Ed25519 / OpenSSH `SSHSIG` verification (`ed25519-dalek`, zero OpenSSL, zero `"net"`), and zero domain/harness nouns.

### 2.1 Content-Addressed Two-Plane Git Layout (Zero custom Git notes refs, Zero Slug Collisions, Zero Plaintext Keys)

```text
.tally/
  # --- PLANE B: Operator(base)-Protected Policy & Trust Roots (verify loads from <base>!) ---
  config.toml                                   # Repo settings, [repos] local mounts, max_blob_bytes, default budget
  schema.toml                                   # Open user-defined [[kinds]] & [[link_types]]
  trust.toml                                    # Public keys ONLY (operator_keys, historical_operator_keys, revoked_operator_keys, verifier_keys; ZERO private keys!)
  gates/<slug>.toml                             # Unified Obligations (ONE mount_globs M, toolchain_closure_digest, self-contained controls)

  # --- PLANE A: Grow-Only Content-Addressed Set-Union Semilattice (planeA(base) <= planeA(head)!) ---
  blobs/sha256/<ab>/<sha256>.blob               # Portable CAS: cited BlobPin payloads (<= max_blob_bytes) & -U0 seal hunk tables
  records/<kind>/<slug>-<sha12>.md              # Immutable Active Judgments (+ optional detached <slug>-<sha12>.md.sig)
  events/<YYYY-MM>/<ts>-<op>-<sha12>.json       # <=16KiB LedgerEvent: SnapshotMeta, ConfirmedNotModified, Retire, Repin, BreakGlassWaiver (+ .sig)
  runs/<YYYY-MM>/<run_id>/
    0000-open-<sha12>.json                      # <=16KiB RunEvent::Open (subjects: NonEmptySet<SubjectKey>)
    0001-attach-<sha12>.json                    # <=16KiB RunEvent::AttachSession (session_id)
    0002-ack-<sha12>.json                       # <=16KiB RunEvent::AckStale (scoped strictly to (run_id, record_id)!)
    0003-receipt-<gate>-<sha12>.json            # <=16KiB RunEvent::Receipt (input_digest, hermetic, controls; + optional detached .sig)
    0004-seal-<sha12>.json                      # <=16KiB RunEvent::Seal (parent_oid, content_tree_sha, hunks_blob_sha256 — ZERO self-hash!)
    0005-abandon-<sha12>.json                   # <=16KiB RunEvent::Abandon (reason) or RunEvent::Close

.git/tally/                                     # Derived local state (cleaned by local-only `tally gc`; never committed!)
  indexes/index-<head_tally_tree_sha>.sqlite    # Immutable RO FTS5/trigram snapshot looked up by HEAD:.tally tree OID (NO CURRENT!)
  drafts/<slug>.md                              # Mutable local Draft scratch before promotion to immutable Plane-A Active record
  outbox/<run_id>/<seq>-<sha12>.json            # $TALLY_OUTBOX staging drained with O_NOFOLLOW + S_ISREG -> Reported-only
  worktrees/<run_id>/                           # Reversible candidate worktrees W_cand (RO .git pointer!)
  scratch/                                      # Ephemeral hermetic negative-control & gate workspaces

$XDG_STATE_HOME/tally/                          # Non-Git local state (zero git status pollution; ZERO private keys!)
  spool/sha256/<ab>/<sha256>.log                # Non-cited ephemeral >16KiB verifier stdout/stderr spill logs ONLY
  telemetry/<repo_id>/<YYYY-MM>.jsonl           # O_APPEND <=4096B HookEventRow 4-state sensor stream
  traces/<repo_id>/<session_id>.jsonl           # Session-local interval DirectRead / DelegatedRead / current_cut trace
```

### 2.2 Detached Domain-Tagged Cryptographic Signatures (Zero Embedded-JSON Canonicalization Bugs!)

Every cryptographic signature in `tally` is a **detached Ed25519 / OpenSSH `SSHSIG` signature** (stored in a sibling `.sig` sidecar or commit/PR detached envelope) computed directly over **raw canonical bytes prefixed by a NUL-terminated domain tag** — **never embedded inside the signed JSON or Markdown file itself**:
- Plane-B Policy Diff: `"tally.plane-b.v1\0" || base_plane_b_tree_oid || head_plane_b_tree_oid`
- Plane-A Compaction Diff: `"tally.plane-a-compact.v1\0" || base_plane_a_tree_oid || head_plane_a_tree_oid`
- `HumanAttested` Record / Curation Event: `"tally.attest.v1\0" || raw_file_bytes`
- `TrustedVerifier` Receipt: `"tally.receipt.v1\0" || gate_id_utf8 || "\0" || input_digest_32 || outcome_byte`
- Single-Tree `BreakGlassWaiver`: `"tally.waiver.v1\0" || gate_id_utf8 || "\0" || head_content_tree_sha_32 || raw_waiver_json_bytes`

### 2.3 `#[tauten::persisted]` Streaming JSONL (`Stream<Rec<s>>`) & `collet.loc.v1`

1. **Zero outer array envelopes:** Every `--jsonl` verb emits one self-contained `#[tauten::persisted]` JSON object per `\n`-terminated line, locked in `tauten-persisted.lock` (`TAU-P001`, `TAU-P002`), with `RunEvent`, `LedgerEvent`, and `OutboxEntry` enforcing `#[tauten::refined(byte_len <= 16384, serde)]`.
2. **Explicit standing & audit fields:** Wire rows distinguish `standing: "verified" | "advisory" | "stale" | "refuted"` (reflecting hereditary `is_verified_standing` and local-only `Witnessed`), `hermetic: bool`, `auth_kind`, `uncontrolled: bool`, and `break_glass_waiver: Option<WaiverRef>`.
3. **Native `collet.loc.v1` (`--locs`):** `stale`, `find`, `impact`, and `why` emit `ColletLocV1` for zero-retype `seam --locate=nul | __collet_edit_loc` handoffs ($k = 2$).
