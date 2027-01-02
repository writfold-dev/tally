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
| `plane_a_records` | durable | `.tally/records` | Immutable content-addressed JSON records keyed by SHA-256 ID (`<id>.json`: claims, evidence, refutations, tasks, checkpoints, run lifecycle records, gate receipts), plus `.gitignore` ignoring `.tmp-*` and `.quarantine-*` loss records |
| `tmp_write_debris` | ephemeral | `.tally/records/.tmp-*` | Unfinished temp files left by a killed write; gitignored by `init`, ignored by all readers even if committed, and removed by `verify --repair` |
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
  - `init` — create `.tally/records` and `.tally/records/.gitignore` (ignoring `.tmp-*`), syncing `.tally/records`, `.tally`, and the repository root.
  - `record` — append content-addressed claim/evidence/refutation/task/checkpoint with live-hashed `SlicePin`s, optional `--supersedes <id>` + `--supersede-reason <text>` to retire stale claims cleanly, and optional `--ack-quarantine <filename>` to acknowledge a quarantined uncommitted loss without erasing history.
  - `run` — `start|checkpoint|close|list` immutable run records.
  - `gate` — `run` executes a gate check process (`authority: process`) and appends a verified gate receipt bound to `(mounted_digest, obligation_digest)`; `check|status` observe (`--ack-loosened` explicitly acknowledges a specific `(gate_id, base_digest, head_digest)` diff, where removed vs boundary-moved gates have distinct `head_digest` tags).
  - `verify` — honest `verify_range` over the full Git commit DAG in `base..head` and live tree bytes; `verify --repair` restores committed damaged/deleted files from the latest clean Git ancestor commit (never copying corrupt bytes from `HEAD` and never pulling unfetched remote commits), quarantines uncommitted corrupt files or directories named `<id>.json` into `.tally/records/.quarantine-*` (keeping losses visible until explicitly acknowledged), and cleans `.tmp-*` debris with `fsync(dir)`.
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
- **AS2 (Filesystem crash semantics):** `init` syncs `.tally/records`, `.tally`, and the repository root before returning exit `0`. Every record writer executes `create(.tmp-*)` → `write` → `fsync(file)` → `rename(<id>.json)` → `fsync(dir)` before returning exit `0`, and `verify --repair` syncs the directory after every unlink or quarantine rename. A crash or power loss at any cut point **before** the final `fsync(dir)` completes may lose the unreturned write whole (the caller never received exit `0`) and leave at most `.tmp-*` debris ignored by all readers. Once `fsync(dir)` completes and exit `0` returns, the record is durable. If a truncated, invalid-UTF-8, renamed, corrupted file, or unexpected directory named `<id>.json` ever appears in `.tally/records/`, readers isolate it as corrupt (still reading valid sibling records), `verify` exits red (`1`), and `verify --repair` restores committed files from the latest clean ancestor in Git history or quarantines uncommitted damaged files into `.tally/records/.quarantine-*` so no acknowledged loss disappears silently.
- **AS3:** Git transports committed `.tally/records/` files intact between clones; content-addressed filenames prevent add/add filename collisions under real line-level 3-way Git merge, and `.tally/records/.gitignore` prevents `git add -A` from staging `.tmp-*` crash debris.

### Typed seams
| Seam | Direction | Producer verb(s) | Format |
|---|---|---|---|
| `tally.record.v1` | produces | `record`, `run`, `find`, `gate` | Streaming JSONL |
| `tally.packet.v1` | produces | `packet` | Streaming JSONL |
| `tally.packet.meta.v1` | produces | `packet` | Streaming JSONL omission footer |
| `tally.impact.v1` | produces | `impact` | Streaming JSONL |
| `tally.admission.v1` | produces | `gate` | Streaming JSONL |
| `collet.loc.v1` | produces | `stale`, `find`, `impact` | 7-field Collet JSONL (`severity: error\|info\|warning`) |

## 2. Objectives

