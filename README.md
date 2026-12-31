> **Tally is a model-free, network-free, Git-native epistemic ledger and capability gatekeeper that binds project decisions, negative findings, and mechanical verification receipts to content-addressed slices of a repository — projecting bounded, anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness) and refusing promotion (`seal`/`verify`) whenever a claim's or gate's witnessed bytes have drifted.**

# tally

A medieval **split tally stick** was notched with records and split lengthwise into **stock** and **foil** so neither party could alter a claim without failing to match the other half.

**`tally`** applies that exact physical law to software engineering with stochastic coding agents: every durable claim (decision, negative finding, or mechanical verification receipt) is **notched to content-addressed witness pins in Git** ($\mathcal{W}$). When the witnessed bytes move, change, or vanish, the two halves no longer match—and `tally` refuses to treat stale claims or receipts as settled truth.

---

## Why `tally` Exists

Modern coding-agent workflows fail in predictable physical ways:

- **Silent epistemic rot:** Markdown ADRs and `MEMORY.md` files stay syntactically valid after the code they describe is rewritten beneath them.
- **Epistemic laundering:** Session 1 writes a model hypothesis; Session 2 reads it and cites it as settled fact.
- **Lost negative knowledge:** Cold sessions repeatedly retry dead ends because *"tried X, failed because Y"* was buried in ephemeral chat scrollback.
- **Advisory-only guardrails:** Prompt rules and tool-name hooks are bypassed by `python3 -c` or `git commit --no-verify`, while welding guardrails into a single custom chat TUI locks memory out of every other agent.
- **Lock contention & context bloat:** Multi-agent worktrees stall on SQLite write locks, and unbounded handover dumps crowd out active obligations when context compacts.

`tally` fills the **one empty physical slot** alongside `git`, `collet` (`seam`, `stride`, `reel`, `gauge`), `strop`, `gripsack`, `tauten`, `duckdb`, and commodity coding agents (`agy`, `claude`, `pi`, standalone harnesses):

- **100% model-free & network-free** (`effects` contains zero `"net"` authority anywhere in the workspace).
- **One unifying mathematical primitive:** a provenance-graded statement bound to a content-addressed witness projection of $\mathcal{W}$, evaluated in Accounted Kleene-3 logic.
- **Harness-agnostic:** enforces OS containment (`tally box -- <cmd>`) and host commit sealing (`tally seal` / `tally verify`) across *any* coding agent or human shell.

---

## The Closed 4-Sort Epistemic Ledger

Every record in `.tally/` is a conflict-free, path-determined file forming a **commutative join-semilattice under `git merge`**:

| Sort | Location | Role |
| :--- | :--- | :--- |
| **`Decision`** | `.tally/decisions/<id>.md` | Architectural/design choice (`Proposed \| Accepted \| Superseded(by)`) bound to content-addressed witness pins (`CodePin \| TreePin \| RecordPin \| BlobPin`). |
| **`Finding`** | `.tally/findings/<id>.md` | Epistemic knowledge (`Invariant \| RootCause \| Negative`) graded on the strict semilattice `Reported < Attested < Verified`—explicitly preserving negative knowledge (*"tried X, failed because Y"*). |
| **`Gate`** | `.tally/gates/<id>.toml` | Scope-pinned mechanical verifier with declared `scope` globs, `inputs`, native planted negative `controls` (`controls_refused`), and accepted grades. |
| **`Run`** | `.tally/runs/<yyyy-mm>/<run_id>/` | Append-only event set (`Open \| Checkpoint \| Receipt \| Seal \| Close`) whose state, active obligations, and gate standing are 100% derived pure folds—never mutable cursors. |

---

## Composing With Collet $\mathcal{B}_2$, Strop, DuckDB & Any Agent ($k \le 3$)

Every `tally` read verb with `--jsonl` emits **one `#[tauten::persisted]` JSON record per line** (`Stream<Rec<s>>`, zero outer array envelope), and source-bearing verbs emit `collet.loc.v1` (`--locs`) directly:

