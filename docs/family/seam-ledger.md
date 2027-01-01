# The seam ledger: tally, haft, kerf

**What this is.** Every place where one of the three sibling projects calls, feeds or relies on another, with both sides quoted. It is **one file for the three projects, kept in the tally repository**; the charters of haft and kerf cite its rows by this path. It records what the documents say. It decides nothing.

**How a row is amended.** By a pull request in this repository that quotes both sides, with the file, the line and the commit of each. Row ids (`A1`, `G4`, `Q7`) are stable: a row that no longer applies is struck and dated, and its id is not used again. A row is not changed to agree with a charter; the consumer's or provider's own document changes first.

**Date read.** 2027-01-01, `origin/main` of each: tally `926b658`, haft `6793c7b`, kerf `47b3dd4`, and their issues. First-party conventions from Collet `73fec8d` and Strop `bf3d7a530`. None of the three has product code, so every row compares text with text and is `[read]`. The corrections made on a second reading are at the end.

**Not used:** the earlier models under `models/`, and any unmerged branch.

**Citations.** First letter = project (`t`, `h`, `k`), then the file, then `:line`.

| Short | File |
|---|---|
| `tR1` `tR2` `tR3` `tR4` `tR5` | model-and-completeness-basis, kernel-calculi-and-records, lock-free-index-gates-and-packets, box-seal-verify-and-bridges, verification-boundaries-and-formal-models |
| `hR1` `hR2` `hR3` `hR4` | model-and-completeness-basis, kernel-and-verification-boundaries, providers-transcript-and-runtime, surface-visuals-and-look-plates |
| `kR1` `kR2` `kR3` `kR4` | model-and-completeness-basis, kernel-splice-and-verification, builtin-codecs-and-micro-grammars, cli-collet-interop-and-splice-port |
| `xRM` `xAG` `xARCH` | that project's `README.md`, `AGENTS.md`, `docs/model/architecture.md` |
| `hD/` | `haft/docs/design/`. Mostly carried over from Writfold; an RFC wins where they differ (`hD/language.md:3`) |

All RFC files are `docs/rfcs/2026-12-31-*.md`. `#n` = issue. `[D]` = a deduction from the cited text. `[U]` = could not be confirmed. Harness names quoted from tally and kerf are replaced by `<harness>` here.

## 1. Calls and pipes

Each row has one status. `agrees` means that both texts describe the same call; a detail still missing is named in the row. `consumer assumes shipped` is used only for the rows about the basis tables.

### 1a. Haft uses Tally

| # | Haft expects (quoted) | Haft cites | Tally says (quoted) | Tally cites | Status |
|---|---|---|---|---|---|
| A1 | "Invokes `tally packet --jsonl --budget 8192` (`2 s` timeout)" at start and before `/compact` | hR3:91, 129 | `tally packet [...] --budget <bytes> [--jsonl]` | tR3:118 | agrees |
| A2 | The packet fits one text field: `tally_packet: Option<Str>`; `None` "if absent or unavailable" | hR1:134, hR3:91 | `PacketRecord` is named without fields; a packet can lack `complete == true`. No caller rule for that, no exit code | #8, tR3:127 | provider silent |
| A3 | `tally hook {PreToolUse,PostToolUse,SubagentStop,Stop} --jsonl` | hR3:130, #17 | `tally hook {<harness>..., harness, git}`: the argument is a harness name | tR4:80, #17 | provider contradicts |
| A4 | A `Stop` callback ("pre-tool/stop checks") | hRM:76, hR3:130 | The callback table has no row for the end of a turn | tR4:82-89 | provider silent |
| A5 | Reply `Deny { rule_id, owed, source, next }`, shown as four parts | hR3:130, hD/language.md:56 | "blocks on `MatchedDeny { enforced: true }` or `EvalError`". No reply record, rule id, source or next step | tR4:85, tR3:111 | provider silent |
| A6 | "`Allow` prints nothing" | hR3:130 | No statement on output or exit code of `hook` | tR4:80-89 | provider silent |
| A7 | Hook answers in "`< 15 ms`" | hR3:130 | "in `< 15 ms` warm". Neither side says what a late, crashed or missing hook means | tR4:80 | agrees |
| A8 | Rules live in `.tally/hooks/<rule>.toml` | hD/src/screens.txt:100, 114 | Policy is `.tally/{config,schema,trust}.toml` and `.tally/gates/*.toml` only; prohibitions are `Obligation { accept: ∅ }` | tR1:174, tAG:25 | provider contradicts |
| A9 | `tally box --allow-agent-net -- haft` | hRM:50, hR3:131 | `tally box [--run <id>] [--allow-agent-net] -- <cmd>` | tR4:26 | agrees |
| A10 | The box gives `bwrap`, seccomp, "a candidate worktree" with `.git` and `.tally` read-only | hR1:34 | The same: writable `/work`, `--ro-bind` of `.tally` and `.git` | tR4:28-34 | agrees |
| A11 | Grandchildren that call `setsid` are "reaped unconditionally only when `haft` runs inside `tally box`'s PID namespace" | hR1:108, hR3:108 | `--unshare-all`, `--die-with-parent` | tR4:34 | agrees |
| A12 | Haft is *interactive* in the box; it "opens `/dev/tty` directly" | hR4:102, `docs/basis/tasks.toml:128` | `--new-session` is fixed | tR4:34 | provider contradicts |
| A13 | Journal, lock, blobs and `auth/credentials.json` under `$XDG_STATE_HOME/haft/` | hR3:22-26 | "`$HOME` (... `~/.config`) ... **do not exist anywhere in the sandbox namespace**" | tR4:33 | provider contradicts |
| A14 | Haft reaches model providers from the box | hR3:16, 131 | `--allow-agent-net` "shares network for an external LLM CLI". `/etc` (name lookup) is not in the mount list [D] | tR4:28-33 | agrees |
| A15 | Haft calls `hook` and `packet` while it runs in the box (follows from A1, A3, A9) [D] | hR3:129-131 | No mount for a `tally` binary or for `$XDG_STATE_HOME/tally/`, where traces and hook telemetry are written | tR4:28-33, tR2:166-169 | provider silent |
| A16 | "`tally seal` promotes the verified candidate commit on the host" | hR3:131, `T16` | `seal` hashes `tree(staged)`. No step moves the boxed tree to the host index; the box cannot make a commit, as `.git` is read-only [D] | tR4:53-60, tR1:276 | provider silent |
| A17 | `tally seal -m "..." --cite record/arch/markdown` | hRM:51 | `--cite <record-id>`, with the example `architecture/overlay-index-a1b2c3d4e5f6`: no `record/` prefix, and a hash at the end | tR4:51, tRM:68 | provider contradicts |
| A18 | "Run governance, step plans, and obligation gates belong to `tally`" (`show-plan`, `goal`) | hD/README.md:50 | Runs, packets and gates exist. No step-plan entity; "run goal" appears once, in packet tier 1 | tR1:236, tR3:121 | provider silent |
| A19 | `tally gate run --id unit --about change=...`; `tally gate unit` | hD/src/statusline.txt:143, hD/src/providers.txt:976 | `gate` has `status`, `run`, `attest`, `waive`, `telemetry`, `promote`; neither flag appears | tR1:238 | provider silent |
| A20 | `tally find timeout --jsonl` | hD/src/screens.txt:57 | `tally find <q> --jsonl` | tR1:262 | agrees |
| A21 | Basis marks `tally`, `packet`, `box_enter`, `hook_guard`, `seal` as `status = "shipped"` | `docs/basis/tools.toml:71-76, 471-508` | 13 Markdown files and models; no Rust | `git ls-tree` | consumer assumes shipped |

