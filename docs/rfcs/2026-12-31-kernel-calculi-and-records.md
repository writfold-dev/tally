# RFC 2: Ring 0 Pure Kernel Calculi (`tally-kernel`) & Ring 1 Universal Schema/Records (`tally-records`)

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M1`, `M2`, `M3`, `W1–W8`
- **Budgets:** Ring 0 `crates/tally-kernel` $\approx 3{,}950$ prod Rust SLOC (`5` modules); Ring 1 `crates/tally-records` $\approx 3{,}200$ prod Rust SLOC; full Lean 4 proof + `Tauten.Calibrate` gate **`< 2 minutes`**.

---

## 1. Ring 0: `crates/tally-kernel` (Five Pure Calculi, `~3,950` SLOC)

`crates/tally-kernel` is `#![no_std]`, `#![forbid(unsafe_code)]`, has **zero Cargo dependencies** (`external_deps = []`), zero ambient effects (`effects = []`), zero floats, zero slice indexing, zero panics, zero domain nouns, and zero `#[expect]`/`#[allow]` attributes.

Every decision in `tally` lives in one of **five** Charon/Aeneas-clean modules (`split = "module"`):

### 1.1 Calculus 1 — `tri_account` (`~400` SLOC, Axiom W3)
Implements Accounted-Universe Kleene-3 logic, negative-control sensitivity accounting, and 4-state boundary sensor soak promotion:
- **Core types:**
  - `Tri ::= No | Unknown | Yes` (`and_k`: `No` absorbs; `Unknown` absorbs `Yes`; `Yes ∧_K Yes = Yes`).
  - `Account { judged: u32, declared_out: u32, remainder: u32 }`
  - `ControlSummary { required: u32, refused: u32, passed_vacuously: u32, errored: u32 }`
  - `SensorSummary { unmatched: u64, matched_allow: u64, matched_deny: u64, eval_errors: u64, distinct_days: u32 }`
  - `SoakPolicy { min_matched: u64, min_days: u32 }`
- **Universal folding (`fold_universe`):**
  - Returns `Tri::No` immediately if any judged item is `Tri::No` or `controls.passed_vacuously > 0`.
  - Returns `Tri::Unknown` if `remainder > 0`, `judged == 0`, `controls.errored > 0`, or `controls.refused < controls.required`.
  - Returns `Tri::Yes` **iff** `remainder == 0 && judged > 0 && all_yes && controls.passed_vacuously == 0 && controls.errored == 0 && controls.refused == controls.required`.
- **Admission & Soak predicates:**
  - `admits(t: Tri) -> bool := matches!(t, Tri::Yes)`
  - `can_promote_soak(s: SensorSummary, p: SoakPolicy) -> bool`:
    `p.min_matched > 0 && s.eval_errors == 0 && s.distinct_days >= p.min_days && s.matched_allow.saturating_add(s.matched_deny) >= p.min_matched`
- **Calibrated Lean 4 theorems:**
  - `no_absorbs`
  - `yes_iff_complete_and_controls_refused`
  - `unknown_never_admits`
  - `unmatched_never_satisfies_soak`

### 1.2 Calculus 2 — `witness` (`~750` SLOC, Axiom W1)
Evaluates the Closed Pin Algebra $\Pi$ against normalized structural and temporal facts supplied by Ring 2:
- **Closed Pin Algebra (`Pin`):**
  - `SlicePin { repo_tag: u32, path_tag: u64, span_start: u32, span_end: u32, h_blob: Digest32, h_span: Digest32 }`
  - `TreePin { repo_tag: u32, globs_hash: Digest32, h_tree: Digest32 }`
  - `RecordPin { id_tag: u64, h_blob: Digest32 }`
  - `BlobPin { uri_tag: u64, h_sha256: Digest32, t_obs_ms: u64, ttl_ms: u64 }`
  - `ProductPin(PinIdx, PinIdx)` *(arena-indexed DAG node in `no_std` slices, avoiding heap `Box`)*
