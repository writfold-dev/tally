# World inventory: tally

```
Read at:        writfold-dev/tally main 926b658, from an export of that commit, 2027-01-01
Binary used:    none
Same as code?   there is no code: design only
Ran:            nothing
Also read:      issues #1 to #22 (all open); haft 6793c7b and kerf 47b3dd4, for the seam ledger only
Not looked at:  models/relational/ and its copies beyond what section J says; unmerged branches
Written by:     a survey agent; sampled and corrected by the charter's writer (corrections at the end)
Evidence only. Chooses nothing, proposes nothing.
```

**Everything in this file is intended.** The repository holds 38 files: 13 Markdown files, `LICENSE`, `.gitignore`, one Alloy model and 22 altered copies of it. There is no Rust, TOML, Lean, TLA+ or Python file, so `docs/basis/`, `tests/`, `tauten.v2.toml`, `proofs/` and `models/protocols/`, which the prose names in the present tense, do not exist.

**Marks.** `[read]` = a document says it, at the cited line; here it never means that code does it. `[inferred]` = this inventory's conclusion from the cited text. Nothing is `[run]`.

**Citations.** All RFCs are `docs/rfcs/2026-12-31-*.md`: `tR1` model-and-completeness-basis, `tR2` kernel-calculi-and-records, `tR3` lock-free-index-gates-and-packets, `tR4` box-seal-verify-and-bridges, `tR5` verification-boundaries-and-formal-models. `tAG` is `AGENTS.md`, `tRM` is `README.md`, `tTM`, `tCB`, `tAR` and `tVB` are `docs/model/{the-model,completeness-basis,architecture,verification-boundaries}.md`. A number after `:` is a line. `#n` is an issue of this repository. "Ledger" is [docs/family/seam-ledger.md](family/seam-ledger.md).

**Row ids**, never reused: `N` entities, `A` actors, `V` verbs, `X` disagreements, `P` pairings, `R` refusing states, `C` converging verbs, `S` strong statements, `H` concerns. In backticks, `A1`-`A9` and `H1`-`H5` are ids of RFC 1, and `T01`-`T33` are its task numbers.

## A. Entities

Every row is **intended** and exists in prose only. "Name used" is a Rust name used by the prose; no such type exists.

| id | Entity | Definition | Prose | Name used | Mark |
|---|---|---|---|---|---|
| N1 | Judgment (record) | An authored claim in Markdown with a kind, subjects, polarity, links and pins; immutable once `Active` | tR1:130, 134 | `AuthoredJudgment` tR2:72 | [read] |
| N2 | Draft | Mutable local note before promotion, `.git/tally/drafts/` | tR1:133 | in `RecordLifecycle` | [read] |
| N3 | Kind, link type | The project's own vocabulary, in `schema.toml` | tR1:130, tAG:21 | `kind_tag: u32` | [read] |
| N4 | Subject key | A path prefix or symbol slug a judgment or run is about | tR1:130 | `SubjectKey` | [read] |
| N5 | Modality | `Reported`, `Witnessed`, `HumanAttested`; `Mechanical` is only a receipt | tR1:130-131 | `AuthoredModality` | [read] |
| N6 | Polarity | `Affirmative` or `Negative` (a refuted approach) | tR1:130 | `Polarity` | [read] |
| N7 | Lifecycle | `Draft < Active < Superseded(ids) < Retired` | tR1:141, tR2:75-77 | `RecordLifecycle` | [read] |
| N8 | Curation event | `Supersede`, `Retire`, `Repin`, `DemoteToAdvisory` aimed at a judgment | tR1:138-139, 171 | `LedgerEvent` | [read] |
| N9 | Pin | Binding to content: `SlicePin`, `TreePin`, `RecordPin`, `BlobPin`, `ProductPin` | tR1:113-114, tR2:43-47 | `Pin` | [read] |
| N10 | Pin verdict | `Intact`, `Moved`, `Modified`, `AmbiguousDuplicate`, `Gone`, `PromisorMissing`, mapped to yes/unknown/no | tR1:116-120, tR2:48-55 | `Structural`, `Tri` | [read] |
| N11 | Standing | `verified`, `advisory`, `stale`, `refuted`; computed, never stored | tR2:184, tR1:147-149 | `is_verified_standing` | [read] |
| N12 | Blob | Captured bytes or a hunk table, `.tally/blobs/sha256/` | tR1:169, tR3:37 | `Digest32` | [read] |
| N13 | Snapshot, renewal | Events saying when bytes at a URI were seen, or seen again unchanged | tR1:171, tR3:37-40 | `SnapshotMeta`, `ConfirmedNotModified` | [read] |
| N14 | Principal | `AgentUntrusted < HostSession < TrustedVerifier < Operator` | tR1:64-66 | `PrincipalRank` | [read] |
| N15 | Operator key sets | Active, historical, revoked public keys in `trust.toml` | tR1:69-72 | none | [read] |
| N16 | Verifier key | Public key of a CI runner; one set, no history | tR1:73 | none | [read] |
| N17 | Detached signature | `.sig` over domain-tagged raw bytes; five domains | tR2:172-179 | none | [read] |
| N18 | Trust root | Plane-B trust data, read from the base commit | tR1:68 | `TrustRoot(base)` | [read] |
| N19 | Plane A | Grow-only ledger files: blobs, records, events, runs | tR1:168-173 | none | [read] |
| N20 | Plane B | Policy: `config`, `schema`, `trust`, `gates/*.toml` | tR1:174 | none | [read] |
| N21 | Obligation (gate) | Check with boundary, mode, accepted evidence, mounted files, verifier, controls, soak rule | tR1:153, tR3:51-83 | `GateObligation` tR2:98 | [read] |
| N22 | Boundary | `Mutate`, `Seal`, `Egress` | tR2:96 | `Boundary` | [read] |
| N23 | Mode | `audit` or `enforce` | tR2:96, tR3:56 | `Mode` | [read] |
| N24 | Negative control | A command or overlay that the gate must refuse | tR1:159, tR3:74-78 | `ControlSummary` | [read] |
| N25 | Input digest | Hash of mounted tree, toolchain digest and gate file | tR1:154-155 | `input_digest` | [read] |
| N26 | Receipt | Result of a gate run; the only `Mechanical` evidence | tR1:131, tR2:100 | `RunEvent::Receipt`, `ReceiptEvidence` | [read] |
| N27 | Operator attestation of a gate | A signed human answer in place of a run | tR2:110, tR4:70 | none | [read] |
| N28 | Break-glass waiver | Signed exception for one gate and one content tree | tR1:163-164, tR2:101 | `BreakGlassWaiver` | [read] |
| N29 | Run | A work stream with subjects and events | tR1:172, 236 | `RunStatus`, `RunEvent` | [read] |
| N30 | Acknowledgement | "This run has seen that stale record" | tR1:180, tR3:126 | `RunEvent::AckStale` | [read] |
| N31 | Session trace | Local log of byte spans read directly or by a child | tR1:160-162, tR3:105-107 | `TraceEntry` | [read] |
| N32 | Cut | Counter raised at a context compaction | tR1:162, tR3:108 | `current_cut` | [read] |
| N33 | Hygiene alert | Local flag: a guarded scope was written outside the hook | tR4:86, tR3:122 | `UnconditionedMutate` | [read] |
| N34 | Sensor row | One hook decision, four states | tR3:111 | `HookEventRow` | [read] |
| N35 | Packet | Bounded context for an agent, in five tiers | tR3:116-125 | `PacketRecord` #8 | [read] |
| N36 | Box | `bwrap` sandbox around a command | tR4:25-34 | `SandboxTx` | [read] |
| N37 | Candidate tree, baseline | The box's own worktree; the user's tree, kept as it was | tR4:26 | `W_cand`, `W_0` | [read] |
| N38 | Outbox entry | A draft written in the box, taken in on the host as `Reported` | tR4:40-42 | `OutboxEntry` | [read] |
| N39 | Seal | Commit with `Tally-*` trailers, hunk blob and seal event | tR4:48-58 | `SealTx`, `RunEvent::Seal` | [read] |
| N40 | Commit range | `base..head`, the object `verify` judges | tR4:61 | `RangeFacts` tR2:97 | [read] |
| N41 | Index snapshot | SQLite file named by the `.tally` tree hash | tR3:14-22 | `IndexPublishTx` | [read] |
| N42 | Mounted repository | Sibling repository read offline by alias | tR3:29 | `LocalRepos` | [read] |
| N43 | Provenance answer | `Current`, `MovedByContent`, `MovedByHop`, `Unrecorded` for a line | tR4:73 | `resolve_why` | [read] |

