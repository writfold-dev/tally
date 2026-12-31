# RFC 1: Tally Mathematical Model ($\mathcal{M}_{\text{tally}}$), Adversary Transition System, Five Universal Primitives & `T01–T33` Completeness Basis

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Scope:** Physical substrates, principals & cryptographic/execution trust roots ($\mathcal{R}_{\text{trust}}$), adversaries (`A1–A9`), adversary transition system ($\mathcal{T}_{\text{adv}}$), host assumptions (`H1–H5`), meta-axioms (`M1–M3`), domain axioms (`W1–W8`), the Five Universal Primitives ($\Pi,\ \mathcal{K},\ \mathsf{Admit},\ \mathcal{R},\ I(\text{HEAD:.tally})\oplus\Delta_{\text{dirty}}/\pi_W$), curation & scale mechanics, degenerate-tool stress tests, ownership ladder, 14 orthogonal CLI commands, and the de-circularized 33-task Executable Completeness Basis (`T01–T33`).

---

## 1. Mathematical Identity

> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — binding open-schema judgments, negative refutations, and cryptographically or hermetically verified receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing zero-trust boundary admission across mutation, commit sealing, and egress.**

The physical metaphor is the medieval **split tally stick**: a notched record split lengthwise into **stock** and **foil** so neither party could alter an entry without failing to match the other half. In `tally`, every durable epistemic judgment and verification receipt is notched to content-addressed witness pins ($\Pi$) in the verifiable world ($\mathcal{W}$) and evaluated against explicit trust roots ($\mathcal{R}_{\text{trust}}$) anchored at the base commit.

---

## 2. Physical Substrates, Principals, Adversary System & Host Assumptions

### 2.1 Five Physical Substrates & Explicit Principals

We partition the human + stochastic coding-agent engineering world strictly by OS isolation boundaries, cryptographic signing authority, persistence lifetimes, and trust domains before naming a single command:

```text
  Human Operator (H)  <--- High judgment, low I/O bandwidth, Ed25519 Operator keys (.tally/trust.toml) ---> $EDITOR / seam / stride
         |                                                                                                   ^
         | Goal / Steer / Signed HumanAttested & BreakGlassWaiver (strictly outside box)                     | Stream<Rec<s>> / Loc
         v                                                                                                   |
  +----------------------------------------------------------------------------------------------------------+---------------+
  |  SUBSTRATE 1: Untrusted Stochastic Agent Loop (Principal::AgentUntrusted: agy, claude, pi, standalone harness)           |
  |  Stateless per call P(y | x_<=W); finite window W; hallucination rate eps > 0; direct reads vs delegated child summaries.|
  +--------------------------+-------------------------------------------------------------------------------^---------------+
                             | Untrusted edits, $TALLY_OUTBOX Reported drafts & candidate branches           | Projection pi_W
                             v                                                                               | (<= B, liveness)
  ===========================+===============================================================================+================
   SUBSTRATE 5 (G):          |  MEMBRANE 1 -- OS Containment (tally box: bwrap RO .git & .tally / $TALLY_OUTBOX -> Reported)
   Two-Membrane              +-------------------------------------------------------------------------------+
   Trust Boundary            |  MEMBRANE 2 -- Host Seal & Timeless Zero-Trust Verify (policy(base) + --exec or Ed25519 sigs)
                             |  (Note: !box hooks-only mode is cooperative <15ms workflow hygiene + 4-state XDG telemetry)
  ===========================+===============================================================================+================
                             v                                                                               |
  +---------------------------------------------------------+     Closed Pin Algebra Pi (Timeless | LiveAt)  |
  |  SUBSTRATE 3: Verifiable Ground-Truth World (W)         |<-----------------------------------------------+---------------+
  |  * Local + Mounted Repo Git ODBs (GIT_NO_LAZY_FETCH=1)  |     (Slice | Tree | Record | Blob | Product)   |               |
  |  * Candidate Tree W_cand + Baseline W_0                 |---- Hermetic bwrap Verifiers (scope U inputs) -+-> Hermetic /  |
  |  * Hermetic Verifiers V (scope U inputs RO, no net)     |     (env_digest + toolchain_digest + controls) |   Signed      |
  +---------------------------------------------------------+                                                |   Receipts    |
                                                                 +-------------------------------------------+---------------+
                                                                 |  SUBSTRATE 4: Two-Plane Git Ledger (.tally/) & XDG State
                                                                 |  * Plane A (Join-Semilattice): .tally/blobs/ CAS, <=16KiB
                                                                 |    .tally/runs/, immutable records + .tally/events/,
                                                                 |    refs/tally/seals
                                                                 |  * Plane B (3-Way Git Merge): config/schema/trust/gates
                                                                 |  * Tree-SHA RO Overlay: index-<head_tally_tree_sha>.sqlite
                                                                 |  * Non-Git XDG: stdout/stderr spool, O_APPEND telemetry,
                                                                 |    session-local witness traces
                                                                 +-----------------------------------------------------------
```

Every action carries an explicit **`Principal`**:
$$\mathsf{Principal} ::= \mathsf{AgentUntrusted} \mid \mathsf{HostSession}(\text{session\_id}) \mid \mathsf{TrustedVerifier}(\text{key\_id}) \mid \mathsf{Operator}(\text{key\_id})$$

A repository's **`TrustRoot` ($\mathcal{R}_{\text{trust}}(C_{\text{base}})$)** is loaded strictly from `.tally/trust.toml`, `.tally/schema.toml`, and `.tally/gates/*.toml` at the base/policy commit $C_{\text{base}}$ (never from the untrusted candidate tip $C_{\text{head}}$!):
- `verifier_keys`: Offline Ed25519 / OpenSSH `SSHSIG` public keys authorized to sign hermetic `Mechanical` execution receipts (CI runners or host seal keys kept outside the repository and unmounted in `tally box`).
- `operator_keys`: Offline Ed25519 / OpenSSH `SSHSIG` public keys authorized to sign `Modality::HumanAttested` records and single-tree `BreakGlassWaiver`s.

### 2.2 Named Adversaries (`A1–A9`) & Adversary Transition System ($\mathcal{T}_{\text{adv}}$)

