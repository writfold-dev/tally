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
| `plane_a_records` | durable | `.tally/records` | Immutable content-addressed JSON records keyed by SHA-256 ID (`<id>.json`: claims, evidence, refutations, tasks, checkpoints, run lifecycle records, gate receipts) |
| `tmp_write_debris` | ephemeral | `.tally/records/.tmp-*` | Unfinished temp files left by a killed write; ignored by all readers and removed by `verify --repair` |
| `source_tree` | external | `.` | Tracked repository files referenced read-only by `SlicePin`s, plus plain Git-reviewed `.tally/gates/*.toml` obligation specs |
| `git_history` | external | `.git` | Base-commit obligations, intermediate range commits (`base..head`), and `origin` transport across clones |

### Actors
| Actor | Capability |
|---|---|
| Human engineer | Switches between laptop and rotating ephemeral machines; edits code and `.tally/gates/*.toml`; reviews Git diffs; pushes and pulls |
| Coding agent | Any external coding-agent harness; forgets across compactions and machine replacements; reads and appends records; can also edit `.tally/gates/*.toml` on a branch it has write access to |
| Outside host / crash actor | Edits, shifts, or deletes pinned files; terminates writes at any step (`create`/`write`/`fsync`/`rename`/`fsync(dir)`); tampers, truncates, renames, duplicates, or deletes `.tally/records` files; destroys an ephemeral machine |

### Verbs (9 orthogonal primitives, 1 authority boundary: `git-epistemic-ledger`)
- **Write `plane_a_records`:**
  - `init` — create `.tally/records`.
  - `record` — append content-addressed claim/evidence/refutation/task/checkpoint with live-hashed `SlicePin`s and optional `--supersedes <id>` to retire stale claims cleanly without deleting Plane-A history.
  - `run` — `start|checkpoint|close|list` immutable run records.
  - `gate` — `run` executes a gate check process (`authority: process`) and appends a verified gate receipt bound to `(mounted_digest, obligation_digest)`; `check|status` observe (`--ack-loosened` explicitly acknowledges a specific `(gate_id, base_digest, head_digest)` diff).
  - `verify` — honest `verify_range` over all commits in `base..head` and live tree bytes; `verify --repair` restores damaged files from Git history (or removes uncommitted corrupt files and `.tmp-*` debris).
- **Read-only observers (`plane_a_records` + `source_tree` + `git_history`):**
  - `find` (search records and `--why` path:line provenance), `stale` (4-way `SlicePin` evaluation + `collet.loc.v1`), `impact` (direct + transitive affected records, base-anchored owed gates, and `loosened_gates`), `packet` (exact-byte-bounded handover projection).

### Explicit v1 scope limits & trust boundary
- **Split out of v1 (see [charter-amendment.md](charter-amendment.md)):** signed Plane-B trust-root/key-rotation ceremonies (future `policy`), OS sandboxing & candidate worktrees (future `box`), and 7 machine-local durable side stores.
- **In-tree `.tally/gates/*.toml` limit:** Without an external trust root in v1, an agent with write access to a branch can edit `.tally/gates/*.toml` in the same commit. To close silent gate weakening, `impact` and `gate check` compare `head` against the **merge-base commit `base`** (e.g., `origin/main`) in `git_history`:
  - Any removed gate, narrowed `mount_globs` (pattern or matched file set), changed `command`, or dropped `requires_negative_control` is surfaced in `loosened_gates` and refused unless explicitly acknowledged by `--ack-loosened` bound to `(gate_id, base_digest, head_digest)`.
  - Tightening a gate (widening `mount_globs` with the same `command`) or adding a new gate in `head` is evaluated against `head`'s stricter definition so stricter/new gates remain satisfiable by `gate run`.
  - Ultimately, accepting an acknowledged loosened gate rests on human review of the Git diff.

