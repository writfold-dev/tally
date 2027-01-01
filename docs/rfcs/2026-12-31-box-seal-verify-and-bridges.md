# RFC 4: Two-Membrane Enforcement (Allowlist `box` + `O_NOFOLLOW` `$TALLY_OUTBOX`, Trailer-Only `seal`, Timeless Zero-Trust `verify`, `why`) & Low-Friction Cooperative Bridges (`hook`, `doctor`)

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Multi-PR Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Verification Contract:** [RFC 5: Verification Boundaries & Formal Models](2026-12-31-verification-boundaries-and-formal-models.md)
- **Axioms Enforced:** `M1`, `M2`, `W2`, `W5`, `W7`, `W8`
- **Basis Tasks Closed:** `T01`, `T19`, `T26–T32`
- **Bridge Budget:** Strictly **`< 1,000` prod Rust SLOC** total for `tally hook`.

---

## 1. Low-Friction Two-Tier Architecture: Zero-Prompt Daily Work vs. Non-Bypassable OS & Merge Membranes

`tally` keeps local daily work effortless while making containment and merge verification rock-solid:

1. **Zero-Friction Daily Session Hygiene (`tally hook` & Go work shims, `!box`):** Runs inside the user's normal workstation/worktree with **zero signing keys and zero YubiKey/passphrase prompts**. Cooperative `< 15 ms` hooks (`claude`, `pi`, `agy`, `harness`, `git`) and external shims (`bb-adapter`, `gdocs-readback`) provide live context packets, interval witness tracking, local `UnconditionedMutate` hygiene alerts, and 4-state `O_APPEND` telemetry — honestly framed as cooperative guardrails rather than an OS security boundary.
2. **Membrane 1 — Allowlist OS Kernel Containment (`tally box -- <cmd>`):** Starts from an **empty `--tmpfs /` allowlist root** (never a denylist!), bind-mounts the linked worktree's `.git` pointer file and `.tally/` read-only, invokes host `git` with `--git-dir=<trusted_host_gitdir> -c core.fsmonitor=false`, and drains `$TALLY_OUTBOX` with `O_NOFOLLOW` + regular-file `S_ISREG` checks strictly as `(AgentUntrusted, Modality::Reported)`.
3. **Membrane 2 — Zero-Prompt Trailer `tally seal` & Keyless/Detached-Sig Timeless `tally verify`:** Atomic `flock` + parent-tip CAS commit promotion using **rebase-native commit trailers only** (zero custom Git notes refs, zero signing prompts on normal commits!), paired with timeless zero-`Clock` `tally verify <base>..<head>` enforcing `is_ancestor(base, head)`, built-in `Operator(base)` Plane-B detached-signature protection, Plane-A monotonicity, and **default keyless hermetic re-execution (`--exec`)** over each owed obligation's single mounted closure $M$.

---

## 2. Membrane 1: Allowlist `tally box -- <cmd>` & Confused-Deputy `.git` Defense (`T26`, `T27`, Blocker #5)

### 2.1 Strict Allowlist-Only `bwrap` Root (Zero Denylist Gaps!)
Driven by Ring 0's Lean-proved `packet_provenance::box_plan` (`allowlist_box_plan_ro_git_pointer_and_outbox_non_escalation`), `tally box [--run <id>] [--allow-agent-net] -- <cmd>` opens a `#[tauten::must_finish] SandboxTx` over candidate worktree $W_{\text{cand}}$ (`.git/tally/worktrees/<run_id>/`), preserving baseline $W_0$ bit-identically:
- **Empty synthetic root (`--tmpfs /`):** Starts from an empty root filesystem and mounts **ONLY** the explicit allowlist:
  1. `/work`: writable candidate worktree $W_{\text{cand}}$,
  2. `/work/.tally`: `--ro-bind` of the repository's `.tally/` directory,
  3. `/work/.git` **and** resolved host `gitdir`/`commondir`: **`--ro-bind`** (both the linked-worktree `.git` pointer file itself and the backing Git object/metadata directories are read-only mountpoints!),
  4. Explicit read-only toolchain closure (`/usr`, `/bin`, `/lib`, `/lib64`, or pinned Gripsack store closure + explicit opted-in agent runtime binary),
  5. `/run/tally-outbox` (`TALLY_OUTBOX=/run/tally-outbox`): writable staging directory (`nosuid,nodev`), plus ephemeral `--tmpfs /tmp` and minimal `--dev /dev`.
