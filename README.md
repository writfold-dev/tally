> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — binding open-schema judgments, negative refutations, and mechanical verification receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing fail-closed boundary admission across mutation, commit sealing, and egress.**

# tally

A medieval **split tally stick** was notched with records and split lengthwise into **stock** and **foil** so neither party could alter a claim without failing to match the other half.

**`tally`** applies that exact physical law to software engineering with stochastic coding agents: every durable judgment and verification receipt is **notched to content-addressed witness pins** ($\Pi$) in the verifiable world ($\mathcal{W}$). When witnessed code slices, directory trees, cited upstream premises, or coupled external snapshots move, change, or expire, the halves no longer match—and `tally` withdraws settled standing automatically.

---

## Why `tally` Exists

Stochastic coding-agent workflows fail in predictable physical ways:

- **Silent structural, coupled & transitive rot:** Markdown notes and ADRs remain syntactically valid after cited code slices, coupled external contracts, or upstream premises change beneath them.
- **Epistemic laundering & compaction drift:** Session 1 emits an unverified hypothesis (or compacts an ephemeral chat trace); Session 2 reads it as settled ground truth, or claims to have inspected files never witnessed in its trace.
- **Lost negative knowledge:** Cold sessions repeatedly retry refuted dead ends (*"tried X, failed because Y"*) buried in old scrollback.
- **Advisory-only guardrails & vacuous checks:** Prompt rules and tool-name hooks are bypassed by out-of-band shell writes (`python3 -c`) or `git commit --no-verify`, vacuous gate scripts exit `0` without testing anything, and broken `Audit` rules claim "clean 30-day soak" after matching zero events.
- **Lock contention, keyless run chaos & Git bloat:** Multi-agent worktrees stall on SQLite write locks, lose track of runs without subject keys, or bloat Git history with megabytes of raw test logs and hook telemetry.

`tally` fills the **one empty physical slot** alongside `git`, `collet` (`seam`, `stride`, `reel`, `gauge`), `strop`, `gripsack`, `tauten`, `duckdb`, and commodity coding agents (`agy`, `claude`, `pi`, standalone harnesses):

- **100% model-free, network-free & domain-agnostic:** Zero `"net"` authority anywhere in `tauten.v2.toml`, and **zero hardcoded domain nouns** in Rust—every project's vocabulary of kinds and typed link relations lives as user data in `.tally/schema.toml`.
- **Harness-agnostic enforcement:** Combines fast `< 15 ms` read-only overlay hooks + 4-state XDG `O_APPEND` sensor telemetry with OS kernel containment (`tally box -- <cmd>`) and host promotion/egress verification (`tally seal`, `tally verify`).

---

## Five Universal Mathematical Primitives

