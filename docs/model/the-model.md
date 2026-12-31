# The Model ($\mathcal{M}_{\text{tally}}$)

> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — binding open-schema judgments, negative refutations, and cryptographically or hermetically verified receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing zero-trust boundary admission across mutation, commit sealing, and egress.**

## 1. The Split-Tally Principle

A medieval split tally stick was notched and split lengthwise into **stock** and **foil**: neither party could alter its half without failing to match the other. In `tally`, every durable epistemic judgment and verification receipt is notched to **content-addressed witness pins** ($\Pi$) in the verifiable world $\mathcal{W}$ under explicit principals and cryptographic/execution trust roots ($\mathcal{R}_{\text{trust}}$). Whenever cited byte slices are modified or deleted, coupled external snapshots drift, or upstream premises are superseded, `tally` withdraws settled standing automatically—without false-positive storms when unrelated lines change or formatting runs.

---

## 2. Five Physical Substrates, Principals, Adversary System & Host Assumptions

### Five Physical Substrates & Explicit Principals
Every transition is tagged with $\mathsf{Principal} ::= \mathsf{AgentUntrusted} \mid \mathsf{HostSession}(\text{id}) \mid \mathsf{TrustedVerifier}(\text{key\_id}) \mid \mathsf{Operator}(\text{key\_id})$ against **`TrustRoot(base)`** (`.tally/trust.toml` + `.tally/gates/*.toml` loaded strictly from `<base>`):

1. **Human Operator ($\mathcal{H}$):** High judgment, low I/O bandwidth, zero retyping (**C2**), holding offline Ed25519 / OpenSSH `Operator` keys (`.tally/trust.toml`) for signed `HumanAttested` records and single-tree `BreakGlassWaiver`s strictly outside `tally box`.
2. **Untrusted Stochastic Agent Loop ($\mathcal{L}_{\text{LLM}} / \mathcal{A}$, `AgentUntrusted`):** Stateless conditional token sampler $P(y \mid x_{\le W})$, finite window $W$, $\varepsilon > 0$ hallucination rate (`agy`, `claude`, `pi`, standalone harness).
3. **Verifiable Ground-Truth World ($\mathcal{W}$):** Local and mounted offline repository Git ODBs (`GIT_NO_LAZY_FETCH=1`), baseline tree $W_0$, reversible candidate worktrees $W_{\text{cand}}$, and **hermetic `bwrap` verifiers** mounting **only `W ↾ (scope ∪ inputs)` RO** (`--unshare-net`).
4. **Two-Plane Git Ledger (`.tally/` + `refs/tally/seals`), Tree-SHA Overlay & Non-Git XDG State:**
   - **Plane A (Conflict-Free Set-Union Join-Semilattice):** Portable Git-tracked `.tally/blobs/sha256/` CAS (`BlobPin` snapshots + `-U0` seal hunk tables), `<= 16 KiB` refined `.tally/runs/` events, immutable `.tally/records/<kind>/<slug>.md` creations (`supersedes` declared in the *new* file), append-only `.tally/events/` (`SnapshotMeta`, `ConfirmedNotModified`, `Retire`, `Repin`, `AckStale`, `BreakGlassWaiver`), and `refs/tally/seals`.
   - **Plane B (Standard Git 3-Way Merge):** `.tally/{config,schema,trust}.toml`, `.tally/gates/*.toml`, and `Draft` prose edits.
   - **Zero-Pointer Tree-Addressed Overlay:** `.git/tally/indexes/index-<head_tally_tree_sha>.sqlite` (`SQLITE_OPEN_READONLY` across 16 concurrent worktrees, zero `CURRENT` pointer) + in-memory $\Delta_{\text{dirty}}$.
   - **Non-Git XDG State (`$XDG_STATE_HOME/tally/`):** Non-cited verifier stdout/stderr `spool/`, `O_APPEND` 4-state `telemetry/`, and session-local witness `traces/`.
5. **Two-Membrane Enforcement ($\mathcal{G}$) vs Cooperative Hooks:**
   - *Cooperative Hooks (`tally hook`, `!box`):* Fast `< 15 ms` local session guardrails and 4-state telemetry sensors (explicitly cooperative, never misrepresented as an OS security sandbox).
   - *Membrane 1 (`tally box -- <cmd>`):* OS `bwrap` + seccomp containment with RO `.git`/`.tally`, unmounted keys/credentials, and writable `$TALLY_OUTBOX` promoted strictly as `(AgentUntrusted, Modality::Reported)`.
   - *Membrane 2 (`tally seal` & `tally verify(base, head)`):* Paradox-free commit trailers + `.tally/blobs/` hunk CAS + `refs/tally/seals`, paired with **timeless zero-trust `tally verify`** (zero `Clock` port; never trusts unsigned PR receipts—either re-executes hermetically via `--exec` or verifies offline Ed25519 `TrustedVerifier`/`Operator` signatures from `TrustRoot(base)`).

