# World charter: tally v1

Status: **draft, awaiting owner sign-off** (Steps 1–4 design stage; no shipped Rust code yet).
Brief: [docs/v1/decision-brief.md](decision-brief.md) (draft, unsigned).

## 1. The world

### Environment: laptop and rotating ephemeral machines
Work happens for one person and their coding agents across two kinds of clones:
- A long-lived **laptop** clone used interactively and occasionally offline.
- **Rotating ephemeral space machines** spun up for tasks and destroyed afterwards; everything not pushed to Git is lost immediately when a machine disappears.

Git `push` and `pull` through `origin` is the sole durable transport. There is zero machine-local durable state, zero persistent local lock, and zero daily signing key ceremony.

### Entities
| Entity | Kind | Store | Role |
|---|---|---|---|
| `plane_a_records` | durable | `.tally/records` | Immutable content-addressed JSON records keyed by SHA-256 ID (claims, evidence, refutations, tasks, checkpoints, run events, gate receipts) |
| `source_tree` | external | `.` | Tracked repository files referenced read-only by `SlicePin`s, plus plain Git-reviewed `.tally/gates/*.toml` obligation specs |
| `overlay_index` | ephemeral | `.git/tally/index` | Optional derived cache rebuilt purely from `.tally/records`; deleting it changes no answer |
| `git_origin` | external | remote Git | Synchronizes `.tally/records` and `source_tree` across laptop and ephemeral machines |

### Actors
| Actor | Capability |
|---|---|
| Human engineer | Switches between laptop and rotating ephemeral machines; edits code and `.tally/gates/*.toml`; pushes and pulls Git |
| Coding agent | Any external coding-agent harness; forgets across compactions and machine replacements; reads and appends records |
| Outside host / crash actor | Edits, shifts, or deletes pinned files; terminates writes mid-flight (`SIGKILL`) leaving `.tmp-*` debris; tampers, duplicates, or deletes `.tally/records` files; destroys an ephemeral machine |

### Verbs (9 orthogonal primitives, 1 authority boundary: `git-epistemic-ledger`)
- **Write `plane_a_records`:** `init` (create store), `record` (append content-addressed claim/evidence/refutation/task/checkpoint with live-hashed `SlicePin`s), `run` (`start|checkpoint|close|list` immutable run records), `gate` (`run` appends a verified gate evidence record; `check|status` observe).
- **Read-only observers (`plane_a_records` + `source_tree`):** `find` (search records and `why` path:line provenance), `stale` (4-way `SlicePin` evaluation + `collet.loc.v1`), `impact` (direct + transitive affected records and owed single-closure $M$ gates), `packet` (deterministic byte-bounded handover projection), `verify` (honest `verify_range` over raw records and live tree bytes).

### Out of v1 scope (split out cleanly)
- Signed Plane-B trust-root / operator key-rotation ceremonies (`Operator(base)`).
- OS sandboxing (`box`) and candidate worktrees.
- Seven machine-local durable side stores (drafts, outbox, hygiene alerts, spool, hook telemetry, witness traces, local locks).

### Assumptions
- **AS1:** SHA-256 is collision-resistant.
- **AS2:** Writing a temp file, calling `fsync`, and renaming into `.tally/records/<sha256>.json` publishes a complete file atomically or leaves only ignorable `.tmp-*` debris.
- **AS3:** Git transports committed `.tally/records/` files intact between clones; concurrent content-addressed additions merge without filename collisions.

### Typed seams
| Seam | Direction | Producer verb(s) | Format |
|---|---|---|---|
| `tally.record.v1` | produces | `record`, `run`, `find` | Streaming JSONL |
| `tally.packet.v1` | produces | `packet` | Streaming JSONL |
| `tally.impact.v1` | produces | `impact` | Streaming JSONL |
| `collet.loc.v1` | produces | `stale`, `find`, `impact` | 7-field Collet JSONL |

## 2. Objectives

### O1. Safety: immutable content-addressed ledger and honest `verify_range`
Every record in `.tally/records` has `id == sha256(canonical_bytes(payload))`, all parent links exist and are acyclic, and every `base..head` range is append-only monotone (`base ⊆ head`). `verify_range` computes every integrity, parent, cycle, monotonicity, and pin fact directly from raw record and file bytes—never accepting caller-supplied `RangeFacts` or an unsigned `"hermetic": true` flag.
- **Protects:** Tasks 2, 3.
- **Check:** Relational Alloy 6 model (`models/relational/TallyV1.als`) + executable multi-machine world (`models/rust-world/`).

### O2. Faithfulness: 4-way `SlicePin` staleness, Kleene standing, and single-closure $M$ admission
`SlicePin` classifies every pinned file slice as `Ok` (exact slice match), `Moved` (unique shifted match in the same path), `Stale` (modified bytes or ambiguous duplicate shift), or `Gone` (missing file or out-of-bounds). Monotone Kleene 3-valued fixpoint evaluation propagates staleness (`Unknown`) and intact refutations (`No`) order-independently across the DAG. `impact` and `gate check` evaluate single-closure $M$ obligations (`mount_globs`) directly from live tree bytes and non-vacuous negative controls, refusing admission on unmet obligations, vacuous controls, or stale/gone pins on changed paths.
- **Protects:** Tasks 2, 3.
- **Check:** Relational Alloy 6 model (`models/relational/TallyV1.als`) + executable multi-machine world (`models/rust-world/`).

### O3. Continuity: lossless laptop ↔ rotating ephemeral machine handover
All durable knowledge lives in `.tally/records`. Concurrent appends on a laptop and an ephemeral machine merge conflict-free via Git. A `SIGKILL` mid-write leaves at most ignored `.tmp-*` debris without corrupting existing records. Destroying an ephemeral machine loses zero pushed work, and a fresh clone immediately reproduces identical standing, staleness, impact, gate admission, and a deterministic byte-bounded `packet` (`total_bytes <= budget_bytes`).
- **Protects:** Tasks 1, 4.
- **Check:** Executable multi-machine world (`models/rust-world/`: exhaustive BFS with `SIGKILL` + machine vanish, 10,000-schedule proptest, real Git/FS replay, and `froe --facts`).

## 3. Open decisions for owner sign-off

| ID | Question | Options | Proposed | Strongest evidence against |
|---|---|---|---|---|
| D1 | Does `verify` fail on `Stale` pins by default, or only on `Gone` pins and integrity errors? | (a) Fail on both `Stale` and `Gone` (strict default); (b) Integrity + `Gone` only | **(a)** Strict default keeps stale premises visible at merge boundaries | Refactors that intentionally invalidate old notes require updating or refuting them before `verify` exits 0 |
| D2 | Should `gate run` write its receipt directly into `.tally/records`, or remain read-only and pipe into `record`? | (a) `gate run` writes content-addressed evidence to `.tally/records`; (b) Read-only `gate`, pipe to `record` | **(a)** One atomic command avoids copy-paste drift between runner and ledger while keeping 1 durable store | Adds a fourth mutating verb on `plane_a_records` |

## 4. Acceptance record

Pending owner review and cross-maker sign-off on Steps 1–4 before Step 5 implementation.
