# RFC: Non-Bypassable Two-Membrane Enforcement (`box`, `seal`, `verify`, `why`) & Thin Harness Bridges (`hook`, `doctor`)

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [2026-12-31-model-and-completeness-basis.md](2026-12-31-model-and-completeness-basis.md)
- **Axioms Enforced:** `W5`, `W7`, `M1`, `M2`
- **Basis Tasks Closed:** `T03`, `T09`, `T16`, `T17`, `T18`, `T19`, `T22`
- **Bridge Budget:** `< 1,000` prod Rust SLOC total for `tally hook`.

---

## 1. Why Enforcement Lives at OS & Git Boundaries (Not Inside a Chat TUI)

Prompt instructions and agent tool-name hooks are advisory: an agent can run `python3 -c`, `sh -c`, or `git commit --no-verify` to bypass tool filters, and welding enforcement into a custom chat TUI locks `tally` out of `agy`, `claude`, `pi`, and human shells.

`tally` therefore enforces **Axiom W5** via **two harness-agnostic, non-bypassable membranes**:

1. **Membrane 1 — Execution Containment (`tally box -- <cmd>`):** Linux kernel namespaces (`bwrap`) + seccomp-BPF isolate any arbitrary command or coding agent (`claude`, `pi`, `agy`, test script).
2. **Membrane 2 — Host Commit Promotion (`tally seal` & `tally verify`):** A host-side deterministic gatekeeper checks diff-owed gates, records hunk-level provenance, and advances the Git ref atomically—or verifies any commit range in clean CI.

---

## 2. Membrane 1: `tally box -- <cmd>` (`T16`, `T17`, Axioms W5, W7)

### 2.1 Candidate Worktree & Constant-Complement Baseline ($W_0$)
- By default (`tally box -- <cmd>`), `tally` creates (or resumes) an isolated candidate worktree $W_{\text{cand}}$ branched from the repository's clean baseline $W_0$ under `.git/tally/worktrees/<run_id>/`, leaving the operator's primary working tree $W_0$ **bit-identically untouched** (Axiom W7).
- `tally box --in-place -- <cmd>` is available only when the operator explicitly opts in on a clean tree.
- Aborting (`tally run abort <id>` or deleting the candidate worktree) restores baseline $W_0$ with zero residue.

### 2.2 OS Kernel Containment (Harvested Mechanism)
*Harvest reference (read-only):* `writfold-runtime/src/contain/{sandbox.rs, gitdir.rs, seccomp.rs, sockets.rs}` demonstrates the exact Linux `bwrap` + gitdir-mount + seccomp-BPF pattern. `tally-host` implements a clean, zero-ratchet Ring-3 adapter driven by Ring 0's proved `authority::box_plan`:

- **Namespaces:** Unshares mount, PID, IPC, UTS, and user namespaces (`--unshare-all`, `--die-with-parent`, `--new-session`).
- **Network isolation:** Default `--unshare-net` (zero network). When wrapping a commodity coding agent that needs its own LLM API (`tally box --allow-agent-net -- claude`), network sharing is explicit and **host-credential directories (`~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.config/gh`, git credential helpers) remain unmounted**; `.git` and `.tally` remain strictly read-only! Note: `tally` itself still has **zero `"net"` authority**—it merely passes `--share-net` to `bwrap` for the child process when explicitly requested by the operator.
- **Read-only epistemic & Git protection:**
  - `.git` (and linked worktree common gitdir, resolved carefully via `gitdir` canonicalization so worktree `.git` pointer files cannot be escaped) is mounted `--ro-bind`.
  - `.tally/` is mounted `--ro-bind` (an agent inside `box` can read decisions/findings/gates and run `tally packet`/`tally stale`/`tally find`, and write draft proposals to an isolated `.tally-box-outbox/` staging directory if granted, **never** modifying `.tally/gates/` or forging receipts!).
- **Seccomp-BPF filter:** Blocks `ptrace`, `mount`, `bpf`, `kexec_load`, `unshare` nesting escapes, and raw socket creation.
- **Fail-closed:** If `bwrap` is missing or unprivileged user namespaces are disabled by the host kernel (`H2`), `tally box` refuses to launch with diagnostic `TALLY_E0501 (sandbox-unavailable)`—never silently running unconfined.
- **Environment sentinel:** Sets `TALLY_BOXED=1` (advisory UX indicator; security never relies on this env var—it relies on RO mounts + host `seal`).

---

## 3. Membrane 2: `tally seal` & `tally verify` (`T09`, `T18`, `T19`, Axioms W5, W7)

### 3.1 Atomic Host Commit Sealing (`tally seal`)
*Harvest reference (read-only):* `apps/writfold-agent/src/tools/commit.rs` (parent-tip CAS admission) and `commit/provenance.rs` (`git diff-tree -r --root -p -U0 --no-renames` hunk SHA-256 attribution).

