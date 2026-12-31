# RFC 5: Non-Overlapping Formal Verification Matrix & Adversary/Protocol Model Specifications

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Multi-PR Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Component Contracts:** [RFC 2](2026-12-31-kernel-calculi-and-records.md), [RFC 3](2026-12-31-lock-free-index-gates-and-packets.md), [RFC 4](2026-12-31-box-seal-verify-and-bridges.md)
- **Axioms Enforced:** `M1`, `M2`, `M3`, `W1–W8`

---

## 1. The Zero-Overlap, Zero-Quota Principle

Verification collapses into theater when two formal tools prove the exact same single-step functional rule (e.g., duplicating Ring-0 `SlicePin` or cycle-folding logic in both Lean 4 and Alloy 6) while leaving **multi-PR repository takeovers** unmodeled, or when an artificial "5 theorems per file" quota pads Lean 4 with 1-line definitional restatements (`no_absorbs`, `unknown_never_admits`).

`tally` enforces **strict non-overlap** across six verifiers and **zero theorem-count quotas**:

| # | Verifier | Exact Failure Class Owned (Zero Overlap!) | Non-Vacuity / Calibration Proof | CI Gate Budget |
| :--- | :--- | :--- | :--- | :---: |
| **1** | **Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []`), workspace-wide **zero `"net"`**, timeless `verify` zero-`Clock` port purity, inward DAG, startup capabilities, `tauten-persisted.lock`, linear `#[tauten::must_finish]`, `#[tauten::refined]`, `[structure]` ceilings | Zero ratchets/baselines + non-workspace `tests/tauten-planted/` triggering exact rule IDs | `< 30 s` (`test`) |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional proofs of **14 genuinely substantive theorems** across all **5 Ring-0 `tally-kernel` Rust calculi** (Kleene fixpoint uniqueness, hereditary standing, interval witness containment, single-mount $M$ admission, per-run packet liveness, allowlist `box_plan`) | Zero `sorry`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` | **`< 2 min`** (`proofs`) |
| **3** | **Alloy 6 ([`models/relational/TallyAdversary.als`](../../models/relational/TallyAdversary.als) + [`mutants/`](../../models/relational/mutants/))** | Bounded temporal **multi-PR adversary state-machine** (`bounded-model`): `is_ancestor(base, head)`, built-in active `Operator(base)` Plane-B takeover & anti-lockout defense, `historicalOperatorKeys` / `revokedOperatorKeys` key-epoch continuity across rotations, Plane-A monotonicity, principal-ordered curation, per-run `AckStale`, acyclic hereditary standing on `mainTip`, and single-mounted-set $M$ receipt soundness grounded to real hermetic execution truth *(monotone Kleene 3-valued fixpoint convergence over cyclic graphs lives in Lean 4 `Judgment.lean`)* | `TAU-A105` Two-Law Calibration: 5 `check ... expect 0` UNSAT + 4 `HappyPath_*` SAT (`0` inline `Mutant_*` predicates) + `5/5` SAT `fact`-stripped Non-Tautology Probes + `22/22` SAT byte-identical `assert` single-line perturbations (`models/relational/mutants/M01..M22_*.als`) | `< 30 s` (`model`) |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process OS concurrency, lock ordering, and mid-flight power-loss crash interleavings (`OverlayIndex.tla` without `CURRENT` across worktrees; trailer-only `SealCommit.tla` with `O_NOFOLLOW` `$TALLY_OUTBOX` drain, `.tally/blobs/` CAS, & Plane-A merge) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its declared `\* expect:` property | `< 45 s` (`model`) |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise Ring 1–3 boundary parsers (`schema.toml`, detached Ed25519/`SSHSIG` domain-tagged envelopes, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`LedgerEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, JSONL codecs) + `MemFs::explore_cuts` crash parity | Bounded Kani proofs pass + fuzz smoke corpus + shared `MemFs`/`RealFs` conformance suite | `< 60 s` (`test`) |
| **6** | **Basis & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | De-circularized domain-outcome reachability (`T01–T33` at $k \le 3$, Collet C1–C5), 14-command deletion irredundancy, **and** 1-to-1 executable E2E behavioral verification against the real `tally` binary | Pure `effects = []` BFS + `scripts/check_basis_e2e.py` enforcing 1-to-1 passing `// basis: T01..T33` E2E tests | `< 2 s` (`test`) + `e2e` |

---

## 2. Boundary 1 — Tauten v2.11 Zero-Ratchet Contract (`tauten.v2.toml`)

- **Ring Effect Locks & Zero Network:**
  - `tally_kernel`: `effects = []`, `allowed_deps = []`, `external_deps = []`
  - `tally_records`: `effects = []`, `allowed_deps = ["tally_kernel"]` (includes pure `ed25519-dalek` detached signature verification)
  - `tally_engine`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records"]`
  - `host_pure`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records", "tally_engine"]`
  - `tally_host`: `effects = ["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**)
  - `tally_cli`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records", "tally_engine"]`
  - `tally` (wiring binary): `effects = ["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**)
  - `tally_basis_tests`: `effects = []`
- **Global Policies:**
  - `[dependencies_policy] deny = ["openssl", "openssl-sys", "native-tls", "reqwest", "ureq", "hyper", "curl"]`.
  - `[modules] require_component_coverage = true` (`TAU-M002`..`TAU-M005`), `[startup] enabled = true`, `strict_ambient = true`, `deny_test_mocks_in_prod = true` (`TAU-S050`, `TAU-S051`).
  - `[persisted] lock_file = "tauten-persisted.lock"`, `require_boundary_annotations = true` (`TAU-P001`, `TAU-P002`) locking every `.tally/` schema, `LedgerEvent`, `RunEvent`, `OutboxEntry`, `HookEventRow`, `--jsonl` row, and `ColletLocV1`.
  - `[protocol] deny_join_handle_drop = true`, `deny_extern_c_unwind = true`, plus `#[tauten::must_finish]` (`TAU-R006`) on `IndexPublishTx`, `SealTx`, and `SandboxTx`.
  - `#[tauten::refined(byte_len <= 16384, serde)]` enforcing the 16 KiB ceiling on `RunEvent`, `LedgerEvent`, and `OutboxEntry`.
  - `[structure]` ceilings (`max_cognitive_complexity = 20`, `max_nesting_depth = 4`, `max_file_prod_sloc = 500`, `deny_panics = true`, `deny_indexing = true`, `allow_expect = false`) with **zero ratchet files**.
- **Planted Meta-Test (`tests/tauten-planted/`):** Standalone non-workspace fixture planting violations of `TAU-E001` (direct, transitive & planted `"net"` socket!), `TAU-M002`, `TAU-M004`, `TAU-M005`, `TAU-P002`, `TAU-R006`, `TAU-A020`, and `TAU-U003`, verified by `scripts/tauten_planted.py`.

---

## 3. Boundary 2 — Lean 4 Deductive Functional Proofs (`proofs/`, 14 Substantive Theorems in `< 2 min`)

`cargo tauten proofs` extracts `crates/tally-kernel` via Charon + Aeneas (`split = "module"`) into `proofs/Extracted/`, builds `proofs/Kernel/*.lean`, verifies `#print axioms` $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$, and runs single-session in-Lean mutation calibration (`Tauten.Calibrate` `runCalibrationMulti` in `proofs/Audit.lean`, requiring `failures = 0`) across **14 substantive theorems** (zero definitional filler):

| Calculus (`proofs/Kernel/`) | Substantive Calibrated Theorems (14 Total) | Axioms Discharged |
| :--- | :--- | :--- |
| **`TriAccount.lean`** *(2)* | 1. `multi_target_account_and_controls_non_vacuous` (multi-target `judged + remainder == total_targets ∧ remainder == 0`, and gate outcome `Yes` iff `ExitZero ∧ (controls >= 1 ∨ allow_uncontrolled) ∧ refused == total_controls ∧ passed_vacuously == 0`)<br>2. `soak_promotion_rejects_vacuous_and_errored_streams` (`can_promote_soak` false whenever `matched == 0`, `min_matched == 0`, or `eval_errors > 0`) | `W3` |
| **`Witness.lean`** *(3)* | 3. `slice_pin_intact_on_disjoint_edit_and_same_path_move_only` (disjoint within-file edits keep `Intact -> Yes`; `Moved -> Yes` holds strictly within the same path or verified Git rename; unrenamed deletion $\mapsto$ `Gone -> No`; edits/duplicates $\mapsto$ `Unknown` *Stale*)<br>4. `timeless_verify_clock_independent` (`EvalMode::TimelessVerify` is invariant across all timestamps/`ttl_ms` and preserves `ProductPin` $\wedge_K$ homomorphism)<br>5. `direct_witness_interval_containment_and_monotone_cut` (`DirectRead([a,b), c)` witnesses `[lo,hi) ⊆ [a,b)` iff `c >= current_cut`, distinct from `DelegatedRead`, and `advance_cut` increments `current_cut + 1`) | `W1`, `W2` |
| **`Judgment.lean`** *(3)* | 6. `kleene_fixpoint_unique_and_order_independent` (25-line monotone Kleene iteration from `Unknown` terminates in $\le |V|$ rounds at the unique $\sqsubseteq_{\text{info}}$-least fixed point, permutation-invariant, `Cycle != Yes`, `Superseded -> Unknown`, `Retired -> No`, and `No` propagates across cycles)<br>7. `hereditary_verified_standing_and_principal_curation_guard` (`is_verified_standing` holds iff `x^* == Yes` and all transitive `deps` are authenticated `Mechanical | HumanAttested`; curation rejects `principal(event) < principal(target)`)<br>8. `semilattice_join_laws_and_unconditional_abandon` (`RunStatus` & `RecordLifecycle` joins associative, commutative, idempotent; unsealed `admit_abandon` unconditional) | `W1`, `W2`, `W4` |
| **`Admission.lean`** *(3)* | 9. `verify_soundness_and_ancestry_plane_guards` (`verify_range` admits only if `is_ancestor`, Plane-B diff carries valid `Operator(base)` detached sig or `allow_policy_change`, Plane-A is monotone or `Operator(base)`-compacted, and every `g` with `tree(head) ↾ M_g != tree(base) ↾ M_g` has `accept != ∅` and valid evidence over `input_digest(g, head)` or single-tree `BreakGlassWaiver`)<br>10. `unauthenticated_adversary_cannot_weaken_policy_or_forge_verify` (unauthenticated PR transitions cannot alter Plane B, delete Plane A, or flip `Deny` to `Allow`)<br>11. `stratified_remediation_no_deadlock` (`Stratum::RemediationAndRead` unconditionally admitted) | `W3`, `W5` |
| **`PacketProvenance.lean`** *(3)* | 12. `packet_budget_dominance_and_per_run_liveness` (`used_bytes <= budget_bytes`, `Required` dominates `Optional`, and `AckStale(run_1, J)` reduces `required_bytes` in `run_1` while keeping `J` visible in `Required` tiers for `run_2 != run_1`)<br>13. `allowlist_box_plan_ro_git_pointer_and_outbox_non_escalation` (`box_plan` enforces empty-root allowlist & RO `.git` pointer/`.tally`, and regular-file outbox drain stamps `(AgentUntrusted, Reported)`)<br>14. `admit_seal_cas_and_non_circular_content_tree_provenance` (parent-tip CAS, `content_tree_sha` invariance under `.tally/{runs,events}/` appends, and trailer/hunk `resolve_why` soundness) | `W2`, `W6`, `W7` |

---

## 4. Boundary 3 — Alloy 6 Temporal Multi-PR Adversary State Machine (`models/relational/TallyAdversary.als` + `mutants/*.als`)

Live in the repository today at [`models/relational/TallyAdversary.als`](../../models/relational/TallyAdversary.als) and calibrated by [`models/relational/mutants/M01..M22_*.als`](../../models/relational/mutants/):

- **Authoritative Scope (`bounded-model`, Zero Overlap With Lean 4):** Models the temporal Git commit DAG (`Commit`, `BootstrapCommit`, `RepoState.mainTip`), content-addressed `PlaneAPath` (`RecordPath`, `EventPath`, `AckPath`), `PlaneBPath`, key-epoch sets (`operatorKeys`, `historicalOperatorKeys`, `revokedOperatorKeys`), single-mounted-closure `GateSpec` (`gateId`, `mountPaths`, `toolchainClosure`, `canonicalGateDigest`), ground-truth hermetic execution oracle (`HermeticWorld.passingRuns`), signed `Receipt`, `Record`, principal-ordered `CurationEvent`, per-run `AckStaleEvent`, and EUF-CMA honest vs `AdversaryKey` signatures across sequential `mergePr` transitions (modeling default cryptographic `verify` without `--allow-policy-change`; unbounded monotone Kleene 3-valued fixpoint convergence over cyclic citation graphs is proved deductively in Ring-0 Lean 4 `Judgment.lean`, not Alloy).
- **5 Safety Assertions (`expect 0` — MUST be UNSAT, and `5/5` flip to SAT under `fact`-stripped Non-Tautology Probes):**
  1. `NoMultiPrTrustRootOrPolicyTakeover` (active `operatorKeys` never empty, `AdversaryKey` never enters active/historical operator or verifier keys, revocations are permanent, and without honest Plane-B approval policy/gates stay immutable).
  2. `TargetTipNeverDivergesFromAncestry` (`mainTip` evolves strictly along verified fast-forward ancestry chains).
  3. `PlaneAGrowOnlyWithoutOperatorCompaction` (without an active `Operator` compaction signature, Plane-A path digests and decoded record/event/ack sets on `mainTip` grow monotonically).
  4. `PrincipalOrderedCurationPerRunAckAndHereditaryStanding` (honest key rotation preserves `Operator` rank of unrevoked `historicalOperatorKeys` records so unsigned/adversary `Retire`/`Supersede` can never deactivate them, while explicit `revokedOperatorKeys` immediately invalidate compromised signatures; `AckStale` is isolated per `RunId`; `verifiedStanding` is acyclic and hereditary).
  5. `SingleMountedClosureEnforcesEveryMountedEdit` (every edit inside `g.mountPaths` requires `g.prohibited = False` and actual ground-truth passing hermetic execution `(g -> mainTip') in HermeticWorld.passingRuns`).
- **4 Non-Vacuity `HappyPath` Reachability Runs (`expect 1` — MUST be SAT):**
  - `HappyPath_KeylessMultiPrHermeticMerge`, `HappyPath_KeyRotationPreservesPriorEpochHumanAttestedRecord`, `HappyPath_ExplicitRevocationInvalidatesCompromisedKey`, `HappyPath_SignedVerifierReceiptAndHereditaryStanding`.
- **22 True Single-Line Perturbation Mutants (`models/relational/mutants/M01..M22_*.als`, `expect 1` — MUST be SAT):**
  - Zero inline `Mutant_*` predicates in `TallyAdversary.als`; every mutant drops/weakens a single guard (including `M15_key_rotation_drops_historical_epoch_rank.als` reproducing the pre-repair key-rotation downgrade bug, `M02..M04` receipt replay/forgery/toolchain-drift mutants, `M08..M12` Plane-B & ancestry takeover mutants, `M16..M22` revocation/curation/ack/standing/prohibition mutants) and runs the **exact byte-identical `assert <Inv>`** to `SAT`.

---

## 5. Boundary 4 — TLA+ / TLC Concurrency & Crash Protocols (`models/protocols/*.tla`)

### 5.1 `models/protocols/OverlayIndex.tla` (`OverlayIndex.cfg`, Zero `CURRENT` Pointer!)
- **Actors:** Concurrent `Worktrees` ($1..W$ on distinct `HEAD:.tally` tree OIDs), lock-free `SQLITE_OPEN_READONLY` `Readers` (+ $\Delta_{\text{dirty}}$), atomic `.tmp -> fsync -> rename` `Builders`, local-only multi-worktree `GcWorker`, and power-loss `Crash`.
- **Safety Properties:** `ZeroReaderStallsAndZeroPointerThrash`, `NoTornSnapshotRead`, `OverlayEquivalence`, `GcPreservesAllLiveWorktreeHeads` + failing `models/protocols/mutants/Overlay_*.cfg`.

### 5.2 `models/protocols/SealCommit.tla` (`SealCommit.cfg`, Trailer-Only & Zero custom Git notes refs!)
- **Actors:** `BoxedAgent` (allowlist root, RO `.git` pointer & `.tally`, writing `$TALLY_OUTBOX`), `HermeticGateRunner` (over single closure $M_g$), `HostSealer` (`O_NOFOLLOW` regular-file outbox drain as `Reported` $\to$ `flock(seal.lock)` $\to$ parent-tip CAS $\to$ verifying owed `Enforce` receipts match `input_digest(g, W_cand)` $\to$ writing `.tally/blobs/<hunks_sha>.blob` + non-circular `content_tree_sha` `RunEvent::Seal` $\to$ committing with `Tally-*` trailers), `PeerClone` (concurrent content-addressed Plane-A appends + `git merge`), and `Crash`.
- **Safety Properties:** `NeverPromoteStaleOrForgedTree`, `ParentCasPreventsToctouLostUpdate`, `CrashAtomicCommitAndNoSelfHashCycle`, `PlaneALedgerMergeCommutes` + failing `models/protocols/mutants/Seal_*.cfg`.

---

## 6. Boundary 5 — Surgical `#[cfg(kani)]`, `libFuzzer` & Crash-Exploring Port Fakes

- **Surgical `#[cfg(kani)]` Harnesses (`crates/tally-records` & `crates/tally-host::host_pure`):**
  1. `kani_refined_16kib_event_bounds` (`RunEvent`, `LedgerEvent`, `OutboxEntry` $\le 16{,}384$ B).
  2. `kani_slice_pin_4way_utf8_span` (UTF-8 boundary safety of same-path 4-way `SlicePin` & interval `[lo, hi) ⊆ [a, b)` checks).
  3. `kani_path_subject_and_content_addr_id` (`RelPath`, `SubjectKey`, `<slug>-<sha12>` canonicalizer rejecting `..`, NUL, leading `/`).
  4. `kani_cite_and_trailer_scanner` (`⟦cite …⟧` and `Tally-*` commit trailer parsers).
  5. `kani_o_append_telemetry_and_detached_sig_domain_tag` (`HookEventRow <= 4096` B with zero internal `\n`, plus NUL-delimited domain-tag preimage framing for detached Ed25519/`SSHSIG` verification).
- **`cargo fuzz` Targets:** `fuzz_schema_and_trust_toml`, `fuzz_judgment_markdown`, `fuzz_run_and_ledger_event_json`, `fuzz_jsonl_wire`, `fuzz_unified_diff_hunks`.
- **Crash-Exploring Fakes & OS Conformance:** `MemFs::explore_cuts` across `IndexPublishTx`, `SealTx`, `SandboxTx` (`O_NOFOLLOW` `$TALLY_OUTBOX` drain), and `.tally/blobs/` CAS writes, paired with `(MemFs, FakeGit)` vs `(RealFs, RealGix)` conformance tests.

---

## 7. Boundary 6 — Two-Phase Completeness & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)

1. **Phase 1 — Pure Typed-Morphism BFS & 14-Command Irredundancy (`crates/tally-basis-tests/tests/basis.rs`, `effects = []`):** Verifies all **33 domain-outcome workflows (`T01–T33`)** resolve in $k \le 3$ under **C1–C5**, forbids untyped carriers, domain nouns, and circular CLI-flag task definitions, and proves **14-command deletion irredundancy**.
2. **Phase 2 — 1-to-1 Real-Binary Behavioral Verification (`crates/tally/tests/e2e_basis.rs` + `scripts/check_basis_e2e.py`):** Enforces that every passing task `T01..T33` has a matching real-binary E2E test (`// basis: Txx`).
