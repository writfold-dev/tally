# Architecture (`~15k–25k` Advisory SLOC, 5 Rings, Zero Ratchets, Zero `"net"`)

`tally` is a strict **5-ring, zero-ratchet Tauten v2.11** Rust workspace (`~15k–25k` advisory prod Rust SLOC scale band, static Linux x86_64 `musl` binary, **zero `"net"` authority** anywhere, **zero hardcoded domain nouns**, and **zero harness nouns below Ring 4**).

---

## 1. The 5 Rings & Advisory Scale Bands

```text
  [Edge: crates/tally]          #[tauten::startup] minting narrow tauten::cap slices (zero "net"!)
         │                      (tally hook < 1,000 SLOC)
         ▼
  [Ring 4: tally-cli]           effects = []   | 14 orthogonal CLI command groups, Output injection, thin hook translators
         │
         ▼
  [Ring 3: tally-host]          narrow caps    | offline gix (GIT_NO_LAZY_FETCH=1, --git-dir + core.fsmonitor=false),
         │                      (host_pure=[]) | O_NOFOLLOW outbox drain, O_APPEND XDG telemetry & spool, tree-SHA rusqlite
         ▼                                     | RO/RW, allowlist bwrap+seccomp (--tmpfs /, tree|M RO), SSH/GPG detached sigs
  [Ring 2: tally-engine]        effects = []   | Narrow ports + crash fakes; tree-SHA overlay, same-path 4-way SlicePin,
         │                                     | single-mount M gate driver, interval witness, per-run packet, timeless verify
         ▼
  [Ring 1: tally-records]       effects = []   | schema.toml & trust.toml (detached Ed25519/SSHSIG verify), content-addressed
         │                                     | Plane-A Markdown/events/runs (<=16KiB), #[tauten::persisted] JSONL/Locs
         ▼
  [Ring 0: tally-kernel]        effects = []   | #![no_std], 0 deps, ~3k-5k SLOC, 5 pure calculi, 14 Lean 4 theorems (< 2m)
```

---

## 2. The 5 Pure Ring-0 Calculi (`crates/tally-kernel`, `~3k–5k` SLOC, 14 Substantive Theorems)

1. **`tri_account`:** Honest multi-target `MultiTargetAccount` (`judged + remainder == total_targets` across $N$ pins and $C$ controls), `eval_gate_outcome` (`ExitZero` + non-vacuous self-contained controls `total_controls >= 1 || allow_uncontrolled`), and 4-state sensor soak promotion (`can_promote_soak`).
2. **`witness`:** Closed Pin Algebra $\Pi$ (`SlicePin | TreePin | RecordPin | BlobPin | ProductPin`), **same-path / verified-git-rename 4-way `SlicePin`** (`Intact -> Yes`, same-path/renamed `Moved -> Yes`, `Modified/Ambiguous -> Unknown` *Stale*, unrenamed deletion `Gone -> No`), dual `EvalMode::{TimelessVerify, LiveAt}`, interval-containment `DirectRead([a, b))` covering `[lo, hi) ⊆ [a, b)` vs `DelegatedRead`, and monotone `advance_cut` (`current_cut + 1`).
3. **`judgment`:** Unified `AuthoredJudgment` (`Reported | Witnessed | HumanAttested`) & `MechanicalReceipt` DAG nodes, ordered principals (`AgentUntrusted < HostSession < TrustedVerifier < Operator`) enforcing `principal(event) >= principal(target)`, softened `Superseded -> Unknown` vs `Retired -> No`, **25-line monotone Kleene fixed-point iteration** (`kleene_fixpoint_unique_and_order_independent`), **hereditary `is_verified_standing`**, and total `RunStatus` / `RecordLifecycle` join-semilattices.
4. **`admission`:** Multi-PR zero-trust `verify_range` enforcing `is_ancestor(base, head)`, built-in `Operator(base)` Plane-B detached-signature guard, Plane-A monotonicity (`planeA(base) ⊆ planeA(head)`), **single mounted closure $M$** (`owed <=> tree(head) ↾ M != tree(base) ↾ M`, portable `input_digest`), single-tree `BreakGlassWaiver` over non-circular `content_tree_sha`, and `Stratum::RemediationAndRead` deadlock freedom.
5. **`packet_provenance`:** Per-run `AckStale(run_id, record_id)` liveness-preserving budget projector $\pi_W$, **allowlist-only `box_plan`** (`--tmpfs /`, RO `.git` pointer & `.tally`), `O_NOFOLLOW` regular-file `$TALLY_OUTBOX` `Reported`-only promoter, parent-CAS `admit_seal`, and trailer/hunk `resolve_why`.

---

## 3. Physical Storage Partitioning (Content-Addressed Two-Plane Git vs Local Derived vs Non-Git XDG)

| Plane | Path | Persistence & Concurrency Discipline |
| :--- | :--- | :--- |
| **Git Plane A (Grow-Only Content-Addressed Semilattice)** | `.tally/{blobs/sha256/, records/<k>/<slug>-<sha12>.md, events/<ts>-<sha12>.json, runs/<ym>/<id>/<seq>-<k>-<sha12>.json}` + `Tally-*` commit trailers | Content-addressed filenames (zero add/add slug collisions), detached `.sig` sidecars over domain-tagged raw bytes, **zero custom Git notes refs**, enforced monotone (`planeA(base) ⊆ planeA(head)`) by `verify` |
| **Git Plane B (`Operator(base)`-Protected Policy & Trust)** | `.tally/{config.toml, schema.toml, trust.toml, gates/*.toml}` | Protected by built-in `Operator(base)` detached signature (via SSH/GPG `ssh-agent`/TTY — **zero plaintext private keys on disk!**) or `CODEOWNERS`-gated `--allow-policy-change` |
| **Derived Multi-Worktree Local State** | `.git/tally/{indexes/, drafts/, outbox/, worktrees/, scratch/, seal.lock}` | Direct `HEAD:.tally` tree-OID lookup `index-<tally_tree_sha>.sqlite` (`SQLITE_OPEN_READONLY`, **zero `CURRENT` pointer**), mutable local `Draft` scratch, `O_NOFOLLOW` `$TALLY_OUTBOX` staging, cleaned by local-only `tally gc` |
| **Non-Git Ephemeral Spool & Sensors** | `$XDG_STATE_HOME/tally/{spool/, telemetry/, traces/}` | Non-cited verifier stdout/stderr spill logs **only**, atomic `O_APPEND` (`<= 4096` B) 4-state `HookEventRow` JSONL, and session-local interval witness traces — **zero `git status` dirtiness** |

---

## 4. Permanent Exclusions (Anti-Over-Indexing Law)

- **Zero org-specific commands, domain nouns, or Ring-0 harness nouns:** No `tally fact`, `tally draft`, `tally flow`, `.tally/sources.toml` crawlers, `DenyCommandPattern`/`wait-loop`/`chat-shape`/`brief-check` heuristics, custom Git notes refs, digest-only renewal flags, or hardcoded domain/harness nouns in Ring 0–2 Rust types or `T01–T33`.
- **Zero chat TUIs, LLM APIs, plaintext key stores, or `"net"` capabilities:** External coding agents (`agy`, `claude`, `pi`, Go shims) integrate via `tally packet`, `tally witness`, `tally box`, `tally seal`, `tally verify`, `tally hook`, and `--jsonl`/`--locs`.
- **Zero CMDB ontologies or custom query languages:** Open-schema analytical and recursive graph queries execute directly in `duckdb` over `tally find --jsonl`.
