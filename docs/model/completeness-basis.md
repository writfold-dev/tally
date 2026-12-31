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
  - **C4 (Side-Effect & Clock Hygiene):** Read verbs take only `FsRead`/`GitRead`/`IndexRead` (`+ Clock` for live advisory TTL commands; **zero `Clock` port** on timeless `verify`!) and perform zero repository writes.
  - **C5 (Persisted Wire Schemas):** Every JSONL and on-disk schema locked in `tauten-persisted.lock`.

---

## 2. The 14 Irredundant CLI Command Groups

`tests/basis.rs` removes each of the **14 owned `tally` command groups** one at a time and asserts that $\ge 1$ domain workflow in `T01–T33` becomes unreachable within $k \le 3$:

1. **`init`** (`T01`) — Bootstrap `.tally/{config,schema,trust}.toml` and `.tally/gates/`.
2. **`record`** (`T05–T08`, `T10`, `T32`) — Construct content-addressed `Active` `Judgment`s (`.tally/records/<kind>/<slug>-<sha12>.md`, `--negative`, `--couple`, `--supersedes`, optional detached `--attest`; local `Draft` scratch in `.git/tally/drafts/`), principal-ordered curation deltas (`--retire`, `--repin`, `--demote-advisory`), and per-run `--ack`; stages to `$TALLY_OUTBOX` as `Reported` inside `tally box`.
3. **`find`** (`T14`, `T16`) — Lock-free `< 15 ms` listing, filtering, and FTS5 BM25 + trigram search over `I(HEAD:.tally) ⊕ Δ_dirty` (`--jsonl` into `duckdb`/`seam`/`stride`).
4. **`ingest`** (`T07–T09`) — Portable content-addressed `BlobPin` capture & **real-bytes-piped renewal** into Git-tracked `.tally/blobs/sha256/` CAS (`reel` / `xh` / Go shim stdin pipes; hashes stdin itself and appends `ConfirmedNotModified` when digest matches — zero digest-only renewal flags!).
5. **`stale`** (`T11`, `T12`, `T29`) — Same-path/git-rename 4-way `SlicePin` (`Intact`, `Moved -> Yes`, `Stale -> Unknown`, unrenamed deletion `Gone -> No`) + `ProductPin` + `RecordLifecycle` (`Superseded -> Unknown`, `Retired -> No`) + monotone Kleene fixpoint drift & `--contradictions` over explicit `LocalRepos` (`GIT_NO_LAZY_FETCH=1`, `--jsonl`, `--locs`).
6. **`impact`** (`T13`) — Pre-mutation and `{Mutate, Seal, Egress}` boundary impact lookup (`--jsonl`, `--locs`).
7. **`run`** (`T04`, `T15`, `T17`, `T27`, `T32`) — Subject-keyed total-semilattice run lifecycle (`Open < Active < Closed < Abandoned < Sealed`) with unconditional `abandon`.
8. **`witness`** (`T03`, `T18`) — Domain-agnostic session trace conditioning (interval-containment `[lo, hi) ⊆ [a, b)` `DirectRead` post-`current_cut + 1` vs distinct `DelegatedRead`).
9. **`gate`** (`T20–T25`) — Single-mounted-closure $M$ (`mount_globs` + `toolchain_closure_digest`) hermetic `Obligation` runner, self-contained negative controls (`control_argv` / `overlay_dir`), XDG log spool, detached SSH/GPG `Operator` attestations / `--break-glass` waivers, and 4-state soak promotion.
10. **`packet`** (`T02–T04`, `T10`, `T15`) — Per-run `AckStale(run_id, record_id)` liveness-preserving budget-monotone handover projector $\pi_W$.
11. **`box`** (`T26`, `T27`) — Allowlist-only OS `bwrap --tmpfs /` + seccomp containment with `--ro-bind` `.git` pointer & `.tally`, reversible $W_{\text{cand}}$, and `O_NOFOLLOW` `$TALLY_OUTBOX` `Reported`-only drain.
12. **`seal` / `verify`** (`T23`, `T28–T30`, `T32`) — Zero-prompt commit-trailer + `.tally/blobs/` hunk CAS promotion (zero custom Git notes refs!), plus timeless zero-trust `verify <base>..<head>` (`is_ancestor`, built-in `Operator(base)` Plane-B guard, Plane-A monotonicity, default keyless `--exec` over $M$).
13. **`why`** (`T31`) — Rebase-surviving `path:line` attribution (`Current | MovedByContent | MovedByHop | Unrecorded`) via commit trailers and `.tally/blobs/` hunks.
14. **`hook` / `gc` / `doctor`** (`T01`, `T19`, `T25`, `T29`, `T33`) — `< 1,000` SLOC zero-friction cooperative harness/Git translators, local-only multi-worktree `.git/tally/` + XDG cache GC, and read-only health/contradiction checks.