### Named Adversaries (`A1–A9`)
- **A1:** Stochastic hallucination, partial-scan overclaiming (defeated by host-computed conserved `Account`), & citing unwitnessed files.
- **A2:** Silent structural, coupled (`ProductPin`), & lifecycle rot—plus false-refutation alert storms on unrelated file edits or `cargo fmt`.
- **A3:** Forging unsigned `.tally/runs/*.json` receipts in a PR, `$TALLY_OUTBOX` modality escalation, or conflating `ContextCut(k)` / child summaries with live direct reads.
- **A4:** Context truncation dropping owed obligations, or historical stale/negative records permanently wedging fixed packet budgets.
- **A5:** Out-of-band shell writes, `build.rs` host escapes during `gate run`, undeclared files/env values outside `scope ∪ inputs`, & PRs weakening `.tally/gates/`.
- **A6:** Multi-worktree SQLite write locks, shared `CURRENT` pointer thrashing, in-place metadata merge conflicts, & broken base-gate wedges.
- **A7:** Uncontrolled or vacuous `exit 0` verifiers & vacuous `Unmatched`-only soak promotions.
- **A8:** Implicit promisor network fetches & retroactive wall-clock `TTL` failures on historical commits.
- **A9:** Non-portable XDG-only `BlobPin`s vs Git ODB bloat from raw test stdout/stderr logs.

### Host Assumptions (`H1–H5`)
- **H1:** Git ODB / SHA-256 collision resistance, Ed25519 EUF-CMA unforgeability, & atomic POSIX `fsync(2)` + `rename(2)`.
- **H2:** Linux `bwrap` namespaces + seccomp-BPF enforce RO mounts, sparse `scope ∪ inputs` roots, and `--unshare-net` (fail-closed `TALLY_E0501`).
- **H3:** Hermetic verifiers see only `(Tree ↾ (scope ∪ inputs), toolchain_mounts, env_allow)` with `--unshare-net`, enforcing determinism over `(pin_sha, def_digest)` by OS isolation.
- **H4:** Private `TrustedVerifier` and `Operator` signing keys stay outside `tally box` and untrusted PRs; CI anchors `--policy-commit` to `<base>`.
- **H5:** POSIX `O_APPEND` writes $\le 4096$ bytes to XDG telemetry are atomic, and `flock(2)` serializes host `tally seal`.

---

## 3. The Five Universal Primitives

### Primitive 1 — Closed Pin Algebra ($\Pi$), 4-Way `SlicePin` & Dual `EvalMode`
$$\pi ::= \mathsf{SlicePin}(\text{repo}, \text{path}, [b_{\text{lo}}, b_{\text{hi}}), [l_{\text{lo}}, l_{\text{hi}}], h_{\text{blob}}, h_{\text{slice}}) \mid \mathsf{TreePin}(\text{repo}, \text{globs}, h_{\text{tree}}) \mid \mathsf{RecordPin}(\text{id}, h_{\text{blob}}) \mid \mathsf{BlobPin}(\text{uri}, h_{\text{sha256}}, t_{\text{obs}}, \text{ttl}) \mid \mathsf{ProductPin}(\pi_1, \pi_2)$$
- **Honest `SlicePin` Scope:** Witnesses the cited slice of `path` only; cross-file invariants require a `TreePin` / `Mechanical` `Obligation`.
- **4-Way Structural Semantics (`Stale != Refuted`):** `Intact` (`h_blob` equal **or** `blob'[b_lo..b_hi]` matches `h_slice` despite edits elsewhere in `path`) $\mapsto$ `Tri::Yes`; unique relocation (`match_count == 1`) $\mapsto$ `Moved(Loc')` (`Tri::Yes`); modified (`cargo fmt` / edit) or duplicate (`match_count > 1`) on existing file $\mapsto$ **`Tri::Unknown` (*Stale*)**; deleted target (`Gone`) $\mapsto$ **`Tri::No` (*Invalidated*)**.
- **Dual Temporal Mode:** `EvalMode::TimelessVerify` (`tally verify`, zero `Clock` port, completely clock-independent) vs `EvalMode::LiveAt(now_ms)` (`tally stale`, `packet`, `gate status`, where `Expired -> Tri::Unknown` and SHA-verified `ConfirmedNotModified` renews in $O(1)$).
- **Homomorphism:** $\mathsf{eval}(\mathsf{ProductPin}(\pi_1, \pi_2), m) = \mathsf{eval}(\pi_1, m) \wedge_K \mathsf{eval}(\pi_2, m)$.

