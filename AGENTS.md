> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — keeping daily local agent work and shims zero-friction (zero signing prompts!), binding open-schema judgments, negative refutations, and hermetic receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing zero-trust boundary admission across mutation, commit sealing, and merge verification.**

# AGENTS.md — Working Agreements & Iron Laws for `tally`

Read this file and the [RFC Registry](docs/rfcs/README.md) before modifying anything. `tally` is a diamond-pure, formally verified distillation designed to stay compact (`~15k–25k` advisory prod Rust SLOC), effortless in daily local agent workflows, mathematically honest about trust boundaries, and permanently immune to over-indexing and mechanism bloat.

---

## 1. The Five Iron Laws (Non-Negotiable)

### Iron Law 1 — NO "Accept RFCs by Default" & Dual Static + Behavioral Irredundancy
- **No agent may mark an RFC `Accepted` on its own.** Every new RFC, CLI command, CLI flag, persisted record shape, or Ring-0 kernel calculus change requires **explicit owner sign-off**.
- **Basis Admission Gate:** Any proposed command, flag, or subsystem must:
  1. Name a concrete domain-outcome workflow in `docs/basis/tasks.toml` (`T01–T33`, defined purely by domain input/output carriers without circularly naming CLI flags) that it moves from `FAIL` $\to$ `PASS` at $k \le 3$ under closures **C1–C5**;
  2. Pass the pure `tests/basis.rs` **14-command deletion irredundancy check**; and
  3. Carry a 1-to-1 tagged executable behavioral test in `tests/e2e_basis.rs` (`// basis: Txx`, enforced by `scripts/check_basis_e2e.py`) running the real `tally` binary.
- **What the task table shows today:** it is an earlier claim under repair, not evidence, and a pass in it does not show that a command is needed. A proposal also names the task of the decision brief that it serves; the flow's objective checks will replace the table.
- If `git`, `collet` (`seam`, `stride`, `reel`, `gauge`), `strop`, `duckdb`, `tauten`, `rg`/`fd`/`sd`/`xh`, or an external coding agent (`agy`, `claude`, `pi`, standalone harness, Go shims) already composes to solve the workflow in $k \le 3$, **refuse the feature**.

### Iron Law 2 — Anti-Over-Indexing, Zero Domain Nouns & Zero Harness Nouns in Ring 0
- **Zero domain, org-workflow, or harness-specific nouns in Ring 0–2 Rust types, diagnostics, or `T01–T33`.** Never hardcode domain sorts (`Decision`/`Finding` enums) or Claude/harness hook names (`SubagentStop`, `PostToolUse`, `PreToolUse`, `PreCompact`) in `tally-kernel`, `tally-records`, `tally-engine`, or `docs/basis/tasks.toml`. Harness event translation lives exclusively in Ring 4's thin `< 1,000` SLOC `tally hook` adapters.
- **Unified epistemic & mechanical nodes:** Every project-specific vocabulary of record kinds (`[[kinds]]`) and typed link relations (`[[link_types]]`) lives **100% as user data** in `.tally/schema.toml`, lowered to `kind_tag: u32` at the Ring 1 $\to$ Ring 0 boundary. Authored `Judgment`s carry `Reported | Witnessed | HumanAttested`, while a `Receipt` is the sole representation of `Mechanical` verifier evidence (zero dual representation).
- **Forbidden over-indexed subsystems:**
  - **NO** `tally fact`, **NO** `tally draft`, **NO** `tally flow`.
  - **NO** `.tally/sources.toml` crawler scheduler, **NO** HTTP fetchers, **NO** background daemons.
  - **NO** `DenyCommandPattern` regex command filters, **NO** `wait-loop`, **NO** `chat-shape`, **NO** `brief-check`, **NO** prose checklists, **NO** delivery-mode matrices, **NO** built-in Vale profiles. Unconditional prohibitions are expressed purely via `Obligation { accept: ∅ }` on `{Mutate, Seal, Egress}`.

