# RFC 1: Tally Mathematical Model ($\mathcal{M}_{\text{tally}}$), Multi-PR Adversary Transition System, Five Universal Primitives & `T01–T33` Completeness Basis

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Scope:** Physical substrates, low-friction two-tier operational model, principals & base-anchored trust roots ($\mathcal{R}_{\text{trust}}(C_{\text{base}})$, bootstrap/rotation/revocation), adversaries (`A1–A9`), multi-PR adversary transition system ($\mathcal{T}_{\text{adv}}$), host assumptions (`H1–H5`), meta-axioms (`M1–M3`), domain axioms (`W1–W8`), the Five Universal Primitives ($\Pi,\ \mathcal{K},\ \mathsf{Admit},\ \mathcal{R},\ I(\text{HEAD:.tally})\oplus\Delta_{\text{dirty}}/\pi_W$), curation & scale mechanics, degenerate-tool stress tests, ownership ladder, 14 orthogonal CLI commands, and the de-circularized 33-task Executable Completeness Basis (`T01–T33`).

---

## 1. Mathematical Identity

> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — keeping daily local agent work and shims zero-friction (zero signing prompts!), binding open-schema judgments, negative refutations, and hermetic receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing zero-trust boundary admission across mutation, commit sealing, and merge verification.**

The physical metaphor is the medieval **split tally stick**: a notched record split lengthwise into **stock** and **foil** so neither party could alter an entry without failing to match the other half. In `tally`, every durable epistemic judgment and verification receipt is notched to content-addressed witness pins ($\Pi$) in the verifiable world ($\mathcal{W}$) and evaluated against explicit trust roots ($\mathcal{R}_{\text{trust}}(C_{\text{base}})$) anchored at the base commit.

---

## 2. Physical Substrates, Low-Friction Two-Tier Trust, Multi-PR Adversary System & Host Assumptions

### 2.1 Five Physical Substrates, Operational Tiers & Trust-Root Lifecycle

We partition the human + stochastic coding-agent engineering world strictly by OS isolation boundaries, cryptographic signing authority, persistence lifetimes, and operational friction:

```text
  Human Operator (H)  <--- SSH/GPG hardware or passphrase key via ssh-agent/TTY (ZERO plaintext keys on disk!) ---> $EDITOR / seam / stride
         |                                                                                                              ^
         | Rare detached Operator sigs ONLY for Plane-B policy diffs, Plane-A compaction, HumanAttested & BreakGlass    | Stream<Rec<s>> / Loc
         v                                                                                                              |
  +---------------------------------------------------------------------------------------------------------------------+---------------+
  |  SUBSTRATE 1: Untrusted Stochastic Agent Loop (Principal::AgentUntrusted: agy, claude, pi, local Go shims)                          |
  |  Stateless per call P(y | x_<=W); finite window W; hallucination rate eps > 0; direct interval reads vs delegated child summaries.  |
  +--------------------------+------------------------------------------------------------------------------------------^---------------+
                             | Daily work (ZERO crypto prompts!): edits, local runs, $TALLY_OUTBOX Reported drafts      | Projection pi_W
                             v                                                                                          | (<= B, per-run ack)
  ===========================+==========================================================================================+================
   SUBSTRATE 5 (G):          |  MEMBRANE 1 -- Allowlist OS Containment (tally box: --tmpfs /, RO .git pointer & .tally, O_NOFOLLOW outbox)
   Two-Membrane              +------------------------------------------------------------------------------------------+
   Trust Boundary            |  MEMBRANE 2 -- Trailer-Only Host Seal & Keyless/Detached-Sig Timeless Verify (is_ancestor, Plane-B guard,
                             |  Plane-A monotonicity, default keyless --exec over single mounted closure M; !box hooks = <15ms hygiene)
  ===========================+==========================================================================================+================
                             v                                                                                          |
  +---------------------------------------------------------+     Closed Pin Algebra Pi (TimelessVerify | LiveAt)       |
  |  SUBSTRATE 3: Verifiable Ground-Truth World (W)         |<----------------------------------------------------------+---------------+
  |  * Local + Mounted Repo Git ODBs (GIT_NO_LAZY_FETCH=1)  |     (Slice | Tree | Record | Blob | Product)              |               |
  |  * Candidate Tree W_cand + Baseline W_0                 |---- Hermetic bwrap Verifiers (ONE mounted set M RO) ------+-> Unified     |
  |  * Content-Addressed Toolchain Closures (no net)        |     (input_digest = hash(tree|M, toolchain, gate_toml))   |   Mechanical  |
  +---------------------------------------------------------+                                                           |   Receipts    |
                                                                 +------------------------------------------------------+---------------+
                                                                 |  SUBSTRATE 4: Two-Plane Git Ledger (.tally/) & Local State
                                                                 |  * Plane A (Grow-Only Content-Addressed): .tally/blobs/sha256/,
                                                                 |    records/<kind>/<slug>-<sha12>.md, events/<ts>-<sha12>.json,
                                                                 |    runs/<ym>/<run_id>/<seq>-<kind>-<sha12>.json + commit trailers
                                                                 |  * Plane B (Operator(base)-Protected Policy): config/schema/trust/gates
                                                                 |  * Local Derived (.git/tally/): index-<head_tally_tree_sha>.sqlite, drafts
                                                                 |  * Non-Git XDG: stdout/stderr spool, O_APPEND telemetry, witness traces
                                                                 +----------------------------------------------------------------------
```

#### Two Clean, Low-Friction Operational Tiers
1. **Tier 1 — Local Daily Work (Zero Signing Keys, Zero Prompts):**
   Local `tally record`, `tally ingest`, `tally stale`, `tally find`, `tally impact`, `tally run`, `tally witness`, `tally packet`, `tally gate run`, `tally seal`, `tally hook`, and external work shims (`bb-adapter`, `gdocs-readback`, Claude Code hooks) require **zero cryptographic signing keys and zero YubiKey/passphrase prompts**.
2. **Tier 2 — Merge / CI Gate (`tally verify <base>..<head>`):**
   Default mode is **keyless hermetic CI re-execution (`--exec`)** — zero local signing ceremony required for ordinary code and Plane-A PRs! Cryptographic signatures are required **exclusively** for high-authority policy/history overrides.

#### Ordered Principals & Base-Anchored Trust Roots ($\mathcal{R}_{\text{trust}}(C_{\text{base}})$)
Every action carries an explicit **`Principal`** in a total authority order:
$$\mathsf{AgentUntrusted} < \mathsf{HostSession}(\text{session\_id}) < \mathsf{TrustedVerifier}(\text{key\_id}) < \mathsf{Operator}(\text{key\_id})$$