```sh
# 1. Inspect stale decisions/findings in Collet seam & jump straight into strop (k = 2, C1+C2)
tally stale --locs | seam --locate=nul | __collet_edit_loc

# 2. Fuzzy-pick an open run across worktrees and emit its bounded handover packet (k = 3, zero jq)
tally run list --open --jsonl \
  | stride pick --jsonl --show id,goal,owed_gates \
  | tally packet --stdin-jsonl --budget 8192

# 3. Trace why src/kernel.rs:142 exists across rebases -> inspect linked decision & receipts (k = 2)
tally why src/kernel.rs:142 --jsonl | seam

# 4. Run arbitrary relational, counting, or recursive SQL over project memory via DuckDB (k = 2)
tally list --jsonl | duckdb -c "SELECT kind, grade, count(*) FROM read_json_auto('/dev/stdin') GROUP BY 1, 2"

# 5. Run ANY coding agent in an OS RO-.git / RO-.tally sandbox, then atomically seal on the host (k = 2)
tally box -- claude
tally seal -m "feat: lock-free overlay reader" --cite decision/overlay-index
```

---

## Architecture & Budgets

`tally` is built as a strict **5-ring, zero-ratchet Tauten v2** Rust workspace (~18,000 prod Rust SLOC target):

| Ring | Crate | Effects (`tauten.v2.toml`) | Verification Boundary |
| :--- | :--- | :--- | :--- |
| **Ring 0** | `tally-kernel` | `[]` (`no_std`, 0 deps) | **5 pure calculi** (~3,500 SLOC) extracted via Charon/Aeneas and proved in Lean 4 + in-Lean `Tauten.Calibrate` (`< 2 min`) |
| **Ring 1** | `tally-records` | `[]` | Closed 4-sort codecs, path-determined IDs, `#[tauten::persisted]` wire schemas, libFuzzer + surgical Kani |
| **Ring 2** | `tally-engine` | `[]` | Port-parameterized drivers (lock-free overlay query, gate + control runner, `seal`, `verify`, `gc`), crash-exploring fakes |
| **Ring 3** | `tally-host` | Narrow `tauten::cap` (zero `"net"`) | `gix` ODB/blame/diff, atomic temp+fsync+rename FS, `rusqlite` FTS5/trigram, `bwrap` + seccomp sandbox |
| **Ring 4 / Edge** | `tally-cli` + `tally` | `[]` / thin `#[tauten::startup]` | ~14 orthogonal CLI commands, `Output` injection, thin `< 1,000 SLOC` `tally hook` bridges, static musl binary |

---

## Explicit Permanent Non-Goals

The following are **permanently out of scope** for `tally`—never add them, never wrap them, and never smuggle them in under new names:

- **Interactive LLM chat TUIs, provider OAuth/SSE loops, or subagent orchestrators:** The interactive coding-agent harness lives as its own separate product under `writfold-dev` and composes with `tally` cleanly via `tally packet`, `tally box`, `tally seal`, and `--jsonl`/`--locs`.
- **Network I/O or LLM API calls:** `tally` holds zero `"net"` authority anywhere in the workspace.
- **Hand-maintained CMDB / Asset ontologies or custom query/Alloy DSLs (`.vocab`):** Ground-truth code architecture lives in the repository (`Cargo.toml`, `tauten.v2.toml`); ad-hoc relational/transitive queries belong in `duckdb`.
- **Process-compliance ceremony layers:** No multi-step prose checklists, delivery-mode matrices, flow-enforcement DSLs, built-in Vale profiles, or agent-profile closures. Every automated obligation is a mechanical gate (`.tally/gates/<id>.toml`); every human judgment is an explicit signed attestation or waiver.
- **Web crawlers or HTTP fetchers:** Permanently excluded.

---

## Documentation

- [AGENTS.md](AGENTS.md) — Engineering laws, zero-ratchet Tauten rules, and the anti-feature-trap Iron Law.
- [RFC Registry](docs/rfcs/README.md) — The 4 clean-slate accepted RFCs governing Tally 1.0.
- [The Living Model](docs/model/README.md) — Substrates, adversaries, axioms (`M1–M3`, `W1–W7`), completeness basis (`T01–T24`), and 5-ring architecture.

## License

MIT — see [LICENSE](LICENSE).
