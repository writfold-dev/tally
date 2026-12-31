> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — binding open-schema judgments, negative refutations, and cryptographically or hermetically verified receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing zero-trust boundary admission across mutation, commit sealing, and egress.**

# AGENTS.md — Working Agreements & Iron Laws for `tally`

Read this file and the [RFC Registry](docs/rfcs/README.md) before modifying anything. `tally` is a diamond-pure, formally verified distillation designed to stay compact (`~19,500` prod Rust SLOC), domain-universal, mathematically honest about trust boundaries, and permanently immune to over-indexing and feature creep.

---

## 1. The Five Iron Laws (Non-Negotiable)

### Iron Law 1 — NO "Accept RFCs by Default" & Dual Static + Behavioral Irredundancy
- **No agent may mark an RFC `Accepted` on its own.** Every new RFC, CLI command, CLI flag, persisted record shape, or Ring-0 kernel calculus change requires **explicit owner sign-off**.
- **Basis Admission Gate:** Any proposed command, flag, or subsystem must:
  1. Name a concrete domain-outcome workflow in `docs/basis/tasks.toml` (`T01–T33`, defined purely by domain input/output carriers without circularly naming CLI flags) that it moves from `FAIL` $\to$ `PASS` at $k \le 3$ under closures **C1–C5**;
  2. Pass the pure `tests/basis.rs` **14-command deletion irredundancy check**; and
  3. Carry a 1-to-1 tagged executable behavioral test in `tests/e2e_basis.rs` (`// basis: Txx`, enforced by `scripts/check_basis_e2e.py`) running the real `tally` binary.
- If `git`, `collet` (`seam`, `stride`, `reel`, `gauge`), `strop`, `duckdb`, `tauten`, `rg`/`fd`/`sd`/`xh`, or an external coding agent (`agy`, `claude`, `pi`, standalone harness) already composes to solve the workflow in $k \le 3$, **refuse the feature**.

### Iron Law 2 — Anti-Over-Indexing, Zero Domain Nouns & Zero Harness Nouns in Ring 0
- **Zero domain, org-workflow, or harness-specific nouns in Ring 0–2 Rust types, diagnostics, or `T01–T33`.** Never hardcode domain sorts (`Decision`/`Finding` enums) or Claude/harness hook names (`SubagentStop`, `PostToolUse`, `PreToolUse`, `PreCompact`) in `tally-kernel`, `tally-records`, `tally-engine`, or `docs/basis/tasks.toml`. Harness event translation lives exclusively in Ring 4's thin `< 1,000` SLOC `tally hook` adapters.
- **One universal epistemic object (`Judgment`):** Every project-specific vocabulary of record kinds (`[[kinds]]`) and typed link relations (`[[link_types]]`) lives **100% as user data** in `.tally/schema.toml`, lowered to `kind_tag: u32` at the Ring 1 $\to$ Ring 0 boundary.
- **Forbidden over-indexed subsystems:**
  - **NO** `tally fact`, **NO** `tally draft`, **NO** `tally flow`.
  - **NO** `.tally/sources.toml` crawler scheduler, **NO** HTTP fetchers, **NO** background daemons.
  - **NO** `DenyCommandPattern` regex command filters, **NO** `wait-loop`, **NO** `chat-shape`, **NO** `brief-check`, **NO** prose checklists, **NO** delivery-mode matrices, **NO** built-in Vale profiles. Unconditional prohibitions are expressed purely via `Obligation { accept: ∅ }` on `{Mutate, Seal, Egress}`.

