> **Tally is a model-free, network-free, Git-native epistemic ledger and capability gatekeeper that binds project decisions, negative findings, and mechanical verification receipts to content-addressed slices of a repository — projecting bounded, anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness) and refusing promotion (`seal`/`verify`) whenever a claim's or gate's witnessed bytes have drifted.**

# AGENTS.md — Working Agreements & Iron Laws for `tally`

Read this file and the [RFC Registry](docs/rfcs/README.md) before modifying anything. `tally` is a clean-slate, formally grounded distillation designed to stay small (~18,000 prod Rust SLOC), sharp, and permanently immune to the feature trap.

---

## 1. The Iron Laws (Non-Negotiable)

### Iron Law 1 — NO "Accept RFCs by Default"
- **No agent may mark an RFC `accepted` on its own.** Every new RFC, record sort, CLI command, CLI flag, or Ring-0 kernel addition requires **explicit owner sign-off**.
- **Basis Admission Gate:** Any proposed command, flag, sort, or subsystem must name a concrete failing workflow in `docs/basis/tasks.toml` that it moves from `FAIL` $\to$ `PASS` at $k \le 3$ (under closures C1–C5) **and** pass the `tests/basis.rs` **irredundancy check** (removing the owned capability must break at least one basis task).
- If `git`, `collet` (`seam`, `stride`, `reel`, `gauge`), `strop`, `duckdb`, `tauten`, `rg`/`fd`/`sd`, or an external coding agent (`agy`, `claude`, `pi`, standalone harness) already composes to solve the workflow in $k \le 3$, **refuse the feature**.

### Iron Law 2 — Permanent Scope Boundary (Zero Chat TUI, Zero Network, Zero CMDB)
- **Zero `"net"` authority anywhere in `tauten.v2.toml`.** `tally` never calls an LLM, never opens an HTTP client, and never manages provider OAuth tokens.
- **Zero custom TUI.** Interactive viewing, fuzzy picking, and jumping to code belong to Collet (`seam`, `stride pick`) and `strop` via `Stream<Rec<s>>` (`--jsonl`) and `collet.loc.v1` (`--locs`).
- **Separate Harness Product:** Interactive agent harnesses live in their own repository under `writfold-dev` and integrate with `tally` exclusively through `tally packet`, `tally box`, `tally seal`, `tally verify`, `tally hook`, and `--jsonl`/`--locs`.
- **Closed 4-Sort Ledger:** Only `Decision`, `Finding` (including `Negative`), `Gate`, and `Run` (`RunEvent`). Never introduce custom ontology/CMDB asset graphs, `.vocab`/Alloy DSLs, prose-rule engines, checklists, or flow-enforcement state machines.

### Iron Law 3 — Zero-Ratchet Tauten v2.11 Architecture
- **Zero debt, zero ratchets, zero baselines.** Never create `tauten-structure-ratchet.toml`, `tauten-modules-ratchet.toml`, or `tauten-baseline.json`. Never widen an effect budget or `external_deps` allowlist to silence a gate.
- Pin Tauten v2.11 (`ghcr.io/tauten-dev/tauten-cli:v2.11.1` and `ghcr.io/tauten-dev/tauten-lean:v2.11.1`) by immutable digest once CI/Dockerfiles land.
- `[dependencies_policy] deny = ["openssl", "openssl-sys", "native-tls"]` — static `musl` Linux x86_64 binary only (`PLATFORM-LINUX-X64`).
- No `unwrap`, `expect`, `panic!`, slice indexing `s[i]`, unchecked arithmetic, `todo!`, `dbg!`, or `#[allow]` outside tests. Exceptions outside Ring 0 use `#[expect(lint, reason = "...")]`; Ring 0 has none.
- Prove the gate is live with a separate non-workspace `tests/tauten-planted/` fixture asserting exact violations for `TAU-E001`, `TAU-M002`, `TAU-M004`, `TAU-M005`, `TAU-A020`, `TAU-U003`.