A repository's **`TrustRoot` ($\mathcal{R}_{\text{trust}}(C_{\text{base}})$)** and **`Policy` ($\mathsf{policy}(C_{\text{base}})$)** are loaded strictly from Plane B (`.tally/trust.toml`, `.tally/schema.toml`, `.tally/config.toml`, `.tally/gates/*.toml`) at the verified ancestor base commit $C_{\text{base}}$:
- **`operator_keys`, `historical_operator_keys` & `revoked_operator_keys` (Key-Epoch Chain):**
  - `operator_keys`: Currently **active** offline Ed25519 / OpenSSH `SSHSIG` / GPG public keys authorized to sign **new** Plane-B policy/trust diffs, Plane-A archival compaction diffs, newly added `Modality::HumanAttested` judgments/curation events, and single-tree `BreakGlassWaiver`s. Private keys live strictly in hardware tokens or passphrase-protected `ssh-agent`/GPG keyrings prompting on `/dev/tty` — **never** as unencrypted plaintext files in `$XDG_CONFIG_HOME`!
  - `historical_operator_keys`: Monotonically retained union of active and rotated-out prior-epoch operator keys (`operator_keys ⊆ historical_operator_keys`). Routine honest key rotation removes a retired key from active `operator_keys` while keeping it in `historical_operator_keys` so previously committed `HumanAttested` records **retain `Operator` standing** and can never be retired or superseded by an unsigned `Reported` event after key rotation!
  - `revoked_operator_keys`: Monotonically grow-only set of explicitly compromised/revoked operator keys (`operator_keys ∩ revoked_operator_keys = ∅`). Revoking a compromised key invalidates its `Operator` rank immediately across all historical and new records. Under the rule as written ([charter](../world-charter.md) D4, contested and open) this has two consequences: (a) records the key signed honestly before it leaked drop to `AgentUntrusted` as well, so from then on an **unsigned** event can retire or supersede them; (b) curation events the key signed lose their rank too, so operator records it retired or superseded become active again, including those it retired honestly.
- **`verifier_keys`:** Optional CI runner public keys used only when verifying cached signed receipts (`tally verify --require-signed`) instead of default keyless `--exec`.
- **Bootstrap, Rotation & Revocation:**
  1. *Bootstrap:* The initial commit introducing `.tally/trust.toml` (where `base` has no `.tally/trust.toml`, or at an explicit `--trust-anchor <oid>`) establishes the initial non-empty `operator_keys`, sets `historical_operator_keys = operator_keys`, and `revoked_operator_keys = ∅`.
  2. *Rotation vs. Revocation:* Both are Plane-B diffs to `.tally/trust.toml` carrying a detached signature from **any currently active unrevoked `Operator(base)` key** (`operator_keys(base) \ revoked_operator_keys(base)`, keeping non-empty `operator_keys(head)` to prevent lockout). **Honest rotation** moves an older key out of active `operator_keys` while retaining it in `historical_operator_keys` (so historical `HumanAttested` records stay `Operator`-authenticated, while post-rotation newly added records/Plane-B diffs/compactions cannot use the retired key). **Explicit revocation** appends a compromised key to `revoked_operator_keys`, immediately stripping `Operator` rank from every signature made by that key.

### 2.2 Named Adversaries (`A1–A9`) & Multi-PR Adversary Transition System ($\mathcal{T}_{\text{adv}}$)

| ID | Adversary | Concrete Failure Mode |
| :--- | :--- | :--- |
| **A1** | **Stochastic Hallucination & Unwitnessed Citations** | $\mathcal{L}_{\text{LLM}}$ cites files never read after context compaction or fabricates claims from truncated output. |
| **A2** | **Structural, Coupled, Lifecycle & Cross-Path False-Fresh Rot** | Cited code slices or coupled specs (`ProductPin`) drift or premises are `Superseded`/`Retired`; conversely, deleting `src/auth.rs` falsely matches an identical snippet in `tests/fixtures/`, or `cargo fmt` falsely marks claims `Refuted` (`No`). |
| **A3** | **Epistemic Laundering, Curation Hijacking & Summary Confusion** | An unboxed agent or PR injects unsigned receipts, uses an unauthenticated `Reported` event to `Supersede`/`Retire` an `Operator`-signed `HumanAttested` invariant, or treats a `DelegatedRead` / pre-cut summary as a direct post-cut read. |
| **A4** | **Context Pollution & Ledger-Wide Warning Suppression** | Unbounded logs truncate owed gates, or one run appends a global `AckStale` that hides an un-repinned stale premise from all future cold runs. |
| **A5** | **Multi-PR Policy Takeover, Unpinned Reads & `.git` Confused-Deputy Escape** | PR #1 edits `.tally/trust.toml` or `.tally/gates/` so PR #2 merges unverified code; a gate reads unpinned files outside its `owed` set; or a boxed agent replaces a linked worktree's `.git` pointer (`core.fsmonitor`) or plants symlinks/FIFOs in `$TALLY_OUTBOX`. |
| **A6** | **Multi-Worktree Contention, `CURRENT` Thrashing & Slug/Notes Collisions** | 16 parallel worktrees thrash a shared `CURRENT` pointer, collide on slug-only filenames (`.tally/records/k/foo.md`), or diverge on uncloned custom Git notes refs. |
| **A7** | **Vacuous Verifiers, Brittle Patch Controls & Vacuous Soak Promotion** | A gate exits `0` unconditionally with zero negative controls, uses raw line-number `.patch` controls that break on unrelated edits, or promotes an `Unmatched`-only `Audit` rule. |
| **A8** | **Lazy-Fetch Network Side Effects, Fake SHA Renewal & Retroactive TTL Failure** | Promisor lookups trigger background fetches, a caller fakes digest-only renewal flags without fetching real bytes, or wall-clock `TTL` causes `verify(base, head)` to fail days later. |
| **A9** | **Non-Portable `BlobPin`s, Unauthenticated Plane-A Erasure & ODB Bloat** | XDG-only `BlobPin`s break clones, an adversarial PR deletes historical Plane-A refutations, or raw test stdout/stderr bloats `.git`. |

**Multi-PR Adversary Transition System $\mathcal{T}_{\text{adv}}$ (Bounded Model in [`models/relational/TallyAdversary.als`](../../models/relational/TallyAdversary.als)):**
Across an unbounded sequence of PR merges advancing target branch tip $C_{\text{main}}$, an unboxed/PR adversary may propose arbitrary commit DAGs modifying workspace files, Plane-A files, and Plane-B files, subject only to `H1` and `H4` (inability to forge detached signatures of honest keys in $\mathcal{R}_{\text{trust}}(C_{\text{main}})$). Target tip $C_{\text{main}}$ advances to $C_{\text{head}}$ **iff** `verify(C_main, C_head)` admits:
1. **Ancestry Precondition:** `is_ancestor(base, head)` holds (`tree(head)` is the exact merge tree — zero target-tip divergence).
2. **Built-In Non-Removable Plane-B Guard:** If `tree(head) ↾ PlaneB != tree(base) ↾ PlaneB`, an authenticated `Operator(base)` detached signature over `"tally.plane-b.v1\0" || plane_b_oid(base) || plane_b_oid(head)` (or explicit CI `--allow-policy-change` behind `CODEOWNERS`) is present and `operator_keys(head) != ∅`.
3. **Built-In Plane-A Monotonicity:** `planeA(base) ⊆ planeA(head)` byte-for-byte, unless an authenticated `Operator(base)` detached compaction signature is present.
4. **Single-Closure $M$ Obligation Satisfaction:** Every `Enforce` obligation $g \in \mathsf{policy}(\text{base})$ with `tree(head) ↾ M_g != tree(base) ↾ M_g` is satisfied by hermetic `--exec` or authenticated `TrustedVerifier(base)` / `Operator(base)` detached signature over `input_digest(g, head)` (or single-tree `BreakGlassWaiver`).

