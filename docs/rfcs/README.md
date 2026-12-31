# Tally RFC Registry

This directory holds the accepted design contracts for **`tally`**.

## Governance (Iron Laws 1 & 2 — NO Accept-by-Default, Zero Domain Nouns)

- **No agent may mark an RFC `Accepted` unilaterally.** Every new RFC or contract amendment requires **explicit owner sign-off**.
- **Zero Over-Indexing / Zero Domain Nouns:** No RFC may introduce hardcoded domain sorts, org-workflow nouns, crawlers, or command-pattern regex filters into Rust types or universal basis tasks (`T01–T33`). Every project vocabulary lives 100% as user data in `.tally/schema.toml`.
- Every RFC that adds or alters a CLI command, flag, persisted schema, or Ring-0 calculus **must**:
  1. Name the specific task(s) in `docs/basis/tasks.toml` (`T01–T33`) that it moves from `FAIL` $\to$ `PASS` at $k \le 3$ under closures **C1–C5**.
  2. Pass the `tests/basis.rs` **irredundancy check** across all 14 CLI command groups.
  3. Specify its authoritative non-overlapping formal verification boundary (Tauten v2.11, Lean 4 + `Tauten.Calibrate`, Alloy 6, TLA+/TLC, surgical Kani/fuzz, or port crash fakes) alongside a **Degenerate-Tool Stress Test** and **Decommissioning & Coherence Map**.

---

## Accepted RFCs (Tally 1.0 Clean-Slate Foundation)

| RFC | Status | Date | Scope | Axioms / Tasks Covered |
| :--- | :--- | :--- | :--- | :--- |
| [2026-12-31-model-and-completeness-basis.md](2026-12-31-model-and-completeness-basis.md) | **Accepted** | 2026-12-31 | **RFC 1 — Master Mathematical Model ($\mathcal{M}_{\text{tally}}$) & `T01–T33` Basis:** 5 physical substrates, Adversaries (`A1–A9`), Host Assumptions (`H1–H5`), Meta-Axioms (`M1–M3`), Domain Axioms (`W1–W8`), Five Universal Primitives ($\Pi, \mathcal{K}, \mathsf{Admit}, \mathcal{R}, I(\text{HEAD})\oplus\Delta_{\text{dirty}}/\pi_W$), Degenerate-Tool Stress Tests, Ownership Ladder, Anti-Over-Indexing Law, 14 CLI commands & 33-Task Executable Completeness Basis (`T01–T33`) | `M1–M3`, `W1–W8`, `T01–T33` |
| [2026-12-31-kernel-calculi-and-records.md](2026-12-31-kernel-calculi-and-records.md) | **Accepted** | 2026-12-31 | **RFC 2 — Ring 0 `tally-kernel` (5 Pure Calculi) & Ring 1 Universal Records:** `~3,950` SLOC `no_std` kernel (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) & `~3,200` SLOC `tally-records` (open `.tally/schema.toml`, universal `Judgment` DAG + `⟦cite …⟧` & typed `links`, `Obligation`, `SnapshotMeta`, `#[tauten::refined(byte_len <= 16384)]` `RunEvent`, `HookEventRow`, `#[tauten::persisted]` streaming JSONL & `collet.loc.v1`) | `M1–M3`, `W1–W8`, `T02–T11`, `T17`, `T18`, `T20–T25`, `T32` |
| [2026-12-31-lock-free-index-gates-and-packets.md](2026-12-31-lock-free-index-gates-and-packets.md) | **Accepted** | 2026-12-31 | **RFC 3 — Lock-Free Overlay, Offline Multi-Repo Ingest/Staleness, Unified Boundary Gates, Trace Witness & Budgeted Packets:** `SQLITE_OPEN_READONLY` overlay (`I(HEAD) ⊕ Δ_dirty`, `< 15 ms`), offline promisor-safe (`GIT_NO_LAZY_FETCH=1`) staleness & $O(1)$ `ConfirmedNotModified` `ingest`, `tally gate` (negative controls, XDG log spool, two-level `SubjectKey` + `(gate_id, def_digest, pin_sha)` reuse, 4-state XDG `O_APPEND` sensor telemetry & soak promotion), `tally witness` (`SubagentStop` merge + `Cut(k)`), `tally packet` ($\pi_W$), and `tally gc` | `M2`, `W1–W6`, `W8`, `T02–T25`, `T33` |
| [2026-12-31-box-seal-verify-and-bridges.md](2026-12-31-box-seal-verify-and-bridges.md) | **Accepted** | 2026-12-31 | **RFC 4 — Two-Membrane Enforcement (`box`, `seal`, `verify`, `why`) & Thin `< 1k SLOC` Bridges (`hook`, `doctor`):** OS `bwrap`+seccomp `tally box`, atomic `flock`+parent-CAS+taint-checked `tally seal` with `-U0` hunk SHA-256 provenance, harness-free `tally verify` (`Seal` & `Egress` against `--policy-commit`), rebase-surviving `tally why path:line`, thin `tally hook` (`PreToolUse`, `PostToolUse` `UnconditionedWrite` tainting, `SubagentStop`, `PreCompact` `Cut(k)`, `git pre-push`), and `tally doctor` | `M1`, `M2`, `W5`, `W7`, `W8`, `T01`, `T19`, `T26–T32` |
| [2026-12-31-verification-boundaries-and-formal-models.md](2026-12-31-verification-boundaries-and-formal-models.md) | **Accepted** | 2026-12-31 | **RFC 5 — Non-Overlapping Formal Verification Matrix & Model Specifications:** One verifier per failure class: Tauten v2.11 zero-ratchet contract + `tests/tauten-planted/`, all 24 Lean 4 theorems + `< 2 min` `Tauten.Calibrate`, Alloy 6 relational models (`JudgmentSchemaAndCitations.als`, `ReuseAndWitnessTrace.als`) + mutants, TLA+/TLC protocols (`OverlayIndex.tla`, `SealCommit.tla`) + failing mutant `.cfg`s, surgical `#[cfg(kani)]` + `libFuzzer` + crash fakes, and `tests/basis.rs` | `M1–M3`, `W1–W8`, `T01–T33` |