### Iron Law 4 — Budget Discipline
- **Workspace target:** ~18,000 prod Rust SLOC total across all 5 rings.
- **Ring 0 (`tally-kernel`) target:** ~3,500 prod Rust SLOC across **exactly 5 calculi**:
  1. `witness` (`CodePin | TreePin | RecordPin | BlobPin` $\to$ `Fresh | Moved | Changed | Gone | Unknown`)
  2. `account` & `tri` (Law U accounted-universe Kleene-3 + negative-control conjunction)
  3. `evidence` (stratification `Reported < Attested < Verified`, anti-laundering, newest-bound deciding receipt, cross-worktree scope-digest reuse)
  4. `packet` (budget-monotone handover projector $\pi_W$ with `complete` / `omitted_required` integrity)
  5. `provenance` & `authority` (hunk-cover / rebase-hop attribution + narrow `box`/`seal` capability checks)
- **Full Lean 4 proof + `Tauten.Calibrate` budget:** **< 2 minutes** end-to-end.
- **Harness bridge (`tally hook`) budget:** **< 1,000 prod Rust SLOC** total across `claude`, `pi`, `agy`, standalone harness, and `git`.
- **Warm read/hook latency (C3):** **< 15 ms** lock-free over `index(HEAD) ⊕ dirty`.

---

## 2. Strict 5-Ring Workspace Architecture

Dependencies point strictly **inward** (down the table). No ring may skip inward constraints or import an outer ring.

| Ring | Crate | Effects (`tauten.v2.toml`) | Allowed Deps | Responsibility |
| :--- | :--- | :--- | :--- | :--- |
| **Ring 0** | `crates/tally-kernel` | `[]` (`external_deps = []`) | `[]` | `no_std`, `#![forbid(unsafe_code)]`, 0 deps, 0 floats/panics/indexing; the 5 pure calculi; extracted via Charon+Aeneas & proved in Lean 4 (`proofs/`). |
| **Ring 1** | `crates/tally-records` | `[]` | `["tally_kernel"]` | Closed 4-sort codecs (`Decision`, `Finding`, `Gate`, `RunEvent`), path-determined IDs, citation tokens, `#[tauten::persisted]` streaming JSONL (`Stream<Rec<s>>`) and `collet.loc.v1` wire types (zero array envelopes!). |
| **Ring 2** | `crates/tally-engine` | `[]` | `["tally_kernel", "tally_records"]` | Port traits (`FsRead`, `Fs`, `GitRead`, `GitHost`, `IndexRead`, `IndexWrite`, `Spawn`, `Sandbox`, `Clock`), in-memory crash-exploring fakes, and pure drivers (overlay index query, staleness, gate + negative-control runner, packet projector, `seal`, `verify`, `gc`). Never names `std::fs`/`process`/`env`/clock or `tally-host`. |
| **Ring 3** | `crates/tally-host` | `["fs.read", "fs.write", "process", "clock", "env"]` (zero `"net"`!); `host_pure` locked to `[]` | `["tally_kernel", "tally_records", "tally_engine", "host_pure"]` | Narrow `tauten::cap` adapters: `gix` read-only ODB/blame/diff, atomic temp+fsync+rename FS, `rusqlite` FTS5/trigram store, `bwrap` + seccomp containment runner, host `git` seal executor. |
| **Ring 4** | `crates/tally-cli` | `[]` | `["tally_kernel", "tally_records", "tally_engine"]` | `clap` CLI definitions, ~14 command handlers `fn(args, ports, out) -> Result<Outcome, Report>`, `Output` abstraction, structured diagnostic rendering, thin `hook` emitters. Never names `tally-host`. |
| **Edge** | `crates/tally` | Minimal `#[tauten::startup]` minting | All internal crates | Thin binary `main.rs`: mints `tauten::cap` authority once in `#[tauten::startup]`, wires Ring 3 adapters into Ring 4, static `musl` release binary. |

### Tauten v2 Trigger Table (What to Reach For)

