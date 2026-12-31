# RFC: Ring 0 Kernel Calculi (`tally-kernel`) & Ring 1 Closed 4-Sort Records (`tally-records`)

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [2026-12-31-model-and-completeness-basis.md](2026-12-31-model-and-completeness-basis.md)
- **Axioms Enforced:** `M1`, `M2`, `M3`, `W1`, `W2`, `W3`, `W4`, `W5`, `W6`, `W7`
- **Target Budgets:** Ring 0 $\approx 3{,}500$ prod Rust SLOC; Lean 4 build + axiom audit + `Tauten.Calibrate` $< 2\text{ min}$.

---

## 1. Ring 0: `tally-kernel` (Five Pure Calculi)

`crates/tally-kernel` is `#![no_std]`, `#![forbid(unsafe_code)]`, has **zero Cargo dependencies** (`external_deps = []`), zero ambient effects (`effects = []`), zero floats, zero indexing, zero panics, and zero `#[expect]`/`#[allow]` suppressions.

Every decision in `tally` lives in one of **exactly five modules**:

### Calculus 1 — `witness` (Axiom W1: Anti-Rot Determinism)
Evaluates content-addressed witness pins against normalized world facts supplied by Ring 2:
- **Pin variants:**
  - `CodePin { commit_tag: u64, path_tag: u64, line_start: u32, line_end: u32, blob_sha: Digest32, span_sha: Digest32 }`
  - `TreePin { commit_tag: u64, scope_hash: Digest32, tree_scope_sha: Digest32 }`
  - `RecordPin { id_tag: u64, blob_sha: Digest32 }`
  - `BlobPin { uri_tag: u64, sha256: Digest32 }`
- **Evaluation output:**
  `WitnessStatus ::= Fresh | Moved { new_path_tag: u64, new_line_start: u32, new_line_end: u32 } | Changed | Gone | Unknown(UnknownReason)`
- **Exact relocation rule:** `Moved` is emitted **if and only if** `blob_sha` changed (or path renamed) **and** `span_match_count == 1` (unique exact byte-digest match in the target tree). If `span_match_count == 0`, emit `Changed` (or `Gone` if path absent); if `span_match_count > 1`, emit `Changed` (never guess among duplicate spans).
- **Lean theorems (calibrated):**
  - `witness_changed_bytes_never_fresh`: any mismatch of `blob_sha`/`tree_scope_sha` with non-unique span forces `status != Fresh`.
  - `witness_unique_span_relocates`: unique span relocation is deterministic and order-independent.
  - `witness_empty_set_never_grounded`: empty pin slice rejects `Accepted` / `Verified` / `Attested` standing.

### Calculus 2 — `account` & `tri` (Axiom W3: Law U & Negative Controls)
Implements Accounted Kleene-3 logic and vacuous-verifier rejection:
- **Types:**
  - `Tri ::= No | Unknown | Yes` with commutative, associative Kleene conjunction `and_k` (`No` absorbs; `Unknown` absorbs `Yes`; `Yes ∧ Yes = Yes`).
  - `Account { judged: u32, declared_out: u32, remainder: u32 }`
  - `ControlSummary { required: u32, refused: u32, passed_vacuously: u32, errored: u32 }`
- **Universal folding (`fold_universe`):**
  - Returns `No` immediately if any judged item is `No` or `controls.passed_vacuously > 0`.
  - Returns `Unknown` if `remainder > 0`, `judged == 0`, `controls.errored > 0`, or `controls.refused < controls.required`.
  - Returns `Yes` **iff** `remainder == 0 && judged > 0 && all_yes && controls.passed_vacuously == 0 && controls.errored == 0 && controls.refused == controls.required`.
- **Admission predicate:** `admits(t) := matches!(t, Tri::Yes)` (`admits(Unknown) == false`).
- **Lean theorems (calibrated):**
  - `no_absorbs_regardless_of_remainder`
  - `yes_requires_zero_remainder_and_nonempty_judged`
  - `vacuous_control_always_refuses`
  - `unknown_never_admits`

