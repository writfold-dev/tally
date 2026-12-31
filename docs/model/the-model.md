# The Model ($\mathcal{M}_{\text{tally}}$)

> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — keeping daily local agent work and shims zero-friction (zero signing prompts!), binding open-schema judgments, negative refutations, and hermetic receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing zero-trust boundary admission across mutation, commit sealing, and merge verification.**

## 1. The Split-Tally Principle & Two Low-Friction Operational Tiers

A medieval split tally stick was notched and split lengthwise into **stock** and **foil**: neither party could alter its half without failing to match the other. In `tally`, every durable epistemic judgment and verification receipt is notched to **content-addressed witness pins** ($\Pi$) in the verifiable world $\mathcal{W}$ under ordered principals and base-anchored trust roots ($\mathcal{R}_{\text{trust}}(C_{\text{base}})$).

To keep daily engineering effortless while making merge soundness rock-solid, `tally` separates operations into two clean tiers:
1. **Local Daily Work (Zero Friction, Zero Crypto Prompts):** `tally record`, `tally ingest`, `tally stale`, `tally packet`, `tally gate run`, `tally seal`, `tally hook`, and external Go work shims (`bb-adapter`, `gdocs-readback`, Claude Code hooks) require **zero signing keys and zero YubiKey/passphrase prompts**.
2. **Merge / CI Gate (`tally verify <base>..<head>`):** Default verification mode is **keyless hermetic CI re-execution (`--exec`)** over each owed obligation's single mounted closure $M$. Detached `Operator(base)` SSH/GPG signatures (`ssh-agent` / hardware key / `/dev/tty` passphrase — **zero plaintext keys on disk!**) are required **only** when modifying Plane-B policy/trust files (or via `CODEOWNERS`-gated `--allow-policy-change`), pruning Plane-A history, or issuing explicit `HumanAttested` / `BreakGlassWaiver` sign-offs.

---

## 2. Five Physical Substrates, Ordered Principals, Multi-PR Adversary System & Host Assumptions

### Five Physical Substrates & Ordered Principals
Principals form a total authority order:
$$\mathsf{AgentUntrusted} < \mathsf{HostSession}(\text{session\_id}) < \mathsf{TrustedVerifier}(\text{key\_id}) < \mathsf{Operator}(\text{key\_id})$$

1. **Human Operator ($\mathcal{H}$):** High judgment, low I/O bandwidth, zero retyping (**C2**), holding SSH/GPG hardware-backed or passphrase-protected `Operator` keys (`.tally/trust.toml` public key-epoch chain: active `operator_keys`, monotonically retained `historical_operator_keys` so honest key rotation never demotes prior-epoch `HumanAttested` records against unsigned `Retire`/`Supersede`, and monotonically grow-only `revoked_operator_keys` immediately invalidating compromised keys).
2. **Untrusted Stochastic Agent Loop ($\mathcal{L}_{\text{LLM}} / \mathcal{A}$, `AgentUntrusted`):** Stateless conditional token sampler $P(y \mid x_{\le W})$, finite window $W$, $\varepsilon > 0$ hallucination rate (`agy`, `claude`, `pi`, standalone harness).
3. **Verifiable Ground-Truth World ($\mathcal{W}$):** Local and mounted offline repository Git ODBs (`GIT_NO_LAZY_FETCH=1`), baseline tree $W_0$, reversible candidate worktrees $W_{\text{cand}}$, and **hermetic `bwrap` verifiers** mounting **only `tree ↾ M_g` RO** + pinned `toolchain_closure` RO (`--unshare-net`).
4. **Content-Addressed Two-Plane Git Ledger (`.tally/`), Tree-SHA Overlay & Non-Git XDG State:**
   - **Plane A (Grow-Only Content-Addressed Set-Union Semilattice — ZERO custom Git notes refs!):** `.tally/blobs/sha256/<ab>/<sha>.blob`, `.tally/records/<kind>/<slug>-<sha12>.md`, `.tally/events/<ts>-<sha12>.json`, `.tally/runs/<ym>/<run_id>/<seq>-<kind>-<sha12>.json`, plus rebase-native commit trailers (`Tally-Run`, `Tally-Hunks-Sha256`, `Tally-Cite`). `verify(base, head)` enforces **`planeA(base) ⊆ planeA(head)` byte-for-byte** unless an `Operator(base)`-signed compaction diff is present.
   - **Plane B (`Operator(base)`-Protected Policy & Trust):** `.tally/{config,schema,trust}.toml` and `.tally/gates/*.toml`. Any Plane-B diff requires an `Operator(base)` detached signature over raw domain-tagged canonical bytes (or `--allow-policy-change`).
   - **Local Derived State (`.git/tally/`):** `index-<head_tally_tree_sha>.sqlite` (`SQLITE_OPEN_READONLY` across 16 worktrees, zero `CURRENT` pointer), mutable local `drafts/` scratch before `Active` promotion, `outbox/`, and candidate `worktrees/` (cleaned by local-only `tally gc`).
   - **Non-Git XDG State (`$XDG_STATE_HOME/tally/`):** Verifier stdout/stderr `spool/`, `O_APPEND` 4-state `telemetry/`, and session-local witness `traces/`.
