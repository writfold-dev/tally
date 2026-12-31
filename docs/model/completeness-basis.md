# Executable Completeness Basis ($\mathcal{B}_{\text{tally}}$, `T01–T33`)

`tally` locks out both feature creep and self-graded specification circularity through a **two-phase completeness and irredundancy gate**:
1. **Static Typed-Morphism BFS & 14-Command Irredundancy (`crates/tally-basis-tests/tests/basis.rs`, `effects = []`):** Verifies over `docs/basis/tools.toml` and `docs/basis/tasks.toml` that all 33 tool-independent domain workflows (`T01–T33`) factor in $k \le 3$ stages under **C1–C5**, with zero untyped carriers, zero domain nouns, zero CLI-flag circularity in task definitions, and 100% deletion irredundancy across all 14 CLI command groups.
2. **1-to-1 Real-Binary Behavioral Binding (`crates/tally/tests/e2e_basis.rs` + `scripts/check_basis_e2e.py`):** Requires every passing task `T01..T33` to have a tagged behavioral E2E test (`// basis: Txx`) running the compiled `tally` binary against real sandboxed repositories and asserting the domain postcondition.

---

## 1. Stage-Counting & Closure Rules (Collet $\mathcal{B}_2$)

- Every invoked domain tool process (including reshaping glue like `jq`, `awk`, `cut`, `sed`) counts as **+1 stage**.
- Zero-fork shell argument handoffs (`__collet_edit_loc`, `xargs -r`) count as **0 extra stages**.
- All **33 domain-outcome workflows (`T01–T33`)** contain **zero domain/org nouns** and resolve in **$k \le 3$ stages** using only edges obeying **C1–C5**:
  - **C1 (Zero-Scraping):** `Stream<Rec<s>>` JSONL (one `#[tauten::persisted]` JSON object per line, zero outer array envelopes).
  - **C2 (Zero-Retyping):** `collet.loc.v1` (`--locs`) direct handoff into `seam --locate=nul | __collet_edit_loc`.
  - **C3 (Warm Latency):** Lock-free reads and cooperative hooks in `< 15 ms` p95 across 16 concurrent worktrees.
  - **C4 (Side-Effect & Clock Hygiene):** Read verbs take only `FsRead`/`GitRead`/`IndexRead` (`+ Clock` for live TTL commands; **zero `Clock` port** on timeless `verify`!) and perform zero repository writes.
  - **C5 (Persisted Wire Schemas):** Every JSONL and on-disk schema locked in `tauten-persisted.lock`.

---

## 2. The 14 Irredundant CLI Command Groups

`tests/basis.rs` removes each of the **14 owned `tally` command groups** one at a time and asserts that $\ge 1$ domain workflow in `T01–T33` becomes unreachable within $k \le 3$:

1. **`init`** (`T01`) — Bootstrap `.tally/{config,schema,trust}.toml` and `.tally/gates/`.
2. **`record`** (`T05–T08`, `T10`, `T32`) — Construct immutable open-schema `Judgment`s (`--negative`, `--couple`, `--supersedes`, `--attest`) or append conflict-free curation deltas (`--retire`, `--repin`, `--ack`, `--demote-advisory`); stages to `$TALLY_OUTBOX` as `Reported` inside `tally box`.
3. **`find`** (`T14`, `T16`) — Lock-free `< 15 ms` listing, filtering, and FTS5 BM25 + trigram search over `I(HEAD:.tally) ⊕ Δ_dirty` (`--jsonl` into `duckdb`/`seam`/`stride`).
4. **`ingest`** (`T07–T09`) — Portable content-addressed `BlobPin` capture into Git-tracked `.tally/blobs/sha256/` CAS (`reel` / stdin pipes) & append-only $O(1)$ SHA-verified `--confirm-unchanged` renewal.
5. **`stale`** (`T11`, `T12`) — 4-way `SlicePin` (`Intact`, `Moved -> Yes`, `Stale -> Unknown`, `Gone -> No`) + `ProductPin` + `RecordLifecycle` + Tarjan SCC order-independent transitive drift & `--contradictions` across offline `GIT_NO_LAZY_FETCH=1` ODBs (`--jsonl`, `--locs`).
6. **`impact`** (`T13`) — Pre-mutation and `{Mutate, Seal, Egress}` boundary impact lookup (`--jsonl`, `--locs`).
7. **`run`** (`T04`, `T15`, `T17`, `T27`, `T32`) — Subject-keyed total-semilattice run lifecycle (`Open < Active < Closed < Abandoned < Sealed`) with unconditional `abandon`.
8. **`witness`** (`T03`, `T18`) — Domain-agnostic session trace conditioning (`DirectRead` post-`ContextCut(k)` vs distinct `DelegatedRead`).
9. **`gate`** (`T20–T25`) — Hermetic `scope ∪ inputs` `Obligation` runner (`env_digest` + `toolchain_digest`), conserved host `Account`, mandatory negative controls, XDG log spool, Ed25519 signing, `Operator`-signed `HumanAttested` / `--break-glass` waivers, and 4-state soak promotion.
10. **`packet`** (`T02–T04`, `T10`, `T15`) — Liveness-preserving budget-monotone handover projector $\pi_W$ (`used_bytes <= budget_bytes`, `complete == (omitted_required == 0)`).
11. **`box`** (`T26`, `T27`) — OS `bwrap` + seccomp containment with RO `.git`/`.tally`, unmounted keys/credentials, reversible $W_{\text{cand}}$, and `$TALLY_OUTBOX` `Reported`-only staging.
12. **`seal` / `verify`** (`T23`, `T28–T30`, `T32`) — Paradox-free commit trailers + `.tally/blobs/` hunk CAS + `refs/tally/seals` promotion, plus timeless zero-trust `verify(base, head)` (`--exec` hermetic or Ed25519 signatures from `TrustRoot(base)`).
13. **`why`** (`T31`) — Rebase-surviving `path:line` attribution (`Current | MovedByContent | MovedByHop | Unrecorded`).
14. **`hook` / `gc` / `doctor`** (`T01`, `T19`, `T25`, `T29`, `T33`) — `< 1,000` SLOC cooperative harness/Git translators, multi-worktree `HEAD:.tally` index + XDG GC, and read-only health/contradiction checks.

