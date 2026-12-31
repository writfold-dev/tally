# RFC 4: Non-Bypassable Two-Membrane Enforcement (`box`, `seal`, `verify`, `why`) & Thin `< 1,000` SLOC Harness Bridges (`hook`, `doctor`)

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M1`, `M2`, `W5`, `W7`, `W8`
- **Basis Tasks Closed:** `T01`, `T19`, `T26–T32`
- **Bridge Budget:** Strictly **`< 1,000` prod Rust SLOC** total for `tally hook`.

---

## 1. Why Enforcement Combines Unified `Admit` Sensors With Two Physical Membranes

Prompt instructions and agent tool-name hooks alone are advisory: an agent can spawn `python3 -c` or `git commit --no-verify`. Welding guardrails into a custom chat TUI locks memory and safety out of `agy`, `claude`, `pi`, and human shells.

`tally` therefore evaluates **one unified Ring-0 `admission::admit_effect` calculus** across `{Mutate, Seal, Egress}` while backing it with **two physical, harness-agnostic membranes**:

1. **Membrane 1 — Execution Containment (`tally box -- <cmd>`):** Linux kernel namespaces (`bwrap`) + seccomp-BPF make `.git` and `.tally/` physically read-only to untrusted agent subprocesses while isolating mutations inside a reversible candidate worktree $W_{\text{cand}}$.
2. **Membrane 2 — Promotion & Egress Gatekeeper (`tally seal` & `tally verify`):** Atomic `flock` + parent-tip CAS commit promotion on the host (`SealCommit.tla`), paired with harness-free clean-clone `tally verify` enforcing `--policy-commit <base>` across both `Boundary::Seal` and `Boundary::Egress` (`git pre-push` / CI).

---

## 2. Membrane 1: `tally box -- <cmd>` (`T26`, `T27`, Axioms W5, W7)

### 2.1 Reversible Candidate Worktree & Linear `SandboxTx`
- By default, `tally box [--run <id>] -- <cmd>` opens a `#[tauten::must_finish] SandboxTx` over an isolated candidate worktree $W_{\text{cand}}$ under `.git/tally/worktrees/<run_id>/`, leaving the operator's primary working tree $W_0$ **bit-identically untouched** (Axiom W7).
- `tally box --in-place -- <cmd>` requires explicit operator opt-in on a clean working tree.
- Abandoning (`tally run abandon <id> --reason "..." --drop-worktree`) unconditionally tears down $W_{\text{cand}}$ and leaves $W_0$ intact (`abandon_unconditional`, `T27`).

### 2.2 OS Kernel Containment (`bwrap` + Seccomp-BPF)
*Read-only pattern reference:* Linux `bwrap` + linked-gitdir resolution + seccomp-BPF containment, driven by Ring 0's Lean-proved `packet_provenance::box_plan`:
- **Namespaces:** `--unshare-all`, `--die-with-parent`, `--new-session`.
- **Network isolation (Zero `"net"` in `tally`):** Default `--unshare-net`. When wrapping a commercial coding agent that talks to its own LLM provider (`tally box --allow-agent-net -- claude`), `tally` passes `--share-net` to `bwrap` for the child while keeping **host credentials (`~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.config/gh`, git credential helpers) unmounted** and `.git` / `.tally/` read-only. `tally` itself never holds `"net"` authority.
- **Read-only Git & ledger mounts:** Canonicalizes `.git` and any linked common `gitdir` (`commondir`) and mounts both, plus `.tally/`, with `--ro-bind` (`box_plan_never_grants_writable_git_or_tally`).
- **Seccomp-BPF:** Blocks `ptrace`, `mount`, `umount2`, ` pivot_root`, `bpf`, `kexec_load`, nested `unshare`/`setns` escapes, and raw sockets.
- **Fail-closed (`H2`):** Missing `bwrap` or disabled user namespaces fail immediately with `TALLY_E0501 (sandbox-unavailable)` — never falling back to unconfined execution.

---

## 3. Membrane 2: `tally seal`, `tally verify` & Rebase-Surviving `tally why` (`T28–T32`)

### 3.1 Atomic Host Commit Sealing (`tally seal`, `SealCommit.tla`)
`tally seal -m "<msg>" [--cite <record-id>...] [--run <id>] [--stands-for <old-commit>] [--jsonl]`:
1. **Refuses inside `tally box`** (where `.git` and `.tally/` are read-only).
2. **Acquires exclusive `.git/tally/seal.lock` (`flock`)** inside a `#[tauten::must_finish] SealTx`.
3. **Computes diff, taints & owed obligations:** Evaluates $\Delta(\text{HEAD}, W_{\text{cand}})$, active `UnconditionedWrite` taints on the run, cited `Judgment` freshness/modality, and all `Boundary::Seal` obligations matching $\Delta$.
4. **Evaluates Ring 0 `packet_provenance::admit_seal` (`admit_seal_sound`):**
   - Verifies parent ref CAS preimage (`shown_parent == now_parent`) so concurrent commits cannot race between gate run and seal.
   - Verifies `active_taints == 0` (any `PostToolUse` `UnconditionedWrite` taint must have been cleared by passing owed obligations on the post-write tree).
   - Verifies `policy_digest` matches and every matching `Mode::Enforce` `Boundary::Seal` obligation evaluates to `Tri::Yes` via `admission::admit_effect` (honoring `accept = ∅` prohibitions, negative controls, and discrete modalities).
