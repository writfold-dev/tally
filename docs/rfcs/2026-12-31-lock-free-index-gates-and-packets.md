# RFC 3: Tree-Addressed Lock-Free Overlay Index, Real-Bytes `.tally/blobs/` Ingest, Single-Closure $M$ Hermetic Gates, Interval Witness & Per-Run Liveness Packets

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Multi-PR Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M2`, `W1–W6`, `W8`
- **Basis Tasks Closed:** `T02–T25`, `T33`

---

## 1. Zero-Pointer Tree-Addressed Read-Never-Writes Overlay (`I(HEAD:.tally) ⊕ Δ_dirty`, Axiom W4, C3 `< 15 ms`)

### 1.1 Content-Addressed Snapshot Protocol Without a `CURRENT` Pointer (`OverlayIndex.tla`)
- **Why `CURRENT` is eliminated:** A single mutable `.git/tally/indexes/CURRENT` pointer inside shared `commondir` thrash-flips when 16 concurrent `git worktree`s inspect different branches or commits. Resolving the Git tree OID of `HEAD:.tally` from the local ODB (`gix` root tree $\to$ `.tally` subtree OID `tally_tree_sha`) takes `< 0.2 ms` and zero locks, so **`tally` has zero `CURRENT` pointer**.
- **Immutable tree-addressed snapshots:** `.git/tally/indexes/index-<tally_tree_sha>.sqlite` (stored inside common `gitdir/tally/indexes/` so every worktree shares snapshots collision-freely).
- **Linear publication transaction (`#[tauten::must_finish] IndexPublishTx`):** Writes new snapshot to `.git/tally/indexes/.tmp-<pid>-<nonce>.sqlite`, invokes `fsync(2)` on the SQLite file, atomically `rename(2)`s to `index-<tally_tree_sha>.sqlite`, and `fsync(2)`s the directory.
- **Read-Never-Writes Invariant:**
  - Read verbs (`find`, `stale`, `impact`, `why`, `packet`, `gate status`, `gate telemetry`, `run list`, `run show`, `witness status`, `doctor`) take **only** read-only ports (`FsRead`, `GitRead`, `IndexRead`, `Clock`) — and timeless `verify` omits `Clock` as well! Enforced statically by Rust types and Tauten `TAU-E001`.
  - `IndexRead` opens `index-<tally_tree_sha>.sqlite` strictly with `SQLITE_OPEN_READONLY | SQLITE_OPEN_NOFOLLOW` and `PRAGMA query_only = ON` — **zero WAL creation, zero shm locks, zero `SQLITE_BUSY` stalls**.
  - `tally-engine` overlays uncommitted working-tree changes $\Delta_{\text{dirty}}(\text{HEAD:.tally},\ W_{\text{fs}}\upharpoonright\texttt{.tally/})$ (plus local `.git/tally/drafts/` when requested) in memory (`eval_overlay == eval_full`).
- **SQLite materialized tables:** `judgments`, `judgments_fts` (BM25), `judgments_trigram` (`tokenize='trigram'`), `pins`, `links`, `subjects`, `obligations`, `curation_events`, `run_acks` (keyed by `(run_id, record_id)`), and `receipts` indexed by **`(gate_id, input_digest)`** and `subject_key`.

---

## 2. Offline Multi-Repo Staleness (`eval(K, LocalRepos, t_now)`) & Real-Bytes `.tally/blobs/` `ingest` (`T07–T09`, `T11`)

### 2.1 Explicit Multi-Repo Purity, Same-Path 4-Way `SlicePin` & Monotone Kleene Fixpoint
- **Explicit Multi-Repo Purity Tuple:** `.tally/config.toml` maps local sibling repositories by alias (`[repos] spec_repo = "../spec-repo"`). Cross-repo `tally stale` evaluates as a pure function **`eval(K, LocalRepos, t_now)`** where `LocalRepos : RepoAlias -> TreeOid` captures `self` and every mounted sibling repo's resolved tree OID strictly offline with **`GIT_NO_LAZY_FETCH=1`** (`PromisorMissing -> Tri::Unknown`).
- **Same-Path / Verified-Git-Rename 4-Way `SlicePin` (`Stale != Refuted`, Zero Cross-Path False Freshness):**
  - `Intact -> Tri::Yes` when `path` exists and `[byte_lo, byte_hi)` still hashes to `h_slice` despite disjoint edits elsewhere in `path`.
  - `Moved(Loc') -> Tri::Yes` **strictly when `h_slice` matches uniquely within the same `path` or within `path'` proven by a verified Git rename `path -> path'`**. Deleting `path` without a Git rename evaluates unconditionally to **`Gone -> Tri::No`** — even if identical bytes exist in a test fixture or doc!
  - `Modified` (`cargo fmt` / slice edit) or `AmbiguousDuplicate` on an existing target file evaluates to **`Tri::Unknown` (*Stale*)** — never falsely `Refuted` (`Tri::No`).
