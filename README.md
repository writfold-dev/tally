> **Tally is a model-free, network-free, Git-native epistemic ledger and boundary gatekeeper built on five universal mathematical primitives — keeping daily local agent work and shims zero-friction (zero signing prompts!), binding open-schema judgments, negative refutations, and hermetic receipts to content-addressed witness pins across repositories, projecting budget-monotone anti-rot context into *any* coding agent (`agy`, `claude`, `pi`, standalone harness), and enforcing zero-trust boundary admission across mutation, commit sealing, and merge verification.**

# tally

A medieval **split tally stick** was notched with records and split lengthwise into **stock** and **foil** so neither party could alter a claim without failing to match the other half.

**`tally`** applies that exact physical law to software engineering with stochastic coding agents: every durable judgment and mechanical verification receipt is **notched to content-addressed witness pins** ($\Pi$) in the verifiable world ($\mathcal{W}$) under explicit principals and base-anchored trust roots ($\mathcal{R}_{\text{trust}}(C_{\text{base}})$). When witnessed code slices are altered or deleted, coupled external snapshots drift, or cited upstream premises are superseded or retired, the halves no longer match—and `tally` withdraws settled standing automatically without false-positive storms on unrelated edits.

---

## Why `tally` Exists (Zero Daily Friction, Rock-Solid Merge Soundness)

Stochastic coding-agent workflows fail in predictable physical ways:

- **Silent structural, coupled & transitive rot:** Markdown notes and ADRs remain syntactically valid after cited code slices, coupled external contracts (`ProductPin`), or upstream premises drift or are superseded beneath them.
- **Epistemic laundering, multi-PR policy weakening & compaction drift:** An unboxed agent or PR branch fabricates unsigned JSON test receipts, weakens `.tally/gates/` or `.tally/trust.toml` across sequential PRs, supersedes an operator-attested invariant with an unauthenticated note, or treats lossy post-compaction / child-agent summaries as direct file reads.
- **Lost negative knowledge & packet saturation:** Cold sessions retry refuted dead ends (*"tried X, failed because Y"*) buried in scrollback, or a single session globally silences a stale warning so future runs miss it.
- **Cooperative-hook illusions, confused-deputy escapes & vacuous gates:** Pre-tool hooks are bypassed by out-of-band shell writes, denylist sandboxes leak host sockets or `.git` worktree pointers (`core.fsmonitor`), gates read unpinned files outside their declared closure, and vacuous gate scripts exit `0` with zero negative controls.
- **Lock contention, thrashing pointers & Git bloat:** Multi-agent worktrees stall on SQLite write locks or thrash a shared `CURRENT` pointer, collide on slug-named files or custom Git notes refs, or bloat Git history with megabytes of raw test stdout/stderr and hook telemetry.

`tally` fills the **one empty physical slot** alongside `git`, `collet` (`seam`, `stride`, `reel`, `gauge`), `strop`, `gripsack`, `tauten`, `duckdb`, and commodity coding agents (`agy`, `claude`, `pi`, Go work shims like `bb-adapter` / `gdocs-readback`):

- **Two clean operational tiers (Zero daily signing ceremonies!):**
  1. **Local Daily Work (Zero Friction):** `tally record`, `tally ingest`, `tally stale`, `tally packet`, `tally gate run`, `tally seal`, `tally hook`, and local Go adapters/hooks require **zero signing keys and zero YubiKey/passphrase prompts**. Fast `< 15 ms` cooperative hooks provide live session hygiene and 4-state XDG `O_APPEND` telemetry.
  2. **Merge / CI Gate (`tally verify <base>..<head>`):** Default mode is **keyless hermetic CI re-execution (`--exec`)** — zero local signing required for ordinary code PRs! Detached `Operator(base)` SSH/GPG signatures (`ssh-agent` / hardware key / TTY prompt — never plaintext keys on disk!) are needed **only** when modifying Plane-B policy/trust files (or via `CODEOWNERS`-gated `--allow-policy-change`), pruning Plane-A history, or issuing explicit `HumanAttested` / `BreakGlassWaiver` sign-offs.
