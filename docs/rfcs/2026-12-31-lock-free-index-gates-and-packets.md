# RFC 3: Lock-Free Overlay Index, Offline Multi-Repo Ingest/Staleness, Unified Boundary Gates, Trace Witness & Budgeted Packets

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M2`, `W1–W6`, `W8`
- **Basis Tasks Closed:** `T02–T25`, `T33`

---

## 1. Lock-Free Read-Never-Writes Overlay Index (`I(HEAD) ⊕ Δ_dirty`, Axiom W4, C3 `< 15 ms`)

### 1.1 Snapshot & Atomic Pointer Protocol (`OverlayIndex.tla`)
- **Immutable snapshot files:** `.git/tally/indexes/index-<head_tally_tree_sha>.sqlite`.
- **Linear publication transaction (`#[tauten::must_finish] IndexPublishTx`):** Writes new snapshot to `.git/tally/indexes/.tmp-<pid>-<nonce>.sqlite`, invokes `fsync` on the file, atomically publishes `index-<tree_sha>.sqlite`, writes temp pointer `.CURRENT.tmp`, `fsync`s, and atomically `rename(2)`s over `.git/tally/indexes/CURRENT` + directory `fsync`.
- **Read-Never-Writes Invariant:**
  - Read verbs (`find`, `stale`, `impact`, `why`, `packet`, `gate status`, `gate telemetry`, `run list`, `run show`, `witness status`, `verify`, `doctor`) take **only** read-only ports (`FsRead`, `GitRead`, `IndexRead`, `Clock`) — enforced by Rust types and Tauten `TAU-E001`.
  - `IndexRead` opens SQLite snapshots strictly with `SQLITE_OPEN_READONLY | SQLITE_OPEN_NOFOLLOW` and `PRAGMA query_only = ON` — **zero WAL creation, zero shm locks, zero `SQLITE_BUSY` stalls**.
  - `tally-engine` computes the small dirty diff $\Delta_{\text{dirty}}$ under `.tally/` relative to the snapshot's `head_tally_tree_sha` and merges `I(HEAD) ⊕ Δ_dirty` in memory via Ring 0's commutative fold (`eval_overlay(I(HEAD), Δ_dirty, q) == eval_full(W, q)`).
- **SQLite materialized tables:** `judgments`, `judgments_fts` (BM25), `judgments_trigram` (`tokenize='trigram'`), `pins`, `links`, `subjects`, `obligations`, and `receipts` indexed by `(gate_id, def_digest, pin_sha)` and `subject_key`.

---

## 2. Offline Multi-Repo Staleness (`GIT_NO_LAZY_FETCH=1`) & `tally ingest` (`T07–T09`, `T11`, Axiom W1)

### 2.1 Promisor-Safe Offline Multi-Repo Pin Resolution
- `.tally/config.toml` allows mounting local sibling repositories by alias (`[repos] spec_repo = "../spec-repo"`).
- Every `GitRead` lookup across `self` and mounted repositories executes strictly against local ODBs with **`GIT_NO_LAZY_FETCH=1`** (and `gix` local-only object resolution) — `tally` holds **zero `"net"` authority** and never triggers background promisor fetches.
- If a partial/promisor clone lacks a pinned blob or tree locally, `GitRead` reports `PromisorMissing`, which Ring 0 maps to `Tri::Unknown` (never false `Fresh` and never crashing offline).

