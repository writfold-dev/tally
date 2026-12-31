# RFC: Lock-Free Overlay Index, Scope-Pinned Mechanical Gates, Evidence Reuse, Budgeted Packets & Unified GC

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [2026-12-31-model-and-completeness-basis.md](2026-12-31-model-and-completeness-basis.md)
- **Axioms Enforced:** `M2`, `W1`, `W2`, `W3`, `W4`, `W6`
- **Basis Tasks Closed:** `T01`, `T02`, `T03`, `T07`, `T08`, `T10`, `T11`, `T12`, `T13`, `T14`, `T15`, `T20`, `T21`, `T22`, `T23`, `T24`

---

## 1. Lock-Free Read-Never-Writes Overlay Index (Axiom W4, C3 `< 15 ms`)

### 1.1 The Problem This Eliminates
Any architecture where read queries (`stale`, `find`, `packet`, `hook` pre-tool checks) acquire an exclusive SQLite write lock to "refresh the index first" collapses under parallel subagents and multi-worktree sessions (causing lock timeouts and undecided hook failures).

### 1.2 Architecture: `index(HEAD) ⊕ Δ_dirty`
- **Derived local cache location:** `.git/tally/indexes/index-<head_tally_tree_sha>.sqlite`, published atomically via temp file + `fsync` + `rename` and referenced by an atomic pointer file `.git/tally/indexes/CURRENT`.
- **SQLite schema (rebuilt strictly from Git tree, zero authoritative state):**
  - `claims` table (`id`, `sort`, `kind`, `state`, `grade`, `path`, `blob_sha`, `title`, `body`)
  - `claims_fts` (`FTS5` BM25 lexical index over `title`, `body`, `id`, `tags`)
  - `claims_trigram` (`FTS5 tokenize='trigram'` for typo-tolerant / identifier substring lookup)
  - `pins` table (`record_id`, `pin_kind`, `target_path`, `line_start`, `line_end`, `blob_sha`, `span_sha`, `scope_hash`)
  - `run_events` & `receipts` materialized tables indexed by `(gate_id, def_digest, tree_scope_sha)` for $O(1)$ cross-worktree receipt lookup.