The Alloy model checks these guards for histories of at most 4 commits from an arbitrary trust anchor. It covers keys that leak at any step, rotation, revocation, `--allow-policy-change` as the owner's act, the `operator_keys(head) != ∅` condition, `Operator` attestations of obligations and `BreakGlassWaiver`. It shows that the guards do not keep a leaked key out of the policy: an old approval can be replayed ([RFC 5 §4.1](2026-12-31-verification-boundaries-and-formal-models.md), question 3, open). [RFC 5 §4](2026-12-31-verification-boundaries-and-formal-models.md) lists what it does not cover.

### 2.3 Explicit Host Assumptions (`H1–H5`)

- **H1 (Hash Collision Resistance, Detached Ed25519 EUF-CMA & Atomic Rename):** Git ODB digests, SHA-256, and domain-tagged detached Ed25519 / `SSHSIG` signatures are cryptographically sound, and local POSIX `fsync(2)` + `rename(2)` publish files atomically.
- **H2 (Allowlist Linux Namespace & Seccomp Containment):** Unprivileged Linux namespaces (`bwrap --tmpfs /`) and seccomp-BPF enforce allowlist-only root mounts, `--ro-bind` file/directory mounts, and `--unshare-net` (failing closed with `TALLY_E0501` when unavailable).
- **H3 (Single-Closure $M$ Hermetic Verifier Determinism):** Inside `tally`'s hermetic gate sandbox, **only `tree(head) ↾ M_g`** and the content-addressed `toolchain_closure` are mounted read-only, with static TOML `[verifier.env]`, `--unshare-net`, and ephemeral `tmpfs` scratch — ensuring zero unpinned reads outside $M_g$.
- **H4 (Interactive/Isolated Signing Keys & Base Anchor):** `Operator` keys require hardware presence or passphrase unlock via `ssh-agent`/`/dev/tty` (never plaintext key files readable by unboxed agents), optional CI `TrustedVerifier` keys reside solely in isolated CI runners, and CI anchors `verify` at the target branch tip `<base>`.
- **H5 (Atomic `O_APPEND` & `flock`):** Local POSIX `O_APPEND` writes $\le 4096$ bytes (`PIPE_BUF`) to XDG telemetry do not interleave bytes, and `flock(2)` serializes local `tally seal`.

---

## 3. The Five Universal Primitives

### 3.1 Primitive 1 — Closed Pin Algebra ($\Pi$), Same-Path 4-Way `SlicePin` & Honest External Pins

Every witness binding is an inductively constructed term in $\Pi$:
$$\pi ::= \mathsf{SlicePin}(\text{repo}, \text{path}, [b_{\text{lo}}, b_{\text{hi}}), [l_{\text{lo}}, l_{\text{hi}}], h_{\text{blob}}, h_{\text{slice}}) \mid \mathsf{TreePin}(\text{repo}, \text{globs}, h_{\text{tree}}) \mid \mathsf{RecordPin}(\text{id}, h_{\text{blob}}) \mid \mathsf{BlobPin}(\text{uri}, h_{\text{sha256}}, t_{\text{obs}}, \text{ttl}) \mid \mathsf{ProductPin}(\pi_1, \pi_2)$$

1. **Same-Path / Verified-Rename 4-Way `SlicePin` (`Stale != Refuted`, Zero Cross-Path False Freshness):**
   - **`Intact` (`Tri::Yes`):** Target `path` exists and either `sha256(blob') == h_blob` **or** `sha256(blob'[b_lo..b_hi]) == h_slice` (unrelated edits elsewhere in `path` keep `SlicePin` `Intact`!).
   - **`Moved(Loc')` (`Tri::Yes`):** Exact non-empty slice `h_slice` shifted line/byte offset and matches uniquely (`match_count == 1`) **strictly within the same `path` (or within `path'` proven by an exact Git rename `path -> path'`)**.
   - **`Modified` | `AmbiguousDuplicate` (*Stale* $\mapsto$ `Tri::Unknown`, NEVER `Tri::No`):** Target `path` (or verified rename `path'`) still exists, and the slice was edited/reformatted (`match_count == 0`, e.g., `cargo fmt`) or duplicated (`match_count > 1`). Blocks `Enforce` checks fail-closed without falsely marking claims *Refuted*.
   - **`Gone` (*Invalidated* $\mapsto$ `Tri::No`):** Target `path` was deleted without a verified Git rename (even if identical bytes happen to exist in an unrelated fixture or doc!), or a cited record was deleted.
2. **Honest Two-Plane External Pin Semantics & Multi-Repo Purity:**
   - **`EvalMode::TimelessVerify` (`tally verify`, zero `Clock` port):** Evaluates timeless internal repository integrity — checking internal pins and verifying that every committed `BlobPin` payload exists at `.tally/blobs/sha256/<ab>/<h_sha256>.blob`. It makes **zero false claims** about live remote HTTP/Google Docs state.
   - **`EvalMode::LiveAt(t_now)` (`tally stale`, `tally packet`, `tally hook` pre-push):** Evaluates external `BlobPin` `TTL` freshness in the **live advisory / pre-flight plane** (trusted to the degree the operator trusts their local ingest adapter, e.g., `gdocs-readback`, `bb-adapter`, `reel`, `xh`), and evaluates cross-repo pins as a pure function **`eval(K, LocalRepos, t_now)`** over explicit `[repos]` `(alias -> tree_oid)` mappings (`GIT_NO_LAZY_FETCH=1`).
   - **Real-Bytes-Only Renewal:** External `BlobPin` renewal pipes the real bytes into `tally ingest --uri <uri>`, which computes `sha256(stdin)` itself and appends `ConfirmedNotModified` **iff** the computed digest matches (no digest-only renewal flags exists!).
3. **Product Homomorphism:** $\mathsf{eval}(\mathsf{ProductPin}(\pi_1, \pi_2), \text{LocalRepos}, m) = \mathsf{eval}(\pi_1, \text{LocalRepos}, m) \wedge_K \mathsf{eval}(\pi_2, \text{LocalRepos}, m)$.

### 3.2 Primitive 2 — Universal Judgment DAG ($\mathcal{K}$), Unified Receipts, Principal-Ordered Curation & Monotone Kleene Fixpoint

- **Unified Epistemic Judgments & Mechanical Receipts (Zero Dual Split):**
  - Authored open-schema Markdown `Judgment`s carry `Modality ∈ {Reported, Witnessed, HumanAttested}` over user-defined `.tally/schema.toml` `[[kinds]]` and `[[link_types]]`, mandatory `NonEmptySet<SubjectKey>` (`PathPrefix | SymbolSlug`), and `Polarity ∈ {Affirmative, Negative}`.
  - A **`Receipt`** (`.tally/runs/<ym>/<run_id>/<seq>-receipt-<gate>-<sha12>.json`) is the **sole representation** of `Modality::Mechanical` verifier evidence, lowering directly into $\mathcal{K}$ when cited as a premise.
- **Clear `Draft -> Active` Persistence Boundary:**
  - `Draft` records live strictly in mutable local scratch (`.git/tally/drafts/<slug>.md`, outside Git Plane A).
  - Promoting/authoring an `Active` judgment writes an **immutable content-addressed Plane-A file** `.tally/records/<kind>/<slug>-<sha12>.md`.
