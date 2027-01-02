# Charter amendment: tally v1 (Scope narrowing & two-machine continuity)

Status: **proposed to the owner, unsigned.**
Amends: [docs/world-charter.md](../world-charter.md) (accepted by the owner on 1 January 2027, as proposed; repaired model on `fix/alloy-foundations`).
Proposed replacement world: [docs/v1/world-charter.md](world-charter.md).
Proposed brief: [docs/v1/decision-brief.md](decision-brief.md).

> **Important:** Until the owner signs this amendment below, the accepted charter at `docs/world-charter.md` remains the charter in force. This table accounts for every objective, decision, assumption, and verb of that accepted charter so the owner's signature covers the narrowed Scope (a) knowingly.

---

## 1. Objectives of the accepted charter

| Item | Accepted charter (1 Jan 2027) | Disposition | v1 replacement / reason |
|---|---|---|---|
| `O1` | Evidence cannot be made up or lost (operator signatures, verifier-signed receipts, key rotation) | **changed** | Re-scoped to `O1` (immutable content-addressed Plane-A integrity + honest `verify_range` over raw bytes with zero unsigned `"hermetic"` bypass). Cryptographic operator/verifier key ceremonies split out to a future `policy` tool. |
| `O2` | Controllability: keys (recover from lost/leaked key via offline root key) | **dropped** | Key management and trust-root rotation split out to a separate future `policy` tool. Replaced in v1 by `O2` (4-way `SlicePin` staleness, Kleene standing, and base-anchored single-closure $M$ admission). |
| `O3` | Closure across the seam (`haft` hooks/box/packet and `kerf` citations/repin) | **changed** | Re-scoped to `O3` (lossless `laptop` ↔ rotating ephemeral machine handover + deterministic concurrent-run reconciliation + byte-bounded `packet` + standard JSONL seams `tally.record.v1`, `tally.packet.v1`, `tally.impact.v1`, `collet.loc.v1`). Hook and sandbox seams move to future `box`/`policy` tools. |

---

## 2. Decisions of the accepted charter (`D1`–`D7`, `F1`–`F9`)

| ID | Accepted charter row | Disposition | Reason in v1 |
|---|---|---|---|
| `D1` | Section 1 is the world (9 entities, 2 membranes, 8 durable stores) | **changed** | Narrowed to 1 authority boundary (`git-epistemic-ledger`), 1 durable store (`plane_a_records` at `.tally/records`), ephemeral rebuildable `overlay_index`, and rotating ephemeral machines. |
| `D2` | Unsigned local receipts (contested) | **changed** | Unsigned `"hermetic": true` bypass is permanently refused; `gate check` verifies live mounted-tree digest + non-vacuous negative control against base-anchored `.tally/gates/*.toml` without daily key prompts. |
| `D3` | Who may revoke and enrol keys (contested) | **dropped** | Key ceremonies split out to a separate future `policy` tool. |
| `D4` | Effect of revoking a key on signed records (contested) | **dropped** | Key ceremonies split out to a separate future `policy` tool. |
| `D5` | Hook contract with `haft` (contested) | **dropped** | Machine-local hook/telemetry/alert side stores dropped so ephemeral space machines lose nothing durable. |
| `D6` | Who owns the sandbox (contested) | **dropped** | OS sandboxing (`box`) and candidate worktrees split out to a dedicated containment tool. |
| `D7` | Neutral citation record from `kerf` (contested) | **kept** | Neutral `(path, digest, span, text)` mapping stays compatible with `tally.record.v1` and `collet.loc.v1`. |
| `F1` | `O1` actors (all without an enrolled key) | **changed** | No enrolled keys in v1; actors are human engineer, coding agent, and outside host/crash/tamper actor. |
| `F2` | Platform policy override as last resort for root key | **dropped** | Replaced in v1 by base-anchored gate comparison surfacing loosened `.tally/gates/*.toml` in Git diff review. |
| `F3` | Risk of command / leaving the box | **dropped** | Split out with OS sandboxing (`box`). |
| `F4` | Content hash is SHA-256 over raw bytes | **kept** | Unchanged (`AS1`, canonical record IDs, `SlicePin` hashes, and mounted tree digests). |
| `F5` | Leaving the box (operator stages) | **dropped** | Split out with OS sandboxing (`box`). |
| `F6` | Collet CLI grammar and `collet.loc.v1` | **kept** | Unchanged (`stale`/`find`/`impact` emit 7-field `collet.loc.v1`). |
| `F7` | Grant of consent as a tally record (deferred) | **dropped** | Split out with hooks/`box`. |
| `F8` | Formatting-only automatic pin renewal (deferred) | **kept** | Remains refused: `Moved` matches only identical slice bytes shifted uniquely within the same path. |
| `F9` | Permanent refusals about keys (deferred) | **dropped** | Split out with `policy`. |