**Shell commands and their risk.** No entity exists. A search of all documents and issues for "risk" and "classif" finds only the verdict words of `why` and `PromisorMissing`. The prose has boundary names (row 22) but no rule that maps a command to one (section D, X1).

## B. Outside actors

Ids `A1` to `A9` in backticks inside a cell are the adversary ids of tR1:80-90, not rows of this table.

| id | Actor | What it can change without the tool | Source | Mark |
|---|---|---|---|---|
| A1 | Coding agent, unboxed (`A1`, `A3`) | Any file it can write, including `.tally/`: receipts, events, policy, traces; then open a PR | tR1:82, 84, 93; tRM:16 | [read] |
| A2 | Coding agent, boxed | The candidate tree and the outbox; may plant symlinks, FIFOs, hard links | tR1:86, tR4:28-42 | [read] |
| A3 | PR author / target branch | Arbitrary commits that touch code, Plane A and Plane B; several PRs in a row | tR1:93 | [read] |
| A4 | Human operator | Anything; holds keys; edits policy by hand | tR1:24-26, tTM:21 | [read] |
| A5 | Platform reviewer (`CODEOWNERS`) | Lets a policy diff in without a signature, through `--allow-policy-change` | tR1:95, tR4:65 | [read] |
| A6 | CI runner | Runs `verify`; may hold a verifier key | tR1:73, 104 | [read] |
| A7 | Another worktree or clone | Adds ledger files at the same time; `git merge` joins them | tR1:87, 280 | [read] |
| A8 | Git itself (rebase, amend, cherry-pick) | Moves commits; trailers must survive | tR1:279, tR4:73 | [read] |
| A9 | Editors, `cargo fmt`, renames | The slices that pins point at | tR1:119 | [read] |
| A10 | External documents, sibling repositories | Change under a `BlobPin` or `ProductPin` | tR1:83, 121-123 | [read] |
| A11 | External adapters (`gdocs-readback`, `bb-adapter`, `xh`, `reel`) | Supply the bytes and the URI that `ingest` believes | tR1:123 | [read] |
| A12 | Clock | Expires `BlobPin`s in live mode only | tR1:89, tR2:57-58 | [read] |
| A13 | Crash, power loss | Interrupts index, seal and drain writes | tR1:101, tR5:82-90 | [read] |
| A14 | Holder of a stolen key | **Not in the adversary list `A1`-`A9`** (tR1:80-90). `H4` assumes it away (tR1:104); tR1:93 limits the adversary to "inability to forge detached signatures of honest keys". Only the revocation rule (tR1:72, 76) implies such a holder | see G, defect 3 | [read] |

## C. Verbs

### C1. As intended

Counted per user-invocable operation: 38 in 14 command groups. `designed` = an RFC says what it reads, writes, emits or refuses. `mentioned` = an RFC gives only the name or a table cell. Kind: W = changes the world, O = observes, WO = both. Every `--jsonl` form is one object per line (tR2:183); row names come from #8, which gives no field lists except for `ColletLocV1`.