- **Explicit `principal_authenticated` & Honest Local-Only `Witnessed`:**
  - `HostSession(session_id)` has **no portable cross-clone cryptographic key**: `Witnessed` records represent local-session read conditioning on the originating host, and evaluate honestly as `(AgentUntrusted, Reported)` on any other clone or in clean-clone `tally verify`.
  - Clean-clone `principal_authenticated` holds exclusively for valid detached `Operator` signatures in `historical_operator_keys \ revoked_operator_keys` (`HumanAttested`, with newly added records/events in `head \ base` restricted at `verify` time to active `operator_keys`) and live `--exec` / valid detached `TrustedVerifier(base)` signatures (`Mechanical` `Receipt`).
- **Principal-Ordered Curation (`principal(event) >= principal(target)`):**
  - Any curation delta (`Supersede`, `Retire`, `Repin`, `DemoteToAdvisory`) targeting judgment $J$ is admitted **iff** $\mathsf{effective\_principal}(\text{event}) \ge \mathsf{effective\_principal}(J)$. An unauthenticated `Reported` outbox or PR event can **never** supersede, retire, or demote a `HumanAttested` record!
- **`Superseded` Softens to `Unknown` (*Stale*), `Retired` Maps to `No`:**
  - Join-semilattice `RecordLifecycle`: `Draft < Active < Superseded(NonEmptySet<Id>) < Retired` (or `Retired` absorbing withdrawal), with **`lifecycle_tri(Active) = Yes`**, **`lifecycle_tri(Draft | Superseded(_)) = Unknown`** (*Stale — downstream citations need review/re-pin rather than permanent refutation!*), and **`lifecycle_tri(Retired) = No`**.
- **Simple Monotone Kleene Fixed-Point Iteration (10× Simpler Than SCC stack):**
  - Let $\ell(u) = \mathsf{lifecycle\_tri}(u) \wedge_K v_0(u) \wedge_K \mathsf{eval\_pins}(u)$. In the flat CPO information order ($\mathsf{Unknown} \sqsubseteq_{\text{info}} \mathsf{No}$ and $\mathsf{Unknown} \sqsubseteq_{\text{info}} \mathsf{Yes}$), $\wedge_K$ is monotone.
  - Starting from $x^{(0)}(u) = \mathsf{Unknown}$ for all $u \in V$, synchronous iteration
    $$x^{(t+1)}(u) = \ell(u) \wedge_K \bigwedge_{(u,w) \in E} x^{(t)}(w) \quad (\text{empty } \textstyle\bigwedge_\emptyset = \mathsf{Yes})$$
    converges in at most $|V|$ rounds to the **unique least fixed point** $x^*$ (`kleene_fixpoint_unique_and_order_independent`): `Yes` iff the reachable cone is acyclic and all-`Yes`; `No` iff any reachable node has $\ell(w) = \mathsf{No}$; and `Unknown` on all unrefuted cycles and stale/`Superseded` cones — 100% invariant to vertex/edge ordering with zero index/lowlink SCC stack machinery!
- **Hereditary `is_verified_standing`:**
  $$\mathsf{is\_verified\_standing}(u) \iff x^*(u) = \mathsf{Yes} \;\wedge\; \mathsf{own\_verified}(u) \;\wedge\; \forall (u,w) \in E.\ \mathsf{is\_verified\_standing}(w)$$
  Citing *any* `Reported` or `Witnessed` premise makes downstream standing **advisory**, never `verified`!

### 3.3 Primitive 3 — Unified Boundary Admission ($\mathsf{Admit}$), Single Closure $M$ & Honest Multi-Target `Account`

Every `Obligation` (`.tally/gates/<id>.toml`) declares **ONE single mounted closure `mount_globs` ($M$)** plus a portable **content-addressed `toolchain_closure_digest`** (deleting the 3-way separate scope, input, and exclusion split and host-PATH host-dependent definition digest mismatches):
- **Single Portable Receipt Key:**
  $$\text{input\_digest}(g, T) = \mathsf{sha256}\big(\texttt{"tally.input.v1\textbackslash 0"} \,\|\, \mathsf{tree}(T \upharpoonright M_g) \,\|\, g.\text{toolchain\_closure\_digest} \,\|\, \mathsf{canonical\_bytes}(g)\big)$$
- **Exact Owed Rule:** Obligation $g \in \mathsf{policy}(\text{base})$ is owed on `base..head` **iff** $\mathsf{tree}(\text{head}) \upharpoonright M_g \neq \mathsf{tree}(\text{base}) \upharpoonright M_g$. Inside `bwrap`, **only** `tree(head) ↾ M_g` and the pinned `toolchain_closure` are mounted RO — zero unpinned reads are physically possible!
- **Honest Multi-Target `Account` & Self-Contained Negative Controls:**
  - Drops fake single-command conservation tautologies: `Account { total_targets, judged, remainder }` tracks `judged + remainder == total_targets` strictly across multi-target walks (`stale` across $N$ pins; control runner across $C$ negative controls).
  - Negative controls are expressed as **self-contained control commands (`control_argv`) or isolated synthetic overlays (`overlay_dir`)** inside the gate definition — never brittle `.patch` diffs against moving source lines — requiring $C \ge 1$ (unless `allow_uncontrolled = true`) and every control exiting non-zero.
- **Interval-Containment Witness & Monotone `Cut` Increment:**
  - A `DirectRead` of byte span `[a, b)` on `(repo, path, blob_sha)` at cut $c$ witnesses **every sub-slice `[lo, hi) ⊆ [a, b)`** (so a whole-file read covers every slice in that file!) iff $c \ge \text{current\_cut}$, keeping `DelegatedRead` strictly distinct.
  - `tally witness cut` monotonically increments **`current_cut = current_cut + 1`**.
- **Non-Circular `content_tree_sha` & `BreakGlassWaiver`:**
  - `content_tree_sha = sha256(canonical_tree(tree(head) \ {.tally/runs/**, .tally/events/**}))`, so writing `RunEvent::Seal` or an `Operator(base)`-signed single-tree `BreakGlassWaiver` never alters `content_tree_sha`!

### 3.4 Primitive 4 — Content-Addressed Two-Plane Git Ledger & Total Run Semilattice ($\mathcal{R}$)

- **Plane A (Grow-Only Content-Addressed Set-Union Semilattice — ZERO custom Git notes refs!):**
  - `.tally/blobs/sha256/<ab>/<sha256>.blob` (`BlobPin` snapshots $\le$ `max_blob_bytes` & `-U0` seal hunk tables),
  - `.tally/records/<kind>/<slug>-<sha12>.md` (immutable `Active` judgments, with optional detached `<file>.sig`),
  - `.tally/events/<ts>-<sha12>.json` (`<= 16 KiB` `SnapshotMeta`, `ConfirmedNotModified`, `Retire`, `Repin`, `DemoteToAdvisory`, `BreakGlassWaiver`, with optional detached `.sig`),
  - `.tally/runs/<YYYY-MM>/<run_id>/<seq>-<kind>-<sha12>.json` (`<= 16 KiB` `Open`, `AttachSession`, `Receipt`, per-run `AckStale`, tree-keyed `Seal`, `Abandon`, `Close`).
  - Content hashes in every Plane-A filename eliminate add/add slug collisions across clones; rebase-native commit trailers (`Tally-Run`, `Tally-Hunks-Sha256`, `Tally-Cite`, `Tally-Stands-For`) travel natively with standard `git clone`/`fetch`/`rebase` without custom Git notes refs; and `verify(base, head)` enforces `planeA(base) ⊆ planeA(head)` byte-for-byte.