---

## 3. Summary of the 33 De-Circularized Domain Workflows (`T01–T33`)

- **Bootstrap, Continuity, Compaction & Curation Liveness (`T01–T04`, `T10`, `T15`, `T17`):** Workspace + trust-root bootstrap & sandbox/index health check (`T01`), subject-matched cold-start packet (`T02`), post-compaction recovery without summary laundering (`T03`), conflict-free multi-session `AttachSession` handoff (`T04`), lineage-preserving supersession & `Repin`/`Ack`/`Retire` packet-budget recovery (`T10`), zero-`jq` `stride pick` $\to$ `packet` pipe (`T15`), unconditional work-stream abort (`T17`).
- **Open-Schema Claims, Portable `.tally/blobs/` `BlobPin` & `ProductPin` (`T05–T09`):** Exact slice-pinned claims & typed links (`T05`), `Negative` dead-end refutations (`T06`), Collet `reel` PTY failure capture into portable `.tally/blobs/` CAS (`T07`), coupled `ProductPin(π1, π2)` (`T08`), conflict-free $O(1)$ SHA-verified `ConfirmedNotModified` renewal (`T09`).
- **4-Way/Tarjan-SCC Anti-Rot, Multi-Worktree Search & SQL Analytics (`T11–T14`, `T16`):** Order-independent Tarjan SCC transitive staleness preserving intact unrelated edits and `Stale (Unknown) != Gone/Superseded (No)` across offline promisor ODBs (`T11`), zero-retype `strop` jump (`T12`), boundary impact lookup (`T13`), 16-worktree zero-`CURRENT` `< 15 ms` FTS5/trigram search (`T14`), `duckdb` SQL & `WITH RECURSIVE` link traversal (`T16`).
- **Hermetic Gates, Post-Cut Witness, Zero-Trust Signatures & Soak (`T18–T25`):** Post-cut `DirectRead` vs `DelegatedRead` verification (`T18`), cooperative local `Mutate` shell-bypass detection (`T19`), hermetic `scope ∪ inputs` verifier execution + conserved host `Account` + XDG log spool (`T20`), mandatory planted negative controls (`T21`), `(def_digest, pin_sha)` cross-branch reuse (`T22`), discrete modalities & `accept = ∅` prohibitions (`T23`), offline `Operator`-signed `HumanAttested` & single-tree `BreakGlassWaiver` (`T24`), 4-state XDG `O_APPEND` soak promotion (`T25`).
- **Two-Membrane Containment, Paradox-Free Seal, Timeless Verify &Provenance (`T26–T33`):** OS `tally box` + `$TALLY_OUTBOX` `Reported`-only staging (`T26`), candidate diff/discard restoring $W_0$ (`T27`), commit-trailer + `.tally/blobs/` hunk CAS + `refs/tally/seals` host `seal` (`T28`), `Boundary::Egress` push gate (`T29`), timeless zero-trust `tally verify <base>..<head>` (`T30`), rebase-surviving `tally why path:line` (`T31`), conflict-free Plane-A dual-clone merge (`T32`), multi-worktree index + XDG `tally gc` (`T33`).

Full domain-carrier table: [RFC 1 §7](../rfcs/2026-12-31-model-and-completeness-basis.md).