- **Monotone Kleene Fixed-Point Transitive Evaluation:** `tally stale` delegates DAG evaluation to Ring 0's 25-line **monotone Kleene fixed-point iteration** (`kleene_fixpoint_unique_and_order_independent`), mapping `Superseded` premises to `Tri::Unknown` (*Stale — review/re-pin needed*) and `Retired` premises to `Tri::No`, while enforcing hereditary `is_verified_standing` and surfacing contradictions under `--contradictions`.

### 2.2 Portable `.tally/blobs/` CAS Ingestion & Real-Bytes-Only Renewal (Zero digest-only renewal flags!)
- **Portable byte ingestion (`T07`, `T08`):** `reel out -1 | tally ingest --uri reel://last [--max-bytes 1048576] [--ttl 86400s] [--jsonl]` reads real bytes from stdin, computes `sha256(stdin)` itself, enforces `--max-bytes` (default `1 MiB`), writes the immutable payload to Git-tracked **`.tally/blobs/sha256/<ab>/<sha256>.blob`**, appends content-addressed `<= 16 KiB` `LedgerEvent::SnapshotMeta` under `.tally/events/<YYYY-MM>/<ts>-snap-<sha12>.json`, and emits `SnapshotMetaRow` JSONL.
- **Honest Real-Bytes-Piped TTL Renewal (`T09`):**
  - There is **no digest-only renewal flags** (which previously allowed callers to echo a known digest from `.tally/` without fetching real external bytes).
  - Renewal happens **exclusively** by piping the live external artifact bytes from an adapter (`gdocs-readback`, `bb-adapter`, `xh`, `reel`) into `tally ingest --uri <uri>`: `tally ingest` hashes the piped bytes itself; when `sha256(stdin)` equals the active `BlobPin` digest for `<uri>`, the `.blob` file is already deduplicated in CAS ($O(1)$ zero extra blob bytes!) and `tally ingest` appends `LedgerEvent::ConfirmedNotModified { uri, computed_sha256, t_obs_ms }`.
  - External `BlobPin` `TTL` freshness lives honestly in this **live advisory / pre-flight plane** (`EvalMode::LiveAt(t_now)`), while `tally verify(base, head)` checks timeless repo-internal CAS integrity (`EvalMode::TimelessVerify`).

---

## 3. Single-Closure $M$ Hermetic `Obligation` Runner, Self-Contained Controls & 4-State Soak (`T18–T25`)

### 3.1 Simplified Single-Closure `Obligation` Schema (`.tally/gates/<id>.toml`)

The 3-way separate scope, input, and exclusion split and ambient host `env_digest` are **deleted** in favor of **ONE single mounted closure `mount_globs` ($M$)** + a portable **content-addressed `toolchain_closure_digest`**:

```toml
schema = "tally.obligation.v1"
id = "rust-unit-tests"
description = "Run workspace unit tests hermetically over mounted closure M"
boundary = "seal"                               # "mutate" | "seal" | "egress"
mode = "enforce"                                # "audit" | "enforce"
mount_globs = [                                 # ONE single mounted set M (owed <=> tree(head)|M != tree(base)|M)
  "crates/**/*.rs",
  "Cargo.toml",
  "Cargo.lock",
  "tauten.v2.toml",
  ".cargo/config.toml",
]
accept = ["mechanical", "human_attested"]       # [] = unconditional prohibition (bottom)
allow_uncontrolled = false                      # true requires explicit audit flag in verify output

[verifier]
argv = ["cargo", "test", "--workspace", "--locked"]
toolchain_closure_digest = "sha256:6f8c2e9a..." # Pinned Gripsack env / rootfs closure digest
toolchain_mounts = ["/usr", "/lib", "/lib64", "/bin"]
env = { CARGO_TERM_COLOR = "never" }            # Static TOML env map (zero ambient host env drift!)
timeout_ms = 300000

[[controls]]
id = "planted-failing-test-target"
control_argv = ["cargo", "test", "--workspace", "--locked", "--", "--exact", "planted_control_fail"]
# Or: overlay_dir = ".tally/gates/controls/rust-unit-tests/fail-case" (zero brittle line-number .patch files!)
expect_exit = "nonzero"

[soak]
min_matched = 25
min_days = 7
```

