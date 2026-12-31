# RFC 4: Two-Membrane Enforcement (`box` + `$TALLY_OUTBOX`, `seal` + `refs/tally/seals`, Timeless Zero-Trust `verify`, `why`) & Honest Cooperative Bridges (`hook`, `doctor`)

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M1`, `M2`, `W2`, `W5`, `W7`, `W8`
- **Basis Tasks Closed:** `T01`, `T19`, `T26–T32`
- **Bridge Budget:** Strictly **`< 1,000` prod Rust SLOC** total for `tally hook`.

---

## 1. Honest Two-Tier Architecture: Cooperative `< 15 ms` Hooks vs. Non-Bypassable OS & Cryptographic Membranes

`tally` is 100% explicit about what each enforcement surface guarantees:

1. **Cooperative Session Hygiene (`tally hook`, without `tally box`):** Runs inside the same OS UID and writable filesystem as the coding agent. Pre-effect `Mutate`/`Egress` hooks, post-effect local `UnconditionedMutate` sensors, and session-local `Witnessed` traces provide **fast `< 15 ms` cooperative guardrails and 4-state `O_APPEND` telemetry** against accidental agent mistakes — **not** an isolation boundary against an adversarial shell script that edits files or `.tally/` directly.
2. **Membrane 1 — OS Kernel Containment (`tally box -- <cmd>`):** Linux namespaces (`bwrap`) + seccomp-BPF make `.git` (including `commondir`) and `.tally/` physically read-only, unmount all host credentials and private signing keys, isolate working edits in a reversible candidate tree $W_{\text{cand}}$, and expose **only** `$TALLY_OUTBOX` for ledger staging — which the host promoter stamps unconditionally as `(Principal::AgentUntrusted, Modality::Reported)`.
3. **Membrane 2 — Host Promotion & Timeless Zero-Trust Verification (`tally seal` & `tally verify`):** Atomic `flock` + parent-tip CAS commit promotion on the host (`SealCommit.tla`), paired with timeless, zero-`Clock` `tally verify(base, head)` loading policy and Ed25519 public keys strictly from `<base>` and accepting **only** live hermetic `scope ∪ inputs` re-executions (`--exec`) or verified offline Ed25519 `TrustedVerifier`/`Operator` signatures!

---

## 2. Membrane 1: `tally box -- <cmd>` & Typed `$TALLY_OUTBOX` Staging (`T26`, `T27`, Axioms W2, W5, W7)

### 2.1 Reversible Candidate Worktree, `$TALLY_OUTBOX` & Linear `SandboxTx`
- By default, `tally box [--run <id>] -- <cmd>` opens a `#[tauten::must_finish] SandboxTx` over an isolated candidate worktree $W_{\text{cand}}$ under `.git/tally/worktrees/<run_id>/` plus an empty staging directory `.git/tally/outbox/<run_id>/`, leaving the operator's primary working tree $W_0$ **bit-identically untouched** (Axiom W7).
- **Solving the Read-Only `.tally/` Write Channel Cleanly (`$TALLY_OUTBOX`):**
  - Inside `tally box`, `.tally/` is mounted `--ro-bind`, while `.git/tally/outbox/<run_id>/` is bind-mounted writable at `/run/tally-outbox` (`TALLY_OUTBOX=/run/tally-outbox`).
  - When a boxed agent runs `tally record` (e.g., to capture a `Reported` hypothesis or `--negative` dead-end refutation) or `tally run checkpoint`, `tally` writes a bounded `#[tauten::refined(byte_len <= 16384)] OutboxEntry` into `$TALLY_OUTBOX` (enforcing a hard file-count and total-byte quota).
  - On `SandboxTx` completion (or `tally seal`), the **trusted host promoter** (`packet_provenance::promote_outbox_entry`) validates schema well-formedness and **unconditionally forces `principal = AgentUntrusted`, `modality = Modality::Reported`, `signature = None`** (`outbox_promotion_never_escalates_modality`), rejecting any staged `Receipt`, `BreakGlassWaiver`, `Seal`, or Plane-B policy file!
- Abandoning (`tally run abandon <id> --reason "..." --drop-worktree`) unconditionally tears down $W_{\text{cand}}$ and its outbox, restoring $W_0$ with zero residue (`T27`).

### 2.2 OS Kernel Containment (`bwrap` + Seccomp-BPF)
Driven by Ring 0's Lean-proved `packet_provenance::box_plan` (`box_plan_ro_ledger_and_outbox_isolation`):
- **Namespaces:** `--unshare-all`, `--die-with-parent`, `--new-session`.
- **Network & key isolation (Zero `"net"` in `tally`):** Default `--unshare-net`. With `--allow-agent-net` (for commercial agents talking to their LLM endpoint), `bwrap` shares network for the child while keeping **all host credentials and signing keys (`~/.ssh`, `~/.aws`, `~/.gnupg`, `~/.config/gh`, `$XDG_CONFIG_HOME/tally/keys/`, SSH agent sockets, git credential helpers) unmounted** and `.git`/`.tally/` read-only.
- **Read-only Git & ledger mounts:** Canonicalizes `.git` and linked `commondir` and mounts both, plus `.tally/`, with `--ro-bind`.
- **Seccomp-BPF & Fail-Closed (`H2`):** Blocks `ptrace`, `mount`, `umount2`, `pivot_root`, `bpf`, `kexec_load`, nested `unshare`/`setns`, and raw sockets; missing `bwrap` or disabled user namespaces fail immediately with `TALLY_E0501 (sandbox-unavailable)`.