- **2D `(Structural × Temporal) -> FreshnessVerdict -> Tri` Homomorphism:**
  - `Structural ::= Exact | Relocated { new_path_tag: u64, new_start: u32, new_end: u32 } | Modified | Missing | PromisorMissing | Cycle`
    - `Relocated` holds **iff** `h_blob` changed (or path moved) **and** `span_match_count == 1`; `span_match_count > 1` yields `Modified` (never guesses among duplicate spans); missing objects in `GIT_NO_LAZY_FETCH=1` ODBs yield `PromisorMissing`.
  - `Temporal ::= Timeless | WithinTtl { age_ms: u64, ttl_ms: u64 } | ConfirmedNotModified { confirmed_at_ms: u64, sha_eq: bool, within_ttl: bool } | Expired { age_ms: u64, ttl_ms: u64 } | ClockSkew`
  - `verdict_to_tri(Structural, Temporal) -> Tri`:
    - `(Exact, Timeless | WithinTtl{..} | ConfirmedNotModified{sha_eq: true, within_ttl: true}) => Tri::Yes`
    - `(Modified | Missing, _) | (_, ConfirmedNotModified{sha_eq: false, ..}) => Tri::No`
    - All other pairs (`Relocated`, `PromisorMissing`, `Cycle`, `Expired`, `ClockSkew`, expired confirmation) `=> Tri::Unknown`
  - `eval_pin(ProductPin(a, b)) = and_k(eval_pin(a), eval_pin(b))`
- **Calibrated Lean 4 theorems:**
  - `changed_or_coupled_drift_withdraws_yes`
  - `confirmed_not_modified_renews_iff_sha_eq`
  - `product_pin_homomorphism`
  - `unique_span_relocates_deterministically`

### 1.3 Calculus 3 — `judgment` (`~950` SLOC, Axioms W1, W2, W4, W8)
Evaluates universal open-schema `Judgment` DAGs, discrete modality invariants, subject-keyed run lifecycles, and two-level receipt reuse:
- **Universal `Judgment` (zero domain nouns):**
  - `Modality ::= Reported | Witnessed | Mechanical | HumanAttested` (4 discrete authority channels; never linearly ordered for auto-promotion!).
  - `Polarity ::= Affirmative | Negative`
  - `Lifecycle ::= Draft | Active | Superseded { by_id_tag: u64 } | Retired`
  - `JudgmentNode { id_tag: u64, kind_tag: u32, polarity: Polarity, subjects: &[SubjectTag], modality: Modality, lifecycle: Lifecycle, pins: &[PinIdx], deps: &[u64], def_digest: Digest32, account: Account, v0: Tri }`
- **Cycle-safe transitive citation-DAG evaluation:**
  - 3-color iterative topological fold (`Unvisited | Visiting | Done(Tri)`): encountering a `Visiting` ancestor yields `Structural::Cycle` (`Tri::Unknown`), propagating `No` / `Unknown` downstream via `and_k`.
- **Subject-keyed `Run` semilattice & two-level reuse:**
  - Every `Run` requires `subjects.len() >= 1` (`run_never_keyless`).
  - Stored lifecycle join: `Open < Active < {Abandoned(reason), Closed, Sealed(commits)}`, where `Sealed` is sticky once committed, and unsealed terminal events (`Close`, `Abandon`) join commutatively by total key `(timestamp_ms, event_hash)`. Idle `Open | Active` runs project as `Dormant` when `now_ms - last_event_ms >= idle_threshold_ms`.
  - `admit_abandon(state)`: returns `true` for every `Open` or `Active` unsealed run regardless of unmet obligations, failed receipts, or dirty taints (`abandon_unconditional`).
  - Eligible mechanical receipt match: `(r.gate_id == o.id) && (r.def_digest == o.def_digest) && (r.pin_sha == current_scope_pin_sha) && (fold_universe(r.account, r.controls) == Tri::Yes)`.
- **Calibrated Lean 4 theorems:**
  - `transitive_rot_propagates`
  - `modality_immutable`
  - `settled_invariant_under_agent_ops`
  - `abandon_unconditional`
  - `run_never_keyless`
  - `event_fold_commutative_and_idempotent`

### 1.4 Calculus 4 — `admission` (`~900` SLOC, Axioms W2, W3, W5)
Evaluates unified boundary admission (`Admit`), trace-backed witness intersection, live-window `Cut(k)`, dirty-tree tainting, and 4-state sensor events:
- **Core types:**
  - `Boundary ::= Mutate | Seal | Egress`
  - `ModalitySet(u8)` (4-bit subset of `Modality`; `ModalitySet::EMPTY` = unconditional prohibition $\bot$).
  - `Mode ::= Enforce | Audit`
  - `Stratum ::= RemediationAndRead | BoundaryEffect(Boundary)`
  - `Obligation { id_tag: u64, boundary: Boundary, scope_matches: bool, accept: ModalitySet, def_digest: Digest32, mode: Mode }`
  - `SensorEvent ::= Unmatched | MatchedAllow | MatchedDeny { enforced: bool } | EvalError`