### 3.2 Portable `input_digest`, Hermetic Single-Mount-$M$ Sandbox & Self-Contained Controls (`T20`, `T21`)
- **Single Portable Receipt Key (`input_digest`):**
  $$\text{input\_digest}(g, T) = \mathsf{sha256}\big(\texttt{"tally.input.v1\textbackslash 0"} \,\|\, \mathsf{tree}(T \upharpoonright M_g) \,\|\, g.\text{toolchain\_closure\_digest} \,\|\, \mathsf{canonical\_bytes}(g)\big)$$
  Because `input_digest` depends **only** on `tree(head) ↾ M_g` and the TOML gate definition, any machine or CI runner computes the exact same `input_digest` with **zero host-dependent definition digest host-environment mismatch**!
- **Owed Rule & Hermetic Execution (`H3`):**
  - Obligation $g$ is owed on `base..head` **iff** `tree(head) ↾ M_g != tree(base) ↾ M_g`.
  - `tally gate run` (and `tally verify --exec`) spawns `verifier.argv` inside an allowlist Linux `bwrap` + seccomp-BPF sandbox mounting **only `tree ↾ M_g` read-only**, the verified `toolchain_mounts` read-only, static `[verifier.env]`, an ephemeral `--tmpfs` scratch directory, and `--unshare-net` (`.git/`, `.tally/`, and all host files outside $M_g$ do not exist in the namespace!).
- **Honest Multi-Target Control `Account` (Zero Brittle `.patch` Files):**
  - Runs each self-contained `[[controls]]` entry (`control_argv` or synthetic `overlay_dir`) in an isolated ephemeral hermetic sandbox, accounting `ControlSummary { total_controls, refused, passed_vacuously, errored, allow_uncontrolled }`.
  - Omitting `[[controls]]` when `allow_uncontrolled == false` returns `Tri::Unknown` (`TALLY_E0305`); any control exiting `0` forces `Tri::No` (`TALLY_E0304`).
  - Spills raw stdout/stderr `> 16 KiB` exclusively to `$XDG_STATE_HOME/tally/spool/sha256/` and writes a content-addressed `<= 16 KiB` unified `RunEvent::Receipt` (`.tally/runs/<ym>/<run_id>/<seq>-receipt-<gate>-<sha12>.json`).

### 3.3 Portable Receipt Reuse & Detached SSH/GPG `Operator` Signatures (`T22–T24`)
- **Two-Level Reuse:** `SubjectKey` matches active runs and negative refutations; `(gate_id, input_digest)` reuses `hermetic: true` receipts across branches and merges in $O(1)$ (and across machines under `tally verify --require-signed` via detached `TrustedVerifier(base)` `.sig`).
- **Low-Friction Detached `Operator` Signing (Zero Plaintext Keys on Disk):**
  - Local daily runs never prompt for keys.
  - High-authority `tally gate attest`, `tally record --attest`, and `tally gate waive <id> --break-glass` invoke standard SSH/GPG signing (`ssh-keygen -Y sign` / `ssh-agent` / hardware key / `/dev/tty` passphrase prompt) to write a **detached `.sig` sidecar** over raw domain-tagged canonical bytes verified against `TrustRoot(base).operator_keys`.
  - `BreakGlassWaiver` binds `(gate_id, head_content_tree_sha)` where `content_tree_sha` excludes `.tally/{runs,events}/**`, unblocking a broken gate at `base` for that single content tree without self-hash circularity.