Check for A12, `[run]` once by the first reader and not repeated on the second reading: in a pseudo-terminal, `bwrap --dev /dev --new-session` makes opening `/dev/tty` fail with "No such device or address"; without the flag it opens. The inherited standard input is still a terminal in both cases.

### 1b. Haft uses Kerf

| # | Haft expects (quoted) | Haft cites | Kerf says (quoted) | Kerf cites | Status |
|---|---|---|---|---|---|
| B1 | `kerf.splice_ast`: `SpliceSpec` in, `UnifiedPatch` out, then `seam` | `docs/basis/tools.toml:541-545`, `T19` | `kerf splice ... --diff [SPEC_JSONL]` reads `kerf.splice.req.v1`. Names differ. Each request needs `sha256` and `span`, and under `--grammar` also `expected_kind` (a raw `replace_bytes` needs none, kR4:63). They come from an earlier Kerf projection; Haft's three-stage path has no such stage [D] | kR4:22, 47-66 | agrees |
| B2 | "multi-file splice engine" | `docs/basis/tools.toml:116`, hARCH:34 | Many files per batch, checked up front, but "**Per-File Atomic, NOT Cross-File Transactional**". Haft states no handling of a partial batch | kR4:143, 149 | agrees |
| B3 | "concrete-syntax refactoring"; "multi-file AST refactor" in general | hR1:33, `docs/model/completeness-basis.md:55` (`T19`) | `--grammar` takes `toml`, `json`, `yaml`, `sh`, `md` only. Programming languages get a lexer for `--classify`, not a splice grammar | kR3:154, 57 | provider contradicts |
| B4 | "an embedded scripting/plugin VM (owned by **`kerf`** + `tally box`)" | `docs/rfcs/README.md:11` | "NO custom query DSL"; "never spawns child tools" | kRM:92-93 | provider contradicts |
| B5 | Basis marks `kerf` and `kerf.splice_ast` as `status = "shipped"` | `docs/basis/tools.toml:111-116, 541-546` | "**no Rust crates or binaries have shipped yet**" | kRM:2 | consumer assumes shipped |

### 1c. Kerf uses Tally

| # | Kerf expects (quoted) | Kerf cites | Tally says (quoted) | Tally cites | Status |
|---|---|---|---|---|---|
| C1 | `kerf scan ... \| tally ingest --citations` (`kerf.scan.v1` lines) | kR4:163, kRM:54, `T17` | `ingest --uri <uri>` stores raw bytes from standard input as a blob, 1 MiB by default. No `--citations` | tR3:37, tR1:233 | provider silent |
| C2 | `⟦cite id⟧` in any Markdown under `docs/` is a pin; `id` is `@slug` = `[A-Za-z0-9_./-]+` | kR4:163, kR3:100 | `⟦cite …⟧` belongs to Tally's own `Judgment` Markdown, read by its own parser; its grammar is not written down. No pin type covers a mark in a user's document | tAG:63, tR5:100, tR1:114 | provider silent |
| C3 | `kerf diff --old-dir ... --classify \| tally witness --trivia-diff` gives "fast-path pin renewal" | kR4:166, `docs/basis/tasks.toml:198` | A reformatted slice is `Modified`, hence stale ("e.g., `cargo fmt`"); cure is a rank-checked `Repin`. `witness` has five subcommands, not this one. Renewal without real bytes is excluded, for external blobs | tR1:119, 124, 139, 237 | provider contradicts |
| C4 | Tally consumes "streaming UTF-8 JSONL ... and 7-field `collet.loc.v1` deterministically" | kR1:55 (`H4`) | Reads JSONL only at `packet --stdin-jsonl` and `record --stdin-pin`; emits `collet.loc.v1` but names no verb that reads it | tR3:118, tR1:255, tR2:185 | provider silent |
| C5 | `scan --rules` and `diff --classify` "provide `tally`'s syntactic verifiers"; `tally gate` calls Kerf | kR1:145, 34, 82 | A gate runs any `argv`; exit 0 is yes, non-zero is no | tR3:67-72, tR2:24-32 | agrees |
| C6 | Basis marks `tally` and both edges as `status = "shipped"` | `docs/basis/tools.toml:135-141, 855-875` | No Rust | `git ls-tree` | consumer assumes shipped |