- **Invisible by construction:** Because `tally box` uses an allowlist rather than a denylist, `/var/run/docker.sock`, `/mnt/c`, `/mnt/d`, `$HOME` (`~/.ssh`, `~/.gnupg`, `~/.netrc`, `~/.aws`, `~/.config`), `SSH_AUTH_SOCK`, sibling repositories, and backup mirrors **do not exist anywhere in the sandbox namespace** — even when `--allow-agent-net` shares network for an external LLM CLI.
- **Seccomp-BPF & Fail-Closed (`H2`):** `--unshare-all`, `--die-with-parent`, `--new-session`; blocks `ptrace`, `mount`, `umount2`, `pivot_root`, `bpf`, `kexec_load`, nested `unshare`/`setns`, and raw sockets; missing `bwrap` fails closed with `TALLY_E0501`.

### 2.2 Defeating Linked-Worktree `.git` (`core.fsmonitor`) & `$TALLY_OUTBOX` Symlink/FIFO Attacks
- **Linked-Worktree `.git` Pointer Hardening:**
  1. Inside `bwrap`, `/work/.git` is a `--ro-bind` mountpoint: the boxed process can neither overwrite its `gitdir:` target nor `unlink`/`rename` it (`EBUSY`), so it cannot plant a rogue `.git/config` with `core.fsmonitor` or malicious hooks.
  2. On the host, `tally` **never** discovers `.git` from inside $W_{\text{cand}}$: every host `gix` or `git` subprocess inspecting $W_{\text{cand}}$ passes explicit **`--git-dir=<trusted_host_worktree_gitdir> --work-tree=<W_cand> -c core.fsmonitor=false -c core.hooksPath=/dev/null`**, and verifies via `lstat(2)` that `$W_cand/.git` remains the unmodified regular pointer file created by `SandboxTx`.
- **Hardened `$TALLY_OUTBOX` Host Drain:**
  - At host drain time (`SandboxTx::finish` or `tally seal`), the host promoter opens the outbox directory FD and opens each entry strictly with **`openat(..., O_RDONLY | O_NOFOLLOW | O_CLOEXEC | O_NONBLOCK)`**, verifies `fstat(2)` **`S_ISREG(st_mode) && st_nlink == 1`**, and enforces **max file count ($\le 256$)** and **max entry size ($\le 16{,}384$ bytes)** *before* reading or parsing JSON.
  - Symlinks, FIFOs, device nodes, subdirectories, hardlinks, oversized files, and any non-draft record types (receipts, waivers, policy TOMLs) are immediately rejected; valid entries are written to content-addressed Plane-A paths stamped unconditionally as `(PrincipalRank::AgentUntrusted, AuthoredModality::Reported)`.

---

## 3. Membrane 2: Trailer-Only `tally seal`, Multi-PR Zero-Trust `tally verify` & `tally why` (`T28–T32`)

### 3.1 Zero-Prompt, Trailer-Only Host Commit Sealing (`tally seal`, Zero custom Git notes refs!)
`tally seal` deletes custom Git notes refs completely so every sealed artifact travels with plain `git clone`, `git push`, and `git rebase` with **zero custom refspecs, zero notes merge conflicts, and zero signing prompts**:

`tally seal -m "<msg>" [--cite <record-id>...] [--run <id>] [--stands-for <old-commit>] [--jsonl]`:
1. **Refuses inside `tally box`** and drains any pending `$TALLY_OUTBOX` entries via the `O_NOFOLLOW` regular-file promoter strictly as `Reported`.
2. **Acquires exclusive `.git/tally/seal.lock` (`flock`)** inside a `#[tauten::must_finish] SealTx` and verifies `admit_seal` (parent-tip CAS `shown_parent == now_parent`, clean local `Mutate` hygiene, and `Tri::Yes` on diff-owed `Mode::Enforce` `Boundary::Seal` obligations).
3. **Writes Content-Addressed Hunk Manifest & Non-Circular `RunEvent::Seal`:**
   - Computes `content_tree_sha = sha256(canonical_tree(tree(staged) \ {.tally/runs/**, .tally/events/**}))` (excluding `.tally/{runs,events}/**` so appending `RunEvent::Seal` leaves `content_tree_sha` invariant!).
   - Writes `-U0 --no-renames` diff hunks to portable CAS **`.tally/blobs/sha256/<ab>/<hunks_sha256>.blob`** and writes content-addressed `<= 16 KiB` `RunEvent::Seal` (`.tally/runs/<ym>/<run_id>/<seq>-seal-<sha12>.json`) keyed by `(parent_oid, content_tree_sha, hunks_sha256)`.
4. **Commits With Rebase-Native Git Trailers Only:**
   - Appends deterministic commit trailers (`Tally-Run`, `Tally-Hunks-Sha256`, `Tally-Cite`, and optional `Tally-Stands-For`) directly to the Git commit message and updates the branch ref via CAS.

### 3.2 Multi-PR Timeless Zero-Trust Verification (`tally verify`, `T30`, `TallyAdversary.als`)
`tally verify <base>..<head> [--boundary seal|egress] [--exec | --require-signed] [--allow-policy-change] [--jsonl]` (default verification mode: **`--exec`**):
- **Statically Timeless (Zero `Clock` Port!):** `tally verify` omits the `Clock` port (`EvalMode::TimelessVerify`, enforced by `TAU-E001`).
- **Four Non-Removable Multi-PR Soundness Guards (`verify_soundness_and_ancestry_plane_guards`):**
  1. **Ancestry Precondition:** Verifies `is_ancestor(base, head)` in the Git commit DAG (`TALLY_E0401` if false), ensuring `tree(head)` is the exact merge result with zero target-tip divergence.
  2. **Built-In Plane-B Policy/Trust & Key-Epoch Protection:** Loads `TrustRoot(base)` and `policy(base)` strictly from `<base>`. If `tree(head) ↾ PlaneB != tree(base) ↾ PlaneB` (touching `.tally/{trust,schema,config}.toml` or `.tally/gates/*.toml`), `verify` **unconditionally requires** non-empty active `operator_keys(head)`, `operator_keys(head) ⊆ historical_operator_keys(head)`, `operator_keys(head) ∩ revoked_operator_keys(head) = ∅`, monotonic retention of `historical_operator_keys(base) ⊆ historical_operator_keys(head)` and `revoked_operator_keys(base) ⊆ revoked_operator_keys(head)`, and either a valid detached active `Operator(base)` signature (`operator_keys(base) \ revoked_operator_keys(base)`) over `"tally.plane-b.v1\0" || plane_b_oid(base) || plane_b_oid(head)` **or** explicit CI `--allow-policy-change` gated by platform `CODEOWNERS` — defeating multi-PR trust-root takeover while ensuring honest key rotation never demotes prior-epoch `HumanAttested` records! Newly added operator-signed Plane-A records/curation events in `head \ base` must likewise be signed by an active key (never a rotated-out passive key). **Proposed, owner has not decided:** a new signed record or event is also refused when its key is not yet enrolled ([RFC 5 §4.1](2026-12-31-verification-boundaries-and-formal-models.md), question 7). Open: active in base, in head, or both (question 4); as long as either is enough, the merge that rotates a key out can still carry new records signed with it. Also open: the approval above binds two contents, not a point in history, so it can be replayed (question 3).
  3. **Built-In Plane-A Monotonicity:** Enforces **`planeA(base) ⊆ planeA(head)` byte-for-byte** across all content-addressed Plane-A files unless a valid detached `Operator(base)` compaction signature over `"tally.plane-a-compact.v1\0" || plane_a_oid(base) || plane_a_oid(head)` is present.
  4. **Single-Closure $M$ Obligation Verification:** For every `Mode::Enforce` obligation $g \in \mathsf{policy}(\text{base})$ where `tree(head) ↾ M_g != tree(base) ↾ M_g`:
     - `g.accept == ∅` $\implies$ unconditional `Deny` ($\bot$).
     - **Default `--exec` (Keyless Low-Friction CI):** Re-executes $g$ and all self-contained `[[controls]]` hermetically inside allowlist `bwrap` mounting **only `tree(head) ↾ M_g` RO** + pinned `toolchain_closure` RO (`--unshare-net`), requiring `eval_gate_outcome == Tri::Yes`.
     - **Optional `--require-signed`:** Verifies a detached `TrustedVerifier(base)` signature directly over `("tally.receipt.v1\0" || g.id || input_digest(g, head) || outcome_yes)` computed purely from `tree(head) ↾ M_g` (zero host-machine host-dependent definition digest state!), **or** a detached `Operator(base)` `HumanAttested` / single-tree `BreakGlassWaiver` over `content_tree_sha(head)`.

