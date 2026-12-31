# RFC 5: Non-Overlapping Formal Verification Matrix & Adversary/Protocol Model Specifications

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Component Contracts:** [RFC 2](2026-12-31-kernel-calculi-and-records.md), [RFC 3](2026-12-31-lock-free-index-gates-and-packets.md), [RFC 4](2026-12-31-box-seal-verify-and-bridges.md)
- **Axioms Enforced:** `M1`, `M2`, `M3`, `W1–W8`

---

## 1. The Zero-Overlap & Non-Triviality Principle

Verification collapses into theater when two tools duplicate easy checks while leaving cross-entity graphs, multi-process crashes, or byte parsers unverified, when "theorems" merely restate struct field immutability, or when assertions hold vacuously without mutants or behavioral E2E bindings.

`tally` assigns **exactly one authoritative machine-checked verifier per failure class**, requires every Ring-0 theorem to express a genuine algebraic, graph, lattice, liveness, or **adversary-unreachability** law, and calibrates every boundary with planted mutants or real-binary E2E tests:

| # | Verifier | Exact Failure Class Owned | Non-Vacuity / Calibration Proof | CI Gate Budget |
| :--- | :--- | :--- | :--- | :---: |
| **1** | **Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []`), workspace-wide **zero `"net"`**, timeless `verify` zero-`Clock` port purity, inward DAG, startup capabilities, `tauten-persisted.lock`, linear `#[tauten::must_finish]`, `#[tauten::refined]`, `[structure]` ceilings | Zero ratchets/baselines + non-workspace `tests/tauten-planted/` triggering exact rule IDs | `< 30 s` (`test`) |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional & adversary-unreachability proofs of **25 theorems** across all **5 Ring-0 `tally-kernel` calculi** directly over extracted shipped Rust | Zero `sorry`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` | **`< 2 min`** (`proofs`) |
| **3** | **Alloy 6 (`models/relational/*.als`)** | Bounded higher-order relational invariants over multi-entity graphs (open schemas, Tarjan SCC citation cycles + `Lifecycle` in `v_eff`, 4-way `SlicePin` & `ProductPin` coupling, hermetic/signed receipt reuse, post-cut `DirectRead` vs `DelegatedRead`) | Every `check` assertion passes at bound **and** every planted `Mutant_*` command yields a counterexample instance | `< 30 s` (`model`) |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process OS concurrency, lock ordering, and mid-flight power-loss crash interleavings (`OverlayIndex.tla` without `CURRENT` across worktrees; `SealCommit.tla` with trailers, `.tally/blobs/` CAS, `refs/tally/seals`, & two-plane merge) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its declared `\* expect:` property | `< 45 s` (`model`) |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise Ring 1–3 boundary parsers (`schema.toml`, `trust.toml` Ed25519 envelopes, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, JSONL codecs) + `MemFs::explore_cuts` crash parity | Bounded Kani proofs pass + fuzz smoke corpus + shared `MemFs`/`RealFs` conformance suite | `< 60 s` (`test`) |
| **6** | **Basis & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | De-circularized domain-outcome reachability (`T01–T33` at $k \le 3$, Collet C1–C5), 14-command deletion irredundancy, **and** 1-to-1 executable E2E behavioral verification against the real `tally` binary | Pure `effects = []` BFS + `scripts/check_basis_e2e.py` enforcing 1-to-1 passing `// basis: T01..T33` E2E tests | `< 2 s` (`test`) + `e2e` |

---

## 2. Boundary 1 — Tauten v2.11 Zero-Ratchet Contract (`tauten.v2.toml`)