- **Plane B (`Operator(base)`-Protected Policy):** `.tally/{config,schema,trust}.toml` and `.tally/gates/*.toml`.
- **Total `RunStatus` Join-Semilattice:** `Open < Active < Closed < Abandoned(BTreeSet<ReasonTag>) < Sealed(NonEmptySet<SealTag>)` (`semilattice_join_laws_and_unconditional_abandon`).

### 3.5 Primitive 5 — Tree-Addressed Overlay ($I(\text{HEAD:.tally}) \oplus \Delta_{\text{dirty}}$), Per-Run Projector ($\pi_W$) & Allowlist `tally box`

- **Zero-Pointer Tree-Addressed Overlay:** Opens `.git/tally/indexes/index-<head_tally_tree_sha>.sqlite` with `SQLITE_OPEN_READONLY | SQLITE_OPEN_NOFOLLOW` + $\Delta_{\text{dirty}}$ (`< 15 ms` across 16 worktrees, zero `CURRENT` pointer). Local-only `tally gc` cleans **only** derived `.git/tally/` and `$XDG_STATE_HOME/tally/` caches, never Plane-A Git history.
- **Per-Run Liveness Projector ($\pi_W$):** `Repin`, `Supersede`, and `Retire` resolve drift globally, while **`AckStale(run_id, record_id)`** moves a stale/negative warning from `Required` Tiers 3–4 to `Optional` Tier 5 **strictly for `run_id`**, preserving cold-session visibility in future runs until genuinely re-pinned or retired (`packet_budget_dominance_and_per_run_liveness`).
- **Allowlist `tally box` & Confused-Deputy `.git` Defense:** Starts from empty `--tmpfs /`, mounts ONLY candidate worktree + RO toolchain closure + RO `.tally/` + `--ro-bind` on the linked-worktree `.git` pointer file + writable `$TALLY_OUTBOX`; invokes host `git` strictly with `--git-dir=<trusted_host_gitdir> -c core.fsmonitor=false -c core.hooksPath=/dev/null`; and drains `$TALLY_OUTBOX` with `O_NOFOLLOW` + `S_ISREG` + `16 KiB`/count quotas as `(AgentUntrusted, Reported)`.

---

## 4. Meta-Axioms (`M1–M3`) & Domain Axioms (`W1–W8`)

- **M1 (Completeness, 14-Command Irredundancy & Behavioral E2E Binding at $k \le 3$):** All `33/33` domain-outcome workflows (`T01–T33`) factor in $k \le 3$ typed stages under **C1–C5**, pass 14-command deletion irredundancy (`tests/basis.rs`), and pass 1-to-1 real-binary E2E tests (`tests/e2e_basis.rs`).
- **M2 (CRUD, Local-Only GC, Portable CAS vs XDG Hygiene & C1–C5 Closure):** Full lifecycle transitions; `.tally/blobs/` CAS vs non-Git XDG spool/telemetry/traces; local-only `tally gc`.
- **M3 (Non-Overlapping Formal Faithfulness):** Each failure class is owned by **one** calibrated verifier with **zero Lean/Alloy overlap** ([RFC 5](2026-12-31-verification-boundaries-and-formal-models.md)).
- **W1 (Same-Path 4-Way `SlicePin`, Honest Two-Plane Pins & Monotone Kleene Fixpoint):** Disjoint edits keep `Intact -> Yes`; `Moved -> Yes` holds strictly within the same path or verified Git rename (unrenamed deletion $\mapsto$ `Gone -> No`); edits/duplicates & `Superseded` $\mapsto$ `Unknown` (*Stale*); `Retired` $\mapsto$ `No`; Kleene fixed-point iteration is unique and permutation-invariant.
- **W2 (Ordered Principals, Hereditary Verified Standing & Interval Witness):** `$TALLY_OUTBOX` promotes solely to `(AgentUntrusted, Reported)`; `Witnessed` is local-only; `is_verified_standing` is hereditary; curation enforces `principal(event) >= principal(target)`; `DirectRead([a,b))` witnesses `[lo,hi) ⊆ [a,b)` post-`current_cut + 1`.
- **W3 (Honest Multi-Target `Account`, Self-Contained Controls & Non-Vacuous Soak):** Multi-target `Account` (`judged + remainder == total_targets`) over $N$ pins and $C \ge 1$ self-contained negative controls; 4-state soak rejects vacuous `Unmatched`-only rules.
- **W4 (Content-Addressed Monotone Plane A, Total Semilattices & Tree-SHA Overlay):** Content-addressed Plane-A files merge conflict-freely without custom Git notes refs; `planeA(base) ⊆ planeA(head)` holds unless `Operator(base)`-compacted; `index-<tally_tree_sha>.sqlite` serves `< 15 ms` lock-free reads.
- **W5 (Multi-PR `verify_soundness`, Ancestry, Plane-B Guard & Single Closure $M$):** `verify(base, head)` enforces `is_ancestor(base, head)`, built-in `Operator(base)` detached-signature Plane-B protection, Plane-A monotonicity, and single-mounted-set $M$ obligation satisfaction (`owed <=> tree(head) ↾ M != tree(base) ↾ M`) via keyless `--exec` or detached signatures.
- **W6 (Budget-Monotone Projection $\pi_W$ & Per-Run `AckStale` Liveness):** `used_bytes <= budget_bytes`, `Required` dominates `Optional`, and per-run `AckStale(run_id, record_id)` restores run liveness without hiding unresolved drift from future runs.
- **W7 (Allowlist `tally box`, Confused-Deputy `.git` Defense & Trailer Provenance):** Allowlist root + RO `.git` pointer + `core.fsmonitor=false` + `O_NOFOLLOW` outbox drain preserve $W_0$ and host safety; commit trailers + `.tally/blobs/` hunk manifests power `tally why` without self-hash cycles.
- **W8 (Zero Domain/Harness Nouns & Zero Ambient Network):** Zero domain or Ring 0–2 harness nouns; zero `"net"` authority workspace-wide.

---

## 5. Mandatory Adversary & Degenerate-Tool Stress Tests