### 3.3 Rebase-Surviving `tally why <path>:<line>` (`T31`, Axiom W7)
`tally why <path>:<line> [--jsonl | --locs]` uses offline `gix` blame + `Tally-*` commit trailers + `.tally/blobs/` hunk manifests (zero custom Git notes refs!) to classify `Current | MovedByContent | MovedByHop | Unrecorded`.

---

## 4. Thin `< 1,000` SLOC Cooperative Harness Translators (`tally hook`) & `tally doctor` (`T01`, `T19`, `T25`, `T29`)

### 4.1 Zero-Friction Harness-to-Domain Translation (`tally hook`, Zero Harness Nouns Below Ring 4!)
`tally hook {claude, pi, agy, harness, git}` (`< 1,000` prod Rust SLOC total) requires **zero signing keys** and translates external harness callbacks in `< 15 ms` warm:

| External Harness Callback | Domain-Agnostic Ring-2 Operation (`< 15 ms` warm, `stratified_remediation_no_deadlock`) |
| :--- | :--- |
| Session init | Auto-matches subject-keyed active/dormant run and projects `tally packet --budget 8192`. |
| Pre-tool / pre-command | Evaluates `Boundary::Mutate` / `Boundary::Egress` over `I(HEAD:.tally) ⊕ Δ_dirty` (`Stratum::RemediationAndRead` always passes!), appends 4-state `HookEventRow` to XDG telemetry via `O_APPEND`, and blocks on `MatchedDeny { enforced: true }` or `EvalError`. |
| Post-tool / post-command | Appends interval `DirectRead { byte_lo, byte_hi, observed_at_cut }` on file reads (whole-file read covers every sub-slice!); sets local `UnconditionedMutate` session hygiene alert on unconditioned out-of-band shell writes (`T19`). |
| Child-agent completion | Invokes `tally witness merge-child`, recording distinct `DelegatedRead` entries (`T18`). |
| Context compaction | Invokes `tally witness cut` (`current_cut = current_cut + 1`) and re-projects `tally packet --budget 6144` (`T03`). |
| `git pre-commit` / `pre-push` | Pre-commit checks local `Seal` obligations; **pre-push (`T29`) runs live pre-flight coupled-contract (`ProductPin` / `BlobPin` TTL & mounted sibling-repo `LocalRepos`) freshness checks alongside outbound `Boundary::Egress` verification**. |

### 4.2 `tally doctor` (`T01`)
Read-only diagnostic command (`tally doctor [--jsonl]`) verifying `.tally/{config,schema,trust}.toml` & public keys (confirming **zero plaintext private keys** under `.tally/` or `$XDG_CONFIG_HOME/tally/`), `.tally/gates/*.toml` single-closure `mount_globs` & self-contained controls, `.tally/blobs/` CAS integrity, offline mounted `[repos]` ODBs (`GIT_NO_LAZY_FETCH=1`), allowlist `bwrap`+seccomp probe (`H2`), `index-<head_tally_tree_sha>.sqlite` status, `Affirmative`/`Negative` contradictions, XDG `O_APPEND` health, and optional Borrowed Giants (`seam`, `stride`, `reel`, `strop`, `duckdb`).