---

## 3. Assumptions of the accepted charter

| ID | Accepted charter assumption | Disposition | Reason in v1 |
|---|---|---|---|
| `AS1` | Signatures and SHA-256 cannot be forged | **changed** | Narrowed to SHA-256 collision resistance (no cryptographic signatures in v1). |
| `AS2` | The sandbox holds | **dropped** | Replaced by explicit filesystem crash semantics (`AS2`: temp + file `fsync` + `rename` with allowed whole-loss before return and hash-detected corruption at final paths). |
| `AS3` | Platform's reviewer account is the owner's | **changed** | Replaced by Git object transport (`AS3`) plus explicit acknowledgment that in-tree `.tally/gates/*.toml` edits are gated by base-vs-head checks and Git diff review. |

---

## 4. Verbs of the accepted charter (and v1 primitive set)

| Verb | Accepted charter status | Disposition | Reason in v1 |
|---|---|---|---|
| `record` | Changes | **kept** | Core Plane-A record writer (`.tally/records/<sha256>.json`). |
| `record --attest` | Changes | **dropped** | Operator key signing split out to future `policy` tool. |
| `ingest` | Changes | **dropped** | Deferred out of v1; code slices are pinned directly via `SlicePin`. |
| `box` | Changes | **dropped** | OS containment and candidate worktrees split out to dedicated sandbox tool. |
| `seal` | Changes | **dropped** | Replaced by ordinary Git commits + `verify` / `gate check` (zero local locks or trailer-seal side state). |
| `stale` | Observes | **kept** | Evaluates 4-way `SlicePin` staleness and emits `collet.loc.v1`. |
| `gate status` | Observes | **kept** | Part of `gate` (`check \| run \| status`). |
| `gate run` | Both | **kept** | Part of `gate`; writes verified gate evidence to `plane_a_records`. |
| `verify` | Observes | **changed** | Honest `verify_range` over all commits in `base..head` and live tree bytes, plus `--repair` to restore damaged records from Git or clean uncommitted corrupt files / `.tmp-*` debris. |
| `packet` | Observes | **kept** | Deterministic byte-bounded handover projection (`tally.packet.v1`). |
| `hook` | Both | **dropped** | Machine-local hook/telemetry/trace/alert stores dropped for ephemeral machine continuity. |
| `init` | *(added in v1)* | **added** | Initializes `.tally/records` cleanly and idempotently. |
| `run` | *(added in v1)* | **added** | Immutable content-addressed run lifecycle records (`start \| checkpoint \| close \| list`) with deterministic merge semantics. |
| `find` | *(added in v1)* | **added** | Read-only record search and `--why` path:line provenance lookup (`tally.record.v1`, `collet.loc.v1`). |
| `impact` | *(added in v1)* | **added** | Pure path-impact and base-anchored owed-gate projection (`tally.impact.v1`, `collet.loc.v1`). |
| `gate check` | *(added in v1)* | **added** | Pure single-closure $M$ admission check comparing candidate against `base ∪ head` obligations and surfacing loosened gates. |

---

## 5. Owner signature block

Signing below accepts this amendment replacing `docs/world-charter.md` (1 January 2027) with `docs/v1/world-charter.md`, explicitly confirming narrowed Scope (a) (splitting trust-root signing to future `policy`, OS sandboxing to future `box`, and dropping candidate worktrees and machine-local durable stores):

- **Decision:** `[ ] Accepted` / `[ ] Rejected` / `[ ] Accepted with changes`
- **Owner's words:** *(pending owner sign-off)*
- **Date:** *(pending)*
- **Where said:** *(pending)*