| ID | Adversary | Concrete Failure Mode |
| :--- | :--- | :--- |
| **A1** | **Stochastic Hallucination & Partial-Scan Overclaiming** | $\mathcal{L}_{\text{LLM}}$ scans truncated output or cites 3 files out of 50 in scope, self-reports `declared_out = 47`, or fabricates citations never directly read post-compaction. |
| **A2** | **Structural, Coupled, Lifecycle & False-Positive Rot** | Cited code slices or coupled external specs (`ProductPin`) change or upstream premises are `Superseded`/`Retired` while notes remain `Active`; conversely, naive whole-blob hashing or `Modified -> No` rules trigger false-refutation storms across thousands of notes on unrelated edits or `cargo fmt`. |
| **A3** | **Epistemic Laundering, Receipt Forgery & Summary Confusion** | An unboxed agent or malicious PR edits `.tally/runs/*.json` or `.tally/records/*.md` directly to forge `Mechanical`/`HumanAttested` standing, or treats a `ContextCut(k)` compaction summary or child subagent summary as a live direct file witness. |
| **A4** | **Context Window Pollution & Budget Liveness Wedge** | Unbounded logs truncate owed obligations, or historical stale/negative records permanently saturate a fixed `budget_bytes` with no resolution transition out of `Required` tiers. |
| **A5** | **Out-of-Band Mutation, Build-Script Escape & Self-Weakening PRs** | An agent bypasses pre-tool hooks via `python3 -c`, plants a malicious `build.rs` or unit test hoping `tally gate run` executes uncontained on the host, relies on undeclared files/env vars outside `scope ∪ inputs`, or weakens `.tally/gates/` inside the same PR branch. |
| **A6** | **Multi-Worktree Contention, `CURRENT` Thrashing & Merge Conflicts** | 16 parallel worktrees stall on SQLite write locks, thrash a single `.git/tally/indexes/CURRENT` pointer across branches, conflict on in-place metadata edits, or wedge on a broken gate at `base`. |
| **A7** | **Vacuous Verifiers & Vacuous Soak Promotion** | A gate omits `[[controls]]` (or its script exits `0` unconditionally), or a typoed `Audit` rule logs `10,000` `Unmatched` events (`0` errors) and gets promoted to `Enforce`. |
| **A8** | **Implicit Lazy-Fetch Network Side Effects & Retroactive TTL Failure** | Multi-repo promisor lookups trigger background Git fetches, or wall-clock `TTL` expiry causes `tally verify(base, head)` on historical commits to fail non-deterministically days later. |
| **A9** | **Non-Portable `BlobPin`s & Git ODB Log Bloat** | Storing cited `BlobPin` snapshots only in local XDG state breaks clones/CI, whereas storing multi-megabyte test stdout/stderr or hook telemetry in Git bloats `.git` and dirties `git status`. |

**Formal Adversary Transition System $\mathcal{T}_{\text{adv}} = (\Sigma, \mathcal{R}_{\text{trust}}(C_{\text{base}}), \to_{\text{adv}}, \to_{\text{host}})$:**
- **Boxed `AgentMove` ($\to_{\text{adv}}^{\text{box}}$):** Arbitrary byte edits in $W_{\text{cand}} \setminus \{\texttt{.git/}, \texttt{.tally/}\}$, arbitrary `<= 16 KiB` `OutboxEntry` writes to `$TALLY_OUTBOX`, and arbitrary `ContextCut` requests.
- **Unboxed / PR `AgentMove` ($\to_{\text{adv}}^{\text{pr}}$):** Arbitrary byte edits **anywhere** in `tree(head)` — including modifying `.tally/gates/*.toml`, mutating `.tally/records/*.md`, and injecting arbitrary unsigned or bogusly-signed `.tally/runs/**/*.json` receipts — subject **only** to inability to alter $C_{\text{base}}$ (`H1`) or forge Ed25519 signatures under private keys in $\mathcal{R}_{\text{trust}}(C_{\text{base}})$ (`H4`).
- **Headline Guarantee (`verify_soundness` & `pr_adversary_cannot_forge_verify`):** Zero-trust `tally verify(base, head)` evaluates policy and public keys strictly from $C_{\text{base}}$, rejects every unsigned or `hermetic: false` receipt, and accepts **only** live hermetic re-executions (`--exec` over `scope ∪ inputs` RO + non-vacuous controls) or Ed25519-authenticated receipts/waivers under $\mathcal{R}_{\text{trust}}(C_{\text{base}})$. Hooks-only mode (`!box`) is explicitly classified as a **cooperative `< 15 ms` local guardrail & sensor**, backed by `tally box` + `tally verify` as the cryptographic and OS enforcement roots.

### 2.3 Explicit Host Assumptions (`H1–H5`)

- **H1 (Hash Collision Resistance, Ed25519 EUF-CMA & Atomic Rename):** Git ODB digests, SHA-256, and Ed25519 signatures are cryptographically sound (collision-resistant and existentially unforgeable under chosen-message attack), and local POSIX `fsync(2)` + `rename(2)` publish files atomically within a filesystem.
- **H2 (Linux Namespace & Seccomp Containment):** Unprivileged Linux namespaces (`bwrap`) and seccomp-BPF enforce `--ro-bind` mounts, sparse `scope ∪ inputs` root projections, and `--unshare-net`; when unavailable, `tally box` and hermetic `tally gate run` / `tally verify --exec` fail closed (`TALLY_E0501`).
- **H3 (Hermetically Enforced Verifier Scope Determinism):** Inside `tally`'s hermetic gate sandbox, only `Tree ↾ (scope ∪ inputs)`, pinned `toolchain_mounts` (`toolchain_digest`), and closed `env_allow` (`env_digest`) are mounted, with `--unshare-net` and ephemeral `tmpfs` scratch — converting determinism over `(scope, inputs, argv, env_digest, toolchain_digest)` into an OS-enforced boundary rather than an unchecked assumption.
- **H4 (Private Signing Key Isolation & Base Policy Anchor):** Private signing keys for `TrustedVerifier` and `Operator` reside strictly outside `tally box` and outside untrusted PR branches, and CI anchors `--policy-commit` to the target `<base>` ref.
- **H5 (Atomic `O_APPEND` & `flock`):** Local POSIX `O_APPEND` writes $\le 4096$ bytes (`PIPE_BUF`) to `$XDG_STATE_HOME/tally/telemetry/` do not interleave bytes across concurrent hook processes, and `flock(2)` serializes local `tally seal` transactions.

---

## 3. The Five Universal Primitives

### 3.1 Primitive 1 — Closed Pin Algebra ($\Pi$), 4-Way `SlicePin` & Dual Evaluation Modes

Every witness binding is an inductively constructed term in $\Pi$:
$$\pi ::= \mathsf{SlicePin}(\text{repo}, \text{path}, [b_{\text{lo}}, b_{\text{hi}}), [l_{\text{lo}}, l_{\text{hi}}], h_{\text{blob}}, h_{\text{slice}}) \mid \mathsf{TreePin}(\text{repo}, \text{globs}, h_{\text{tree}}) \mid \mathsf{RecordPin}(\text{id}, h_{\text{blob}}) \mid \mathsf{BlobPin}(\text{uri}, h_{\text{sha256}}, t_{\text{obs}}, \text{ttl}) \mid \mathsf{ProductPin}(\pi_1, \pi_2)$$

1. **Honest Scope of `SlicePin` vs. Cross-File Invariants:**
   A `SlicePin` witnesses **only** that the cited byte slice `[b_lo, b_hi)` of `path` matches `h_slice`. Repo-wide or multi-file invariants **must** bind a `TreePin` or a `Mechanical` `Obligation` over `scope` — never a single-file `SlicePin` alone.
