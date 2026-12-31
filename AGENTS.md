> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — binding open-schema judgments, negative refutations, and mechanical verification receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing fail-closed boundary admission across mutation, commit sealing, and egress.**

# AGENTS.md — Working Agreements & Iron Laws for `tally`

Read this file and the [RFC Registry](docs/rfcs/README.md) before modifying anything. `tally` is a diamond-pure, formally verified distillation designed to stay compact (`~19,500` prod Rust SLOC), domain-universal, and permanently immune to over-indexing and feature creep.

---

## 1. The Five Iron Laws (Non-Negotiable)

### Iron Law 1 — NO "Accept RFCs by Default" & Mandatory Irredundancy
- **No agent may mark an RFC `Accepted` on its own.** Every new RFC, CLI command, CLI flag, persisted record shape, or Ring-0 kernel calculus change requires **explicit owner sign-off**.
- **Basis Admission Gate:** Any proposed command, flag, or subsystem must name a concrete failing workflow in `docs/basis/tasks.toml` (`T01–T33`) that it moves from `FAIL` $\to$ `PASS` at $k \le 3$ (under closures **C1–C5**) **and** pass the `tests/basis.rs` **irredundancy check** (deleting the owned operator family must break $\ge 1$ task in `T01–T33`).
- If `git`, `collet` (`seam`, `stride`, `reel`, `gauge`), `strop`, `duckdb`, `tauten`, `rg`/`fd`/`sd`/`xh`, or an external coding agent (`agy`, `claude`, `pi`, standalone harness) already composes to solve the workflow in $k \le 3$, **refuse the feature**.

### Iron Law 2 — Anti-Over-Indexing & Zero Domain Nouns
- **Zero domain or org-workflow nouns in Rust types, CLI flags, diagnostics, or `T01–T33`.** Never hardcode domain sorts (not even `Decision`/`Finding` Rust enums, and zero org- or workflow-specific nouns) anywhere in `crates/` or `docs/basis/tasks.toml`.
- **One universal epistemic object (`Judgment`):** Every project-specific vocabulary of record kinds (`[[kinds]]`) and typed link relations (`[[link_types]]`) lives **100% as user data** in `.tally/schema.toml`, lowered to `kind_tag: u32` at the Ring 1 $\to$ Ring 0 boundary.
- **Forbidden over-indexed subsystems:**
  - **NO** `tally fact`, **NO** `tally draft`, **NO** `tally flow`.
  - **NO** `.tally/sources.toml` crawler scheduler, **NO** HTTP fetchers, **NO** background daemons.
  - **NO** `DenyCommandPattern` regex command filters, **NO** `wait-loop`, **NO** `chat-shape`, **NO** `brief-check`, **NO** prose checklists, **NO** delivery-mode matrices, **NO** built-in Vale profiles. Unconditional prohibitions are expressed purely via `Obligation { accept: ∅ }` on `{Mutate, Seal, Egress}`.

### Iron Law 3 — Permanent Physical Scope (Zero Network, Zero Chat TUI, Zero CMDB)
- **Zero `"net"` authority anywhere in `tauten.v2.toml`** — across every crate (`tally-kernel`, `tally-records`, `tally-engine`, `tally-host`, `tally-cli`, `tally`, `tally-basis-tests`). Multi-repo Git lookups execute strictly offline with `GIT_NO_LAZY_FETCH=1` (`PromisorMissing -> Unknown`), and external bytes enter solely via `tally ingest` pipes.
- **Zero custom TUI or custom query DSL.** Interactive viewing, fuzzy picking, editor jumps, and graph/analytical queries belong to Collet (`seam`, `stride pick`), `strop` (`--locs`), and `duckdb` (`--jsonl`).
- **Non-Git Spool & Telemetry Hygiene:** High-volume verifier stdout/stderr (`> 16 KiB` spill) and 4-state hook sensor telemetry (`O_APPEND` JSONL) write exclusively to `$XDG_STATE_HOME/tally/{spool,telemetry}/` — never polluting `.tally/` or dirtying `git status`.