5. **Two-Membrane Enforcement ($\mathcal{G}$) vs Cooperative Hooks:**
   - *Cooperative Hooks (`tally hook`, `!box`):* Fast `< 15 ms` local session guardrails and 4-state telemetry sensors.
   - *Membrane 1 (`tally box -- <cmd>`):* **Allowlist-only** `bwrap --tmpfs /` + seccomp containment with `--ro-bind` on the linked-worktree `.git` pointer file and `.tally/`, host `git` invoked strictly with `--git-dir=<trusted_host_gitdir> -c core.fsmonitor=false`, and `$TALLY_OUTBOX` drained with `O_NOFOLLOW` + regular-file `S_ISREG` checks as `(AgentUntrusted, Modality::Reported)`.
   - *Membrane 2 (`tally seal` & `tally verify <base>..<head>`):* Zero-prompt trailer-based `seal` + timeless zero-`Clock` `verify` enforcing `is_ancestor(base, head)`, Plane-B `Operator(base)` guard, Plane-A monotonicity, and single-closure $M$ obligations (machine-checked in [`models/relational/TallyAdversary.als`](../../models/relational/TallyAdversary.als)).

### Named Adversaries (`A1–A9`) & Host Assumptions (`H1–H5`)
- **Adversaries (`A1–A9`):** Hallucinated/unwitnessed citations (`A1`), structural/coupled rot & cross-path false-fresh moves (`A2`), receipt forgery & `Reported`-over-`HumanAttested` curation hijacking (`A3`), packet pollution & global stale-warning suppression (`A4`), multi-PR Plane-B takeover, unpinned input reads & `.git` `core.fsmonitor` escapes (`A5`), multi-worktree `CURRENT` thrash & slug/notes collisions (`A6`), vacuous verifiers & brittle `.patch` controls (`A7`), lazy-fetch network side effects, fake SHA renewal & retroactive TTL failures (`A8`), non-portable `BlobPin`s & Plane-A history erasure (`A9`).
- **Host Assumptions (`H1–H5`):** Hash collision resistance, detached Ed25519 EUF-CMA & atomic `fsync`+`rename` (`H1`), allowlist Linux `bwrap`+seccomp containment (`H2`), single-closure $M$ + `toolchain_closure_digest` hermetic verifier determinism (`H3`), hardware/passphrase-protected `Operator` keys & isolated CI keys anchored at `<base>` (`H4`), atomic `<= 4096` B `O_APPEND` & `flock` (`H5`).

---

## 3. The Five Universal Primitives

### Primitive 1 — Closed Pin Algebra ($\Pi$), Same-Path 4-Way `SlicePin` & Honest External Pins
- **Same-Path / Verified-Rename 4-Way `SlicePin` (`Stale != Refuted`):** `Intact -> Yes` on disjoint edits within `path`; `Moved(Loc') -> Yes` **strictly within the same `path` or a verified Git rename of `path`** (deleting `path` without a Git rename evaluates to **`Gone -> No`** even if identical bytes exist in a fixture or doc!); `Modified | AmbiguousDuplicate -> Unknown` (*Stale*, never `No`); `Gone -> No`.
- **Honest Two-Plane External Pins:** `EvalMode::TimelessVerify` (`tally verify`, zero `Clock`) verifies internal repo & `.tally/blobs/` CAS integrity; `EvalMode::LiveAt(t_now)` evaluates external `BlobPin` `TTL` freshness in the **live advisory / pre-flight plane** and cross-repo staleness over explicit **`eval(K, LocalRepos, t_now)`** (`GIT_NO_LAZY_FETCH=1`). Renewal pipes real bytes into `tally ingest` (zero digest-only renewal flags!).