### 2.2 `tally ingest` & $O(1)$ `ConfirmedNotModified` Renewal
- **Byte ingestion (`T07`, `T08`):** `reel out -1 | tally ingest --uri reel://last [--ttl 86400s] [--jsonl]` hashes stdin bytes (`sha256`), stores raw payload in `$XDG_STATE_HOME/tally/spool/sha256/<ab>/<sha256>.log`, writes compact metadata `.tally/snapshots/<sha256>.meta.json` (`uri`, `h_sha256`, `byte_len`, `t_obs_ms`, `ttl_ms`), and emits `SnapshotMetaRow` JSONL ready to pipe straight into `tally record --stdin-pin` or `tally record --couple`.
- **$O(1)$ SHA-verified TTL renewal (`T09`):** When an external script verifies via ETag / HTTP 304 / checksum check that an upstream artifact's SHA-256 is unchanged, `tally ingest --confirm-unchanged --uri <uri> --sha256 <hex>` records a `ConfirmedNotModified` timestamp in `.tally/snapshots/<sha256>.meta.json` without rewriting a single citing `Judgment`! By `confirmed_not_modified_renews_iff_sha_eq`, renewal succeeds **iff** `--sha256` equals the pinned `h_sha256`.

---

## 3. Unified Boundary `Obligation` Runner, Two-Level Reuse & 4-State Soak Telemetry (`T18–T25`)

### 3.1 Unified `Obligation` Schema (`.tally/gates/<id>.toml`)

```toml
schema = "tally.obligation.v1"
id = "rust-unit-tests"
description = "Run workspace unit tests on modified Rust sources"
boundary = "seal"                               # "mutate" | "seal" | "egress"
mode = "enforce"                                # "audit" | "enforce"
scope = ["crates/**/*.rs", "Cargo.toml", "Cargo.lock"]
inputs = ["tauten.v2.toml", ".cargo/config.toml"]
accept = ["mechanical", "human_attested"]       # [] = unconditional prohibition (bottom)

[verifier]
argv = ["cargo", "test", "--workspace", "--locked"]
env_allow = ["PATH", "CARGO_HOME", "RUSTUP_HOME"]
timeout_ms = 300000
ttl_ms = 0

[[controls]]
id = "planted-assertion-failure"
fixture = ".tally/gates/controls/rust-test-fail.patch"
expect_exit = "nonzero"

[soak]
min_matched = 25
min_days = 7
```

### 3.2 `argv`-Pinned Execution, XDG Spool & Isolated Negative Controls (`T20`, `T21`)
- `tally gate run <id>` computes `def_digest = sha256(canonical(obligation.toml) || Tree ↾ inputs)`, `argv_sha256`, and `pin_sha = tree_scope_sha(W ↾ scope)`.
- Spawns `verifier.argv` with `env_allow` and `timeout_ms`; streams raw stdout/stderr to `$XDG_STATE_HOME/tally/spool/sha256/` and writes a `<= 16 KiB` refined `RunEvent::Receipt` referencing `stdout_sha256` and `stderr_sha256`.
- Executes `[[controls]]` in isolated ephemeral scratch trees under `.git/tally/scratch/` (cached by `(def_digest, fixture_sha)`). Any control exiting `0` sets `passed_vacuously > 0`, forcing `Tri::No` (`TALLY_E0304 vacuous-gate-control`).

### 3.3 Two-Level Reuse & Outside-Box `HumanAttested` Sign-Off (`T22`, `T24`)
- **Level 1 (`SubjectKey`):** Active/dormant runs and relevant `Negative` judgments are indexed and auto-selected by intersecting `SubjectKey`s with dirty/queried paths.
- **Level 2 (`(gate_id, def_digest, pin_sha)`):** Across sibling worktrees and post-merge trees, any `RunEvent::Receipt` matching `(gate_id, def_digest, pin_sha)` satisfies the obligation in $O(1)$ without re-running `argv`.
- **Discrete modality check (`T23`, `T24`):** `tally gate attest` / `tally gate waive` require `--by <human> --reason "..."`, fail closed inside `tally box`, produce `Modality::HumanAttested`, and are rejected whenever `accept` excludes `"human_attested"` (or when `accept = []`, unconditional prohibition $\bot$).