### Calculus 3 — `evidence` (Axioms W1, W2, W4: Stratification, Anti-Laundering & Receipt Reuse)
Governs epistemic grades, run event folding, deciding receipt selection, and cross-worktree receipt reuse:
- **Grade lattice:** `Grade ::= Reported | Attested | Verified` with total order `Reported < Attested < Verified`.
- **Anti-laundering law (`settle_fold`):** Applying any list of `Reported` findings or agent `Checkpoint` events cannot alter the settled grade set of any claim or gate standing (`settled_invariant_under_agent_ops`).
- **Deciding receipt selection & cross-worktree reuse:**
  - A receipt `r` is eligible for gate `g` at world tree `T` **iff**:
    1. `r.gate_id == g.id`
    2. `r.def_digest == g.def_digest` (gate definition + declared `inputs` unchanged)
    3. `r.tree_scope_sha == T_scope_sha` (`TreePin` bytes over `g.scope` match bit-for-bit, enabling **cross-worktree & post-merge reuse** even when unrelated files changed!)
    4. `r.controls_refused == g.required_controls && r.controls_passed_vacuously == 0`
    5. `r.outcome` is evaluated via `account::fold_universe`.
  - When multiple eligible receipts exist across merged worktrees, selection is a **commutative, idempotent join** (total order by `(grade, timestamp_ms, receipt_sha)` so `fold(E1 ∪ E2) == fold(E2 ∪ E1)`).
- **Lean theorems (calibrated):**
  - `agent_reported_ops_preserve_settled` (W2)
  - `gate_def_drift_invalidates_receipt` (W1/W2 `pin_moved_denies`)
  - `receipt_reuse_sound_on_matching_scope_digest` (W1/T15)
  - `event_fold_commutative_and_idempotent` (W4)

### Calculus 4 — `packet` (Axiom W6: Budget-Monotone Context Projection $\pi_W$)
Selects handover items under a strict byte ceiling `budget_bytes: u32`:
- **Priority tiers (strict lexicographic dominance):**
  1. `Tier::RequiredGoal` (active run goal & scope)
  2. `Tier::RequiredObligation` (owed/failed/stale gates)
  3. `Tier::RequiredStalePremise` (stale `Accepted` decisions covering active paths)
  4. `Tier::RequiredNegativeFinding` (`Negative` findings covering active paths, preventing dead-end retries)
  5. `Tier::OptionalContext` (fresh decisions, positive invariants, recent checkpoints)
- **Projection law (`project_packet`):**
  - Deterministic greedy pack in canonical `(tier, id_order)` order with checked byte accounting (`used_bytes <= budget_bytes`).
  - Tracks `omitted_required: u32` and `complete: bool` (`complete == (omitted_required == 0)`).
  - Never includes an `OptionalContext` item if doing so would omit any `Required*` item (required items are packed strictly before optional items).
- **Lean theorems (calibrated):**
  - `packet_never_exceeds_budget`
  - `required_tiers_strictly_dominate_optional`
  - `incomplete_flag_iff_omitted_required_nonzero`
  - `packet_projection_monotone_in_budget`

### Calculus 5 — `provenance` & `authority` (Axioms W5, W7: Hunk Attribution & Membrane Admission)
- **`provenance`:** Resolves `why path:line` over commit hunk records and rebase/cherry-pick hop chains:
  `ProvenanceResolution ::= Current(HunkMatch) | MovedByContent(HunkMatch) | MovedByHop(HunkMatch) | Unrecorded`
  - Deterministic exact match first (`commit + path + line in [start..=end]`), then unique `content_sha256` match (`MovedByContent`), then explicit `stands_for` hop match (`MovedByHop`), else `Unrecorded` (never heuristic guessing).
- **`authority`:** Pure admission checks for `tally box` (verifying `.git` and `.tally` mount specs are strictly `ReadOnly` and default netns is `Unshared`) and `tally seal` (verifying parent ref CAS preimage `shown_parent == now_parent`, policy pin digest unchanged, and `fold_universe` over all diff-owed gates equals `Tri::Yes`).
- **Lean theorems (calibrated):**
  - `box_plan_never_grants_writable_git_or_tally`
  - `seal_refuses_on_any_owed_gate_not_yes`
  - `seal_refuses_on_parent_preimage_mismatch`
  - `why_unsealed_returns_unrecorded`

