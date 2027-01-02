# World charter: tally v1

Status: **proposed amendment, awaiting owner sign-off** (Steps 1–4 design stage; no shipped Rust code yet).
Amends: [docs/world-charter.md](../world-charter.md) via [docs/v1/charter-amendment.md](charter-amendment.md) (every objective, decision, assumption, and verb accounted for).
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
| `plane_a_records` | durable | `.tally/records` | Immutable content-addressed JSON records keyed by SHA-256 ID (claims, evidence, refutations, tasks, checkpoints, run lifecycle records, gate receipts) |
| `source_tree` | external | `.` | Tracked repository files referenced read-only by `SlicePin`s, plus plain Git-reviewed `.tally/gates/*.toml` obligation specs |
| `overlay_index` | ephemeral | `.git/tally/index` | Optional derived cache rebuilt purely from `.tally/records`; deleting it changes no answer |
| `git_origin` | external | remote Git | Synchronizes `.tally/records` and `source_tree` across laptop and ephemeral machines |

### Actors
| Actor | Capability |
|---|---|
| Human engineer | Switches between laptop and rotating ephemeral machines; edits code and `.tally/gates/*.toml`; reviews Git diffs; pushes and pulls |
| Coding agent | Any external coding-agent harness; forgets across compactions and machine replacements; reads and appends records; can also edit `.tally/gates/*.toml` on a branch it has write access to |
| Outside host / crash actor | Edits, shifts, or deletes pinned files; terminates writes mid-flight (`SIGKILL` / power loss before directory `fsync`); tampers, truncates, duplicates, or deletes `.tally/records` files; destroys an ephemeral machine |

### Verbs (9 orthogonal primitives, 1 authority boundary: `git-epistemic-ledger`)
- **Write `plane_a_records`:** `init` (create store), `record` (append content-addressed claim/evidence/refutation/task/checkpoint with live-hashed `SlicePin`s), `run` (`start|checkpoint|close|list` immutable run records), `gate` (`run` appends a verified gate evidence record; `check|status` observe).
- **Read-only observers (`plane_a_records` + `source_tree`):** `find` (search records and `--why` path:line provenance), `stale` (4-way `SlicePin` evaluation + `collet.loc.v1`), `impact` (direct + transitive affected records, base-anchored owed gates, and loosened-gate diff), `packet` (deterministic byte-bounded handover projection), `verify` (honest `verify_range` over raw records and live tree bytes).

### Explicit v1 scope limits & trust boundary
- **Split out of v1 (see [charter-amendment.md](charter-amendment.md)):** signed Plane-B trust-root/key-rotation ceremonies (future `policy`), OS sandboxing & candidate worktrees (future `box`), and 7 machine-local durable side stores.
- **In-tree `.tally/gates/*.toml` limit:** Without an external trust root in v1, an agent with write access to a branch can edit `.tally/gates/*.toml` in the same commit. To close silent gate weakening, `impact` and `gate check` ALWAYS evaluate the candidate against the **union of the `base` commit's gates and `head`'s gates** (`base ∪ head`), explicitly report every removed or narrowed `base` gate (`loosened_gates`), and **refuse admission** on any loosened `base` gate unless explicitly acknowledged in review. Ultimately, accepting a loosened gate change rests on human review of the Git diff.

### Assumptions
- **AS1:** SHA-256 is collision-resistant.
- **AS2 (Filesystem crash semantics):** Writing `.tmp-<nonce>`, calling `fsync(file)`, and calling `rename` to `.tally/records/<sha256>.json` does not guarantee survival across power loss without directory `fsync`: losing an in-flight record **whole** before the command returns exit `0` is an allowed outcome (the caller never received success), and leftover `.tmp-*` files are ignored by all readers. If a half-written or corrupted file ever appears at a final `.tally/records/<sha256>.json` path, its parse or content-hash check fails, classifying it as **`tampered`** so `verify` exits red (`1`) until the corrupt file is removed or repaired.
- **AS3:** Git transports committed `.tally/records/` files intact between clones; content-addressed filenames prevent add/add filename collisions on merge.

### Typed seams
| Seam | Direction | Producer verb(s) | Format |
|---|---|---|---|
| `tally.record.v1` | produces | `record`, `run`, `find` | Streaming JSONL |
| `tally.packet.v1` | produces | `packet` | Streaming JSONL |
| `tally.impact.v1` | produces | `impact` | Streaming JSONL |
| `collet.loc.v1` | produces | `stale`, `find`, `impact` | 7-field Collet JSONL |

## 2. Objectives

### O1. Safety: immutable content-addressed ledger and honest `verify_range`
Every record in `.tally/records` has `id == sha256(canonical_bytes(payload))`, all parent links exist and are acyclic, and every `base..head` range is append-only monotone (`base ⊆ head`).
- **Protected against deletion:** records present in any commit of the judged range (`base..head`) **and** records referenced by any surviving record's `parents`. **Explicit limit:** an uncommitted, unreferenced orphan file deleted locally before commit/push leaves no trace in the ledger and is out of scope of deletion detection.
- **Honest verification:** `verify_range` computes every content-hash, parse, parent, cycle, monotonicity, and pin fact directly from raw record and file bytes—never accepting caller-supplied `RangeFacts` or an unsigned `"hermetic": true` flag. Any truncated or corrupted final `.json` file is classified as `tampered` and refused.

