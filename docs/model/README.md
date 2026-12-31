# Tally Living Model Documentation

This directory holds the self-contained, mathematically rigorous living model documentation for **`tally`**, mirrored 1-to-1 to the [GitHub Wiki](https://github.com/writfold-dev/tally/wiki):

- [The Model (`the-model.md`)](the-model.md) — Physical substrates, adversaries (`A1–A9`), host assumptions (`H1–H5`), the Five Universal Primitives ($\Pi,\ \mathcal{K},\ \mathsf{Admit},\ \mathcal{R},\ I(\text{HEAD})\oplus\Delta_{\text{dirty}}/\pi_W$), meta-axioms (`M1–M3`), and domain axioms (`W1–W8`).
- [Verification Boundaries (`verification-boundaries.md`)](verification-boundaries.md) — The 6-verifier non-overlapping formal verification matrix (Tauten v2.11, Lean 4 + `Tauten.Calibrate` in `< 2 min`, Alloy 6 + mutants, TLA+/TLC + mutants, surgical `#[cfg(kani)]` + `libFuzzer` + crash fakes, and `tests/basis.rs`).
- [Completeness Basis (`completeness-basis.md`)](completeness-basis.md) — The 14 orthogonal commands, stage-counting & Collet $\mathcal{B}_2$ closure rules ($k \le 3$, C1–C5), the `33/33` universal workflow catalogue (`T01–T33`), and mechanical Tier-1 irredundancy.
- [Architecture (`architecture.md`)](architecture.md) — The strict 5-ring zero-ratchet Tauten v2.11 workspace (`~19,500` prod Rust SLOC, zero `"net"`, zero domain nouns), the 5 Ring-0 calculi (`~3,950` SLOC), on-disk `.tally/` + non-Git XDG state layout, and permanent exclusions.

Authoritative design contracts live in [docs/rfcs/](../rfcs/README.md).
