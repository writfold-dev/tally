# Architecture (`~19,500` SLOC, 5 Rings, Zero Ratchets, Zero `"net"`)

`tally` is a strict **5-ring, zero-ratchet Tauten v2.11** Rust workspace (`~19,500` prod Rust SLOC target, static Linux x86_64 `musl` binary, **zero `"net"` authority** anywhere, and **zero hardcoded domain nouns**).

---

## 1. The 5 Rings & Quantitative SLOC Budgets

```text
  [Edge: crates/tally]          #[tauten::startup] minting narrow tauten::cap slices (zero "net"!)
         │                      (~2,800 SLOC combined across Ring 4 + Edge; tally hook < 1,000 SLOC)
         ▼
  [Ring 4: tally-cli]           effects = []   | 14 orthogonal CLI command groups, Output injection, thin hooks
         │
         ▼
  [Ring 3: tally-host]          narrow caps    | offline gix (GIT_NO_LAZY_FETCH=1), atomic FS, O_APPEND XDG
         │  (~4,150 SLOC)       (host_pure=[]) | telemetry & SHA-256 spool, rusqlite RO/RW, bwrap+seccomp, flock seal
         ▼
  [Ring 2: tally-engine]        effects = []   | Narrow ports + crash fakes; I(HEAD)+dirty overlay, witness, gate,
         │  (~5,400 SLOC)                      | two-level reuse, soak, packet projector, seal, verify, why, gc
         ▼
  [Ring 1: tally-records]       effects = []   | Open schema.toml compiler, universal Judgment + ⟦cite …⟧, Obligation,
         │  (~3,200 SLOC)                      | <=16KiB refined RunEvent, #[tauten::persisted] JSONL & ColletLocV1
         ▼
  [Ring 0: tally-kernel]        effects = []   | #![no_std], 0 deps, ~3,950 SLOC, 5 pure calculi proved in Lean 4 (< 2 min)
```

---

## 2. The 5 Pure Ring-0 Calculi (`crates/tally-kernel`, `~3,950` SLOC)

1. **`tri_account` (`~400` SLOC):** Accounted-Universe Kleene-3 (`No | Unknown | Yes`), negative-control conjunction (`controls_refused == required`), `unknown_never_admits`, and 4-state sensor soak promotion (`unmatched_never_satisfies_soak`).
2. **`witness` (`~750` SLOC):** Closed Pin Algebra $\Pi$ (`SlicePin | TreePin | RecordPin | BlobPin | ProductPin`), 2D `(Structural × Temporal) -> Tri` homomorphism, `ProductPin` $\wedge_K$ coupling, $O(1)$ SHA-verified `ConfirmedNotModified` renewal, and deterministic unique-span relocation.
3. **`judgment` (`~950` SLOC):** Universal open-schema `Judgment` (`kind_tag: u32`, `Polarity`, `subjects`, 4 discrete non-promotable `Modality` channels, `Lifecycle`), cycle-safe transitive citation-DAG closure (`Cycle -> Unknown`), subject-keyed `Run` semilattice (`run_never_keyless`, `abandon_unconditional`, `Dormant` projection), and two-level `(SubjectKey)` + `(gate_id, def_digest, pin_sha)` receipt selection.
4. **`admission` (`~900` SLOC):** Unified `Obligation` evaluation across `{Mutate, Seal, Egress}` (`accept = ∅` = $\bot$), `SubagentStop`-merged `cited_was_witnessed_in_trace`, live-window `Cut(k)` (`cut_never_turns_durable`), `PostToolUse` `UnconditionedWrite` dirty-tree tainting, `Stratum::RemediationAndRead` exemption (`stratified_no_deadlock`), and 4-state `SensorEvent` classification.
5. **`packet_provenance` (`~950` SLOC):** Budget-monotone handover projector $\pi_W$ (`used_bytes <= budget_bytes`, strict required-tier dominance, `complete == (omitted_required == 0)`), rebase-surviving `resolve_why` (`Current | MovedByContent | MovedByHop | Unrecorded`), `box_plan` RO mount verification, and `admit_seal` CAS/taint/obligation promotion check.

---

## 3. Physical Storage Partitioning (Git vs Derived Local vs Non-Git XDG)

| Plane | Path | Persistence & Concurrency Discipline |
| :--- | :--- | :--- |
| **Authoritative Git Semilattice** | `.tally/{config.toml, schema.toml, records/, gates/, snapshots/, runs/}` | Conflict-free path-determined files; `RunEvent` bounded by `#[tauten::refined(byte_len <= 16384)]` |
| **Derived Lock-Free Index & Scratch** | `.git/tally/{indexes/, worktrees/, scratch/, seal.lock}` | Immutable `index-<tree_sha>.sqlite` (`SQLITE_OPEN_READONLY`) + atomic `rename(2)` `CURRENT` pointer (`OverlayIndex.tla`) |
| **Non-Git Spool & Sensor State** | `$XDG_STATE_HOME/tally/{spool/, telemetry/, traces/}` | SHA-256 raw log/snapshot blobs, atomic `O_APPEND` (`<= 4096` B) 4-state `HookEventRow` JSONL, and ephemeral session witness traces — **zero `git status` dirtiness** |

---

## 4. Permanent Exclusions (Anti-Over-Indexing Law)

- **Zero org-specific commands or domain nouns:** No `tally fact`, `tally draft`, `tally flow`, `.tally/sources.toml` crawlers, `DenyCommandPattern`/`wait-loop`/`chat-shape`/`brief-check` heuristics, or hardcoded domain nouns in Rust types or `T01–T33`.
- **Zero chat TUIs, LLM APIs, or `"net"` capabilities:** External coding agents (`agy`, `claude`, `pi`, standalone `writfold-dev` harness) integrate exclusively via `tally packet`, `tally witness`, `tally box`, `tally seal`, `tally verify`, `tally hook`, and `--jsonl`/`--locs`.
- **Zero CMDB ontologies or custom query languages:** Open-schema analytical and recursive graph queries execute directly in `duckdb` over `tally find --jsonl`.