### Iron Law 3 — Low-Friction Two-Tier Trust Model & Permanent Physical Scope (Zero Network, Zero Plaintext Keys)
- **Zero `"net"` authority anywhere in `tauten.v2.toml`** — across every crate (`tally-kernel`, `tally-records`, `tally-engine`, `tally-host`, `tally-cli`, `tally`, `tally-basis-tests`). Multi-repo Git lookups execute strictly offline with `GIT_NO_LAZY_FETCH=1` (`PromisorMissing -> Unknown`), detached signature verification uses offline pure-Rust Ed25519 / OpenSSH `SSHSIG` public keys anchored in `.tally/trust.toml` at `<base>`, and external bytes enter solely by piping real bytes into `tally ingest` (which computes `sha256(stdin)` itself into portable `.tally/blobs/` CAS — never trusting a bare `--sha256` flag!).
- **Two Clean, Low-Friction Operational Tiers:**
  1. **Local Daily Work (Zero Crypto Prompts):** `tally record`, `tally ingest`, `tally stale`, `tally packet`, `tally gate run`, `tally seal`, `tally hook`, and local Go work adapters (`bb-adapter`, `gdocs-readback`) require **zero signing keys and zero YubiKey/passphrase prompts**. Hooks-only mode (`!box`) is an explicit **cooperative `< 15 ms` workflow guardrail & 4-state telemetry sensor**, never misrepresented as an OS security sandbox.
  2. **Merge / CI Gate (`tally verify <base>..<head>`, Timeless, Zero `Clock` Port):**
     - **Default keyless CI re-execution (`--exec`):** Ordinary code PRs verify with zero signing ceremonies by re-executing owed obligations hermetically inside `bwrap` over their **single mounted closure `mount_globs` ($M$)** + content-addressed `toolchain_closure_digest`.
     - **Built-In Multi-PR Invariants:** `verify(base, head)` enforces (a) `is_ancestor(base, head)`, (b) **built-in Plane-B protection** (any diff touching `.tally/{trust,schema,config}.toml` or `.tally/gates/*.toml` requires an `Operator(base)` **detached signature over domain-tagged raw canonical bytes** — never embedded in JSON — or CI `--allow-policy-change` behind `CODEOWNERS`), and (c) **Plane-A monotonicity** (`planeA(base) ⊆ planeA(head)` byte-for-byte over content-addressed Plane-A files, with **zero custom Git notes refs**, unless an `Operator(base)`-signed compaction diff is present).
     - **Zero Plaintext Signing Keys on Disk:** `tally` never stores private keys on disk; rare `Operator` signatures reuse standard SSH/GPG hardware-backed or passphrase-protected keys via `ssh-agent` / `/dev/tty` presence so an unboxed local agent cannot silently sign policy changes.
- **Allowlist `tally box` & Confused-Deputy `.git` Defense:** `tally box` constructs an **allowlist-only** `bwrap` root (`--tmpfs /`, mounting ONLY candidate worktree + RO toolchain closure + RO `.tally/` + RO `.git` linked-worktree pointer + writable `$TALLY_OUTBOX`), invokes host `git` strictly with `--git-dir=<trusted_host_gitdir> -c core.fsmonitor=false -c core.hooksPath=/dev/null`, and drains `$TALLY_OUTBOX` on the host with `O_NOFOLLOW` + regular-file `S_ISREG` checks + `16 KiB`/file-count quota, stamping all entries `(AgentUntrusted, Modality::Reported)`.
- **Portable `.tally/blobs/` CAS vs Non-Git XDG Spool/Telemetry:** Cited `BlobPin` payloads and `-U0` seal hunk manifests live in Git-tracked `.tally/blobs/sha256/`; ephemeral verifier stdout/stderr spill logs, 4-state `O_APPEND` hook telemetry, and session-local witness traces stay exclusively in `$XDG_STATE_HOME/tally/{spool,telemetry,traces}/` (cleaned by local-only `tally gc`).

### Iron Law 4 — Zero-Ratchet Tauten v2.11 Discipline
- **Zero debt, zero ratchets, zero baselines.** Never create `tauten-structure-ratchet.toml`, `tauten-modules-ratchet.toml`, or `tauten-baseline.json`. Never widen an effect budget or `external_deps` allowlist to silence a check.
- Pin `ghcr.io/tauten-dev/tauten-cli:v2.11.1` and `ghcr.io/tauten-dev/tauten-lean:v2.11.1` by immutable digest in Dockerfiles.
- `[dependencies_policy] deny = ["openssl", "openssl-sys", "native-tls", "reqwest", "ureq", "hyper", "curl"]` — static Linux x86_64 `musl` binary only (`PLATFORM-LINUX-X64`).
- No `unwrap`, `expect`, `panic!`, slice indexing `s[i]`, unchecked arithmetic, `todo!`, `dbg!`, or `#[allow]` outside tests (`overflow-checks = true` in release). Outside Ring 0, rare lint exceptions use `#[expect(lint, reason = "...")]`; Ring 0 has **none**.
- Prove the gate is live via non-workspace `tests/tauten-planted/` asserting exact detections of `TAU-E001` (direct, transitive & planted `"net"`), `TAU-M002`, `TAU-M004`, `TAU-M005`, `TAU-P002`, `TAU-R006`, `TAU-A020`, `TAU-U003`.

