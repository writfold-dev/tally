# World charter: tally

Status: accepted by the owner on 1 January 2027, as proposed (section 6).
Brief: docs/decision-brief.md, **unsigned draft**
Inventory: docs/world-inventory.md at 926b658, design only
Code read: none. Nothing here was run. Citations as in the inventory.

## 1. The world

### Entities
| Entity | What it is | Inventory |
|---|---|---|
| Record | a written claim, pinned to its sources | N1, N9 |
| Standing | a record's computed trust | N11 |
| Receipt | the result of one gate run | N26 |
| Gate | a check and the files it covers | N21 |
| Ledger | committed records and receipts; only grows | N19 |
| Policy | gates, schema, trusted public keys | N20 |
| Key | an operator's signs policy and records; a verifier's signs receipts | N15, N16 |
| Box | a sandbox with its own work tree | N36, N37 |
| Hook verdict | the answer to one proposed call | N34 |

31 more: inventory A.

### Outside actors
| Actor | What it can do without tally | Inventory |
|---|---|---|
| Agent outside a box | write any file the user can | A1 |
| Agent in a box | change its tree and outbox | A2 |
| Pull request author | change code, ledger, policy | A3 |
| Operator | edit anything; lose a key | A4 |
| Key thief | sign as the owner | A14 |
| Haft, kerf | send requests and records | ledger |

Nine more: inventory B.

### Verbs
Changes: `record` (V2; T2), `record --attest` (V3; T4), `ingest` (V10; T2, T6), `box` (V32; T5), `seal` (V33; T3, T5).
Observes: `stale` (V11; T2), `gate status` (V25; T3), `verify` (V34; T3), `packet` (V31; T1, T6).
Both: `gate run` (V26; T3), `hook` (V36; T6).
No verb: signing policy, rotating or revoking (inventory C2). 27 others: inventory C1.

### Assumptions
AS1. Signatures and SHA-256 cannot be forged.
AS2. The sandbox holds.
AS3. The platform's reviewer account is the owner's.

### Seams
From [the ledger](family/seam-ledger.md); also open: A16; A21 and C6.
| Sibling | Tally needs | Tally provides | Ledger | Status |
|---|---|---|---|---|
| haft | the event in tally's terms | a hook verdict | A3, D4 | provider contradicts |
| haft | a denial when none comes | reason, source, next step | A5, A6 | provider silent |
| haft | notice of a context cut | a context packet | A1, D2 | provider silent |
| haft | a terminal of its own | a box | A9, A12, A13 | provider contradicts |
| kerf | citations: path, digest, span, text | one way in | C1, C2 | provider silent |
| kerf | a suggestion, not a renewal | the rank-checked repin | C3 | provider contradicts |

## 2. Objectives

### O1. Safety: evidence cannot be made up or lost
Statement: Whatever a program without an enrolled key does, and however keys rotate, a record is shown as attested only under an operator's signature, a check is shown as passed only for a run tally observed or a verifier signed, and an honest rotation lowers neither.
Protects: T2, T3.
Parameter: D2, F1, F2.
Status: proposed (in force as proposed, provisional)
Evidence today: none. Inventory G0, G1.
Check to write: the actors' moves written out, each reaching its guard (method 4, invariant; Alloy).

### O2. Controllability: keys
Statement: From a lost or a leaked key, operations open to the owner lead back to a project whose policy the owner alone can change, and no holder of a leaked key can prevent it.
Protects: T3, T4.
Parameter: D3, D4, F2.
Status: proposed (in force as proposed, provisional)
Evidence today: none. Inventory G0, G2.
Check to write: an owner's operation always brings recovery nearer while the thief moves (method 4, enabled and decreasing; Alloy).

### O3. Closure across the seam
Statement: Each request and record haft and kerf send is one tally accepts, and each reply of tally, or its absence, is one they handle.
Protects: T1, T5, T6.
Parameter: D5, D6, D7.
Status: proposed (in force as proposed, provisional)
Evidence today: none. Inventory G4.
Check to write: example files read by both sides (method 4, producer within consumer; tests).

### 2b. Why each objective is here
O1: an agent outside a box writes a receipt marked `hermetic: true` for a check that never ran; `gate status` and `seal` reuse it unsigned (tR3:98). More: G1.
O2: a thief with one active operator key signs the revocation of the honest keys; revocation is permanent (tR1:72, 76). More: G2.
O3: haft calls `tally hook PreToolUse`; tally takes a harness name there (ledger A3). More: G4.

## 3. Decisions

### 3a. Asked now
Proposals are recommendations; the contested rows are not answered (section 6).