### Iron Law 4 — Zero-Ratchet Tauten v2.11 Discipline
- **Zero debt, zero ratchets, zero baselines.** Never create `tauten-structure-ratchet.toml`, `tauten-modules-ratchet.toml`, or `tauten-baseline.json`. Never widen an effect budget or `external_deps` allowlist to silence a check.
- Pin `ghcr.io/tauten-dev/tauten-cli:v2.11.1` and `ghcr.io/tauten-dev/tauten-lean:v2.11.1` by immutable digest in Dockerfiles.
- `[dependencies_policy] deny = ["openssl", "openssl-sys", "native-tls"]` — static Linux x86_64 `musl` binary only (`PLATFORM-LINUX-X64`).
- No `unwrap`, `expect`, `panic!`, slice indexing `s[i]`, unchecked arithmetic, `todo!`, `dbg!`, or `#[allow]` outside tests (`overflow-checks = true` in release). Outside Ring 0, rare lint exceptions use `#[expect(lint, reason = "...")]`; Ring 0 has **none**.
- Prove the gate is live via non-workspace `tests/tauten-planted/` asserting exact detections of `TAU-E001` (direct & transitive), `TAU-M002`, `TAU-M004`, `TAU-M005`, `TAU-P002`, `TAU-R006`, `TAU-A020`, `TAU-U003`.

### Iron Law 5 — Quantitative Budgets
- **Total 5-ring workspace budget:** **`~19,500` prod Rust SLOC**:
  - Ring 0 `crates/tally-kernel`: **`~3,950` prod SLOC** across **5 pure `#![no_std]` calculi**:
    1. `tri_account` (`~400` SLOC)
    2. `witness` (`~750` SLOC)
    3. `judgment` (`~950` SLOC)
    4. `admission` (`~900` SLOC)
    5. `packet_provenance` (`~950` SLOC)
  - Ring 1 `crates/tally-records`: `~3,200` prod SLOC
  - Ring 2 `crates/tally-engine`: `~5,400` prod SLOC
  - Ring 3 `crates/tally-host`: `~4,150` prod SLOC
  - Ring 4 `crates/tally-cli` + Edge `crates/tally`: `~2,800` prod SLOC (with `tally hook` strictly **`< 1,000` prod SLOC**)
- **CLI surface:** **14 orthogonal command groups** (`init`, `record`, `find`, `ingest`, `stale`, `impact`, `run`, `witness`, `gate`, `packet`, `box`, `seal`/`verify`, `why`, `hook`/`gc`/`doctor`).
- **`RunEvent` persisted size ceiling:** `#[tauten::refined(byte_len <= 16384, serde)]`.
- **Lean 4 proof + `Tauten.Calibrate` wall-clock budget:** **`< 2 minutes`** end-to-end.
- **Warm read/hook latency (C3):** **`< 15 ms`** p95 lock-free over `I(HEAD) ⊕ Δ_dirty`.

---

## 2. Strict 5-Ring Workspace Architecture

Dependencies point strictly **inward** (`require_component_coverage = true`, closed `allowed_deps` and `external_deps`):