### Primitive 2 — Universal Judgment DAG ($\mathcal{K}$) & Tarjan SCC Fold
One universal Ring-0 object (**zero domain or harness nouns**):
- **Formalized `SubjectKey`:** `PathPrefix(CanonicalRelPath) | SymbolSlug(CanonicalSlug)` (non-empty on every `Judgment` and `Run`).
- **4 Discrete Non-Promotable Modalities:** `Reported | Witnessed` *(session-local conditioning)* `| Mechanical | HumanAttested` *(Ed25519 `Operator`-signed)*.
- **Join-Semilattice `RecordLifecycle` in `v_eff`:** `Draft < Active < Retired < Superseded(NonEmptySet<Id>)` where `Active => Yes`, `Draft => Unknown`, `Retired | Superseded(_) => No`.
- **Order-Independent Tarjan SCC Fold (`cycle_fold_order_independent`):** Condenses citation cycles into SCCs and folds topologically so cyclic SCCs evaluate uniformly to `Unknown ∧_K local_meet ∧_K external_exit_meet` (`!= Yes`, absorbing `No` order-independently).

### Primitive 3 — Unified Boundary Admission ($\mathsf{Admit}$), Hermetic Gates & Post-Cut Witness
- **Hermetic Execution & Complete `def_digest`:** Hashes `obligation.toml || inputs || env_digest(k,v) || toolchain_digest`; runs in `bwrap` mounting **only `scope ∪ inputs` RO** (`hermetic: true`).
- **Conserved Host `Account` & Non-Vacuous Controls:** Engine computes `judged + policy_excluded + remainder == total_in_scope` (`policy_excluded` strictly from `policy(base).exclude_globs`) and requires `controls.required >= 1` unless `allow_uncontrolled = true`.
- **Domain-Agnostic Witness:** `DirectRead(d, at_cut >= current_cut)` vs distinct `DelegatedRead` under `ContextCut(k)`.
- **Break-Glass Waiver & 4-State Soak:** `Operator`-signed single-tree `BreakGlassWaiver` unblocks broken `base` gates; XDG `O_APPEND` telemetry gates `Audit -> Enforce` on `matched >= min_matched > 0 ∧ days >= min_days ∧ eval_errors == 0`.

### Primitive 4 — Two-Plane Git Ledger & Total Run Join-Semilattice ($\mathcal{R}$)
- Plane A merges conflict-freely by set union; Plane B uses Git 3-way merge.
- Total `RunStatus` join-semilattice: `Open < Active < Closed < Abandoned(Set<Reason>) < Sealed(Set<SealId>)` (`abandon_unconditional_and_run_never_keyless`).
- Paradox-free `tally seal`: `.tally/blobs/<hunks_sha>.blob` + tree-keyed `<= 16 KiB` `RunEvent::Seal` + commit trailers + post-commit `refs/tally/seals`.

### Primitive 5 — Tree-Addressed Overlay ($I(\text{HEAD:.tally}) \oplus \Delta_{\text{dirty}}$) & Liveness Projector ($\pi_W$)
- Direct `index-<head_tally_tree_sha>.sqlite` `SQLITE_OPEN_READONLY` lookup (`< 15 ms` across 16 worktrees, zero `CURRENT` pointer).
- Liveness-preserving projector $\pi_W$: `Repin`, `AckStale`, `DemoteToAdvisory`, `Supersede`, and `Retire` move items out of `Required` Tiers 3–4 so fixed budgets recover `complete == true` (`packet_liveness_under_resolution`).

---

## 4. Meta-Axioms (`M1–M3`), Domain Axioms (`W1–W8`) & Scale Curation

- **M1:** `33/33` domain-outcome tasks (`T01–T33`, zero CLI-flag circularity) pass $k \le 3$ BFS, 14-command irredundancy (`tests/basis.rs`), and 1-to-1 real-binary E2E tests (`tests/e2e_basis.rs`).
- **M2:** Full CRUD/GC, portable `.tally/blobs/` CAS vs non-Git XDG spool/telemetry, and C1–C5 closures.
- **M3:** One calibrated verifier per failure class ([Verification Boundaries](verification-boundaries.md)).
- **W1–W8:** 4-way `SlicePin` & Tarjan SCC anti-rot (**W1**), explicit principals, `$TALLY_OUTBOX` `Reported`-only promotion & post-cut `DirectRead` (**W2**), conserved host `Account` & non-vacuous controls/soak (**W3**), two-plane ledger, total semilattices & tree-SHA RO overlay (**W4**), headline zero-trust `verify_soundness` + hermetic `scope ∪ inputs` sandbox + `BreakGlassWaiver` (**W5**), budget-monotone liveness projection (**W6**), reversible $W_0$ & paradox-free rebase provenance (**W7**), and zero domain/Ring-0 harness nouns + zero `"net"` (**W8**).
- **Scale Curation:** 4-way `SlicePin` prevents false-staleness cascades across multi-thousand-record KBs; `tally stale --contradictions` and `tally doctor` surface `Affirmative`/`Negative` overlaps and `|superseded_by| > 1`; `Operator` signing is reserved for high-leverage root policy/waivers while daily checks run autonomously via hermetic `Mechanical` gates.
