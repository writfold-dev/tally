# Non-Overlapping Formal Verification Matrix

`tally` enforces **one authoritative machine-checked verifier per failure class** — zero overlapping shadow models, zero trivial struct-setter restatements, zero uncalibrated assertions, and zero ratchets. Full specifications live in [RFC 5](../rfcs/2026-12-31-verification-boundaries-and-formal-models.md).

---

## 1. The Six Verification Boundaries

| # | Verifier | Failure Class Owned | Calibration / Non-Vacuity Gate |
| :--- | :--- | :--- | :--- |
| **1** | **Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []` on Rings 0–2, 4, `host_pure`, `tally-basis-tests`), workspace-wide **zero `"net"`**, zero `Clock` port on timeless `verify`, inward DAG, `#[tauten::startup]`, `tauten-persisted.lock`, `#[tauten::must_finish]`, `#[tauten::refined(byte_len <= 16384)]`, `[structure]` ceilings | Zero ratchets/baselines + non-workspace `tests/tauten-planted/` triggering exact rule IDs |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional & adversary-unreachability proofs of **25 theorems** across all **5 Ring-0 `tally-kernel` calculi** over extracted shipped Rust | Zero `sorry`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` in **`< 2 min`** |
| **3** | **Alloy 6 (`models/relational/*.als`)** | Bounded relational graph invariants: open-schema typed `links`, Tarjan SCC citation cycles + `Lifecycle` in `v_eff`, 4-way `SlicePin` & `ProductPin` coupling, hermetic/signed two-level reuse, and post-cut `DirectRead` vs `DelegatedRead` separation | Every `check` assertion passes at bound **and** every planted `Mutant_*` command yields a counterexample |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process OS concurrency & power-loss crash interleavings (`OverlayIndex.tla` across multi-worktree `HEAD:.tally` tree OIDs without `CURRENT`; `SealCommit.tla` with trailers, `.tally/blobs/` CAS, `refs/tally/seals`, & two-plane merge) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its `\* expect:` property |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise safety of Ring 1–3 boundary parsers (`schema.toml`, `trust.toml` Ed25519 envelopes, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, JSONL codecs) + `MemFs::explore_cuts` crash parity | Bounded Kani harnesses pass + fuzz corpus + shared `MemFs`/`RealFs` conformance suite |
| **6** | **Executable Basis & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | De-circularized domain-outcome reachability (`T01–T33` at $k \le 3$, Collet C1–C5), 14-command deletion irredundancy, **and** 1-to-1 executable behavioral tests against the real `tally` binary | Pure `effects = []` BFS + `scripts/check_basis_e2e.py` enforcing 1-to-1 passing `// basis: T01..T33` E2E tests |

---

## 2. All 25 Calibrated Lean 4 Theorems Over `crates/tally-kernel` (`< 2 min`)

Extracted via `cargo tauten proofs extract` (`split = "module"`) and mutation-calibrated in a single Lean session (`proofs/Audit.lean`, 5 theorems per calculus):

1. **`tri_account` (`~400` SLOC):**
   - `no_absorbs`
   - `account_conservation_and_non_vacuous_controls`
   - `unknown_never_admits`
   - `unmatched_never_satisfies_soak`
   - `soak_monotone_in_thresholds`
2. **`witness` (`~750` SLOC):**
   - `slice_pin_unrelated_edit_stays_intact`
   - `unique_relocation_moves_to_yes_and_modified_is_stale_unknown`
   - `confirmed_not_modified_renews_iff_sha_eq`
   - `product_pin_homomorphism`
   - `timeless_verify_clock_independent`
3. **`judgment` (`~950` SLOC):**
   - `cycle_fold_order_independent`
   - `citation_cycle_and_transitive_rot_sound`
   - `non_active_lifecycle_never_yields_yes`
   - `semilattice_join_laws`
   - `abandon_unconditional_and_run_never_keyless`
4. **`admission` (`~900` SLOC):**
   - `verify_soundness`
   - `pr_adversary_cannot_forge_verify`
   - `more_obligations_never_admit_more`
   - `live_direct_witness_requires_post_cut_read_and_distinct_delegation`
   - `stratified_no_deadlock`