5. **Commits `-U0` Hunk Provenance Atomically:**
   - Extracts `-U0 --no-renames` unified diff hunks (`HunkPin { path, start_line, end_line, content_sha256 }`) and writes `RunEvent::Seal` (`<= 16 KiB` refined) bound to the sealed tree/commit before advancing the branch ref via CAS (`SealTx::commit`). On any failure or power loss, the target ref remains cleanly at `shown_parent`.

### 3.2 Harness-Free Verification Across `Seal` & `Egress` (`tally verify`, `T29`, `T30`)
`tally verify [<base>..<head>] [--boundary seal|egress] [--policy-commit <oid>] [--jsonl]`:
- Operates strictly over read-only ports (`FsRead`, `GitRead`, `IndexRead`) with zero harness dependencies—guaranteeing **100% parity** across local `git pre-push`, clean-clone PR review, and CI.
- Loads `.tally/schema.toml` and `.tally/gates/*.toml` strictly from `--policy-commit` (default: `<base>`), defeating **Adversary A5** (a branch cannot pass `tally verify` by deleting or weakening `.tally/gates/` in the same PR!).
- At `--boundary egress` (`T29`, invoked by `git pre-push` or release pipelines), additionally checks all `Boundary::Egress` obligations (including coupled `ProductPin` freshness and prohibited-egress `accept = ∅` rules).
- Streams `VerifyVerdictRow` JSONL and exits `0` iff `Tri::Yes`.

### 3.3 Rebase-Surviving `tally why <path>:<line>` (`T31`, Axiom W7)
`tally why <path>:<line> [--jsonl | --locs]`:
1. Uses offline `gix` blame to identify introducing commit `C` and normalized hunk content SHA-256 `H`.
2. Delegates resolution to Ring 0 `packet_provenance::resolve_why`:
   - `Current`: `Seal.commit == C` and hunk covers `(path, line)`.
   - `MovedByContent`: `C` was rebased/amended/cherry-picked, and a unique `Seal` hunk matches `(path, content_sha256 == H)`.
   - `MovedByHop`: A newer `Seal` chain links `stands_for` back to the justifying `Seal`.
   - `Unrecorded`: Honest `Unrecorded` verdict (`why_unsealed_returns_unrecorded`) — zero heuristic fabrication.
3. Joins matched `Seal` records to their cited `Judgment`s and `Mechanical`/`HumanAttested` receipts, emitting `ProvenanceRow` (`--jsonl`) or `ColletLocV1` (`--locs`).

---

## 4. Thin `< 1,000` SLOC Harness Bridges (`tally hook`) & `tally doctor` (`T01`, `T19`, `T25`, `T29`)

### 4.1 Unified Hook Lifecycle (All Targets Share One Ring-2 Driver)
`tally hook {claude, pi, agy, harness, git}` installs or evaluates thin adapters (`< 1,000` prod Rust SLOC total across all 5 targets) backed by one pure Ring-2 hook driver:

| Lifecycle Event | Action (`< 15 ms` warm, `stratified_no_deadlock`) |
| :--- | :--- |
| **`SessionStart`** | Auto-discovers subject-keyed active/dormant run and injects `tally packet --budget 8192`. |
| **`PreToolUse`** | Evaluates `Boundary::Mutate` / `Boundary::Egress` obligations over read-only overlay (`Stratum::RemediationAndRead` tools always pass!), appends 4-state `HookEventRow` to XDG telemetry via `O_APPEND`, and blocks on `MatchedDeny { enforced: true }` or `EvalError`. |
| **`PostToolUse`** | Records observed file/slice digests into session witness trace (`tally witness record`); if out-of-band shell mutation modified scoped paths without pre-tool conditioning, records `UnconditionedWrite` taint on active run (`T19`). |
| **`SubagentStop`** | Monotonically merges completed child subagent witness trace digests into parent session trace (`T18`). |
| **`PreCompact`** | Executes `tally witness cut` (`Cut(k)`, `cut_never_turns_durable`) and re-projects `tally packet --budget 6144` (`T03`). |
| **`git pre-commit` / `pre-push`** | Delegates to `tally verify --staged --boundary seal` and `tally verify @{u}..HEAD --boundary egress` (`T29`). |

### 4.2 `tally doctor` (`T01`)
Read-only diagnostic command (`tally doctor [--jsonl]`, `DoctorCheckRow`) verifying:
- Workspace discovery, `.tally/schema.toml` well-formedness, and `.tally/gates/*.toml` parse/digest health.
- Offline mounted repo ODB reachability (`GIT_NO_LAZY_FETCH=1` check).
- Linux `bwrap` + unprivileged user-namespace + seccomp self-test probe (`H2`).
- Lock-free SQLite overlay `CURRENT` snapshot age vs `HEAD` (acquiring zero write locks).
- Installed `tally hook` freshness and XDG `{spool,telemetry,traces}` writeability (`O_APPEND` check).
- Optional Borrowed Giants availability (`seam`, `stride`, `reel`, `strop`, `duckdb`).