---

## 3. Membrane 2: Paradox-Free `tally seal`, Timeless Zero-Trust `tally verify` & `tally why` (`T28–T32`)

### 3.1 Paradox-Free Atomic Host Commit Sealing (`tally seal`, `SealCommit.tla`)
A Git commit object hashes its root tree OID, so no file *inside* a commit can contain that commit's own OID! `tally seal` eliminates self-hashing circularity and 16 KiB hunk overflows completely:

`tally seal -m "<msg>" [--cite <record-id>...] [--run <id>] [--stands-for <old-commit>] [--sign] [--jsonl]`:
1. **Refuses inside `tally box`** (where `.git` and `.tally/` are read-only) and drains/promotes any pending `$TALLY_OUTBOX` entries strictly as `Reported`.
2. **Acquires exclusive `.git/tally/seal.lock` (`flock`)** inside a `#[tauten::must_finish] SealTx`.
3. **Evaluates `packet_provenance::admit_seal` (`admit_seal_cas_and_provenance_sound`):**
   - Verifies parent-tip CAS preimage (`shown_parent == now_parent`).
   - Verifies clean local `UnconditionedMutate` hygiene and `Tri::Yes` on all diff-owed `Mode::Enforce` `Boundary::Seal` obligations (note: post-gate code edits automatically alter `Tree ↾ scope` `pin_sha`, invalidating stale receipts without extra taint machinery!).
4. **Writes Content-Addressed Hunk Manifest & Tree-Keyed `RunEvent::Seal` (Zero Self-Hash!):**
   - Extracts `-U0 --no-renames` diff hunks over non-`.tally/runs` paths, stores the full hunk table in portable CAS **`.tally/blobs/sha256/<ab>/<hunks_sha256>.blob`** (unbounded hunk count with zero 16 KiB overflow!), and writes `<= 16 KiB` refined `RunEvent::Seal` (`.tally/runs/<YYYY-MM>/<run_id>/<seq>-seal-<hash8>.json`) keyed by **`(parent_oid, content_tree_sha, hunks_sha256)`** — never the commit's own OID!
5. **Commits With Native Git Trailers + Post-Commit `refs/tally/seals` Note:**
   - Appends deterministic trailers (`Tally-Run`, `Tally-Hunks-Sha256`, `Tally-Cite`, `Tally-Policy-Base`, and optional `Tally-Stands-For`) directly to the Git commit message (surviving `git rebase` and `git cherry-pick` natively!), advances the branch ref via CAS, and appends a post-commit `SealAttestation { commit_oid, tree_oid, run_id, seal_event_sha256, ed25519_sig }` to **`refs/tally/seals`**.

### 3.2 Timeless Zero-Trust Verification (`tally verify`, `T29`, `T30`, `verify_soundness`)
`tally verify [<base>..<head>] [--boundary seal|egress] [--policy-commit <oid>] [--exec | --require-signed] [--jsonl]`:
- **Statically Timeless (Zero `Clock` Port!):** `tally verify` does **not** take the `Clock` port (`EvalMode::TimelessVerify`, enforced by `TAU-E001`). Verifying `base..head` today or six months later yields the exact same mathematical result (`timeless_verify_clock_independent`); `TTL` aging governs only live operational commands (`stale`, `packet`, `gate status`).
- **Policy & Trust Root Anchored Strictly at `<base>`:** Loads `.tally/schema.toml`, `.tally/trust.toml`, and `.tally/gates/*.toml` (including `exclude_globs` and public keys) strictly from `--policy-commit` (default: `<base>`), defeating self-weakening PR branches (**Adversary A5**).
- **Zero Trust in Unsigned or Unhermetic PR Receipts (`verify_soundness` & `pr_adversary_cannot_forge_verify`):**
  For every `Mode::Enforce` obligation $g \in \mathsf{policy}(\text{base})$ owed by `diff(base, head)`:
  - `g.accept == ∅` $\implies$ unconditional `Deny` ($\bot$).
  - Otherwise, `verify` accepts $g$ **only if**:
    1. **Live Hermetic Re-Execution (`--exec`):** `tally verify --exec` runs $g$'s verifier and all declared `[[controls]]` inside the hermetic `bwrap` sandbox mounting **only `tree(head) ↾ (g.scope ∪ g.inputs)` RO** (`--unshare-net`, pinned `env_digest` + `toolchain_digest`), observing conserved host `Account` (`remainder == 0, judged > 0`) and every control exiting non-zero (`controls >= 1 ∨ allow_uncontrolled`); **OR**
    2. **Verified `TrustedVerifier` Ed25519 Signature:** `head` carries a `RunEvent::Receipt` with `hermetic == true` matching `(g.id, g.base_def_digest, scope_sha(head, g.scope))`, `fold_universe == Tri::Yes`, and a valid Ed25519 signature under `TrustRoot(base).verifier_keys`; **OR**
    3. **Verified `Operator` Ed25519 Signature / Break-Glass Waiver:** Either `"human_attested" ∈ g.accept` with an `Operator(base)`-signed attestation for `(g.id, g.base_def_digest, scope_sha(head, g.scope))`, or an `Operator(base)`-signed single-tree `BreakGlassWaiver` for `(g.id, g.base_def_digest, head_content_tree_sha)` (unblocking a broken gate at `base`, surfaced explicitly as `AcceptedWithBreakGlassWaiver`).