| When you write… | Use | Enforced by |
| :--- | :--- | :--- |
| Filesystem, Git, index, clock, env, or subprocess I/O in Rings 0–2 & 4 | Narrow port trait from `tally_engine::port` (`FsRead`/`GitRead`/`IndexRead` for read-only verbs) | `TAU-E001` |
| System I/O in `tally-host` | Narrow `tauten::cap::*` slice minted once in `#[tauten::startup]` in `tally/src/main.rs` | `TAU-S050`, `TAU-S051`, `TAU-E001` |
| Atomic crash-safe file publication | `tauten::durable::publish_atomic` / `WriteDir::write` | `TAU-S050`, `TAU-S051` |
| Any on-disk record, index metadata, or `--jsonl` wire output | `#[tauten::persisted]` + `cargo tauten persisted --record` | `TAU-P001`, `TAU-P002` |
| Third-party read-only wire format | Explicit entry in `[persisted].exempt_types` with rationale | `TAU-P002` |
| Bounded numeric/string boundary invariant | `#[tauten::refined(expr, serde)]` | Compiler + `emit-lean` |
| Handle, sandbox session, or transaction that must finish | `#[tauten::must_finish]` | `TAU-R006` |
| Decision logic | Pure function in `tally-kernel` proved in Lean 4; elsewhere `#[tauten::pure]` | `proofs` gate, `TAU-E001` |

---

## 3. Verification Boundaries (Non-Overlapping)

Every verification tool owns **one** non-overlapping boundary:

1. **Lean 4 (`proofs/` via Charon + Aeneas + `Tauten.Calibrate`):** Sole deductive prover for Ring 0 (`tally-kernel`) decisions. Allowed axioms strictly $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$. Zero `sorry`, `native_decide`, `bv_decide`, or `ofReduceBool`. Every audited claim must have a killing mutant (`CALIBRATE_SUMMARY ... failures=0`). **Prove checkers, test tables.**
2. **Executable Basis Gate (`tests/basis.rs`):** Pure (`effects = []`) compile-time BFS reachability + Tier-1 irredundancy check over `docs/basis/tools.toml` and `docs/basis/tasks.toml` (`T01–T24`, $k \le 3$, C1–C5).
3. **Surgical `#[cfg(kani)]` + `libFuzzer`:** Ring 1 record/frontmatter/diff-hunk parsers and Ring 2/3 path/glob/capability canonicalizers.
4. **Crash-Exploring Fakes & Shared Conformance Suite:** Run the same port conformance suite against in-memory `MemFs` (with cut/crash injection) and `RealFs`/`RealGit`/`RealSqlite`.
5. **TLA+ / TLC (`models/`):** Only if/when a cross-process OS lock or concurrent-publication protocol cannot be discharged by single-writer Lean proofs; every property requires a failing mutant under `models/mutants/*.cfg`.
6. **Offline E2E (`e2e/`):** Real `tally` binary against sandboxed `HOME`, real `git`, real `bwrap`, and real `duckdb`/Collet-compatible JSONL pipe assertions.

### Writing Charon/Aeneas-Clean Ring 0 Rust
- Never shadow kernel module names or Lean keywords (`given`, `witness`, `packet`, `evidence`) with local variables/parameters.
- Never use `==`/`!=` or `#[derive(PartialEq)]` on structs holding `Option`, or `?` on `Option` (use explicit `match` / `same_*` helpers).
- Never use closures, iterator combinators, `as` casts, slice indexing `s[i]`, or negated range bounds (`(-N..=N).contains(&x)`). Use explicit `while` loops with `slice.get(i)` and `checked_*`.
- Exclude `Debug` and test-only derives in `[package.metadata.charon] exclude = [...]`.

---

## 4. Development Workflow & The Survival Rule

- **Spec $\to$ Proof $\to$ Code:** Every change starts with its accepted RFC/spec contract, updates Ring 0 + Lean proofs + `Audit.lean` calibrations (if decision logic changes), then wires Ring 1–4 code and tests referencing the claim/task IDs (`W1..W7`, `M1..M3`, `T01..T24`).
- **The Survival Rule:** An artifact stays in the repo only if it is (1) a machine-checked proof about shipped code, (2) a test guarding user-visible behavior or basis completeness, or (3) a counterexample finder that caught a real bug. No committed logs, stale receipts, or manual evidence indexes.
- **Zero-Leftover Decommissioning:** Evolve in place; never leave `_v2` modules, deprecated aliases, or dead diagnostic codes behind. Delete superseded code and update specs in the same PR.
- **Docker-first CI:** Once container gates land in M1, run final verification inside the pinned build/proof images, not merely on the host toolchain.