### Iron Law 3 — Permanent Physical Scope & Honest Trust Roots (Zero Network, Zero Chat TUI, Zero CMDB)
- **Zero `"net"` authority anywhere in `tauten.v2.toml`** — across every crate (`tally-kernel`, `tally-records`, `tally-engine`, `tally-host`, `tally-cli`, `tally`, `tally-basis-tests`). Multi-repo Git lookups execute strictly offline with `GIT_NO_LAZY_FETCH=1` (`PromisorMissing -> Unknown`), cryptographic signature verification uses offline pure-Rust Ed25519 / OpenSSH `SSHSIG` public keys anchored in `.tally/trust.toml` at `policy(base)`, and external bytes enter solely via `tally ingest` pipes into portable Git-tracked `.tally/blobs/` CAS.
- **Zero-Trust Verification & Honest Hook Framing:**
  - Never treat unsigned JSON receipts in `.tally/runs/` or bare `--by <name>` strings as authenticated truth! `tally verify(base, head)` is **timeless** (zero `Clock` port!) and accepts an owed `policy(base)` obligation **only** via (a) live hermetic `bwrap` re-execution (`--exec`, mounting only `scope ∪ inputs` RO + non-vacuous negative controls), (b) an offline Ed25519 signature from a `TrustedVerifier` key in `TrustRoot(base)` over a `hermetic: true` receipt, or (c) an `Operator`-signed `HumanAttested` / single-tree `BreakGlassWaiver`.
  - Inside `tally box`, `.git` and `.tally/` are `--ro-bind`, and boxed processes write solely to `$TALLY_OUTBOX`, which the host promoter stamps unconditionally as `(AgentUntrusted, Modality::Reported)`.
  - Hooks-only mode (`!box`) is an explicit **cooperative workflow guardrail & `< 15 ms` telemetry sensor**, never misrepresented as an OS security boundary.
- **Portable `.tally/blobs/` CAS vs Non-Git XDG Spool/Telemetry:** Cited `BlobPin` payloads and `-U0` seal hunk manifests live in Git-tracked `.tally/blobs/sha256/` (portable across every clone); ephemeral verifier stdout/stderr spill logs, 4-state `O_APPEND` hook telemetry, and session-local witness traces stay exclusively in `$XDG_STATE_HOME/tally/{spool,telemetry,traces}/` (zero `git status` dirtiness).

### Iron Law 4 — Zero-Ratchet Tauten v2.11 Discipline
- **Zero debt, zero ratchets, zero baselines.** Never create `tauten-structure-ratchet.toml`, `tauten-modules-ratchet.toml`, or `tauten-baseline.json`. Never widen an effect budget or `external_deps` allowlist to silence a check.
- Pin `ghcr.io/tauten-dev/tauten-cli:v2.11.1` and `ghcr.io/tauten-dev/tauten-lean:v2.11.1` by immutable digest in Dockerfiles.
- `[dependencies_policy] deny = ["openssl", "openssl-sys", "native-tls", "reqwest", "ureq", "hyper", "curl"]` — static Linux x86_64 `musl` binary only (`PLATFORM-LINUX-X64`).
- No `unwrap`, `expect`, `panic!`, slice indexing `s[i]`, unchecked arithmetic, `todo!`, `dbg!`, or `#[allow]` outside tests (`overflow-checks = true` in release). Outside Ring 0, rare lint exceptions use `#[expect(lint, reason = "...")]`; Ring 0 has **none**.
- Prove the gate is live via non-workspace `tests/tauten-planted/` asserting exact detections of `TAU-E001` (direct, transitive & planted `"net"`), `TAU-M002`, `TAU-M004`, `TAU-M005`, `TAU-P002`, `TAU-R006`, `TAU-A020`, `TAU-U003`.

### Iron Law 5 — Architectural Scale Bands & Hard Operational Budgets
- **Advisory SLOC scale band (NOT a hard CI gate):** Aim for a compact **`~15k–25k` prod Rust SLOC** workspace so the codebase stays fast to read, audit, and prove — never golf code or trip implementers over a rigid total line-count ceiling; Tauten's per-function cognitive-complexity and nesting rules enforce real modularity:
  - Ring 0 `crates/tally-kernel`: compact **`~3k–5k` prod SLOC** target across **5 pure `#![no_std]` calculi** (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) so Charon/Aeneas extraction stays fast.
  - Rings 1–4 (`tally-records`, `tally-engine`, `tally-host`, `tally-cli` + `tally`): keep each ring lean and single-purpose, with `tally hook` staying a thin translator layer rather than duplicating engine logic.
