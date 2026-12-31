# Tally RFC Registry

This directory holds the accepted design contracts for **`tally`**.

## Governance (Iron Law 1 — NO Accept-by-Default)

- **No agent may mark an RFC `Accepted` unilaterally.** Every new RFC requires **explicit owner sign-off**.
- Every RFC that adds or alters a CLI command, flag, record sort, or Ring-0 calculus **must**:
  1. Name the specific task(s) in `docs/basis/tasks.toml` that it moves from `FAIL` $\to$ `PASS` at $k \le 3$ under closures **C1–C5**.
  2. Pass the `tests/basis.rs` **irredundancy check** (proving no combination of existing `tally` verbs + Collet + `strop` + `git` + `duckdb` + `tauten` + coding agents already solves it in $k \le 3$).
  3. Include a **Degenerate-Tool Stress Test** and a **Decommissioning & Coherence Map** when modifying existing contracts.

---

## Accepted RFCs (Tally 1.0 Clean-Slate Foundation)

| RFC | Status | Date | Scope | Axioms / Tasks Covered |
| :--- | :--- | :--- | :--- | :--- |
| [2026-12-31-model-and-completeness-basis.md](2026-12-31-model-and-completeness-basis.md) | **Accepted** | 2026-12-31 | Master Model ($\mathcal{M}_{\text{tally}}$): 5 substrates, 7 adversaries (`A1–A7`), Host Assumptions (`H1–H4`), Meta-Axioms (`M1–M3`), Domain Axioms (`W1–W7`), Degenerate-Tool Stress Tests, Ownership Ladder, 24-Task Completeness Basis (`T01–T24`) & `tests/basis.rs` irredundancy contract | `M1–M3`, `W1–W7`, `T01–T24` |
| [2026-12-31-kernel-calculi-and-records.md](2026-12-31-kernel-calculi-and-records.md) | **Accepted** | 2026-12-31 | Ring 0 `tally-kernel` (5 `no_std` Aeneas/Lean-proved calculi + `Tauten.Calibrate` in `< 2 min`) & Ring 1 `tally-records` (closed 4-sort Git semilattice, path-determined IDs, strict `#[tauten::persisted]` streaming JSONL & `collet.loc.v1` schemas) | `M1`, `M2`, `M3`, `W1–W7`, `T04–T08`, `T11`, `T20`, `T21`, `T23` |
| [2026-12-31-lock-free-index-gates-and-packets.md](2026-12-31-lock-free-index-gates-and-packets.md) | **Accepted** | 2026-12-31 | Ring 2/3 Lock-free Read-Never-Writes SQLite FTS5/trigram overlay (`index(HEAD) ⊕ dirty`), scope-pinned mechanical gate runner with native negative controls (`controls_refused`), cross-worktree receipt reuse, budget-monotone packet projector ($\pi_W$), and unified `tally gc` | `M2`, `W1–W4`, `W6`, `T01–T03`, `T07`, `T08`, `T10–T15`, `T20–T24` |
| [2026-12-31-box-seal-verify-and-bridges.md](2026-12-31-box-seal-verify-and-bridges.md) | **Accepted** | 2026-12-31 | Two-membrane non-bypassable enforcement (`tally box -- <cmd>` via OS `bwrap`/seccomp, `tally seal` atomic host commit sealing with hunk provenance, rebase-surviving `tally why path:line`, zero-trust `tally verify`), thin `< 1,000 SLOC` `tally hook` bridges (`claude`, `pi`, `agy`, standalone harness, `git`), and `tally doctor` | `W5`, `W7`, `T03`, `T09`, `T16–T19`, `T22` |