### Primitive 2 — Universal Judgment DAG ($\mathcal{K}$), Unified Receipts, Principal Order & Monotone Kleene Fixpoint
- **Unified Nodes:** Authored `Judgment`s carry `Reported | Witnessed | HumanAttested` (`Draft` in local `.git/tally/drafts/`, immutable content-addressed `Active` `.md` in Plane A); `Receipt` is the sole representation of `Mechanical` verifier evidence.
- **Local-Only `Witnessed` & Hereditary `is_verified_standing`:** `HostSession` has no portable cross-clone key (`Witnessed` evaluates as `Reported` on other clones); `is_verified_standing` holds iff own modality is authenticated `Mechanical | HumanAttested` **and** every transitive dependency is `is_verified_standing`.
- **Principal-Ordered Curation & Softened `Superseded`:** `Supersede`/`Retire`/`Repin` requires `principal(event) >= principal(target)`; **`Superseded` maps to `Tri::Unknown` (*Stale — review/re-pin needed*)** while `Retired` maps to `Tri::No`.
- **Simple Monotone Kleene Fixed-Point Iteration:** Synchronous iteration from `Unknown` (`x^{(t+1)}(u) = local(u) ∧_K ⋀ x^{(t)}(w)`) converges in $\le |V|$ rounds to the unique fixed point (`kleene_fixpoint_unique_and_order_independent`) — 10× simpler than SCC stack!

### Primitive 3 — Unified Boundary Admission ($\mathsf{Admit}$) & Single Mounted Closure $M$
- **ONE Mounted Closure `mount_globs` ($M$):** Deletes the 3-way separate scope, input, and exclusion split and host-PATH host-dependent definition digest. Portable `input_digest = sha256("tally.input.v1\0" || tree(head) ↾ M || toolchain_closure_digest || canonical_gate_toml)`; owed **iff** `tree(head) ↾ M != tree(base) ↾ M`.
- **Honest Multi-Target `Account` & Self-Contained Controls:** `Account` tracks `judged + remainder == total_targets` across $N$ pins and $C \ge 1$ self-contained `control_argv` / `overlay_dir` negative controls.
- **Interval Witness & Monotone Cut:** `DirectRead([a, b))` witnesses any sub-slice `[lo, hi) ⊆ [a, b)` post-cut; `witness cut` advances **`current_cut = current_cut + 1`**.

### Primitive 4 — Content-Addressed Two-Plane Git Ledger & Total Run Semilattice ($\mathcal{R}$)
- Content-addressed Plane-A filenames eliminate add/add collisions; `Tally-*` commit trailers eliminate custom Git notes refs; `content_tree_sha = sha256(tree(head) \ {.tally/runs/**, .tally/events/**})` eliminates self-reference; total `RunStatus` join-semilattice `Open < Active < Closed < Abandoned(Set) < Sealed(Set)`.

### Primitive 5 — Tree-Addressed Overlay ($I(\text{HEAD:.tally}) \oplus \Delta_{\text{dirty}}$) & Per-Run Projector ($\pi_W$)
- Direct `index-<head_tally_tree_sha>.sqlite` `SQLITE_OPEN_READONLY` lookup (`< 15 ms` across 16 worktrees, zero `CURRENT` pointer) + local-only `tally gc`.
- **Per-Run `AckStale(run_id, record_id)`:** Restores `complete == true` within `run_id` while preserving cold-session visibility in future runs until re-pinned or retired.

---

## 4. Meta-Axioms (`M1–M3`) & Domain Axioms (`W1–W8`)

- **M1:** `33/33` domain-outcome tasks (`T01–T33`) pass $k \le 3$ BFS, 14-command irredundancy (`tests/basis.rs`), and 1-to-1 real-binary E2E tests (`tests/e2e_basis.rs`).
- **M2:** Full CRUD, local-only `tally gc`, portable `.tally/blobs/` CAS vs non-Git XDG state, and C1–C5 closures.
- **M3:** One calibrated verifier per failure class with **zero Lean/Alloy overlap** ([Verification Boundaries](verification-boundaries.md)).
- **W1–W8:** Same-path 4-way `SlicePin` & monotone Kleene fixpoint (**W1**), ordered principals, hereditary standing & interval witness (**W2**), honest multi-target `Account` & self-contained controls/soak (**W3**), content-addressed monotone Plane A, total semilattices & tree-SHA RO overlay (**W4**), multi-PR `verify_soundness` (ancestry, Plane-B guard, Plane-A monotonicity, single closure $M$) (**W5**), per-run `AckStale` budget liveness (**W6**), allowlist `tally box` + RO `.git` pointer + trailer provenance (**W7**), and zero domain/Ring-0 harness nouns + zero `"net"` (**W8**).