- **Laws:**
  - **Stratified no-deadlock:** `Stratum::RemediationAndRead` (`find`, `stale`, `impact`, `packet`, `witness`, `gate run`, `run abandon`, `why`, `doctor`) always returns `Allow`.
  - **Trace-backed witness intersection:** `is_witnessed(pin_digest, parent_trace, merged_subagent_traces)` holds **iff** `pin_digest` occurs in `parent_trace` or in any `SubagentStop`-merged child trace (`cited_was_witnessed_in_trace`).
  - **Compaction `Cut(k)`:** Advances `live_window_floor_turn = max(floor, k)` over ephemeral trace entries while leaving all durable `Judgment` and `Receipt` standings untouched (`cut_never_turns_durable`).
  - **Boundary admission (`admit_effect`):** For `BoundaryEffect(b)`, evaluates every obligation:
    - `!o.scope_matches || o.boundary != b` $\implies$ `SensorEvent::Unmatched`.
    - Matching obligation with `o.accept.is_empty()` or missing/stale/unaccepted-modality evidence or active `UnconditionedWrite` taint (at `Seal`/`Egress`) $\implies$ `SensorEvent::MatchedDeny { enforced: o.mode == Mode::Enforce }`.
    - Evaluation fault $\implies$ `SensorEvent::EvalError` (blocks when `o.mode == Mode::Enforce`, fail-closed).
    - Matching and satisfied $\implies$ `SensorEvent::MatchedAllow`.
    - Overall admission is `Allow` **iff** zero `Enforce` obligations produce `MatchedDeny { enforced: true }` or `EvalError`.
- **Calibrated Lean 4 theorems:**
  - `admit_effect_iff`
  - `more_obligations_never_admit_more`
  - `cited_was_witnessed_in_trace`
  - `cut_never_turns_durable`
  - `stratified_no_deadlock`

### 1.5 Calculus 5 — `packet_provenance` (`~950` SLOC, Axioms W5, W6, W7)
Implements budget-monotone context projection ($\pi_W$), rebase-surviving `why path:line` resolution, and `box`/`seal` membrane admission:
- **Priority projector (`project_packet`):**
  - Strict lexicographic tier order:
    1. `Tier::RequiredGoalAndSubjects`
    2. `Tier::RequiredTaintsAndOwedObligations`
    3. `Tier::RequiredStalePremisesInScope`
    4. `Tier::RequiredNegativeJudgmentsInScope`
    5. `Tier::OptionalBackgroundContext`
  - Checked byte packing: `used_bytes <= budget_bytes`, tracking `omitted_required: u32` and `complete = (omitted_required == 0)`. No `OptionalBackgroundContext` item is ever admitted ahead of any `Required*` tier.
- **Rebase-surviving provenance (`resolve_why`):**
  - `ProvenanceResolution ::= Current(HunkMatch) | MovedByContent(HunkMatch) | MovedByHop(HunkMatch) | Unrecorded`
  - Checks exact `(commit, path, line ∈ [start..=end])`, then unique `(path, content_sha256)` (`MovedByContent`), then `stands_for` hop lineage (`MovedByHop`), else `Unrecorded`.
- **Membrane admission (`box_plan`, `admit_seal`):**
  - `box_plan`: verifies `.git`, common gitdir, and `.tally/` mounts are strictly `MountMode::ReadOnly` and host credential paths are excluded.
  - `admit_seal`: verifies `shown_parent == now_parent` (CAS preimage), `policy_digest == expected_policy_digest`, `active_taints == 0`, and `admit_effect(Boundary::Seal) == Allow`.
- **Calibrated Lean 4 theorems:**
  - `packet_respects_budget`
  - `required_strictly_dominates_optional`
  - `admit_seal_sound`
  - `box_plan_never_grants_writable_git_or_tally`
  - `why_unsealed_returns_unrecorded`

---