### Lean 4 Proof & Calibration Contract
- `proofs/Extracted/` holds Charon + Aeneas output (`split = "module"`, one Lean module per kernel calculus).
- `proofs/Kernel/*.lean` proves the theorems above using **only** `{propext, Classical.choice, Quot.sound}`.
- `proofs/Audit.lean` runs axiom auditing and single-session in-Lean `Tauten.Calibrate` (`runCalibrationMulti`) with `CALIBRATE_SUMMARY ... failures=0`.
- Total `cargo tauten proofs` wall-clock target: **< 2 minutes** (enforced by keeping `tally-kernel` $\le 3{,}500$ SLOC and avoiding monadic slice-loop bloat).

---

## 2. Ring 1: `tally-records` (Closed 4-Sort Ledger & Wire Schemas)

`crates/tally-records` has `effects = []`, `allowed_deps = ["tally_kernel"]`, and zero ambient I/O.

### 2.1 Closed 4-Sort On-Disk Git Semilattice (`.tally/`)

Every record lives at a **path-determined, conflict-free ID** (`id_of(path)` depends solely on `path`):

```text
.tally/
  config.toml                                   # Repo settings, default budget, policy pin
  decisions/<slug>.md                           # Sort 1: Decision (YAML/TOML frontmatter + body)
  findings/<slug>.md                            # Sort 2: Finding (kind: invariant | root_cause | negative)
  gates/<slug>.toml                             # Sort 3: Gate definition (argv, scope, inputs, controls)
  runs/<YYYY-MM>/<run_id>/
    0000-open-<hash8>.json                      # Sort 4: RunEvent::Open
    0001-checkpoint-<hash8>.json                # Sort 4: RunEvent::Checkpoint
    0002-receipt-<gate>-<hash8>.json            # Sort 4: RunEvent::Receipt
    0003-seal-<commit12>.json                   # Sort 4: RunEvent::Seal (hunks + stands_for + refs)
    0004-close-<hash8>.json                     # Sort 4: RunEvent::Close
```

- **Why `<seq>-<kind>-<hash8>.json` is merge-conflict-free (Axiom W4):** Concurrent worktrees or machines create distinct filenames even at the same sequence number; `git merge` performs set union without conflict, and Ring 0's `evidence::fold` is commutative over the resulting set.
- **Valid-by-construction newtypes:** `RecordId`, `GateId`, `RunId`, `CommitOid`, `DigestSha256`, `RelPath`, `LineSpan`, and `GlobPattern` use private fields and canonical validators (fuzz-tested via `libFuzzer` and bounded via surgical `#[cfg(kani)]` harnesses).
- **No dynamic schema bags:** All 4 sorts and all wire structs are concrete Rust ADTs marked `#[tauten::persisted]` and locked in `tauten-persisted.lock` (`TAU-P001`, `TAU-P002`). Zero untyped `extra: Map<String, Value>` escape hatches!

### 2.2 Streaming JSONL (`Stream<Rec<s>>`) & `collet.loc.v1` Wire Contracts

To satisfy **M1 ($k \le 3$)** and **M2 (C1 Zero-Scraping, C2 Zero-Retyping, C5 Persisted Wire Contracts)**:
1. **Zero outer array envelopes:** Every `--jsonl` command emits **one self-contained JSON object per line** (`\n`-delimited, `#[tauten::persisted]`), never `{"rows": [...]}`. This plugs directly into `stride pick --jsonl`, `seam`, and `duckdb -c "SELECT ... FROM read_json_auto('/dev/stdin')"`.
2. **Closed wire record types:**
   - `ClaimRow` (`tally list`, `tally find`, `tally impact`, `tally cite`)
   - `DriftRow` (`tally stale`)
   - `RunStateRow` (`tally run list`, `tally run show`)
   - `GateStandingRow` (`tally gate status`, `tally gate run`, `tally gate attest`, `tally gate waive`)
   - `ProvenanceRow` (`tally why`)
   - `PacketRecord` (`tally packet --jsonl`, including `budget_bytes`, `used_bytes`, `complete`, `omitted_required`, and typed `items`)
   - `VerifyVerdictRow` (`tally verify --jsonl`)
3. **Native `collet.loc.v1` (`--locs`):** Source-bearing verbs (`tally stale --locs`, `tally find --locs`, `tally impact --locs`, `tally why --locs`) emit exact `collet.loc.v1` location records (`path`, `line`, `col`, `label`, `severity`) consumable directly by `seam --locate=nul | __collet_edit_loc` ($k = 2$, zero retyping).