### O1. Safety: immutable content-addressed ledger, honest DAG `verify_range`, and controllability
Every record in `.tally/records` is stored at `<id>.json`, carries `schema == "tally.record.v1"`, has `id == sha256(canonical_bytes(payload))` (covering `schema`, `supersedes`, `supersede_reason`, `gate_receipt`, `run_event`, and all fields), has present acyclic `parents` and present `supersedes` targets, and satisfies **Git merge-DAG parent monotonicity**: for every commit `c` in `base..head` and every parent `p` of `c` in `base..head` (or `base`), `records(p) ⊆ records(c)` with identical canonical bytes.
- **Protected against deletion:** records present in any ancestor commit in `base..head` **and** records referenced by any surviving record's `parents` or `supersedes`. **Explicit limit:** an uncommitted, unreferenced orphan file deleted locally before commit/push leaves no trace and is out of scope.
- **Honest verification, superseding & W7 controllability:** `verify_range` computes every fact directly from raw bytes, filenames, and commit-DAG parents (zero caller-supplied `RangeFacts`, zero unsigned `"hermetic": true`). Active (unresolved) records must have fresh pins; a stale claim is resolved ONLY by an intact `Refutation` (with standing `Yes`) or a superseding non-refutation record `sp` whose own standing is `Yes`, whose `supersedes` target exists in the store, and that carries either a fresh pin on the target's path or an explicit non-empty `supersede_reason` surfaced in `packet`.
- **Repair & declared W7 operator escape hatches:** Damaged files or directories named `<id>.json` are isolated by readers; `verify --repair` restores committed files from the latest clean Git ancestor or quarantines uncommitted damage into `.tally/records/.quarantine-*` (which keeps `verify`/`gate` flagging the loss until explicitly acknowledged). Two history-level failure states intentionally require operator Git action rather than silent ledger rewriting: (1) a corrupt record already committed into `base..head` requires rewriting the unmerged branch before merge; (2) an unpushed parent damaged before commit/push requires restoring from backup or explicitly accepting the quarantined loss and superseding/refuting its orphaned children.

### O2. Faithfulness: 4-way `SlicePin` staleness, Kleene standing, and base-anchored single-closure $M$ admission
`SlicePin` classifies every pinned slice as `Ok`, `Moved` (unique same-path shift), `Stale` (modified or ambiguous), or `Gone` (missing/out-of-bounds). Monotone Kleene 3-valued fixpoint propagates staleness (`Unknown`) and unrefuted refutations (`No`, across arbitrary-depth refutation chains) order-independently across all non-refutation record kinds. `impact` and `gate check` refuse tampered/corrupt/quarantined stores, missing mounted files (mounted digest encodes explicit file presence), vacuous negative controls, `exit_zero: false` receipts, receipts for another gate, receipts without `Standing::Yes`, unmet effective obligations, unacknowledged loosened `base` gates (detecting any dropped/changed `mount_globs` pattern, narrowed matched files, changed `command`, dropped negative control, or boundary move relative to the real merge-base), and active (unresolved) records touching changed paths with stale/gone pins OR non-`Yes` standing (including transitive staleness from parents). After resolving stale claims (`--supersedes` or `Refutation`) and running the gate on the new files, `gate check` returns `Allow`.

### O3. Continuity: lossless laptop ↔ rotating ephemeral machine handover & deterministic run reconciliation
All durable knowledge lives in `.tally/records`. Concurrent appends merge conflict-free under real line-level 3-way Git merge. Destroying an ephemeral space machine loses zero pushed work.
- **Set-union semilattice & run status observer:** The durable join-semilattice is `(P(Record), ∪)` over hash-verified immutable records — **never** a join over cached status enums. Run status `eval_run_status(S, run_id)` is computed purely from the merged record set `S`: if **any** record in the store fails parse, schema, or content-hash verification (even if corruption altered `run_id` or stripped `run_event`), it returns `Corrupt`; otherwise it returns `Absent`, `Started`, `Active`, `Closed` (a single `Close` causally dominates all `Start`, `Checkpoint`, and `Close` records for `run_id`), or `NeedsReconcile`.
- **Exact-byte handover `packet`:** `packet --budget B` measures **exact serialized `tally.packet.v1` JSONL bytes** (`actual_bytes <= B`), places `NeedsReconcile` runs strictly at **Tier 0** (ahead of tasks at Tier 1 so a single oversized task never starves a `NeedsReconcile` run), deterministically truncates oversized summaries on UTF-8 boundaries with `"..."`, preserves refuted (`Standing::No`) claims, and emits an explicit `tally.packet.meta.v1` footer line reporting `omitted_count` inside the byte budget whenever any record is omitted.