2. **Exact Structural Classification (`Stale != Refuted`):**
   $$S \in \{\mathsf{Intact},\ \mathsf{Moved}(\text{Loc}'),\ \mathsf{Modified},\ \mathsf{AmbiguousDuplicate},\ \mathsf{Gone},\ \mathsf{PromisorMissing},\ \mathsf{Cycle}\}$$
   - **`Intact` (`Tri::Yes`):** Either `sha256(blob') == h_blob`, **OR** `blob'` was edited *outside* `[b_lo, b_hi)` while `sha256(blob'[b_lo..b_hi]) == h_slice` (`slice_pin_unrelated_edit_stays_intact`). Editing line 500 of a file never invalidates a `SlicePin` at lines 10–20!
   - **`Moved(Loc')` (`Tri::Yes`):** Bytes shifted offset/path, and the exact non-empty slice `h_slice` matches **uniquely** (`match_count == 1`). Evaluates to `Tri::Yes` while surfacing an advisory `repin-available` location in `tally stale --include-moved`.
   - **`Modified` | `AmbiguousDuplicate` (*Stale* $\mapsto$ `Tri::Unknown`, NEVER `Tri::No`!):** When a file or scoped tree still exists (`!Gone`) and the cited slice was edited/reformatted (`match_count == 0`, e.g. `cargo fmt`), duplicated (`match_count > 1`), or a `TreePin` digest changed, it evaluates to **`Tri::Unknown`** (*Stale / Unverified against new bytes*). Because `admits(Unknown) == false`, `Unknown` still blocks `Enforce` obligations fail-closed, without falsely declaring architectural claims logically *Refuted* (`Tri::No`) after `cargo fmt`!
   - **`Gone` (*Invalidated* $\mapsto$ `Tri::No`):** Target file/path or cited record deleted with zero unique relocation. `Tri::No` is reserved strictly for `Gone`, `Superseded`/`Retired` premises, `ConfirmedNotModified { sha_eq: false }`, and explicit failing verifiers/refutations (`v_0 == Tri::No`).
3. **Dual Temporal Evaluation (`EvalMode::TimelessVerify` vs `EvalMode::LiveAt(now_ms)`):**
   - **`TimelessVerify` (`tally verify`, zero `Clock` port!):** Ignores wall-clock `ttl` aging so `verify(base, head)` is a **pure, timeless function** of `(ODB(base), ODB(head), TrustRoot(base))` (`timeless_verify_clock_independent`), while still checking portable `.tally/blobs/<sha256>.blob` digests and rejecting `ConfirmedNotModified { sha_eq: false }` (`Tri::No`).
   - **`LiveAt(now_ms)` (`tally stale`, `tally packet`, `tally gate status`):** Evaluates `WithinTtl | ConfirmedNotModified{sha_eq, within_ttl} | Expired | ClockSkew`, mapping `Expired | ClockSkew` to `Tri::Unknown` (*Stale*) and renewing TTL in $O(1)$ via append-only `ConfirmedNotModified` events **iff** `sha_eq == true`.
4. **Product Homomorphism:** $\mathsf{eval}(\mathsf{ProductPin}(\pi_1, \pi_2), W, m) = \mathsf{eval}(\pi_1, W, m) \wedge_K \mathsf{eval}(\pi_2, W, m)$.

### 3.2 Primitive 2 — Universal Judgment DAG ($\mathcal{K}$), Explicit Definitions & Tarjan SCC Fold

Ring 0 and Ring 1 contain **zero hardcoded domain sorts**. Every epistemic record in `.tally/records/<kind>/<slug>.md` (plus its append-only `.tally/events/` deltas) lowers to one universal object:
$$J = (\text{id},\ \text{kind\_tag}: \texttt{u32},\ \text{polarity} \in \{\mathsf{Affirmative}, \mathsf{Negative}\},\ \text{subjects}: \mathsf{NonEmptySet}\langle\mathsf{SubjectKey}\rangle,\ \text{principal}: \mathsf{Principal},\ \mu: \mathsf{Modality},\ \text{lifecycle}: \mathsf{RecordLifecycle},\ \Pi,\ \text{deps},\ \delta_{\text{def}},\ A: \mathsf{Account},\ v_0: \mathsf{Tri})$$

- **Formalized `SubjectKey`:** $\mathsf{SubjectKey} ::= \mathsf{PathPrefix}(\text{CanonicalRelPath}) \mid \mathsf{SymbolSlug}(\text{CanonicalSlug})$ (lowered to `SubjectTag(u64)` with prefix containment `subject_covers`), non-empty on every `Judgment` and `Run`, and auto-derived from touched relative paths when `--subject` is omitted.
- **Four Discrete Non-Promotable Modalities ($\mu \in \mathsf{Modality}$):**
  $$\mathsf{Modality} ::= \mathsf{Reported} \mid \mathsf{Witnessed} \mid \mathsf{Mechanical} \mid \mathsf{HumanAttested}$$
  - `Reported`: Untrusted agent or unsigned human assertion (including all `$TALLY_OUTBOX` promotions).
  - `Witnessed`: **Session-local, host-observed input conditioning** (proving on the local host that the authoring session read the cited bytes post-`ContextCut`; never treated as a cross-clone cryptographic proof by `tally verify`).
  - `Mechanical`: Hermetically executed verifier receipt (`hermetic: true` + conserved host `Account` + non-vacuous controls), authenticated in `verify` either by live `--exec` or a `TrustedVerifier` Ed25519 signature.
  - `HumanAttested`: Cryptographically signed by an `Operator` Ed25519 key in `TrustRoot` (`--by` metadata alone never authenticates `HumanAttested`!).
- **Join-Semilattice `RecordLifecycle` Included in `v_eff`:**
  $$\mathsf{RecordLifecycle} ::= \mathsf{Draft} < \mathsf{Active} < \mathsf{Retired} < \mathsf{Superseded}(\mathsf{NonEmptySet}\langle\mathsf{JudgmentId}\rangle)$$
  `lifecycle_tri(Active) = Yes`, `lifecycle_tri(Draft) = Unknown`, and `lifecycle_tri(Retired | Superseded(_)) = No` (`non_active_lifecycle_never_yields_yes`) — citing a superseded or retired premise immediately withdraws `Yes` (`No` absorbs)!
- **Order-Independent Tarjan SCC Condensation + Topological Kleene-3 Fold (`cycle_fold_order_independent`):**
  Computes the condensation DAG $G_{\text{SCC}}$ via Tarjan's algorithm and folds bottom-up: non-cyclic singletons evaluate $v_{\text{eff}}(u) = \mathsf{lifecycle\_tri}(u) \wedge_K v_0(u) \wedge_K \mathsf{eval\_pins}(u) \wedge_K \bigwedge_{(u,w)\in E} v_{\text{eff}}(w)$, while every node $u$ in a cyclic SCC ($|\text{SCC}| \ge 2$ or self-loop) evaluates identically to $\mathsf{Unknown} \wedge_K \bigwedge_{x \in \text{SCC}} (\mathsf{lifecycle\_tri}(x) \wedge_K v_0(x) \wedge_K \mathsf{eval\_pins}(x)) \wedge_K \bigwedge_{x \in \text{SCC}, (x,w) \in E, w \notin \text{SCC}} v_{\text{eff}}(w)$ — **100% invariant to vertex/edge ordering**, never yielding `Yes` on cycles, and absorbing `No` exit edges uniformly across the entire SCC!
- **Formalized Settled Standing:**
  - `is_settled(J, W, m, R_trust) := (J.lifecycle == Active) && (v_eff(J, W, m) == Tri::Yes) && principal_authenticated(J, R_trust)`.
  - `is_verified_standing(J, W, m, R_trust) := is_settled(J, W, m, R_trust) && J.modality ∈ {Mechanical, HumanAttested}`.

### 3.3 Primitive 3 — Unified Boundary Admission ($\mathsf{Admit}$), Hermetic Gates & Domain-Agnostic Witness

One `Obligation` schema (`.tally/gates/<id>.toml`) governs `{Mutate, Seal, Egress}`:
$$O = (\text{id},\ \text{boundary},\ \text{scope},\ \text{exclude\_globs},\ \text{inputs},\ \text{accept} \subseteq \mathsf{Modality},\ \text{verifier},\ \text{controls},\ \text{allow\_uncontrolled},\ \text{mode} \in \{\mathsf{Enforce}, \mathsf{Audit}\},\ \text{soak})$$

- **Complete `def_digest` & Hermetic Gate Execution:** `def_digest` hashes `canonical(O) || tree_sha(W ↾ inputs) || env_digest(sorted (k,v) ∈ env_allow) || toolchain_digest(resolved_bins)`. Hermetic runs execute inside `bwrap` mounting **only `W ↾ (scope ∪ inputs)` RO** + RO toolchain runtime + ephemeral `tmpfs` (`--unshare-net`, zero `.git`/`.tally`/host-cred mounts), enforcing `H3` by OS isolation and preventing `build.rs` host escapes. Non-hermetic local `--unhermetic` runs stamp `hermetic: false` and are rejected by `tally verify`.
- **Host-Computed Conserved `Account` & Non-Vacuous Controls:** Agents never report `declared_out`; the trusted engine enumerates $U = \text{files}(W \upharpoonright \text{scope})$ and `policy_excluded` strictly from `policy(base).exclude_globs`, enforcing `judged + policy_excluded + remainder == total_in_scope`, `remainder == 0`, `judged > 0`, and **`controls.required >= 1`** (unless `allow_uncontrolled = true` in `policy(base)`, flagged explicitly in `verify` output).
- **Break-Glass Liveness Waiver:** If an obligation or negative control at `base` is broken, an `Operator`-signed `BreakGlassWaiver` binding `(repo_id, gate_id, base_def_digest, head_content_tree_sha, reason, remediation_ref)` unblocks the repair commit cleanly without persistently disabling the gate.
- **Domain-Agnostic Witness Calculus (Zero Harness Nouns in Ring 0):**
  Session traces record `DirectRead { pin_digest, observed_at_cut }`, `DelegatedRead { child_session_tag, pin_digest, merged_at_cut }`, and `ContextCut(k)`. `is_live_direct_witnessed` strictly requires `DirectRead` with `observed_at_cut >= current_cut`; `DelegatedRead` is an explicit separate predicate (`accept_delegated`, default `false`) so child summaries or pre-cut compactions never masquerade as direct parent reads.
- **Narrowed Local `UnconditionedMutate` Hygiene:** Post-gate code edits already invalidate `TreePin` `pin_sha` automatically at `seal`/`verify`; `UnconditionedMutate` applies strictly to local cooperative `Boundary::Mutate` hook hygiene when a shell command modifies `Mutate`-scoped files without pre-tool conditioning.
- **Stratified Deadlock Freedom & 4-State Soak Sensors:** `Stratum::RemediationAndRead` verbs are always admitted (`stratified_no_deadlock`); XDG `O_APPEND` logs `Unmatched | MatchedAllow | MatchedDeny{enforced} | EvalError`, requiring `matched >= min_matched > 0 ∧ distinct_days >= min_days ∧ eval_errors == 0` for `Audit -> Enforce` promotion.

### 3.4 Primitive 4 — Two-Plane Git Ledger & Total Run Join-Semilattice ($\mathcal{R}$)

- **Truthful Two-Plane Git Partition:**
  - **Plane A (Conflict-Free Set-Union Join-Semilattice $\mathcal{S}_{\sqcup}$):** Portable `.tally/blobs/sha256/<ab>/<sha256>.blob` CAS (`BlobPin` snapshots bounded by `max_blob_bytes` + `-U0` seal hunk manifests), `<= 16 KiB` refined `.tally/runs/<YYYY-MM>/<run_id>/<seq>-<kind>-<hash8>.json` events, immutable `.tally/records/<kind>/<slug>.md` creations (where supersession writes `supersedes = [...]` in the *new* record's file without mutating the old file!), append-only `.tally/events/<hash8>.json` (`Retire`, `Repin`, `AckStale`, `DemoteToAdvisory`, `ConfirmedNotModified` renewals), and `refs/tally/seals`. Concurrent clones merge Plane A by pure file-set union with **zero Git conflicts**.
  - **Plane B (Mutable Policy / Config via Standard Git 3-Way Merge):** `.tally/{config,schema,trust}.toml`, `.tally/gates/*.toml`, and `Draft` prose edits.
- **Total `RunStatus` Join-Semilattice (`semilattice_join_laws`):**
  $$\mathsf{Open} < \mathsf{Active} < \mathsf{Closed} < \mathsf{Abandoned}(\mathsf{BTreeSet}\langle\mathsf{ReasonTag}\rangle) < \mathsf{Sealed}(\mathsf{NonEmptySet}\langle\mathsf{SealTag}\rangle)$$
  Associative, commutative, and idempotent without timestamp tie-breaking: `Sealed` absorbs all unsealed states once committed, unsealed runs admit `Abandon` unconditionally (`abandon_unconditional_and_run_never_keyless`), and idle `Open | Active` runs project as `Dormant`.
- **Zero Self-Hash `Seal` Provenance:** `tally seal` writes `-U0` hunks to `.tally/blobs/sha256/<ab>/<hunks_sha>.blob`, writes `<= 16 KiB` `RunEvent::Seal` keyed by `(parent_oid, content_tree_sha, hunks_blob_sha256)` (never the resulting commit's own SHA!), embeds rebase-native commit trailers (`Tally-Run`, `Tally-Hunks-Sha256`, `Tally-Cite`, `Tally-Stands-For`), and appends a post-commit signed `SealAttestation` to `refs/tally/seals`.

### 3.5 Primitive 5 — Tree-Addressed Overlay ($I(\text{HEAD:.tally}) \oplus \Delta_{\text{dirty}}$), Liveness Projector ($\pi_W$) & Provenance

- **Zero-Pointer Tree-Addressed Overlay:** Readers resolve `HEAD:.tally` tree OID (`< 0.2 ms`) and open `.git/tally/indexes/index-<tally_tree_sha>.sqlite` directly with `SQLITE_OPEN_READONLY | SQLITE_OPEN_NOFOLLOW` + in-memory $\Delta_{\text{dirty}}$ (`< 15 ms`, zero `CURRENT` pointer, zero thrashing across 16 concurrent worktrees!).
- **Liveness-Preserving Budget Projector ($\pi_W$):** Packs live-evaluated items into `budget_bytes` (`used_bytes <= budget_bytes`, `complete == (omitted_required == 0)`) across 4 `Required` tiers (1: goal/subjects, 2: owed `Enforce` obligations & local `Mutate` hygiene, 3: *unacknowledged* stale premises in scope, 4: *active unarchived* `Negative` refutations in scope) ahead of Tier 5 `Optional` context. Explicit `Repin`, `AckStale`, `DemoteToAdvisory`, `Supersede`, and `Retire` transitions move resolved items out of `Required` tiers (`packet_liveness_under_resolution`).
- **Typed `$TALLY_OUTBOX` Sandbox & Rebase-Surviving `tally why`:** `tally box` keeps `.git` and `.tally/` RO while exposing `$TALLY_OUTBOX` promoted strictly as `(AgentUntrusted, Modality::Reported)` (`outbox_promotion_never_escalates_modality`); `tally why path:line` resolves `Current | MovedByContent | MovedByHop | Unrecorded` via commit trailers, `refs/tally/seals`, and `.tally/blobs/` hunk hashes.

---

## 4. Meta-Axioms (`M1–M3`), Domain Axioms (`W1–W8`) & Scale Curation Mechanics

### 4.1 Meta-Axioms
- **M1 (Domain-Outcome Completeness, 14-Command Irredundancy & Behavioral E2E Binding at $k \le 3$):** All `33/33` domain-outcome workflows (`T01–T33`, defined without CLI-flag circularity) factor in $k \le 3$ typed stages without `jq` envelope unpacking, pass 14-command deletion irredundancy in `tests/basis.rs`, and pass 1-to-1 executable behavioral verification in `tests/e2e_basis.rs`.
- **M2 (Full CRUD, Portable CAS vs XDG Hygiene & C1–C5 Closure):** Construct/Observe/Resolve-Supersede-Abandon/GC across every artifact; cited `BlobPin`/hunk blobs in `.tally/blobs/` CAS vs ephemeral logs/telemetry/traces in XDG; surfaces obey **C1–C5** (including timeless zero-`Clock` read purity on `verify`).
- **M3 (Non-Overlapping Formal Faithfulness):** Each failure class is owned by exactly one calibrated machine-checked verifier ([RFC 5](2026-12-31-verification-boundaries-and-formal-models.md)).

### 4.2 Domain Axioms & Headline Theorems
- **W1 (4-Way `SlicePin`, Dual-Mode $\Pi$ Homomorphism & Order-Independent Transitive Anti-Rot):** Unrelated within-file edits keep `SlicePin` `Intact` (`Yes`); unique moves map to `Moved` (`Yes`); altered/ambiguous slices on existing files map to `Stale` (`Unknown`, never `No`); deleted targets and `Superseded`/`Retired` lifecycles map to `No`; `TimelessVerify` is clock-independent; Tarjan SCC fold is permutation-invariant (`cycle_fold_order_independent`).
- **W2 (Explicit Principals, Discrete Non-Promotable Modalities & Post-Cut Witness):** `$TALLY_OUTBOX` entries promote solely to `(AgentUntrusted, Reported)`; `HumanAttested` requires a verified `Operator` Ed25519 signature; `DirectRead` requires `observed_at_cut >= current_cut` and never conflates `DelegatedRead` child summaries; `Witnessed` is honestly scoped to session-local conditioning.
- **W3 (Conserved Host `Account`, Non-Vacuous Controls & Non-Vacuous Soak):** `Account` is host-computed (`judged + policy_excluded + remainder == total_in_scope` using only `policy(base).exclude_globs`); `Mechanical` `Yes` requires `controls.required >= 1` (unless `allow_uncontrolled = true`); `Audit -> Enforce` requires `matched >= min_matched > 0 ∧ days >= min_days ∧ eval_errors == 0`.
- **W4 (Two-Plane Ledger, Total Join-Semilattices & Zero-Pointer Tree-SHA Overlay):** Plane A merges conflict-freely by set union; `RunStatus` and `RecordLifecycle` form associative, commutative, idempotent join-semilattices; runs require `SubjectKey`s and admit `Abandon` unconditionally; `index-<head_tally_tree_sha>.sqlite` serves `< 15 ms` RO queries across 16 worktrees without a `CURRENT` pointer.
- **W5 (Headline Zero-Trust `verify_soundness`, Hermetic `H3` Sandbox & Break-Glass Liveness):**
  > **Theorem (`verify_soundness`):** `verify(base, head)` returns `Allow` **only if**, for every `Enforce` obligation $g \in \mathsf{policy}(\text{base})$ owed by `diff(base, head)`, $g.\text{accept} \neq \emptyset$ and either (i) a hermetic execution of $g$ on `tree(head)` (mounting only `scope ∪ inputs` RO + pinned `env_digest`/`toolchain_digest`) satisfied conserved `Account` (`remainder == 0, judged > 0`) and every negative control exited non-zero (`controls >= 1 ∨ allow_uncontrolled`), authenticated via live `--exec` or a `TrustedVerifier(base)` Ed25519 signature, (ii) an `Operator(base)`-signed `HumanAttested` record exists when `"human_attested" ∈ g.accept`, or (iii) an `Operator(base)`-signed single-tree `BreakGlassWaiver` exists for `(g.def_digest_at_base, head_content_tree_sha)`.
- **W6 (Budget-Monotone Projection $\pi_W$ & Resolution Liveness):** `used_bytes <= budget_bytes`, `Required` tiers strictly dominate `Optional`, and `Repin`/`AckStale`/`DemoteToAdvisory`/`Supersede`/`Retire` restore `complete == true` (`packet_liveness_under_resolution`).
- **W7 (Constant-Complement Candidate Baseline & Paradox-Free Provenance):** `tally box` preserves $W_0$ bit-identically; commit trailers + `.tally/blobs/` hunk manifests + `refs/tally/seals` resolve `Current | MovedByContent | MovedByHop | Unrecorded` in `tally why` with zero self-hashing filenames.
- **W8 (Zero Domain/Harness Nouns & Zero Ambient Network):** Zero domain or harness nouns in Ring 0–2 or `T01–T33`; zero `"net"` authority across the entire workspace.

### 4.3 Epistemic Curation & Scale Mechanics (1,000–10,000+ Records / Multi-Repo Workspaces)
- **Zero False-Positive Staleness Storms:** Because `Intact` checks `h_slice` at `[b_lo, b_hi)` and `Moved` resolves unique relocations to `Tri::Yes`, unrelated edits and line shifts across an 80+-repo / multi-thousand-record workspace never cascade into spurious `Stale` alerts, and `cargo fmt` produces `Stale` (`Unknown`), never false `Refuted` (`No`).
- **Deterministic Contradiction & Divergent-Supersession Visibility:** Concurrent `Affirmative` vs `Negative` `Active` judgments on overlapping `SubjectKey`s, or `|superseded_by| > 1` after a dual-clone merge, are surfaced explicitly by `tally stale --contradictions` and `tally doctor` and co-projected in `tally packet` rather than hidden by LWW tie-breaking.
- **High-Leverage Human Throughput:** Cryptographic `Operator` signatures are reserved for root architectural attestations, `.tally/trust.toml` / gate changes, and rare `BreakGlassWaiver`s; daily validation runs autonomously via hermetic `Mechanical` gates and `$TALLY_OUTBOX` `Reported` capture.

---

## 5. Mandatory Adversary & Degenerate-Tool Stress Tests

| # | Adversary / Degenerate Implementation | Real-World Failure Mode | Exact Axiom / Theorem Defeating It |
| :--- | :--- | :--- | :--- |
| 1 | PR branch edits `.tally/runs/*.json` to inject a fake passing receipt or deletes `.tally/gates/*.toml` | CI blindly passes unverified or policy-weakened agent code | **W5 (`verify_soundness`, `pr_adversary_cannot_forge_verify`)** |
| 2 | Boxed agent attempts to write `Mechanical`/`HumanAttested` records via `$TALLY_OUTBOX` or agent `build.rs` tries to escape during `gate run` | Privilege escalation or host credential theft | **W2 (`outbox_promotion_never_escalates_modality`), H2/H3 (hermetic `scope ∪ inputs` `bwrap`)** |
| 3 | Editing line 400 invalidates a `SlicePin` at lines 10–20, or `cargo fmt` marks notes `Refuted` (`No`), or 3-color DFS depends on start vertex | Alert fatigue & order-dependent verdicts across 2,500+ records | **W1 (`slice_pin_unrelated_edit_stays_intact`, `modified -> Unknown`, `cycle_fold_order_independent`)** |
| 4 | Self-hashing `0004-seal-<commit12>.json`, storing `BlobPin` only in local XDG state, or sharing one `CURRENT` index pointer across 16 worktrees | Impossible Git hash cycle, broken clones, & multi-worktree index thrashing | **W4/W7 (commit trailers + `.tally/blobs/` CAS + `refs/tally/seals` + `index-<tally_tree_sha>.sqlite`)** |
| 5 | Parent session claims `DirectRead` witness from a `ContextCut(k)` summary or child `DelegatedRead` summary | Lossy summary laundered as direct byte inspection | **W2 (`live_direct_witness_requires_post_cut_read_and_distinct_delegation`)** |
| 6 | Gate omits `[[controls]]`, agent self-reports `declared_out = 47`, or broken gate at `base` wedges repair PR | Vacuous pass, partial-scan lie, or permanent CI deadlock | **W3 (`account_conservation_and_non_vacuous_controls`), W5 (`BreakGlassWaiver`)** |
| 7 | Historical `verify(base, head)` fails a week later due to `TTL`, or old negative/stale notes permanently wedge `--budget 8192` | Non-reproducible Git verification & permanent `INCOMPLETE` packets | **W1 (`timeless_verify_clock_independent`), W6 (`packet_liveness_under_resolution`)** |

---

## 6. Ownership Ladder (`Own / Present / Bridge / Borrow / Permanent Exclusions`)

| Rung | Capability | Owner | Rationale |
| :--- | :--- | :--- | :--- |
| **4. OWN** *(~19.5k prod SLOC)* | 5-calculus Ring-0 kernel (25 Lean theorems); two-plane `.tally/` ledger + `.tally/blobs/` CAS + offline Ed25519 trust roots; 4-way `SlicePin` & Tarjan SCC transitive staleness; tree-SHA RO SQLite overlay; hermetic `scope ∪ inputs` `Obligation` runner + non-vacuous controls + 4-state soak; post-cut `witness`; liveness-preserving $\pi_W$ `packet`; OS `box` (`$TALLY_OUTBOX`), `seal` (`refs/tally/seals`), timeless zero-trust `verify`, `why`, `gc`. | **`tally`** (5-ring Rust workspace, zero `"net"`) | Occupies the single empty physical slot on the workstation: zero-trust, anti-rot epistemic continuity + hermetic boundary admission across *any* coding agent. |
| **3. PRESENT** | Interactive JSONL/diff viewing, fuzzy selection, zero-retype `@path:line:col` editor jumps. | **Collet `seam`**, **`stride pick`**, **`strop`** | Emit `Stream<Rec<s>>` (`--jsonl`) and `collet.loc.v1` (`--locs`). Zero TUI code in `tally`. |
| **2. BRIDGE** *(< 1,000 SLOC)* | Cooperative `< 15 ms` session packet injection, pre-effect `Mutate`/`Egress` check + `O_APPEND` telemetry, post-effect `DirectRead` / local `UnconditionedMutate` sensor, child `DelegatedRead` merge, compaction `ContextCut`, `git pre-commit`/`pre-push`, `tally doctor`. | **`tally hook`** (`claude`, `pi`, `agy`, `harness`, `git`) | Translates harness events into domain-agnostic Ring-2 calls while keeping security roots in `box` + `seal`/`verify`. |
| **1. BORROW** | Interactive LLM chat loops/OAuth/SSE; ad-hoc SQL & `WITH RECURSIVE` link-graph queries; MIR/HIR & Lean proof checking; PTY output recall; search/HTTP/watch. | **`agy`/`claude`/`pi`/standalone harness**, **`duckdb`**, **`tauten`**, **Collet `reel`**, **`rg`/`fd`/`sd`/`xh`/`watchexec`** | Never duplicate frontier chat UIs, HTTP clients, or SQL engines when `duckdb` queries `tally find --jsonl` directly. |
| **0. PERMANENT EXCLUSIONS** | `tally fact`/`draft`/`flow`, `.tally/sources.toml` crawlers, `DenyCommandPattern`/`wait-loop`/`chat-shape`/`brief-check`, hardcoded domain or Ring-0 harness nouns, chat TUIs, LLM APIs, CMDB/`.vocab` DSLs. | **Excluded forever** | Enforced by Iron Laws 1–3, `tauten.v2.toml` (zero `"net"`), `check_architecture.py`, and `tests/basis.rs`. |

---

## 7. The 14 Orthogonal Commands & De-Circularized `T01–T33` Completeness Basis

### 7.1 The 14 Command Groups
1. `tally init` — Bootstrap `.tally/{config,schema,trust}.toml` and `.tally/gates/`.
2. `tally record` — Construct immutable open-schema `Judgment`s (`--kind`, `--negative`, `--couple`, `--link`, `--supersedes`, `--attest` with `Operator` key) or append conflict-free lifecycle/curation events (`--retire`, `--repin`, `--ack`, `--demote-advisory`); stages to `$TALLY_OUTBOX` as `Reported` when inside `tally box`.
3. `tally find` — Lock-free `< 15 ms` listing, filtering, and FTS5 BM25 + trigram search over `I(HEAD:.tally) ⊕ Δ_dirty` (`--jsonl`, `--locs`).
4. `tally ingest` — Offline content-addressed `BlobPin` capture into portable `.tally/blobs/sha256/` CAS (`reel` / stdin pipes, `--max-bytes`, `--ttl`) and append-only $O(1)$ SHA-verified `--confirm-unchanged` renewal.
5. `tally stale` — 4-way `SlicePin` + `ProductPin` + `RecordLifecycle` + order-independent Tarjan SCC transitive drift & `--contradictions` evaluation across offline `GIT_NO_LAZY_FETCH=1` ODBs (`--jsonl`, `--locs`).
6. `tally impact` — Pre-mutation/boundary impact lookup (`--boundary mutate|seal|egress`) returning covering `Active`/`Negative` judgments and matching `Obligation`s.
7. `tally run` — Subject-keyed total-semilattice run lifecycle (`open`, `attach`, `checkpoint`, `close`, `abandon`, `list`, `show`) with `<= 16 KiB` events and unconditional `abandon`.
8. `tally witness` — Domain-agnostic session trace conditioning (`record`, `merge-child`, `verify`, `cut`, `status`) enforcing post-cut `DirectRead` vs `DelegatedRead`.
9. `tally gate` — Hermetic `scope ∪ inputs` `Obligation` runner (`status`, `run`, `attest`, `waive` incl. signed `--break-glass`, `telemetry`, `promote`) with conserved host `Account`, non-vacuous controls, XDG log spool, and `TrustedVerifier`/`Operator` Ed25519 signing.
10. `tally packet` — Liveness-preserving budget-monotone handover projector $\pi_W$ (`--budget`, `--subject`, `--run`, `--stdin-jsonl`).
11. `tally box` — Membrane 1 OS `bwrap` + seccomp sandbox (RO `.git`/`.tally`, unmounted keys/credentials, reversible $W_{\text{cand}}$, writable `$TALLY_OUTBOX` promoted strictly as `Reported`).
12. `tally seal` / `tally verify` — Membrane 2 host commit promotion (commit trailers + `.tally/blobs/` hunk CAS + `refs/tally/seals`) and timeless zero-trust `<base>..<head>` verification (`--exec` hermetic re-execution or Ed25519 signature verification against `TrustRoot(base)`, zero `Clock` port).
13. `tally why` — Rebase-surviving `path:line` provenance (`Current | MovedByContent | MovedByHop | Unrecorded`).
14. `tally hook` / `tally gc` / `tally doctor` — `< 1,000` SLOC cooperative harness/Git translators, multi-worktree tree-SHA index + XDG GC, and read-only health/contradiction diagnostics.

### 7.2 De-Circularized Domain-Outcome Basis Catalogue (`T01–T33`, Zero CLI-Flag Circularity, Paired 1-to-1 With `tests/e2e_basis.rs`)

Every task in `docs/basis/tasks.toml` is defined strictly by its **external engineering problem & typed domain carriers** (`start_carrier -> goal_carrier`, $k \le 3$ under **C1–C5**), never by naming `tally` flags in the problem definition, and every task is paired 1-to-1 with a real-binary behavioral integration test (`// basis: T01..T33` in `tests/e2e_basis.rs`):

| ID | Domain Engineering Outcome (Tool-Independent Specification) | Domain Carrier Morphism (`start -> goal`) | Witness Realization ($k \le 3$) | Target |
| :--- | :--- | :--- | :--- | :---: |
| **T01** | Bootstrap an open-vocabulary epistemic workspace with trust roots and verify sandbox, ODB, and index readiness | `UninitializedRepo -> VerifiedWorkspace` | `tally init`, `tally doctor` ($k=2$) | **M3/M5** |
| **T02** | Project a byte-bounded ($\le B$) cold-start context summary auto-matched to modified paths or module subjects | `SubjectQuery -> BoundedPacket` | `tally packet --budget 8192` ($k=1$) | **M4** |
| **T03** | Recover accurate owed obligations and drift warnings after context-window truncation without promoting lossy summaries to durable truth | `CompactedSession -> BoundedPacket` | `tally witness cut`, `tally packet` ($k=2$) | **M4** |
| **T04** | Hand off an active subject-scoped work stream across two distinct agent sessions/harnesses without file conflicts | `WorktreeState -> AttachedRunPacket` | `tally run attach`, `tally packet` ($k=2$) | **M3/M4** |
| **T05** | Author an active user-typed claim bound to an exact source byte slice and typed premise edges | `ClaimDraft -> Rec<Judgment>` | `tally record` ($k=1$) | **M3** |
| **T06** | Persist a refuted dead-end approach bound to a module subject and source slice so future sessions do not retry it | `RefutationDraft -> Rec<Judgment>` | `tally record --negative` ($k=1$) | **M3** |
| **T07** | Capture ephemeral terminal failure output into a portable content-addressed blob and bind a claim without re-executing the failing command | `PtyFailureStream -> Rec<Judgment>` | `reel out -1 \| tally ingest \| tally record --stdin-pin` ($k=3$) | **M3** |
| **T08** | Couple a local implementation slice with an external specification snapshot or sibling-repository contract slice | `(RepoSlice, ExternalBytes) -> Rec<Judgment>` | `tally ingest`, `tally record --couple` ($k=2$) | **M3** |
| **T09** | Extend live freshness of an unchanged external snapshot in $O(1)$ by cryptographic digest match without editing citing claims | `DigestMatchObservation -> Rec<SnapshotRenewal>` | `tally ingest --confirm-unchanged` ($k=1$) | **M3** |
| **T10** | Supersede, retire, repin, or acknowledge an outdated claim so packet budgets recover liveness while preserving lineage | `CurationAction -> Rec<LedgerState>` | `tally record --supersedes` / `--ack` ($k=1$) | **M3/M4** |
| **T11** | Compute order-independent transitive premise staleness (preserving intact slices under unrelated edits and distinguishing stale `Unknown` from deleted/superseded `No`) across offline partial clones | `RepoWorld -> Stream<Rec<Drift>>` | `tally stale --jsonl` ($k=1$) | **M3** |
| **T12** | Inspect drifted source bindings interactively and open the exact file, line, and column in `$EDITOR` with zero path retyping | `RepoWorld -> EditorCursorSession` | `tally stale --locs \| seam --locate=nul \| __collet_edit_loc` ($k=2$) | **M3** |
| **T13** | Determine all covering active claims, negative refutations, coupled snapshots, and boundary obligations before mutating or pushing a scope | `TargetScope -> Stream<Rec<Impact>>` | `tally impact --jsonl` ($k=1$) | **M3/M4** |
| **T14** | Execute sub-15ms ranked lexical and substring search over committed + dirty claims across 16 concurrent worktrees with zero lock contention | `LexicalQuery -> Stream<Rec<Judgment>>` | `tally find <q> --jsonl` ($k=1$) | **M3** |
| **T15** | Interactively fuzzy-select an active work stream and project its bounded context packet without intermediate JSON-reshaping glue | `RepoWorld -> BoundedPacket` | `tally run list --active --jsonl \| stride pick --jsonl \| tally packet --stdin-jsonl` ($k=3$) | **M3/M4** |
| **T16** | Run arbitrary relational aggregations and recursive graph queries over user-defined claim kinds and link edges using standard SQL | `RepoWorld -> Stream<Rec<SqlRow>>` | `tally find --jsonl \| duckdb` ($k=2$) | **M3** |
| **T17** | Unconditionally abort and record a failed work stream regardless of failing boundary gates or local hygiene warnings | `WedgedWorkStream -> Rec<RunState>` | `tally run abandon --reason` ($k=1$) | **M3** |
| **T18** | Verify whether a cited source slice was directly read in the current post-compaction window versus only summarized by a delegated child session | `(SessionTrace, CitedPin) -> Rec<WitnessVerdict>` | `tally witness verify --jsonl` ($k=1$) | **M4** |
| **T19** | Detect an out-of-band shell write to a mutation-guarded scope in cooperative session mode and require remediation before local commit promotion | `PostCommandTreeState -> HygieneState` | `tally hook eval` ($k=1$) | **M4/M5** |
| **T20** | Execute a boundary verifier in a hermetic `scope ∪ inputs` sandbox, spilling large logs outside Git while recording a compact conserved-universe receipt | `ObligationId -> Rec<GateStanding>` | `tally gate run --jsonl` ($k=1$) | **M4** |
| **T21** | Prove verifier sensitivity against planted negative-control mutations, rejecting uncontrolled or vacuous always-zero verifiers | `ObligationId -> Rec<GateStanding>` | `tally gate run --verify-controls` ($k=1$) | **M4** |
| **T22** | Reuse a cryptographically/hermetically valid verification receipt across merged branches when scoped inputs, env values, and toolchain digests match | `MergedRepoTree -> Stream<Rec<GateStanding>>` | `tally gate status --jsonl` ($k=1$) | **M4** |
| **T23** | Enforce non-promotable authority channels and unconditional scope prohibitions ($\bot$) against unverified or unhermetic evidence | `CandidateTransition -> AdmissionVerdict` | `tally gate status` / `tally verify` ($k=1$) | **M4** |
| **T24** | Authenticate an operator sign-off or single-tree break-glass waiver for a broken base gate using an offline operator key | `SignedOperatorIntent -> Rec<GateStanding>` | `tally gate attest` / `waive --break-glass` ($k=1$) | **M4** |
| **T25** | Aggregate non-Git 4-state boundary sensor telemetry and refuse `Audit -> Enforce` promotion until non-vacuous match and error-free soak thresholds hold | `ObligationId -> PromotedPolicy` | `tally gate telemetry`, `tally gate promote` ($k=2$) | **M4/M5** |
| **T26** | Contain an arbitrary untrusted coding agent inside an OS sandbox with read-only Git/ledger mounts, unmounted host keys, and a `Reported`-only staging outbox | `UntrustedAgentCmd -> ContainedCandidate` | `tally box -- <cmd>` ($k=1$) | **M5** |
| **T27** | Review an isolated candidate worktree diff and discard it cleanly to restore the pre-existing working tree bit-identically | `ContainedCandidate -> RestoredBaseline` | `git diff \| seam`, `tally run abandon --drop-worktree` ($k=2$) | **M5** |
| **T28** | Atomically promote a verified candidate tree on the host with parent-tip CAS, portable hunk provenance, commit trailers, and a post-commit seal note | `ContainedCandidate -> SealedCommit` | `tally seal` ($k=1$) | **M5** |
| **T29** | Enforce outbound push/release obligations and coupled-contract integrity against the upstream base policy before egress | `PushCommitRange -> EgressVerdict` | `tally verify --boundary egress` ($k=1$) | **M5** |
| **T30** | Perform timeless, zero-trust clean-clone verification of `<base>..<head>` against `<base>` policy & trust roots via hermetic re-execution or verified Ed25519 signatures | `CommitRange -> Stream<Rec<VerifyVerdict>>` | `tally verify <base>..<head> --exec --jsonl` ($k=1$) | **M5** |
| **T31** | Recover the justifying claims, receipts, and run provenance for `path:line` across edits, rebases, amends, and cherry-picks | `SourceLineRef -> Stream<Rec<Provenance>>` | `tally why <path>:<line> --jsonl` ($k=1$) | **M5** |
| **T32** | Merge concurrent multi-clone claims, supersessions, snapshot renewals, and run receipts via Git with zero Plane-A conflicts and order-independent standing | `(CloneA, CloneB) -> MergedLedger` | `git merge`, `tally verify` ($k=2$) | **M3/M5** |
| **T33** | Reclaim unreachable worktree-unreferenced SQLite index snapshots, dead scratch sandboxes, expired XDG logs/telemetry, and unreferenced abandoned runs | `WorkspaceCaches -> Stream<Rec<GcAction>>` | `tally gc --jsonl` ($k=1$) | **M5** |

---

## 8. Decommissioning & Soundness Repair Map (Zero Stale Leftovers)

Every pre-audit structural flaw and draft remnant is permanently decommissioned across all RFCs, living model docs, Wiki pages, and issues `#1`–`#22`:

| Decommissioned Concept | Sound Replacement in $\mathcal{M}_{\text{tally}}$ |
| :--- | :--- |
| Unsigned JSON receipts trusted by read-only `verify` & `--by` flag authentication | Explicit `Principal`s + `.tally/trust.toml` Ed25519 `TrustRoot(base)` + zero-trust `verify(base, head)` (`--exec` hermetic or `TrustedVerifier`/`Operator` Ed25519 signatures) |
| Read-only `.tally/` write deadlock inside `tally box` | `$TALLY_OUTBOX` staged write channel inside `tally box`, promoted by host strictly as `(AgentUntrusted, Modality::Reported)` |
| Whole-blob `SlicePin` invalidation & `Modified -> Tri::No` (*Refuted*) | 4-way `SlicePin` (`Intact -> Yes` on unrelated within-file edits, unique `Moved -> Yes`, `Modified/Ambiguous -> Unknown` *Stale*, `Gone -> No` *Refuted*) |
| Unpinned env values/toolchains, host `gate run` `build.rs` escape, self-reported `declared_out`, optional `[[controls]]` | `def_digest` with `env_digest(k,v)` + `toolchain_digest`, hermetic `bwrap` mounting **only `scope ∪ inputs` RO**, host-computed conserved `Account`, mandatory `controls >= 1` |
| Ring-0 `SubagentStop`/`PostToolUse` names & pre-cut/child summary witness conflation | Domain-agnostic `DirectRead(d, at_cut >= current_cut)`, distinct `DelegatedRead`, `ContextCut(k)`, honest session-local scoping of `Witnessed` |
| Self-hashing `0004-seal-<commit12>.json`, XDG-only `BlobPin`, LWW `RunStatus`, 3-color DFS, single `CURRENT` pointer, clock-dependent `verify`, wedged packet budgets | Commit trailers + `.tally/blobs/` CAS + `refs/tally/seals`, two-plane semilattice, total `RunStatus`/`RecordLifecycle` joins, Tarjan SCC fold, `index-<tally_tree_sha>.sqlite`, timeless `verify` + `BreakGlassWaiver`, `Repin`/`Ack`/`Retire` packet liveness |
