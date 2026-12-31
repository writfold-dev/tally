# RFC: Tally Mathematical Model ($\mathcal{M}_{\text{tally}}$) and Executable Completeness Basis

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Scope:** Master domain model, substrates, adversaries, host assumptions, meta-axioms (`M1–M3`), domain axioms (`W1–W7`), degenerate-tool stress tests, ownership ladder, and the 24-task Executable Completeness Basis (`T01–T24`).

---

## 1. Mathematical Identity

> **Tally is a model-free, network-free, Git-native epistemic ledger and capability gatekeeper that binds project decisions, negative findings, and mechanical verification receipts to content-addressed slices of a repository — projecting bounded, anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness) and refusing promotion (`seal`/`verify`) whenever a claim's or gate's witnessed bytes have drifted.**

The physical metaphor is the medieval **split tally stick**: a notched record split lengthwise into **stock** and **foil** so neither party can alter an entry without failing to match the other half. In `tally`, every durable claim is notched to content-addressed witness pins in Git ($\mathcal{W}$).

---

## 2. Physical Substrates, Adversaries & Host Assumptions

### 2.1 Five Physical Substrates

We partition the human + stochastic coding-agent engineering world by physical isolation boundaries, trust boundaries, and state lifetimes before naming a single CLI command:

```text
  Human Engineer (H)  <--- High judgment, low I/O bandwidth, zero retyping (C2) --->  $EDITOR (strop) / Pager (seam) / Picker (stride)
         |                                                                                               ^
         | Goal / Steer / Attest (explicit human identity)                                               | Stream<Rec<s>> / Loc (C1)
         v                                                                                               |
  +------------------------------------------------------------------------------------------------------+-------------------+
  |  SUBSTRATE 1: Stochastic Token Oracle + Commodity Agent Loop (L_LLM / A: agy, claude, pi, standalone harness)            |
  |  Stateless per call P(y | x_<=W); finite attention window W; hallucination rate eps > 0; zero cross-session memory.      |
  +--------------------------+---------------------------------------------------------------------------^-------------------+
                             | Untrusted mutations & commands                                            | Bounded Context Projection pi_W
                             v                                                                           | (highest epistemic SNR <= B bytes)
  ===========================+===========================================================================+====================
   SUBSTRATE 4 (G):          |  MEMBRANE 1 -- OS Kernel Containment (bwrap / userns / RO .git & .tally / seccomp / scoped netns)
   Capability &              |  Candidate Worktree W_cand (reversible, constant-complement baseline W_0) |
   Guardrail Boundary        +---------------------------------------------------------------------------+
                             |  MEMBRANE 2 -- Deterministic Host Gatekeeper (tally seal / tally verify)  |
                             |  Admits W_cand --> W_target IFF forall g in Owed(Delta W): Verified(g)    |
  ===========================+===========================================================================+====================
                             v                                                                           |
  +---------------------------------------------------------+     Witness Pin pi = (oid,path,span,sha)   |
  |  SUBSTRATE 2: Verifiable Ground-Truth World (W)         |<-------------------------------------------+-------------------+
  |  * Git Object DAG O_git (Blob, Tree, Commit, Ref)       |                                            |                   |
  |  * Live File Tree T_fs (bytes + dirty overlay)          |---- Deterministic Verifiers V -------------+-> Scope-Pinned    |
  |  * Compilers / Tests / Tauten / Lean / TLC (V)          |     (pure functions of Tree|Scope + d_g)   |   Receipts        |
  +---------------------------------------------------------+                                            |                   |
                                                                 +---------------------------------------+-------------------+
                                                                 |  SUBSTRATE 3: Durable Epistemic Memory (K = Truth \ W)
                                                                 |  Git-tracked, conflict-free 4-sort store + RO overlay SQLite:
                                                                 |  1. Decisions (why X over Y + witness pins pi into W)
                                                                 |  2. Findings / Negative Knowledge (Reported < Attested < Verified)
                                                                 |  3. Gates (scope-pinned verifiers + negative controls)
                                                                 |  4. Continuity Runs (append-only events, receipts, hunk seals)
                                                                 +-----------------------------------------------------------
```

