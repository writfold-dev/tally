# Architecture & Verification Boundaries

`tally` is a strict **5-ring, zero-ratchet Tauten v2** Rust workspace (~18,000 prod Rust SLOC target, static Linux x86_64 `musl` binary, zero `"net"` authority anywhere).

## The 5 Rings (Inward Dependencies Only)

```text
  [Edge: crates/tally]  ──►  #[tauten::startup] minting narrow tauten::cap slices (zero "net")
         │
         ▼
  [Ring 4: tally-cli]   ──►  effects = []   | clap CLI (~14 commands), Output injection, thin hooks (<1k SLOC)
         │
         ▼
  [Ring 3: tally-host]  ──►  narrow caps    | gix ODB/blame/diff, atomic FS, rusqlite RO/RW, bwrap+seccomp
         │                   (host_pure=[]) |
         ▼
  [Ring 2: tally-engine]──►  effects = []   | Port traits + crash-exploring fakes; overlay, gate, seal, verify, gc
         │
         ▼
  [Ring 1: tally-records]──► effects = []   | Closed 4-sort codecs, path-determined IDs, #[tauten::persisted] JSONL/Loc
         │
         ▼
  [Ring 0: tally-kernel]──►  effects = []   | no_std, 0 deps, ~3.5k SLOC, 5 calculi proved in Lean 4 (< 2 min)
```

## The 5 Ring-0 Calculi (`crates/tally-kernel`)

1. **`witness`:** Evaluates `CodePin | TreePin | RecordPin | BlobPin` $\to$ `Fresh | Moved | Changed | Gone | Unknown`.
2. **`account` & `tri`:** Accounted Kleene-3 (`No | Unknown | Yes`) + Law U remainder accounting + negative-control refusal check.
3. **`evidence`:** Grade semilattice (`Reported < Attested < Verified`), anti-laundering, commutative run-event fold, cross-worktree receipt reuse by `(gate_id, def_digest, tree_scope_sha)`.
4. **`packet`:** Budget-monotone handover projector $\pi_W$ with strict required-tier dominance and `complete` / `omitted_required` accounting.
5. **`provenance` & `authority`:** Rebase-surviving `why path:line` resolution (`Current | MovedByContent | MovedByHop | Unrecorded`) + `box` RO-mount and `seal` CAS/gate admission.

## Non-Overlapping Verification Boundaries

| Tool | Boundary Owned | Gate / Stop Rule |
| :--- | :--- | :--- |
| **Tauten v2.11 (`cargo tauten check`)** | Effect purity (`effects = []`), DAG edges, startup capabilities, persisted schema lock, linear handles, structure ceilings | **Zero ratchets, zero baselines**, proven live via `tests/tauten-planted/` |
| **Lean 4 (`cargo tauten proofs`)** | Ring 0 `tally-kernel` extracted via Charon/Aeneas + in-Lean `Tauten.Calibrate` | Axioms $\subseteq$ `{propext, Classical.choice, Quot.sound}`; `failures=0`; **< 2 min** wall clock |
| **`tests/basis.rs`** | Executable completeness (`T01–T24`, $k \le 3$, C1–C5) & Tier-1 irredundancy | Pure (`effects = []`); blocks redundant commands/sorts |
| **`libFuzzer` + surgical `#[cfg(kani)]`** | Ring 1 frontmatter/JSON/diff-hunk parsers & Ring 2/3 path/glob canonicalizers | Bounded bit-precise safety |
| **Crash-exploring fakes + OS conformance** | Ring 2/3 ports (`MemFs` vs `RealFs`, lock-free SQLite overlay, `bwrap`) | Exhaustive crash cuts + 16-thread zero-`SQLITE_BUSY` stress |
| **Offline E2E** | Real `tally` binary + real `git` + real `bwrap` + Collet/DuckDB pipes | Sandbox `HOME`, deterministic fixtures |

## Permanent Exclusions

- Interactive LLM chat TUIs, provider OAuth/SSE loops, subagent orchestrators (separate `writfold-dev` harness product).
- Any `"net"` authority or LLM API client inside `tally`.
- Hand-maintained CMDB/asset ontologies, `.vocab` Alloy DSLs, Vim/VSCode ontology plugins.
- Prose checklists, delivery modes, built-in Vale profiles, flow-enforcement DSLs, web crawlers.