- **CLI surface:** **14 orthogonal command groups** (`init`, `record`, `find`, `ingest`, `stale`, `impact`, `run`, `witness`, `gate`, `packet`, `box`, `seal`/`verify`, `why`, `hook`/`gc`/`doctor`).
- **`RunEvent` / `OutboxEntry` / `LedgerEvent` persisted size ceiling (hard type invariant):** `#[tauten::refined(byte_len <= 16384, serde)]`.
- **Lean 4 proof + `Tauten.Calibrate` wall-clock target:** **`< 2–3 minutes`** end-to-end across all **25 calibrated theorems**.
- **Warm read/hook latency target (C3):** **`< 15 ms`** p95 lock-free over `I(HEAD:.tally) ⊕ Δ_dirty` (zero `CURRENT` pointer).

---

## 2. Strict 5-Ring Workspace Architecture

Dependencies point strictly **inward** (`require_component_coverage = true`, closed `allowed_deps` and `external_deps`):

| Ring | Crate | Effects (`tauten.v2.toml`) | Allowed Deps | Responsibility |
| :--- | :--- | :--- | :--- | :--- |
| **Ring 0** | `crates/tally-kernel` | `[]` (`external_deps = []`) | `[]` | `#![no_std]`, `#![forbid(unsafe_code)]`, 0 deps, 0 floats/panics/indexing; 5 pure calculi (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) extracted via Charon+Aeneas (`split = "module"`) & proved in Lean 4 (25 calibrated theorems). |
| **Ring 1** | `crates/tally-records` | `[]` | `["tally_kernel"]` | `.tally/schema.toml` & `.tally/trust.toml` codecs, pure offline Ed25519 signature verifier, universal `Judgment` Markdown + `⟦cite …⟧`, append-only `LedgerEvent` & `<= 16 KiB` refined `RunEvent`/`OutboxEntry`/`BreakGlassWaiver`, `Obligation`, `HookEventRow`, `#[tauten::persisted]` JSONL & `collet.loc.v1`. |
| **Ring 2** | `crates/tally-engine` | `[]` | `["tally_kernel", "tally_records"]` | Narrow ports (`FsRead`, `Fs`, `GitRead`, `GitHost`, `IndexRead`, `IndexWrite`, `TelemetryAppend`, `SpoolStore`, `Signer`, `Spawn`, `Sandbox`, `Clock`), crash-exploring fakes, and pure drivers (`verify` without `--exec` omits `Clock`/`Spawn`/`Fs`!). Never names `std::*` I/O or `tally-host`. |
| **Ring 3** | `crates/tally-host` | `["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**); `host_pure` locked to `[]` | `["tally_kernel", "tally_records", "tally_engine", "host_pure"]` | Narrow `tauten::cap` adapters: offline `gix` ODB/blame/diff/notes (`GIT_NO_LAZY_FETCH=1`, `refs/tally/seals`), atomic temp+fsync+rename FS, `O_APPEND` XDG telemetry & SHA-256 log spool, tree-SHA `rusqlite` RO/RW FTS5+trigram store, hermetic `bwrap`+seccomp runner (`scope ∪ inputs` RO + `$TALLY_OUTBOX`), host Ed25519 signer & `flock`+CAS `git` seal. |
| **Ring 4** | `crates/tally-cli` | `[]` | `["tally_kernel", "tally_records", "tally_engine"]` | `clap` CLI for the 14 command groups, `fn(args, ports, out) -> Result<Outcome, Report>`, `Output` injection, structured diagnostics, `< 1,000` SLOC `tally hook` harness translators. Never names `tally-host`. |
| **Edge** | `crates/tally` | Minimal `#[tauten::startup]` (**zero `"net"`!**) | All internal crates | Thin `main.rs`: mints narrow `tauten::cap` authority once in `#[tauten::startup]`, wires Ring 3 adapters into Ring 4, static `musl` binary. |

### Tauten v2.11 Trigger Table