**Why Epistemic Memory ($\mathcal{K}$) and Mechanical Gatekeeping ($\mathcal{G}_{\text{seal}}$) form one unified object:**
Both inhabit Git + derived local SQLite, both are 100% network-free and model-free (`effects = [fs, process, clock]`), and both are instances of **one algebraic primitive**: a provenance-graded statement bound to a content-addressed witness projection of $\mathcal{W}$, evaluated in Accounted Kleene-3 logic. Separating them turns $\mathcal{K}$ into an unverified wiki that rots and $\mathcal{G}$ into stateless CI scripts with zero continuity. Conversely, interactive LLM chat TUIs require `net` (HTTPS/SSE/OAuth) and `/dev/tty` cell rendering—a completely separate physical object that must never be welded to `tally`.

### 2.2 Named Adversaries (`A1–A7`)

| ID | Adversary | Concrete Failure Mode |
| :--- | :--- | :--- |
| **A1** | **Stochastic Hallucination & Partial-Scan Overclaiming** | $\mathcal{L}_{\text{LLM}}$ reads 20 lines or runs a truncated search and asserts universal completion ($\forall$). |
| **A2** | **Silent Epistemic Rot** | Prose notes or decisions remain syntactically valid in Markdown while the code in $\mathcal{W}$ they describe is refactored or deleted beneath them. |
| **A3** | **Epistemic Laundering / Self-Justification** | Session 1 writes an unverified model hypothesis into $\mathcal{K}$; Session 2 reads $\mathcal{K}$ and treats it as settled ground truth. |
| **A4** | **Context Window Pollution** | Verbose tool dumps, stale history, or process-compliance rituals crowd out active obligations inside finite attention window $W$. |
| **A5** | **Bypass & TOCTOU Drift** | An agent mutates files via an unhooked subprocess (`python3 -c`, `sh -c`), tampers with `.tally/` gate definitions, or alters files between gate pass and `git commit`. |
| **A6** | **Multi-Agent / Multi-Worktree Collision** | Parallel agents in sibling worktrees concurrently write records/receipts or stall on a shared SQLite write lock. |
| **A7** | **Vacuous Verifier** | A gate script exits `0` due to a regex typo or empty target list without actually testing the claimed invariant. |

### 2.3 Explicit Host Assumptions (`H1–H4`)

Every theorem and claim that depends on host behavior states its assumption explicitly:

- **H1 (Storage & Git ODB Integrity):** Content-addressed Git ODB hashing (`gix` / `git` SHA-1 or SHA-256) is collision-resistant, and local POSIX `rename(2)` + `fsync(2)` provide atomic file publication.
- **H2 (Linux Namespace Containment):** Unprivileged Linux user/mount/PID/net namespaces (`bwrap`) and seccomp-BPF enforce read-only bind mounts and network isolation when `tally box` is invoked (if unavailable, `tally box` fails closed—never silently degrades).
- **H3 (Verifier Scope Determinism):** Declared mechanical gate commands $v \in \mathcal{V}$ are deterministic functions of `Tree ↾ scope`, `Tree ↾ inputs`, and the declared allowlisted environment (or carry explicit `ttl_ms` when observing external temporal state).
- **H4 (Operator Host Authority):** Only the human operator $\mathcal{H}$ controls trusted host credentials, outside-box `tally seal` invocation, and CI branch protection (`tally verify`).

---

## 3. Formal Algebra & Axioms (`M1–M3`, `W1–W7`)

### 3.1 Core Objects

