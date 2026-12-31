# RFC 1: Tally Mathematical Model ($\mathcal{M}_{\text{tally}}$), Five Universal Primitives & `T01–T33` Completeness Basis

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Scope:** Physical substrates, adversaries (`A1–A9`), host assumptions (`H1–H5`), meta-axioms (`M1–M3`), domain axioms (`W1–W8`), the Five Universal Primitives ($\Pi,\ \mathcal{K},\ \mathsf{Admit},\ \mathcal{R},\ I(\text{HEAD})\oplus\Delta_{\text{dirty}}/\pi_W$), degenerate-tool stress tests, ownership ladder, anti-over-indexing law, 14 orthogonal CLI commands, and the 33-task Executable Completeness Basis (`T01–T33`).

---

## 1. Mathematical Identity

> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — binding open-schema judgments, negative refutations, and mechanical verification receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing fail-closed boundary admission across mutation, commit sealing, and egress.**

The physical metaphor is the medieval **split tally stick**: a notched record split lengthwise into **stock** and **foil** so neither party could alter an entry without failing to match the other half. In `tally`, every durable epistemic judgment and verification receipt is notched to content-addressed witness pins ($\Pi$) in the verifiable world ($\mathcal{W}$).

---

## 2. Physical Substrates, Adversaries & Host Assumptions

### 2.1 Five Physical Substrates

We partition the human + stochastic coding-agent engineering world strictly by OS isolation boundaries, persistence lifetimes, and trust domains before naming a single command:

```text
  Human Engineer (H)  <--- High judgment, low I/O bandwidth, zero retyping (C2) --->  $EDITOR (strop) / Pager (seam) / Picker (stride)
         |                                                                                               ^
         | Goal / Steer / HumanAttested (--by --reason, outside box)                                     | Stream<Rec<s>> / Loc (C1)
         v                                                                                               |
  +------------------------------------------------------------------------------------------------------+-------------------+
  |  SUBSTRATE 1: Stochastic Token Oracle + Commodity Agent Loop (L_LLM / A: agy, claude, pi, standalone harness)            |
  |  Stateless per call P(y | x_<=W); finite attention window W; hallucination rate eps > 0; SubagentStop child sessions.    |
  +--------------------------+---------------------------------------------------------------------------^-------------------+
                             | Untrusted mutations, citations & egress                                   | Bounded Projection pi_W
                             v                                                                           | (used_bytes <= B, complete)
  ===========================+===========================================================================+====================
   SUBSTRATE 5 (G):          |  BOUNDARY ADMISSION (Admit over {Mutate, Seal, Egress}) + 4-State XDG O_APPEND Sensor Telemetry
   Two-Membrane              |  MEMBRANE 1 -- OS Containment (tally box: bwrap RO .git & .tally / seccomp / candidate W_cand)
   Capability Boundary       +---------------------------------------------------------------------------+
                             |  MEMBRANE 2 -- Deterministic Host Promotion & Verification (tally seal / tally verify)
  ===========================+===========================================================================+====================
                             v                                                                           |
  +---------------------------------------------------------+     Closed Pin Algebra Pi                  |
  |  SUBSTRATE 3: Verifiable Ground-Truth World (W)         |<-------------------------------------------+-------------------+
  |  * Local + Mounted Repo Git ODBs (GIT_NO_LAZY_FETCH=1)  |     (Slice | Tree | Record | Blob | Prod)  |                   |
  |  * Live File Tree T_fs + Candidate Worktree W_cand      |---- Deterministic Verifiers V -------------+-> argv-Pinned     |
  |  * Compilers / Tests / Tauten / Lean / Alloy / TLC (V)  |     (Tree|Scope + inputs + neg controls)   |   Receipts        |
  +---------------------------------------------------------+                                            |                   |
                                                                 +---------------------------------------+-------------------+
                                                                 |  SUBSTRATE 4: Durable Epistemic Memory (K + R) & XDG State
                                                                 |  * Git Semilattice (.tally/): schema.toml, universal
                                                                 |    Judgments, Obligations (gates), SnapshotMeta, <=16KiB
                                                                 |    subject-keyed RunEvents
                                                                 |  * Derived RO Overlay (.git/tally/indexes/): I(HEAD) + dirty
                                                                 |  * Non-Git XDG State: SHA-256 log spool + O_APPEND telemetry
                                                                 +-----------------------------------------------------------
```

### 2.2 Named Adversaries (`A1–A9`)

