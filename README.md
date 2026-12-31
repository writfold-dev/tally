> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — binding open-schema judgments, negative refutations, and cryptographically or hermetically verified receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing zero-trust boundary admission across mutation, commit sealing, and egress.**

# tally

A medieval **split tally stick** was notched with records and split lengthwise into **stock** and **foil** so neither party could alter a claim without failing to match the other half.

**`tally`** applies that exact physical law to software engineering with stochastic coding agents: every durable judgment and verification receipt is **notched to content-addressed witness pins** ($\Pi$) in the verifiable world ($\mathcal{W}$) under explicit principals and cryptographic/execution trust roots ($\mathcal{R}_{\text{trust}}$). When witnessed code slices are altered or deleted, coupled external snapshots drift, or cited upstream premises are superseded, the halves no longer match—and `tally` withdraws settled standing automatically without false-positive storms on unrelated edits.

---

## Why `tally` Exists

Stochastic coding-agent workflows fail in predictable physical ways:

- **Silent structural, coupled & transitive rot:** Markdown notes and ADRs remain syntactically valid after cited code slices, coupled external contracts (`ProductPin`), or upstream premises drift or are superseded beneath them.
- **Epistemic laundering, forged receipts & compaction drift:** An unboxed or PR agent fabricates unsigned JSON test receipts, treats lossy post-compaction summaries or child-agent summaries as direct file reads, or promotes unverified hypotheses into settled truth.
- **Lost negative knowledge & packet saturation:** Cold sessions retry refuted dead ends (*"tried X, failed because Y"*) buried in scrollback, or long-lived modules saturate fixed context budgets without explicit `Repin` / `Ack` / `Retire` curation transitions.
- **Cooperative-hook illusions, build-script escapes & vacuous gates:** Pre-tool hooks are bypassed by out-of-band shell writes (`python3 -c`), host test runs execute untrusted `build.rs` with ambient filesystem access or unpinned environments, vacuous gate scripts exit `0` with zero negative controls, and broken `Audit` rules claim "clean 30-day soak" after matching zero events.
- **Lock contention, thrashing pointers & Git bloat:** Multi-agent worktrees stall on SQLite write locks or thrash a shared `CURRENT` pointer, collide on mutable metadata files, or bloat Git history with megabytes of raw test stdout/stderr and hook telemetry.

`tally` fills the **one empty physical slot** alongside `git`, `collet` (`seam`, `stride`, `reel`, `gauge`), `strop`, `gripsack`, `tauten`, `duckdb`, and commodity coding agents (`agy`, `claude`, `pi`, standalone harnesses):

- **100% model-free, network-free & domain-agnostic:** Zero `"net"` authority anywhere in `tauten.v2.toml`, offline Ed25519 signature verification, and **zero hardcoded domain nouns** in Rust—every project's vocabulary of kinds and typed link relations lives as user data in `.tally/schema.toml`.
- **Honest two-tier trust model:** Fast `< 15 ms` cooperative hooks (`tally hook`) provide live session hygiene and 4-state XDG `O_APPEND` sensor telemetry, while **true security & soundness** rest on OS kernel containment (`tally box` with RO `.git`/`.tally` + `$TALLY_OUTBOX` `Reported`-only staging) and timeless zero-trust verification (`tally seal` + `tally verify` re-executing hermetic `scope ∪ inputs` sandboxes or verifying offline Ed25519 `TrustedVerifier`/`Operator` signatures anchored at `policy(base)`).

---

## Five Universal Mathematical Primitives

