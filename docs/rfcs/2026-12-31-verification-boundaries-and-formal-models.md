# RFC 5: Non-Overlapping Formal Verification Matrix & Executable Model Specifications

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Component Contracts:** [RFC 2](2026-12-31-kernel-calculi-and-records.md), [RFC 3](2026-12-31-lock-free-index-gates-and-packets.md), [RFC 4](2026-12-31-box-seal-verify-and-bridges.md)
- **Axioms Enforced:** `M1`, `M2`, `M3`, `W1–W8`

---

## 1. The Zero-Overlap Principle

Verification collapses into theater when two tools duplicate easy checks while leaving cross-entity graphs, multi-process crashes, or byte parsers unverified—or when assertions hold vacuously because no mutant tests them.

`tally` assigns **exactly one authoritative machine-checked verifier per failure class**, and every verifier carries a mandatory **non-vacuity / mutation calibration gate**:

| # | Verifier | Exact Failure Class Owned | Non-Vacuity / Calibration Proof | CI Gate Budget |
| :--- | :--- | :--- | :--- | :---: |
| **1** | **Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []`), workspace-wide **zero `"net"`**, inward ring DAG, startup capability minting, `tauten-persisted.lock`, linear `#[tauten::must_finish]`, `#[tauten::refined]`, `[structure]` ceilings | Zero ratchets/baselines + non-workspace `tests/tauten-planted/` triggering exact rule IDs | `< 30 s` (`test`) |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional correctness of all **5 Ring-0 `tally-kernel` calculi** directly over extracted shipped Rust | Zero `sorry`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` | **`< 2 min`** (`proofs`) |
| **3** | **Alloy 6 (`models/relational/*.als`)** | Bounded higher-order relational invariants over multi-entity graphs (open schemas, typed `links`, citation cycles, `ProductPin` coupling, two-level reuse, `SubagentStop` witness trace DAGs) | Every `check` assertion passes at bound **and** every planted `Mutant_*` command produces a counterexample instance | `< 30 s` (`model`) |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process OS concurrency, lock ordering, and mid-flight power-loss crash interleavings (`OverlayIndex.tla`, `SealCommit.tla`) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its declared `\* expect:` property | `< 45 s` (`model`) |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise Ring 1–3 boundary parsers (`schema.toml`, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`, UTF-8 `SlicePin`, `-U0` diff hunks, JSONL codecs) + Ring 2/3 `MemFs::explore_cuts` crash parity | Bounded Kani proofs pass + fuzz smoke corpus + shared `MemFs`/`RealFs` conformance suite | `< 60 s` (`test`) |
| **6** | **Executable Basis Gate (`tests/basis.rs`)** | Workflow reachability across `T01–T33` at $k \le 3$ (Collet C1–C5) + 14-command deletion irredundancy | Pure `effects = []` compile-time BFS; `33/33` PASS; removing any owned command breaks $\ge 1$ task | `< 2 s` (`test`) |

---

## 2. Boundary 1 — Tauten v2.11 Zero-Ratchet Contract (`tauten.v2.toml`)

- **Ring Effect Locks & Zero Network:**
  - `tally_kernel`: `effects = []`, `allowed_deps = []`, `external_deps = []`
  - `tally_records`: `effects = []`, `allowed_deps = ["tally_kernel"]`
  - `tally_engine`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records"]`
  - `host_pure`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records", "tally_engine"]`
  - `tally_host`: `effects = ["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**)
  - `tally_cli`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records", "tally_engine"]`
  - `tally` (wiring binary): `effects = ["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**)
  - `tally_basis_tests`: `effects = []`
- **Global Policies:**
  - `[dependencies_policy] deny = ["openssl", "openssl-sys", "native-tls", "reqwest", "ureq", "hyper", "curl"]` (compile-time & MIR guarantee of static `musl` + zero HTTP stack).
  - `[modules] require_component_coverage = true` (`TAU-M002`, `TAU-M003`, `TAU-M004`, `TAU-M005`).
  - `[startup] enabled = true`, `strict_ambient = true`, `deny_test_mocks_in_prod = true` (`TAU-S050`, `TAU-S051`).
  - `[persisted] lock_file = "tauten-persisted.lock"`, `require_boundary_annotations = true` (`TAU-P001`, `TAU-P002`) locking every `.tally/` record, `RunEvent`, `HookEventRow`, `--jsonl` wire struct, and `ColletLocV1`.
  - `[protocol] deny_join_handle_drop = true`, `deny_extern_c_unwind = true`, plus `#[tauten::must_finish]` (`TAU-R006`) on `IndexPublishTx`, `SealTx`, and `SandboxTx`.
  - `#[tauten::refined(byte_len <= 16384, serde)]` enforcing the 16 KiB `RunEvent` ceiling at deserialization and serialization boundaries.
  - `[structure]` ceilings (`max_cognitive_complexity = 20`, `max_nesting_depth = 4`, `max_file_prod_sloc = 500`, `deny_panics = true`, `deny_indexing = true`, `allow_expect = false`) with **zero ratchet files**.
- **Planted Meta-Test (`tests/tauten-planted/`):** Standalone non-workspace fixture planting violations of `TAU-E001` (direct & transitive, including a planted `"net"` socket attempt!), `TAU-M002`, `TAU-M004`, `TAU-M005`, `TAU-P002`, `TAU-R006`, `TAU-A020`, and `TAU-U003`; `scripts/tauten_planted.py` asserts `cargo-tauten check` reports every planted rule ID.

---

## 3. Boundary 2 — Lean 4 Unbounded Kernel Proofs (`proofs/`, `< 2 min`)

`cargo tauten proofs` extracts `crates/tally-kernel` via Charon + Aeneas (`split = "module"`) into `proofs/Extracted/`, builds `proofs/Kernel/*.lean`, verifies `#print axioms` $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$, and runs single-session in-Lean mutation calibration (`Tauten.Calibrate` `runCalibrationMulti` in `proofs/Audit.lean`, requiring `failures = 0`):

| Calculus (`proofs/Kernel/`) | Required Calibrated Theorems | Axioms Discharged |
| :--- | :--- | :--- |
| **`TriAccount.lean`** | `no_absorbs`, `yes_iff_complete_and_controls_refused`, `unknown_never_admits`, `unmatched_never_satisfies_soak` | `W3` |
| **`Witness.lean`** | `changed_or_coupled_drift_withdraws_yes`, `confirmed_not_modified_renews_iff_sha_eq`, `product_pin_homomorphism`, `unique_span_relocates_deterministically` | `W1` |
| **`Judgment.lean`** | `transitive_rot_propagates`, `modality_immutable`, `settled_invariant_under_agent_ops`, `abandon_unconditional`, `run_never_keyless`, `event_fold_commutative_and_idempotent` | `W1`, `W2`, `W4`, `W8` |
| **`Admission.lean`** | `admit_effect_iff`, `more_obligations_never_admit_more`, `cited_was_witnessed_in_trace`, `cut_never_turns_durable`, `stratified_no_deadlock` | `W2`, `W3`, `W5` |
| **`PacketProvenance.lean`** | `packet_respects_budget`, `required_strictly_dominates_optional`, `admit_seal_sound`, `box_plan_never_grants_writable_git_or_tally`, `why_unsealed_returns_unrecorded` | `W5`, `W6`, `W7` |

**Proof-time discipline (`< 2 min` hard gate):** Keep `crates/tally-kernel` $\approx 3{,}950$ SLOC, represent DAGs as flat index slices rather than recursive heap allocations, and **prove checkers, not concrete config tables**.

---

## 4. Boundary 3 — Alloy 6 Bounded Relational Models (`models/relational/*.als`)

Alloy 6 checks multi-entity graph invariants across arbitrary open schemas and session trees before and alongside Rust implementation. Every model includes **non-vacuity mutant assertions** that `scripts/check_models.sh` verifies **must produce a counterexample**:

### 4.1 `models/relational/JudgmentSchemaAndCitations.als`
- **Signatures & Relations:** `SchemaKind`, `LinkType` (`acyclic: Bool`), `Judgment` (`kind`, `modality`, `lifecycle`, `pins: set Pin`, `links: LinkType -> Judgment`), `Pin` (`SlicePin | TreePin | RecordPin | BlobPin | ProductPin`), `RepoSnapshot` (including `PromisorMissing` objects and `ConfirmedNotModified` observations).
- **Checked Assertions (MUST hold with 0 counterexamples up to scope 7):**
  1. `CitationCycleNeverYieldsYes`: Any directed cycle in `RecordPin` + `links` evaluates every cycle-dependent `Judgment` to `Unknown` (or `No` if a `No` input absorbs), never `Yes`.
  2. `ProductPinCouplingSound`: Drift or TTL expiry in *either* leaf of nested `ProductPin` trees withdraws `Yes` from all citing judgments transitively.
  3. `DiscreteModalityNoPromotion`: No valid schema link or supersession edge elevates `Reported` or `Witnessed` standing into `Mechanical` or `HumanAttested` without an authentic verifier receipt or human attestation event.
  4. `ConfirmedRenewalRequiresDigestMatch`: A `ConfirmedNotModified` renewal extends TTL iff `observed_sha == pinned_sha`.
- **Mandatory Mutant Checks (MUST yield counterexamples):**
  - `Mutant_AllowCycleOptimisticYes`
  - `Mutant_IgnoreProductPinRightBranch`
  - `Mutant_RenewTtlWithoutShaCheck`

### 4.2 `models/relational/ReuseAndWitnessTrace.als`
- **Signatures & Relations:** `SubjectKey`, `Worktree`, `Run` (`subjects: some SubjectKey`, `events: set RunEvent`), `Session` (`parent: lone Session`, `stopped_merged: Bool`, `observed_pins: set Pin`, `cut_turn: Int`), `Obligation` (`boundary`, `accept: set Modality`, `def_digest`), `Receipt` (`gate`, `def_digest`, `pin_sha`, `controls_refused`).
- **Checked Assertions (MUST hold up to scope 7):**
  1. `TwoLevelReceiptReuseSound`: A receipt reused in merged worktree $W_M$ admits obligation $O$ only when `O.def_digest == R.def_digest` and `scope_sha(W_M, O.scope) == R.pin_sha` and all controls refused.
  2. `SubagentWitnessTraceNoLaundering`: `Witnessed` citation of $\pi$ in session $S$ holds iff $\pi$ was observed directly in $S$ or in a completed child $C \in S.\text{merged\_children}$ (`SubagentStop`); unstopped or sibling-unrelated traces never leak witness authority.
  3. `CutNeverCreatesDurableStanding`: Any `Cut(k)` step strictly shrinks ephemeral live-window visibility while leaving durable `Active` judgments and receipts identical.
  4. `EmptyAcceptIsUniversalBottom`: An obligation with `accept = none` denies every session, modality, and receipt configuration.
- **Mandatory Mutant Checks (MUST yield counterexamples):**
  - `Mutant_ReuseReceiptAcrossInputConfigDrift`
  - `Mutant_AdmitUnmergedSiblingSubagentTrace`
  - `Mutant_CutPromotesTraceToDurableJudgment`

---

## 5. Boundary 4 — TLA+ / TLC Concurrency & Crash Protocols (`models/protocols/*.tla`)

TLC verifies OS multi-process interleavings and power-loss crash recovery that sit outside pure single-step Ring-0 functions. Run debris (`states/`, `*_TTrace_*`) is never committed; counterexamples live exclusively as failing configs under `models/protocols/mutants/*.cfg` with `\* expect: <InvariantName>`.

### 5.1 `models/protocols/OverlayIndex.tla` (`OverlayIndex.cfg`)
- **Actors:** `Readers` ($1..R$, lock-free `SQLITE_OPEN_READONLY` + in-memory $\Delta_{\text{dirty}}$ scan), `Builder` (temp SQLite write $\to$ `fsync` $\to$ publish `index-<sha>.sqlite` $\to$ temp `CURRENT` $\to$ `fsync` $\to$ atomic `rename` `CURRENT`), `Mutators` (concurrent `.tally/` file writes & `HEAD` advances), `GcWorker` (`tally gc` pruning old snapshots while preserving `CURRENT` + open FD/retention window), and `Crash` (non-deterministic power loss discarding un-`fsync`ed writes).
- **Safety & Liveness Properties:**
  - `ZeroReaderStalls`: Reader transitions are unconditionally enabled regardless of `Builder`, `Mutators`, or `GcWorker` state.
  - `NoTornSnapshotRead`: Every snapshot reachable via `CURRENT` is completely written and `fsync`ed prior to pointer visibility.
  - `OverlayEquivalence`: Every completed non-crashed reader step observes a ledger state equal to a valid linearization of `.tally/` writes (`eval_overlay == eval_full`).
  - `GcPreservesCurrentAndRetained`: `GcWorker` never unlinks the `CURRENT`-pointed snapshot.
- **Mandatory Failing Mutants (`models/protocols/mutants/`):**
  - `Overlay_RenameCurrentBeforeFsync.cfg` (`\* expect: NoTornSnapshotRead`)
  - `Overlay_ReaderIgnoresDirtyDelta.cfg` (`\* expect: OverlayEquivalence`)
  - `Overlay_GcUnlinksCurrentOnRace.cfg` (`\* expect: GcPreservesCurrentAndRetained`)

### 5.2 `models/protocols/SealCommit.tla` (`SealCommit.cfg`)
- **Actors:** `BoxedAgent` (mutating $W_{\text{cand}}$, unable to write `.git`/`.tally`), `OutOfBandShell` (mutating primary tree, triggering `PostToolUse` `UnconditionedWrite` taint), `GateRunner` (recording `(def_digest, pin_sha)` receipts), `HostSealer` (`flock(seal.lock)` $\to$ parent-tip CAS check $\to$ taint == 0 check $\to$ owed `Enforce` receipts match current `Tree_cand` $\to$ write `RunEvent::Seal` $\to$ advance ref), `PeerClone` (concurrent `.tally/` run/judgment edits + `git merge`), and `Crash` (power loss at any step).
- **Safety Properties:**
  - `NeverPromoteTaintedOrStaleTree`: Every commit advancing target ref `R` has `taint == Clean` and valid matching `pin_sha` receipts for all diff-owed `Enforce` obligations at the exact committed tree.
  - `ParentCasPreventsToctouLostUpdate`: Concurrent ref advances or post-gate file edits always cause `HostSealer` to abort cleanly before ref update.
  - `CrashAtomicRefAndSealEvent`: Across arbitrary `Crash` steps, target ref `R` either stays at `old_parent` or points to a self-contained commit containing its matching `RunEvent::Seal`.
  - `DualCloneLedgerMergeCommutes`: Merging `PeerClone` and local `.tally/` sets produces zero path collisions and identical folded standing in either merge order.
- **Mandatory Failing Mutants (`models/protocols/mutants/`):**
  - `Seal_SkipParentCasCheck.cfg` (`\* expect: ParentCasPreventsToctouLostUpdate`)
  - `Seal_AllowUnresolvedDirtyTaint.cfg` (`\* expect: NeverPromoteTaintedOrStaleTree`)
  - `Seal_EvaluatePolicyFromUntrustedHead.cfg` (`\* expect: NeverPromoteTaintedOrStaleTree`)

---

## 6. Boundary 5 — Surgical `#[cfg(kani)]`, `libFuzzer` & Crash-Exploring Port Fakes

Strictly scoped to **Ring 1–3 byte/UTF-8 parsers, canonicalizers, and OS adapters** (never duplicating Ring-0 Lean theorems):

- **Surgical `#[cfg(kani)]` Harnesses (`crates/tally-records` & `crates/tally-host::host_pure`):**
  1. `kani_run_event_refined_bound`: verifies `RunEvent` encoder/decoder strictly rejects any payload $> 16{,}384$ bytes without arithmetic overflow.
  2. `kani_slice_pin_utf8_span`: verifies `SlicePin` line/byte span extraction never slices mid-codepoint, panics, or overflows on multi-byte UTF-8 / CRLF inputs.
  3. `kani_path_and_id_canonicalizer`: verifies `RelPath`, `KindSlug`, and path-determined `JudgmentId` reject `..`, NUL, leading `/`, and non-canonical separators bijectively.
  4. `kani_cite_token_scanner`: verifies inline `⟦cite …⟧` parser terminates without OOB or panic on arbitrary nested/malformed UTF-8 delimiter sequences.
  5. `kani_o_append_telemetry_frame`: verifies `HookEventRow` single-line serialization is strictly $\le 4{,}096$ bytes (`PIPE_BUF`) with zero embedded `\n`.
- **`cargo fuzz` Targets (`fuzz/fuzz_targets/`):**
  - `fuzz_schema_toml` (`.tally/schema.toml` & `.tally/gates/*.toml`)
  - `fuzz_judgment_markdown` (frontmatter + body + `⟦cite …⟧` + typed `links`)
  - `fuzz_run_event_json` (`<= 16 KiB` `RunEvent` codecs)
  - `fuzz_jsonl_wire` (round-trip & zero-array-envelope invariants for all `--jsonl` rows & `ColletLocV1`)
  - `fuzz_unified_diff_hunks` (`-U0` unified diff hunk SHA-256 provenance parser)
- **Crash-Exploring Fakes & Shared OS Conformance (`crates/tally-engine::port::fakes`):**
  - `MemFs::explore_cuts` exhaustively replays every prefix subset of uncommitted writes across `fsync` barriers for `IndexPublishTx`, `SealTx`, and `tally record`/`tally gc`.
  - Shared conformance test suites execute identically against `(MemFs, FakeGit, FakeSqlite)` and `(RealFs, RealGix, RealRusqlite)`.

---

## 7. Boundary 6 — Executable Completeness & Irredundancy Gate (`tests/basis.rs`)

- Located in `crates/tally-basis-tests/tests/basis.rs`, locked to `effects = []` in `tauten.v2.toml` by embedding `docs/basis/tools.toml` and `docs/basis/tasks.toml` via `include_str!`.
- Runs shortest-path typed-morphism BFS over all **33 universal workflows (`T01–T33`)** at $k \le 3$ under closures **C1–C5**, rejecting forbidden untyped carriers (`"None"`, `"Any"`, `"SchemaJSON"`, `""`) and scanning `tasks.toml` to reject forbidden domain/org nouns mechanically.
- Executes **14-command deletion irredundancy**: removes each of the 14 owned `tally` command groups one by one and asserts that $\ge 1$ task in `T01–T33` drops from `PASS` to `FAIL`.
