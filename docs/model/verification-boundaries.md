# Non-Overlapping Formal Verification Matrix

`tally` enforces **one authoritative machine-checked verifier per failure class** — **zero Lean/Alloy overlap**, zero quota-padded definitional restatements, zero uncalibrated assertions, and zero ratchets. Full specifications live in [RFC 5](../rfcs/2026-12-31-verification-boundaries-and-formal-models.md).

---

## 1. The Six Verification Boundaries

| # | Verifier | Failure Class Owned (Zero Overlap!) | Calibration / Non-Vacuity Gate |
| :--- | :--- | :--- | :--- |
| **1** | **Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []` on Rings 0–2, 4, `host_pure`, `tally-basis-tests`), workspace-wide **zero `"net"`**, zero `Clock` port on timeless `verify`, inward DAG, `#[tauten::startup]`, `tauten-persisted.lock`, `#[tauten::must_finish]`, `#[tauten::refined(byte_len <= 16384)]`, `[structure]` ceilings | Zero ratchets/baselines + non-workspace `tests/tauten-planted/` triggering exact rule IDs |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional proofs of **14 genuinely substantive theorems** across all **5 Ring-0 `tally-kernel` Rust calculi** over extracted shipped Rust | Zero `sorry`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` in **`< 2 min`** |
| **3** | **Alloy 6 ([`models/relational/TallyAdversary.als`](../../models/relational/TallyAdversary.als))** | **Reviewed from outside once, found unsound, and repaired by class; no RFC work builds on it until the questions in RFC 5 §4.1 are answered, and the flow's objective checks will replace it.** Bounded temporal **multi-PR adversary state machine** (`bounded-model`, at most 6 commits): ancestry and no rollback for merges through `verify`, `Operator(base)` Plane-B protection with approvals bound to the contents (base policy, head policy), leaked, rotated and revoked keys, the owner's policy override, operator attestations and waivers of a gate, Plane-A monotonicity, principal-ordered curation, per-run `AckStale`, hereditary standing, and single-mounted-set $M$ gate soundness against a ground-truth execution oracle. Not modelled: `Audit` mode, `DemoteToAdvisory`, force-pushes, other repositories, clones with unpushed work, every verb but `verify`, and the Kleene fixpoint (planned in Lean, `Judgment.lean`) | `models/relational/calibrate.py`: every `check` is UNSAT, every `HappyPath_*`, `Attack_*` (submitted and refused) and `Limit_*` `run` is SAT, every change in `controls.json` is noticed, every predicate replaced by true or by false is noticed, and the tauten alloy-referee, which generates all mutants itself, reports no dead clause or flag without a written reason |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process OS concurrency & power-loss crash interleavings (`OverlayIndex.tla` across multi-worktree `HEAD:.tally` tree OIDs without `CURRENT`; trailer-only `SealCommit.tla` with `O_NOFOLLOW` `$TALLY_OUTBOX` drain, `.tally/blobs/` CAS, & Plane-A merge) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its `\* expect:` property |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise safety of Ring 1–3 boundary parsers (`schema.toml`, detached Ed25519/`SSHSIG` domain-tagged envelopes, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`LedgerEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, JSONL codecs) + `MemFs::explore_cuts` crash parity | Bounded Kani harnesses pass + fuzz corpus + shared `MemFs`/`RealFs` conformance suite |
| **6** | **Executable Basis & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | De-circularized domain-outcome reachability (`T01–T33` at $k \le 3$, Collet C1–C5), 14-command deletion irredundancy, **and** 1-to-1 executable behavioral tests against the real `tally` binary | Pure `effects = []` BFS + `scripts/check_basis_e2e.py` enforcing 1-to-1 passing `// basis: T01..T33` E2E tests |

---

## 2. All 14 Substantive Calibrated Lean 4 Theorems Over `crates/tally-kernel` (`< 2 min`)

Extracted via `cargo tauten proofs extract` (`split = "module"`) and mutation-calibrated in `proofs/Audit.lean` (zero artificial per-file quotas or definitional truth-table restatements):

1. **`tri_account` (2 theorems):**
   - `multi_target_account_and_controls_non_vacuous`
   - `soak_promotion_rejects_vacuous_and_errored_streams`
2. **`witness` (3 theorems):**
   - `slice_pin_intact_on_disjoint_edit_and_same_path_move_only`
   - `timeless_verify_clock_independent`
   - `direct_witness_interval_containment_and_monotone_cut`
3. **`judgment` (3 theorems):**
   - `kleene_fixpoint_unique_and_order_independent`
   - `hereditary_verified_standing_and_principal_curation_guard`
   - `semilattice_join_laws_and_unconditional_abandon`
4. **`admission` (3 theorems):**
   - `verify_soundness_and_ancestry_plane_guards`
   - `unauthenticated_adversary_cannot_weaken_policy_or_forge_verify`
   - `stratified_remediation_no_deadlock`
5. **`packet_provenance` (3 theorems):**
   - `packet_budget_dominance_and_per_run_liveness`
   - `allowlist_box_plan_ro_git_pointer_and_outbox_non_escalation`
   - `admit_seal_cas_and_non_circular_content_tree_provenance`

---

## 3. Executable Alloy 6 Multi-PR Adversary State Machine (`models/relational/TallyAdversary.als`)

Run with `python3 models/relational/calibrate.py --out <dir>` (Alloy from `$ALLOY` or `PATH`). [RFC 5 §4](../rfcs/2026-12-31-verification-boundaries-and-formal-models.md) lists what each command says, the assumptions, and what is not modelled.
- **Checks (`UNSAT`, `expect 0`):** `PolicyWalksOnlyHonestlyApprovedEdges`, `TargetTipNeverDivergesFromAncestry`, `PlaneAGrowOnlyWithoutOperatorCompaction`, `PrincipalOrderedCurationAndPerRunAck`, `HereditaryStandingIsHonest`, `SingleMountedClosureEnforcesEveryMountedEdit`, `ProhibitedGateFreezesItsClosure`, `ProhibitedClosureChangesOnlyAfterHonestRemoval`, `RevokedKeyAuthorisesNothing`, `RevokedKeyLosesItsPastAuthority`, `KeyOutsideActiveSetSignsNothingNew`, `SignedCurationTakesEffect`, `HonestRecordStaysVerified`, `OnlyHonestReceiptsAreShownAsPassed`, `HonestReceiptStaysShownAsPassed`, `OwnersOverrideAlwaysTakesTheProjectBack`, `SomeOperatorKeyStaysActive`, `EachWitnessNamesTheGuardThatRefuses`.
- **Runs (`SAT`, `expect 1`):** 9 `HappyPath_*` (the workflows are possible), 11 `Attack_*` (the attack is submitted and refused by the named guard, or lands without effect), 16 `Limit_*` (weak points the design has today, among them: a leaked key can come back by replaying an old approval).
- **Calibration:** `models/relational/controls.json` has the changes that the checks must notice, one for each check at least. Every predicate is also replaced by true and by false. The tauten alloy-referee deletes and falsifies every clause of the model and reports the ones no check depends on. Accepted exceptions carry a reason in `models/relational/referee-allow.json`.

---

## 4. TLA+ / TLC Concurrency & Crash Protocols (`models/protocols/`)

- **`OverlayIndex.tla`:** Verifies 16-worktree concurrent `SQLITE_OPEN_READONLY` lookups by `HEAD:.tally` tree OID (`index-<tally_tree_sha>.sqlite` + $\Delta_{\text{dirty}}$, **zero `CURRENT` pointer**), temp + `fsync` + atomic `rename(2)` publish, crash recovery, and local-only multi-worktree-aware `tally gc` (`ZeroReaderStallsAndZeroPointerThrash`, `NoTornSnapshotRead`, `OverlayEquivalence`, `GcPreservesAllLiveWorktreeHeads`) + failing `mutants/Overlay_*.cfg`.
- **`SealCommit.tla`:** Verifies `O_NOFOLLOW` `$TALLY_OUTBOX` `Reported`-only host drain, hermetic single-closure $M$ `input_digest` receipts, `flock` + parent-tip CAS `tally seal` writing `.tally/blobs/<hunks_sha>.blob` + non-circular `content_tree_sha` `RunEvent::Seal` + `Tally-*` commit trailers (zero custom Git notes refs!), power loss, and content-addressed Plane-A dual-clone merge commutativity + failing `mutants/Seal_*.cfg`.

---

## 5. Surgical Kani, `libFuzzer` & Port Crash Fakes

- **Kani:** `kani_refined_16kib_event_bounds` (`<= 16384` B across `RunEvent`, `LedgerEvent`, `OutboxEntry`), `kani_slice_pin_4way_utf8_span` (including `[lo, hi) ⊆ [a, b)` interval containment), `kani_path_subject_and_content_addr_id`, `kani_cite_and_trailer_scanner`, `kani_o_append_telemetry_and_detached_sig_domain_tag` (`<= 4096` B + detached domain-tagged Ed25519/`SSHSIG` preimage framing).
- **Fuzzing:** `fuzz_schema_and_trust_toml`, `fuzz_judgment_markdown`, `fuzz_run_and_ledger_event_json`, `fuzz_jsonl_wire`, `fuzz_unified_diff_hunks`.
- **Port Fakes:** `MemFs::explore_cuts` power-loss prefix replay + shared conformance tests across `MemFs`/`FakeGit` (`PromisorMissing`) and `RealFs`/`RealGix`/`RealRusqlite`.
