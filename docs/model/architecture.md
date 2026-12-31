# Architecture (`~19,500` SLOC, 5 Rings, Zero Ratchets, Zero `"net"`)

`tally` is a strict **5-ring, zero-ratchet Tauten v2.11** Rust workspace (`~19,500` prod Rust SLOC target, static Linux x86_64 `musl` binary, **zero `"net"` authority** anywhere, **zero hardcoded domain nouns**, and **zero harness nouns below Ring 4**).

---

## 1. The 5 Rings & Quantitative SLOC Budgets

```text
  [Edge: crates/tally]          #[tauten::startup] minting narrow tauten::cap slices (zero "net"!)
         │                      (~2,800 SLOC combined across Ring 4 + Edge; tally hook < 1,000 SLOC)
         ▼
  [Ring 4: tally-cli]           effects = []   | 14 orthogonal CLI command groups, Output injection, thin hook translators
         │
         ▼
  [Ring 3: tally-host]          narrow caps    | offline gix (GIT_NO_LAZY_FETCH=1, refs/tally/seals), atomic FS, O_APPEND
         │  (~4,150 SLOC)       (host_pure=[]) | XDG telemetry & log spool, tree-SHA rusqlite RO/RW, hermetic bwrap+seccomp
         ▼                                     | (scope U inputs RO + $TALLY_OUTBOX), host Ed25519 signer, flock CAS seal
  [Ring 2: tally-engine]        effects = []   | Narrow ports + crash fakes; tree-SHA overlay, 4-way SlicePin, hermetic
         │  (~5,400 SLOC)                      | gate driver, post-cut witness, soak, liveness packet, timeless verify, why
         ▼
  [Ring 1: tally-records]       effects = []   | schema.toml & trust.toml (pure Ed25519 verify), Judgment + ⟦cite …⟧,
         │  (~3,200 SLOC)                      | <=16KiB RunEvent/LedgerEvent/OutboxEntry, #[tauten::persisted] JSONL/Locs
         ▼
  [Ring 0: tally-kernel]        effects = []   | #![no_std], 0 deps, ~3,950 SLOC, 5 pure calculi, 25 Lean 4 theorems (< 2m)
```

---

## 2. The 5 Pure Ring-0 Calculi (`crates/tally-kernel`, `~3,950` SLOC, 25 Theorems)

1. **`tri_account` (`~400` SLOC):** Host-computed conserved `Account` (`judged + policy_excluded + remainder == total_in_scope`), mandatory negative-control conjunction (`controls.required >= 1 || allow_uncontrolled`), `unknown_never_admits`, and 4-state sensor soak promotion (`unmatched_never_satisfies_soak`).
2. **`witness` (`~750` SLOC):** Closed Pin Algebra $\Pi$ (`SlicePin | TreePin | RecordPin | BlobPin | ProductPin`), 4-way `SlicePin` (`Intact -> Yes` on unrelated within-file edits, unique `Moved -> Yes`, `Modified/Ambiguous -> Unknown` *Stale*, `Gone -> No` *Invalidated*), dual `EvalMode::{TimelessVerify, LiveAt}`, `ProductPin` $\wedge_K$ coupling, and $O(1)$ SHA-verified `ConfirmedNotModified` renewal.
3. **`judgment` (`~950` SLOC):** Universal open-schema `Judgment` (`SubjectTag`, `Principal`, 4 discrete `Modality` channels, `RecordLifecycle` included in `v_eff`), order-independent **Tarjan SCC condensation + topological Kleene-3 fold** (`cycle_fold_order_independent`), and total `RunStatus` / `RecordLifecycle` join-semilattices (`semilattice_join_laws`, `abandon_unconditional_and_run_never_keyless`).
4. **`admission` (`~900` SLOC):** Zero-trust `verify_obligation_at_base` (`verify_soundness`, `pr_adversary_cannot_forge_verify`), unified `{Mutate, Seal, Egress}` evaluation (`accept = ∅` = $\bot$), `Operator`-signed single-tree `BreakGlassWaiver`, domain-agnostic post-cut `DirectRead` vs `DelegatedRead` witness separation (`ContextCut(k)`), `Stratum::RemediationAndRead` exemption (`stratified_no_deadlock`), and 4-state `SensorEvent` classification.
5. **`packet_provenance` (`~950` SLOC):** Liveness-preserving budget projector $\pi_W$ (`packet_liveness_under_resolution` via `Repin`/`AckStale`/`DemoteToAdvisory`/`Supersede`/`Retire`), `$TALLY_OUTBOX` `Reported`-only host promoter (`outbox_promotion_never_escalates_modality`), `box_plan` RO ledger + key-exclusion verification, `admit_seal` CAS check, and rebase-surviving `resolve_why`.

---

## 3. Physical Storage Partitioning (Two-Plane Git vs Tree-SHA Derived vs Non-Git XDG)

| Plane | Path | Persistence & Concurrency Discipline |
| :--- | :--- | :--- |
| **Git Plane A (Conflict-Free Join-Semilattice)** | `.tally/{blobs/, records/, events/, runs/}` + `refs/tally/seals` | Portable content-addressed `.tally/blobs/` CAS (`BlobPin`s & `-U0` seal hunks), immutable `.md` creations (`supersedes` on new record), `<= 16 KiB` refined append-only `LedgerEvent` & `RunEvent` files (tree-keyed `Seal`, zero self-hash!), post-commit `SealAttestation` notes |
| **Git Plane B (3-Way Merged Policy & Trust)** | `.tally/{config.toml, schema.toml, trust.toml, gates/}` | Standard Git 3-way merge; `tally verify(base, head)` loads Plane B strictly from `<base>` |
| **Derived Multi-Worktree Local State** | `.git/tally/{indexes/, outbox/, worktrees/, scratch/, seal.lock}` | Direct `HEAD:.tally` tree-OID lookup `index-<tally_tree_sha>.sqlite` (`SQLITE_OPEN_READONLY`, **zero `CURRENT` pointer** across 16 worktrees) + `$TALLY_OUTBOX` staging (`OverlayIndex.tla`, `SealCommit.tla`) |
| **Non-Git Ephemeral Spool & Sensors** | `$XDG_STATE_HOME/tally/{spool/, telemetry/, traces/}` | Non-cited verifier stdout/stderr spill logs **only**, atomic `O_APPEND` (`<= 4096` B) 4-state `HookEventRow` JSONL, and session-local witness traces — **zero `git status` dirtiness** |

---

## 4. Permanent Exclusions (Anti-Over-Indexing Law)

- **Zero org-specific commands, domain nouns, or Ring-0 harness nouns:** No `tally fact`, `tally draft`, `tally flow`, `.tally/sources.toml` crawlers, `DenyCommandPattern`/`wait-loop`/`chat-shape`/`brief-check` heuristics, or hardcoded domain/harness nouns in Ring 0–2 Rust types or `T01–T33`.
- **Zero chat TUIs, LLM APIs, or `"net"` capabilities:** External coding agents (`agy`, `claude`, `pi`, standalone `writfold-dev` harness) integrate exclusively via `tally packet`, `tally witness`, `tally box`, `tally seal`, `tally verify`, `tally hook`, and `--jsonl`/`--locs`.
- **Zero CMDB ontologies or custom query languages:** Open-schema analytical and recursive graph queries execute directly in `duckdb` over `tally find --jsonl`.
