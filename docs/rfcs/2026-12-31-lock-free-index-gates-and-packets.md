# RFC 3: Tree-Addressed Lock-Free Overlay Index, Portable `.tally/blobs/` Ingest, Hermetic Boundary Gates, Domain-Agnostic Witness & Liveness Packets

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M2`, `W1–W6`, `W8`
- **Basis Tasks Closed:** `T02–T25`, `T33`

---

## 1. Zero-Pointer Tree-Addressed Read-Never-Writes Overlay (`I(HEAD:.tally) ⊕ Δ_dirty`, Axiom W4, C3 `< 15 ms`)

### 1.1 Content-Addressed Snapshot Protocol Without a `CURRENT` Pointer (`OverlayIndex.tla`)
- **Why `CURRENT` is eliminated:** A single mutable `.git/tally/indexes/CURRENT` pointer inside shared `commondir` thrash-flips when 16 concurrent `git worktree`s inspect different branches or commits. Because resolving the Git tree OID of `HEAD:.tally` from the local ODB (`gix` root tree $\to$ `.tally` subtree OID `tally_tree_sha`) takes `< 0.2 ms` and zero locks, **`tally` has zero `CURRENT` pointer**.
- **Immutable tree-addressed snapshots:** `.git/tally/indexes/index-<tally_tree_sha>.sqlite` (stored inside common `gitdir/tally/indexes/` so every worktree shares snapshots collision-freely).
- **Linear publication transaction (`#[tauten::must_finish] IndexPublishTx`):** Writes new snapshot to `.git/tally/indexes/.tmp-<pid>-<nonce>.sqlite`, invokes `fsync(2)` on the SQLite file, atomically `rename(2)`s to `index-<tally_tree_sha>.sqlite`, and `fsync(2)`s the directory. If two worktrees build the same `tally_tree_sha` concurrently, atomic `rename(2)` replaces an identical deterministic snapshot safely while POSIX open FDs remain valid.
- **Read-Never-Writes Invariant:**
  - Read verbs (`find`, `stale`, `impact`, `why`, `packet`, `gate status`, `gate telemetry`, `run list`, `run show`, `witness status`, `doctor`) take **only** read-only ports (`FsRead`, `GitRead`, `IndexRead`, `Clock`) — and timeless `verify` omits `Clock` as well! Enforced statically by Rust types and Tauten `TAU-E001`.
  - `IndexRead` opens `index-<tally_tree_sha>.sqlite` strictly with `SQLITE_OPEN_READONLY | SQLITE_OPEN_NOFOLLOW` and `PRAGMA query_only = ON` — **zero WAL creation, zero shm locks, zero `SQLITE_BUSY` stalls**. On a cache miss, `IndexRead` resolves the nearest indexed ancestor commit's `index-<anc_tally_tree_sha>.sqlite` (or empty baseline) and folds the tree delta in memory.
  - `tally-engine` overlays uncommitted working-tree changes $\Delta_{\text{dirty}}(\text{HEAD:.tally},\ W_{\text{fs}}\upharpoonright\texttt{.tally/})$ in memory via Ring 0's associative, commutative, idempotent fold (`eval_overlay(I(HEAD:.tally), Δ_dirty, q) == eval_full(W, q)`).
- **SQLite materialized tables:** `judgments`, `judgments_fts` (BM25), `judgments_trigram` (`tokenize='trigram'`), `pins`, `links`, `subjects`, `obligations`, `curation_events`, and `receipts` indexed by `(gate_id, def_digest, pin_sha)` and `subject_key`.

---

## 2. Offline Multi-Repo Staleness (`GIT_NO_LAZY_FETCH=1`) & Portable `.tally/blobs/` `ingest` (`T07–T09`, `T11`)