| Ring | Crate | Effects (`tauten.v2.toml`) | Allowed Deps | Responsibility |
| :--- | :--- | :--- | :--- | :--- |
| **Ring 0** | `crates/tally-kernel` | `[]` (`external_deps = []`) | `[]` | `#![no_std]`, `#![forbid(unsafe_code)]`, 0 deps, 0 floats/panics/indexing; 5 pure calculi (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) extracted via Charon+Aeneas (`split = "module"`) & proved in Lean 4. |
| **Ring 1** | `crates/tally-records` | `[]` | `["tally_kernel"]` | `.tally/schema.toml` open-kind compiler, universal `Judgment` Markdown + `⟦cite …⟧` & typed `links` codec, `Obligation`, `SnapshotMeta`, `<= 16 KiB` refined `RunEvent`, `HookEventRow`, `#[tauten::persisted]` `Stream<Rec<s>>` JSONL & `collet.loc.v1` wire types. |
| **Ring 2** | `crates/tally-engine` | `[]` | `["tally_kernel", "tally_records"]` | Narrow ports (`FsRead`, `Fs`, `GitRead`, `GitHost`, `IndexRead`, `IndexWrite`, `TelemetryAppend`, `SpoolStore`, `Spawn`, `Sandbox`, `Clock`), crash-exploring fakes, and pure drivers. Never names `std::fs`/`process`/`env`/clock or `tally-host`. |
| **Ring 3** | `crates/tally-host` | `["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**); `host_pure` locked to `[]` | `["tally_kernel", "tally_records", "tally_engine", "host_pure"]` | Narrow `tauten::cap` adapters: offline `gix` ODB/blame/diff (`GIT_NO_LAZY_FETCH=1`), atomic temp+fsync+rename FS, `O_APPEND` XDG telemetry & SHA-256 log spool, `rusqlite` RO/RW FTS5+trigram store, `bwrap`+seccomp runner, `flock`+CAS host `git` seal. |
| **Ring 4** | `crates/tally-cli` | `[]` | `["tally_kernel", "tally_records", "tally_engine"]` | `clap` CLI for the 14 command groups, `fn(args, ports, out) -> Result<Outcome, Report>`, `Output` injection, structured diagnostics, `< 1,000` SLOC `tally hook` emitters. Never names `tally-host`. |
| **Edge** | `crates/tally` | Minimal `#[tauten::startup]` (**zero `"net"`!**) | All internal crates | Thin `main.rs`: mints narrow `tauten::cap` authority once in `#[tauten::startup]`, wires Ring 3 adapters into Ring 4, static `musl` binary. |

### Tauten v2.11 Trigger Table

| When you write… | Use | Enforced by |
| :--- | :--- | :--- |
| Filesystem, Git, index, spool, telemetry, clock, or process I/O in Rings 0–2 & 4 | Narrow port trait from `tally_engine::port` (`FsRead`/`GitRead`/`IndexRead` only for read verbs) | `TAU-E001` |
| System I/O in `tally-host` | Narrow `tauten::cap::*` slice minted once in `#[tauten::startup]` in `crates/tally/src/main.rs` | `TAU-S050`, `TAU-S051`, `TAU-E001` |
| Index publish, commit seal, or `bwrap` candidate worktree transaction | `#[tauten::must_finish]` linear transaction handle (`IndexPublishTx`, `SealTx`, `SandboxTx`) | `TAU-R006` |
| Any `.tally/` record, `RunEvent`, `HookEventRow`, `--jsonl` row, or `collet.loc.v1` | `#[tauten::persisted]` + `cargo tauten persisted --record` (`tauten-persisted.lock`) | `TAU-P001`, `TAU-P002` |
| Bounded `RunEvent` byte ceiling (`<= 16384`) or canonical slugs/spans | `#[tauten::refined(byte_len <= 16384, serde)]` | Compiler + `TAU-P001` |
| Decision or admission logic | Pure function in `crates/tally-kernel` proved in Lean 4; elsewhere `#[tauten::pure]` | `proofs` gate, `TAU-E001` |

---

## 3. Non-Overlapping Formal Verification Matrix

Every failure class has **one** authoritative verifier — zero duplicate shadow models, zero proof theater (full contract in [RFC 5](docs/rfcs/2026-12-31-verification-boundaries-and-formal-models.md)):