---

## 3. Summary of the 33 De-Circularized Domain Workflows (`T01–T33`)

- **Bootstrap, Continuity, Compaction & Per-Run Curation Liveness (`T01–T04`, `T10`, `T15`, `T17`):** Workspace + trust-root bootstrap & sandbox/index health check (`T01`), subject-matched cold-start packet (`T02`), post-compaction `current_cut + 1` recovery without summary laundering (`T03`), conflict-free multi-session `AttachSession` handoff (`T04`), principal-ordered supersession & per-run `AckStale` packet-budget recovery (`T10`), zero-`jq` `stride pick` $\to$ `packet` pipe (`T15`), unconditional work-stream abort (`T17`).
- **Content-Addressed Claims, Portable `.tally/blobs/` `BlobPin` & `ProductPin` (`T05–T09`):** Exact slice-pinned claims & typed links (`T05`), `Negative` dead-end refutations (`T06`), Collet `reel` PTY failure capture into portable `.tally/blobs/` CAS (`T07`), coupled `ProductPin(π1, π2)` (`T08`), real-bytes-piped `ConfirmedNotModified` renewal (`T09`).
- **Same-Path 4-Way / Monotone-Fixpoint Anti-Rot, Multi-Worktree Search & SQL Analytics (`T11–T14`, `T16`):** Order-independent monotone Kleene fixpoint staleness over explicit `LocalRepos` (`T11`), zero-retype `strop` jump (`T12`), boundary impact lookup (`T13`), 16-worktree zero-`CURRENT` `< 15 ms` FTS5/trigram search (`T14`), `duckdb` SQL & `WITH RECURSIVE` link traversal (`T16`).
- **Single-Closure $M$ Hermetic Gates, Interval Witness, Detached Signatures & Soak (`T18–T25`):** Interval `[lo, hi) ⊆ [a, b)` post-cut `DirectRead` vs `DelegatedRead` verification (`T18`), cooperative local `Mutate` shell-bypass detection (`T19`), single-mount $M$ hermetic execution + XDG log spool (`T20`), self-contained planted negative controls (`T21`), portable `input_digest` cross-branch/machine reuse (`T22`), hereditary verified standing & `accept = ∅` prohibitions (`T23`), detached SSH/GPG `Operator` attestation & single-tree `BreakGlassWaiver` (`T24`), 4-state XDG `O_APPEND` soak promotion (`T25`).
- **Allowlist Containment, Trailer-Only Seal, Keyless Multi-PR Verify & Local GC (`T26–T33`):** Allowlist OS `tally box` + `O_NOFOLLOW` `$TALLY_OUTBOX` (`T26`), candidate diff/discard restoring $W_0$ (`T27`), zero-prompt commit-trailer + `.tally/blobs/` hunk CAS `seal` (`T28`), live pre-flight coupled-contract + outbound egress check (`T29`), timeless multi-PR zero-trust `tally verify <base>..<head>` (`T30`), rebase-surviving `tally why path:line` (`T31`), conflict-free content-addressed Plane-A dual-clone merge (`T32`), local-only `.git/tally/` + XDG `tally gc` (`T33`).

Full domain-carrier table: [RFC 1 §7](../rfcs/2026-12-31-model-and-completeness-basis.md).