5. **`packet_provenance` (`~950` SLOC):**
   - `packet_respects_budget_and_tier_dominance`
   - `packet_liveness_under_resolution`
   - `outbox_promotion_never_escalates_modality`
   - `box_plan_ro_ledger_and_outbox_isolation`
   - `admit_seal_cas_and_provenance_sound`

---

## 3. Alloy 6 Relational Models (`models/relational/`)

- **`JudgmentSchemaAndCitations.als`:** Verifies `TarjanSccFoldOrderIndependentAndCycleSafe`, `SlicePinUnrelatedEditAndModifiedVsGoneSound`, `ProductPinCouplingAndRenewalSound`, and `OutboxAndUnsignedNeverEscalateModality`, calibrated by counterexample-producing mutants (`Mutant_DfsOrderDependentCycleMemo`, `Mutant_ModifiedSliceMapsToRefutedNo`, `Mutant_IgnoreSupersededLifecycleInVeff`, `Mutant_RenewTtlWithoutShaCheck`).
- **`ReuseAndWitnessTrace.als`:** Verifies `ZeroTrustVerifyRejectsUnsignedAndUnhermetic`, `DirectWitnessRequiresPostCutAndExcludesDelegated`, `BreakGlassWaiverScopedToSingleTree`, and `EmptyAcceptIsUniversalBottom`, calibrated by mutants (`Mutant_AcceptUnsignedPrReceiptInVerify`, `Mutant_ReuseReceiptAcrossEnvValueDrift`, `Mutant_DelegatedSummaryCountsAsDirectRead`, `Mutant_PreCutReadSurvivesContextCut`).

---

## 4. TLA+ / TLC Concurrency & Crash Protocols (`models/protocols/`)

- **`OverlayIndex.tla`:** Verifies 16-worktree concurrent `SQLITE_OPEN_READONLY` lookups by `HEAD:.tally` tree OID (`index-<tally_tree_sha>.sqlite` + $\Delta_{\text{dirty}}$, **zero `CURRENT` pointer**), temp + `fsync` + atomic `rename(2)` publish, crash recovery, and multi-worktree-aware `tally gc` (`ZeroReaderStallsAndZeroPointerThrash`, `NoTornSnapshotRead`, `OverlayEquivalence`, `GcPreservesAllLiveWorktreeHeads`) + failing `mutants/Overlay_*.cfg`.
- **`SealCommit.tla`:** Verifies `$TALLY_OUTBOX` `Reported`-only host drain, hermetic `(def_digest, pin_sha)` receipts, `flock` + parent-tip CAS `tally seal` writing `.tally/blobs/<hunks_sha>.blob` + tree-keyed `RunEvent::Seal` + commit trailers + `refs/tally/seals`, power loss, and Plane-A dual-clone merge commutativity (`NeverPromoteStaleOrForgedTree`, `ParentCasPreventsToctouLostUpdate`, `CrashAtomicCommitAndNoSelfHashCycle`, `PlaneALedgerMergeCommutes`) + failing `mutants/Seal_*.cfg`.

---

## 5. Surgical Kani, `libFuzzer` & Port Crash Fakes

- **Kani:** `kani_refined_16kib_event_bounds` (`<= 16384` B across `RunEvent`, `LedgerEvent`, `OutboxEntry`), `kani_slice_pin_4way_utf8_span`, `kani_path_subject_and_id_canonicalizer`, `kani_cite_and_trailer_scanner`, `kani_o_append_telemetry_and_sig_envelope` (`<= 4096` B + Ed25519 envelope framing).
- **Fuzzing:** `fuzz_schema_and_trust_toml`, `fuzz_judgment_markdown`, `fuzz_run_and_ledger_event_json`, `fuzz_jsonl_wire`, `fuzz_unified_diff_hunks`.
- **Port Fakes:** `MemFs::explore_cuts` power-loss prefix replay + shared conformance tests across `MemFs`/`FakeGit` (`PromisorMissing`) and `RealFs`/`RealGix`/`RealRusqlite`.