| When you write… | Use | Enforced by |
| :--- | :--- | :--- |
| Filesystem, Git, index, spool, telemetry, signing, clock, or process I/O in Rings 0–2 & 4 | Narrow port trait from `tally_engine::port` (`FsRead`/`GitRead`/`IndexRead` only for timeless `verify` & pure reads) | `TAU-E001` |
| System I/O in `tally-host` | Narrow `tauten::cap::*` slice minted once in `#[tauten::startup]` in `crates/tally/src/main.rs` | `TAU-S050`, `TAU-S051`, `TAU-E001` |
| Index publish, commit seal, or `bwrap` candidate worktree + `$TALLY_OUTBOX` transaction | `#[tauten::must_finish]` linear transaction handle (`IndexPublishTx`, `SealTx`, `SandboxTx`) | `TAU-R006` |
| Any `.tally/` record, `LedgerEvent`, `RunEvent`, `OutboxEntry`, `HookEventRow`, `--jsonl` row, or `collet.loc.v1` | `#[tauten::persisted]` + `cargo tauten persisted --record` (`tauten-persisted.lock`) | `TAU-P001`, `TAU-P002` |
| Bounded `RunEvent` / `OutboxEntry` / `LedgerEvent` byte ceiling (`<= 16384`) or canonical slugs/spans | `#[tauten::refined(byte_len <= 16384, serde)]` | Compiler + `TAU-P001` |
| Decision, cycle fold, semilattice join, or admission logic | Pure function in `crates/tally-kernel` proved in Lean 4; elsewhere `#[tauten::pure]` | `proofs` gate, `TAU-E001` |

---

## 3. Non-Overlapping Formal Verification Matrix

Every failure class has **one** authoritative verifier — zero duplicate shadow models, zero proof theater (full contract in [RFC 5](docs/rfcs/2026-12-31-verification-boundaries-and-formal-models.md)):

| # | Verifier | Exact Boundary Owned | Non-Vacuity / Calibration Rule |
| :--- | :--- | :--- | :--- |
| **1** | **Tauten v2.11 (`cargo tauten check`)** | Ring purity (`effects = []`), workspace-wide zero `"net"`, timeless `verify` zero-`Clock` port purity, inward DAG, startup capabilities, `tauten-persisted.lock`, `#[tauten::must_finish]`, `#[tauten::refined]`, `[structure]` ceilings | Zero ratchets/baselines + `tests/tauten-planted/` must trigger every planted rule ID |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional & adversary-unreachability proofs of all **25 theorems** across the 5 Ring-0 calculi (`verify_soundness`, `pr_adversary_cannot_forge_verify`, `outbox_promotion_never_escalates_modality`, `cycle_fold_order_independent`, `semilattice_join_laws`, `slice_pin_unrelated_edit_stays_intact`, `timeless_verify_clock_independent`, `account_conservation_and_non_vacuous_controls`, `live_direct_witness_requires_post_cut_read_and_distinct_delegation`, `packet_liveness_under_resolution`, etc.) | Zero `sorry`/`native_decide`/`bv_decide`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` in **`< 2 min`** |
| **3** | **Alloy 6 (`models/relational/*.als`)** | Bounded relational graph invariants: open-schema typed `links`, Tarjan SCC citation cycles + `Lifecycle` in `v_eff`, 4-way `SlicePin` & `ProductPin` coupling, hermetic/signed two-level reuse, and post-cut `DirectRead` vs `DelegatedRead` witness separation | Every `check` assertion holds at scope bound **and** every planted `Mutant_*` assertion produces a counterexample |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Cross-process OS concurrency & power-loss crash interleavings: `OverlayIndex.tla` (16-worktree `HEAD:.tally` tree-SHA RO SQLite snapshots + atomic `rename` + `gc`, zero `CURRENT` pointer) and `SealCommit.tla` (`flock`/CAS `seal` + trailers/`.tally/blobs/`/`refs/tally/seals` + two-plane merge) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its `\* expect:` invariant |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise safety of Ring 1–3 boundary parsers (`schema.toml`, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, Ed25519 signature envelopes, JSONL codecs) + `MemFs::explore_cuts` crash conformance | Zero panics/UB + shared conformance suite passes on both fault-injecting `MemFs` and `RealFs` |
| **6** | **Executable Basis & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | Domain-outcome workflow completeness across `T01–T33` at $k \le 3$ (Collet C1–C5), 14-command deletion irredundancy, **and** 1-to-1 E2E behavioral execution of the real `tally` binary | Pure `effects = []` BFS + `check_basis_e2e.py` 1-to-1 behavioral E2E pass (`33/33`) |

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