| # | Primitive | Mathematical Object & Key Guarantee |
| :--- | :--- | :--- |
| **1** | **Closed Pin Algebra ($\Pi$)** | `SlicePin \| TreePin \| RecordPin \| BlobPin \| ProductPin` evaluated via a 2D `(Structural × Temporal) -> FreshnessVerdict -> Tri` homomorphism (`eval(ProductPin(π1, π2)) = eval(π1) ∧_K eval(π2)`, $O(1)$ SHA-verified `ConfirmedNotModified` renewal, offline `GIT_NO_LAZY_FETCH=1` promisor safety, cycle-safe transitive citation-DAG closure). |
| **2** | **Universal Judgment DAG ($\mathcal{K}$)** | One Ring-0 object `Judgment = (id, kind_tag, polarity, subjects, μ, lifecycle, Π, deps, δ_def, A, v0)` over **4 discrete non-promotable modalities** (`Reported \| Witnessed \| Mechanical \| HumanAttested`) and `Lifecycle` (`Draft \| Active \| Superseded(Id) \| Retired`), governed by open user-defined `.tally/schema.toml` kinds and inline `⟦cite …⟧` / typed `links`. |
| **3** | **Unified Boundary Admission ($\mathsf{Admit}$) & 4-State Sensors** | One `Obligation` schema `(id, boundary ∈ {Mutate, Seal, Egress}, scope, accept ⊆ Modality, verifier, mode ∈ {Enforce, Audit})` (`accept = ∅` = unconditional prohibition $\bot$). Enforces trace-backed `cited_was_witnessed_in_trace` (incl. `SubagentStop` merge), live-window `Cut(k)` (`cut_never_turns_durable`), `PostToolUse` `UnconditionedWrite` dirty-tree tainting, `stratified_no_deadlock`, and non-Git XDG `O_APPEND` 4-state telemetry (`Unmatched \| MatchedAllow \| MatchedDeny{enforced} \| EvalError`) with non-vacuous `Audit -> Enforce` soak promotion. |
| **4** | **Subject-Keyed Run Semilattice ($\mathcal{R}$) & Two-Level Reuse** | Conflict-free append-only `RunEvent` files bounded by `#[tauten::refined(byte_len <= 16384)]` (raw logs spill by SHA-256 to `$XDG_STATE_HOME/tally/spool/`), mandatory `subjects: NonEmptySet<SubjectKey>`, `AttachSession`, `argv`-pinned receipts with negative controls, total lifecycle `Open < Active < {Sealed, Closed, Abandoned(reason)}` (`Dormant` idle projection; `Abandoned` never blocked by owed obligations), and automatic two-level reuse (`SubjectKey` + `(gate_id, def_digest, pin_sha)`). |
| **5** | **Lock-Free Overlay ($I(\text{HEAD}) \oplus \Delta_{\text{dirty}}$), Projector ($\pi_W$) & Provenance** | `SQLITE_OPEN_READONLY` FTS5/trigram snapshot + in-memory dirty delta (`< 15 ms`, zero write locks), budget-monotone packet projector (`used_bytes <= budget_bytes`, `complete == (omitted_required == 0)`), OS `tally box` (`bwrap` RO-`.git`/RO-`.tally`), atomic `tally seal` + harness-free `tally verify`, and rebase-surviving `tally why path:line`. |

---

## The 14 Orthogonal Commands & Collet $\mathcal{B}_2$ Composition ($k \le 3$)

`tally` exposes **14 orthogonal command groups** (`init`, `record`, `find`, `ingest`, `stale`, `impact`, `run`, `witness`, `gate`, `packet`, `box`, `seal`/`verify`, `why`, `hook`/`gc`/`doctor`), each proven necessary by the `33/33` (`T01–T33`) executable irredundancy gate in `tests/basis.rs`. Every `--jsonl` verb emits `Stream<Rec<s>>` (one `#[tauten::persisted]` JSON object per line, zero outer array envelopes), and source-bearing verbs emit `collet.loc.v1` (`--locs`):

```sh
# 1. Inspect structural, coupled ProductPin, or transitive staleness in seam & jump into strop (k = 2)
tally stale --locs | seam --locate=nul | __collet_edit_loc

# 2. Capture terminal failure output from Collet reel as a BlobPin and record negative knowledge (k = 3)
reel out -1 \
  | tally ingest --uri reel://last --jsonl \
  | tally record --kind invariant --negative --stdin-pin --title "lock-on-read stalls 16 parallel agents"

# 3. Fuzzy-pick an active/dormant subject-keyed run and project its bounded handover packet (k = 3, zero jq)
tally run list --active --jsonl \
  | stride pick --jsonl --show id,subjects,owed_gates \
  | tally packet --stdin-jsonl --budget 8192

# 4. Run recursive SQL over open-schema judgments & typed links via DuckDB (k = 2, zero custom query DSL)
tally find --jsonl \
  | duckdb -c "SELECT kind, modality, count(*) FROM read_json_auto('/dev/stdin') GROUP BY 1, 2"

# 5. Execute ANY coding agent inside OS RO-.git / RO-.tally containment, then atomically seal on the host (k = 2)
tally box --allow-agent-net -- claude
tally seal -m "feat: lock-free overlay reader" --cite record/architecture/overlay-index
```

---

## 5-Ring Architecture & Non-Overlapping Formal Verification Matrix