| # | Primitive | Mathematical Object & Key Guarantee |
| :--- | :--- | :--- |
| **1** | **Closed Pin Algebra ($\Pi$)** | `SlicePin \| TreePin \| RecordPin \| BlobPin \| ProductPin` evaluated in two modes (`TimelessVerify` vs `LiveAt(t)`). 4-way `SlicePin` (`Intact -> Yes` even when unrelated lines in the same file change; unique `Moved -> Yes`; altered/ambiguous `Stale -> Unknown`, **never** conflating formatting drift with `Refuted -> No`; `Gone -> No`), portable Git-tracked `.tally/blobs/` CAS, $O(1)$ SHA-verified `ConfirmedNotModified` renewal, and `GIT_NO_LAZY_FETCH=1` promisor safety. |
| **2** | **Universal Judgment DAG ($\mathcal{K}$) & Principals** | One Ring-0 object `Judgment` over open `.tally/schema.toml` kinds, explicit principals (`AgentUntrusted \| HostSession \| TrustedVerifier(key) \| Operator(key)`), **4 discrete non-promotable modalities** (`Reported \| Witnessed \| Mechanical \| HumanAttested`), join-semilattice `RecordLifecycle` (`Draft < Active < Retired < Superseded(Set<Id>)`, included in `v_eff`), host-computed conserved `Account`, and order-independent **Tarjan SCC condensation + topological Kleene-3 fold** (`cycle_fold_order_independent`). |
| **3** | **Unified Boundary Admission ($\mathsf{Admit}$) & 4-State Sensors** | One `Obligation` schema `(id, boundary ∈ {Mutate, Seal, Egress}, scope, inputs, accept ⊆ Modality, verifier, controls, mode ∈ {Enforce, Audit})`. Enforces complete `def_digest` (`env_digest` over `(k, v)` + `toolchain_digest`), hermetic `bwrap` gate execution over `scope ∪ inputs` RO, mandatory non-vacuous negative controls (`controls >= 1` unless `allow_uncontrolled`), domain-agnostic post-cut `DirectRead` vs `DelegatedRead` witness checks (`ContextCut(k)`), signed `BreakGlassWaiver` liveness, `stratified_no_deadlock`, and non-Git XDG `O_APPEND` 4-state soak telemetry. |
| **4** | **Two-Plane Git Ledger & Total Run Semilattice ($\mathcal{R}$)** | Truthful split between **Plane A** conflict-free set-union artifacts (`.tally/blobs/` CAS, `<= 16 KiB` refined `.tally/runs/` events, immutable `.tally/records/` + append-only `.tally/events/` lifecycle/renewal deltas, `refs/tally/seals`) and **Plane B** 3-way Git-merged config (`.tally/{config,schema,trust}.toml`, `.tally/gates/*.toml`). Total `RunStatus` join-semilattice `Open < Active < Closed < Abandoned(Set<Reason>) < Sealed(Set<SealId>)`, mandatory `SubjectKey`s, and two-level receipt reuse. |
| **5** | **Tree-Addressed Overlay ($I(\text{HEAD:.tally}) \oplus \Delta_{\text{dirty}}$), Projector ($\pi_W$) & Two Membranes** | Zero-pointer `SQLITE_OPEN_READONLY` lookup by `HEAD:.tally` tree OID across 16 concurrent worktrees (`< 15 ms`, zero `SQLITE_BUSY`), liveness-preserving budget projector $\pi_W$ (`Repin`/`Ack`/`Retire` resolution), OS `tally box` (`$TALLY_OUTBOX` `Reported`-only promoter), commit-trailer + `refs/tally/seals` `tally seal`, timeless zero-trust `tally verify`, and rebase-surviving `tally why path:line`. |

---

## The 14 Orthogonal Commands & Collet $\mathcal{B}_2$ Composition ($k \le 3$)

`tally` exposes **14 orthogonal command groups** (`init`, `record`, `find`, `ingest`, `stale`, `impact`, `run`, `witness`, `gate`, `packet`, `box`, `seal`/`verify`, `why`, `hook`/`gc`/`doctor`), each proven necessary by the `33/33` (`T01–T33`) static BFS irredundancy gate (`tests/basis.rs`) **and** verified against the real binary by 1-to-1 behavioral E2E tests (`tests/e2e_basis.rs`). Every `--jsonl` verb emits `Stream<Rec<s>>` (zero outer array envelopes), and source-bearing verbs emit `collet.loc.v1` (`--locs`):

```sh
# 1. Inspect stale (Unknown) or gone/refuted (No) pins in seam & jump into strop (k = 2)
tally stale --locs | seam --locate=nul | __collet_edit_loc

# 2. Capture terminal failure output from Collet reel into portable .tally/blobs/ CAS & record refutation (k = 3)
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

# 5. Execute ANY coding agent inside OS RO-.git/RO-.tally containment ($TALLY_OUTBOX stages Reported-only),
#    seal commit trailers + refs/tally/seals on the host, and run timeless zero-trust verification
tally box --allow-agent-net -- claude
tally seal -m "feat: tree-addressed lock-free overlay reader" --cite record/architecture/overlay-index
tally verify origin/main..HEAD --exec --jsonl
```

---

## 5-Ring Architecture & Non-Overlapping Formal Verification Matrix