- **Ring Effect Locks & Zero Network:**
  - `tally_kernel`: `effects = []`, `allowed_deps = []`, `external_deps = []`
  - `tally_records`: `effects = []`, `allowed_deps = ["tally_kernel"]` (includes pure `ed25519-dalek` signature verification)
  - `tally_engine`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records"]`
  - `host_pure`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records", "tally_engine"]`
  - `tally_host`: `effects = ["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**)
  - `tally_cli`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records", "tally_engine"]`
  - `tally` (wiring binary): `effects = ["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**)
  - `tally_basis_tests`: `effects = []`
- **Global Policies:**
  - `[dependencies_policy] deny = ["openssl", "openssl-sys", "native-tls", "reqwest", "ureq", "hyper", "curl"]` (compile-time & MIR guarantee of static `musl` + zero HTTP stack).
  - `[modules] require_component_coverage = true` (`TAU-M002`..`TAU-M005`), `[startup] enabled = true`, `strict_ambient = true`, `deny_test_mocks_in_prod = true` (`TAU-S050`, `TAU-S051`).
  - `[persisted] lock_file = "tauten-persisted.lock"`, `require_boundary_annotations = true` (`TAU-P001`, `TAU-P002`) locking every `.tally/` schema, `LedgerEvent`, `RunEvent`, `OutboxEntry`, `SealAttestation`, `HookEventRow`, `--jsonl` row, and `ColletLocV1`.
  - `[protocol] deny_join_handle_drop = true`, `deny_extern_c_unwind = true`, plus `#[tauten::must_finish]` (`TAU-R006`) on `IndexPublishTx`, `SealTx`, and `SandboxTx`.
  - `#[tauten::refined(byte_len <= 16384, serde)]` enforcing the 16 KiB ceiling on `RunEvent`, `LedgerEvent`, and `OutboxEntry`.
  - `[structure]` ceilings (`max_cognitive_complexity = 20`, `max_nesting_depth = 4`, `max_file_prod_sloc = 500`, `deny_panics = true`, `deny_indexing = true`, `allow_expect = false`) with **zero ratchet files**.
- **Planted Meta-Test (`tests/tauten-planted/`):** Standalone non-workspace fixture planting violations of `TAU-E001` (direct, transitive & planted `"net"` socket!), `TAU-M002`, `TAU-M004`, `TAU-M005`, `TAU-P002`, `TAU-R006`, `TAU-A020`, and `TAU-U003`, verified by `scripts/tauten_planted.py`.

---

## 3. Boundary 2 — Lean 4 Algebraic & Adversary-Unreachability Proofs (`proofs/`, `< 2 min`)

`cargo tauten proofs` extracts `crates/tally-kernel` via Charon + Aeneas (`split = "module"`) into `proofs/Extracted/`, builds `proofs/Kernel/*.lean`, verifies `#print axioms` $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$, and runs single-session in-Lean mutation calibration (`Tauten.Calibrate` `runCalibrationMulti` in `proofs/Audit.lean`, requiring `failures = 0`) across **25 non-trivial theorems** (5 per calculus):

| Calculus (`proofs/Kernel/`) | 5 Calibrated Theorems per Calculus (25 Total, Zero Trivial Field-Immutability Restatements) | Axioms Discharged |
| :--- | :--- | :--- |
| **`TriAccount.lean`** | 1. `no_absorbs`<br>2. `account_conservation_and_non_vacuous_controls` (`judged + policy_excluded + remainder == total_in_scope ∧ (required >= 1 ∨ allow_uncontrolled)`)<br>3. `unknown_never_admits`<br>4. `unmatched_never_satisfies_soak`<br>5. `soak_monotone_in_thresholds` | `W3` |
| **`Witness.lean`** | 6. `slice_pin_unrelated_edit_stays_intact` (edits outside `[byte_lo, byte_hi)` keep `Intact -> Yes`)<br>7. `unique_relocation_moves_to_yes_and_modified_is_stale_unknown` (`Moved -> Yes`, `Modified/Ambiguous -> Unknown`, `Gone -> No`)<br>8. `confirmed_not_modified_renews_iff_sha_eq`<br>9. `product_pin_homomorphism`<br>10. `timeless_verify_clock_independent` (`EvalMode::TimelessVerify` ignores `now_ms`/`ttl_ms`) | `W1` |
| **`Judgment.lean`** | 11. `cycle_fold_order_independent` (Tarjan SCC condensation + topological Kleene-3 fold invariant under node/edge permutations)<br>12. `citation_cycle_and_transitive_rot_sound` (`Cycle != Yes` and `No` absorbs across SCCs)<br>13. `non_active_lifecycle_never_yields_yes` (`Superseded | Retired => No`, `Draft => Unknown`)<br>14. `semilattice_join_laws` (`RunStatus` & `RecordLifecycle` joins associative, commutative, idempotent)<br>15. `abandon_unconditional_and_run_never_keyless` | `W1`, `W2`, `W4`, `W8` |
| **`Admission.lean`** | 16. `verify_soundness` (Headline Theorem: `verify` accepts iff every diff-owed `policy(base)` `Enforce` obligation has `accept != ∅` and valid hermetic/signed evidence or signed `BreakGlassWaiver`)<br>17. `pr_adversary_cannot_forge_verify` (untrusted `AgentMove`s editing `head` gates or adding unsigned/unhermetic receipts never flip `Deny` to `Allow`)<br>18. `more_obligations_never_admit_more`<br>19. `live_direct_witness_requires_post_cut_read_and_distinct_delegation` (`observed_at_cut >= current_cut`, `DelegatedRead != DirectRead`, `ContextCut` preserves durable state)<br>20. `stratified_no_deadlock` | `W2`, `W3`, `W5` |
| **`PacketProvenance.lean`** | 21. `packet_respects_budget_and_tier_dominance`<br>22. `packet_liveness_under_resolution` (`Repin`/`AckStale`/`DemoteToAdvisory`/`Supersede`/`Retire` monotonically reduce `required_bytes`)<br>23. `outbox_promotion_never_escalates_modality` (`$TALLY_OUTBOX` entries promote strictly to `(AgentUntrusted, Reported)`)<br>24. `box_plan_ro_ledger_and_outbox_isolation`<br>25. `admit_seal_cas_and_provenance_sound` | `W2`, `W5`, `W6`, `W7` |