| # | Adversary / Degenerate Implementation | Real-World Failure Mode | Exact Guard / Theorem Defeating It |
| :--- | :--- | :--- | :--- |
| 1 | Two-PR attack: PR #1 edits `.tally/trust.toml` or deletes `.tally/gates/`, PR #2 merges unverified code; or `base` is not an ancestor of `head` | Multi-PR policy takeover or target-tip divergence | **W5 (`TallyAdversary.als`: `NoMultiPrTrustRootOrPolicyTakeover`, `TargetTipNeverDivergesFromAncestry`, `verify_soundness_and_ancestry_plane_guards`)** |
| 2 | Unboxed agent steals plaintext key from `$XDG_CONFIG_HOME`, or boxed agent swaps linked-worktree `.git` pointer (`core.fsmonitor`) or drops symlinks in `$TALLY_OUTBOX` | Silent forgery or host command execution on `seal` | **H4 (SSH/GPG hardware/TTY keys only, zero plaintext keys), W7 (`allowlist_box_plan_ro_git_pointer_and_outbox_non_escalation`, `--git-dir` + `core.fsmonitor=false`, `O_NOFOLLOW` + `S_ISREG`)** |
| 3 | PR deletes prior negative refutations, collides on `.tally/records/k/slug.md`, or loses custom Git notes refs across standard `git clone` | Silent history erasure, merge conflicts, or missing provenance | **W4 (`PlaneAGrowOnlyWithoutOperatorCompaction`, `<slug>-<sha12>.md` content-addressed paths, rebase-native `Tally-*` commit trailers)** |
| 4 | `Reported` outbox record supersedes `HumanAttested` invariant, global `AckStale` hides rot forever, or digest-only renewal flags fakes renewal | Authority inversion, silent rot across future sessions, or fake external freshness | **W2/W6 (`hereditary_verified_standing_and_principal_curation_guard`, per-run `AckStale(run_id, record_id)`, real-bytes-piped `tally ingest`)** |
| 5 | Verifier reads an unpinned file outside `scope`, or `verify --require-signed` fails across machines due to host `$PATH` host-dependent definition digest mismatch | Unverified input mutation or broken cross-machine receipts | **W5 (`SingleMountedClosureEnforcesEveryMountedEdit`: ONE mounted set `M` + content-addressed `toolchain_closure_digest` $\implies$ portable `input_digest`)** |
| 6 | Deleting `src/auth.rs` matches an identical snippet in `tests/fixtures/` as `Moved -> Yes`, or `Superseded` root poisons downstream notes with permanent `No` | False-fresh deleted code or false-refuted downstream architecture notes | **W1 (`slice_pin_intact_on_disjoint_edit_and_same_path_move_only`, `Superseded -> Unknown` *Stale*)** |
| 7 | Whole-file read `[0, N)` fails to witness slice `[100, 200)`, or line-number `.patch` control breaks on unrelated edits | Broken authoring ergonomics or brittle control maintenance | **W2 (`direct_witness_interval_containment_and_monotone_cut`), W3 (self-contained `control_argv` / `overlay_dir` controls)** |

---

## 6. Ownership Ladder (`Own / Present / Bridge / Borrow / Permanent Exclusions`)

| Rung | Capability | Owner | Rationale |
| :--- | :--- | :--- | :--- |
| **4. OWN** *(~15k–25k advisory SLOC)* | 5-calculus Ring-0 kernel (14 substantive Lean theorems); content-addressed Plane-A + `Operator(base)`-protected Plane-B ledger; same-path 4-way `SlicePin` & monotone Kleene fixpoint staleness; tree-SHA RO SQLite overlay; single-closure $M$ hermetic `Obligation` runner + self-contained controls + 4-state soak; interval `witness`; per-run liveness `packet`; allowlist `box` (`$TALLY_OUTBOX`), trailer-only `seal`, keyless/detached-sig timeless `verify`, `why`, local-only `gc`. | **`tally`** (5-ring Rust workspace, zero `"net"`) | Occupies the single empty physical slot: low-friction anti-rot epistemic continuity + rock-solid merge boundary verification across *any* coding agent. |
| **3. PRESENT** | Interactive JSONL/diff viewing, fuzzy selection, zero-retype `@path:line:col` editor jumps. | **Collet `seam`**, **`stride pick`**, **`strop`** | Emit `Stream<Rec<s>>` (`--jsonl`) and `collet.loc.v1` (`--locs`). Zero TUI code in `tally`. |
| **2. BRIDGE** *(< 1,000 SLOC)* | Zero-friction `< 15 ms` session packet injection, pre-effect `Mutate`/`Egress` check + `O_APPEND` telemetry, post-effect interval `DirectRead` / local `UnconditionedMutate` sensor, child `DelegatedRead` merge, compaction `current_cut + 1`, `git pre-commit`/`pre-push`, `tally doctor`. | **`tally hook`** (`claude`, `pi`, `agy`, `harness`, `git`) | Translates harness events into domain-agnostic Ring-2 calls while keeping security roots in `box` + `verify`. |
| **1. BORROW** | Interactive LLM chat loops; external artifact readers/shims (`bb-adapter`, `gdocs-readback`, `xh`); ad-hoc SQL & `WITH RECURSIVE` link-graph queries; MIR/HIR & Lean proof checking; PTY output recall. | **`agy`/`claude`/`pi`**, **Go work shims**, **`duckdb`**, **`tauten`**, **Collet `reel`**, **`rg`/`fd`/`sd`/`xh`** | Never duplicate chat UIs, network clients, SSH agents, or SQL engines. |
| **0. PERMANENT EXCLUSIONS** | `tally fact`/`draft`/`flow`, `.tally/sources.toml` crawlers, `DenyCommandPattern`/`wait-loop`/`chat-shape`/`brief-check`, custom Git notes refs, digest-only renewal flags, plaintext key stores, hardcoded domain or Ring-0 harness nouns. | **Excluded forever** | Enforced by Iron Laws 1–3, `tauten.v2.toml` (zero `"net"`), `check_architecture.py`, and `tests/basis.rs`. |

---

## 7. The 14 Orthogonal Commands & De-Circularized `T01–T33` Completeness Basis