### 2.1 Promisor-Safe Offline Multi-Repo Pin Resolution & 4-Way `SlicePin`
- `.tally/config.toml` mounts local sibling repositories by alias (`[repos] spec_repo = "../spec-repo"`).
- Every `GitRead` lookup across `self` and mounted repositories executes strictly against local ODBs with **`GIT_NO_LAZY_FETCH=1`** — `tally` holds **zero `"net"` authority** and never triggers background promisor fetches. Missing objects in partial clones yield `Structural::PromisorMissing` (`Tri::Unknown`).
- **4-Way `SlicePin` (`Stale != Refuted`):** Evaluates `[byte_lo, byte_hi)` against `h_slice` even when `h_blob` changed elsewhere in the file (`Intact -> Tri::Yes`), resolves unique whole-slice shifts (`match_count == 1`) to `Moved(Loc') -> Tri::Yes`, classifies altered/reformatted (`cargo fmt`) or duplicated slices on existing files as `Stale -> Tri::Unknown` (never false `Refuted`!), and reserves `Tri::No` strictly for `Gone`, `Superseded`/`Retired` lifecycles, `ConfirmedNotModified { sha_eq: false }`, and failed verifiers.
- **Order-Independent Transitive Closure:** `tally stale` delegates citation-DAG evaluation to Ring 0's **Tarjan SCC condensation + topological Kleene-3 fold** (`cycle_fold_order_independent`), including `RecordLifecycle` in `v_eff` (`Superseded | Retired => Tri::No`, `Draft => Tri::Unknown`), and surfaces overlapping `Affirmative` vs `Negative` claims or `|superseded_by| > 1` under `--contradictions`.

### 2.2 Portable `.tally/blobs/` CAS Ingestion & Conflict-Free $O(1)$ Renewal
- **Portable byte ingestion (`T07`, `T08`):** `reel out -1 | tally ingest --uri reel://last [--max-bytes 1048576] [--ttl 86400s] [--jsonl]` hashes stdin bytes (`sha256`), enforces `--max-bytes` (default `max_blob_bytes = 1 MiB` in `.tally/config.toml` to prevent binary ODB bloat), writes the immutable payload to Git-tracked **`.tally/blobs/sha256/<ab>/<sha256>.blob`**, appends `<= 16 KiB` `LedgerEvent::SnapshotMeta` under `.tally/events/`, and emits `SnapshotMetaRow` JSONL ready to pipe into `tally record --stdin-pin` or `--couple`.
  - Because `.tally/blobs/` is tracked in Git (unlike `$XDG_STATE_HOME/tally/spool/`, which holds **only** non-cited ephemeral verifier stdout/stderr logs!), every `BlobPin` is **100% portable across clones, worktrees, and offline CI**.
- **Conflict-Free $O(1)$ SHA-Verified TTL Renewal (`T09`):** `tally ingest --confirm-unchanged --uri <uri> --sha256 <hex>` writes a new append-only `LedgerEvent::ConfirmedNotModified` file under `.tally/events/<YYYY-MM>/renew-<hash8>.json` (zero in-place file mutation, zero merge conflict across concurrent clones!). By `confirmed_not_modified_renews_iff_sha_eq`, renewal extends live `LiveAt(now_ms)` freshness **iff** `--sha256 == h_sha256`, without touching `TimelessVerify` determinism.

---

## 3. Hermetic `Obligation` Runner, Complete `def_digest`, Controls, Signing & 4-State Soak (`T18–T25`)

### 3.1 Unified `Obligation` Schema (`.tally/gates/<id>.toml`)

```toml
schema = "tally.obligation.v1"
id = "rust-unit-tests"
description = "Run workspace unit tests hermetically on modified Rust sources"
boundary = "seal"                               # "mutate" | "seal" | "egress"
mode = "enforce"                                # "audit" | "enforce"
scope = ["crates/**/*.rs", "Cargo.toml", "Cargo.lock"]
exclude_globs = ["crates/**/examples/**"]       # ONLY policy(base) may exclude files from Account!
inputs = ["tauten.v2.toml", ".cargo/config.toml", "rust-toolchain.toml"]
accept = ["mechanical", "human_attested"]       # [] = unconditional prohibition (bottom)
allow_uncontrolled = false                      # true requires explicit audit flag in verify output

[verifier]
argv = ["cargo", "test", "--workspace", "--locked"]
env_allow = ["PATH", "CARGO_HOME", "RUSTUP_HOME", "RUSTFLAGS"]
toolchain_bins = ["cargo", "rustc"]
toolchain_mounts = ["/usr", "/lib", "/lib64", "/bin"]
timeout_ms = 300000

[[controls]]
id = "planted-assertion-failure"
fixture = ".tally/gates/controls/rust-test-fail.patch"
expect_exit = "nonzero"

[soak]
min_matched = 25
min_days = 7
```