### Iron Law 5 — Architectural Scale Bands & Hard Operational Budgets
- **Advisory SLOC scale band (NOT a hard CI gate):** Aim for a compact **`~15k–25k` prod Rust SLOC** workspace so the codebase stays fast to read, audit, and prove — never golf code or trip implementers over a rigid total line-count ceiling; Tauten's per-function cognitive-complexity and nesting rules enforce real modularity:
  - Ring 0 `crates/tally-kernel`: compact **`~3k–5k` prod SLOC** target across **5 pure `#![no_std]` calculi** (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) using simple monotone Kleene fixed-point iteration so Charon/Aeneas extraction stays fast.
  - Rings 1–4 (`tally-records`, `tally-engine`, `tally-host`, `tally-cli` + `tally`): keep each ring lean and single-purpose, with `tally hook` staying a thin `< 1,000` SLOC translator layer rather than duplicating engine logic.
- **CLI surface:** **14 orthogonal command groups** (`init`, `record`, `find`, `ingest`, `stale`, `impact`, `run`, `witness`, `gate`, `packet`, `box`, `seal`/`verify`, `why`, `hook`/`gc`/`doctor`).
- **`RunEvent` / `OutboxEntry` / `LedgerEvent` persisted size ceiling (hard type invariant):** `#[tauten::refined(byte_len <= 16384, serde)]`.
- **Lean 4 proof + `Tauten.Calibrate` wall-clock target:** **`< 2 minutes`** end-to-end across all **14 substantive calibrated theorems** (zero quota filler).
- **Warm read/hook latency target (C3):** **`< 15 ms`** p95 lock-free over `I(HEAD:.tally) ⊕ Δ_dirty` (zero `CURRENT` pointer).

---

## 2. Strict 5-Ring Workspace Architecture

Dependencies point strictly **inward** (`require_component_coverage = true`, closed `allowed_deps` and `external_deps`):

| Ring | Crate | Effects (`tauten.v2.toml`) | Allowed Deps | Responsibility |
| :--- | :--- | :--- | :--- | :--- |
| **Ring 0** | `crates/tally-kernel` | `[]` (`external_deps = []`) | `[]` | `#![no_std]`, `#![forbid(unsafe_code)]`, 0 deps, 0 floats/panics/indexing; 5 pure calculi (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) extracted via Charon+Aeneas (`split = "module"`) & proved in Lean 4 (14 substantive calibrated theorems). |
| **Ring 1** | `crates/tally-records` | `[]` | `["tally_kernel"]` | `.tally/schema.toml` & `.tally/trust.toml` codecs, pure detached Ed25519 / `SSHSIG` verifier over domain-tagged canonical byte tuples, content-addressed Plane-A `Judgment` Markdown + `⟦cite …⟧`, `<= 16 KiB` refined `LedgerEvent`/`RunEvent`/`OutboxEntry`, single-mount-$M$ `Obligation`, `HookEventRow`, `#[tauten::persisted]` JSONL & `collet.loc.v1`. |
| **Ring 2** | `crates/tally-engine` | `[]` | `["tally_kernel", "tally_records"]` | Narrow ports (`FsRead`, `Fs`, `GitRead`, `GitHost`, `IndexRead`, `IndexWrite`, `TelemetryAppend`, `SpoolStore`, `Signer`, `Spawn`, `Sandbox`, `Clock`), crash-exploring fakes, and pure drivers (`verify` omits `Clock`!). Never names `std::*` I/O or `tally-host`. |
| **Ring 3** | `crates/tally-host` | `["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**); `host_pure` locked to `[]` | `["tally_kernel", "tally_records", "tally_engine", "host_pure"]` | Narrow `tauten::cap` adapters: offline `gix` ODB/blame/diff/trailers (`GIT_NO_LAZY_FETCH=1`, `--git-dir` + `core.fsmonitor=false`), atomic temp+fsync+rename FS, `O_NOFOLLOW` regular-file outbox drain, `O_APPEND` XDG telemetry & SHA-256 log spool, tree-SHA `rusqlite` RO/RW FTS5+trigram store, allowlist `bwrap`+seccomp runner (`tree ↾ M` RO / `$TALLY_OUTBOX`), SSH/GPG detached signer & `flock`+CAS `git` seal. |
| **Ring 4** | `crates/tally-cli` | `[]` | `["tally_kernel", "tally_records", "tally_engine"]` | `clap` CLI for the 14 command groups, `fn(args, ports, out) -> Result<Outcome, Report>`, `Output` injection, structured diagnostics, `< 1,000` SLOC `tally hook` harness translators. Never names `tally-host`. |
| **Edge** | `crates/tally` | Minimal `#[tauten::startup]` (**zero `"net"`!**) | All internal crates | Thin `main.rs`: mints narrow `tauten::cap` authority once in `#[tauten::startup]`, wires Ring 3 adapters into Ring 4, static `musl` binary. |