| ID | Adversary | Concrete Failure Mode |
| :--- | :--- | :--- |
| **A1** | **Stochastic Hallucination & Partial-Scan Overclaiming** | $\mathcal{L}_{\text{LLM}}$ scans a truncated output or never opens a file, yet asserts universal completion ($\forall$) or cites a file it never read. |
| **A2** | **Structural, Temporal, Coupled & Transitive Rot** | Prose notes remain syntactically valid while cited code slices, coupled external spec snapshots (`ProductPin`), TTL windows, or upstream cited judgments drift beneath them. |
| **A3** | **Epistemic Laundering & Compaction Promotion** | Session 1 writes an unverified `Reported` hypothesis (or runs context compaction `Cut(k)`); Session 2 treats it as settled truth or mutates its modality in place. |
| **A4** | **Context Window Pollution & Silent Truncation** | Unbounded logs or naive `head -n` truncation silently drop owed obligations or `Negative` dead-ends during session start or compaction recovery. |
| **A5** | **Out-of-Band Mutation, TOCTOU & Self-Weakening Policy PRs** | An agent writes files via `python3 -c` bypassing pre-tool hooks, modifies code between gate pass and commit, or weakens `.tally/gates/` inside the same branch it asks CI to verify. |
| **A6** | **Multi-Agent Lock Contention & Keyless Run Chaos** | Parallel agents in sibling worktrees stall on SQLite write locks, collide on sequence numbers, or lose runs that lacked mandatory `SubjectKey` bindings. |
| **A7** | **Vacuous Verifiers & Vacuous Soak Promotion** | A broken gate script exits `0` without testing anything, or a typoed `Audit`-mode obligation logs `10,000` `Unmatched` events (`0` errors) and gets promoted to `Enforce` claiming "30 days of clean soak". |
| **A8** | **Implicit Lazy-Fetch Network Side Effects** | Inspecting pins in partial/promisor or multi-repo clones triggers hidden Git network fetches or falsely certifies missing objects as `Fresh`. |
| **A9** | **Working-Tree & Git ODB Bloat** | Multi-megabyte compiler logs inside `RunEvent` files bloat `.git`, or per-tool hook telemetry dirties `git status`. |

### 2.3 Explicit Host Assumptions (`H1–H5`)

- **H1 (ODB Hash Integrity & Atomic Rename):** Git ODB digests (`gix` / `git`) are collision-resistant, and local POSIX `fsync(2)` + `rename(2)` publish files atomically within a filesystem.
- **H2 (Linux Namespace & Seccomp Containment):** Unprivileged Linux namespaces (`bwrap`) and seccomp-BPF enforce `--ro-bind` mounts and isolation; when unavailable, `tally box` fails closed (`TALLY_E0501`).
- **H3 (Verifier Scope Determinism):** Mechanical verifiers $v \in \mathcal{V}$ are deterministic over `(Tree ↾ scope, Tree ↾ inputs, argv, env_allow)` (or declare explicit `ttl_ms > 0`).
- **H4 (Operator Host Authority):** Only the human operator $\mathcal{H}$ controls host credentials, outside-box `tally seal` / `HumanAttested` invocation, and CI `--policy-commit` anchors.
- **H5 (Atomic `O_APPEND` & `flock`):** Local POSIX `O_APPEND` writes $\le 4096$ bytes to `$XDG_STATE_HOME/tally/telemetry/` do not interleave bytes across concurrent hook processes, and `flock(2)` serializes local `tally seal` transactions.

---

## 3. The Five Universal Primitives

### 3.1 Primitive 1 — Closed Pin Algebra ($\Pi$) & 2D Homomorphism

Every witness binding is an inductively constructed term in $\Pi$:
$$\pi ::= \mathsf{SlicePin}(\text{repo}, \text{path}, \text{span}, h_{\text{blob}}, h_{\text{span}}) \mid \mathsf{TreePin}(\text{repo}, \text{globs}, h_{\text{tree}}) \mid \mathsf{RecordPin}(\text{id}, h_{\text{blob}}) \mid \mathsf{BlobPin}(\text{uri}, h_{\text{sha256}}, t_{\text{obs}}) \mid \mathsf{ProductPin}(\pi_1, \pi_2)$$

