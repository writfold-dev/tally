# The froe manifest of tally: sources, gaps and machine loss

[`froe.toml`](../froe.toml) describes the design for the boundary gate [froe](https://github.com/tauten-dev/froe) (read at `5064182`, `schema_version = 1`). It was written from the documents on `main` at `96da9b6`. There is no code, so every entry is an intention. Nothing here decides scope, and the manifest is not to be changed to make the gate pass.

`R1` to `R5` are the RFCs in the order model, kernel, index and gates, box and seal, verification. `V`, `N`, `X`, `R10` and similar row ids are from [the inventory](world-inventory.md); `A`, `C`, `D` rows are from [the seam ledger](family/seam-ledger.md), except `D1` to `D7` after the word charter.

## 1. What froe says

**Refused**, exit 1: 15 findings. The full output is in the pull request that added this file.

| Finding | What it splits off | Do the documents support that split? |
|---|---|---|
| C001: 8 parts | `policy` | **Partly.** Plane A and Plane B are kept apart everywhere (R1, 3.4), and only `init` and `gate promote` write policy. But `verify`, `packet`, `gate status` and others must read both, and no document proposes two tools |
| | `overlay_index` | **No.** It is derived from the ledger (R3, 1.1). It is a store of its own, not a tool |
| | `telemetry` (`hook`, `gate telemetry`) and `traces` (`witness`, `hook`) | **Not stated.** They are separate local state, written only by these verbs and `gc`. `gate promote` reads telemetry to change policy |
| | `drafts`, `spool`, `hygiene_alert` | **No.** They are side stores of `record`, `gate run`, and `hook` with `seal` |
| | `[candidate_worktree, ledger, outbox]` stay together | Only through `box`, and only if taking in the outbox is part of SandboxTx (gap 1). Otherwise `box` is a ninth part |
| C002: 2 boundaries | containment from sealing and merging | RFC 4 calls them Membrane 1 and Membrane 2. Its title, and the charter, treat them as one tool. The charter also says: "Nothing says why one tool holds ledger, sandbox, gates and sealing" (D1) |
| C004: 10 readers | `find`, `stale`, `impact`, `run list`, `run show`, `witness verify`, `gate status`, `packet`, `verify`, `doctor` | **No.** These follow from the parts above. Reading across ledger, policy and index is what the design asks of them (R3, 1.1) |
| B002: 3 stores nobody observes | `candidate_worktree`, `outbox`, `spool` | The gap is real. Work trees are reviewed with `git diff` (R1, `T27`); no tally verb shows an outbox or a log |

`basis` found no derivable verb and no dead flag. That is weak evidence: froe compares effect names, and this manifest chose them. Without the names it calls six verbs aliases by their reads and writes: `record --retire` of `--demote-advisory`, `record --supersedes` of `--repin`, and `run abandon`, `attach`, `checkpoint` and `close` of `record --ack`. The documents give each of them an event of its own, except `run checkpoint`.

**How much hangs on the way it is written.** Five other readings were run and are not committed:

| Reading | Result |
|---|---|
| One boundary instead of two | refused; C002 goes, the 8 parts stay |
| Each verb's writes all in one window | refused, 2 parts: `policy`, and all the rest |
| The same, but `gc` does not join what it cleans | refused, 4 parts: ledger with box, drafts and logs; telemetry, traces and alert; index; policy |
| Only `ledger` and `policy` count as durable | refused, 2 parts: `ledger`, `policy` |
| `box` without the ledger in its transaction | refused, 9 parts |

`policy` is split off in every reading. The other parts depend on gap 1.

The example manifest of tally that froe ships (`examples/suite/tally.froe.toml`) passes. It has 6 verbs where the documents have 38, leaves out `box`, `hook`, `gate` and `verify`, joins ledger, policy and index in shared atomic writes, and has a verb `policy_apply` that is in no document here.

## 2. Where each entry comes from

| Entry | Source |
|---|---|
| `authority` | `AGENTS.md`, section 2 (Ring 3) and Iron Law 3 |
| `authority_boundaries` | R4, sections 1 to 3 |
| Assumptions AS1 to AS3; H1 to H5; platform | charter, section 1; R1, 2.3; `AGENTS.md`, Iron Law 4 |
| `ledger`, `policy` | charter, section 1 (Ledger, Policy); paths from R1, 3.4 and R2, 2.1 |
| `drafts`, `outbox`, `candidate_worktree`, `overlay_index`, `scratch` | R2, 2.1; R3, 1.1; R4, 2.1 |
| `traces`, `telemetry`, `spool` | R2, 2.1; R3, 3.2, 3.4, 3.5 |
| `hygiene_alert` | R3, section 4; R4, 4.1; inventory N33 |
| `seal_lock` | R4, 3.1 |
| `git_history`, `source_tree`, `sibling_repos`, `operator_key` | R4, 3.1; R1, 3.1; R3, 2.1; R1, H4 |
| Objectives | charter, section 2 |
| `init`; `record` and its seven variants | R1, 7.1 (1, 2); R1, 3.2; issue #10; V1 to V8 |
| `find`, `ingest`, `stale`, `impact` | R1, 7.1 (3 to 6); R3, sections 1 and 2; V9 to V12 |
| `run` (7 verbs) | R1, 7.1 (7); R2, 1.3 and 2.1; V13 to V19 |
| `witness` (5 verbs) | R1, 7.1 (8); R3, 3.4; V20 to V24 |
| `gate` (6 verbs) | R1, 7.1 (9); R3, section 3; issues #13, #22; V25 to V30 |
| `packet`, `gc` | R3, sections 4 and 5; V31, V37 |
| `box`, `seal`, `verify`, `why`, `hook`, `doctor` | R4, sections 2 to 4; `AGENTS.md`, trigger table; V32 to V36, V38 |
| Flags | the synopses in the same places; `--title` from the README; `--reason` and `--remediation-ref` of `gate waive` from #13; `--trust-anchor` from R1, 2.1 |
| Seams to haft | ledger A1 to A6, A9, D2 to D4 |
| Seam to kerf | ledger C1; charter D7, option b (contested, provisional) |
| Seams to Collet, adapters, DuckDB, CI, signers, Git | R3, 2.2; README, examples 1 to 5; issue #8; R2, 2.2; R4, 3.1 |

The charter names 11 verbs and points to the inventory for the other 27. All 38 are in the manifest. The entries named `verb [window]` are further writes of the same verb, not commands.

## 3. Gaps in the documents

1. **Which writes belong together.** Only three steps are called transactions: SealTx, SandboxTx and IndexPublishTx. Not said: whether the drain of the outbox is inside SandboxTx ("`SandboxTx::finish` or `tally seal`", R4, 2.2), and what is left after a crash between the two files of `ingest`, the receipt and the log of `gate run`, or the event and the removal in `run abandon --drop-worktree`.
2. **Acts with no verb.** Sign a policy change, rotate or revoke a key, compact the ledger, turn a draft into a record, clear the hygiene alert, build an index (inventory C2). So the manifest has an index that is only ever removed.
3. **`gate attest`**: where its signature goes and which event holds it. No write is claimed for it.
4. **`hygiene_alert`**: no path and no clearing rule (X19).
5. **`run checkpoint`**: no event kind (X24). `run show`, `witness status`, `gate telemetry`: little more than a name; R3, 1.1 lists them as readers, and which store each reads is taken from its group.
6. **`gate promote`**: that it writes the gate file is an inference (V30), and that file needs a signature, which the verb does not mention.
7. **`--demote-advisory`** has an event in R1, 3.4 and none in R2, 2.1 (X24). **`--trust-anchor`** is not in the synopsis of `verify` (X5).
8. **Seams without fields**: the packet, the hook request and reply, the notice of a context cut, the snapshot row. The location row of issue #8 has `label`, which Collet's type does not (ledger, section 6).
9. **What kerf hands over**: RFC 3 has no such input. Charter D7 is not answered.

## 4. What is lost if a machine disappears

The owner works from more than one machine, and some are short-lived.

| Durable thing | Lost with the machine it is on |
|---|---|
| `ledger` | every record, receipt, event and blob not yet committed and pushed |
| `policy` | every change not yet committed and pushed |
| `drafts` | all of them |
| `outbox` | everything a boxed program wrote that the host had not taken in |
| `candidate_worktree` | the whole unsealed result of a box |
| `overlay_index` | nothing: derived from the ledger |
| `traces` | which spans were read directly, and the cut counter |
| `telemetry` | the counts that `gate promote` needs |
| `spool` | the full output of gate runs over 16 KiB |
| `hygiene_alert` | the alert |
| `git_history` (Git's own) | commits not pushed, sealed ones included |
| `operator_key` (not tally's) | the power to sign, if the key was only there |
