# The Model ($\mathcal{M}_{\text{tally}}$)

> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — binding open-schema judgments, negative refutations, and mechanical verification receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing fail-closed boundary admission across mutation, commit sealing, and egress.**

## 1. The Split-Tally Principle

A medieval split tally stick was notched and split lengthwise into **stock** and **foil**: neither party could alter its half without failing to match the other. In `tally`, every durable epistemic judgment and verification receipt is notched to **content-addressed witness pins** ($\Pi$) in the verifiable world $\mathcal{W}$. Whenever witnessed bytes, coupled external snapshots, TTL windows, or cited upstream premises drift, `tally` withdraws settled standing automatically.

---

## 2. Five Physical Substrates, Adversaries (`A1–A9`) & Host Assumptions (`H1–H5`)

### Five Physical Substrates
1. **Human Engineer ($\mathcal{H}$):** High judgment, low I/O bandwidth, zero retyping (**C2**), explicit outside-box `HumanAttested` identity (`--by <human> --reason "..."`).
2. **Stochastic Token Oracle & Commodity Agent Loop ($\mathcal{L}_{\text{LLM}} / \mathcal{A}$):** Stateless conditional token sampler $P(y \mid x_{\le W})$, finite context window $W$, $\varepsilon > 0$ hallucination rate, parent + `SubagentStop` child session traces (`agy`, `claude`, `pi`, standalone harness).
3. **Verifiable Ground-Truth World ($\mathcal{W}$):** Local and mounted offline repository Git ODBs (`GIT_NO_LAZY_FETCH=1`), live file tree $\mathcal{T}_{\text{fs}}$, reversible candidate worktrees $W_{\text{cand}}$, and deterministic mechanical verifiers $\mathcal{V}$.
4. **Durable Epistemic Memory ($\mathcal{K} + \mathcal{R}$) & Non-Git XDG State:**
   - Git-tracked conflict-free semilattice (`.tally/`): open `.tally/schema.toml`, universal `Judgment`s, unified `Obligation`s (`.tally/gates/`), `SnapshotMeta`, and `<= 16 KiB` refined `RunEvent`s.
   - Derived lock-free read-only SQLite overlay (`.git/tally/indexes/`): $I(\text{HEAD}) \oplus \Delta_{\text{dirty}}$.
   - Non-Git local state (`$XDG_STATE_HOME/tally/`): SHA-256 raw log/snapshot `spool/`, `O_APPEND` 4-state `telemetry/`, and ephemeral session witness `traces/`.
5. **Two-Membrane Capability Boundary ($\mathcal{G}$):**
   - *Membrane 1:* OS kernel containment (`tally box -- <cmd>` via Linux `bwrap` RO-`.git`/RO-`.tally` + seccomp-BPF).
   - *Membrane 2:* Deterministic host commit sealing & clean-clone verification (`tally seal` / `tally verify --policy-commit`).

### Named Adversaries (`A1–A9`)
- **A1:** Stochastic hallucination, partial-scan overclaiming ($\forall$ from truncated scans), & citing unwitnessed files.
- **A2:** Silent structural, temporal, coupled (`ProductPin`), & transitive citation-DAG epistemic rot.
- **A3:** Epistemic laundering (mutating or auto-promoting `Reported` prose or `Cut(k)` compaction summaries into settled truth).
- **A4:** Context window pollution & silent `head -n` truncation dropping owed obligations or `Negative` dead-ends.
- **A5:** Out-of-band shell writes (`python3 -c` bypassing pre-tool hooks), TOCTOU edits between gate pass and commit, & branches weakening `.tally/gates/` in the same PR.
- **A6:** Multi-agent SQLite write-lock stalls, filename collisions, & keyless orphaned runs.
- **A7:** Vacuous verifiers (`exit 0` on broken code) & vacuous soak rules (`10,000` `Unmatched` events with `0` errors promoted as "soaked").
- **A8:** Implicit network / lazy-fetch side effects in partial/promisor or multi-repo clones.
- **A9:** Git ODB bloat from raw test logs and dirty working trees from hook telemetry.