`tally seal -m "<msg>" [--cite <decision-or-finding-id>...] [--run <id>] [--stands-for <old-commit>]`:
1. **Refuses inside box:** Cannot execute when `.git` or `.tally` is read-only.
2. **Computes diff & owed gates:** Computes $\Delta(R, W_{\text{cand}})$ and collects every gate $g \in \text{.tally/gates/*.toml}$ whose `scope` globs intersect $\Delta$.
3. **Evaluates Kernel Admission (`tally_kernel::authority::admit_seal`):**
   - Verifies parent ref CAS preimage (`shown_parent == now_parent`) so concurrent commits cannot race between gate run and seal (defeating Adversary A5 TOCTOU).
   - Verifies every owed gate $g$ has a deciding receipt in `.tally/runs/` whose `def_digest`, `tree_scope_sha(Tree_cand ↾ g.scope)`, `controls_refused`, and `grade ∈ g.accept` evaluate to `Tri::Yes`.
   - Verifies all `--cite` IDs exist and are not `Gone` (warns/refuses if an `Accepted` decision covering modified files is `Changed` without being updated or superseded).
4. **Records Hunk-Level Provenance (`RunEvent::Seal`):**
   - Parses `-U0` unified diff hunks into `HunkPin { path, start_line, end_line, content_sha256 }`.
   - Binds `(commit_oid, run_id, stands_for, cited_decisions, deciding_receipts, hunks)` into an immutable `.tally/runs/<YYYY-MM>/<run_id>/<seq>-seal-<commit12>.json` event committed atomically with the sealed tree (or recorded in the run ledger in the exact sealed commit so history is self-contained).
5. **Advances ref atomically:** Fails cleanly with zero ref mutation and a structured diagnostic listing every unmet/stale gate if any check fails.

### 3.2 Zero-Trust Independent Verification (`tally verify`, `T19`)
`tally verify [<base>..<head>] [--policy-commit <oid>] [--jsonl]`:
- Designed for clean clones, PR review, and CI (zero trust in local caches or agent claims).
- Loads gate definitions from `--policy-commit` (default: `<base>`, preventing an untrusted branch from weakening its own `.tally/gates/` in the same PR!).
- For every commit in `<base>..<head>` (or the aggregate diff `<base>..<head>`), computes owed gates, checks receipt bindings against actual Git tree scope digests, verifies negative-control refusal counts, and rejects any `Reported`-only laundering attempt (`T20`).
- Emits `VerifyVerdictRow` (`Stream<Rec<VerifyVerdict>>`) and exits `0` iff `Tri::Yes`, non-zero otherwise.

### 3.3 Rebase-Surviving `tally why path:line` (`T09`, Axiom W7)
`tally why <path>:<line> [--jsonl | --locs]`:
1. Runs `gix` blame on `<path>:<line>` to find the introducing commit `C` and exact line/hunk content hash `H`.
2. Passes `(C, path, line, H)` and all `RunEvent::Seal` records to Ring 0 (`tally_kernel::provenance::resolve_why`):
   - **Exact match (`Current`):** `Seal.commit == C` and hunk covers `(path, line)`.
   - **Rebase / cherry-pick match (`MovedByContent`):** `C` has no direct seal, **and** a unique `Seal` hunk matches `(path, content_sha256 == H)` (surviving `git rebase` or `git commit --amend`!).
   - **Explicit hop match (`MovedByHop`):** A newer `Seal` records `stands_for == old_commit` linking to the original justification.
   - **Absent (`Unrecorded`):** Emits honest `Unrecorded` status with commit OID—never fabricates a guess.
3. Joins the matched `Seal` to its cited `Decision`s, `Finding`s, and `Receipt`s and streams `ProvenanceRow` (`--jsonl` for `seam` / `duckdb`, or `--locs` to jump straight to the cited decision in `strop`).

---

## 4. Thin Harness Bridges (`tally hook`, `< 1,000 SLOC`) & `tally doctor`

To integrate seamlessly with **every** coding agent on the workstation without bloating `tally`:

| Bridge Target | Command | What It Installs / Emits (Strictly Thin) |
| :--- | :--- | :--- |
| **Claude Code (`claude`)** | `tally hook claude` | `SessionStart` (`tally packet --budget 8192`), `PreCompact` (`tally packet --budget 6144`), fast `< 15 ms` read-only `PreToolUse` impact/gate reminder (`tally impact --jsonl`), `Stop` checkpoint prompt. |
| **Pi (`pi`)** | `tally hook pi` | Minimal hook/extension snippet invoking `tally packet` on session start/resume and `tally impact` on file edits. |
| **Antigravity (`agy`)** | `tally hook agy` | Skill/hook config pointing `agy` to `tally packet`, `tally cite`, `tally gate run`, and `tally seal`. |
| **Standalone Harness (`writfold-dev`)** | `tally hook harness` | Standard JSONL protocol contract (`tally packet --jsonl`, `tally box -- <cmd>`, `tally seal --jsonl`, `tally impact --jsonl`)—zero reverse dependency from `tally` to any harness crate. |
| **Git (`git`)** | `tally hook git` | Thin `pre-commit` / `pre-push` hook delegating to `tally verify --staged` / `tally verify @{u}..HEAD`. |

### `tally doctor`
Read-only environment & wiring verification (`--jsonl` supported):
- Verifies `git` repository discovery and `.tally/` schema validity.
- Verifies Linux `bwrap` availability and unprivileged user-namespace capability (`H2`) via a tiny self-test probe.
- Verifies Collet (`seam`, `stride`, `reel`), `strop`, and `duckdb` availability on `PATH` (informational, non-fatal).
- Verifies installed `tally hook` files are current and unbroken.
- Reports lock-free index status (snapshot age vs `HEAD`, zero write locks acquired).