### O2. Faithfulness: 4-way `SlicePin` staleness, Kleene standing, and base-anchored single-closure $M$ admission
`SlicePin` classifies every pinned slice as `Ok` (exact bytes match), `Moved` (unique shifted match in the same path), `Stale` (modified bytes or ambiguous duplicate shift), or `Gone` (missing file or out-of-bounds). Monotone Kleene 3-valued fixpoint propagates staleness (`Unknown`) and intact refutations (`No`) order-independently across the DAG. `impact` and `gate check` evaluate the **union of `base` and `head` single-closure $M$ obligations** directly from live tree bytes and non-vacuous negative controls, refusing admission on unmet `base` or `head` obligations, loosened/removed `base` gates (unless explicitly acknowledged), vacuous negative controls, or stale/gone/refuted pins on changed paths.

### O3. Continuity: lossless laptop ↔ rotating ephemeral machine handover & deterministic conflict resolution
All durable knowledge lives in `.tally/records`. Concurrent appends merge without filename collisions; `SIGKILL` or unsynced power loss before command return loses at most the unreturned write (leaving only ignorable `.tmp-*` debris); destroying an ephemeral space machine loses zero pushed work.
- **Two-machine semantic conflict rule (run join-semilattice):** When two machines concurrently write conflicting lifecycle events for the same `run_id` (e.g., `laptop` writes `Close` while an ephemeral space machine writes `Checkpoint` and both merge), run status is computed deterministically as an order-independent, commutative, associative, idempotent function of the merged record set $S(\text{run\_id})$:
  - `Absent` (empty) `< Started` (only `Start`) `< Active` (`Checkpoint`, no `Close`) `< Closed` (has `Close` and every `Checkpoint` is a causal ancestor of some `Close`) `< NeedsReconcile` (has `Close` **and** at least one concurrent `Checkpoint` not causally preceding any `Close`).
  - `NeedsReconcile` surfaces at Tier 1 in `packet` identically on every clone until a follow-up `Close` referencing both parents resolves the status back to `Closed`.
- A fresh clone immediately reproduces identical DAG standing, run status, staleness, impact, gate admission, and a deterministic byte-bounded `packet` (`total_bytes <= budget_bytes`).

### Objective-to-check mapping & current evidence status
| Obj | Alloy assertion (`models/relational/TallyV1.als`) | Rust world test (`models/rust-world/tests/world_suite.rs`) | Concrete counterexample on the shipped tool | Evidence status today |
|---|---|---|---|---|
| **O1** | `O1_AcyclicAndVerifyHonest` (`for 4 but 1..6 steps`) | `exhaustive_bfs_multi_machine_with_sigkill_and_vanish`, `ten_thousand_schedule_proptest_with_joint_coverage_floors`, `standing_negative_controls_all_seven_mutants_fail_red` (`SkipContentHashVerify`, `SkipBaseMonotonicity`), `real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate` | Editing or truncating `.tally/records/<id>.json` or removing a `base`-commit record and running `tally verify` exits `0` instead of `1`. | Design-stage only: no counterexample up to scope 4 / 6 steps in Alloy and 7,038 BFS states + 10k proptest schedules in the Rust world sketch. No shipped binary yet. |
| **O2** | `O2_GateAdmissionSound` (`for 4 but 1..6 steps`, including `OutsideDropHeadGate`) | Same BFS/proptest + `standing_negative_controls_all_seven_mutants_fail_red` (`TrustUnsignedHermeticBypass`, `IgnoreStalePinInGate`, `EvaluateOnlyHeadGates`), real FS replay | Editing a pinned file or deleting a `.tally/gates/*.toml` obligation on a branch and running `tally gate check --boundary mutate <path>` exits `0` instead of `1` with unmet/loosened/stale reasons. | Design-stage only: no counterexample up to stated bounds in Alloy or the Rust world sketch. No shipped binary yet. |
| **O3** | `O3_RunMergeDeterministic` (`for 4 but 1..6 steps`: concurrent `Close` + `Checkpoint` deterministically flags `NeedsReconcile` until causally reconciled) | `exhaustive_bfs_multi_machine_with_sigkill_and_vanish` (`SIGKILL` + `VanishAndRespawnSpace`), `ten_thousand_schedule_proptest_with_joint_coverage_floors`, `standing_negative_controls_all_seven_mutants_fail_red` (`StoreRecordOnlyInLocalCache`, `IgnorePacketByteBudget`), `real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate` | Pushing a record from laptop, destroying space machine 1, cloning space machine 2, and running `tally packet --budget B` omits a pushed record, diverges in `run` status after concurrent `Close`+`Checkpoint`, or emits `> B` bytes. | **Honesty note:** O3's real filesystem crash durability, Git sync across rotating clones, byte-bounded packet serialization, and concurrent-run merge replay currently rest solely on the `models/rust-world/` **design sketch** (`W1`) until Step 5 wires real `tally-kernel` and `tally-cli` code into the same world suite. |

## 3. Open decisions for owner sign-off

| ID | Question | Options | Proposed | Strongest evidence against |
|---|---|---|---|---|
| D1 | Does `verify` fail on `Stale` pins by default, or only on `Gone` pins and integrity errors? | (a) Fail on both `Stale` and `Gone` (strict default); (b) Integrity + `Gone` only | **(a)** Strict default keeps stale premises visible at merge boundaries | Refactors that intentionally invalidate old notes require updating or refuting them before `verify` exits 0 |
| D2 | Should `gate run` write its receipt directly into `.tally/records`, or remain read-only and pipe into `record`? | (a) `gate run` writes content-addressed evidence to `.tally/records`; (b) Read-only `gate`, pipe to `record` | **(a)** One atomic command avoids copy-paste drift between runner and ledger while keeping 1 durable store | Adds a fourth mutating verb on `plane_a_records` |

## 4. Acceptance record

Pending owner review and signature on [docs/v1/charter-amendment.md](charter-amendment.md) before Step 5 implementation.