### Assumptions
- **AS1:** SHA-256 is collision-resistant.
- **AS2 (Filesystem crash semantics):** Every writer executes `create(.tmp-*)` → `write` → `fsync(file)` → `rename(<id>.json)` → `fsync(dir)` before returning exit `0`. A crash or power loss at any of the five cut points **before** `fsync(dir)` completes may lose the unreturned write whole (the caller never received exit `0`) and leave at most `.tmp-*` debris ignored by all readers. Once `fsync(dir)` completes and exit `0` returns, the record is durable. If a truncated, invalid-UTF-8, renamed, or corrupted file ever appears at a final `.tally/records/*.json` path, readers isolate it as corrupt (still reading valid sibling records), `verify` exits red (`1`), and `verify --repair` restores it from Git or removes it if uncommitted.
- **AS3:** Git transports committed `.tally/records/` files intact between clones; content-addressed filenames prevent add/add filename collisions under real 3-way Git merge.

### Typed seams
| Seam | Direction | Producer verb(s) | Format |
|---|---|---|---|
| `tally.record.v1` | produces | `record`, `run`, `find`, `gate` | Streaming JSONL |
| `tally.packet.v1` | produces | `packet` | Streaming JSONL |
| `tally.impact.v1` | produces | `impact` | Streaming JSONL |
| `tally.admission.v1` | produces | `gate` | Streaming JSONL |
| `collet.loc.v1` | produces | `stale`, `find`, `impact` | 7-field Collet JSONL (`severity: error\|info\|warning`) |

## 2. Objectives

### O1. Safety: immutable content-addressed ledger, honest `verify_range`, and controllability
Every record in `.tally/records` is stored at `<id>.json`, carries `schema == "tally.record.v1"`, has `id == sha256(canonical_bytes(payload))` (covering `schema`, `supersedes`, `gate_receipt`, `run_event`, and all fields), has present acyclic parents, and grows monotonically across **every commit in the judged range** (`c_0 ⊆ c_1 ⊆ ... ⊆ c_n` in `base..head`).
- **Protected against deletion:** records present in any commit of `base..head` **and** records referenced by any surviving record's `parents`. **Explicit limit:** an uncommitted, unreferenced orphan file deleted locally before commit/push leaves no trace and is out of scope.
- **Honest verification & controllability:** `verify_range` computes every fact directly from raw bytes and filenames (zero caller-supplied `RangeFacts`, zero unsigned `"hermetic": true`). Active (unresolved) records must have fresh pins; once a stale claim is explicitly resolved by an intact `Refutation` or a fresh `record --supersedes <id>`, `verify` returns green while preserving the historical record immutably. Damaged/corrupt files are isolated by readers and repaired via `verify --repair`.

### O2. Faithfulness: 4-way `SlicePin` staleness, Kleene standing, and base-anchored single-closure $M$ admission
`SlicePin` classifies every pinned slice as `Ok`, `Moved` (unique same-path shift), `Stale` (modified or ambiguous), or `Gone` (missing/out-of-bounds). Monotone Kleene 3-valued fixpoint propagates staleness (`Unknown`) and unrefuted refutations (`No`) order-independently across all non-refutation record kinds. `impact` and `gate check` refuse tampered stores (checking every record hash and corrupt files), missing mounted files (mounted digest encodes explicit file presence), vacuous negative controls, unmet effective obligations, unacknowledged loosened `base` gates, and active (unresolved) stale/gone/refuted records pinning changed paths. After resolving stale claims (`--supersedes` or `Refutation`) and running the gate on the new files, `gate check` returns `Allow`.

### O3. Continuity: lossless laptop ↔ rotating ephemeral machine handover & deterministic run reconciliation
All durable knowledge lives in `.tally/records`. Concurrent appends merge conflict-free under real 3-way Git merge. Destroying an ephemeral space machine loses zero pushed work.
- **Set-union semilattice & run status observer:** The durable join-semilattice is `(P(Record), ∪)` over hash-verified immutable records — **never** a join over cached status enums. Run status `eval_run_status(S, run_id)` is computed purely from the hash-verified merged record set `S`:
  - `Absent` (no records for `run_id`), `Started` (`Start` only), `Active` (`Checkpoint`, no `Close`), `Closed` (there exists a **single `Close` record** whose causal ancestors `{cl} ∪ parents*(cl)` contain **every** `Start`, `Checkpoint`, and `Close` record for `run_id`), or `NeedsReconcile` (a `Close` exists, but no single `Close` causally dominates all run records — including both concurrent `Close`+`Checkpoint` and concurrent unmerged `Close`+`Close`!).
  - A one-sided `Close` that saw only one branch of a fork stays `NeedsReconcile`; only a `Close` dominating all concurrent tips resolves to `Closed`.