- **Port Purity:** `tally verify --require-signed` takes **only** `(FsRead, GitRead, IndexRead)`; `tally verify --exec` additionally takes `(Sandbox, SpoolStore)` while keeping the repository working tree and `.tally/` 100% untouched!

### 3.3 Rebase-Surviving `tally why <path>:<line>` (`T31`, Axiom W7)
`tally why <path>:<line> [--jsonl | --locs]`:
1. Uses offline `gix` blame to identify introducing commit `C` and normalized hunk content SHA-256 `H`.
2. Resolves provenance via Ring 0 `packet_provenance::resolve_why` using commit trailers (`Tally-Hunks-Sha256`, `Tally-Run`, `Tally-Stands-For`), `refs/tally/seals`, and `.tally/blobs/` hunk manifests:
   - `Current`: `C` carries a verified seal note/trailer whose hunk blob covers `(path, line)`.
   - `MovedByContent`: `C` was rebased/cherry-picked/amended, and a unique sealed hunk matches `(path, content_sha256 == H)`.
   - `MovedByHop`: A `Tally-Stands-For` lineage chain links back to the justifying seal.
   - `Unrecorded`: Honest `Unrecorded` verdict — zero heuristic fabrication.

---

## 4. Thin `< 1,000` SLOC Cooperative Harness Translators (`tally hook`) & `tally doctor` (`T01`, `T19`, `T25`, `T29`)

### 4.1 Harness-to-Domain Translation (`tally hook`, Zero Harness Nouns Below Ring 4!)
`tally hook {claude, pi, agy, harness, git}` (`< 1,000` prod Rust SLOC total) translates external harness lifecycle callbacks into domain-agnostic Ring-2 operations:

| External Harness Callback | Domain-Agnostic Ring-2 Operation (`< 15 ms` warm, `stratified_no_deadlock`) |
| :--- | :--- |
| Session init | Auto-matches subject-keyed active/dormant run and projects `tally packet --budget 8192`. |
| Pre-tool / pre-command | Evaluates `Boundary::Mutate` / `Boundary::Egress` over `I(HEAD:.tally) ⊕ Δ_dirty` (`Stratum::RemediationAndRead` always passes!), appends 4-state `HookEventRow` to XDG telemetry via `O_APPEND`, and blocks on `MatchedDeny { enforced: true }` or `EvalError`. |
| Post-tool / post-command | Appends `DirectRead { pin_digest, observed_at_cut }` on file reads; if an out-of-band shell command modified `Boundary::Mutate`-guarded paths without pre-command conditioning, sets local `UnconditionedMutate` session hygiene alert (`T19`). |
| Child-agent completion | Invokes `tally witness merge-child`, recording `DelegatedRead` entries (kept strictly distinct from parent `DirectRead`, `T18`). |
| Context compaction | Invokes `tally witness cut` (`ContextCut(k)`) and re-projects `tally packet --budget 6144` (`T03`). |
| `git pre-commit` / `pre-push` | Delegates to `tally verify --staged --boundary seal` and `tally verify @{u}..HEAD --boundary egress` (`T29`). |

### 4.2 `tally doctor` (`T01`)
Read-only diagnostic command (`tally doctor [--jsonl]`, `DoctorCheckRow`) verifying:
- `.tally/{config,schema,trust}.toml` well-formedness, Ed25519 public-key parsing, and `.tally/gates/*.toml` control presence.
- Portable `.tally/blobs/sha256/` CAS integrity and offline mounted ODB reachability (`GIT_NO_LAZY_FETCH=1`).
- Linux `bwrap` + unprivileged user-namespace + seccomp hermetic sandbox probe (`H2`).
- Tree-addressed `index-<head_tally_tree_sha>.sqlite` snapshot presence for the current worktree `HEAD` (zero write locks, zero `CURRENT` pointer).
- Contradictory `Affirmative`/`Negative` judgments or divergent supersessions (`|superseded_by| > 1`).
- Installed `tally hook` freshness, XDG `{spool,telemetry,traces}` `O_APPEND` health, and optional Borrowed Giants (`seam`, `stride`, `reel`, `strop`, `duckdb`).