### Tauten v2.11 Trigger Table

| When you write… | Use | Enforced by |
| :--- | :--- | :--- |
| Filesystem, Git, index, spool, telemetry, signing, clock, or process I/O in Rings 0–2 & 4 | Narrow port trait from `tally_engine::port` (`FsRead`/`GitRead`/`IndexRead` only for timeless `verify --require-signed` & pure reads) | `TAU-E001` |
| System I/O in `tally-host` | Narrow `tauten::cap::*` slice minted once in `#[tauten::startup]` in `crates/tally/src/main.rs` | `TAU-S050`, `TAU-S051`, `TAU-E001` |
| Index publish, commit seal, or allowlist `bwrap` candidate worktree + `$TALLY_OUTBOX` transaction | `#[tauten::must_finish]` linear transaction handle (`IndexPublishTx`, `SealTx`, `SandboxTx`) | `TAU-R006` |
| Any `.tally/` record, `LedgerEvent`, `RunEvent`, `OutboxEntry`, `HookEventRow`, `--jsonl` row, or `collet.loc.v1` | `#[tauten::persisted]` + `cargo tauten persisted --record` (`tauten-persisted.lock`) | `TAU-P001`, `TAU-P002` |
| Bounded `RunEvent` / `OutboxEntry` / `LedgerEvent` byte ceiling (`<= 16384`) or canonical slugs/spans | `#[tauten::refined(byte_len <= 16384, serde)]` | Compiler + `TAU-P001` |
| Decision, Kleene fixpoint fold, semilattice join, or admission logic | Pure function in `crates/tally-kernel` proved in Lean 4; elsewhere `#[tauten::pure]` | `proofs` gate, `TAU-E001` |

---

## 3. Non-Overlapping Formal Verification Matrix

Every failure class has **one** authoritative verifier — **zero overlap between Lean 4 and Alloy 6**, zero quota-padded definitional restatements (full contract in [RFC 5](docs/rfcs/2026-12-31-verification-boundaries-and-formal-models.md)):

| # | Verifier | Exact Boundary Owned | Non-Vacuity / Calibration Rule |
| :--- | :--- | :--- | :--- |
| **1** | **Tauten v2.11 (`cargo tauten check`)** | Ring purity (`effects = []`), workspace-wide zero `"net"`, timeless `verify` zero-`Clock` port purity, inward DAG, startup capabilities, `tauten-persisted.lock`, `#[tauten::must_finish]`, `#[tauten::refined]`, `[structure]` ceilings | Zero ratchets/baselines + `tests/tauten-planted/` must trigger every planted rule ID |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional proofs of **14 substantive theorems** across the 5 Ring-0 Rust calculi (`verify_soundness_and_ancestry_plane_guards`, `unauthenticated_adversary_cannot_weaken_policy_or_forge_verify`, `kleene_fixpoint_unique_and_order_independent`, `hereditary_verified_standing_and_principal_curation_guard`, `slice_pin_intact_on_disjoint_edit_and_same_path_move_only`, `direct_witness_interval_containment_and_monotone_cut`, `packet_budget_dominance_and_per_run_liveness`, `allowlist_box_plan_ro_git_pointer_and_outbox_non_escalation`, etc.) | Zero `sorry`/`native_decide`/`bv_decide`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` in **`< 2 min`** |
| **3** | **Alloy 6 (`models/relational/TallyAdversary.als`)** | **Reviewed from outside once, found unsound, and repaired by class; no RFC work builds on it until the questions in RFC 5 §4.1 are answered, and the flow's objective checks will replace it.** Bounded temporal **multi-PR adversary state machine** (`bounded-model`, at most 6 commits): ancestry and no rollback for merges through `verify`, `Operator(base)` Plane-B protection with approvals bound to the contents (base policy, head policy), leaked, rotated and revoked keys, the owner's policy override, operator attestations and waivers of a gate, Plane-A monotonicity, principal-ordered curation, per-run `AckStale`, hereditary standing, and single-mounted-set $M$ gate soundness against a ground-truth execution oracle. Not modelled: `Audit` mode, `DemoteToAdvisory`, force-pushes, other repositories, clones with unpushed work, every verb but `verify`, and the Kleene fixpoint (planned in Lean, `Judgment.lean`) | `models/relational/calibrate.py`: every `check` is UNSAT, every `HappyPath_*`, `Attack_*` (submitted and refused) and `Limit_*` `run` is SAT, every change in `controls.json` is noticed, every predicate replaced by true or by false is noticed, and the tauten alloy-referee, which generates all mutants itself, reports no dead clause or flag without a written reason |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Cross-process OS concurrency & power-loss crash interleavings: `OverlayIndex.tla` (16-worktree `HEAD:.tally` tree-SHA RO SQLite snapshots + atomic `rename` + local `gc`, zero `CURRENT` pointer) and `SealCommit.tla` (`O_NOFOLLOW` `$TALLY_OUTBOX` drain + `flock`/CAS `seal` + commit trailers/`.tally/blobs/` + Plane-A merge) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its `\* expect:` invariant |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise safety of Ring 1–3 boundary parsers (`schema.toml`, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`LedgerEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, detached Ed25519/`SSHSIG` envelopes, JSONL codecs) + `MemFs::explore_cuts` crash conformance | Zero panics/UB + shared conformance suite passes on both fault-injecting `MemFs` and `RealFs` |
| **6** | **Executable Basis & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | **The task table is an earlier claim under repair, not evidence; the flow's objective checks will replace it.** Domain-outcome workflow completeness across `T01–T33` at $k \le 3$ (Collet C1–C5), 14-command deletion irredundancy, **and** 1-to-1 E2E behavioral execution of the real `tally` binary | Pure `effects = []` BFS + `check_basis_e2e.py` 1-to-1 behavioral E2E pass (`33/33`) |