### 7.1 The 14 Command Groups
1. `tally init` — Bootstrap `.tally/{config,schema,trust}.toml` and `.tally/gates/`.
2. `tally record` — Construct content-addressed `Active` `Judgment`s (`.tally/records/<kind>/<slug>-<sha12>.md`, `--kind`, `--negative`, `--couple`, `--link`, `--supersedes`, optional detached `--attest` via SSH/GPG `Operator` key; local `Draft` scratch in `.git/tally/drafts/`) or append principal-ordered curation events (`--retire`, `--repin`, `--demote-advisory`) and per-run `--ack`; stages to `$TALLY_OUTBOX` as `Reported` inside `tally box`.
3. `tally find` — Lock-free `< 15 ms` listing, filtering, and FTS5 BM25 + trigram search over `I(HEAD:.tally) ⊕ Δ_dirty` (`--jsonl`, `--locs`).
4. `tally ingest` — Offline content-addressed `BlobPin` capture & real-bytes-piped renewal into portable `.tally/blobs/sha256/` CAS (`reel` / `xh` / Go shim stdin pipes, `--max-bytes`, `--ttl`) — hashes real stdin bytes itself and appends `ConfirmedNotModified` when unchanged.
5. `tally stale` — Same-path/git-rename 4-way `SlicePin` + `ProductPin` + `RecordLifecycle` (`Superseded -> Unknown`, `Retired -> No`) + monotone Kleene fixpoint transitive drift & `--contradictions` evaluation over explicit `LocalRepos` (`GIT_NO_LAZY_FETCH=1`, `--jsonl`, `--locs`).
6. `tally impact` — Pre-mutation/boundary impact lookup (`--boundary mutate|seal|egress`) returning covering `Active`/`Negative` judgments and matching `Obligation`s.
7. `tally run` — Subject-keyed total-semilattice run lifecycle (`open`, `attach`, `checkpoint`, `close`, `abandon`, `list`, `show`) with `<= 16 KiB` content-addressed events and unconditional `abandon`.
8. `tally witness` — Domain-agnostic session trace conditioning (`record`, `merge-child`, `verify`, `cut`, `status`) enforcing interval-containment `[lo, hi) ⊆ [a, b)` post-cut `DirectRead` vs `DelegatedRead` under `current_cut + 1`.
9. `tally gate` — Single-mounted-closure $M$ (`mount_globs` + `toolchain_closure_digest`) hermetic `Obligation` runner (`status`, `run`, `attest`, `waive --break-glass`, `telemetry`, `promote`) with self-contained negative controls, XDG log spool, and optional detached SSH/GPG signing.
10. `tally packet` — Per-run liveness-preserving budget-monotone handover projector $\pi_W$ (`--budget`, `--subject`, `--run`, `--stdin-jsonl`).
11. `tally box` — Membrane 1 allowlist-only OS `bwrap` + seccomp sandbox (`--tmpfs /`, RO `.git` pointer & `.tally`, writable `$TALLY_OUTBOX` drained with `O_NOFOLLOW` + `S_ISREG` strictly as `Reported`).
12. `tally seal` / `tally verify` — Membrane 2 zero-prompt trailer-based commit promotion (`Tally-Run`, `Tally-Hunks-Sha256`, `Tally-Cite` + `.tally/blobs/` hunk CAS) and timeless zero-trust `<base>..<head>` verification (`is_ancestor`, built-in `Operator(base)` Plane-B guard, Plane-A monotonicity, default keyless `--exec` over $M$, zero `Clock` port).
13. `tally why` — Rebase-surviving `path:line` provenance (`Current | MovedByContent | MovedByHop | Unrecorded`) from commit trailers and `.tally/blobs/` hunk tables.
14. `tally hook` / `tally gc` / `tally doctor` — `< 1,000` SLOC zero-friction cooperative harness/Git translators, local-only multi-worktree `.git/tally/` + XDG cache GC, and read-only health/contradiction diagnostics.

### 7.2 De-Circularized Domain-Outcome Basis Catalogue (`T01–T33`, Zero CLI-Flag Circularity, Paired 1-to-1 With `tests/e2e_basis.rs`)

| ID | Domain Engineering Outcome (Tool-Independent Specification) | Domain Carrier Morphism (`start -> goal`) | Witness Realization ($k \le 3$) | Target |
| :--- | :--- | :--- | :--- | :---: |
| **T01** | Bootstrap an open-vocabulary epistemic workspace with trust roots and verify sandbox, ODB, and index readiness | `UninitializedRepo -> VerifiedWorkspace` | `tally init`, `tally doctor` ($k=2$) | **M3/M5** |
| **T02** | Project a byte-bounded ($\le B$) cold-start context summary auto-matched to modified paths or module subjects | `SubjectQuery -> BoundedPacket` | `tally packet --budget 8192` ($k=1$) | **M4** |
| **T03** | Recover accurate owed obligations and drift warnings after context-window truncation without promoting lossy summaries to durable truth | `CompactedSession -> BoundedPacket` | `tally witness cut`, `tally packet` ($k=2$) | **M4** |
| **T04** | Hand off an active subject-scoped work stream across two distinct agent sessions/harnesses without file conflicts | `WorktreeState -> AttachedRunPacket` | `tally run attach`, `tally packet` ($k=2$) | **M3/M4** |
| **T05** | Author an immutable content-addressed user-typed claim bound to an exact source byte slice and typed premise edges | `ClaimDraft -> Rec<Judgment>` | `tally record` ($k=1$) | **M3** |
| **T06** | Persist a refuted dead-end approach bound to a module subject and source slice so future sessions do not retry it | `RefutationDraft -> Rec<Judgment>` | `tally record --negative` ($k=1$) | **M3** |
| **T07** | Capture ephemeral terminal failure output into a portable content-addressed blob and bind a claim without re-executing the failing command | `PtyFailureStream -> Rec<Judgment>` | `reel out -1 \| tally ingest \| tally record --stdin-pin` ($k=3$) | **M3** |
| **T08** | Couple a local implementation slice with an external specification snapshot or sibling-repository contract slice | `(RepoSlice, ExternalBytes) -> Rec<Judgment>` | `tally ingest`, `tally record --couple` ($k=2$) | **M3** |
| **T09** | Renew live freshness of an unchanged external artifact by piping its current bytes and verifying cryptographic digest equality without duplicating CAS blobs or editing citing claims | `ExternalByteStream -> Rec<SnapshotRenewal>` | `<adapter> \| tally ingest --uri <uri>` ($k=2$) | **M3** |
| **T10** | Supersede, retire, repin, or acknowledge an outdated claim (with per-run ack isolation and principal-ordered curation) so packet budgets recover liveness | `CurationAction -> Rec<LedgerState>` | `tally record --supersedes` / `--ack` ($k=1$) | **M3/M4** |
| **T11** | Compute order-independent monotone-fixpoint premise staleness (preserving intact slices under disjoint edits, restricting `Moved` to same-path/git-rename, and distinguishing `Unknown` stale/`Superseded` from `No` `Gone`/`Retired`) across offline mounted repos | `RepoWorld -> Stream<Rec<Drift>>` | `tally stale --jsonl` ($k=1$) | **M3** |
| **T12** | Inspect drifted source bindings interactively and open the exact file, line, and column in `$EDITOR` with zero path retyping | `RepoWorld -> EditorCursorSession` | `tally stale --locs \| seam --locate=nul \| __collet_edit_loc` ($k=2$) | **M3** |
| **T13** | Determine all covering active claims, negative refutations, coupled snapshots, and boundary obligations before mutating or pushing a scope | `TargetScope -> Stream<Rec<Impact>>` | `tally impact --jsonl` ($k=1$) | **M3/M4** |
| **T14** | Execute sub-15ms ranked lexical and substring search over committed + dirty claims across 16 concurrent worktrees with zero lock contention | `LexicalQuery -> Stream<Rec<Judgment>>` | `tally find <q> --jsonl` ($k=1$) | **M3** |
| **T15** | Interactively fuzzy-select an active work stream and project its bounded context packet without intermediate JSON-reshaping glue | `RepoWorld -> BoundedPacket` | `tally run list --active --jsonl \| stride pick --jsonl \| tally packet --stdin-jsonl` ($k=3$) | **M3/M4** |
| **T16** | Run arbitrary relational aggregations and recursive graph queries over user-defined claim kinds and link edges using standard SQL | `RepoWorld -> Stream<Rec<SqlRow>>` | `tally find --jsonl \| duckdb` ($k=2$) | **M3** |
| **T17** | Unconditionally abort and record a failed work stream regardless of failing boundary gates or local hygiene warnings | `WedgedWorkStream -> Rec<RunState>` | `tally run abandon --reason` ($k=1$) | **M3** |
| **T18** | Verify whether a cited source slice is contained within a span `[a, b)` directly read after the latest context cut versus only summarized by a delegated child session | `(SessionTrace, CitedPin) -> Rec<WitnessVerdict>` | `tally witness verify --jsonl` ($k=1$) | **M4** |
| **T19** | Detect an out-of-band shell write to a mutation-guarded scope in cooperative session mode and require remediation before local commit promotion | `PostCommandTreeState -> HygieneState` | `tally hook eval` ($k=1$) | **M4/M5** |
| **T20** | Execute a boundary verifier hermetically over its single mounted closure $M$ and pinned toolchain closure, spilling large logs outside Git while recording a compact unified receipt | `ObligationId -> Rec<GateStanding>` | `tally gate run --jsonl` ($k=1$) | **M4** |
| **T21** | Prove verifier sensitivity against self-contained negative-control invocations/overlays, rejecting uncontrolled or vacuous always-zero verifiers | `ObligationId -> Rec<GateStanding>` | `tally gate run --verify-controls` ($k=1$) | **M4** |
| **T22** | Reuse a valid hermetic receipt across merged branches and machines via portable `input_digest = hash(tree ↾ M, toolchain_closure, gate_toml)` | `MergedRepoTree -> Stream<Rec<GateStanding>>` | `tally gate status --jsonl` ($k=1$) | **M4** |
| **T23** | Enforce non-promotable authority channels, hereditary verified standing, and unconditional prohibitions ($\bot$) against unverified or unhermetic evidence | `CandidateTransition -> AdmissionVerdict` | `tally gate status` / `tally verify` ($k=1$) | **M4** |
| **T24** | Authenticate a Plane-B policy update, operator attestation, or single-tree break-glass waiver using a detached SSH/GPG operator signature | `SignedOperatorIntent -> Rec<GateStanding>` | `tally gate attest` / `waive --break-glass` ($k=1$) | **M4** |
| **T25** | Aggregate non-Git 4-state boundary sensor telemetry and refuse `Audit -> Enforce` promotion until non-vacuous match and error-free soak thresholds hold | `ObligationId -> PromotedPolicy` | `tally gate telemetry`, `tally gate promote` ($k=2$) | **M4/M5** |
| **T26** | Contain an arbitrary untrusted coding agent inside an allowlist-only OS sandbox with RO `.git` pointer, RO `.tally`, and an `O_NOFOLLOW` `Reported`-only staging outbox | `UntrustedAgentCmd -> ContainedCandidate` | `tally box -- <cmd>` ($k=1$) | **M5** |
| **T27** | Review an isolated candidate worktree diff and discard it cleanly to restore the pre-existing working tree bit-identically | `ContainedCandidate -> RestoredBaseline` | `git diff \| seam`, `tally run abandon --drop-worktree` ($k=2$) | **M5** |
| **T28** | Atomically promote a verified candidate tree on the host with parent-tip CAS, portable `.tally/blobs/` hunk provenance, and rebase-native commit trailers (zero signing prompt!) | `ContainedCandidate -> SealedCommit` | `tally seal` ($k=1$) | **M5** |
| **T29** | Enforce pre-egress outbound obligations alongside live pre-flight coupled-contract (`ProductPin` / `BlobPin` TTL & mounted sibling-repo) freshness before push | `LocalPushPreFlight -> EgressVerdict` | `tally stale --fail-on-drift`, `tally verify --boundary egress` ($k=2$) | **M5** |
| **T30** | Perform timeless, zero-trust clean-clone verification of `<base>..<head>` enforcing ancestry, built-in `Operator(base)` Plane-B protection, Plane-A monotonicity, and keyless `--exec` (or detached signatures) over $M$ | `CommitRange -> Stream<Rec<VerifyVerdict>>` | `tally verify <base>..<head> --exec --jsonl` ($k=1$) | **M5** |
| **T31** | Recover the justifying claims, receipts, and run provenance for `path:line` across edits, rebases, amends, and cherry-picks via commit trailers and `.tally/blobs/` hunks | `SourceLineRef -> Stream<Rec<Provenance>>` | `tally why <path>:<line> --jsonl` ($k=1$) | **M5** |
| **T32** | Merge concurrent multi-clone content-addressed claims, supersessions, snapshot renewals, and run receipts via Git with zero Plane-A conflicts and order-independent standing | `(CloneA, CloneB) -> MergedLedger` | `git merge`, `tally verify` ($k=2$) | **M3/M5** |
| **T33** | Reclaim unreachable worktree-unreferenced SQLite index snapshots, dead scratch/outbox sandboxes, and expired XDG spool logs/telemetry without mutating Git Plane-A history | `LocalDerivedCaches -> Stream<Rec<GcAction>>` | `tally gc --jsonl` ($k=1$) | **M5** |

