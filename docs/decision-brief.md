# Decision brief: tally

The world charter written from this brief was accepted by the owner on 1 January 2027; the brief itself has not been signed separately.

Status: **draft, unsigned.** Sections 1, 2, 3 and 5 are the owner's to write. Until then they quote this repository's documents, which an agent wrote, or stand as open questions (`B1` to `B7`, at the end). On 2 January 2027 the owner answered B1, B3 and B6; those answers are paraphrased in the table at the end. Nothing else here is the owner's answer.

## 1. The problem

"Stochastic coding-agent workflows fail in predictable physical ways" (README:13). In short (README:15-19): notes stay after the code they describe has changed; an agent writes a test result for a test that did not run, or weakens the rules in one pull request and uses that in the next; a later session tries a failed idea again; a hook is bypassed and looks as if it had passed.

The documents do not say who has this problem (the owner has since answered: B1), how often, or what it costs (B2).

## 2. Tasks to be served

Drawn from the documents' 33 tasks and from use recorded in writfold. All six are in scope, with no order between them (B3). The owner has not accepted their wording.

| T | Task | Source |
|---|---|---|
| T1 | Someone opens a fresh session and gets where the work stands and what is owed | RFC 1, `T02`-`T04`; daily use in writfold |
| T2 | Someone writes down a finding or a failed idea, and is told when its source has changed | RFC 1, `T05`, `T06`, `T11` |
| T3 | Before a merge, someone learns which checks really ran on exactly this content | RFC 1, `T20`-`T23`, `T30` |
| T4 | The owner approves a change of the rules or a signed finding, and can replace a lost or leaked key | RFC 1, `T24`; the replacing is in no task list |
| T5 | Someone lets an agent work where it cannot touch the rest, then reviews and keeps or drops the result | RFC 1, `T26`-`T28` |
| T6 | A sibling program (haft, kerf) asks for context or a verdict, or hands over what it read | the seam ledger, rows A1, A3, C1 |

## 3. Non-goals

"Zero interactive chat TUIs, LLM APIs, or network I/O" and "Zero CMDB ontologies or custom query DSLs" (README:92-93). No pattern filters on commands and no background daemons (`AGENTS.md`:24-25).

## 4. What exists already

| Alternative | Serves | Falls short |
|---|---|---|
| Plain notes, tests in CI, protected branches | T1-T3. Required checks must be "`successful`, `skipped`, or `neutral`" [doc: GitHub, About protected branches] | a skipped check counts as good; notes do not follow the code |
| Writfold Core (being replaced by tally, not accompanied: B6): pinned records, `why` for a line, unsigned receipts, resume | T1, T2, part of T3 [doc: writfold guide] | "resists mistakes, not adversaries"; signing "only if a real multi-party need appears" [doc: its mission, 208, 139] |
| in-toto attestations: a signed statement about a subject | the format for T3 [doc: in-toto attestation spec] | no policy of its own, no notes |
| Hosted artifact attestations | T3 for builds: links an artifact to its workflow and commit [doc: GitHub, Artifact attestations] | made by the host's CI only |
| The Update Framework: a root key, "kept offline", names all others | the key design for T4 [doc: TUF specification 1.0.37, 2.1.1, 6.1] | a specification for software updates |

Cheapest step: for T3, CI and protected branches as they are; for the formats and the keys, borrow the last three designs.

## 5. What would cancel this

The documents name nothing. Proposed: B4 and B5.

## 6. Effort before looking again

Open: B7.

Signed: not signed.

## Open questions to the owner

Each proposal is a recommendation, not an answer. An answer stands only in the column "The owner's answer", paraphrased, with its date; the owner's exact words are not copied here. This section goes when the brief is signed.

On timing, the owner decided on 2 January 2027 that tally is built as soon as its model is sound and tauten 3.0 exists. This does not answer B4 or B7.

| id | Question | Options | Proposed, and why | Strongest evidence against | The owner's answer |
|---|---|---|---|---|---|
| B1 | Who is it for? | (a) one person and their agents; (b) small teams; (c) anyone who merges agents' work | **a**. The only recorded use of the earlier project is "one person and their agents" | With one person, operator and agent share a login, and most of the key design answers a need that (a) may not have | **(a)**. Tally is for one person and their agents; an ontology for a whole organisation is not a goal (2 January 2027). The evidence against does not change the scope: the key design stays as it is, and can be looked at again after first use |
| B2 | What shows that the problem is real? | (a) a count over past merges; (b) the owner's own cases; (c) take it as given | **a**, then b. Writfold's tracker holds about 11 defects where a receipt or gate read as passed and was not (#228, #1773, #1818) | Those are defects of the earlier tool, not failures of plain notes and CI | open |
| B3 | Are T1 to T6 the tasks, and which goes first if it must be smaller? | (a) all six; (b) T3 and T4 first; (c) T1 and T2 first | **b**. It is the part no other project of the owner has | Against b: T1 is "the only strong, first-hand signal of value in the whole project" (writfold mission:33) | **(a)**. All of T1 to T6 stay in scope, and no half is chosen to go first. The scope is kept as it is, since it was already cut down a lot from writfold (2 January 2027). The wording of the tasks is not accepted by this |
| B4 | Which measurable benefit, and what is the smallest pilot? | (a) false passes caught; (b) time to resume work; (c) damage an agent could not do | **a**. Pilot before the first verb: a throwaway script reruns the owed checks on a clean clone for the next 20 merges, with some planted false passes. Count what it finds that CI and notes missed. Stop if it finds only what CI found | "Seven pilots of the evidence, check and edit flow [...] found no measurable benefit over ordinary tools with good notes" (writfold mission:36). (a) is that flow again | open |
| B5 | How is "proved is not the same as used" avoided? | (a) no verb without a task a person or a sibling performs today; (b) judge at the first release | **a**. Writfold found "Twenty-nine proved kernels are called by no program" (#1692) | T4's recovery is done by nobody today; (a) read strictly would strike it | open |
| B6 | What happens to writfold? | (a) both are kept for a time; (b) tally replaces Core; (c) tally takes only what Core lacks | **a**, not followed. No document of either project said that Core ends | Against b: Core serves T1 and T2 today (section 4), and tally has no code. Against a: two ledgers for one person cost double upkeep, and nearly every planned verb has a counterpart in Core | **(b)**. Writfold is thrown away. Tally is a new, aggressive rewrite that replaces it, with no compatibility with it and no import from it (2 January 2027) |
| B7 | When does the owner look again? | (a) after the pilot; (b) after the first milestone | **a**. It costs days, not months | 20 merges may hold too few natural false passes to decide | open |