Note on C5: Kerf exits 1 for a finding and 2 for a refusal (kR4:28-30). Tally has one value, `ExitNonZero`, for both. A negative control on which Kerf refuses (bad pattern, unreadable file) would count as a control that was properly refused [D].

### 1d. Tally uses Haft

Tally never names Haft. These rows hold what Tally needs from "`harness`" and "standalone harness" (tR4:80, tR1:11), read as Haft [D].

| # | Tally expects (quoted) | Tally cites | Haft says (quoted) | Haft cites | Status |
|---|---|---|---|---|---|
| D1 | A "Session init" callback that matches a run and projects the packet | tR4:84 | Not in Haft's four hook names. Haft calls `tally packet` itself, without a run or session id | hR3:129-130 | provider silent |
| D2 | A "Context compaction" callback, which raises `current_cut` and gives a packet of 6144 bytes | tR4:88 | At a cut Haft asks only for a packet of 8192 bytes. `tally witness cut` is never mentioned, so reads from before the cut stay valid in Tally [D] | hR3:91 | provider silent |
| D3 | After a read: `byte_lo`, `byte_hi`, blob digest | tR4:86, tR3:105 | `read` takes `start_line`, `end_line`; no byte range, file digest or hook payload is given | hR3:101, 130 | provider silent |
| D4 | Before a call: enough to decide `Boundary::Mutate` or `Boundary::Egress` | tR4:85 | `exec` is a free `command` string. The payload of `PreToolUse` is not given | hR3:105, 130 | provider silent |
| D5 | "Child-agent completion" | tR4:87 | `SubagentStop`. Tally keys traces by `session_id`; a Haft child is an `AgentId` inside one session. No mapping | hR3:130, 38; tR2:169 | agrees |
| D6 | An "explicit opted-in agent runtime binary" mounted read-only | tR4:31 | "static Linux x86_64 `musl` binary only". How one opts in is not stated | hAG:28 | agrees |

### 1e. The other two directions

- **Tally uses Kerf: none.** No document or issue of Tally names Kerf. Tally plans its own `⟦cite …⟧` parser and its own diff hunk reader (tAG:63, tR5:23).
- **Kerf uses Haft: none.** Kerf lists its calling agents (kR1:34): three products and `writfold`. It does not name Haft.

### 1f. Counts

| Status | 1a | 1b | 1c | 1d | Total |
|---|---|---|---|---|---|
| agrees | 7 | 2 | 1 | 2 | **12** |
| provider silent | 8 | 0 | 3 | 4 | **15** |
| provider contradicts | 5 | 2 | 1 | 0 | **8** |
| consumer assumes shipped | 1 | 1 | 1 | 0 | **3** |
| all | 21 | 5 | 6 | 6 | **38** |

## 2. Shared entities

Verdicts: **same** = one thing; **homonym** = one name, different things; **synonym** = different names, one thing; **related** = overlapping, and the overlap is not written down.

