# Executable Completeness Basis ($\mathcal{B}_{\text{tally}}$)

`tally` refuses the feature trap through an executable, compile-time completeness & irredundancy gate (`tests/basis.rs`, `effects = []`) over `docs/basis/tools.toml` and `docs/basis/tasks.toml`.

## Stage-Counting & Closure Rules

- Every invoked domain tool process (including `jq`, `awk`, `cut`, `sed`) counts as **+1 stage**.
- Zero-fork shell argument handoffs (`__collet_edit_loc`, `xargs -r`) count as **0 extra stages**.
- Every workflow `T01–T24` must resolve in **$k \le 3$ stages** using only closure-valid typed morphisms:
  - **C1 (Zero-Scraping):** `Stream<Rec<s>>` JSONL (one schema-locked object per line, zero array envelopes).
  - **C2 (Zero-Retyping):** `collet.loc.v1` (`--locs`) direct handoff into `seam --locate=nul | __collet_edit_loc`.
  - **C3 (Warm Latency):** Lock-free reads/hooks in `< 15 ms`.
  - **C4 (Side-Effect Hygiene):** Read operators perform zero filesystem writes.
  - **C5 (Persisted Wire Schemas):** All JSONL structs locked by `#[tauten::persisted]`.

## Irredundancy Admission Rule (Iron Law 1)

Every proposed command, flag, record sort, or kernel calculus must:
1. Receive explicit owner sign-off (never accept-by-default).
2. Move a real task in `docs/basis/tasks.toml` from `FAIL` $\to$ `PASS` at $k \le 3$.
3. Pass the **irredundancy check**: removing the owned `tally` operator family must cause at least one task in `T01–T24` to fail reachability within $k \le 3$.

## Summary of the 24 Basis Workflows (`T01–T24`)

- **Continuity & Context (`T01–T03`):** Cold-start bounded packet ($\pi_W$), compaction recovery without dropping required obligations, cross-harness (`agy` $\leftrightarrow$ `claude` $\leftrightarrow$ `pi`) handoff.
- **Grounded Epistemic Memory (`T04–T06`):** Span-pinned architectural decisions, explicit `Negative` knowledge findings, Collet `reel` stdin blob-witness piping.
- **Anti-Rot & Provenance Navigation (`T07–T12`, `T23`):** Stale witness detection (`Fresh | Moved | Changed | Gone`), zero-retype `strop` jump (`--locs`), rebase-surviving `why path:line`, pre-edit impact check, `stride pick` + `seam` zero-`jq` flow, lock-free FTS5/trigram search, `duckdb` analytical SQL over `--jsonl`.
- **Mechanical Verification & Anti-Laundering (`T13–T15`, `T20`, `T22`):** Scope-pinned gate execution, native negative controls (`controls_refused`), cross-worktree scope-digest receipt reuse, anti-laundering enforcement, signed human attestation/waiver.
- **Two-Membrane Enforcement & Lifecycle (`T16–T19`, `T21`, `T24`):** OS `tally box -- <cmd>`, reversible candidate diff preview/abort, atomic host `tally seal`, zero-trust CI `tally verify`, conflict-free concurrent Git merges, unified `tally gc`.

See [RFC 1: Model & Completeness Basis](../rfcs/2026-12-31-model-and-completeness-basis.md) for the full typed morphism table.