## 2. Ring 1: `crates/tally-records` (`~3,200` SLOC, Open Schema & Persisted Wire Contracts)

`crates/tally-records` is locked to `effects = []`, `allowed_deps = ["tally_kernel"]`, and zero domain nouns.

### 2.1 Open-Schema On-Disk Git Semilattice (`.tally/`) & Non-Git XDG State

```text
.tally/
  config.toml                                   # Repo settings, mounted offline repos, default budget
  schema.toml                                   # Open user-defined [[kinds]] & [[link_types]]
  records/<kind>/<slug>.md                      # Universal Judgments (frontmatter + body + ⟦cite …⟧)
  gates/<slug>.toml                             # Unified Obligations ({mutate, seal, egress}, accept, controls, soak)
  snapshots/<sha256>.meta.json                  # Offline BlobPin metadata + ConfirmedNotModified renewals
  runs/<YYYY-MM>/<run_id>/
    0000-open-<hash8>.json                      # RunEvent::Open (subjects: NonEmptySet<SubjectKey>)
    0001-attach-<hash8>.json                    # RunEvent::AttachSession (session_id, harness)
    0002-taint-<hash8>.json                     # RunEvent::Taint / ClearTaint (UnconditionedWrite)
    0003-receipt-<gate>-<hash8>.json            # RunEvent::Receipt (argv_sha, pin_sha, spool_sha256s)
    0004-seal-<commit12>.json                   # RunEvent::Seal (-U0 hunks, stands_for, cited records)
    0005-abandon-<hash8>.json                   # RunEvent::Abandon (reason) or RunEvent::Close

$XDG_STATE_HOME/tally/                          # Non-Git local state (zero git status pollution!)
  spool/sha256/<ab>/<sha256>.log                # Spilled >16 KiB raw stdout/stderr & snapshot payloads
  telemetry/<repo_id>/<YYYY-MM>.jsonl           # O_APPEND <=4096B HookEventRow 4-state sensor stream
  traces/<repo_id>/<session_id>.jsonl           # Ephemeral session & SubagentStop witness trace + Cut(k)
```

### 2.2 Open `.tally/schema.toml` Contract (Zero Domain Nouns in Rust)

```toml
schema = "tally.schema.v1"

[[kinds]]
slug = "architecture"
require_pins_when_active = true
allowed_modalities = ["reported", "witnessed", "mechanical", "human_attested"]

[[kinds]]
slug = "invariant"
require_pins_when_active = true
allowed_modalities = ["reported", "witnessed", "mechanical", "human_attested"]

[[link_types]]
rel = "refines"
from_kinds = ["*"]
to_kinds = ["*"]
acyclic = true
```

- Every project defines its own `[[kinds]]` and `[[link_types]]` as data in `.tally/schema.toml`.
- Ring 1 parses `.tally/records/<kind>/<slug>.md` (validating `<kind>` against `schema.toml`, extracting inline `⟦cite record/<kind>/<slug>⟧` tokens and typed `links`, validating UTF-8 `SlicePin` spans, and deterministically hashing `kind` $\to$ `kind_tag: u32`).
- Every `RunEvent` file carries `#[tauten::persisted]` and **`#[tauten::refined(byte_len <= 16384, serde)]`**, rejecting bloated event payloads at the type boundary.

### 2.3 `#[tauten::persisted]` Streaming JSONL (`Stream<Rec<s>>`) & `collet.loc.v1`

1. **Zero outer array envelopes:** Every `--jsonl` verb emits one self-contained `#[tauten::persisted]` JSON object per `\n`-terminated line (`JudgmentRow`, `DriftRow`, `ImpactRow`, `RunStateRow`, `WitnessVerdictRow`, `GateStandingRow`, `HookEventRow`, `SnapshotMetaRow`, `ProvenanceRow`, `PacketRecord`, `VerifyVerdictRow`, `GcActionRow`, `DoctorCheckRow`), locked in `tauten-persisted.lock` (`TAU-P001`, `TAU-P002`).
2. **Native `collet.loc.v1` (`--locs`):** `tally stale --locs`, `tally find --locs`, `tally impact --locs`, and `tally why --locs` emit `ColletLocV1` (`path`, `line`, `col`, `label`, `severity`) for zero-retype `seam --locate=nul | __collet_edit_loc` handoffs ($k = 2$).