| # | Entity | Tally | Haft | Kerf | Verdict |
|---|---|---|---|---|---|
| E1 | Command to run | `<cmd>` after `box --`; a gate's `argv` list (tR4:26, tR3:68) | `exec { command, cwd?, ... }`, one string for `/bin/bash -lc` (hR3:105-106) | Text to parse: `kerf sh -c CMD` gives `argv_literals`, `dynamic_head` (kR4:17, 43). Never runs one | related: list, string, syntax tree |
| E2 | Box, sandbox | `SandboxTx`: whole process in `bwrap` (tR4:26). A second, stricter box runs gates (tR3:91) | RFCs: `tally box` around all of Haft (hR3:131), a field `sandbox_kind` with no values (hR1:147). Design pages: a sandbox per command that one may leave (hD/screens.md:145-152). Also, "box" is the consent question (`OperatorBox`) | none | **homonym**, twice |
| E3 | Work tree | `W_cand` at `.git/tally/worktrees/<run_id>/`, seen as `/work` (tR4:26, 29); `W_0` is the user's | `worktree_root`, recorded in the journal (hR1:147, hR3:45); "work folder" (hD/modes.md:5) | "Co-Inhabited Persistent Worktree" under `--root` (kR1:33) | related. In a box Haft would record `/work` paths that do not exist on the host [D] |
| E4 | Receipt | "**sole representation** of `Modality::Mechanical` verifier evidence" (tR1:131) | The closing line of a block; `AttachmentReceipt`, `ConsultReceipt`, `GcReceipt`, "refusal receipt" (hD/language.md:54, hR3:47-49, 130) | none; the nearest is `SpliceReportV1` (kR4:68) | **homonym** |
| E5 | Record of what ran | `HookEventRow`, `DirectRead` trace, `RunEvent` (tR3:105-111) | `ToolIntent`, `ToolOutcome`, `ToolUncertain` (hR3:49-52) | `kerf.splice.rep.v1`, printed and not kept | related; no shared id |
| E6 | Principal | `AgentUntrusted < HostSession < TrustedVerifier < Operator`, by key or session (tR1:66) | "Operator" = the person at the terminal, no key; `AgentCap` = `Standard` or `ReadOnly` (hR2:98) | "Stochastic / Untrusted Caller" (kR1:34) | **homonym** for "operator" |
| E7 | File edit | An observed change: `Modified`, or hunks in a `.blob` (tR1:119, tR4:56) | `patch { path, edits: [{old, new}] }` or "unified hunk splice"; `UnifiedPatch` (hR3:103) | `SpliceReqV1`: path, digest, byte span, kind (kR4:49) | related: text match against byte span with digest |
| E8 | Place in a file | `SlicePin`: repo, path, bytes `[lo, hi)`, lines `[lo, hi]`, two hashes (tR1:114) | `ColletLoc`; `start_line`, `end_line`; `Place` is an offset in the transcript (hR3:101, hR4:38) | `span: [lo, hi)` bytes plus line and column, with `sha256`; `span_runs` if broken up (kR4:40-45) | **related**: Tally and Kerf nearly match; Haft has lines for a read, line and column for a location, and no bytes |
| E9 | Hash of file contents | SHA-256 `h_blob`, `h_slice`; also Git tree ids; `blob_digest` is not defined further (tR1:114-117, tR3:105) | `blob_sha256` hashes stored *outputs*. `spec_sha256` is not defined. An image it reads is hashed (hR3:102); no hash of a text file it reads or patches (hR3:25, 49, 101-104) | `sha256(B)` of the whole file, "capture" (kR1:53, kR4:143) | same in Tally and Kerf [D]; in Haft for images only |
| E10 | "Blob" | Git-tracked evidence, `.tally/blobs/sha256/<ab>/<sha>.blob` (tR1:169) | Private local output, `blobs/sha256/<ab>/<sha>` (hR3:25) | A full file image, `B_old`, `B_new` (kR1:127) | **homonym** |
| E11 | Session | A key for local traces and `AttachSession(session_id)`; no portable identity (tR1:136, tR2:153) | One conversation with journal and lock (hR3:23) | none; stateless | related; who issues the id is not stated |
| E12 | Cut | `current_cut + 1`: reads before it no longer count (tR1:162) | `Cut(κ)`: a summary node in the transcript (hR1:133-135) | `Cut`: a byte range in the splice kernel (kR2:36) | **homonym**; Tally and Haft mean two effects of one event |
| E13 | Consent | A signature by an operator key: `HumanAttested`, waiver, policy diff (tR3:101) | A key press on a box for one call; wider session grants on design pages only (hR2:108, hD/approval.md:93) | A flag: `--in-place`, `--allow-alias-rebind` | **homonym** |
| E14 | Deny | `MatchedDeny { enforced }`; `accept = []` is an unconditional `Deny` (tR3:111, tR4:68) | `HookVerdict::Deny`; `PolicyDecision::Deny(DenyReason)` (#17, hR2:96) | Refusal with a code (kR4:79) | related |
| E15 | Citation | `⟦cite …⟧` in a judgment; `--cite <record-id>`; `Tally-Cite` trailer | `haft locs` emits "citations/diagnostics" as locations (hR1:239) | `⟦cite id⟧` in any prose | **homonym** |
| E16 | Trivia, formatting change | Always `Modified`, stale (tR1:119) | none | `semantic_change == false` (kR1:128) | related, opposite effect on a pin |
| E17 | Exit code family | none defined | none defined | 0, 1, 2 (kR4:27-30) | see 6 |
| E18 | Machine output | `Stream<Rec<s>>` (tR2:183) | `StreamRec<T>` (hR1:203) | `Stream<Rec<S(G)>>` (kR1:133) | **synonym**: one JSON object per line |
| E19 | Child agent | `DelegatedRead`, `child_session_tag` (tR2:60) | `ChildDag`, `AgentId`, fuel (hR3:110-113) | none | related |
| E20 | Uncertain outcome | `Tri::Unknown`; `EvalError` blocks (tR2:20, tR4:85) | `ToolUncertain` (hR3:52) | `E0501` covers both a changed file and a held lock (kR4:104) | related |

## 3. Shared outside actors

| Actor | Tally assumes | Haft assumes | Kerf assumes | Same powers? |
|---|---|---|---|---|
| Agent acting for the user | Unboxed: may write any file, forge receipts, inject curation (`A3`, tR1:84). Boxed: may swap `.git`, plant links (`A5`, tR1:86) | The model may ask for any call; its text may carry escapes (`A7`, hR1:95). No forged hook reply or receipt is considered | May send stale offsets, `..` paths, injected text (`A4`-`A7`, kR1:43-46) | **No.** Only Tally treats the agent as a forger. Haft relies on the agent having no way round its four primitives |
| Haft itself | Any harness is `AgentUntrusted`; hooks are "cooperative guardrails" (tR4:17) | Trusted holder of consent and credentials | Not named | **No.** Haft's consent has no standing in Tally |
| Hostile repository content | Policy read from base, never from head (tR1:68) | Not in its adversary list `A1`-`A8` (hR1:85-96), though it reads `AGENTS.md` and project files | Bombs, deep nesting, bad syntax (`A2`, kR1:41) | **No** |
| Another program writing the same file | Seen afterwards as a moved or modified pin; "`UnconditionedMutate`" alert (tR4:86) | `PatchConflict` if the old text is gone (hR3:104); no lock | Digest check twice, `flock`, and an admitted gap before the rename (kR4:143-148) | **No.** Kerf's lock works only if others take it; Haft's `patch` does not mention it |
| Planted symbolic links | Outbox and `.git` only (tR4:37-42) | Not mentioned for `read` or `patch` | Refused in every path part (`E0104`, kR4:142) | **No.** Haft's `patch` may follow a link that Kerf refuses [D] |
| Crash, power loss | Atomic rename (`H1`, tR1:101) | `AH1`, `AH2`; an intent without outcome is never re-run (hR1:102-108) | Per file, native Linux file systems only (`H1`, kR1:52) | **Mostly.** Only Kerf excludes `/mnt/*` mounts |
| Runaway child process | Ends with the PID namespace (tR4:34) | Escapes by `setsid` unless boxed (hR1:108) | none | Yes; they fit together |
| Operator's hands | Prompted on `/dev/tty` by the signing tool (tR3:101) | Early keys and display lag (`A2`, hR1:90) | none | **No.** A signing prompt started under Haft would compete for the terminal [D] |
| Clock | Excluded from `verify` (tR4:62) | Wall clock not trusted (`AH3`, hR1:109) | No clock at all (kRM:92) | Compatible |

## 4. Ownership gaps and overlaps

### 4a. Claimed by nobody

| # | Responsibility | Evidence |
|---|---|---|
| G1 | **Tell how risky a shell command is** | Haft's policy starts from a finished tag: `call.risk == RiskTag::DangerOutsideOrPublish` on a `ClassifiedCall` (hR2:96-99); no text says who makes one. Tally must know `Mutate` or `Egress` (tR4:85) but allows "**NO** `DenyCommandPattern` regex command filters" (tAG:25). Kerf lists "dynamic/hazardous shell heads" (`T06`, kR1:174) and gives syntax, no risk |
| G2 | Keep an agent's session and sign-in usable in the box | A13. Neither side names a mount |
| G3 | Give a boxed program a terminal | A12 |
| G4 | Move the boxed candidate to the host index | A16 |
| G5 | Tell Tally that the context was cut | D2 |
| G6 | Translate `/work` paths back to host paths | E3. Affects `haft locs`, journals and `SessionOpen.worktree` |
| G7 | Link a consent in Haft to a record in Tally | `ConsultReceipt` has no fields (hR3:49); Tally has no event for it (tR1:172) |
| G8 | Own the schema of the hook, packet and citation records | Haft locks "`tally` hook DTOs" in its own file (hAG:41); Tally locks `PacketRecord`, `HookEventRow` (#8); Kerf assumes Tally reads `kerf.scan.v1`. No shared fixture is named |
| G9 | Say which version of a sibling is present and usable | `haft doctor` audits "optional workshop peers" (hR1:242); `tally doctor` probes Collet, Strop, DuckDB but not Haft or Kerf (tR4:92); Kerf starts no process |
| G10 | Make the base snapshot directory for `kerf diff --old-dir "$BASE_SNAP"` | kR4:166. Kerf cannot start `git`; Tally has no export verb |
| G11 | Keep secrets out of stored output | Haft stores full output (hR3:107), Tally commits ingested bytes to Git (tR3:37). Neither has a rule |

### 4b. Claimed by two or more

| # | Responsibility | Claims |
|---|---|---|
| O1 | **Contain a shell command** | Haft README: "`tally box` containment ... belong[s] exclusively to `tally`" (hRM:98); Tally owns "allowlist `box`" (tR1:219). Haft design pages show its own: "sandbox bubblewrap · a filter on 41 system calls" (hD/src/commands.txt:28), and boxes to leave it. Tally's box blocks nested `unshare` (tR4:34), so a second sandbox inside could not start [D] |
| O2 | **Decide that a file may be written** | Haft `policy::evaluate` (hR3:99); Tally hook on `Mutate` (tR4:85) and read-only mounts (tR4:29-30); Kerf `--root`, digest and `O_NOFOLLOW` (kR4:141-143). Haft gives an order for its own two: policy, then hook, then consent (hR3:99) |
| O3 | **Record what ran** | Haft journal (hR3:49-52); Tally telemetry, traces and receipts (tR3:95-111). An agent's `exec cargo test` is a Haft outcome but not Tally evidence; neither says so |
| O4 | Allow the network | Haft asks for each `NetworkAccess` call (hR2:99); `--allow-agent-net` opens it for the whole box, so a Haft "no" is not enforced there [D] (tR4:33) |
| O5 | Write a file safely | Haft `patch`: "`temp + fsync + rename`" (hR3:104). Kerf `AtomicFileTx` (kR4:137-148). Different checks, no common lock |
| O6 | Fetch the packet at start and at a cut | Haft calls `tally packet` (hR3:129); `tally hook` also does it (tR4:84, 88). Two packets, 8192 and 6144 bytes |
| O7 | Find `⟦cite …⟧` marks | Tally's parser (tAG:63); Kerf's pattern (kR4:163) |
| O8 | Decide that a change does not matter | Tally: any edit inside the slice is stale (tR1:119). Kerf: `semantic_change` (kR1:128) |
| O9 | Refuse for good | Tally waiver or attestation can unblock a gate (tR3:101-102); Haft: "no approval changes it" (hD/screens.md:114). Compatible only if the way out is always Tally's [D] |
| O10 | Make and drop work trees | Tally makes `W_cand` and drops it (tR1:275); Haft's `/work` and "a new worktree" (hD/modes.md:201); Haft's `AGENTS.md:22` forbids worktree managers |

## 5. Order of building

**What each needs for its own first verb**

| Project | First verbs, by its own plan | Needs from the others |
|---|---|---|
| Kerf | `toml`, `yaml --json`, `splice`, `diff`, `schema` (`1.0-M3`, kR1:163) | nothing |
| Tally | `init`, `record`, `find`, `run`, `ingest`, `stale` (M3: #9, #10, #11, #21) | nothing |
| Haft | `run --jsonl`, the headless skeleton (M3: #23) | nothing |

**What each needs for its seam tasks**

| Consumer task | Needs | Planned there as |
|---|---|---|
| Kerf `T16`, counted as passing in Kerf M3 (kR1:163) | `witness --trivia-diff` | Tally `witness` is M4 (#22); the flag is planned nowhere |
| Kerf `T17`, M4 | `ingest --citations` | Tally `ingest` is M3 (#21); the flag is planned nowhere |
| Haft `T14`, M5 (#17) | `packet` | Tally M4 (#14) |
| Haft `T15`, M5 (#17) | `hook` | Tally M5 (#17), blocked by #14, #16, #22 |
| Haft `T13`, `T16`, M5 (#17) | `box`, `seal` | Tally M5 (#15, #16) |
| Haft `T19`, M5 (#18) | `kerf splice --diff` | Kerf M3 (#15) |
| Tally `T26` | any agent command | none in particular |

**Order.** (1) Kerf core, Tally M3 and the Haft skeleton, in parallel. (2) Tally `packet` and `witness`. (3) Tally `box`, then `seal`, then `hook`. (4) Haft's Tally seam. Kerf's Tally tasks fit after (2). No issue in any repo is marked as blocked by an issue in another.

**Cycles.** None between programs. Three between *specifications*, where each text waits for the other:
1. Hook: Tally must know Haft's callbacks and payloads (D1-D4); Haft must know Tally's argument and reply (A3-A6).
2. Box: Tally must know which state, network files and terminal Haft needs; Haft must know what the box gives (A12-A15).
3. Citations and renewal: Kerf emits for a reader that Tally has not described; Tally cannot describe it without choosing whether Kerf's verdict counts (C1-C3).

## 6. Formats and conventions that should be one

| Topic | Tally | Haft | Kerf | State |
|---|---|---|---|---|
| Machine output | One object per line, no outer array (tR2:183) | The same (hR1:203) | The same (kR1:133) | **agree** |
| Schema name in the record | `schema = "tally.obligation.v1"` in gate files; for rows not stated | Not stated for `--jsonl`; the journal has `contract: 1` (hR3:32) | `schema: "kerf.<x>.v1"` in each record it emits (kR4:40-45); the splice request it reads lists no `schema` field (kR4:49-66) | differ, silent |
| Schema locking | `#[tauten::persisted]` (tR2:183) | The same (hAG:41) | The same (kR4:36) | **agree** |
| Flag for machine output | `--jsonl` | `--jsonl` | none; JSONL is the default (kR4:16-23) | differ |
| Flag for locations | `--locs` on four verbs (tR2:185) | A verb: `haft locs <ID>` (hR1:239) | `--locs` on six subcommands (kR4:16-21) | differ |
| Location record | `collet.loc.v1`. Issue #8 lists `path, line, col, label, severity` | `collet.loc.v1`, no field list | "Exact 7-Field", with example (kR4:71-75) | **agree on the name.** Kerf matches Collet's type (`schema, path, line, col, severity, code, text`, `crates/collet-schema/src/loc.rs:32`). Tally's `label` is not in it; `schema`, which Collet requires, and `code` and `text`, which default, are missing |
| Location in text | `tally why <path>:<line>`, no column (tR4:73); `@path:line:col` once (tR1:220) | `@path:L1-L2` for prompts (`tools.toml`, `haft_composer`) | none | differ |
| Unit of a column | silent | silent | "UTF-8 scalar values", from 1 (kR3:14) | one side only; Kerf agrees with Collet, where "`col` counts Unicode scalar values" (Collet RFC-0010, line 184) |
| Byte ranges | `[lo, hi)`, `u32` (tR2:43) | none | `[lo, hi)`, `usize` (kR4:43) | agree where present |
| Hash of contents | SHA-256; written `sha256:...` in gate files (tR3:69), bare in paths | SHA-256, bare in paths (hR3:25) | SHA-256, bare hex in records (kR4:51-66) | agree on the function; spelling not fixed |
| Canonical form | "raw canonical bytes", "canonical tree": named, not defined (tR2:174, tR4:55) | "Canonical UTF-8 byte length" (hR3:34) | Hashes raw file bytes | Tally and Haft undefined |
| Exit codes | none for its verbs | none | 0 clean, 1 finding, 2 refusal or error | one side only |
| Diagnostic codes | prefixed: `TALLY_E0304`, `E0305`, `E0401`, `E0501` (tR3:94; tR4:34, 64), `E0308` (#22) | bare `E0301`, `E0302`, `E0308` (hR3:24, 63, 92) | bare `E0101`-`E0601` (kR4:81-111) | **collide**: `E0301` is a locked session in Haft and a nullable loop in Kerf; `E0302` also has two meanings. Without its prefix Tally would collide too: with Kerf on `E0304`, `E0305`, `E0401`, `E0501`, and with Haft on `E0308` |
| Errors for machines | silent | silent | `--error-format=json`, `kerf.diag.v1`, fields not given (kR4:30) | one side only |
| User configuration | `$XDG_CONFIG_HOME/tally/` is only checked for stray keys; policy in `.tally/` (tR4:92) | `$XDG_CONFIG_HOME/haft/config.toml` (hARCH:25) | none | compatible |
| Local state | `$XDG_STATE_HOME/tally/`, `.git/tally/` (tR2:160-169) | `$XDG_STATE_HOME/haft/`; "Zero `.git/` ... pollution" (hARCH:26) | none | compatible; absent in the box (A13, A15) |
| Byte budget | `--budget`, `--max-bytes` | 8192 fixed in text | caps in code (kARCH:35) | no conflict |
| Clean-up flags | `gc [--dry-run] [--older-than <days>] [--jsonl]` (tR3:134) | The same (hR1:241) | none | **agree** |

**First-party conventions of the owner's other projects**

| Convention | Where it is set | Tally | Haft | Kerf |
|---|---|---|---|---|
| "One location grammar": `path:line:col`, from 1, and `collet.loc.v1` for lists | Collet RFC-0015 §5.2; Strop first-party-loops RFC D4 | Adopts the list format; text form without column in `why` | Adopts the list format | Adopts the list format |
| CLI grammar: exit 0, 1 "the answer is no", 2 bad command line, 3 could not do its job, 130 cancelled | Collet RFC-0011 §2.6, in code at `crates/collet-schema/src/envelope.rs:10-20` | says nothing | says nothing | says nothing. Its 2 covers Collet's 2 **and** 3 |
| Closure rules `C1`-`C5`, three stages at most | Collet RFC-0007 | Cites it as "Collet B₂" (`docs/model/completeness-basis.md:9`) | Cites it as "Collet C1–C5" (`docs/model/completeness-basis.md:11`) | Cites it (kR1:32) |
| "Split by mutation": Strop owns what changes the repository; `seam` is for reading and piping | Collet RFC-0015 §5.1 | `git diff \| seam` to read only (tR1:275): fits | `/seam` "to stage hunks" (hRM:75): **differs** | `--diff` into `seam` to view (`T22`): fits |

Collet's repository names none of the three. Strop's does, and it expects things of them:
- It pipes an exact byte range "through stateless M-plane tools (`kerf`, `jq`, `sd`)" and puts the output back (`strop/docs/rfcs/2026-12-31-first-principles-model-axioms-and-basis.md:58`; `strop/docs/basis/tools.toml:434-443`, marked `shipped`). Kerf has no such filter: its readers print JSONL records, and `splice` takes edit requests that name a file and its digest (kR4:16-23, 49).
- It reads a stream of places from `tally` in the shell (`strop/docs/basis/tools.toml:445-450`). Tally's `--locs` fits (tR2:185).
- It counts `kerf splice`, `haft` and `tally box` among the programs that change files under an open buffer (the same RFC, `:49`).

Strop's wider scope therefore touches the trio at three points: staging, where Haft lends the terminal; lists of places, which all three hand over; and the byte-range filter.

## 7. Open questions at the seam

Each option lists what it would ask of each project. Under each question stands the **project lead's recommendation. It is not a decision: the owner has not answered any of these questions.** Each charter carries the questions that touch its project, with the strongest evidence against.

**Q1. Who tells how risky a shell command is, and how?** (G1, D4)
- (a) Haft decides from the command's syntax, read with `kerf sh`. *Haft:* a written rule from syntax to tag, and a value for "cannot tell". *Kerf:* a stable `kerf.sh.v1` and a fast start; a dynamic head must mean unknown. *Tally:* accept the tag in the hook, or ignore it.
- (b) Nobody classifies; the box limits what any command can do, and only leaving the box is asked. *Haft:* replace the risk tag in `T17` by "leaves the box". *Tally:* finer limits than one network flag, and a way to ask for more. *Kerf:* nothing.
- (c) The agent or the operator declares it, and the effect is checked afterwards. *Haft:* a declared effect in `exec`. *Tally:* compare it with the tree after the call (an extension of `UnconditionedMutate`). *Kerf:* nothing. Network effects stay unobserved.

> **Recommended, not decided: (b).** What a command will do cannot be told from its text, and Tally rules out command pattern filters (tAG:25). Risk becomes a property of the box profile, which can be checked. Only leaving the box is asked.

**Q2. Who owns the sandbox?** (O1, O4, E2)
- (a) Tally only, around the whole of Haft. *Haft:* drop the per-command sandbox pages and say what happens without Tally. *Tally:* mounts for an agent's state, sign-in and network files. *Kerf:* be in the mounted tools.
- (b) Tally owns the mechanism, and Haft stays outside and starts each command in a box. *Haft:* run `exec` through Tally; `read` and `patch` need the same view of the files. *Tally:* a quick box that opens many times on one candidate tree. *Kerf:* nothing.
- (c) Each has one, for different aims (Haft for a command, Tally for a session). *Haft:* an RFC for its own. *Tally:* permit a nested namespace, which it now blocks. *Kerf:* nothing.

> **Recommended, not decided: (b).** One sandbox in the family. Haft outside the box keeps its terminal, its state and its sign-in, which removes three gaps at once (A12, A13, A15).

**Q3. How does consent reach a boxed process, and what happens with no terminal?** (A12, G3, G7)
- (a) The box hands over a terminal. *Tally:* a private pseudo-terminal in place of bare `--new-session`, and a defence against input injection. *Haft:* nothing more. *Kerf:* nothing.
- (b) Haft uses the terminal it inherits as standard input. *Haft:* stop relying on `/dev/tty`, and give up `--stdin-attachment` in the box. *Tally:* promise that descriptors pass through. *Kerf:* nothing.
- (c) The question is asked outside the box. *Haft:* split into a screen on the host and a worker in the box. *Tally:* a channel out of the box. *Kerf:* nothing.
- In each case, with no terminal at all: refuse, stop with an "owed consent" result, or follow a grant given beforehand. *Haft* must pick one for `haft run`; *Tally* must say whether a grant is a record.

> **Recommended, not decided: (c).** The question is asked by Haft outside the box, on its own terminal. With no terminal: refuse with an "owed consent" result, unless a grant was recorded beforehand; a grant is a Tally record. A boxed process with a terminal can inject input. A pending request is written down before asking; after a crash it counts as denied and is asked again.

**Q4. Does an unsigned local receipt count as evidence?** (O3; tR3:98 against tR1:84, tR2:109)
- (a) Yes locally, never for a merge. *Tally:* say so, and show which kind a verdict rests on. *Haft:* show it as local. *Kerf:* nothing.
- (b) Never; run again or sign. *Tally:* drop local reuse or give the host a key. *Haft:* accept slower gates. *Kerf:* nothing.
- (c) Only if it was made outside the agent's reach. *Tally:* store it where a boxed agent cannot write, and treat unboxed work as unproven. *Haft:* run in the box or lose the benefit. *Kerf:* nothing.

> **Recommended, not decided: (c) together with (a).** Reusable locally only if stored where a boxed process cannot write; always shown as local; never counted for a merge. The `hermetic` mark is derived by the runner, never written by the producer. Writfold's field lesson was: "A guard that did not run looked like a guard that passed" (writfold #704).

**Q5. What does Kerf hand to Tally, and in what format?** (C1-C4, O7, O8)
- (a) Kerf's own records. *Tally:* readers for `kerf.scan.v1` and `kerf.diff.classify.v1`, a pin type for marks in documents, and a rule for what a trivia verdict may change. *Kerf:* keep both formats stable; publish the scan schema.
- (b) One neutral record (path, digest, span, text) that either could produce. *Tally:* define it and one way in. *Kerf:* an output mode or a `jq` stage. *Haft:* could emit it for reads too (D3).
- (c) Nothing but an exit code: Kerf runs as a gate. *Tally:* tell a finding from a refusal (note on C5). *Kerf:* drop `T16` and `T17`. Citations stay Tally's own.

> **Recommended, not decided: (b).** One neutral record (path, digest, span, text), defined by Tally, that Kerf and Haft can both emit. No tool-specific flags in Tally, and one way in.

**Q6. Who is the source of truth for the hash of a file's contents?** (E8, E9, D3)
- (a) Each computes SHA-256 over raw bytes, by one written rule with shared test files. *Haft:* hash what it reads and patches. *Tally:* say that `blob_digest` is this hash, not a Git id. *Kerf:* nothing new.
- (b) The tool that touches the file reports it, and others trust the report. *Haft:* add digest and byte range to its receipts. *Tally:* mark such reads as reported by the harness. *Kerf:* already does.
- (c) Tally always hashes for itself. *Tally:* read the file again in the hook, within 15 ms, and accept that it may have changed since. *Haft:* send only path and lines. *Kerf:* nothing.

> **Recommended, not decided: (a).** Each computes SHA-256 over raw bytes, by one written rule with shared test files. No tool trusts another's report of a hash.

**Q7. What is the hook contract?** (A3-A8, D1-D5, G8)
- (a) Tally defines one neutral request and reply; Haft speaks it as `harness`. *Tally:* fields for all six events, a reply with rule, owed, source and next, and exit codes. *Haft:* send session start and cut, drop `Stop` or justify it.
- (b) Haft defines its callbacks and Tally adapts, as for other harnesses. *Haft:* publish the payloads. *Tally:* a Haft adapter within its 1,000-line limit.
- *Kerf:* nothing in either. Both need a rule for a late or broken hook: allow, ask or deny.

> **Recommended, not decided: (a).** Tally defines one neutral request and reply, and Haft speaks it. A late or broken hook denies. A hook that did not run can be told from one that passed. Same lesson as Q4.

**Q8. How does work leave the box?** (A16, G4, G6)
- (a) `tally seal` takes the candidate tree itself. *Tally:* name the run and describe the move and its conflicts. *Haft:* nothing.
- (b) The operator reviews and stages on the host. *Tally:* give the candidate's path. *Haft:* a way to open it from outside. Strop or `seam` does the staging (see 6).
- *Kerf:* nothing in either. Both need a rule for `/work` paths in Haft's journal.

> **Recommended, not decided: (b).** The operator reviews and stages on the host, and Tally gives the candidate's path. Fewest new mechanisms, and staging belongs to the editor and Git, as the owner's other projects have settled (section 6, "Split by mutation"). `tally seal` taking the tree itself can come later.

**Q9. Does a formatting-only change keep a pin alive?** (C3, O8, E16)
- (a) No, as Tally says now. *Kerf:* drop `T16`. *Tally:* nothing.
- (b) Yes, if Kerf says that the tokens are equal. *Tally:* a new pin verdict and trust in Kerf's lexers, for 13 languages. *Kerf:* treat comments that tools obey as tokens.
- (c) It only suggests a `Repin`. *Tally:* a batch form that keeps the rank check. *Kerf:* nothing.

> **Recommended, not decided: (c).** It only suggests a `Repin`, and the rank check stays. This avoids trusting thirteen lexers for a trust decision.

**Q10. Which shared conventions bind all three?** (6)
- (a) Collet's CLI grammar and location contract as they stand. *Kerf:* split exit 2 into 2 and 3. *Tally, Haft:* adopt the table; *Tally:* correct the fields in #8. *Haft, Kerf:* prefix their codes.
- (b) A family document that the three charters cite, with Collet's as input. *All:* one owner for it, and shared fixtures.
- (c) Only what crosses a seam is fixed (records, digests, hook exit codes). *All:* accept different habits elsewhere.

> **Recommended, not decided: (a).** Collet's CLI grammar and location contract as they stand (`path:line:col`, `collet.loc.v1`), plus this ledger for records, digests and hook codes. Error codes carry a per-tool prefix. One design source already exists in the owner's projects.

---

## Changes to this file

**2027-01-01, second reading**, before the first commit. 26 rows of sections 1 and 2 (A1-A3, A5, A8, A12, A13, A16-A19, A21, B1-B4, C1-C3, C5, C6, D2, D3, D6, E8, E9) and the rows of section 6 on schema names, locations, columns, diagnostic codes and exit codes were compared with the three repositories. Statuses and counts did not change. Corrected:

1. B1: `expected_kind` is needed only under `--grammar`, not by every splice request.
2. B3: the quotation "multi-file AST refactor" is from Haft's completeness page; the task table words it differently.
3. E8: Haft's locations carry a column.
4. E9: Haft does hash the images it reads, though no text file.
5. Section 6, schema name: Kerf's splice request lists no `schema` field.
6. Section 6, location record: which of Collet's fields are required and which default.
7. Section 6, unit of a column: Collet does state it (Unicode scalar values), and Kerf agrees.
8. Section 6, diagnostic codes: all of Tally's codes, and which numbers it shares.
9. Section 6, exit codes: Collet's table is in its code, not only in its RFC.

**Outside the three:** Strop's expectation of Kerf (end of section 6) has no provider text. The recommendation made to Kerf is to specify a filter mode: standard input to standard output, with no write to disk.

**Not confirmed:** whether the owner accepted the RFCs of the three projects; whether a terminal program works through the inherited standard input alone.