- **Exact-byte handover `packet`:** `packet --budget B` measures **exact serialized `tally.packet.v1` JSONL bytes** (`actual_bytes <= B`), surfaces Tier-1 `NeedsReconcile` runs and active tasks first, and deterministically truncates an oversized single summary with `"..."` on a UTF-8 boundary instead of returning an empty packet.

### Objective-to-check mapping & current evidence status
| Obj | Alloy assertion (`models/relational/TallyV1.als`) | Rust world test (`models/rust-world/tests/world_suite.rs`) | Concrete counterexample on the shipped tool | Evidence status today |
|---|---|---|---|---|
| **O1** | `O1_AcyclicAndVerifyHonest`, `Controllable_EditThenResolveVerify`, `Controllable_RepairCorruptRecord` | `exhaustive_bfs_small_world_truly_exhausted`, `bounded_bfs_full_multi_machine_alphabet_reports_depth_cap_honestly`, `ten_thousand_schedule_proptest_with_joint_coverage_floors`, `standing_negative_controls_all_eight_mutants_fail_red`, `issue_39_controllability_supersede_and_refute`, `issue_41_verify_range_hardening`, `real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate` | Tampering `schema`, renaming `<id>.json`, dropping a record added in an intermediate commit `c1`, truncating mid-UTF-8, or having no verb restore green after a slice edit or corrupt file. | Design-stage only (`TallyV1.als` + `models/rust-world/`). No shipped binary yet. |
| **O2** | `O2_GateAdmissionSound`, `HappyPath_GateAdmit`, `Controllable_EditThenResolveVerify` | `issue_39_controllability_supersede_and_refute`, `issue_42_gate_check_hardening`, `issue_43_base_gate_comparison_and_stricter_gates`, `issues_44_and_46_run_dominator_and_parity`, `standing_negative_controls_all_eight_mutants_fail_red`, `real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate` | `gate check` admitting over a tampered refutation, a missing mounted file, a loosened `command`/`mount_globs` in `.tally/gates/`, or refusing a newly tightened/added gate after `gate run`. | Design-stage only (`TallyV1.als` + `models/rust-world/`). No shipped binary yet. |
| **O3** | `O3_RunMergeDeterministic`, `HappyPath_RunClosed` | `issues_44_and_46_run_dominator_and_parity`, `real_git_differential_300_sequences`, `crash_five_cut_points_all_writers`, `packet_exact_bytes_and_oversized_record`, `real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate` | Real `git` diverging from model, a one-sided `Close` clearing `NeedsReconcile`, `packet` exceeding `--budget B` in actual JSONL bytes or emitting 0 records for one long summary, or losing a returned write on power loss. | **Honesty note:** O3's real filesystem crash cuts, `fsync(dir)` durability, 300-sequence Git differential replay, exact JSONL packet framing, and `TracedFs` `froe --facts` rest solely on the `models/rust-world/` **design sketch** (`W1`) until Step 5 wires real `tally-kernel` and `tally-cli` code. |

## 3. Open decisions for owner sign-off

| ID | Question | Options | Proposed | Strongest evidence against |
|---|---|---|---|---|
| D1 | Does `verify` fail on active `Stale` pins by default, or only on `Gone` pins and integrity errors? | (a) Fail on active `Stale` and `Gone` (resolved via `--supersedes` or `Refutation`); (b) Integrity + `Gone` only | **(a)** Keeps stale premises visible at merge boundaries while `--supersedes` / `Refutation` provides clean controllability | Refactors touching pinned slices require an explicit `--supersedes` or `Refutation` record before `verify` exits `0` |
| D2 | Should `gate run` write its receipt directly into `.tally/records`, or remain read-only and pipe into `record`? | (a) `gate run` writes content-addressed evidence to `.tally/records`; (b) Read-only `gate`, pipe to `record` | **(a)** One atomic command avoids copy-paste drift between runner and ledger while keeping 1 durable store | Adds a mutating verb on `plane_a_records` |

## 4. Acceptance record

Pending owner review and signature on [docs/v1/charter-amendment.md](charter-amendment.md) before Step 5 implementation.