### Objective-to-check mapping & current evidence status
| Obj | Alloy assertion (`models/relational/TallyV1.als`) | Rust world test (`models/rust-world/tests/world_suite.rs`) | Concrete counterexample on the shipped tool | Evidence status today |
|---|---|---|---|---|
| **O1** | `O1_VerifyRangeSound`, `Witness_NonEmptyBaseAndVerify`, `Witness_SupersedeRecoversVerifyAndGate`, `Witness_TwoMachineMergeDagVerify` | `exhaustive_bfs_small_world_truly_exhausted`, `bounded_bfs_full_multi_machine_alphabet_reports_depth_cap_honestly`, `ten_thousand_schedule_proptest_with_joint_coverage_floors`, `standing_negative_controls_all_eight_mutants_fail_red`, `issue_39_controllability_supersede_and_refute`, `issue_41_verify_range_hardening`, `issues_54_to_57_dag_repair_supersede_and_dir_corrupt`, `issue_52_nist_sha256_and_canonical_id_field_injectivity`, `issue_52_verify_missing_parent_cycle_and_pin_oracle` | Tampering `schema`, renaming `<id>.json`, failing on a clean Git merge DAG, silently discarding a lost refutation on `--repair`, superseding a gone pin with an empty/refuted record, or crashing on a directory named `<id>.json`. | Design-stage only (`TallyV1.als` + `models/rust-world/`). No shipped binary yet. |
| **O2** | `O2_GateAdmissionSound`, `Witness_TransitiveThreeRecordStaleBlocksGate`, `Witness_SupersedeRecoversVerifyAndGate` | `issue_39_controllability_supersede_and_refute`, `issue_42_gate_check_hardening`, `issue_43_base_gate_comparison_and_stricter_gates`, `issues_44_and_46_run_dominator_and_parity`, `issue_52_transitive_standing_and_impact_oracle`, `issue_52_multi_gate_receipt_and_loosened_oracle`, `issues_58_to_61_globs_line_merge_and_corrupt_run`, `standing_negative_controls_all_eight_mutants_fail_red` | `gate check` admitting over a tampered refutation, a missing mounted file, an `exit_zero: false` or wrong-gate receipt, a narrowed glob (`src/**/*.rs` → `src/*.rs`), a boundary-moved gate matching a `"removed"` ack, or a fresh-pin child of a stale parent. | Design-stage only (`TallyV1.als` + `models/rust-world/`). No shipped binary yet. |
| **O3** | `O3_RunMergeSound`, `Witness_TwoRunsAndTwoMachineMerge` | `issues_44_and_46_run_dominator_and_parity`, `issue_52_packet_omitted_tier1_and_refuted_oracle`, `issue_52_memworld_handover_refutation_and_pull_equivalence`, `issues_58_to_61_globs_line_merge_and_corrupt_run`, `real_git_differential_300_sequences`, `crash_five_cut_points_all_writers`, `packet_exact_bytes_and_oversized_record`, `real_fs_atomic_write_syscall_order_verified`, `real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate` | Real `git` line-level merge diverging from model, a damaged checkpoint `run_id` turning `NeedsReconcile` into `Closed`, a 9 KB task starving a `NeedsReconcile` run or hiding `omitted_count` from packet JSONL, or missing `fsync(file)`/`fsync(dir)` in `strace`. | **Honesty note:** O3's real filesystem crash cuts, `strace`-verified `fsync(file)`/`fsync(dir)` ordering, line-level Git differential replay, exact JSONL packet framing, and disk-snapshot `froe --facts` rest solely on the `models/rust-world/` **design sketch** (`W1`) until Step 5 wires real `tally-kernel` and `tally-cli` code. |

## 3. Open decisions for owner sign-off

| ID | Question | Options | Proposed | Strongest evidence against |
|---|---|---|---|---|
| D1 | Does `verify` fail on active `Stale` pins by default, or only on `Gone` pins and integrity errors? | (a) Fail on active `Stale` and `Gone` (resolved via `--supersedes` or `Refutation`); (b) Integrity + `Gone` only | **(a)** Keeps stale premises visible at merge boundaries while `--supersedes` / `Refutation` provides clean controllability | Refactors touching pinned slices require an explicit `--supersedes` or `Refutation` record before `verify` exits `0` |
| D2 | Should `gate run` write its receipt directly into `.tally/records`, or remain read-only and pipe into `record`? | (a) `gate run` writes content-addressed evidence to `.tally/records`; (b) Read-only `gate`, pipe to `record` | **(a)** One atomic command avoids copy-paste drift between runner and ledger while keeping 1 durable store | Adds a mutating verb on `plane_a_records` |

## 4. Acceptance record

Pending owner review and signature on [docs/v1/charter-amendment.md](charter-amendment.md) before Step 5 implementation.