- **100% model-free, network-free & domain-agnostic:** Zero `"net"` authority anywhere in `tauten.v2.toml`, offline detached Ed25519 / OpenSSH `SSHSIG` verification, and **zero hardcoded domain nouns** in Rust—every project's vocabulary of kinds and typed link relations lives as user data in `.tally/schema.toml`.

---

## Five Universal Mathematical Primitives

| # | Primitive | Mathematical Object & Key Guarantee |
| :--- | :--- | :--- |
| **1** | **Closed Pin Algebra ($\Pi$)** | `SlicePin \| TreePin \| RecordPin \| BlobPin \| ProductPin` evaluated in `TimelessVerify` (repo-integrity, zero `Clock`) vs `LiveAt(t_now)` (live pre-flight advisory over explicit `LocalRepos` + `TTL`). 4-way `SlicePin`: `Intact -> Yes` on disjoint within-file edits; `Moved -> Yes` **strictly within the same path or verified Git rename** (unrenamed path deletion forces `Gone -> No`); `Modified \| AmbiguousDuplicate -> Unknown` (*Stale*, never `No`); `Gone -> No`. Real-bytes-only `tally ingest` renewal into portable `.tally/blobs/` CAS and `GIT_NO_LAZY_FETCH=1` promisor safety. |
| **2** | **Universal Judgment DAG ($\mathcal{K}$), Principals & Kleene Fixpoint** | Open `.tally/schema.toml` judgments (`Reported \| Witnessed \| HumanAttested`, with `Draft` in local scratch and immutable content-addressed `Active` files in Plane A) unified with `Mechanical` `Receipt` nodes. Ordered principals (`AgentUntrusted < HostSession < TrustedVerifier < Operator`) enforce **principal-ordered curation** (`principal(event) >= principal(target)`), honest local-only `Witnessed` (`Reported` on other clones), **hereditary `is_verified_standing`**, `Superseded -> Unknown` (*Stale*) vs `Retired -> No`, and **monotone Kleene fixed-point iteration** (`kleene_fixpoint_unique_and_order_independent`). |
| **3** | **Unified Boundary Admission ($\mathsf{Admit}$) & Single Closure $M$** | One `Obligation` schema (`mount_globs` $M$, `toolchain_closure_digest`, `accept`, `verifier`, self-contained `controls`, `mode`). Collapses inputs to **ONE single mounted set $M$**: owed iff `tree(head) ↾ M != tree(base) ↾ M`, keyed by portable `input_digest = sha256(tree(head) ↾ M \|\| toolchain_closure \|\| gate_toml)`. Honest multi-target `Account` (`stale` pins & $C \ge 1$ negative controls), interval-containment `DirectRead` (`[lo, hi) ⊆ [a, b)`) vs `DelegatedRead` under `current_cut + 1`, single-tree `BreakGlassWaiver`, and 4-state XDG `O_APPEND` soak telemetry. |
| **4** | **Two-Plane Git Ledger & Total Run Semilattice ($\mathcal{R}$)** | **Plane A** content-addressed grow-only artifacts (`.tally/blobs/sha256/<ab>/<sha>.blob`, `.tally/records/<kind>/<slug>-<sha12>.md`, `.tally/events/<ts>-<sha12>.json`, `.tally/runs/<ym>/<run_id>/<seq>-<kind>-<sha12>.json`, plus rebase-native commit trailers — **zero custom Git notes refs!**) enforced monotone (`planeA(base) ⊆ planeA(head)`) by `verify`. **Plane B** policy/trust (`.tally/{config,schema,trust}.toml`, `.tally/gates/*.toml`) protected by a built-in `Operator(base)` detached-signature invariant. Total `RunStatus` join-semilattice `Open < Active < Closed < Abandoned(Set) < Sealed(Set)`. |
| **5** | **Tree-Addressed Overlay ($I(\text{HEAD:.tally}) \oplus \Delta_{\text{dirty}}$), Projector ($\pi_W$) & Two Membranes** | Zero-pointer `SQLITE_OPEN_READONLY` lookup by `HEAD:.tally` tree OID across 16 concurrent worktrees (`< 15 ms`, zero `CURRENT` thrash), liveness-preserving budget projector $\pi_W$ (with **per-run `AckStale(run_id, record_id)`** so cold runs retain visibility until re-pinned/retired), **allowlist-only** `tally box` (RO `.git` pointer, `core.fsmonitor=false`, `O_NOFOLLOW` `$TALLY_OUTBOX` drain), trailer-based `tally seal`, timeless `tally verify`, and `tally why path:line`. |