`tally` targets **`~19,500` prod Rust SLOC** (`~3,950` SLOC in Ring 0 `tally-kernel`), static Linux x86_64 `musl`, and **one authoritative formal verifier per failure class** (zero overlap, zero theater):

| Verifier | Authoritative Failure Class Owned | Gate Contract |
| :--- | :--- | :--- |
| **1. Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []` on Rings 0–2, 4, `host_pure`, `tally-basis-tests`), **zero `"net"` workspace-wide**, zero `Clock` port on `tally verify`, inward DAG, `#[tauten::startup]`, `#[tauten::persisted]`, `#[tauten::must_finish]`, `#[tauten::refined(byte_len <= 16384)]`, `[structure]` ceilings | Zero ratchets, zero baselines, live `tests/tauten-planted/` meta-test |
| **2. Lean 4 (`proofs/` + `Tauten.Calibrate`)** | Unbounded deductive functional & adversary-unreachability proofs of **25 calibrated theorems** across all **5 Ring-0 `tally-kernel` calculi** (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) over Charon/Aeneas-extracted shipped Rust | Zero `sorry`, axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$, `failures = 0`, **`< 2 min`** |
| **3. Alloy 6 (`models/relational/*.als`)** | Bounded relational counterexample search over open-schema typed `links`, Tarjan SCC citation cycles + `Lifecycle` in `v_eff`, 4-way `SlicePin` & `ProductPin` coupling, hermetic/signed two-level reuse, and post-cut `DirectRead` vs `DelegatedRead` witness separation | All `check` assertions hold + every planted mutant assertion yields a counterexample |
| **4. TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process interleaving & power-loss crash consistency for `OverlayIndex.tla` (multi-worktree `HEAD:.tally` tree-hash RO snapshots + atomic `rename` + `gc`, zero `CURRENT` pointer) and `SealCommit.tla` (hermetic/signed receipts + `flock`/parent-CAS `seal` + trailers/`refs/tally/seals` + two-plane merge) | Models pass + every `models/protocols/mutants/*.cfg` fails on its `\* expect:` invariant |
| **5. Surgical `#[cfg(kani)]` + `libFuzzer` + Crash Fakes** | Bit-precise Ring 1–3 boundary parsers (`schema.toml`, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, Ed25519 envelope codecs, JSONL wire types) & `MemFs` power-loss cut conformance | Zero panics/OOB + exhaustive `MemFs::explore_cuts` parity with `RealFs` |
| **6. Basis & E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | Domain-outcome workflow completeness (`T01–T33` at $k \le 3$, Collet C1–C5), 14-command Tier-1 deletion irredundancy, **and** 1-to-1 executable behavioral E2E tests against the real `tally` binary | Pure BFS (`effects = []`) + `check_basis_e2e.py` 1-to-1 E2E pass (`33/33`) |

---

## Explicit Permanent Exclusions (Anti-Over-Indexing Law)

- **Zero org-specific flows or hardcoded domain nouns:** No `tally fact`, no `tally draft`, no `tally flow`, no `.tally/sources.toml` crawler scheduler, no `DenyCommandPattern` / `wait-loop` / `chat-shape` / `brief-check` heuristics, and zero hardcoded domain nouns in Rust types or `T01–T33`.
- **Zero interactive chat TUIs, LLM APIs, or network I/O:** Interactive agent loops live in external products (`agy`, `claude`, `pi`, standalone `writfold-dev` harness) and compose via `tally packet`, `tally witness`, `tally box`, `tally seal`, `tally verify`, `tally hook`, and `--jsonl`/`--locs`.
- **Zero CMDB ontologies or custom query DSLs:** Code structure lives in the repo (`Cargo.toml`, `tauten.v2.toml`); open-schema graph & analytical queries run in `duckdb` over `tally find --jsonl`.

---

## Documentation

- [AGENTS.md](AGENTS.md) — Iron Laws, honest trust boundaries, 5-ring budgets (`~19,500` SLOC), zero-domain-nouns law, and 6-verifier gate discipline.
- [RFC Registry](docs/rfcs/README.md) — The 5 accepted clean-slate RFCs governing Tally 1.0.
- [The Living Model](docs/model/README.md) — Physical substrates, adversary transition system, 5 universal primitives, axioms (`M1–M3`, `W1–W8`), `T01–T33` completeness basis, and verification architecture.

## License

MIT — see [LICENSE](LICENSE).