### 3.2 Complete `def_digest`, Hermetic `scope ∪ inputs` Sandbox & Conserved Host `Account` (`T20`, `T21`)
- **Complete `def_digest`:** `tally gate run <id>` computes:
  - `env_digest = sha256(canonical_sorted([(k, env_val(k)) for k in env_allow]))` (hashing both names and exact values!),
  - `toolchain_digest = sha256(canonical_sorted([(bin, sha256(resolved_binary(bin))) for bin in [argv[0]] ∪ toolchain_bins]))`,
  - `def_digest = sha256("tally.def.v1" || canonical(obligation.toml) || tree_sha(W ↾ inputs) || env_digest || toolchain_digest)`, and
  - `pin_sha = tree_scope_sha(W ↾ (scope \ exclude_globs))`.
- **Hermetic `bwrap` Verifier Execution (Enforcing `H3` & Closing `build.rs` Escapes):**
  - By default, `tally gate run` (and `tally verify --exec`) spawns `verifier.argv` inside an unprivileged Linux `bwrap` + seccomp-BPF sandbox mounting **only `W ↾ (scope ∪ inputs)` read-only**, declared `toolchain_mounts` read-only, an ephemeral `--tmpfs` scratch/build directory, closed `(k, v)` for `k ∈ env_allow`, and `--unshare-net` (with `.git/`, `.tally/`, and host keys/credentials completely unmounted!).
  - Any undeclared file read outside `scope ∪ inputs` fails immediately with `ENOENT` (enforcing `H3` mechanically), and untrusted `build.rs` or test code cannot escape to the host!
  - Local `--unhermetic` opt-in stamps `hermetic: false` on the receipt, which Ring 0's `verify_obligation_at_base` unconditionally rejects at zero-trust verification.
- **Host-Computed Conserved `Account` & Non-Vacuous Controls:**
  - The engine deterministically computes `Account { total_in_scope, policy_excluded, judged, remainder }` over `W ↾ scope` and `policy(base).exclude_globs` (zero agent-supplied `declared_out`!).
  - Executes `[[controls]]` in isolated ephemeral hermetic sandboxes under `.git/tally/scratch/` (cached by `(def_digest, fixture_sha)`). Omitting `[[controls]]` when `allow_uncontrolled == false` returns `Tri::Unknown` (`TALLY_E0305 missing-negative-control`); any control exiting `0` sets `passed_vacuously > 0`, forcing `Tri::No` (`TALLY_E0304 vacuous-gate-control`).
  - Streams raw stdout/stderr `> 16 KiB` exclusively to non-Git `$XDG_STATE_HOME/tally/spool/sha256/` and writes a `<= 16 KiB` refined `RunEvent::Receipt` (signed with `$TALLY_VERIFIER_KEY` when present on a trusted host/CI runner).

### 3.3 Two-Level Reuse, Cryptographic `HumanAttested` Sign-Off & Break-Glass Waivers (`T22–T24`)
- **Level 1 (`SubjectKey`):** Active/dormant runs and active `Negative` judgments auto-match via `SubjectKey` (`PathPrefix | SymbolSlug`).
- **Level 2 (`(gate_id, def_digest, pin_sha)`):** Across worktrees and merges, a `hermetic: true` receipt matching `(gate_id, def_digest, pin_sha)` satisfies local `gate status` in $O(1)$ (and satisfies zero-trust `verify` when signed by a `TrustedVerifier` key in `TrustRoot(base)`!).
- **Cryptographically Authenticated `HumanAttested` & `BreakGlassWaiver` (`T24`):**
  - Bare `--by <name>` strings **never** mint `Modality::HumanAttested`! `tally gate attest` and `tally gate waive` sign `(repo_id, gate_id, def_digest, pin_sha, reason)` using an offline `Operator` Ed25519/SSH private key matching `TrustRoot(base).operator_keys` (strictly unmounted inside `tally box`).
  - `tally gate waive <id> --break-glass --policy-commit <base> --reason "..." --remediation-ref "<issue/pr>"` emits an `Operator`-signed `LedgerEvent::BreakGlassWaiver` bound strictly to `(gate_id, base_def_digest, head_content_tree_sha)`, preventing a broken gate or rotted control at `base` from permanently wedging its own repair PR!