---

## The 14 Orthogonal Commands & Collet $\mathcal{B}_2$ Composition ($k \le 3$)

`tally` exposes **14 orthogonal command groups** (`init`, `record`, `find`, `ingest`, `stale`, `impact`, `run`, `witness`, `gate`, `packet`, `box`, `seal`/`verify`, `why`, `hook`/`gc`/`doctor`), each proven necessary by the `33/33` (`T01–T33`) static BFS irredundancy gate (`tests/basis.rs`) **and** verified against the real binary by 1-to-1 behavioral E2E tests (`tests/e2e_basis.rs`). Every `--jsonl` verb emits `Stream<Rec<s>>` (zero outer array envelopes), and source-bearing verbs emit `collet.loc.v1` (`--locs`):

```sh
# 1. Inspect stale (Unknown) or gone/retired (No) pins in seam & jump into strop (k = 2)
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

# 5. Execute ANY coding agent inside allowlist OS containment ($TALLY_OUTBOX stages Reported-only),
#    seal commit trailers + content-addressed hunk manifest on the host (zero signing prompt!),
#    and run keyless timeless zero-trust verification in CI
tally box --allow-agent-net -- claude
tally seal -m "feat: tree-addressed lock-free overlay reader" --cite architecture/overlay-index-a1b2c3d4e5f6
tally verify origin/main..HEAD --exec --jsonl
```

---

## 5-Ring Architecture & Non-Overlapping Formal Verification Matrix

`tally` stays within an advisory **`~15k–25k` prod Rust SLOC** scale band (`~3k–5k` SLOC in Ring 0 `tally-kernel`), builds a static Linux x86_64 `musl` binary, and assigns **one authoritative formal verifier per failure class** (zero overlap, zero quota theater):