---

## 4. Boundary 3 — Alloy 6 Bounded Relational Models (`models/relational/*.als`)

Every Alloy model includes **non-vacuity mutant assertions** that `scripts/check_models.sh` verifies **must produce a counterexample**:

### 4.1 `models/relational/JudgmentSchemaAndCitations.als`
- **Signatures & Relations:** `SchemaKind`, `LinkType`, `Judgment` (`kind`, `principal`, `modality`, `lifecycle: Draft | Active | Retired | Superseded`, `superseded_by: set Judgment`, `pins: set Pin`, `links: LinkType -> Judgment`), `Pin` (`SlicePin` with 4-way `Intact | Moved | Modified | Ambiguous | Gone`, `TreePin`, `RecordPin`, `BlobPin` in `.tally/blobs/`, `ProductPin`).
- **Checked Assertions (MUST hold with 0 counterexamples up to scope 7):**
  1. `TarjanSccFoldOrderIndependentAndCycleSafe`: Any cyclic SCC evaluates identically across all members to `Unknown` (or `No` when any SCC member or reachable exit is `No` or `Superseded`/`Retired`), never `Yes`.
  2. `SlicePinUnrelatedEditAndModifiedVsGoneSound`: Unrelated blob edits outside `[byte_lo, byte_hi)` keep `Yes`; modified/ambiguous slices on existing files yield `Unknown` (*Stale*, never `No`), while `Gone` or `Superseded`/`Retired` yields `No`.
  3. `ProductPinCouplingAndRenewalSound`: Drift in either `ProductPin` branch withdraws `Yes`, and `ConfirmedNotModified` extends live TTL iff `observed_sha == pinned_sha`.
  4. `OutboxAndUnsignedNeverEscalateModality`: No `$TALLY_OUTBOX` promotion or unsigned PR mutation produces `is_verified_standing`.
- **Mandatory Mutant Checks (MUST yield counterexamples):**
  - `Mutant_DfsOrderDependentCycleMemo` *(plants naive 3-color DFS on `A <-> B -> C(No)` and proves Alloy catches order-dependence!)*
  - `Mutant_ModifiedSliceMapsToRefutedNo`
  - `Mutant_IgnoreSupersededLifecycleInVeff`
  - `Mutant_RenewTtlWithoutShaCheck`

### 4.2 `models/relational/ReuseAndWitnessTrace.als`
- **Signatures & Relations:** `TrustRoot` (`verifier_keys`, `operator_keys`), `SubjectKey`, `Run` (`subjects: some SubjectKey`), `Session` (`current_cut: Int`, `direct_reads: Pin -> Int`, `delegated_reads: Session -> Pin -> Int`), `Obligation` (`def_digest` incorporating `inputs + env_digest + toolchain_digest`, `accept`, `allow_uncontrolled`), `Receipt` (`hermetic: Bool`, `sig_key: lone Key`, `controls_required: Int`), `BreakGlassWaiver`.
- **Checked Assertions (MUST hold up to scope 7):**
  1. `ZeroTrustVerifyRejectsUnsignedAndUnhermetic`: `verify(base, head)` rejects any PR-supplied receipt with `hermetic = False`, `sig_key not in TrustRoot(base).verifier_keys` (absent `--exec`), `env_digest` mismatch, or `controls_required = 0` when `allow_uncontrolled = False`.
  2. `DirectWitnessRequiresPostCutAndExcludesDelegated`: `is_live_direct_witnessed(S, p)` holds iff `(p -> c) in S.direct_reads` with `c >= S.current_cut`; `delegated_reads` never satisfy `is_live_direct_witnessed`.
  3. `BreakGlassWaiverScopedToSingleTree`: A signed `BreakGlassWaiver` unblocks `(gate, base_def_digest, head_tree_1)` without admitting any altered `head_tree_2 != head_tree_1`.
  4. `EmptyAcceptIsUniversalBottom`: `accept = none` denies every modality and receipt configuration.
