# Non-Overlapping Formal Verification Matrix

`tally` enforces **one authoritative machine-checked verifier per failure class** — zero overlapping shadow models, zero uncalibrated assertions, and zero ratchets. Full specifications live in [RFC 5](../rfcs/2026-12-31-verification-boundaries-and-formal-models.md).

---

## 1. The Six Verification Boundaries

| # | Verifier | Failure Class Owned | Calibration / Non-Vacuity Gate |
| :--- | :--- | :--- | :--- |
| **1** | **Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []` on Rings 0–2, 4, `host_pure`, `tally-basis-tests`), workspace-wide **zero `"net"`**, inward DAG, `#[tauten::startup]`, `tauten-persisted.lock`, `#[tauten::must_finish]`, `#[tauten::refined(byte_len <= 16384)]`, `[structure]` ceilings | Zero ratchets/baselines + non-workspace `tests/tauten-planted/` triggering exact rule IDs |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional correctness of all **5 Ring-0 `tally-kernel` calculi** over extracted shipped Rust | Zero `sorry`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` in **`< 2 min`** |
| **3** | **Alloy 6 (`models/relational/*.als`)** | Bounded relational graph invariants: open-schema typed `links`, citation cycles (`Cycle -> Unknown`), `ProductPin` coupling, two-level reuse, and `SubagentStop` witness trace DAGs | Every `check` assertion passes at bound **and** every planted `Mutant_*` command yields a counterexample |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process OS concurrency & power-loss crash interleavings (`OverlayIndex.tla`, `SealCommit.tla`) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its `\* expect:` property |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise safety of Ring 1–3 boundary parsers (`schema.toml`, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`, UTF-8 `SlicePin`, `-U0` diff hunks, JSONL codecs) + `MemFs::explore_cuts` crash parity | Bounded Kani harnesses pass + fuzz corpus + shared `MemFs`/`RealFs` conformance suite |
| **6** | **Executable Basis Gate (`tests/basis.rs`)** | Typed-morphism reachability across `T01–T33` at $k \le 3$ (Collet C1–C5) + Tier-1 irredundancy across all 14 CLI commands | Pure `effects = []` compile-time BFS; `33/33` PASS; deleting any owned command breaks $\ge 1$ task |

---

## 2. Lean 4 Theorems Over `crates/tally-kernel` (`< 2 min`)

Extracted via `cargo tauten proofs extract` (`split = "module"`) and calibrated in a single Lean session (`proofs/Audit.lean`):

1. **`tri_account` (`~400` SLOC):**
   - `no_absorbs`
   - `yes_iff_complete_and_controls_refused`
   - `unknown_never_admits`
   - `unmatched_never_satisfies_soak`
2. **`witness` (`~750` SLOC):**
   - `changed_or_coupled_drift_withdraws_yes`
   - `confirmed_not_modified_renews_iff_sha_eq`
   - `product_pin_homomorphism`
   - `unique_span_relocates_deterministically`
3. **`judgment` (`~950` SLOC):**
   - `transitive_rot_propagates`
   - `modality_immutable`
   - `settled_invariant_under_agent_ops`
   - `abandon_unconditional`
   - `run_never_keyless`
   - `event_fold_commutative_and_idempotent`
4. **`admission` (`~900` SLOC):**
   - `admit_effect_iff`
   - `more_obligations_never_admit_more`
   - `cited_was_witnessed_in_trace`
   - `cut_never_turns_durable`
   - `stratified_no_deadlock`
5. **`packet_provenance` (`~950` SLOC):**
   - `packet_respects_budget`
   - `required_strictly_dominates_optional`
   - `admit_seal_sound`
   - `box_plan_never_grants_writable_git_or_tally`
   - `why_unsealed_returns_unrecorded`

---

## 3. Alloy 6 Relational Models (`models/relational/`)

- **`JudgmentSchemaAndCitations.als`:** Verifies `CitationCycleNeverYieldsYes`, `ProductPinCouplingSound`, `DiscreteModalityNoPromotion`, and `ConfirmedRenewalRequiresDigestMatch` across arbitrary open schemas, calibrated by counterexample-producing mutants (`Mutant_AllowCycleOptimisticYes`, `Mutant_IgnoreProductPinRightBranch`, `Mutant_RenewTtlWithoutShaCheck`).
- **`ReuseAndWitnessTrace.als`:** Verifies `TwoLevelReceiptReuseSound`, `SubagentWitnessTraceNoLaundering` (`SubagentStop` merge), `CutNeverCreatesDurableStanding`, and `EmptyAcceptIsUniversalBottom`, calibrated by mutants (`Mutant_ReuseReceiptAcrossInputConfigDrift`, `Mutant_AdmitUnmergedSiblingSubagentTrace`, `Mutant_CutPromotesTraceToDurableJudgment`).

---

## 4. TLA+ / TLC Concurrency & Crash Protocols (`models/protocols/`)

- **`OverlayIndex.tla`:** Verifies concurrent `SQLITE_OPEN_READONLY` readers (`I(HEAD) ⊕ Δ_dirty`), atomic temp + `fsync` + `rename(2)` `CURRENT` swap, crash recovery, and `tally gc` index retention (`ZeroReaderStalls`, `NoTornSnapshotRead`, `OverlayEquivalence`, `GcPreservesCurrentAndRetained`) + failing `mutants/Overlay_*.cfg`.
- **`SealCommit.tla`:** Verifies concurrent worktree edits, `PostToolUse` `UnconditionedWrite` dirty-tree tainting, `flock` + parent-tip CAS `tally seal` promotion, mid-flight power loss, and dual-clone `.tally/` merge commutativity (`NeverPromoteTaintedOrStaleTree`, `ParentCasPreventsToctouLostUpdate`, `CrashAtomicRefAndSealEvent`, `DualCloneLedgerMergeCommutes`) + failing `mutants/Seal_*.cfg`.

---

## 5. Surgical Kani, `libFuzzer` & Port Crash Fakes

- **Kani:** `kani_run_event_refined_bound` (`<= 16384` bytes), `kani_slice_pin_utf8_span`, `kani_path_and_id_canonicalizer`, `kani_cite_token_scanner`, `kani_o_append_telemetry_frame` (`<= 4096` bytes).
- **Fuzzing:** `fuzz_schema_toml`, `fuzz_judgment_markdown`, `fuzz_run_event_json`, `fuzz_jsonl_wire`, `fuzz_unified_diff_hunks`.
- **Port Fakes:** `MemFs::explore_cuts` power-loss prefix replay + shared conformance tests across `MemFs`/`FakeGit` (with `PromisorMissing`) and `RealFs`/`RealGix`/`RealRusqlite`.