| id | Verb | Reads -> writes; emits | Refuses when | Kind | Status, source | Mark |
|---|---|---|---|---|---|---|
| V1 | `init` | -> `config`, `schema`, `trust.toml`, `gates/` | not stated | W | designed (one line) tR1:230; #10 adds "idempotently" | [read] |
| V2 | `record` (`--kind --negative --couple --link --stdin-pin`) | sources -> `records/<kind>/<slug>-<sha12>.md`, or a draft, or the outbox in a box; `Rec<Judgment>` | not stated for bad input | W | designed tR1:231, 253-256 | [read] |
| V3 | `record --attest` | record -> `.sig` beside it | no operator key presence | W | designed tR1:231, tR3:101 | [read] |
| V4 | `record --supersedes <id>` | -> new record superseding the old | rank below target | W | designed tR1:139, 231 | [read] |
| V5 | `record --retire` | -> event | rank below target | W | designed tR1:139, 231 | [read] |
| V6 | `record --repin` | -> event | rank below target | W | designed tR1:139, 231 | [read] |
| V7 | `record --demote-advisory` | -> event; item drops to tier 5 | rank below target | W | designed tR1:139, tR3:125 | [read] |
| V8 | `record --ack <id> [--run]` | -> `AckStale` in the run | not stated | W | designed tR3:127 | [read] |
| V9 | `find` | index + dirty files -> `JudgmentRow`, `--locs` | never, by design | O | designed tR1:232, tR3:18-22 | [read] |
| V10 | `ingest --uri [--max-bytes --ttl]` | stdin -> blob and `SnapshotMeta`, or `ConfirmedNotModified`; `SnapshotMetaRow` | input over the byte limit | W | designed tR3:36-41 | [read] |
| V11 | `stale` (`--contradictions --fail-on-drift`) | ledger, repos, clock -> `DriftRow`, `--locs` | exit code only, with `--fail-on-drift` | O | designed tR1:234, tR3:28-34 | [read] |
| V12 | `impact [--boundary]` | ledger, gates -> covering judgments and obligations, `--locs` | not stated | O | designed tR1:235 | [read] |
| V13 | `run open` | -> `Open` event with subjects | empty subjects | W | designed tR2:87, 152 | [read] |
| V14 | `run attach` | -> `AttachSession` | not stated | W | designed tR1:252, tR2:153 | [read] |
| V15 | `run checkpoint` | tier 5 shows "latest checkpoint"; **no event kind for it** (tR1:172) | not stated | W | mentioned tR1:236 | [read] |
| V16 | `run close` | `Close` event | not stated | W | mentioned tR1:236, tR2:157 | [read] |
| V17 | `run abandon --reason [--drop-worktree]` | -> `Abandon`; removes the candidate tree | run is sealed | W | designed tR1:265, tR2:87; `--drop-worktree` only tR1:275 | [read] |
| V18 | `run list --active` | -> run rows | not stated | O | mentioned tR1:263 | [read] |
| V19 | `run show` | not stated | not stated | O | mentioned tR1:236 | [read] |
| V20 | `witness record` | -> `DirectRead` line in the local trace | not stated | W | designed tR3:105 | [read] |
| V21 | `witness merge-child` | -> `DelegatedRead` lines | not stated | W | designed tR3:107 | [read] |
| V22 | `witness verify` | trace, pin -> `WitnessVerdictRow` | verdict only | O | designed tR1:266, tR2:59-61 | [read] |
| V23 | `witness cut` | `current_cut + 1` | overflow returns `None` (tR2:62) | W | designed tR3:108 | [read] |
| V24 | `witness status` | not stated | not stated | O | mentioned tR1:237, tR3:19 | [read] |
| V25 | `gate status` | receipts, tree -> `GateStandingRow` | verdict only | O | designed (thin) tR1:270-271 | [read] |
| V26 | `gate run [--verify-controls]` | mounted tree -> receipt, spool log; `GateStandingRow` | no `bwrap`; with no control it runs and the outcome is `Unknown` (`E0305`) | WO | designed tR3:85-95 | [read] |
| V27 | `gate attest` | -> signed attestation; also named for policy signing (tR1:272, #13) | no operator key | W | designed tR3:101 | [read] |
| V28 | `gate waive --break-glass` | -> signed waiver bound to a content tree | no operator key | W | designed tR3:101-102 | [read] |
| V29 | `gate telemetry` | sensor log -> summary | not stated | O | mentioned tR1:273, tR3:19 | [read] |
| V30 | `gate promote` | sensor log -> `audit` becomes `enforce` in the gate file (Plane B) [inferred] | soak rule not met (`E0308`, #22) | W | designed tR3:112 | [read, inferred] |
| V31 | `packet --budget [--run/--subject/--stdin-jsonl --paths]` | ledger, run, gates, clock -> `PacketRecord`, at most B bytes | never; `complete = false` (tR3:127, #14) | O | designed tR3:116-128 | [read] |
| V32 | `box [--run --allow-agent-net] -- <cmd>` | -> candidate tree; drains the outbox | no `bwrap` (`E0501`) | W | designed tR4:25-42 | [read] |
| V33 | `seal -m [--cite --run --stands-for]` | staged tree, gates -> hunk blob, seal event, commit | inside a box; parent moved; alert; owed `Enforce` gate not yes | W | designed tR4:51-58 | [read] |
| V34 | `verify <base>..<head>` | two trees, policy of base -> `VerifyVerdictRow` | see R1-R9 | O | designed tR4:60-70 | [read] |
| V35 | `why <path>:<line>` | blame, trailers, hunk blobs -> `ProvenanceRow`, `--locs` | answers `Unrecorded` | O | designed tR4:72-73 | [read] |
| V36 | `hook <harness name or git>` | callback -> verdict; sensor row, trace, alert | denied or errored check | WO | designed tR4:79-89. tR1:267 writes it as `hook eval` | [read] |
| V37 | `gc [--dry-run --older-than]` | -> removes local caches; `GcActionRow` | never touches Plane A | W | designed tR3:132-138 | [read] |
| V38 | `doctor` | configuration, probes -> `DoctorCheckRow` | reports only | O | designed tR4:91-92 | [read] |

**Totals: 32 designed, 6 mentioned** (V15, V16, V18, V19, V24, V29).

### C2. Needed by the prose, with no verb

Sign a Plane-B diff (only the hint at V27); rotate or revoke a key; create the "Operator-signed Plane-A compaction commit" (tR3:138); promote a draft (tR1:134); clear a hygiene alert; build an index snapshot (tR3:17 gives the protocol, no verb that runs it).

### C3. Where the documents disagree, or leave a gap

With no code, this table holds document against document. Neither side is resolved here. None is filed as an issue yet.

| id | Question | One side | Other side, or the gap | Mark |
|---|---|---|---|---|
| X1 | **How does a hook know what a shell command will do?** | The pre-tool hook "Evaluates `Boundary::Mutate` / `Boundary::Egress`" and lets `RemediationAndRead` pass (tR4:85) | No rule maps a command to a boundary or stratum. Command patterns are excluded (tAG:25). Haft has the same gap (ledger G1) | [read] |
| X2 | **How does an interactive agent run in the box?** | `tally box --allow-agent-net -- <agent>` (tRM:67) | `--new-session`, no `$HOME`, no agent state, no `/etc`, no `tally` binary (tR4:28-34); see ledger A12-A15 | [read] |
| X3 | **Is an unsigned local receipt evidence?** | Reused across branches if `hermetic: true` (tR3:98); `seal` needs yes on owed gates (tR4:53) | "Epistemic laundering" by an unboxed agent that "injects unsigned receipts" is adversary `A3` (tR1:84); in `verify` it is not evidence (tR2:109) | [read] |
| X4 | **What does losing or leaking an operator key do?** | Revocation removes rank from all records "immediately" (tR1:72) | Attested records must not be retired by unsigned events (tR1:139). Who may revoke whom, and recovery when all keys are gone: nothing | [read] |
| X5 | How does the first trust file get in? | Bootstrap commit, or `--trust-anchor` (tR1:75) | `verify` "unconditionally requires" a base signature or the flag (tR4:65); its flags include no `--trust-anchor` (tR4:61). Who vouches for the first keys is not stated | [read] |
| X6 | What does the kernel check about keys? | Historical and revoked sets grow; new signatures use an active key (tR4:65) | `RangeFacts`, `verify_range` and its denials have none of this (tR2:97-105), although tR2:73 asks it to require active keys on new records | [read] |
| X7 | Do verifier keys have a history? | Operator keys do (tR1:71) | `verifier_keys` is one set (tR1:73); see defect 1 | [read] |
| X8 | Does a cited receipt stay verified on another clone? | Receipts are premises of records (tR1:131) and count as authenticated by live `--exec` or a verifier signature (tR1:137) | Daily receipts are unsigned (tR1:60), and `--exec` re-runs only owed gates (tR1:156). So on a later range the premise is neither [inferred] | [read, inferred] |
| X9 | What is an operator's gate attestation bound to? | `(gate_id, input_digest)` (tR1:97, tR2:110) | `content_tree_sha(head)` (tR4:70, where it may refer to the waiver only). No signature domain names a gate attestation (tR2:175-179) | [read] |
| X10 | Do attestations and waivers count in the default mode? | Any of the three kinds admits (tR2:108-111) | tR4:69-70 lists them only under `--require-signed` | [read] |
| X11 | Is `content_tree_sha` stable across `seal`? | Invariant (tR1:164, tR4:55) | The hunk blob is written into the tree after the hash and is not excluded (tR4:55-56) | [read] |
| X12 | Are overlay controls policy? | They live under `.tally/gates/controls/` (tR3:77) | Plane B is only `gates/*.toml` (tR1:174); Plane A does not list them either (tR1:168-172) | [read] |
| X13 | Do two clones agree on curation? | "Order-independent standing" (tR1:280); "identical commutative folded state" (#10) | A `Witnessed` record ranks `HostSession` at home and `AgentUntrusted` elsewhere (tR1:136), so the same unsigned retirement is refused on one clone and admitted on the other (tR1:139) [inferred] | [read, inferred] |
| X14 | How do two `Repin`s of one record merge? | Plane A is a set union (tR1:168) | No order between the two is given; lifecycle joins do not cover pins | [read] |
| X15 | May curation, acks, captures and run events be made in a box? | `record` "stages to `$TALLY_OUTBOX`" in a box (tR1:231) | The drain rejects "any non-draft record types" (tR4:42), and entries are at most 16 KiB (tR4:41) while `ingest` defaults to 1 MiB (tR3:37) | [read] |
| X16 | Is `verify` independent of time? | No clock (tR4:62) | The default mode enforces `timeout_ms` (tR3:72) and maps `TimedOut` to unknown (tR2:31). tR3:19 counts `verify` among the verbs with read-only ports, yet `--exec` starts processes; tAG:73 limits that claim to `--require-signed` | [read] |
| X17 | When is a renamed and edited slice stale, and when is it gone? | "exact Git rename" (tR1:118) | "verified Git rename" that may still be `Modified` (tR1:119, tR2:50-54). The pin holds no commit (tR1:114), so the start point of the rename search is not stated | [read] |
| X18 | Who builds an index, and what happens without one? | Read verbs never write (tR3:18-20) | No verb runs the builder; behaviour on a fresh clone or after a branch switch is not stated | [read] |
| X19 | When does a hygiene alert end? | `seal` needs "clean local `Mutate` hygiene" (tR4:53) | No clearing rule (R13) | [read] |
| X20 | How does `Mutate` become owed? | Owed iff the mounted tree differs between base and head (tR1:156) | The pre-tool check runs before any change, with no head (tR4:85) | [read] |
| X21 | What happens to an abandoned run that another clone sealed? | `Abandoned < Sealed` (tR1:175), so the merge says sealed | `abandon` records a failed stream "regardless" (tR1:265) | [read] |
| X22 | When is a new gate first enforced? | Policy of base (tR1:97) | Not pointed out: the merge that adds a gate is not checked by it. | [read] |
| X23 | Are stale pins part of admission? | `Modified` "Blocks `Enforce` checks fail-closed" (tR1:119) | `verify_range` has no pin input (tR2:96-111) | [read] |
| X24 | Where do events live, and which exist? | `events/<ts>-<sha12>.json`, with `DemoteToAdvisory` (tR1:171) | `events/<YYYY-MM>/<ts>-<op>-<sha12>.json`, without it (tR2:150). `checkpoint` has no event in either list | [read] |
| X25 | What becomes of a Plane-B signature file? | "sibling `.sig` sidecar or commit/PR detached envelope" (tR2:174) | No location; a `.sig` beside a Plane-B file is in neither plane's list [inferred] | [read, inferred] |
| X26 | Which bytes does a verifier sign? | Gate id, a NUL byte, the input digest, an outcome byte (tR2:178) | The same without the NUL byte after the gate id (tR4:70) | [read] |

## D. Composition

Pairings inside tally and with named outside tools. Nothing was run. The pairings with haft and kerf are rows A1 to A21, C1 to C6 and D1 to D6 of [the seam ledger](family/seam-ledger.md).

| id | From -> to | Format | Source | Mark |
|---|---|---|---|---|
| P1 | `stale --locs` -> `seam --locate=nul` -> editor | `collet.loc.v1` | tRM:47-48, tR2:185 | [read] |
| P2 | `reel out -1` -> `ingest --jsonl` -> `record --stdin-pin` | bytes, then `SnapshotMetaRow` | tRM:50-53, tR1:255 | [read] |
| P3 | `run list --jsonl` -> `stride pick` -> `packet --stdin-jsonl` | run rows (`id, subjects, owed_gates`) | tRM:55-58 | [read] |
| P4 | `find --jsonl` -> `duckdb` | `JudgmentRow` | tRM:60-62 | [read] |
| P5 | adapter -> `ingest --uri` | raw bytes | tR3:40 | [read] |
| P6 | `box` -> `seal` -> `verify` | candidate tree, commit, range | tRM:64-69 | [read] |
| P7 | `witness cut` -> `packet` | local counter | tR1:251 | [read] |
| P8 | `gate telemetry` -> `gate promote` | sensor log | tR1:273 | [read] |
| P9 | `stale --fail-on-drift` and `verify --boundary egress` before a push | exit codes | tR1:277, tR4:89 | [read] |
| P10 | `git diff` -> `seam`, then `run abandon --drop-worktree` | diff | tR1:275 | [read] |
| P11 | `gate run` -> `seal`, `verify --require-signed` | receipt | tR3:98 | [read] |

## E. Refusing states

| id | State | What puts the world there | Designed way out | Mark |
|---|---|---|---|---|
| R1 | Base is not an ancestor (`E0401`) | Target moved on | Rebase or merge; not written down, plain from tR4:64 | [read] |
| R2 | Policy diff without a valid signature | Edit of Plane B | Sign with an active base key, or CI `--allow-policy-change` (tR4:65) | [read] |
| R3 | Ledger file removed or altered | Deletion, bad merge | Restore it, or a signed compaction (tR4:66). No verb makes one | [read] |
| R4 | New record signed by a rotated-out key | Old key still in use | Sign again with an active key [inferred from tR4:65]. `tR2` has no denial or field for it (X6) | [read, inferred] |
| R5 | Prohibited gate (`accept = []`) touched | Edit under its files | Change the policy first, in its own merge, since policy is read from base [inferred from tR4:65, 68]. Refusal comes before the waiver check (tR2:107-111) | [read, inferred] |
| R6 | Owed gate fails | Bad change, or a broken gate | Fix; attest; waive for one tree (tR2:108-111) | [read] |
| R7 | Owed gate gives unknown: timeout or control error | Slow machine, broken control | Run again or raise `timeout_ms`; not stated. That is a policy edit | [read] |
| R8 | Gate without controls (`E0305`) | Gate written so | Add a control or `allow_uncontrolled` (tR3:94): a signed policy edit | [read] |
| R9 | Control passes (`E0304`) | Vacuous gate | Fix the gate: a signed policy edit | [read] |
| R10 | `bwrap` missing or namespaces blocked (`E0501`) | Host | **None stated** for `box` and `gate run`. For `verify`, `--require-signed` avoids execution | [read] |
| R11 | `seal` inside a box | Agent calls it | Leave the box (tR4:52) | [read] |
| R12 | `seal` parent moved | Another commit landed | **None stated**; presumably run it again | [read] |
| R13 | `seal` blocked by the hygiene alert | A shell wrote to a guarded scope | "require remediation" (tR1:267). **No document says what clears the alert** | [read] |
| R14 | Seal lock held | Another `seal`, or a hung one | Not stated whether it waits | [read] |
| R15 | Curation below the target's rank | Agent retires an attested record | An operator signs the event (tR3:128) | [read] |
| R16 | Attested record is stale and no operator is available | Code moved | `--ack` for this run only (tR3:127). Otherwise none, by design | [read] |
| R17 | Run is sealed | `abandon` after `seal` | None; sealed is the top state (tR2:87) | [read] |
| R18 | Promotion refused (`E0308`) | Too few matches or days | Keep measuring (tR3:112) | [read] |
| R19 | Promotion refused because one evaluation error was recorded | `eval_errors == 0` is required; no window is given | **None stated.** Only the age-out of telemetry by `gc` would remove it [inferred from tR3:112, 137] | [read, inferred] |
| R20 | Hook denies an enforced match | Gate on `Mutate` or `Egress` | Meet the obligation; remediation and read verbs always pass (tR4:85, tR2:114) | [read] |
| R21 | Hook blocks on `EvalError` | Broken index, config or log | **None stated** | [read] |
| R22 | Outbox entry rejected | Link, FIFO, too big, wrong type | Dropped (tR4:42). Whether `seal` goes on, and whether anyone is told, is not stated | [read] |
| R23 | `ingest` input too big | Large output | `--max-bytes`; `max_blob_bytes` in Plane B also limits it (tR1:169, tR3:37) | [read] |
| R24 | Pin unknown because a Git object is missing | Partial clone, offline rule | Not stated; fetch by hand [inferred from tR1:121, tR2:55] | [read, inferred] |
| R25 | Packet incomplete | Required items exceed the budget | `--ack`, a larger budget, or curation (tR3:126-128) | [read] |
| R26 | Slice not directly witnessed | Cut, or a child read it | Read it again (tR3:106-108) | [read] |
| R27 | First trust file: no base key to sign with | `init` in a repository under `verify` | "Bootstrap" or `--trust-anchor <oid>` (tR1:75). `verify` has no such flag (tR4:61), and tR4:65 requires a base signature (X5) | [read] |
| R28 | Every active operator key is lost | Hardware failure, people leaving | **None stated** as a recovery. `--allow-policy-change` would do it [inferred] | [read, inferred] |
| R29 | Active operator key is stolen | Theft | Revocation signed by "any currently active unrevoked" key (tR1:76). The thief holds one too (defect 3) | [read] |

**29 states.** No way out is stated for R10 (in part), R12, R13, R19, R21, R28; R29 is a race.

## F. Converging verbs

| id | Verb | What converges | Stated in | Mark |
|---|---|---|---|---|
| C1 | `init` | Creates the files "idempotently" | #10 only | [read] |
| C2 | `ingest` of known bytes | Same blob; but each renewal adds an event | tR3:40 | [read] |
| C3 | `record` | File name carries the content hash, so equal content gives an equal name | tR1:134, 173 | [read] |
| C4 | `stale`, `find`, `packet` standing | Least fixed point, independent of order | tR1:142-146 | [read] |
| C5 | `stale` across repositories | Pure function of ledger, repository trees and time | tR3:29 | [read] |
| C6 | Overlay read | `eval_overlay == eval_full` | tR3:21 | [read] |
| C7 | `git merge` of two ledgers | "Order-independent standing", no conflicts | tR1:193, 280; #10 | [read] |
| C8 | `gate run` | Same mounted tree, toolchain and gate give the same outcome (`H3`) | tR1:103, tR3:88 | [read] |
| C9 | `verify` | Same range, same answer at any time | tR1:122, tR4:62 | [read] |
| C10 | `RunStatus`, `RecordLifecycle` | Joins are associative, commutative, idempotent | tR1:141, 175; tR5:58 | [read] |
| C11 | `seal` | `content_tree_sha` does not change when run or event files are added | tR1:164 | [read] |
| C12 | `gc` | Implied, not stated | tR3:134 | [read] |
| C13 | `witness cut`, `run open`, `run attach`, `--ack`, `waive` | Repeat adds again; no statement | none | [read] |

## G. Evidence for each menu entry

There is no history of failures, because there is no code. Each block names the failures the documents leave possible. **No check, test or proof exists for any entry**: evidence is "none" throughout.

### G0. Three defects reported by an earlier audit, checked again on the RFC text

**Defect 1. An honest key rotation lowered attested records.**

- Repaired in RFC 1 and RFC 4: `historical_operator_keys` keeps rotated-out keys, so old records "retain `Operator` standing" (tR1:71, 76; tR4:65). [read]
- Not carried through RFC 2. Its prose asks `verify_range` to require active keys on new records (tR2:73), but the contract of `verify_range` has no field and no denial for that, nor for the growth of the two key sets (tR2:97-111). [read]
- Open for verifier keys. `verifier_keys` is one set with no history (tR1:73). A signed receipt ranks by `TrustedVerifier(base)` (tR1:137) and standing is inherited from premises (tR1:147-149), so rotating a verifier key lowers every record that cites a receipt it signed. [inferred]
- What `stale` or `find` shows for an unmerged record signed with a rotated-out key is not stated. #7 and #10 still list only `operator_keys` and `verifier_keys`. [read]

**Defect 2. Receipts were free data.**

- Closed for `verify`: a receipt counts only from its own live run or with a base verifier key's signature (tR2:109, tR4:69-70). #16 asks for a test. The box drain rejects receipts (tR4:42). [read]
- Open locally: `(gate_id, input_digest)` "reuses `hermetic: true` receipts across branches and merges", and a signature is needed only "across machines" (tR3:98). `hermetic` is a field in a file that an unboxed agent can write, so `gate status` and `seal` can accept an invented receipt. tR1:84 names that adversary. [inferred]
- The signed bytes are the gate id, the input digest and one outcome byte (tR2:178). The admission rule also reads `hermetic` and `controls` from the receipt (tR2:109), which the signature does not cover. [inferred]

**Defect 3. Key compromise has a rule and no adversary.**

- Present: a grow-only `revoked_operator_keys`, effective "immediately across all historical and new records" (tR1:72). [read]
- Absent: no adversary holds a key (tR1:80-90), and `H4` assumes safe keys (tR1:104). [read]
- "Any currently active unrevoked" operator key may sign a revocation (tR1:76), and a revocation is permanent. So a thief with one active key can revoke the honest keys. [inferred]
- After a revocation, records signed honestly before the theft fall to `AgentUntrusted`, so an unsigned event may retire them (tR1:139): defect 1 by another route. Events the key signed lose rank too, so a record it retired is active again although `Retired` is the top state (tR1:141). Nothing says who signs old records again. [inferred]

### G1. Safety

Ingredient present: yes (N15-N21, N26-N28; A1-A4, A11, A12).
Failures it would catch: defects 1 and 2; and overlay controls sit at `.tally/gates/controls/` (tR3:77) while Plane B is `.tally/gates/*.toml` (tR1:174, tR4:65), so a pull request could weaken a control without a signature, and the input digest hashes only the gate file (tR1:155) [inferred].
Evidence that exists: none.

### G2. Controllability

Ingredient present: yes (R1-R29). Remediation verbs always pass (tR2:114), `abandon` always works before a seal (tR2:87), acknowledgement is per run (tR1:180).
Failures it would catch: defect 3; no exit is written for R10 (in part), R12, R13, R19, R21 and R28, and R29 is a race. Compaction, rotation and revocation have rules and no verb [read].
Evidence that exists: none.

### G3. Faithfulness

Ingredient present: yes (N12, N29, N33; A5, A7-A9). `stale`, `impact`, `why` and `doctor` observe.
Failures it would catch: unsigned `--ack` events travel by pull request, so a record can leave the required tiers of a run that never saw it; rotations and compactions have no observing verb [inferred].
Evidence that exists: none. tR1:189 uses the word for something else (one verifier per failure class).

### G4. Closure

Ingredient present: yes (P1-P11; ledger sections 1a, 1c, 1d). Typed carriers and rules `C1`-`C5` are stated (tCB:13-18).
Failures it would catch: haft and kerf call forms that tally does not describe (ledger A3, A5, C1, C3). Inside tally, `seal` takes a `ContainedCandidate` (tR1:276) but no step from the candidate tree to the staged tree is given [inferred].
Evidence that exists: none.

### G5. Idempotence and determinism

Ingredient present: yes (C1-C13).
Failures it would catch: `content_tree_sha` excludes runs and events but not blobs (tR1:164). `seal` computes it and then writes the hunk blob under `.tally/blobs/` (tR4:55-56), so the committed tree has another value and a waiver bound to the earlier one no longer matches. `gate run` with a timeout depends on the machine [inferred].
Evidence that exists: none.

### G6. Coverage

Ingredient present: a list of 33 tasks is called complete (tR1:187).
Failures it would catch: the list has no task for rotating or revoking a key, compacting the ledger, or recovering from a lost key; `T24` covers only the signature [read].
Evidence that exists: none; the test that is named does not exist.

### G7. Minimality

Ingredient present: the documents ask that some task fails when a command group is removed (tR1:187, tCB:24). The test does not exist, and it works on groups, so two overlapping subcommands would pass.
**Overlapping verb pairs** (listed, not judged): `find` and `run list`; `stale` and `doctor` (both contradictions); `impact` and `gate status`; `gate run` and `verify --exec`; `gate attest` and `record --attest`; `run close` and `run abandon`; `run checkpoint` and `record` (draft); `hook` and `witness record`/`merge-child`/`cut`; `hook git` pre-commit and `seal`; `packet` and `stale`; `run abandon --drop-worktree` and `gc`; `--supersedes` and `--retire`; `--demote-advisory` and `--ack`. [inferred]

### G8. Quantities that move in one direction only

| Quantity | Direction | Exception in the text | Mark |
|---|---|---|---|
| Plane A | grows (tR1:96) | signed compaction | [read] |
| `historical_operator_keys`, `revoked_operator_keys` | grow (tR1:71-72, tR4:65) | none | [read] |
| `RunStatus`, `RecordLifecycle` | rise (tR1:141, 175) | revocation reverses a retirement [inferred] | [read] |
| `current_cut` | rises by one (tR1:162) | none | [read] |
| Authority of outbox entries | drops to `(AgentUntrusted, Reported)` (tR4:42) | none | [read] |
| `Witnessed` on another clone | drops to `Reported` (tR1:136) | none | [read] |
| Verified standing through citations | can only be lowered by a premise (tR1:147-149) | none | [read] |
| Gate mode | `audit` to `enforce` by `promote` (tR3:112) | reverse only by a policy edit; no verb | [read] |
| Acknowledgement | no withdrawal described (tR3:127) | none | [read] |

"Trust may only drop" is nowhere stated as one rule [read].

## H. Concerns that fit none of these

- H1 [read]. **Secrets in Git.** `ingest` puts terminal output and external documents into Git-tracked blobs (tR3:37) that may not be deleted without a signature (tR1:96). No rule on secrets or personal data was found.
- H2 [read]. **Ledger growth.** Blobs, hunk tables, receipts, acks and seals are all committed (tR1:168-172). Only signed compaction shrinks them. `A9` worries about bloat from raw logs (tR1:90), not from these.
- H3 [read]. **Noise in review.** Each `gate run` and `--ack` adds a tracked file (tR3:95, 127). Not discussed.
- H4 [read]. **Agent network.** `--allow-agent-net` shares the network whole (tR4:33). What a boxed agent may send out is not limited or recorded.
- H5 [read]. **Self-asserted reads.** The trace is a local file and `witness record` a local command (tR3:105), so an agent can claim a read it did not make. The hooks are "honestly framed as cooperative" (tR4:17), yet `HostSession` outranks `AgentUntrusted` (tR1:66).
- H6 [read]. **Toolchain digest.** The example mounts `/usr`, `/lib`, `/lib64`, `/bin` with one declared digest (tR3:69-70). Who computes the digest of the host's `/usr`, and when, is not stated, though portability rests on it (tR3:88).
- H7 [read]. **Trust in the platform.** `--allow-policy-change` moves the trust root to the host platform's reviewer rules (tR4:65).
- H8 [read]. **Latency** targets (`< 15 ms`, `< 0.2 ms`; tR3:15, tAG:52) have no measurement.
- H9 [read]. **Platform.** Linux x86_64 only (tAG:41), as a policy line; no reason given.

## I. Strong statements in the docs

| id | Statement | Where | What backs it | Mark |
|---|---|---|---|---|
| S1 | 14 groups, "each proven necessary by the `33/33` … gate … **and** verified against the real binary" | tRM:44 | Nothing: neither test nor binary exists | [read] |
| S2 | "Lean-proved `packet_provenance::box_plan`" | tR4:26 | No Lean file | [read] |
| S3 | Kleene convergence "is proved deductively in Ring-0 Lean 4 `Judgment.lean`" | tR5:68 | No such file. | [read] |
| S4 | "formally verified distillation"; "permanently immune to over-indexing" | tAG:5 | No verified code | [read] |
| S5 | "Machine-Checked in `TallyAdversary.als`" | tR1:92 | A bounded model (J). | [read] |
| S6 | "one authoritative machine-checked verifier per failure class" | tVB:3, tRM:76 | Of six verifiers, one has a file | [read] |
| S7 | "rock-solid" containment and merge soundness | tRM:11, tR4:15, tTM:9 | Design text | [read] |
| S8 | "zero unpinned reads are physically possible!" | tR1:156 | Depends on `H2`, `H3` and a toolchain digest whose check is not described (H6) | [read] |
| S9 | "`tally` withdraws settled standing automatically without false-positive storms" | tRM:7 | Design text | [read] |
| S10 | Overlay snapshots, "zero `SQLITE_BUSY` stalls" | tR3:20 | Design text | [read] |
| S11 | "Non-Bypassable OS & Merge Membranes" | tR4:13 | `--allow-policy-change`, and work outside the box, are allowed (tR4:17, 65) | [read] |
| S12 | "Four Non-Removable Multi-PR Soundness Guards" | tR4:63 | Guard 2 has the flag as an alternative (tR4:65) | [read] |
| S13 | "can never be retired or superseded by an unsigned `Reported` event after key rotation!" | tR1:71 | True of rotation as written; not of revocation (defect 3) | [read] |
| S14 | "An unauthenticated `Reported` … event can **never** supersede … a `HumanAttested` record!" | tR1:139 | Same | [read] |
| S15 | Editing "*any* file" in the mounted set owes the gate | tR1:156, #12 | Holds as a definition; controls in an overlay directory are outside it (G, safety) | [read] |
| S16 | Any machine "computes the exact same `input_digest`" | tR3:88 | The digest is declared in the file, so yes; it does not show that the toolchains are equal (H6) | [read] |
| S17 | "Accepted", on all five RFCs | tR1:3 … tR5:3, `docs/rfcs/README.md:16-24` | "No agent may mark an RFC `Accepted` unilaterally" (`:7`). No record of the owner's sign-off was found. **Unconfirmed** | [read] |
| S18 | "An artifact stays in the repo only if it is" a proof, a test or a calibrating mutant ("Survival Rule") | tAG:106 | 22 mutant copies of 543 or 544 lines | [read] |

Neither tally's documents nor its task tables call tally "shipped"; haft's and kerf's do (ledger A21, C6).

## J. Earlier verdicts, recorded as claims only

Not run or checked here, and not used as evidence above.

- **Alloy.** tR5:21, 69-78 and tVB:48-51 claim 5 checks hold, 4 runs are reachable, 5 of 5 probes flip and 22 of 22 altered copies fail. #1, #18 and #20 claim 13 of 13 with 3 runs and 5 inline faults. tRM:82 and tAG:90 speak of planted `Mutant_*` checks; tR5:78 says there are none.
- **From reading the model**, not running it: the adversary's keys are a fixed set that bootstrap and every honest approval exclude, so revocation is reached but never against an adversary who holds the key. `--allow-policy-change` is left out, as its header says.
- **Tasks.** `33/33` appears in tRM:44, 85, tAG:93, tR1:187, tCB, #1 and #18. The target column of tR1:247-281 lists milestones, not results. No table with results exists.
- **Lean (14 theorems), TLA+ (2 models), Kani, fuzzing:** named in tR5; no files.

## K. Not confirmed

1. That the owner accepted the five RFCs. Each says "Accepted", while the registry says "No agent may mark an RFC `Accepted` unilaterally"; no record of the owner's word was found.
2. That Collet's tools accept the command lines the documents quote.
3. Every latency figure (`< 15 ms`, `< 0.2 ms`).
4. The effect of a failed telemetry append on a hook (ledger A15).
5. Every row marked `[inferred]`, first those in G0.

## L. Stated aims and limits

Material for the decision brief. All `[read]`.

**Why it exists.** "Stochastic coding-agent workflows fail in predictable physical ways" (tRM:13), with five named failures (tRM:15-19): silent rot of notes after the code changes; laundering of claims and policy across pull requests; "Lost negative knowledge" (sessions retry dead ends); hooks that are bypassed and gates that show nothing; lock contention and Git bloat. It "fills the **one empty physical slot** alongside" Git, Collet, Strop, Gripsack, Tauten and DuckDB (tRM:21).

**Who it is for.** No section says. Nearest: "*any* coding agent" (tR1:11); a "Human Operator" with "High judgment, low I/O bandwidth, zero retyping" (tTM:21); CI (tR1:61-62).

**Tasks.** `T01`-`T33` (tR1:247-281), by goal: start and hand over work (`T01`-`T04`, `T15`, `T17`); write and curate claims (`T05`-`T10`); find drift and search (`T11`-`T14`, `T16`); check what was read (`T18`, `T19`); gates (`T20`-`T25`); contain, seal, verify, explain (`T26`-`T32`); clean up (`T33`).

**Non-goals** (tRM:89-93, tR1:222-223, tAG:23-25): chat interfaces, calls to models, network; crawlers and daemons; command pattern filters; organisation-specific nouns; an own query language; architecture ontologies; plaintext key stores; Git notes.

**Rejected alternatives**

| Rejected | Reason given | Fact or preference |
|---|---|---|
| Hooks as the security boundary | Out-of-band shell writes bypass them (tRM:18) | Fact |
| Denylist sandbox | Leaks sockets and `.git` pointers (tRM:18, tR4:33) | Fact about the named leaks |
| Mutable `CURRENT` index pointer | 16 worktrees on different commits flip it (tR3:15) | Fact by argument; no measurement |
| Custom Git notes | Not cloned by default; collide (tR1:87, tR4:49) | Fact |
| Slug-only file names | Add/add conflicts (tR1:87) | Fact |
| Digest-only renewal | A caller can echo a known digest (tR3:39) | Fact |
| Line-number `.patch` controls | Break on unrelated edits (tR1:88) | Fact |
| Ledger-wide acknowledgement | Hides rot from later runs (tR1:85) | Fact within the design |
| Signature embedded in JSON | "Canonicalization Bugs" (tR2:172) | Fact in general; no case cited |
| SCC stack in the kernel | "10× simpler" (tR1:142), about 450 lines against 25 (tR1:295) | Estimate; no code for either |
| Signing for daily work | "zero-friction" (tR1:58-62) | Preference |
| Network in the binary | "Permanent Physical Scope" (tAG:27); `A8` gives a case for Git lazy fetch (tR1:89) | Mostly preference |
| `DenyCommandPattern`, `wait-loop`, `chat-shape`, `brief-check` | "Anti-Over-Indexing" (tAG:19-25) | Preference; no reason for command patterns in particular |
| Own chat interface, SQL engine | Others do it (tR1:222) | Preference, with named owners |

**Not stated anywhere:**
1. Who the users are, how many people or repositories, and what one of them does on a first day.
2. Evidence that the five failures happen: no incident, count or cost.
3. Existing tools considered for the whole job (decision records, signed-attestation systems, CI rules with protected branches, sandboxed agents). Only internal mechanisms are compared.
4. Why one tool holds ledger, sandbox, gate runner and commit sealer, rather than several.
5. Relation to Writfold: the wording of the exclusions suggests a predecessor, and "standalone `writfold-dev` harness" appears (tRM:92), but what Tally replaces and what moves over is not said. Haft's RFC1 says more about this than Tally does. Answered since by the owner, 2 January 2027: tally replaces it, with no compatibility and no import ([brief](decision-brief.md), B6).
6. What a small project can leave out: which parts work alone.
7. Measures of success and a stop condition; cost of the ledger per month of use.
8. Who the operator is in a one-person project, where agent and operator share a login.
9. That haft and kerf depend on it, and who changes a shared interface.

## Corrections made when this file was sampled, 2027-01-01

Sampled against `926b658`: N4, N15, N16, N17, N26, N34, N37, V3, V16, V26, V33, V34, V36, R1, R10, R13, R17, R29, X5, X9, X24, S1 and the three defects.

1. Defect 1: RFC 2 was listed only as lacking the key checks. Its prose at tR2:73 asks for one of them, so RFC 2 also disagrees with itself (G0, X6).
2. V26: a gate without controls is not refused. It runs, and its outcome is `Unknown` (tR3:94). Corrected in V26; R8 stands as a state in which `seal` and `verify` stop.
3. X26 added: two spellings of the bytes a verifier signs.
4. Statements about an unmerged branch were removed: a reader of `main` cannot check them.
5. The two tables that compared tally with haft and kerf were removed, because the ledger holds the same rows with both sides quoted.