- **World Snapshot ($W \in \mathcal{W}$):** $W = (\text{head\_oid}, \Delta_{\text{dirty}})$ mapping relative paths $p \in \text{Path}$ to `Option<(BlobOid, ByteSlice)>`, with slice projection $W \upharpoonright S$.
- **Witness Pin ($\pi \in \Pi$):**
  $$\pi ::= \mathsf{CodePin}(\text{commit}, \text{path}, \text{line\_span}, \text{blob\_sha}, \text{span\_sha}) \mid \mathsf{TreePin}(\text{commit}, \text{scope\_globs}, \text{tree\_scope\_sha}) \mid \mathsf{RecordPin}(\text{id}, \text{blob\_sha}) \mid \mathsf{BlobPin}(\text{uri}, \text{sha256})$$
  Pure total evaluation: $\mathsf{witness}(\pi, W) \in \{\mathsf{Fresh},\ \mathsf{Moved}(\text{Loc}'),\ \mathsf{Changed},\ \mathsf{Gone},\ \mathsf{Unknown}(\text{Reason})\}$, where $\mathsf{Moved}(\text{Loc}')$ holds iff `blob_sha` changed or path renamed **and** `span_sha` occurs uniquely in $W$.
- **Epistemic Grade Semilattice ($(\mathsf{Grade}, \le)$):**
  $$\mathsf{Reported}(\text{agent}) < \mathsf{Attested}(\text{human}, \text{reason}) < \mathsf{Verified}(\text{gate\_id}, \text{receipt\_sha})$$
- **Accounted Kleene-3 Verdict ($\mathsf{Verdict}_U$):**
  $\mathsf{Tri} ::= \mathsf{No} \mid \mathsf{Unknown} \mid \mathsf{Yes}$ with Kleene conjunction $\wedge_K$, paired with $\mathsf{Acct} = (\text{judged}: \mathbb{N},\ \text{declared\_out}: \mathbb{N},\ \text{remainder}: \mathbb{N})$.
  $$\forall_U(A, \{t_i\}) = \mathsf{Yes} \iff A.\text{remainder} = 0 \land A.\text{judged} > 0 \land \forall i,\ t_i = \mathsf{Yes}$$
  Any $t_i = \mathsf{No}$ yields $\mathsf{No}$ regardless of `remainder`.
- **Typed Pipe Carriers ($\tau_{\text{tally}}$, Collet $\mathcal{B}_2$-compatible):**
  $$\tau_{\text{tally}} ::= \text{Rec}\langle\text{Claim}\rangle \mid \text{Rec}\langle\text{Drift}\rangle \mid \text{Rec}\langle\text{RunState}\rangle \mid \text{Rec}\langle\text{GateStanding}\rangle \mid \text{Rec}\langle\text{Provenance}\rangle \mid \text{Packet}_{\le B} \mid \text{Loc} \mid \text{CandidateTree}$$

### 3.2 Meta-Axioms (`M1–M3`)

- **M1 (Completeness at $k \le 3$):** Every daily workflow $t \in \mathcal{B}_{\text{tally}}$ (`docs/basis/tasks.toml`) factors in $r \le 3$ typed stages across `tally` $\cup$ Collet $\cup$ `strop` $\cup$ Borrowed Giants without `jq` envelope-unpacking glue, enforced mechanically by `tests/basis.rs` BFS reachability + Tier-1 irredundancy.
- **M2 (CRUD & C1–C5 Surface Closure):** Every durable sort in $\mathcal{K}$ supports Construct, Observe (`--jsonl`), Update/Supersede, and Drop/GC (`tally gc`); machine pipes obey **C1 (Zero-Scraping)**, human handoffs obey **C2 (Zero-Retyping)** via `collet.loc.v1`, hooks run in $< 15\text{ ms}$ warm (**C3**), CLI flags compose cleanly without side-effect traps (**C4**), and structured outputs are locked by `#[tauten::persisted]` (**C5**).
- **M3 (Faithfulness):** Lean 4 proofs execute directly over Charon/Aeneas-extracted `tally-kernel` Rust (`effects = []`), modeling refusal, truncation, partial-scan remainder, and stale/crash states faithfully—zero hand-mirrored shadow models.

### 3.3 Minimal Orthogonal Domain Axioms (`W1–W7`)

- **W1 — Epistemic Grounding & Anti-Rot Determinism:** Every `Accepted` Decision, `Verified`/`Attested` Finding, and `Receipt` carries a non-empty witness set $\Pi \neq \varnothing$. For any $W_1, W_2$:
  $$(W_1 \upharpoonright \text{scope}(\pi) \neq W_2 \upharpoonright \text{scope}(\pi)) \implies \mathsf{witness}(\pi, W_2) \neq \mathsf{Fresh}$$
  No claim or receipt with any non-`Fresh` witness evaluates to `Standing::Satisfied` or `Epistemic::Current` without re-verification (`tally gate run`) or explicit human re-adoption (`repin --by human --reason`).

- **W2 — Epistemic Stratification & Anti-Laundering:** For every sequence of unverified agent operations $ops_{\text{agent}}$ with zero host gate executions and zero authenticated human attestations:
  $$\mathsf{settled}(\mathsf{apply}(ops_{\text{agent}}, \mathcal{K}), W) = \mathsf{settled}(\mathcal{K}, W)$$
  Model-authored prose ($\mathsf{Reported}$) remains visible as labelled notes/hypotheses, never promoted to $\mathsf{Attested}$ or $\mathsf{Verified}$, and never alters `.tally/gates/` or policy pins (`pin_moved_denies`).

- **W3 — Accounted-Universe Kleene Soundness (Law U & Negative Controls):** No universal obligation (`all gates met`, `0 stale citations`, `all controls refused`) evaluates to $\mathsf{Yes}$ unless `remainder == 0` and every declared negative control exited non-zero (`Refused`). $\mathsf{Unknown}$ never admits (`admits(Unknown) = false`).

- **W4 — Commutative Git Semilattice & Lock-Free Reader Equivalence:** For any two concurrent sessions producing event sets $E_1, E_2$ in distinct worktrees, Git union $E_1 \cup E_2$ is conflict-free (`id_of(path)` path-determined) and fold evaluation is commutative:
  $$\mathsf{fold}(E_1 \cup E_2, W) = \mathsf{fold}(E_2 \cup E_1, W)$$
  For every read query $q$, $\mathsf{eval\_overlay}(I(\text{HEAD}), \Delta_{\text{dirty}}, q) = \mathsf{eval\_full\_rebuild}(W, q)$ while performing **zero filesystem writes or exclusive locks**.

- **W5 — Non-Bypassable Two-Membrane Guardrail Closure:**
  - *Execution Membrane (`tally box -- <cmd>`):* Untrusted processes execute with `.git` and `.tally/` read-only, host credentials unmounted, seccomp-BPF active, and network egress restricted to explicitly granted scopes (default: unshared/none).
  - *Promotion Membrane (`tally seal` / `tally verify`):* Advancing target ref $R \to C_{\text{new}}$ succeeds **iff** $\forall g \in \mathsf{owed}(\Delta(R, C_{\text{new}}))$: $\exists r \in \text{Receipts}(\mathcal{K})$ with $\mathsf{standing}(g, r, \text{Tree}(C_{\text{new}})) \in g.\text{accept}$ and matching policy digest.

- **W6 — Budget-Monotone Context Projection Soundness ($\pi_W$):** For any byte budget $B$, `tally packet --budget B` produces $P = \pi_W(\mathcal{K}, W, B)$ such that: (a) $|P| \le B$; (b) every item carries its live witness status at $W$; (c) required obligations (active goal, owed/failed gates, stale premises, refuted negative findings in scope) strictly dominate optional background rows; if required rows exceed $B$, `packet.complete = false` and `packet.omitted_required > 0` (never silent truncation).

- **W7 — Constant-Complement Candidate Reversibility & Bidirectional Provenance:** Executing an agent session in candidate worktree $W_{\text{cand}}$ from baseline $W_0$ preserves $W_0$ bit-identically (`abort` leaves zero residue). Upon `tally seal`, every changed hunk $h$ in $C_{\text{new}}$ is bound to `(run_id, cited_decisions, verified_receipts, content_sha256)`, so `tally why path:line` recovers justification across subsequent edits, rebases, or cherry-picks (`Current | MovedByContent | MovedByHop`), and emits `Unrecorded` when unsealed.

---

## 4. Mandatory Degenerate-Tool Stress Tests

Every axiom rules out a real broken design—zero tautological mirrors:

| # | Degenerate / Broken Implementation | Real-World Failure Mode | Exact Axiom Violated |
| :--- | :--- | :--- | :--- |
| 1 | Wrapping `--jsonl` answers in `{"tally":1, "rows":[...]}` with dynamic `extra` map | Breaks `tally stale --jsonl \| stride pick --jsonl` ($k=4$ via `jq -c '.rows[]'`) and evades `TAU-P001`. | **M1 ($k \le 3$) & M2 (C5)** |
| 2 | Plain Markdown ADRs / `MEMORY.md` referencing file names with no blob/span digest | `src/auth.rs` is rewritten; the note remains "valid" and misleads every future session. | **W1 (Anti-Rot)** |
| 3 | Multi-session LLM "auto-memory" where Agent B promotes Agent A's summary into canonical truth | Hallucinated invariant becomes permanent "verified truth" across sessions. | **W2 (Anti-Laundering)** |
| 4 | Gate `rg "old_api" src/ && exit 1 \|\| exit 0` with typo `old_aip`, or search truncated at 100 files | Exits `0` vacuously or certifies `"none"` on a partial universe. | **W3 (Law U & Controls)** |
| 5 | Reader acquiring SQLite write lock to refresh index before answering a hook | Parallel subagents stall and time out under lock contention. | **W4 (Read-Never-Writes) & M2 (C3)** |
| 6 | Prompt-only rules or advisory Claude hooks without OS `box` + host `seal`/`verify` | Agent runs `python3 -c` or `git commit --no-verify`, bypassing hooks completely. | **W5 (Two-Membrane Closure)** |
| 7 | Truncating handover output with `head -n 40` on compaction | Silently drops the 3rd owed gate warning on line 41. | **W6 (Budget-Monotone Integrity)** |
| 8 | Letting an agent mutate the user's primary dirty working tree without baseline $W_0$ | Aborting a bad multi-file agent experiment clobbers pre-existing user edits. | **W7 (Candidate Reversibility)** |

---

## 5. Ownership Ladder (`Own / Present / Bridge / Borrow / Permanent Exclusions`)

| Rung | Capability | Owner | Rationale |
| :--- | :--- | :--- | :--- |
| **4. OWN** *(~18k prod SLOC)* | Witness pin/staleness kernel; closed 4-sort Git epistemic ledger; lock-free overlay SQLite FTS5/trigram index; scope-pinned mechanical gate runner + negative controls + cross-worktree receipt reuse; budgeted packet projector $\pi_W$; OS `box`, host `seal`/`verify`, rebase-surviving `why path:line`, unified `gc`. | **`tally`** (5-ring Rust workspace, zero `"net"`) | Occupies the single empty physical slot on the workstation: Git-shared, anti-rot epistemic continuity + unforgeable mechanical gatekeeping across *any* coding agent. |
| **3. PRESENT** | Diff/packet/JSONL viewing, interactive fuzzy picking, zero-retype editor jumps to `@path:line:col`. | **Collet `seam`**, **`stride pick`**, **`strop`** | Emit `Stream<Rec<s>>` (`--jsonl`) and `collet.loc.v1` (`--locs`). Never build a TUI in `tally`. |
| **2. BRIDGE** *(< 1,000 SLOC)* | Session-start packet injection, fast inline pre-tool guards, pre-compact/stop draft hooks, Git `pre-commit` / CI verification, `tally doctor`. | **`tally hook`** (`claude`, `pi`, `agy`, standalone harness, `git`) | Brings instant continuity to every agent while keeping enforcement at `box` + `seal`/`verify`. |
| **1. BORROW** | Interactive LLM chat loops/OAuth/SSE; ad-hoc SQL/counting/transitive queries; code architecture/effect verification; PTY command-output recall; search/replace/HTTP/watch. | **`agy`/`claude`/`pi`/standalone harness**, **`duckdb`**, **`tauten`**, **Collet `reel`**, **`rg`/`fd`/`sd`/`xh`/`watchexec`** | Never duplicate frontier chat UIs or invent a custom query/Alloy DSL when `duckdb` executes `WITH RECURSIVE` over `tally list --jsonl` in milliseconds. |
| **0. PERMANENT EXCLUSIONS** | Chat TUI, provider APIs/OAuth/SSE, Starlark guest scripting, CMDB/asset ontologies, `.vocab` Alloy DSL, prose-rule checklists, built-in Vale, flow-enforcement DSLs, web crawlers. | **Excluded forever** | Enforced by Iron Law 2, `tauten.v2.toml` (zero `"net"`), and `tests/basis.rs` irredundancy. |

---

## 6. Executable Completeness Basis ($\mathcal{B}_{\text{tally}}$, `T01–T24`)

Stage rule (Collet $\mathcal{B}_2$): every invoked domain process (including `jq`, `awk`, `cut`, `sed`) counts as `+1` stage; zero-fork shell glue (`__collet_edit_loc`, `xargs -r`) adds `0`. All 24 tasks require $k \le 3$ and closures **C1–C5**.

| ID | Daily Human + Agent Engineering Workflow | Typed Morphism (`start -> goal`, $k \le 3$) | Target Milestone |
| :--- | :--- | :--- | :---: |
| **T01** | Cold-start session: emit bounded ($\le B$ bytes) handover packet (goal, owed gates, stale pins, negative findings) for any agent | `RepoPin -> Packet` ($k=1$, W6) | **M4** |
| **T02** | Context-compaction recovery: re-inject required state without silently dropping owed obligations | `RunRef -> Packet` ($k=1$, W6) | **M4** |
| **T03** | Cross-harness handoff: start task in `agy`, checkpoint, resume seamlessly in `claude` or `pi` on another clone | `WorktreeState -> SyncedRunState` ($k=2$, W4) | **M3/M4** |
| **T04** | Record an architectural decision pinned to exact `path@commit#L1-L2` spans | `DecisionDraft -> Rec<Claim>` ($k=1$, W1) | **M3** |
| **T05** | Record **negative knowledge** ("tried X, failed because Y") pinned to failing test/code so future agents don't retry X | `FindingDraft -> Rec<Claim>` ($k=1$, W2) | **M3** |
| **T06** | Pin recent terminal failure output from Collet `reel` directly as a finding witness without re-running | `Session -> Rec<Claim>` (`reel out -1 \| tally cite --stdin`, $k=2$) | **M3** |
| **T07** | Detect every decision/finding whose cited code changed, distinguishing moved-unchanged spans from altered bytes | `RepoPin -> Stream<Rec<Drift>>` ($k=1$, W1) | **M3** |
| **T08** | Interactively review stale citations and jump straight to offending `path:line:col` in `strop` (zero retyping) | `RepoPin -> EditorSession` (`tally stale --locs \| seam --locate=nul \| __collet_edit_loc`, $k=2$) | **M3** |
| **T09** | Answer "why does `src/foo.rs:88` exist?" across rebases/amendments (blame + hunk sha + decision + receipts) | `Loc -> Stream<Rec<Provenance>>` ($k=1$, W7) | **M5** |
| **T10** | Impact check before editing `src/foo.rs`: list all accepted decisions, invariants, and owed gates covering `src/foo.rs` | `PathRef -> Stream<Rec<Claim>>` ($k=1$, W1) | **M3** |
| **T11** | Fuzzy-pick an open run or decision in `stride pick` and inspect its details in `seam` without `jq` | `RepoPin -> StyledView` (`tally run list --open --jsonl \| stride pick --jsonl \| seam`, $k=3$) | **M3** |
| **T12** | Fast typo-tolerant + BM25 lexical search over all decisions & findings under parallel multi-agent load (zero lock stall) | `Query -> Stream<Rec<Claim>>` ($k=1$, W4) | **M3** |
| **T13** | Run a mechanical gate over a path scope and record an unforgeable content-pinned receipt | `GateId -> Rec<GateStanding>` ($k=1$, W3) | **M4** |
| **T14** | Verify gate sensitivity against planted negative controls (refusing vacuous `exit 0` checkers) natively | `GateId -> Rec<GateStanding>` ($k=1$, W3) | **M4** |
| **T15** | Reuse passing gate receipts across sibling worktrees / disjoint parallel subagent merges when scope bytes match | `MergedTree -> Stream<Rec<GateStanding>>` ($k=1$, W1) | **M4** |
| **T16** | Execute *any* foreign coding agent (`claude`, `pi`, `agy`, script) in an OS sandbox where `.git` and `.tally/` are RO | `AgentCmd -> CandidateTree` (`tally box -- claude`, $k=1$, W5) | **M5** |
| **T17** | Preview candidate diff in `seam`, selectively stage or abort cleanly back to baseline $W_0$ | `CandidateTree -> PatchView` (`git diff \| seam`, $k=2$, W7) | **M5** |
| **T18** | Atomically seal a commit on the host: refuse if any diff-owed gate is stale/unmet, record hunk provenance, update ref | `CandidateTree -> SealedCommit` (`tally seal`, $k=1$, W5+W7) | **M5** |
| **T19** | Independent zero-trust CI / clean-clone verification: re-verify owed gates and receipts against operator policy commit | `CommitRange -> VerifyVerdict` (`tally verify`, $k=1$, W5) | **M5** |
| **T20** | Prevent epistemic laundering: model-written findings cannot satisfy settled requirements without gate pass or human `--by` | `RunEvents -> VerifyVerdict` ($k=1$, W2) | **M4** |
| **T21** | Conflict-free Git merge of two concurrent runs/worktrees modifying memory and receipts on two machines | `(CloneA, CloneB) -> MergedLedger` ($k=2$, W4) | **M3** |
| **T22** | Explicit human attestation/waiver on the record with mandatory reason, visible in every downstream audit | `ObligationRef -> Rec<GateStanding>` ($k=1$, W2) | **M4** |
| **T23** | Ad-hoc analytical/graph/counting query over project memory & receipts via `duckdb` (zero custom query DSL) | `RepoPin -> Stream<Rec<Row>>` (`tally list --jsonl \| duckdb`, $k=2$) | **M3** |
| **T24** | Full CRUD lifecycle & garbage collection of closed/abandoned runs, scratch drafts, and old index generations | `RepoPin -> ReclaimedState` (`tally gc`, $k=1$, M2) | **M5** |

### `tests/basis.rs` Irredundancy Contract (Landed in M1)

`tests/basis.rs` embeds `docs/basis/tools.toml` and `docs/basis/tasks.toml` via `include_str!` (remaining 100% `effects = []`) and enforces:
1. **Zero untyped carriers:** Rejects `"None"`, `"Any"`, `"SchemaJSON"`, or `""`.
2. **Real shortest-path BFS reachability:** Checks every task `T01–T24` at each milestone boundary (`M1` $\to$ `M5`) against `max_k = 3` and closure filters (`!scrapes_structured_prose && !requires_retype && !violates_c4`), plus validates the declared witness path.
3. **Tier-1 Irredundancy:** Removes each owned `tally` operator family / subcommand group and proves that at least one task in `T01–T24` becomes unreachable within $k \le 3$. Any redundant command or sort fails CI.