### Host Assumptions (`H1–H5`)
- **H1:** Collision-resistant Git ODB digests + atomic POSIX `fsync(2)` / `rename(2)` within a filesystem.
- **H2:** Linux `bwrap` namespaces + seccomp-BPF enforce RO bind mounts and isolation (fail-closed `TALLY_E0501` if absent).
- **H3:** Mechanical verifiers are deterministic over `(Tree ↾ scope, Tree ↾ inputs, argv, env_allow)` (or carry explicit `ttl_ms`).
- **H4:** Operator controls host credentials, outside-box `tally seal` / `HumanAttested` sign-off, and CI `--policy-commit`.
- **H5:** Local POSIX `O_APPEND` writes $\le 4096$ bytes to XDG telemetry are atomic across concurrent hooks, and `flock(2)` serializes host `tally seal`.

---

## 3. The Five Universal Primitives

### Primitive 1 — Closed Pin Algebra ($\Pi$) & 2D Homomorphism
$$\pi ::= \mathsf{SlicePin}(\text{repo}, \text{path}, \text{span}, h_{\text{blob}}, h_{\text{span}}) \mid \mathsf{TreePin}(\text{repo}, \text{globs}, h_{\text{tree}}) \mid \mathsf{RecordPin}(\text{id}, h_{\text{blob}}) \mid \mathsf{BlobPin}(\text{uri}, h_{\text{sha256}}, t_{\text{obs}}) \mid \mathsf{ProductPin}(\pi_1, \pi_2)$$
- Maps `Structural` (`Exact | Relocated(Loc') | Modified | Missing | PromisorMissing | Cycle`) $\times$ `Temporal` (`Timeless | WithinTtl | ConfirmedNotModified{sha_eq, within_ttl} | Expired | ClockSkew`) $\to \mathsf{FreshnessVerdict} \to \mathsf{Tri}$.
- Only `(Exact, Timeless | WithinTtl | ConfirmedNotModified{sha_eq: true, within_ttl: true})` yields `Tri::Yes`; `Modified`, `Missing`, or `sha_eq == false` yields `Tri::No`; `Relocated`, `PromisorMissing`, `Cycle`, `Expired`, or `ClockSkew` yields `Tri::Unknown`.
- Homomorphism: $\mathsf{eval}(\mathsf{ProductPin}(\pi_1, \pi_2)) = \mathsf{eval}(\pi_1) \wedge_K \mathsf{eval}(\pi_2)$.

### Primitive 2 — Universal Judgment DAG ($\mathcal{K}$)
One universal Ring-0 object (**zero hardcoded domain nouns**):
$$J = (\text{id},\ \text{kind\_tag}: \texttt{u32},\ \text{polarity} \in \{\mathsf{Affirmative}, \mathsf{Negative}\},\ \text{subjects}: \mathsf{NonEmptySet}\langle\mathsf{SubjectKey}\rangle,\ \mu: \mathsf{Modality},\ \text{lifecycle}: \mathsf{Lifecycle},\ \Pi,\ \text{deps},\ \delta_{\text{def}},\ A: \mathsf{Account},\ v_0: \mathsf{Tri})$$
- **4 discrete non-promotable modalities:** $\mathsf{Reported} \mid \mathsf{Witnessed} \mid \mathsf{Mechanical} \mid \mathsf{HumanAttested}$ (`modality_immutable`).
- **Universal lifecycle:** $\mathsf{Draft} \mid \mathsf{Active} \mid \mathsf{Superseded}(\mathsf{Id}) \mid \mathsf{Retired}$.
- **Open user vocabulary:** `.tally/schema.toml` defines `[[kinds]]` and `[[link_types]]`; citation cycles map deterministically to `Cycle -> Tri::Unknown`.

### Primitive 3 — Unified Boundary Admission ($\mathsf{Admit}$) & 4-State Sensors
One `Obligation` schema `(id, boundary ∈ {Mutate, Seal, Egress}, scope, accept ⊆ Modality, verifier, mode ∈ {Enforce, Audit}, soak)`:
- `accept = ∅` = unconditional prohibition ($\bot$).
- Trace-backed `cited_was_witnessed_in_trace` (including monotone `SubagentStop` child trace merge).
- Live-window `Cut(k)` compaction barrier (`cut_never_turns_durable`).
- `PostToolUse` `UnconditionedWrite` dirty-tree tainting blocking `Seal` until post-write verification succeeds.
- `Stratum::RemediationAndRead` exemption (`stratified_no_deadlock`).
- Non-Git XDG `O_APPEND` 4-state telemetry (`Unmatched | MatchedAllow | MatchedDeny{enforced} | EvalError`) with non-vacuous `Audit -> Enforce` promotion (`matched >= min ∧ days >= min ∧ eval_errors == 0`).

