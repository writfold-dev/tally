# The Model ($\mathcal{M}_{\text{tally}}$)

> **Tally is a model-free, network-free, Git-native epistemic ledger and capability gatekeeper that binds project decisions, negative findings, and mechanical verification receipts to content-addressed slices of a repository — projecting bounded, anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness) and refusing promotion (`seal`/`verify`) whenever a claim's or gate's witnessed bytes have drifted.**

## The Split-Tally Principle

A medieval split tally stick was notched and split lengthwise into **stock** and **foil**: neither side could modify its half without failing to match the other. In `tally`, every epistemic claim (Decision, Finding, or Verification Receipt) is bound to **content-addressed witness pins** (`CodePin`, `TreePin`, `RecordPin`, `BlobPin`) in the Git world $\mathcal{W}$.

## Five Physical Substrates

1. **Human Engineer ($\mathcal{H}$):** High judgment, low I/O bandwidth, zero retyping (C2), explicit attestation identity.
2. **Stochastic Token Oracle & Commodity Agent Loop ($\mathcal{L}_{\text{LLM}} / \mathcal{A}$):** Stateless conditional token sampler $P(y \mid x_{\le W})$, finite context $W$, $\varepsilon > 0$ hallucination rate (`agy`, `claude`, `pi`, standalone harness).
3. **Verifiable Ground-Truth World ($\mathcal{W}$):** Git Object DAG $\mathcal{O}_{\text{git}}$, live file tree $\mathcal{T}_{\text{fs}}$, deterministic verifiers $\mathcal{V}$ (compilers, tests, Tauten, Lean, TLC).
4. **Durable Epistemic Memory ($\mathcal{K} = \text{Truth} \setminus \mathcal{W}$):** Closed 4-sort Git semilattice (`Decision`, `Finding` [with `Negative`], `Gate`, `Run`) + derived lock-free RO SQLite overlay.
5. **Two-Membrane Capability Boundary ($\mathcal{G}$):**
   - *Membrane 1:* OS kernel containment (`tally box -- <cmd>` via `bwrap` RO-`.git`/RO-`.tally`/seccomp).
   - *Membrane 2:* Deterministic host commit sealing & verification (`tally seal` / `tally verify`).

## Named Adversaries (`A1–A7`) & Host Assumptions (`H1–H4`)

- **A1:** Stochastic hallucination & partial-scan overclaiming ($\forall$ from truncated scans).
- **A2:** Silent epistemic rot (code changes while prose notes stay syntactically valid).
- **A3:** Epistemic laundering (Session 1 hypothesis becomes Session 2 "settled truth").
- **A4:** Context window pollution (verbose dumps/ceremony crowding out owed obligations).
- **A5:** Bypass & TOCTOU drift (`python3 -c`, `git commit --no-verify`, edit between pass & commit).
- **A6:** Multi-agent / multi-worktree collisions & SQLite write-lock contention.
- **A7:** Vacuous verifiers (gate script exiting `0` without testing anything).

**Host Assumptions:** `H1` (Git ODB hash integrity + atomic POSIX `rename`/`fsync`), `H2` (Linux `bwrap` namespaces + seccomp, fail-closed if absent), `H3` (scope-deterministic verifiers), `H4` (operator controls host credentials and outside-box `seal`).

## Axioms (`M1–M3`, `W1–W7`)

- **M1 (Completeness at $k \le 3$):** All 24 workflows in `docs/basis/tasks.toml` factor in $\le 3$ stages without `jq` glue, verified by `tests/basis.rs` BFS + irredundancy.
- **M2 (CRUD & C1–C5 Surface Closure):** Construct/Observe/Update/GC for every sort; Zero-Scraping (C1), Zero-Retyping (C2), `< 15 ms` warm hooks (C3), composable flags (C4), `#[tauten::persisted]` wire schemas (C5).
- **M3 (Faithfulness):** Lean 4 proofs over Charon/Aeneas-extracted `tally-kernel` Rust, faithfully modeling refusals, remainders, truncation, and drift.
- **W1 (Epistemic Grounding & Anti-Rot):** Witnessed byte change invalidates `Fresh`; stale claims/receipts never satisfy standing.
- **W2 (Stratification & Anti-Laundering):** `Reported < Attested < Verified`; unverified agent ops leave `settled` invariant.
- **W3 (Accounted Kleene-3 & Negative Controls):** `∀_U = Yes` iff `remainder == 0`, `judged > 0`, all `Yes`, and every negative control exited non-zero (`controls_refused`).
- **W4 (Commutative Git Semilattice & Lock-Free Overlay):** Path-determined IDs merge cleanly; `eval_overlay(index(HEAD), dirty, q) == eval_full(W, q)` with zero reader writes or write locks.
- **W5 (Non-Bypassable Two-Membrane Closure):** `box` isolates `.git`/`.tally` RO; `seal`/`verify` refuse unless all diff-owed gates are `Yes` against pinned policy.
- **W6 (Budget-Monotone Context Projection $\pi_W$):** `|P| <= B`; required tiers strictly dominate optional rows; overflow sets `complete = false, omitted_required > 0`.
- **W7 (Constant-Complement Reversibility & Bidirectional Provenance):** Candidate worktrees preserve baseline $W_0$ bit-identically; `seal` binds hunk provenance so `why path:line` survives rebases (`Current | MovedByContent | MovedByHop | Unrecorded`).