### 3.4 Domain-Agnostic Session Witness (`DirectRead`, `DelegatedRead`, `ContextCut`, `T03`, `T18`)
- `tally witness record` appends `DirectRead { pin_digest, observed_at_cut }` to session-local `$XDG_STATE_HOME/tally/traces/<repo_id>/<session_id>.jsonl`.
- `tally witness merge-child --child-session <id>` appends `DelegatedRead { child_session_tag, pin_digest, merged_at_cut }` (keeping child reads distinct from parent direct reads!).
- `tally witness cut` advances `ContextCut(k)` (`current_cut = k + 1`): pre-cut reads no longer satisfy `is_live_direct_witnessed` (`observed_at_cut >= current_cut`), preventing post-compaction summaries or child summaries from masquerading as direct parent byte inspection, while leaving durable records invariant.
- `Modality::Witnessed` is explicitly documented and enforced as **session-local, host-observed input conditioning** (used for local `Boundary::Mutate` hygiene and authoring discipline, never assumed portable across clean clones by `tally verify`).

### 3.5 4-State Sensor Telemetry & Evidence-Gated Soak Promotion (`T25`)
- Every boundary evaluation appends a `<= 4096`-byte `#[tauten::persisted] HookEventRow` (`Unmatched | MatchedAllow | MatchedDeny{enforced} | EvalError`) via atomic `O_APPEND` to `$XDG_STATE_HOME/tally/telemetry/<repo_id>/<YYYY-MM>.jsonl`.
- `tally gate promote <id>` promotes `mode = "audit"` $\to$ `"enforce"` **iff** `tri_account::can_promote_soak` passes (`min_matched > 0 ∧ matched >= min_matched ∧ distinct_days >= min_days ∧ eval_errors == 0`), rejecting vacuous `Unmatched`-only rules (`TALLY_E0308 soak-insufficient`).

---

## 4. Liveness-Preserving Budget Projector ($\pi_W$, `tally packet`, `T02–T04`, `T10`, `T15`, Axiom W6)

`tally packet [--run <id> | --subject <key>... | --stdin-jsonl] [--paths <glob>...] --budget <bytes> [--jsonl]`:
1. Evaluates live `EvalMode::LiveAt(now_ms)` pin verdicts and Tarjan SCC transitive standing before packing.
2. Packs items via Ring 0 `packet_provenance::project_packet` in strict tier order:
   - **Required Tier 1:** Active/auto-matched run goal & `subjects`.
   - **Required Tier 2:** Owed/failed `Enforce` obligations + local `UnconditionedMutate` hygiene alerts.
   - **Required Tier 3:** *Unacknowledged* stale or invalidated `Active` premises intersecting `subjects` / dirty paths.
   - **Required Tier 4:** *Unacknowledged* `Active` `Negative` dead-end refutations intersecting `subjects` / dirty paths.
   - **Optional Tier 5:** Fresh `Active` judgments, `AckStale` / `DemoteToAdvisory` historical records, `Audit` advisories, and latest checkpoint.
3. **Budget Liveness (`packet_liveness_under_resolution`):** Resolving drift via `tally record --repin <id>`, `--ack <id>`, `--demote-advisory <id>`, `--supersedes <id>`, or `--retire <id>` appends a conflict-free `LedgerEvent` that moves the item out of Tiers 3–4, ensuring long-lived workspaces never permanently wedge `complete == false` under a fixed `budget_bytes`.

---

## 5. Multi-Worktree Lifecycle Garbage Collection (`tally gc`, `T33`, Meta-Axiom M2)

`tally gc [--dry-run] [--older-than <days>] [--prune-abandoned] [--jsonl]`:
1. **`.git/tally/indexes/` (Multi-Worktree Safe, Zero `CURRENT`):** Enumerates `HEAD:.tally` tree OIDs across **all registered Git worktrees** (`git worktree list`) plus the $N$ most recent branch commits, retains every referenced `index-<tally_tree_sha>.sqlite`, and unlinks only older unreferenced snapshots (`OverlayIndex.tla`).
2. **`.git/tally/{scratch,worktrees,outbox}/`:** Reclaims orphaned directories only after verifying owning `(pid, start_ticks)` is dead and run state is `Abandoned`/`Closed`.
3. **`$XDG_STATE_HOME/tally/{spool,telemetry,traces}/`:** Prunes expired ephemeral stdout/stderr spool logs, telemetry windows, and trace files older than `--older-than` (portable `.tally/blobs/` CAS in Git is never touched by XDG spool GC!).
4. **Opt-in `--prune-abandoned`:** Compacts unreferenced `Abandoned` runs older than `--older-than`, never deleting any run referenced by a `Sealed` commit or `Active` judgment.