- **Mandatory Mutant Checks (MUST yield counterexamples):**
  - `Mutant_AcceptUnsignedPrReceiptInVerify`
  - `Mutant_ReuseReceiptAcrossEnvValueDrift`
  - `Mutant_DelegatedSummaryCountsAsDirectRead`
  - `Mutant_PreCutReadSurvivesContextCut`

---

## 5. Boundary 4 — TLA+ / TLC Concurrency & Crash Protocols (`models/protocols/*.tla`)

Run debris (`states/`, `*_TTrace_*`) is never committed; counterexamples live exclusively as failing configs under `models/protocols/mutants/*.cfg` with `\* expect: <InvariantName>`.

### 5.1 `models/protocols/OverlayIndex.tla` (`OverlayIndex.cfg`, Zero `CURRENT` Pointer!)
- **Actors:** `Worktrees` ($1..W$, concurrently advancing distinct `HEAD`s and reading `.tally/`), `Readers` (resolving `HEAD:.tally` tree OID `T` and opening `index-<T>.sqlite` with `SQLITE_OPEN_READONLY` + in-memory $\Delta_{\text{dirty}}$), `Builders` (writing `.tmp-<pid>-<nonce>.sqlite` $\to$ `fsync` $\to$ atomic `rename` to `index-<T>.sqlite` + dir `fsync`), `GcWorker` (retaining `index-<T>.sqlite` for all live worktree `HEAD:.tally` OIDs + recent branch tips, unlinking unreachable snapshots), and `Crash` (power loss discarding un-`fsync`ed state).
- **Safety Properties:**
  - `ZeroReaderStallsAndZeroPointerThrash`: Reader transitions are unconditionally enabled across all $W$ concurrent worktrees with zero shared mutable pointer.
  - `NoTornSnapshotRead`: Every published `index-<T>.sqlite` is completely written and `fsync`ed prior to `rename` visibility.
  - `OverlayEquivalence`: Every completed reader step in worktree $w$ equals a full scan of worktree $w$'s `.tally/` state (`eval_overlay == eval_full`).
  - `GcPreservesAllLiveWorktreeHeads`: `GcWorker` never unlinks `index-<T>.sqlite` while any active worktree `HEAD:.tally == T`.
- **Mandatory Failing Mutants (`models/protocols/mutants/`):**
  - `Overlay_RenameSnapshotBeforeFsync.cfg` (`\* expect: NoTornSnapshotRead`)
  - `Overlay_ReaderIgnoresDirtyDelta.cfg` (`\* expect: OverlayEquivalence`)
  - `Overlay_GcIgnoresSiblingWorktreeHead.cfg` (`\* expect: GcPreservesAllLiveWorktreeHeads`)

### 5.2 `models/protocols/SealCommit.tla` (`SealCommit.cfg`, Paradox-Free Trailers + `refs/tally/seals`)
- **Actors:** `BoxedAgent` (editing $W_{\text{cand}}$, writing `OutboxEntry` to `$TALLY_OUTBOX`, unable to write `.git`/`.tally`), `HermeticGateRunner` (executing over `scope ∪ inputs` RO, recording `(def_digest, pin_sha, hermetic: TRUE)`), `HostSealer` (draining `$TALLY_OUTBOX` strictly as `Reported` $\to$ `flock(seal.lock)` $\to$ parent-tip CAS $\to$ verifying owed `Enforce` receipts match current `scope_sha(W_cand)` $\to$ writing `.tally/blobs/<hunks_sha>.blob` + tree-keyed `RunEvent::Seal` $\to$ committing with trailers $\to$ updating `refs/tally/seals`), `PeerClone` (concurrent Plane-A appends + `git merge`), and `Crash`.
- **Safety Properties:**
  - `NeverPromoteStaleOrForgedTree`: Every sealed commit advancing ref `R` satisfies all diff-owed `policy(base)` `Enforce` obligations at the exact committed `scope_sha` without forged `$TALLY_OUTBOX` escalation.
  - `ParentCasPreventsToctouLostUpdate`: Concurrent ref advances or post-gate `scope` edits (`pin_sha` mismatch) abort `HostSealer` before ref update.
  - `CrashAtomicCommitAndNoSelfHashCycle`: Across arbitrary `Crash` steps, `R` either stays at `old_parent` or points to a commit whose tree contains `.tally/blobs/<hunks_sha>.blob` and `RunEvent::Seal` (with zero self-referential commit-SHA filenames).
  - `PlaneALedgerMergeCommutes`: Merging concurrent Plane-A `.tally/` sets (`blobs/`, `runs/`, immutable `records/` + `events/`) produces zero path collisions and identical `RunStatus`/`RecordLifecycle`/Tarjan-SCC folded standing in either merge order.