### Primitive 4 — Subject-Keyed Run Semilattice ($\mathcal{R}$) & Two-Level Reuse
- Conflict-free `RunEvent` files bounded by `#[tauten::refined(byte_len <= 16384, serde)]` (raw logs spill by SHA-256 to `$XDG_STATE_HOME/tally/spool/`).
- Mandatory `subjects: NonEmptySet<SubjectKey>` (`run_never_keyless`) + conflict-free `AttachSession(session_id)`.
- Lifecycle semilattice `Open < Active < {Sealed, Closed, Abandoned(reason)}` (`Dormant` idle projection), where `Abandoned` is unconditionally admitted (`abandon_unconditional`).
- Automatic two-level reuse: `SubjectKey` context/run matching + `(gate_id, def_digest, pin_sha)` cross-worktree/post-merge receipt reuse.

### Primitive 5 — Lock-Free Overlay ($I(\text{HEAD}) \oplus \Delta_{\text{dirty}}$), Projector ($\pi_W$) & Provenance
- `SQLITE_OPEN_READONLY` snapshot + in-memory dirty delta (`< 15 ms`, zero reader locks).
- Budget-monotone projector $\pi_W$ (`used_bytes <= budget_bytes`, `complete == (omitted_required == 0)`, strict dominance of required tiers over optional background).
- OS `tally box`, atomic `tally seal` + `tally verify --policy-commit`, and rebase-surviving `tally why path:line` (`Current | MovedByContent | MovedByHop | Unrecorded`).

---

## 4. Meta-Axioms (`M1–M3`) & Domain Axioms (`W1–W8`)

- **M1 (Completeness & Irredundancy at $k \le 3$):** All `33/33` universal tasks (`T01–T33`) resolve in $\le 3$ stages without `jq` envelope glue, with 100% deletion irredundancy across all 14 CLI command groups.
- **M2 (Full CRUD, XDG Spool/Telemetry Hygiene & C1–C5 Closure):** Construct/Observe/Supersede-Abandon/GC for every state root; non-Git XDG spool/telemetry; C1–C5 pipe laws.
- **M3 (Non-Overlapping Formal Faithfulness):** One authoritative machine-checked verifier per failure class ([Verification Boundaries](verification-boundaries.md)).
- **W1 (2D Pin Homomorphism, `ProductPin` & Transitive Anti-Rot):** `changed_or_coupled_drift_withdraws_yes`, `confirmed_not_modified_renews_iff_sha_eq`, `transitive_rot_propagates`, `GIT_NO_LAZY_FETCH=1` offline promisor safety.
- **W2 (Open-Schema `Judgment` & Discrete Non-Promotable Modalities):** `modality_immutable`, `settled_invariant_under_agent_ops`, `cited_was_witnessed_in_trace`, `cut_never_turns_durable`.
- **W3 (Accounted Kleene-3, Negative Controls & Non-Vacuous Soak):** `no_absorbs`, `yes_iff_complete_and_controls_refused`, `unknown_never_admits`, `unmatched_never_satisfies_soak`.
- **W4 (Subject-Keyed Semilattice, Two-Level Reuse & Lock-Free Overlay):** `run_never_keyless`, `abandon_unconditional`, `event_fold_commutative_and_idempotent`, `(gate_id, def_digest, pin_sha)` reuse, `eval_overlay == eval_full`.
- **W5 (Unified Boundary Admission & Two-Membrane Closure):** `admit_effect_iff`, `more_obligations_never_admit_more`, `stratified_no_deadlock`, `box_plan_never_grants_writable_git_or_tally`, `admit_seal_sound`.
- **W6 (Budget-Monotone Projection $\pi_W$):** `packet_respects_budget`, `required_strictly_dominates_optional`, `complete == (omitted_required == 0)`.
- **W7 (Constant-Complement Candidate Baseline & Rebase-Surviving Provenance):** Bit-identical baseline $W_0$ preservation in `tally box`; `-U0` hunk SHA-256 + `stands_for` attribution in `tally why` (`why_unsealed_returns_unrecorded`).
- **W8 (Zero Domain Nouns & Zero Ambient Network):** Zero org/workflow domain nouns in Rust or `T01–T33`; zero `"net"` capability across all workspace components.