### Writing Charon/Aeneas-Clean Ring 0 Rust
- Never shadow kernel module names (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) or Lean keywords (`given`, `match`, `end`, `where`) with local variables or parameters.
- Never use `==`/`!=` or `#[derive(PartialEq)]` on structs holding `Option`, or `?` on `Option` (use explicit `match` / `same_*` helpers).
- Never use closures, iterator combinators, `as` casts, slice indexing `s[i]`, or negated range bounds. Use explicit `while` loops with `slice.get(i)` and `checked_*`.
- Exclude `Debug` and test-only items in `[package.metadata.charon] exclude = [...]`.

---

## 4. Workflow & The Survival Rule

- **Flow $\to$ Spec $\to$ Proof $\to$ Code:** Every behavioral change starts at the step that the project flow (below) gives it, updates its RFC contract first, names the brief task it serves and the charter objectives it touches, checks protocol changes in TLC when applicable, proves Ring-0 decisions in Lean 4 + `Audit.lean` calibration, and then wires Ring 1–4 code and tests tagged with axiom and task IDs (`W1..W8`, `M1..M3`, `T01..T33`). The `T01–T33` table is an earlier claim under repair, not evidence; `TallyAdversary.als` is repaired and awaits an outside review.
- **The Survival Rule:** An artifact stays in the repo only if it is (1) a machine-checked proof or formal model about the shipped design, (2) a test guarding user-visible behavior or `T01–T33` basis completeness, (3) a counterexample mutant that calibrates a check, or (4) a document the owner signs: the decision brief, the world charter, and accepted RFCs, with the family seam ledger (drafts of these stay while they await the owner). The design inventory is a dated snapshot and is not maintained. No committed logs, scratch dumps, or manual evidence ledgers.
- **Zero-Leftover Decommissioning:** Evolve in place; never leave `_v2` modules, deprecated aliases, or dead diagnostic codes behind. Delete superseded artifacts in the same PR.
- **Containerized Gates:** Once M1 container images land, run `test`, `proofs`, `model` (Alloy 6 + TLC), and `e2e` inside pinned BuildKit images rather than relying on host toolchains.

### The Project Flow

`tally` follows the flow of the tauten repository, from "why build it" to proved code and back. The method and its skills live there, under `skills/`: `project-flow`, `world-charter`, `objective-check`, `rust-architecture`, and `second-opinion` (on `main`; not in a release yet). `skills/project-flow` says which step a piece of work is at: read it before new work.

| Document | Where | Status |
| :--- | :--- | :--- |
| Decision brief | [docs/decision-brief.md](docs/decision-brief.md) | Draft, awaiting the owner |
| Inventory | [docs/world-inventory.md](docs/world-inventory.md) | Snapshot of the design at `926b658`; not maintained |
| World charter | [docs/world-charter.md](docs/world-charter.md) | Accepted by the owner on 1 January 2027, as proposed |
| Seam ledger | [docs/family/seam-ledger.md](docs/family/seam-ledger.md) | Shared by tally, haft and kerf |

- **Never** record a proposal as the owner's answer.
- **Never** accept an RFC.
- **Never** remove a feature on your own.