### 3.4 Interval-Containment Session Witness & Monotone `current_cut + 1` (`T03`, `T18`)
- `tally witness record` appends `DirectRead { repo_tag, path_tag, blob_digest, byte_lo: a, byte_hi: b, observed_at_cut: current_cut }` to `$XDG_STATE_HOME/tally/traces/<repo_id>/<session_id>.jsonl`.
- **Interval Containment:** A `DirectRead` of `[a, b)` witnesses **any** `SlicePin` `[lo, hi)` on the same `(repo, path, blob_digest)` with **`a <= lo && hi <= b`** and `observed_at_cut >= current_cut` — reading a whole file `[0, len)` witnesses every slice inside that file!
- `tally witness merge-child` records `DelegatedRead` (never conflated with `DirectRead` unless `accept_delegated = true`).
- `tally witness cut` monotonically increments **`current_cut = current_cut + 1`** (matching RFC 2 `advance_cut` identically), invalidating all pre-cut reads while leaving durable records invariant.

### 3.5 4-State Sensor Telemetry & Evidence-Gated Soak Promotion (`T25`)
- Boundary evaluations append `<= 4096`-byte `HookEventRow` (`Unmatched | MatchedAllow | MatchedDeny{enforced} | EvalError`) via atomic `O_APPEND` to `$XDG_STATE_HOME/tally/telemetry/<repo_id>/<YYYY-MM>.jsonl`.
- `tally gate promote <id>` promotes `audit -> enforce` **iff** `can_promote_soak` holds (`min_matched > 0 ∧ matched >= min_matched ∧ distinct_days >= min_days ∧ eval_errors == 0`).

---

## 4. Per-Run Liveness-Preserving Budget Projector ($\pi_W$, `tally packet`, `T02–T04`, `T10`, `T15`)

`tally packet [--run <id> | --subject <key>... | --stdin-jsonl] [--paths <glob>...] --budget <bytes> [--jsonl]`:
1. Evaluates live `EvalMode::LiveAt(t_now)` pin verdicts and monotone Kleene fixed-point standing.
2. Packs items via Ring 0 `packet_provenance::project_packet` in strict tier order:
   - **Required Tier 1:** Active/auto-matched run goal & `subjects`.
   - **Required Tier 2:** Owed/failed `Enforce` obligations + local `UnconditionedMutate` hygiene alerts.
   - **Required Tier 3:** *Unacknowledged (in this `run_id`)* stale/`Superseded`/invalidated `Active` premises in scope.
   - **Required Tier 4:** *Unacknowledged (in this `run_id`)* `Active` `Negative` refutations in scope.
   - **Optional Tier 5:** Fresh `Active` judgments, items acknowledged in the current `run_id`, `DemoteToAdvisory` historical records, `Audit` advisories, and latest checkpoint.
3. **Per-Run `AckStale` Isolation vs Global Curation (`packet_budget_dominance_and_per_run_liveness`):**
   - `tally record --ack <record_id> [--run <run_id>]` appends `RunEvent::AckStale { record_id }` under `.tally/runs/<ym>/<run_id>/`, restoring `complete == true` for `run_id` **without** hiding the unresolved drift from future cold sessions (`run_id' != run_id`)!
   - Permanent resolution across all future runs requires an authorized principal (`principal(event) >= principal(target)`) to `Repin`, `Supersede`, or `Retire` the record.

---

## 5. Local-Only Multi-Worktree Garbage Collection (`tally gc`, `T33`, Blocker #2)

`tally gc [--dry-run] [--older-than <days>] [--jsonl]` cleans **ONLY local host-derived caches** — it **never** deletes or mutates Git-tracked Plane-A files in `.tally/` (keeping `planeA(base) ⊆ planeA(head)` strictly intact!):
1. **`.git/tally/indexes/`:** Enumerates `HEAD:.tally` tree OIDs across **all registered Git worktrees** (`git worktree list`) plus recent branch tips, retaining every referenced `index-<tally_tree_sha>.sqlite` and unlinking older unreferenced snapshots (`OverlayIndex.tla`).
2. **`.git/tally/{scratch,worktrees,outbox}/`:** Reclaims orphaned local directories after verifying owning `(pid, start_ticks)` is dead and run state is `Abandoned`/`Closed`.
3. **`$XDG_STATE_HOME/tally/{spool,telemetry,traces}/`:** Prunes expired ephemeral stdout/stderr spool logs, old telemetry windows, and local session traces older than `--older-than`.
*(Archiving old Git-tracked Plane-A run directories is a separate, explicit `Operator`-signed Plane-A compaction commit, never part of routine `tally gc`.)*