- **Mandatory Failing Mutants (`models/protocols/mutants/`):**
  - `Seal_SkipParentCasCheck.cfg` (`\* expect: ParentCasPreventsToctouLostUpdate`)
  - `Seal_PromoteOutboxWithoutReportedDowngrade.cfg` (`\* expect: NeverPromoteStaleOrForgedTree`)
  - `Seal_EvaluatePolicyFromUntrustedHead.cfg` (`\* expect: NeverPromoteStaleOrForgedTree`)

---

## 6. Boundary 5 — Surgical `#[cfg(kani)]`, `libFuzzer` & Crash-Exploring Port Fakes

Strictly scoped to **Ring 1–3 byte/UTF-8/crypto-envelope parsers, canonicalizers, and OS adapters**:

- **Surgical `#[cfg(kani)]` Harnesses (`crates/tally-records` & `crates/tally-host::host_pure`):**
  1. `kani_refined_16kib_event_bounds`: verifies `RunEvent`, `LedgerEvent`, and `OutboxEntry` codecs strictly reject any payload $> 16{,}384$ bytes without arithmetic overflow.
  2. `kani_slice_pin_4way_utf8_span`: verifies 4-way `SlicePin` `[byte_lo, byte_hi)` checking and unique relocation scanning never slice mid-codepoint, panic, or overflow on multi-byte UTF-8 / CRLF inputs.
  3. `kani_path_subject_and_id_canonicalizer`: verifies `RelPath`, `SubjectKey`, `KindSlug`, and `JudgmentId` reject `..`, NUL, leading `/`, and non-canonical separators bijectively.
  4. `kani_cite_and_trailer_scanner`: verifies inline `⟦cite …⟧` and `Tally-*` commit trailer parsers terminate without OOB or panic on arbitrary malformed UTF-8 sequences.
  5. `kani_o_append_telemetry_and_sig_envelope`: verifies `HookEventRow` serialization is strictly $\le 4{,}096$ bytes (`PIPE_BUF`) with zero embedded `\n`, and Ed25519 / `SSHSIG` envelope framing rejects malformed lengths cleanly.
- **`cargo fuzz` Targets (`fuzz/fuzz_targets/`):**
  `fuzz_schema_and_trust_toml`, `fuzz_judgment_markdown`, `fuzz_run_and_ledger_event_json`, `fuzz_jsonl_wire`, `fuzz_unified_diff_hunks`.
- **Crash-Exploring Fakes & Shared OS Conformance (`crates/tally-engine::port::fakes`):**
  `MemFs::explore_cuts` replays every uncommitted write prefix across `fsync` barriers for `IndexPublishTx`, `SealTx`, `SandboxTx` (`$TALLY_OUTBOX` drain), and `.tally/blobs/` CAS writes, paired with shared `(MemFs, FakeGit)` vs `(RealFs, RealGix)` conformance tests.

---

## 7. Boundary 6 — Two-Phase Completeness & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)

1. **Phase 1 — Pure Typed-Morphism BFS & 14-Command Irredundancy (`crates/tally-basis-tests/tests/basis.rs`, `effects = []`):**
   - Embeds `docs/basis/tools.toml` and `docs/basis/tasks.toml` via `include_str!`.
   - Verifies all **33 domain-outcome workflows (`T01–T33`)** resolve in $k \le 3$ under **C1–C5**, rejects untyped carriers (`"None"`, `"Any"`, `"SchemaJSON"`, `""`), scans `tasks.toml` to forbid domain/org nouns and circular `tally --flag` problem definitions, and proves **14-command deletion irredundancy**.
2. **Phase 2 — 1-to-1 Real-Binary Behavioral Verification (`crates/tally/tests/e2e_basis.rs` + `scripts/check_basis_e2e.py`):**
   - `scripts/check_basis_e2e.py` (run in `local_ci.py test`) statically verifies that every task `T01..T33` marked `expect_pass = true` at the current milestone has a matching behavioral E2E test (`// basis: Txx`) in `e2e_basis.rs` executing the compiled `tally` binary against real sandboxed repositories and asserting the domain postcondition.