| Verifier | Authoritative Failure Class Owned | Gate Contract |
| :--- | :--- | :--- |
| **1. Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []` on Rings 0–2, 4, `host_pure`, `tally-basis-tests`), **zero `"net"` workspace-wide**, zero `Clock` port on `tally verify`, inward DAG, `#[tauten::startup]`, `#[tauten::persisted]`, `#[tauten::must_finish]`, `#[tauten::refined(byte_len <= 16384)]`, `[structure]` ceilings | Zero ratchets, zero baselines, live `tests/tauten-planted/` meta-test |
| **2. Lean 4 (`proofs/` + `Tauten.Calibrate`)** | Unbounded deductive functional proofs of **14 substantive calibrated theorems** across all **5 Ring-0 `tally-kernel` calculi** (`tri_account`, `witness`, `judgment`, `admission`, `packet_provenance`) over Charon/Aeneas-extracted shipped Rust (Kleene fixpoint uniqueness, hereditary standing, interval witness containment, single-mount $M$ admission, per-run packet liveness) | Zero `sorry`, axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$, `failures = 0`, **`< 2 min`** |
| **3. Alloy 6 (`models/relational/TallyAdversary.als`)** | **Reviewed from outside once, found unsound, and repaired by class; no RFC work builds on it until the questions in RFC 5 §4.1 are answered, and the flow's objective checks will replace it.** Bounded temporal **multi-PR adversary state machine** (`bounded-model`, at most 6 commits): ancestry and no rollback for merges through `verify`, `Operator(base)` Plane-B protection with approvals bound to the contents (base policy, head policy), leaked, rotated and revoked keys, the owner's policy override, operator attestations and waivers of a gate, Plane-A monotonicity, principal-ordered curation, per-run `AckStale`, hereditary standing, and single-mounted-set $M$ gate soundness against a ground-truth execution oracle. Not modelled: `Audit` mode, `DemoteToAdvisory`, force-pushes, other repositories, clones with unpushed work, every verb but `verify`, and the Kleene fixpoint (planned in Lean, `Judgment.lean`) | `models/relational/calibrate.py`: every `check` is UNSAT, every `HappyPath_*`, `Attack_*` (submitted and refused) and `Limit_*` `run` is SAT, every change in `controls.json` is noticed, every predicate replaced by true or by false is noticed, and the tauten alloy-referee, which generates all mutants itself, reports no dead clause or flag without a written reason |
| **4. TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process interleaving & power-loss crash consistency for `OverlayIndex.tla` (multi-worktree `HEAD:.tally` tree-hash RO snapshots + atomic `rename` + local `gc`, zero `CURRENT` pointer) and `SealCommit.tla` (`$TALLY_OUTBOX` `O_NOFOLLOW` drain + `flock`/parent-CAS `seal` + trailers/`.tally/blobs/` + Plane-A merge) | Models pass + every `models/protocols/mutants/*.cfg` fails on its `\* expect:` invariant |
| **5. Surgical `#[cfg(kani)]` + `libFuzzer` + Crash Fakes** | Bit-precise Ring 1–3 boundary parsers (`schema.toml`, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`LedgerEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, detached Ed25519/`SSHSIG` envelopes, JSONL wire types) & `MemFs::explore_cuts` crash parity | Zero panics/OOB + exhaustive `MemFs::explore_cuts` parity with `RealFs` |
| **6. Basis & E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | Domain-outcome workflow completeness (`T01–T33` at $k \le 3$, Collet C1–C5), 14-command Tier-1 deletion irredundancy, **and** 1-to-1 executable behavioral E2E tests against the real `tally` binary | Pure BFS (`effects = []`) + `check_basis_e2e.py` 1-to-1 E2E pass (`33/33`) |

---

## Explicit Permanent Exclusions (Anti-Over-Indexing Law)

- **Zero org-specific flows or hardcoded domain nouns:** No `tally fact`, no `tally draft`, no `tally flow`, no `.tally/sources.toml` crawler scheduler, no `DenyCommandPattern` / `wait-loop` / `chat-shape` / `brief-check` heuristics, and zero hardcoded domain nouns in Rust types or `T01–T33`.
- **Zero interactive chat TUIs, LLM APIs, or network I/O:** Interactive agent loops live in external products (`agy`, `claude`, `pi`, standalone `writfold-dev` harness) and compose via `tally packet`, `tally witness`, `tally box`, `tally seal`, `tally verify`, `tally hook`, and `--jsonl`/`--locs`.
- **Zero CMDB ontologies or custom query DSLs:** Code structure lives in the repo (`Cargo.toml`, `tauten.v2.toml`); open-schema graph & analytical queries run in `duckdb` over `tally find --jsonl`.

---

## Documentation

- [AGENTS.md](AGENTS.md) — Iron Laws, low-friction two-tier trust boundaries, advisory scale bands, zero-domain-nouns law, and 6-verifier gate discipline.
- [RFC Registry](docs/rfcs/README.md) — The 5 accepted clean-slate RFCs governing Tally 1.0.
- [Decision brief](docs/decision-brief.md) and [world charter](docs/world-charter.md) — The brief is a draft awaiting the owner; the charter was accepted by the owner on 1 January 2027, as proposed. See also the [design inventory](docs/world-inventory.md) they cite, and the [family seam ledger](docs/family/seam-ledger.md).
- [The Living Model](docs/model/README.md) — Physical substrates, multi-PR adversary transition system, 5 universal primitives, axioms (`M1–M3`, `W1–W8`), `T01–T33` completeness basis, and verification architecture.
- [Executable Alloy 6 Adversary Model](models/relational/TallyAdversary.als) — Bounded temporal model of `tally verify` against a multi-PR adversary, with its assumptions, limits and unmodelled parts listed in the header. Run it with [`calibrate.py`](models/relational/calibrate.py).

## License

MIT — see [LICENSE](LICENSE).
