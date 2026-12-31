# Executable Completeness Basis ($\mathcal{B}_{\text{tally}}$, `T01–T33`)

`tally` locks out over-indexing and feature creep through a pure compile-time completeness and irredundancy gate (`tests/basis.rs`, `effects = []`) over `docs/basis/tools.toml` and `docs/basis/tasks.toml`.

---

## 1. Stage-Counting & Closure Rules (Collet $\mathcal{B}_2$)

- Every invoked domain tool process (including reshaping glue like `jq`, `awk`, `cut`, `sed`) counts as **+1 stage**.
- Zero-fork shell argument handoffs (`__collet_edit_loc`, `xargs -r`) count as **0 extra stages**.
- All **33 universal workflows (`T01–T33`)** contain **zero domain/org nouns** and must resolve in **$k \le 3$ stages** using only edges obeying **C1–C5**:
  - **C1 (Zero-Scraping):** `Stream<Rec<s>>` JSONL (one `#[tauten::persisted]` JSON object per line, zero outer array envelopes).
  - **C2 (Zero-Retyping):** `collet.loc.v1` (`--locs`) direct handoff into `seam --locate=nul | __collet_edit_loc`.
  - **C3 (Warm Latency):** Lock-free reads and hooks in `< 15 ms` p95.
  - **C4 (Side-Effect Hygiene):** Read verbs take only `FsRead`/`GitRead`/`IndexRead` and perform zero filesystem writes.
  - **C5 (Persisted Wire Schemas):** Every JSONL and on-disk schema locked in `tauten-persisted.lock`.

---

## 2. The 14 Irredundant CLI Command Groups

`tests/basis.rs` removes each of the **14 owned `tally` command groups** one at a time and asserts that $\ge 1$ task in `T01–T33` becomes unreachable within $k \le 3$:

1. **`init`** (`T01`) — Bootstrap `.tally/config.toml`, open `.tally/schema.toml`, and `.tally/gates/`.
2. **`record`** (`T05–T08`, `T10`, `T32`) — Construct, couple (`ProductPin`), supersede, or retire open-schema `Judgment`s (including `--negative`).
3. **`find`** (`T14`, `T16`) — Lock-free `< 15 ms` listing, filtering, and FTS5 BM25 + trigram search (`--jsonl` into `duckdb`/`seam`/`stride`).
4. **`ingest`** (`T07–T09`) — Offline content-addressed `BlobPin` capture (`reel` / stdin pipes) & $O(1)$ SHA-verified `--confirm-unchanged` TTL renewal.
5. **`stale`** (`T11`, `T12`) — 2D `(Structural × Temporal)` + `ProductPin` + cycle-safe transitive citation-DAG staleness across offline promisor ODBs (`--jsonl`, `--locs`).
6. **`impact`** (`T13`) — Pre-mutation and `{Mutate, Seal, Egress}` boundary impact lookup (`--jsonl`, `--locs`).
7. **`run`** (`T04`, `T15`, `T17`, `T27`, `T32`) — Subject-keyed run lifecycle (`open`, `attach`, `checkpoint`, `close`, `abandon`, `list`, `show`) with unconditional `abandon`.
8. **`witness`** (`T03`, `T18`) — Session & `SubagentStop`-merged trace witness verification + `Cut(k)` compaction barrier.
9. **`gate`** (`T20–T25`) — Unified `Obligation` runner, XDG log spool, isolated negative controls, two-level receipt reuse, outside-box `HumanAttested` sign-off, and 4-state soak promotion.
10. **`packet`** (`T02–T04`, `T15`) — Budget-monotone handover context projector $\pi_W$ (`used_bytes <= budget_bytes`, `complete == (omitted_required == 0)`).
11. **`box`** (`T26`, `T27`) — OS `bwrap` + seccomp containment with RO `.git`/`.tally` and reversible candidate worktree $W_{\text{cand}}$.
12. **`seal` / `verify`** (`T23`, `T28–T30`, `T32`) — Atomic `flock` + parent-CAS commit promotion with `-U0` hunk provenance, plus harness-free `--policy-commit` verification across `Seal` & `Egress`.
13. **`why`** (`T31`) — Rebase-surviving `path:line` attribution (`Current | MovedByContent | MovedByHop | Unrecorded`).
14. **`hook` / `gc` / `doctor`** (`T01`, `T19`, `T25`, `T29`, `T33`) — `< 1,000` SLOC harness/Git bridges (`PostToolUse` tainting, `O_APPEND` telemetry), unified `.git/tally` + XDG GC, and read-only health checks.

---

## 3. Summary of the 33 Universal Basis Workflows (`T01–T33`)

- **Bootstrap, Continuity & Compaction (`T01–T04`, `T15`, `T17`):** Open-schema workspace init + `doctor` probe (`T01`), subject-keyed cold-start packet (`T02`), `Cut(k)` compaction recovery without durability laundering (`T03`), cross-harness `AttachSession` handoff (`T04`), `stride pick` $\to$ `tally packet --stdin-jsonl` zero-`jq` pipe (`T15`), unconditional `run abandon` (`T17`).
- **Open-Schema Judgments, `ProductPin` & Offline `ingest` (`T05–T10`):** Span-pinned open-kind judgments & typed `links` (`T05`), `Negative` dead-end refutations (`T06`), Collet `reel` PTY failure `BlobPin` pipe (`T07`), coupled `ProductPin(π1, π2)` (`T08`), $O(1)$ SHA-verified `ConfirmedNotModified` TTL renewal (`T09`), supersession/retirement lineage (`T10`).
- **Transitive Anti-Rot, Lock-Free Search & DuckDB Analytics (`T11–T14`, `T16`):** Offline promisor-safe (`GIT_NO_LAZY_FETCH=1`) 2D + transitive staleness (`T11`), zero-retype `strop` jump via `--locs` (`T12`), boundary-aware `impact` (`T13`), 16-agent zero-`SQLITE_BUSY` FTS5/trigram `find` (`T14`), `duckdb` `WITH RECURSIVE` SQL over open-schema `--jsonl` (`T16`).
- **Unified `Admit`, Trace Witness, Two-Level Gate Reuse & Soak (`T18–T25`):** `SubagentStop`-merged `cited_was_witnessed_in_trace` (`T18`), `PostToolUse` `UnconditionedWrite` dirty-tree tainting (`T19`), `<= 16 KiB` `argv`-pinned receipt + XDG log spool (`T20`), isolated planted negative controls (`T21`), cross-worktree `(SubjectKey)` + `(gate_id, def_digest, pin_sha)` reuse (`T22`), discrete modalities & `accept = ∅` prohibitions (`T23`), outside-box `HumanAttested` sign-off/waiver (`T24`), 4-state XDG `O_APPEND` sensor soak promotion (`T25`).
- **Two-Membrane Enforcement, Provenance & Hygiene (`T26–T33`):** OS `tally box` (`T26`), reversible candidate diff/abort preserving $W_0$ (`T27`), atomic `flock`/CAS `tally seal` (`T28`), `Boundary::Egress` `git pre-push` gate (`T29`), clean-clone `tally verify --policy-commit` (`T30`), rebase-surviving `tally why path:line` (`T31`), conflict-free dual-clone Git merge (`T32`), unified `.git/tally` + XDG `tally gc` (`T33`).

Full typed morphism table: [RFC 1 §7](../rfcs/2026-12-31-model-and-completeness-basis.md).