| id | Question | Options | Proposed | Against the proposal | Answer |
|---|---|---|---|---|---|
| D1 | Is section 1 the world? | yes; or name what is missing, wrong or unwanted | yes | No RFC has a key thief (tR1:80-90, 104). Nothing says why one tool holds ledger, sandbox, gates and sealing (inventory L). | |
| D2 (contested) | Does an unsigned local receipt count? (ledger Q4) | (a) locally, never for a merge. (b) never. (c) as (a), if stored beyond a box's reach; shown as "local", never "passed"; tally derives `hermetic` | c: a check that did not run must not look passed | An agent outside a box reaches every store (inventory A1). There only the label protects, and `seal` can be fooled until `verify`. | |
| D3 (contested) | Who may revoke and enrol keys? | (a) any active operator key, as now. (b) an offline root key. (c) several keys together | b, as The Update Framework does | For one person it is one more secret to lose, leaving only the platform's override. Writfold waits until "a real multi-party need appears" (mission:139). | |
| D4 (contested) | What does revoking a key do to records it signed? | (a) all lose rank, as now. (b) those merged earlier await re-signing, protected from unsigned retirement | b: (a) lowers honest records again | Signatures carry no trusted time: records the thief merged before discovery stay protected too, until reviewed. | |
| D5 (contested) | What is the hook contract? (ledger Q7) | (a) tally defines one neutral request and reply; a late or broken hook denies. (b) haft defines, tally adapts | a | Under load 104 of 960 writfold guard decisions ended undecided (RFC readers-do-not-write); (a) would have stopped that work. Other harnesses let timed-out hooks pass anyway. | |
| D6 (contested) | Who owns the sandbox? (ledger Q2) | (a) tally, around all of haft. (b) tally; haft stays outside and boxes each command. (c) each its own | b: one sandbox; haft keeps terminal and state | Haft's own `patch` then writes outside any box. Tally's box is planned once per run (tR4:26, 41), not per command. | |
| D7 (contested) | What does kerf hand to tally? (ledger Q5) | (a) kerf's own records. (b) one neutral record: path, digest, span, text. (c) an exit code | b: no tool-specific flags | `kerf.scan.v1` already has all four (kerf RFC 4:45), so (b) only renames fields. Either way tally lacks a pin for a mark in a user's document (ledger C2). | |

### 3b. Stated defaults
| id | Choice | Default | Why this default |
|---|---|---|---|
| F1 | O1: which actors | all without an enrolled key | narrowest holding O1's failure |
| F2 | Platform policy override | the owner's act; last resort for the root key | tR4:65; AS3 |
| F3 | Risk of a command (ledger Q1) | nobody classifies; only leaving the box is asked | D6; tAG:25 |
| F4 | Content hash (ledger Q6) | each computes SHA-256 over raw bytes | tR3:37, 39 |
| F5 | Leaving the box (ledger Q8) | the operator stages; tally gives the path | tR4:55 |
| F6 | Conventions (ledger Q10) | Collet's CLI grammar and locations; prefixed codes | one source exists |

### 3c. Deferred
| id | Question | Decided when | Until then, checks assume |
|---|---|---|---|
| F7 | Is a grant of consent a tally record? (ledger Q3) | haft's charter settles who asks | no terminal and no grant: refused |
| F8 | May a formatting-only change renew a pin? (ledger Q9) | an RFC proposes a batch repin | no: it only suggests one |
| F9 | Which refusals are permanent? | the O2 check reports one | none about keys |

## 4. Menu entries not chosen
Faithfulness, idempotence and determinism: ingredient present (G3, G5).
Coverage: no class stated (G6).

## 5. Pointers
Inventory: 26 disagreements or gaps (C3, not filed), strong statements (I), other concerns (H).
Earlier claims, not evidence: `models/relational/`, `docs/model/`, the `T01`-`T33` table.

## 6. Acceptance record
| id | Answer | The owner's words | Date | Where said |
|---|---|---|---|---|
| D1 | yes: section 1 is the world, as proposed | the quotation below | 1 January 2027 | in the working session |
| 3b | not struck | the quotation below | 1 January 2027 | in the working session |

Accepted by the owner on 1 January 2027, as proposed. The owner's words:

> "for the charters mark them as accepted please and if I find anything missing while going through them I'll come back here to brainstorm"

Every option marked as proposed is in force. The owner may reopen any row. A change to an accepted charter is an amendment proposed to the owner, never made by an agent.

**Contested rows, left for the owner: D2, D3, D4, D5, D6 and D7.** A general acceptance does not answer a contested row; only the owner's answer by row id does. Until then each stays open, its proposed option is in force provisionally under the general acceptance, and a check written on it is marked `provisional`. One message can answer them all.

The deferred rows (3c) stay deferred until their deciding events.

## 7. Amendment log
| # | Date | What changed | Why (evidence) | Signed |
|---|---|---|---|---|