### 3.4 Trace-Backed `tally witness`, `SubagentStop` Merge & `Cut(k)` (`T03`, `T18`)
- `tally witness record` (invoked automatically by `PostToolUse` / `SubagentStop` hooks or explicitly from pipes) records `(pin_digest, path_or_uri, span, turn_index)` into `$XDG_STATE_HOME/tally/traces/<repo_id>/<session_id>.jsonl`.
- On `SubagentStop`, child session trace digests merge monotonically into the parent session trace (`Alloy: ReuseAndWitnessTrace.als`).
- `tally witness verify` enforces `cited_was_witnessed_in_trace` before admitting `Modality::Witnessed` judgments or `Boundary::Mutate` read-before-edit obligations.
- `tally witness cut [--turn <k>]` advances the ephemeral compaction watermark (`cut_never_turns_durable`).

### 3.5 4-State Sensor Telemetry & Evidence-Gated Soak Promotion (`T25`)
- Every boundary evaluation appends a `<= 4096`-byte `#[tauten::persisted] HookEventRow` (`obligation_id`, `boundary`, `mode`, `outcome ∈ {Unmatched, MatchedAllow, MatchedDeny{enforced}, EvalError}`, `timestamp_ms`) via atomic `O_APPEND` to `$XDG_STATE_HOME/tally/telemetry/<repo_id>/<YYYY-MM>.jsonl`.
- `tally gate telemetry [<id>] --jsonl` aggregates per-obligation 4-state counts and distinct active days.
- `tally gate promote <id>` edits `mode = "audit"` $\to$ `mode = "enforce"` **iff** `tri_account::can_promote_soak` passes (`matched >= min_matched ∧ distinct_days >= min_days ∧ eval_errors == 0`), refusing vacuous `Unmatched`-only rules (`TALLY_E0308 soak-insufficient`).

---

## 4. Budget-Monotone Handover Projector ($\pi_W$, `tally packet`, `T02–T04`, `T15`, Axiom W6)

`tally packet [--run <id> | --subject <key>... | --stdin-jsonl] [--paths <glob>...] --budget <bytes> [--jsonl]`:
1. Evaluates live 2D witness verdicts and transitive citation standing at current `(W, t)` before packing.
2. Packs items via Ring 0 `packet_provenance::project_packet` in strict tier dominance:
   - **Required Tier 1:** Active/auto-matched run goal & `subjects`.
   - **Required Tier 2:** Active `UnconditionedWrite` taints + owed/failed/stale `Enforce` obligations.
   - **Required Tier 3:** Stale or superseded `Active` judgments intersecting `subjects` / dirty paths.
   - **Required Tier 4:** `Negative` judgments (*"tried X, failed because Y"*) intersecting `subjects` / dirty paths.
   - **Optional Tier 5:** Fresh `Active` judgments, `Audit`-mode advisories, and latest checkpoint summary.
3. Enforces `used_bytes <= budget_bytes` and `complete == (omitted_required == 0)`, surfacing `[INCOMPLETE: N required obligations omitted; raise --budget]` whenever `complete == false`.
4. Accepts `RunStateRow` on `--stdin-jsonl` for `tally run list --active --jsonl | stride pick --jsonl | tally packet --stdin-jsonl` ($k = 3$, zero `jq`).

---

## 5. Unified Lifecycle Garbage Collection (`tally gc`, `T33`, Meta-Axiom M2)

`tally gc [--dry-run] [--older-than <days>] [--prune-abandoned] [--jsonl]` governs every local cache and spool directory:
1. **`.git/tally/indexes/`:** Retains `CURRENT` + $N$ most recent snapshots (default `N = 2`), checked against `OverlayIndex.tla` safety.
2. **`.git/tally/scratch/` & candidate worktrees:** Reclaims orphaned scratch directories only after verifying owning `(pid, start_ticks)` is dead.
3. **`$XDG_STATE_HOME/tally/{spool,telemetry,traces}/`:** Prunes unreferenced spool blobs and expired telemetry/trace windows older than `--older-than` while preserving spool blobs referenced by active/open runs.
4. **Opt-in `--prune-abandoned`:** Compacts unreferenced `Abandoned` runs older than `--older-than`, **never** deleting any run referenced by a `RunEvent::Seal` commit or an `Active` judgment.