---

## 8. Decommissioning & Simplifying Soundness Repair Map (Zero Stale Leftovers)

| Deleted / Simplified Mechanism | Simpler, Rock-Solid Replacement in $\mathcal{M}_{\text{tally}}$ |
| :--- | :--- |
| Unprotected multi-PR `.tally/trust.toml` / `.tally/gates/` edits & plaintext keys in `$XDG_CONFIG_HOME` | `is_ancestor(base, head)` + built-in `Operator(base)` detached-signature Plane-B guard (via SSH/GPG `ssh-agent`/TTY or `CODEOWNERS` `--allow-policy-change`) + keyless default `--exec` |
| custom Git notes refs custom Git notes ref, slug-only `.tally/records/<kind>/<slug>.md`, & history-pruning GC flags mutating Git Plane A | Rebase-native commit trailers (`Tally-Run`, `Tally-Hunks-Sha256`, `Tally-Cite`), content-addressed `<slug>-<sha12>.md` / `<ts>-<sha12>.json`, Plane-A monotonicity (`planeA(base) ⊆ planeA(head)`), and local-only `tally gc` |
| Unordered curation (`Reported` superseding `HumanAttested`), ledger-wide `AckStale`, & digest-only renewal flags | Principal-ordered curation (`principal(event) >= principal(target)`), per-run `AckStale(run_id, record_id)`, and piping real bytes into `tally ingest` |
| 3-way separate scope, input, and exclusion split, host-PATH host-dependent definition digest, fake single-gate `Account` conservation, & `.patch` negative controls | ONE mounted closure `mount_globs` ($M$) + content-addressed `toolchain_closure_digest` (`owed <=> tree(head) ↾ M != tree(base) ↾ M`), honest multi-target `Account`, and self-contained `control_argv` / `overlay_dir` controls |
| Denylist `tally box` mounts & writable linked-worktree `.git` pointer (`core.fsmonitor`) | Allowlist-only `bwrap --tmpfs /` + `--ro-bind` `.git` pointer + host `--git-dir` & `core.fsmonitor=false` + `O_NOFOLLOW` regular-file `$TALLY_OUTBOX` drain |
| Cross-path `Moved -> Yes` on deleted files, `Superseded -> No`, & dual `Mechanical` Judgment vs Receipt | Same-path / verified-git-rename `Moved -> Yes` (else `Gone -> No`), `Superseded -> Unknown` (*Stale*), unified `Mechanical` `Receipt`, interval `[lo,hi) ⊆ [a,b)` witness, and `current_cut + 1` |
| Iterative SCC stack in Ring 0 (`~450` SLOC) & 25-theorem quota with Lean/Alloy overlap | 25-line **monotone Kleene fixed-point iteration** (`kleene_fixpoint_unique_and_order_independent`), **14 substantive Lean 4 theorems**, and a bounded **Alloy 6 multi-PR adversary model (`TallyAdversary.als`)** |