- **Read-Never-Writes Invariant:**
  - Read verbs (`list`, `find`, `stale`, `impact`, `why`, `packet`, `gate status`, `run list`, `verify`) depend **only** on `FsRead`, `GitRead`, and `IndexRead` ports (enforced by Rust's type system and Tauten `TAU-E001`).
  - `IndexRead` opens the snapshot SQLite file strictly with `SQLITE_OPEN_READONLY | SQLITE_OPEN_NOFOLLOW` and `PRAGMA query_only = ON` — **zero writes, zero WAL creation, zero write locks**.
  - At query time, Ring 2 (`tally-engine`) asks `GitRead` for the small dirty diff $\Delta_{\text{dirty}}$ under `.tally/` relative to the snapshot's `head_tally_tree_sha`, parses only changed/added `.tally/` files in memory, and merges `index(HEAD) ⊕ Δ_dirty` via Ring 0's deterministic fold.
  - If no snapshot exists for `HEAD` yet (fresh clone), readers evaluate directly over the in-memory scan of `.tally/` without blocking or writing; write commands (`cite`, `gate run`, `run`, `seal`) or explicit `tally index refresh` atomically publish the new immutable snapshot.
- **Verification (Axiom W4):** Property tests prove `eval_overlay(index(HEAD), dirty, q) == eval_full_scan(W, q)` across arbitrary dirty additions, edits, and deletions, and a 16-thread concurrent reader + writer stress test verifies **zero `SQLITE_BUSY` failures** and warm query latency **< 15 ms**.

---

## 2. Scope-Pinned Mechanical Gates, Native Negative Controls & Evidence Reuse (Axioms W1, W2, W3)

### 2.1 Gate Schema (`.tally/gates/<id>.toml`)

```toml
schema = "tally.gate.v1"
id = "rust-test"
description = "Run unit tests for modified Rust crates"
argv = ["cargo", "test", "--workspace", "--locked"]
scope = ["crates/**/*.rs", "Cargo.toml", "Cargo.lock"]
inputs = ["tauten.v2.toml", ".cargo/config.toml"]
env_allow = ["PATH", "CARGO_HOME", "RUSTUP_HOME"]
accept = ["verified", "attested"]
timeout_ms = 300000
ttl_ms = 0

[[controls]]
id = "planted-failure"
description = "Verify test runner exits non-zero on a planted assertion failure"
fixture = ".tally/gates/controls/rust-test-fail.patch"
expect_exit = "nonzero"
```

- **Definition Digest ($d_g$):** `sha256(canonical(gate.toml) || Tree ↾ inputs)`. Editing a gate command, timeout, controls list, or input config changes $d_g$ and immediately invalidates all prior receipts (`pin_moved_denies`, Axiom W2).
- **Scope Digest ($\pi_{\text{scope}}$):** `TreePin(head, scope, sha256(sorted (path, blob_sha) for path in W matching scope))`.

### 2.2 Native Negative Controls (`T14`, Axiom W3, Adversary A7)
- A gate declaring `[[controls]]` cannot produce a `Tri::Yes` receipt unless its negative controls are verified:
  - `tally gate run <id>` applies each control fixture in an isolated ephemeral copy/worktree (never mutating the user's working tree!), runs `argv`, and records `controls_required`, `controls_refused`, `controls_passed_vacuously`, and `controls_errored`.
  - If **any** negative control exits `0` (`passed_vacuously > 0`), Ring 0 (`account::fold_universe`) forces the receipt verdict to `Tri::No` with diagnostic `TALLY_E0304 (vacuous-gate-control)`.
  - Control checks are content-pinned to `def_digest` + control fixture sha, so they are cached across runs while the gate script & fixture bytes remain identical, and automatically re-run the moment either changes.

### 2.3 Cross-Worktree & Post-Merge Evidence Reuse (`T15`, Axiom W1)
- When parallel subagents work in sibling worktrees on disjoint paths (e.g., Agent A touches `crates/tally-kernel/` and passes gate `kernel-proofs`; Agent B touches `crates/tally-cli/` and passes gate `cli-tests`), merging both branches unions their `.tally/runs/.../receipt-*.json` files cleanly (Axiom W4).
- When evaluating gate standing on the merged tree $T_{\text{merged}}$, Ring 0 (`evidence::select_deciding`) matches receipts by `(gate_id, def_digest, tree_scope_sha(T_merged ↾ g.scope))`—**not** by full repository commit OID!
- Because `T_merged ↾ scope(kernel-proofs)` equals `T_A ↾ scope(kernel-proofs)`, Agent A's verified receipt remains `Fresh` and valid on $T_{\text{merged}}$ with zero redundant re-execution—while any gate whose scope intersects both changes sees a new `tree_scope_sha` and is automatically marked stale/owed.

### 2.4 Human Attestation & Waiver (`T20`, `T22`, Axiom W2)
- `tally gate attest <id> --by <human-id> --reason "..."` and `tally gate waive <id> --by <human-id> --reason "..."` record an `Attested` receipt (requires non-empty `--reason`, explicit non-agent `--by` identity, and refuses when run inside `tally box`!).
- Gates configured with `accept = ["verified"]` reject `Attested` waivers at `tally seal` / `tally verify`.
- Model-written `Finding` records default to `Grade::Reported` and can never satisfy an owed gate or elevate settled status.

---

## 3. Budget-Monotone Handover Packet Projector ($\pi_W$, `T01–T03`, Axiom W6)

`tally packet [--run <id> | --stdin-jsonl] [--paths <glob>...] --budget <bytes> [--jsonl]` projects the highest signal-to-noise context from $(\mathcal{K}, W)$ into **any** coding agent (`agy`, `claude`, `pi`, standalone harness):

1. **Live witness evaluation first:** Every candidate Decision, Finding, and Gate standing is evaluated against current $W$ before packing—items carry exact live tags (`[FRESH]`, `[MOVED]`, `[CHANGED]`, `[GONE]`, `[REPORTED]`, `[VERIFIED]`).
2. **Strict priority packing (Ring 0 `packet::project_packet`):**
   - **Required Tier 1:** Active run goal, base OID, and active path scope.
   - **Required Tier 2:** Owed, failed, or stale mechanical gates for current diff.
   - **Required Tier 3:** Stale `Accepted` decisions whose witnessed spans intersect active/dirty paths.
   - **Required Tier 4:** `Negative` findings (*"tried X, failed because Y"*) intersecting active/dirty paths.
   - **Optional Tier 5:** Fresh `Accepted` decisions, `Invariant`/`RootCause` findings, and latest checkpoint summary.
3. **No silent truncation:** Total serialized output strictly obeys `used_bytes <= budget_bytes`. If required rows exceed `budget_bytes`, `tally packet` sets `complete = false`, reports exact `omitted_required = N`, and emits an unmistakable footer banner (`[INCOMPLETE: N required obligations omitted; raise --budget]`).
4. **Pipe composability (`T03`, `T11`):** Accepts a selected `RunStateRow` via `--stdin-jsonl` so `tally run list --open --jsonl | stride pick --jsonl | tally packet --stdin-jsonl --budget 8192` works in $k = 3$ with zero `jq`.

---

## 4. Unified CRUD & Garbage Collection (`tally gc`, `T24`, Meta-Axiom M2)

Every non-rebuildable and rebuildable artifact owned by `tally` has a single, deterministic lifecycle command (`tally gc [--dry-run] [--older-than <days>] [--jsonl]`):

1. **Index generations (`.git/tally/indexes/`):** Retains the `CURRENT` snapshot plus the $N$ most recent snapshots (default `N = 2`); removes superseded immutable SQLite files atomically.
2. **Ephemeral sandbox & control scratch dirs (`.git/tally/scratch/`):** Reclaims orphaned temporary worktrees or control test directories whose owning process is dead (verified by PID + start-time identity, never blind deletion of live work).
3. **Closed / abandoned run compaction (explicit opt-in `--prune-abandoned`):** Identifies unsealed, empty, or explicitly closed runs older than `--older-than` while **never** deleting any run referenced by a `Seal` commit provenance record or an active `Accepted` decision/finding.
4. **Dry-run & JSONL receipt:** `tally gc --dry-run --jsonl` streams exact `GcActionRow` records before any deletion occurs.
