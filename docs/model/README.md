# Tally Living Model Documentation

This directory holds the self-contained, mathematically rigorous living model documentation for **`tally`**, mirrored 1-to-1 to the [GitHub Wiki](https://github.com/writfold-dev/tally/wiki):

- [The Model (`the-model.md`)](the-model.md) — Physical substrates, explicit principals & Ed25519 trust roots ($\mathcal{R}_{\text{trust}}$), adversaries (`A1–A9`), adversary transition system ($\mathcal{T}_{\text{adv}}$), host assumptions (`H1–H5`), the Five Universal Primitives ($\Pi,\ \mathcal{K},\ \mathsf{Admit},\ \mathcal{R},\ I(\text{HEAD:.tally})\oplus\Delta_{\text{dirty}}/\pi_W$), meta-axioms (`M1–M3`), domain axioms (`W1–W8`), and scale curation mechanics.
- [Verification Boundaries (`verification-boundaries.md`)](verification-boundaries.md) — The 6-verifier non-overlapping formal verification matrix (Tauten v2.11, Lean 4 + `Tauten.Calibrate` across **25 theorems** in `< 2 min`, Alloy 6 + mutants, TLA+/TLC + mutants, surgical `#[cfg(kani)]` + `libFuzzer` + crash fakes, and paired `tests/basis.rs` + `tests/e2e_basis.rs`).
- [Completeness Basis (`completeness-basis.md`)](completeness-basis.md) — The 14 orthogonal commands, stage-counting & Collet $\mathcal{B}_2$ closure rules ($k \le 3$, C1–C5), the de-circularized `33/33` domain-outcome workflow catalogue (`T01–T33`), Tier-1 irredundancy, and 1-to-1 E2E behavioral binding.
- [Architecture (`architecture.md`)](architecture.md) — The strict 5-ring zero-ratchet Tauten v2.11 workspace (`~19,500` prod Rust SLOC, zero `"net"`, zero domain/Ring-0 harness nouns), the 5 Ring-0 calculi (`~3,950` SLOC), two-plane `.tally/` + `.tally/blobs/` CAS vs tree-SHA SQLite index vs non-Git XDG state layout, and permanent exclusions.

Authoritative design contracts live in [docs/rfcs/](../rfcs/README.md).