Evaluation separates **structural** matching in world $W$ (with `GIT_NO_LAZY_FETCH=1` across local and mounted offline repos) from **temporal** validity at clock $t$:
- **Structural state:** $S \in \{\mathsf{Exact},\ \mathsf{Relocated}(\text{Loc}'),\ \mathsf{Modified},\ \mathsf{Missing},\ \mathsf{PromisorMissing},\ \mathsf{Cycle}\}$
- **Temporal state:** $T \in \{\mathsf{Timeless},\ \mathsf{WithinTtl},\ \mathsf{ConfirmedNotModified}\{\text{sha\_eq},\ \text{within\_ttl}\},\ \mathsf{Expired},\ \mathsf{ClockSkew}\}$
- **Kleene-3 homomorphism ($\mathsf{eval} : \Pi \times \mathcal{W} \times \text{Time} \to \mathsf{Tri}$):**
  - $(\mathsf{Exact},\ \mathsf{Timeless} \mid \mathsf{WithinTtl} \mid \mathsf{ConfirmedNotModified}\{\text{sha\_eq}: \mathsf{true}, \text{within\_ttl}: \mathsf{true}\}) \mapsto \mathsf{Tri::Yes}$
  - $(\mathsf{Modified} \mid \mathsf{Missing},\ \_) \lor (\_,\ \mathsf{ConfirmedNotModified}\{\text{sha\_eq}: \mathsf{false}, \dots\}) \mapsto \mathsf{Tri::No}$
  - $(\mathsf{Relocated}(\_) \mid \mathsf{PromisorMissing} \mid \mathsf{Cycle},\ \_) \lor (\_,\ \mathsf{Expired} \mid \mathsf{ClockSkew} \mid \mathsf{ConfirmedNotModified}\{\text{sha\_eq}: \mathsf{true}, \text{within\_ttl}: \mathsf{false}\}) \mapsto \mathsf{Tri::Unknown}$
  - **Product law:** $\mathsf{eval}(\mathsf{ProductPin}(\pi_1, \pi_2), W, t) = \mathsf{eval}(\pi_1, W, t) \wedge_K \mathsf{eval}(\pi_2, W, t)$.
  - **$O(1)$ Renewal:** `ConfirmedNotModified` advances effective observation age without rewriting citing judgments **iff** `sha_eq == true`.

### 3.2 Primitive 2 — Universal Judgment DAG ($\mathcal{K}$)

Ring 0 and Ring 1 contain **zero hardcoded domain sorts**. Every epistemic record in `.tally/records/<kind>/<slug>.md` lowers to one universal object:
$$J = (\text{id},\ \text{kind\_tag}: \texttt{u32},\ \text{polarity} \in \{\mathsf{Affirmative}, \mathsf{Negative}\},\ \text{subjects}: \mathsf{NonEmptySet}\langle\mathsf{SubjectKey}\rangle,\ \mu: \mathsf{Modality},\ \text{lifecycle}: \mathsf{Lifecycle},\ \Pi,\ \text{deps},\ \delta_{\text{def}},\ A: \mathsf{Account},\ v_0: \mathsf{Tri})$$

- **Open Schema (`.tally/schema.toml`):** Declares user-defined `[[kinds]]` (slug, pin requirement, allowed modalities) and `[[link_types]]` (typed edges between kinds).
- **Four Discrete Non-Promotable Modalities ($\mu \in \mathsf{Modality}$):**
  $$\mathsf{Modality} ::= \mathsf{Reported} \mid \mathsf{Witnessed} \mid \mathsf{Mechanical} \mid \mathsf{HumanAttested}$$
  Modalities are discrete authority channels, **not** an auto-promotable scalar (`modality_immutable`).
- **Universal Lifecycle:** $\mathsf{Lifecycle} ::= \mathsf{Draft} \mid \mathsf{Active} \mid \mathsf{Superseded}(\mathsf{JudgmentId}) \mid \mathsf{Retired}$.
- **Transitive Citation Closure:** Effective standing $v_{\text{eff}}(J) = v_0(J) \wedge_K \mathsf{eval}(\Pi(J)) \wedge_K \bigwedge_{d \in \text{deps}(J)} v_{\text{eff}}(d)$ over inline `⟦cite …⟧` and typed `links`, mapping any cycle to `Structural::Cycle` ($\mathsf{Tri::Unknown}$).

### 3.3 Primitive 3 — Unified Boundary Admission ($\mathsf{Admit}$) & 4-State Sensor Algebra

One `Obligation` schema (`.tally/gates/<id>.toml`) governs every interception boundary:
$$O = (\text{id},\ \text{boundary} \in \{\mathsf{Mutate}, \mathsf{Seal}, \mathsf{Egress}\},\ \text{scope},\ \text{accept} \subseteq \mathsf{Modality},\ \text{verifier},\ \text{mode} \in \{\mathsf{Enforce}, \mathsf{Audit}\},\ \text{soak})$$

- **Unconditional Prohibition ($\bot$):** `accept = ∅` admits no modality under any circumstance, replacing fragile command-regex blocklists with pure set algebra.
- **Trace-Backed Witness Intersection:** `Modality::Witnessed` requires $\pi \in \mathcal{T}_{\text{parent}} \cup \bigcup_{c \in \text{SubagentStop}} \mathcal{T}_c$ (`cited_was_witnessed_in_trace`).
- **Compaction Barrier (`Cut(k)`):** `Cut(k)` trims live-window context past turn $k$ without ever creating or promoting durable standing (`cut_never_turns_durable`).
- **Dirty-Tree Tainting:** Out-of-band file edits detected on `PostToolUse` attach `UnconditionedWrite(paths, tree_sha)` taint, blocking `Boundary::Seal` until owed verification passes on the post-write tree.
- **Stratified Deadlock Freedom:** Read-only discovery, packet, witness, gate-execution, and run-abandonment verbs inhabit `Stratum::RemediationAndRead` and are unconditionally admitted (`stratified_no_deadlock`).
- **4-State Sensor Telemetry & Non-Vacuous Soak:** Every boundary check appends `Unmatched | MatchedAllow | MatchedDeny{enforced} | EvalError` via `O_APPEND` to `$XDG_STATE_HOME/tally/telemetry/`. Promoting `Audit -> Enforce` requires `matched >= min_matched ∧ distinct_days >= min_days ∧ eval_errors == 0` with `min_matched > 0` (`unmatched_never_satisfies_soak`).

### 3.4 Primitive 4 — Subject-Keyed Commutative Run Semilattice ($\mathcal{R}$) & Two-Level Reuse

- **Refined Event Size & XDG Spool:** Every `.tally/runs/<yyyy-mm>/<run_id>/<seq>-<kind>-<hash8>.json` file obeys `#[tauten::refined(byte_len <= 16384, serde)]`; raw verifier stdout/stderr spill by SHA-256 to `$XDG_STATE_HOME/tally/spool/`.
- **Mandatory Subjects & Multi-Session Join:** Every run carries auto-derived `subjects: NonEmptySet<SubjectKey>` (`run_never_keyless`) and conflict-free `AttachSession(session_id)`.
- **5-State Lifecycle + `Dormant` Projection:** $\mathsf{Open} < \mathsf{Active} < \{\mathsf{Sealed},\ \mathsf{Closed},\ \mathsf{Abandoned}(\text{reason})\}$. Idle `Open`/`Active` runs project as `Dormant` at read time. Transitioning `Open | Active -> Abandoned(reason)` is **never** blocked by owed obligations or taints (`abandon_unconditional`).
- **Two-Level Reuse:** Automatic run/context discovery by `SubjectKey` + automatic cross-worktree/post-merge mechanical receipt reuse by `(gate_id, def_digest, pin_sha)`.

### 3.5 Primitive 5 — Lock-Free Overlay ($I(\text{HEAD}) \oplus \Delta_{\text{dirty}}$), Projector ($\pi_W$) & Provenance

- **Read-Never-Writes Overlay:** Immutable `.git/tally/indexes/index-<tree_sha>.sqlite` opened strictly with `SQLITE_OPEN_READONLY` + in-memory dirty delta $\Delta_{\text{dirty}}$ (`< 15 ms`, zero `SQLITE_BUSY`).
- **Budget-Monotone Projector ($\pi_W$):** Packs live-evaluated items into `budget_bytes` (`used_bytes <= budget_bytes`, `complete == (omitted_required == 0)`) with strict dominance of required tiers (goal/subjects, taints & owed `Enforce` obligations, stale premises, `Negative` dead-ends in scope) over optional background.
- **Two Membranes & Rebase-Surviving Provenance:** Optional OS containment `tally box` (`bwrap` RO-`.git`/RO-`.tally`), atomic host `tally seal` + clean-clone `tally verify --policy-commit`, and `-U0` hunk-hash + `stands_for` hop attribution in `tally why path:line`.

---

## 4. Meta-Axioms (`M1–M3`) & Domain Axioms (`W1–W8`)

### 4.1 Meta-Axioms
- **M1 (Completeness & 14-Command Irredundancy at $k \le 3$):** All `33/33` universal workflows (`T01–T33`) in `docs/basis/tasks.toml` factor in $k \le 3$ typed stages without `jq` envelope unpacking, and deleting any of the 14 owned CLI command groups breaks $\ge 1$ workflow in `tests/basis.rs`.
- **M2 (Full CRUD, Non-Git Spool/Telemetry Hygiene & C1–C5 Closure):** Every durable artifact has Construct/Observe/Supersede-Abandon/GC (`tally gc`); spool logs and telemetry stay outside Git; machine surfaces obey **C1** (`Stream<Rec<s>>` JSONL), **C2** (`collet.loc.v1`), **C3** (`< 15 ms` warm reads/hooks), **C4** (read purity), and **C5** (`#[tauten::persisted]`).
- **M3 (Non-Overlapping Formal Faithfulness):** Each failure class is discharged by one authoritative verifier ([RFC 5](2026-12-31-verification-boundaries-and-formal-models.md)): Tauten v2.11, Lean 4 + `Tauten.Calibrate`, Alloy 6, TLA+/TLC, surgical Kani/fuzz + crash fakes, and `tests/basis.rs`.

### 4.2 Domain Axioms
- **W1 (2D Pin Homomorphism, `ProductPin` Coupling & Transitive Anti-Rot):** Any byte change, coupled half drift, missing object, TTL expiry, or upstream citation cycle withdraws `Tri::Yes`; `ConfirmedNotModified` renews iff `sha_eq == true`; missing offline promisors yield `Tri::Unknown`.
- **W2 (Open-Schema `Judgment` & Discrete Non-Promotable Modalities):** `Reported`, `Witnessed`, `Mechanical`, and `HumanAttested` never auto-promote (`modality_immutable`); unverified agent ops and `Cut(k)` compactions leave settled standing invariant (`settled_invariant_under_agent_ops`, `cut_never_turns_durable`); `Witnessed` requires trace membership (`cited_was_witnessed_in_trace`).
- **W3 (Accounted-Universe Kleene-3, Negative Controls & Non-Vacuous Soak):** $\forall_U = \mathsf{Yes}$ iff `remainder == 0 ∧ judged > 0 ∧ all_yes ∧ controls_refused == required ∧ passed_vacuously == 0`; `admits(Unknown) = false`; `Audit -> Enforce` requires `matched >= min ∧ days >= min ∧ eval_errors == 0` (`unmatched_never_satisfies_soak`).
- **W4 (Subject-Keyed Semilattice, Two-Level Reuse & Lock-Free Overlay):** Path-determined records and `<= 16 KiB` `RunEvent` files merge conflict-freely and fold commutatively; runs are never keyless (`run_never_keyless`), admit `Abandon` unconditionally (`abandon_unconditional`), reuse receipts by `(gate_id, def_digest, pin_sha)`, and obey `eval_overlay(I(HEAD), Δ_dirty, q) == eval_full(W, q)` with zero reader writes/locks.
- **W5 (Unified Boundary Admission, Stratified No-Deadlock & Two-Membrane Closure):** `Admit` enforces `{Mutate, Seal, Egress}` monotonically (`accept = ∅` = $\bot$, fail-closed on `Enforce`, `UnconditionedWrite` taint blocking `Seal`), exempts `Stratum::RemediationAndRead` (`stratified_no_deadlock`), isolates untrusted execution in `tally box`, and verifies policy from `--policy-commit` in `tally verify`.
- **W6 (Budget-Monotone Projection $\pi_W$):** `used_bytes <= budget_bytes`, required tiers strictly dominate optional context, and `complete == (omitted_required == 0)`.
- **W7 (Constant-Complement Candidate Baseline & Rebase-Surviving Provenance):** Candidate worktrees preserve baseline $W_0$ bit-identically; `tally seal` binds `-U0` hunk SHA-256 provenance so `tally why path:line` resolves `Current | MovedByContent | MovedByHop | Unrecorded` across rebases.
- **W8 (Zero Domain Nouns & Zero Ambient Network):** Zero hardcoded domain/org nouns in Rust types or `T01–T33` (all domain vocabulary lives in `.tally/schema.toml`), and zero `"net"` authority across the entire workspace.

---

## 5. Mandatory Degenerate-Tool Stress Tests

| # | Degenerate / Broken Implementation | Real-World Failure Mode | Exact Axiom / Theorem Violated |
| :--- | :--- | :--- | :--- |
| 1 | Outer array envelope `{"rows":[...]}` or untyped `extra: Map<String,Value>` | Forces `jq -c '.rows[]'` ($+1$ stage, breaking $k \le 3$) and evades `tauten-persisted.lock` | **M1 ($k \le 3$), M2 (C5), `TAU-P001`** |
| 2 | Updating local code while leaving coupled external spec snapshot drifted | Local tests pass against an obsolete contract | **W1 (`changed_or_coupled_drift_withdraws_yes`)** |
| 3 | Renewing TTL on HTTP 304 without verifying `sha256` equality, or allowing `A -> B -> A` citation cycle to yield `Yes` | Stale/corrupted external payload or circular self-citation passes as `Fresh` | **W1 (`confirmed_not_modified_renews_iff_sha_eq`, `transitive_rot_propagates`)** |
| 4 | Agent fabricating a `Witnessed` citation never read in parent/child trace, or `Cut(k)` promoting compacted chat summary into an `Active` judgment | Hallucinated premise laundered into durable truth | **W2 (`cited_was_witnessed_in_trace`, `cut_never_turns_durable`)** |
| 5 | Vacuous `exit 0` gate script, or promoting a typoed `Audit` rule with `10,000` `Unmatched` events and `0` errors | Broken gate or dead glob promoted as "verified / soaked" | **W3 (`yes_iff_complete_and_controls_refused`, `unmatched_never_satisfies_soak`)** |
| 6 | Blocking `tally run abandon` or `tally gate run` when `Boundary::Mutate` / `Seal` obligations fail | Agent/operator wedged in an unrecoverable deadlock on a failed experiment | **W4 (`abandon_unconditional`), W5 (`stratified_no_deadlock`)** |
| 7 | Writing 10 MB test stdout into `.tally/runs/` or hook telemetry into Git-tracked files | Bloats `.git` ODB and leaves permanent dirty working trees | **M2, W4 (`#[tauten::refined(byte_len <= 16384)]`, XDG spool/telemetry)** |
| 8 | Hardcoding org-specific commands (`fact`, `draft`, `flow`) or domain structs in Rust | Tool ossifies around one workflow and fails universal projects | **W8 (Zero Domain Nouns) & Iron Law 2** |

---

## 6. Ownership Ladder (`Own / Present / Bridge / Borrow / Permanent Exclusions`)

| Rung | Capability | Owner | Rationale |
| :--- | :--- | :--- | :--- |
| **4. OWN** *(~19.5k prod SLOC)* | 5-calculus Ring-0 kernel; open `.tally/schema.toml` universal `Judgment` DAG; closed $\Pi$ pins + offline promisor multi-repo staleness; lock-free RO SQLite overlay; unified `Obligation` gate runner + negative controls + two-level reuse + 4-state XDG soak telemetry; trace `witness` + `Cut(k)`; budgeted $\pi_W$ `packet`; OS `box`, host `seal`/`verify`, rebase-surviving `why`, unified `gc`. | **`tally`** (5-ring Rust workspace, zero `"net"`) | Occupies the single empty physical slot on the workstation: domain-agnostic, anti-rot epistemic continuity + fail-closed boundary admission across *any* coding agent. |
| **3. PRESENT** | Interactive JSONL/diff viewing, fuzzy selection, zero-retype `@path:line:col` editor jumps. | **Collet `seam`**, **`stride pick`**, **`strop`** | Emit `Stream<Rec<s>>` (`--jsonl`) and `collet.loc.v1` (`--locs`). Zero TUI code in `tally`. |
| **2. BRIDGE** *(< 1,000 SLOC)* | `SessionStart` packet, `< 15 ms` `PreToolUse` `Mutate`/`Egress` check, `PostToolUse` `UnconditionedWrite` tainting, `SubagentStop` witness merge, `PreCompact` `Cut(k)` + packet, `git pre-commit`/`pre-push`, `tally doctor`. | **`tally hook`** (`claude`, `pi`, `agy`, `harness`, `git`) | Uniform continuity + sensor telemetry across every harness while keeping enforcement at `box` + `seal`/`verify`. |
| **1. BORROW** | Interactive LLM chat loops/OAuth/SSE; ad-hoc SQL & `WITH RECURSIVE` link-graph queries; MIR/HIR & Lean proof checking; PTY output recall; search/HTTP/watch. | **`agy`/`claude`/`pi`/standalone harness**, **`duckdb`**, **`tauten`**, **Collet `reel`**, **`rg`/`fd`/`sd`/`xh`/`watchexec`** | Never duplicate frontier chat UIs, HTTP clients, or SQL/Datalog engines when `duckdb` queries `tally find --jsonl` directly. |
| **0. PERMANENT EXCLUSIONS** | `tally fact`/`draft`/`flow`, `.tally/sources.toml` crawlers, `DenyCommandPattern`/`wait-loop`/`chat-shape`/`brief-check`, hardcoded domain nouns, chat TUIs, LLM APIs, CMDB/`.vocab` DSLs, prose checklists, Vale profiles. | **Excluded forever** | Enforced by Iron Laws 1–3, `tauten.v2.toml` (zero `"net"`), `check_architecture.py`, and `tests/basis.rs`. |

---

## 7. The 14 Orthogonal Commands & `T01–T33` Universal Completeness Basis

### 7.1 The 14 Command Groups
1. `tally init` — Bootstrap `.tally/config.toml`, `.tally/schema.toml`, and `.tally/gates/`.
2. `tally record` — Construct, repin, supersede, or retire universal `Judgment`s (open `--kind`, `--negative`, `--couple`, `--link`, `--subject`, `--by --reason`).
3. `tally find` — Lock-free `< 15 ms` listing, structured filtering, and FTS5 BM25 + trigram search over `I(HEAD) ⊕ Δ_dirty` (`--jsonl`, `--locs`).
4. `tally ingest` — Offline content-addressed `BlobPin` ingestion (`reel` / stdin pipes, `--ttl`) and $O(1)$ SHA-verified `--confirm-unchanged` renewal.
5. `tally stale` — 2D `(Structural × Temporal)` + `ProductPin` + cycle-safe transitive citation-DAG drift evaluation across offline local/mounted ODBs (`--jsonl`, `--locs`).
6. `tally impact` — Pre-mutation/boundary impact lookup (`--boundary mutate|seal|egress`) returning covering `Active`/`Negative` judgments and matching `Obligation`s.
7. `tally run` — Subject-keyed run lifecycle (`open`, `attach`, `checkpoint`, `close`, `abandon`, `list`, `show`) with `<= 16 KiB` events and unconditional `abandon`.
8. `tally witness` — Session trace witness & compaction barrier (`record`, `verify`, `cut`, `status`, including `SubagentStop` child trace merge).
9. `tally gate` — Unified `Obligation` runner & sensor soak governance (`status`, `run`, `attest`, `waive`, `telemetry`, `promote`).
10. `tally packet` — Budget-monotone handover projector $\pi_W$ (`--budget`, `--subject`, `--run`, `--stdin-jsonl`).
11. `tally box` — Membrane 1 OS `bwrap` + seccomp execution sandbox (`--in-place`, `--allow-agent-net`).
12. `tally seal` / `tally verify` — Membrane 2 atomic host commit promotion (`flock` + parent-CAS + taint check + `-U0` hunk provenance) and harness-free `--policy-commit` verification across `Seal` & `Egress`.
13. `tally why` — Rebase-surviving `path:line` provenance (`Current | MovedByContent | MovedByHop | Unrecorded`).
14. `tally hook` / `tally gc` / `tally doctor` — Thin `< 1,000` SLOC harness/Git hooks, unified `.git/tally` + XDG spool/telemetry GC, and read-only diagnostics.

### 7.2 Universal Basis Catalogue (`T01–T33`, Zero Domain Nouns)

Stage rule (Collet $\mathcal{B}_2$): every invoked domain tool process (including `jq`, `awk`, `cut`, `sed`) counts as **+1 stage**; zero-fork shell handoffs (`__collet_edit_loc`, `xargs -r`) add **0**. Every task requires $k \le 3$ under closures **C1–C5**.

| ID | Universal Human + Agent Engineering Workflow | Typed Morphism (`start -> goal`, $k \le 3$) | Target |
| :--- | :--- | :--- | :---: |
| **T01** | Initialize open `.tally/schema.toml` workspace and verify `bwrap`/hook/index health | `UninitializedRepo -> VerifiedWorkspace` (`tally init`, `tally doctor`, $k=2$) | **M3/M5** |
| **T02** | Cold-start session by subject/dirty paths: auto-discover active/dormant run and project bounded ($\le B$ bytes) handover packet | `SubjectQuery -> Packet` (`tally packet --budget 8192`, $k=1$, W6) | **M4** |
| **T03** | Compaction recovery: apply live-window `Cut(k)` (`cut_never_turns_durable`) and re-project required obligations (`complete` / `omitted_required`) | `SessionTrace -> CompactedPacket` (`tally witness cut`, `tally packet`, $k=2$, W2+W6) | **M4** |
| **T04** | Cross-harness multi-session handoff: open subject-keyed run in `agy`, attach conflict-freely (`AttachSession`) in `claude` or `pi` | `WorktreeState -> AttachedRunPacket` (`tally run attach`, `tally packet`, $k=2$, W4) | **M3/M4** |
| **T05** | Record an `Active` universal `Judgment` of any schema-declared kind pinned to exact `SlicePin` (`repo:path#L1-L2`) and typed `links` | `JudgmentDraft -> Rec<Judgment>` (`tally record`, $k=1$, W1+W2) | **M3** |
| **T06** | Record **negative knowledge** (`--negative`, *"tried X, failed because Y"*) keyed to `SubjectKey` + `SlicePin` to block dead-end retries | `RefutationDraft -> Rec<Judgment>` (`tally record --negative`, $k=1$, W1+W6) | **M3** |
| **T07** | Capture PTY failure bytes from Collet `reel` into an offline `BlobPin` snapshot and bind a `Witnessed` judgment without re-running | `PtySession -> Rec<Judgment>` (`reel out -1 \| tally ingest \| tally record --stdin-pin`, $k=3$) | **M3** |
| **T08** | Bind a coupled **`ProductPin(π1, π2)`** pairing local code with an ingested external snapshot or mounted-repo slice | `(RepoSlice, ExternalBytes) -> Rec<Judgment>` (`tally ingest`, `tally record --couple`, $k=2$, W1) | **M3** |
| **T09** | Renew a TTL-governed `BlobPin` in $O(1)$ via SHA-verified `ConfirmedNotModified` without rewriting citing judgments | `NotModifiedProof -> Rec<SnapshotMeta>` (`tally ingest --confirm-unchanged`, $k=1$, W1) | **M3** |
| **T10** | Supersede or retire an obsolete `Active` judgment (`Active -> Superseded(id) \| Retired`) preserving immutable lineage | `SupersedeDraft -> Rec<Judgment>` (`tally record --supersedes`, $k=1$, M2+W2) | **M3** |
| **T11** | Detect structural, temporal, coupled `ProductPin`, and cycle-safe **transitive citation-DAG** drift across offline promisor ODBs (`GIT_NO_LAZY_FETCH=1`) | `RepoWorld -> Stream<Rec<Drift>>` (`tally stale --jsonl`, $k=1$, W1) | **M3** |
| **T12** | Interactively inspect stale/relocated pins in Collet `seam` and jump directly to `path:line:col` in `strop` (zero retyping) | `RepoWorld -> EditorSession` (`tally stale --locs \| seam --locate=nul \| __collet_edit_loc`, $k=2$) | **M3** |
| **T13** | Pre-mutation/boundary impact check: list covering `Active`/`Negative` judgments, `ProductPin`s, and `{Mutate, Seal, Egress}` obligations | `TargetScope -> Stream<Rec<Impact>>` (`tally impact --jsonl`, $k=1$, W1+W5) | **M3/M4** |
| **T14** | Lock-free `< 15 ms` FTS5 BM25 + trigram search over `I(HEAD) ⊕ Δ_dirty` under 16-agent parallel load (zero `SQLITE_BUSY`) | `LexicalQuery -> Stream<Rec<Judgment>>` (`tally find <q> --jsonl`, $k=1$, W4+C3) | **M3** |
| **T15** | Fuzzy-pick an active/dormant subject-keyed run in `stride pick` and pipe into `tally packet --stdin-jsonl` (zero `jq`) | `RepoWorld -> Packet` (`tally run list --active --jsonl \| stride pick --jsonl \| tally packet --stdin-jsonl`, $k=3$) | **M3/M4** |
| **T16** | Execute ad-hoc analytical or `WITH RECURSIVE` link-graph SQL over open-schema judgments via `duckdb` (zero custom query DSL) | `RepoWorld -> Stream<Rec<SqlRow>>` (`tally find --jsonl \| duckdb`, $k=2$, M1) | **M3** |
| **T17** | Unconditionally abandon a wedged/dead-end run (`Open \| Active -> Abandoned(reason)`) regardless of unmet obligations or taints | `WedgedRunRef -> Rec<RunState>` (`tally run abandon --reason`, $k=1$, W4) | **M3** |
| **T18** | Verify trace-backed witness intersection (`cited_was_witnessed_in_trace` incl. `SubagentStop` merge) before admitting `Witnessed` standing | `(SessionTrace, CitedPin) -> Rec<WitnessVerdict>` (`tally witness verify --jsonl`, $k=1$, W2) | **M4** |
| **T19** | Taint worktree on `PostToolUse` `UnconditionedWrite` after out-of-band file mutation, refusing promotion until remediated | `PostToolDiff -> TaintedRunState` (`tally hook eval post-tool`, $k=1$, W5) | **M4/M5** |
| **T20** | Run an `argv`-pinned mechanical `Obligation`, spilling `> 16 KiB` logs to XDG spool by SHA-256 and writing a `<= 16 KiB` `RunEvent::Receipt` | `GateId -> Rec<GateStanding>` (`tally gate run --jsonl`, $k=1$, W3+W4) | **M4** |
| **T21** | Verify mechanical gate sensitivity against isolated planted negative controls (`controls_refused == required`), refusing vacuous `exit 0` checks | `GateId -> Rec<GateStanding>` (`tally gate run --verify-controls`, $k=1$, W3) | **M4** |
| **T22** | Automatically reuse valid mechanical receipts across sibling worktrees and post-merge trees via `(SubjectKey)` + `(gate_id, def_digest, pin_sha)` | `MergedTree -> Stream<Rec<GateStanding>>` (`tally gate status --jsonl`, $k=1$, W1+W4) | **M4** |
| **T23** | Enforce discrete non-promotable modalities & `accept = ∅` unconditional prohibitions ($\bot$) across boundaries | `CandidateAction -> AdmissionVerdict` (`tally gate status` / `tally verify`, $k=1$, W2+W5) | **M4** |
| **T24** | Record explicit outside-box `HumanAttested` sign-off/waiver (`--by --reason`), refused when `accept = ["mechanical"]` or inside `tally box` | `ObligationRef -> Rec<GateStanding>` (`tally gate attest` / `waive`, $k=1$, W2) | **M4** |
| **T25** | Aggregate 4-state XDG `O_APPEND` sensor telemetry and gate `Audit -> Enforce` promotion on non-vacuous soak (`matched >= min ∧ days >= min ∧ eval_errors == 0`) | `GateId -> PromotedObligation` (`tally gate telemetry`, `tally gate promote`, $k=2$, W3+W5) | **M4/M5** |
| **T26** | Run *any* foreign coding agent (`claude`, `pi`, `agy`, script) inside OS `bwrap` + seccomp with RO `.git`/`.tally` and unmounted host credentials | `AgentCmd -> CandidateTree` (`tally box -- <cmd>`, $k=1$, W5) | **M5** |
| **T27** | Inspect candidate worktree diff in `seam` and abort cleanly back to bit-identical baseline $W_0$ with zero residue | `CandidateTree -> RestoredBaseline` (`git diff \| seam`, `tally run abandon --drop-worktree`, $k=2$, W7) | **M5** |
| **T28** | Atomically seal a commit on the host: `flock` + parent-CAS + zero taints + `Tri::Yes` on owed `Seal` obligations + `-U0` hunk SHA-256 provenance | `CandidateTree -> SealedCommit` (`tally seal`, $k=1$, W5+W7) | **M5** |
| **T29** | Gate outbound push/release (`Boundary::Egress`) via `git pre-push` / `tally verify --boundary egress` against `--policy-commit <base>` | `PushRange -> EgressVerdict` (`tally verify --boundary egress`, $k=1$, W1+W5) | **M5** |
| **T30** | Harness-free clean-clone CI verification of `<base>..<head>` obligations, controls, and modality anti-laundering from `--policy-commit <base>` | `CommitRange -> Stream<Rec<VerifyVerdict>>` (`tally verify <base>..<head> --jsonl`, $k=1$, W5) | **M5** |
| **T31** | Trace *"why does `path:line` exist?"* across edits, `git rebase`, `cherry-pick`, and `--amend` (`Current \| MovedByContent \| MovedByHop \| Unrecorded`) | `SourceLoc -> Stream<Rec<Provenance>>` (`tally why <path>:<line> --jsonl`, $k=1$, W7) | **M5** |
| **T32** | Conflict-free Git merge of two concurrent clones authoring open-schema `Judgment`s, `AttachSession`s, and `<= 16 KiB` receipts | `(CloneA, CloneB) -> MergedLedger` (`git merge`, `tally verify`, $k=2$, W4) | **M3/M5** |
| **T33** | Unified garbage collection of `.git/tally/{indexes,scratch}`, XDG `{spool,telemetry}` retention windows, and opt-in unreferenced `Abandoned` runs | `WorkspaceState -> Stream<Rec<GcAction>>` (`tally gc --jsonl`, $k=1$, M2) | **M5** |

---

## 8. Decommissioning & Coherence Map (Zero Stale Leftovers)

This clean-slate upgrade supersedes and deletes every remnant of the initial 4-sort single-repo draft across all specs, model docs, milestones, and issues:

| Superseded Draft Concept | Replacement in $\mathcal{M}_{\text{tally}}$ |
| :--- | :--- |
| Closed 4-sort `Decision` / `Finding` Rust enums & `.tally/{decisions,findings}/` | Universal `Judgment` in `.tally/records/<kind>/<slug>.md` governed by user-defined `.tally/schema.toml` |
| Linear scalar grade `Reported < Attested < Verified` | 4 discrete non-promotable modalities `Reported \| Witnessed \| Mechanical \| HumanAttested` |
| Single-repo `CodePin` + structural-only `WitnessStatus` | Closed $\Pi$ (`SlicePin \| TreePin \| RecordPin \| BlobPin \| ProductPin`) + 2D `(Structural × Temporal)` homomorphism + offline promisor `GIT_NO_LAZY_FETCH=1` + `ConfirmedNotModified` $O(1)$ renewal |
| Separate `tally cite` + `tally list` commands | `tally record` + `tally ingest` + `tally find` + `tally witness` (14 orthogonal commands) |
| Seal-only `Gate` schema & unbounded `RunEvent` JSON | Unified `{Mutate, Seal, Egress}` `Obligation` (`accept = ∅` = $\bot$) + 4-state XDG `O_APPEND` soak telemetry + `#[tauten::refined(byte_len <= 16384)]` `RunEvent` + XDG log spool + mandatory `SubjectKey` + `abandon_unconditional` |
| `T01–T24` catalogue & optional TLA+ placeholder | `T01–T33` universal basis + mandatory 6-Verifier Non-Overlapping Matrix ([RFC 5](2026-12-31-verification-boundaries-and-formal-models.md)) |