`tally` targets **`~19,500` prod Rust SLOC** (`~3,950` SLOC in Ring 0 `tally-kernel`), static Linux x86_64 `musl`, and **one authoritative formal verifier per failure class** (zero overlap, zero theater):

| Verifier | Authoritative Failure Class Owned | Gate Contract |
| :--- | :--- | :--- |
| **1. Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []` on Rings 0–2, 4, `host_pure`, `tally-basis-tests`), **zero `"net"` workspace-wide**, inward DAG, `#[tauten::startup]`, `#[tauten::persisted]`, `#[tauten::must_finish]`, `#[tauten::refined(byte_len <= 16384)]`, `[structure]` ceilings | Zero ratchets, zero baselines, live `tests/tauten-planted/` meta-test |
| **2. Lean 4 (`proofs/` + `Tauten.Calibrate`)** | Unbounded deductive functional correctness of all **5 Ring-0 `tally-kernel` calculi** (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) over Charon/Aeneas-extracted shipped Rust | Zero `sorry`, axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$, `failures = 0`, **`< 2 min`** |
| **3. Alloy 6 (`models/relational/*.als`)** | Bounded relational counterexample search over open-schema typed `links` DAGs, citation cycles (`Cycle -> Unknown`), `ProductPin` coupling, multi-run two-level reuse, and `SubagentStop` witness trace merging | All `check` assertions hold + every planted mutant assertion yields a counterexample |
| **4. TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process interleaving & power-loss crash consistency for `OverlayIndex.tla` (lock-free RO readers + atomic `rename` + `gc`) and `SealCommit.tla` (`PostToolUse` tainting + `flock`/parent-CAS `seal` + dual-clone merge) | Models pass + every `models/protocols/mutants/*.cfg` fails on its `\* expect:` invariant |
| **5. Surgical `#[cfg(kani)]` + `libFuzzer` + Crash Fakes** | Bit-precise Ring 1–3 boundary parsers (`schema.toml`, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`, UTF-8 `SlicePin`, `-U0` diff hunks, JSONL codecs) & `MemFs` power-loss cut conformance | Zero panics/OOB + exhaustive `MemFs::explore_cuts` parity with `RealFs` |
| **6. `tests/basis.rs` (`docs/basis/*.toml`)** | Typed-morphism workflow completeness (`T01–T33` at $k \le 3$, Collet C1–C5) & Tier-1 irredundancy across all 14 commands | Pure (`effects = []`), `33/33` PASS, 100% deletion irredundancy |

---

## Explicit Permanent Exclusions (Anti-Over-Indexing Law)

- **Zero org-specific flows or hardcoded domain nouns:** No `tally fact`, no `tally draft`, no `tally flow`, no `.tally/sources.toml` crawler scheduler, no `DenyCommandPattern` / `wait-loop` / `chat-shape` / `brief-check` heuristics, and zero hardcoded domain nouns in Rust types or `T01–T33`.
- **Zero interactive chat TUIs, LLM APIs, or network I/O:** Interactive agent loops live in external products (`agy`, `claude`, `pi`, standalone `writfold-dev` harness) and compose via `tally packet`, `tally witness`, `tally box`, `tally seal`, `tally verify`, `tally hook`, and `--jsonl`/`--locs`.
- **Zero CMDB ontologies or custom query DSLs:** Code structure lives in the repo (`Cargo.toml`, `tauten.v2.toml`); open-schema graph & analytical queries run in `duckdb` over `tally find --jsonl`.

---

## Documentation

- [AGENTS.md](AGENTS.md) — Iron Laws, 5-ring budgets (`~19,500` SLOC), zero-domain-nouns law, and 6-verifier gate discipline.
- [RFC Registry](docs/rfcs/README.md) — The 5 accepted clean-slate RFCs governing Tally 1.0.
- [The Living Model](docs/model/README.md) — Physical substrates, 5 universal primitives, axioms (`M1–M3`, `W1–W8`), `T01–T33` completeness basis, and verification architecture.

## License

MIT — see [LICENSE](LICENSE).