| # | Verifier | Exact Boundary Owned | Non-Vacuity / Calibration Rule |
| :--- | :--- | :--- | :--- |
| **1** | **Tauten v2.11 (`cargo tauten check`)** | Ring purity (`effects = []`), workspace-wide zero `"net"`, inward DAG, startup capabilities, `tauten-persisted.lock`, `#[tauten::must_finish]`, `#[tauten::refined]`, `[structure]` ceilings | Zero ratchets/baselines + `tests/tauten-planted/` must trigger every planted rule ID |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded functional correctness of all 5 Ring-0 `tally-kernel` calculi (`no_absorbs`, `yes_iff_complete_and_controls_refused`, `unknown_never_admits`, `unmatched_never_satisfies_soak`, `changed_or_coupled_drift_withdraws_yes`, `confirmed_not_modified_renews_iff_sha_eq`, `transitive_rot_propagates`, `modality_immutable`, `settled_invariant_under_agent_ops`, `abandon_unconditional`, `run_never_keyless`, `admit_effect_iff`, `more_obligations_never_admit_more`, `cited_was_witnessed_in_trace`, `cut_never_turns_durable`, `stratified_no_deadlock`, `packet_respects_budget`, `required_strictly_dominates_optional`, `admit_seal_sound`) | Zero `sorry`/`native_decide`/`bv_decide`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` in **`< 2 min`** |
| **3** | **Alloy 6 (`models/relational/*.als`)** | Bounded relational graph invariants: open-schema typed `links` DAGs, citation cycles (`Cycle -> Unknown`), `ProductPin` coupling, multi-run two-level reuse, and multi-session `SubagentStop` witness merging + anti-laundering | Every `check` assertion holds at scope bound **and** every planted `Mutant_*` assertion produces a counterexample |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Cross-process OS concurrency & power-loss crash interleavings: `OverlayIndex.tla` (lock-free RO SQLite readers + atomic `rename` swap + crash + `gc`) and `SealCommit.tla` (concurrent edits + `PostToolUse` tainting + `flock`/CAS `seal` + dual-clone merge) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its `\* expect:` invariant |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise safety of Ring 1–3 boundary parsers (`schema.toml`, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`, UTF-8 `SlicePin`, `-U0` diff hunks, JSONL codecs) + `MemFs::explore_cuts` crash conformance | Zero panics/UB + shared conformance suite passes on both fault-injecting `MemFs` and `RealFs` |
| **6** | **Executable Basis Gate (`tests/basis.rs`)** | Workflow completeness across `T01–T33` at $k \le 3$ (Collet C1–C5) + Tier-1 deletion irredundancy across all 14 CLI commands | Pure `effects = []` compile-time `include_str!` BFS; `33/33` PASS; removing any owned command breaks $\ge 1$ task |

### Writing Charon/Aeneas-Clean Ring 0 Rust
- Never shadow kernel module names (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) or Lean keywords (`given`, `match`, `end`, `where`) with local variables or parameters.
- Never use `==`/`!=` or `#[derive(PartialEq)]` on structs holding `Option`, or `?` on `Option` (use explicit `match` / `same_*` helpers).
- Never use closures, iterator combinators, `as` casts, slice indexing `s[i]`, or negated range bounds. Use explicit `while` loops with `slice.get(i)` and `checked_*`.
- Exclude `Debug` and test-only items in `[package.metadata.charon] exclude = [...]`.

---

## 4. Workflow & The Survival Rule

- **Spec + Model $\to$ Proof $\to$ Code:** Every behavioral change updates its RFC/model contract first, verifies relational/protocol changes in Alloy or TLC when applicable, proves Ring-0 decisions in Lean 4 + `Audit.lean` calibration, and then wires Ring 1–4 code and tests tagged with axiom and task IDs (`W1..W8`, `M1..M3`, `T01..T33`).
- **The Survival Rule:** An artifact stays in the repo only if it is (1) a machine-checked proof or formal model about the shipped design, (2) a test guarding user-visible behavior or `T01–T33` basis completeness, or (3) a counterexample mutant that calibrates a check. No committed logs, scratch dumps, or manual evidence ledgers.
- **Zero-Leftover Decommissioning:** Evolve in place; never leave `_v2` modules, deprecated aliases, or dead diagnostic codes behind. Delete superseded artifacts in the same PR.
- **Containerized Gates:** Once M1 container images land, run `test`, `proofs`, `model` (Alloy + TLC), and `e2e` inside pinned BuildKit images rather than relying on host toolchains.
