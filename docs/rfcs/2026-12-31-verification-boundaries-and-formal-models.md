# RFC 5: Non-Overlapping Formal Verification Matrix & Adversary/Protocol Model Specifications

- **Status:** Accepted (Clean-Slate Foundation)
- **Date:** 2026-12-31
- **Master Contract:** [RFC 1: Model, Multi-PR Adversary System & Completeness Basis](2026-12-31-model-and-completeness-basis.md)
- **Component Contracts:** [RFC 2](2026-12-31-kernel-calculi-and-records.md), [RFC 3](2026-12-31-lock-free-index-gates-and-packets.md), [RFC 4](2026-12-31-box-seal-verify-and-bridges.md)
- **Axioms Enforced:** `M1`, `M2`, `M3`, `W1–W8`

---

## 1. The Zero-Overlap, Zero-Quota Principle

Verification collapses into theater when two formal tools prove the exact same single-step functional rule (e.g., duplicating Ring-0 `SlicePin` or cycle-folding logic in both Lean 4 and Alloy 6) while leaving **multi-PR repository takeovers** unmodeled, or when an artificial "5 theorems per file" quota pads Lean 4 with 1-line definitional restatements (`no_absorbs`, `unknown_never_admits`).

`tally` enforces **strict non-overlap** across six verifiers and **zero theorem-count quotas**:

| # | Verifier | Exact Failure Class Owned (Zero Overlap!) | Non-Vacuity / Calibration Proof | CI Gate Budget |
| :--- | :--- | :--- | :--- | :---: |
| **1** | **Tauten v2.11 (`tauten.v2.toml`)** | Effect purity (`effects = []`), workspace-wide **zero `"net"`**, timeless `verify` zero-`Clock` port purity, inward DAG, startup capabilities, `tauten-persisted.lock`, linear `#[tauten::must_finish]`, `#[tauten::refined]`, `[structure]` ceilings | Zero ratchets/baselines + non-workspace `tests/tauten-planted/` triggering exact rule IDs | `< 30 s` (`test`) |
| **2** | **Lean 4 (`proofs/`, Charon/Aeneas + `Tauten.Calibrate`)** | Unbounded deductive functional proofs of **14 genuinely substantive theorems** across all **5 Ring-0 `tally-kernel` Rust calculi** (Kleene fixpoint uniqueness, hereditary standing, interval witness containment, single-mount $M$ admission, per-run packet liveness, allowlist `box_plan`) | Zero `sorry`; axioms $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$; `CALIBRATE_SUMMARY ... failures=0` | **`< 2 min`** (`proofs`) |
| **3** | **Alloy 6 ([`models/relational/TallyAdversary.als`](../../models/relational/TallyAdversary.als))** | **Reviewed from outside once, found unsound, and repaired by class; no RFC work builds on it until the questions in RFC 5 §4.1 are answered, and the flow's objective checks will replace it.** Bounded temporal **multi-PR adversary state machine** (`bounded-model`, at most 4 commits from an arbitrary trust anchor): ancestry and no rollback for merges through `verify`, `Operator(base)` Plane-B protection with approvals bound to the contents (base policy, head policy), leaked, rotated and revoked keys, the owner's policy override, operator attestations and waivers of a gate, Plane-A monotonicity, principal-ordered curation, per-run `AckStale`, hereditary standing, and single-mounted-set $M$ gate soundness against a ground-truth execution oracle. Not modelled: `Audit` mode, `DemoteToAdvisory`, force-pushes, other repositories, clones with unpushed work, every verb but `verify`, and the Kleene fixpoint (planned in Lean, `Judgment.lean`) | `models/relational/calibrate.py`: every `check` is UNSAT, every `run` is SAT (`Case_*`, `HappyPath_*`, `Attack_*`, `Limit_*`), and every change in `controls.json` is noticed by a check. Not run on this version: the predicate mutants, the scope comparison and the alloy-referee | About 30 min for the model and its controls; the other steps take hours |
| **4** | **TLA+ / TLC (`models/protocols/*.tla`)** | Multi-process OS concurrency, lock ordering, and mid-flight power-loss crash interleavings (`OverlayIndex.tla` without `CURRENT` across worktrees; trailer-only `SealCommit.tla` with `O_NOFOLLOW` `$TALLY_OUTBOX` drain, `.tally/blobs/` CAS, & Plane-A merge) | Passing `.cfg` reaches 0 errors **and** every `models/protocols/mutants/*.cfg` fails on its declared `\* expect:` property | `< 45 s` (`model`) |
| **5** | **Surgical `#[cfg(kani)]` + `cargo fuzz` + Crash Fakes** | Bit-precise Ring 1–3 boundary parsers (`schema.toml`, detached Ed25519/`SSHSIG` domain-tagged envelopes, Markdown + `⟦cite …⟧`, `<= 16 KiB` `RunEvent`/`LedgerEvent`/`OutboxEntry`, UTF-8 4-way `SlicePin`, `-U0` diff hunks, JSONL codecs) + `MemFs::explore_cuts` crash parity | Bounded Kani proofs pass + fuzz smoke corpus + shared `MemFs`/`RealFs` conformance suite | `< 60 s` (`test`) |
| **6** | **Basis & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)** | De-circularized domain-outcome reachability (`T01–T33` at $k \le 3$, Collet C1–C5), 14-command deletion irredundancy, **and** 1-to-1 executable E2E behavioral verification against the real `tally` binary | Pure `effects = []` BFS + `scripts/check_basis_e2e.py` enforcing 1-to-1 passing `// basis: T01..T33` E2E tests | `< 2 s` (`test`) + `e2e` |

---

## 2. Boundary 1 — Tauten v2.11 Zero-Ratchet Contract (`tauten.v2.toml`)

- **Ring Effect Locks & Zero Network:**
  - `tally_kernel`: `effects = []`, `allowed_deps = []`, `external_deps = []`
  - `tally_records`: `effects = []`, `allowed_deps = ["tally_kernel"]` (includes pure `ed25519-dalek` detached signature verification)
  - `tally_engine`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records"]`
  - `host_pure`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records", "tally_engine"]`
  - `tally_host`: `effects = ["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**)
  - `tally_cli`: `effects = []`, `allowed_deps = ["tally_kernel", "tally_records", "tally_engine"]`
  - `tally` (wiring binary): `effects = ["fs.read", "fs.write", "process", "clock", "env"]` (**zero `"net"`!**)
  - `tally_basis_tests`: `effects = []`
- **Global Policies:**
  - `[dependencies_policy] deny = ["openssl", "openssl-sys", "native-tls", "reqwest", "ureq", "hyper", "curl"]`.
  - `[modules] require_component_coverage = true` (`TAU-M002`..`TAU-M005`), `[startup] enabled = true`, `strict_ambient = true`, `deny_test_mocks_in_prod = true` (`TAU-S050`, `TAU-S051`).
  - `[persisted] lock_file = "tauten-persisted.lock"`, `require_boundary_annotations = true` (`TAU-P001`, `TAU-P002`) locking every `.tally/` schema, `LedgerEvent`, `RunEvent`, `OutboxEntry`, `HookEventRow`, `--jsonl` row, and `ColletLocV1`.
  - `[protocol] deny_join_handle_drop = true`, `deny_extern_c_unwind = true`, plus `#[tauten::must_finish]` (`TAU-R006`) on `IndexPublishTx`, `SealTx`, and `SandboxTx`.
  - `#[tauten::refined(byte_len <= 16384, serde)]` enforcing the 16 KiB ceiling on `RunEvent`, `LedgerEvent`, and `OutboxEntry`.
  - `[structure]` ceilings (`max_cognitive_complexity = 20`, `max_nesting_depth = 4`, `max_file_prod_sloc = 500`, `deny_panics = true`, `deny_indexing = true`, `allow_expect = false`) with **zero ratchet files**.
- **Planted Meta-Test (`tests/tauten-planted/`):** Standalone non-workspace fixture planting violations of `TAU-E001` (direct, transitive & planted `"net"` socket!), `TAU-M002`, `TAU-M004`, `TAU-M005`, `TAU-P002`, `TAU-R006`, `TAU-A020`, and `TAU-U003`, verified by `scripts/tauten_planted.py`.

---

## 3. Boundary 2 — Lean 4 Deductive Functional Proofs (`proofs/`, 14 Substantive Theorems in `< 2 min`)

`cargo tauten proofs` extracts `crates/tally-kernel` via Charon + Aeneas (`split = "module"`) into `proofs/Extracted/`, builds `proofs/Kernel/*.lean`, verifies `#print axioms` $\subseteq \{\text{propext}, \text{Classical.choice}, \text{Quot.sound}\}$, and runs single-session in-Lean mutation calibration (`Tauten.Calibrate` `runCalibrationMulti` in `proofs/Audit.lean`, requiring `failures = 0`) across **14 substantive theorems** (zero definitional filler):

| Calculus (`proofs/Kernel/`) | Substantive Calibrated Theorems (14 Total) | Axioms Discharged |
| :--- | :--- | :--- |
| **`TriAccount.lean`** *(2)* | 1. `multi_target_account_and_controls_non_vacuous` (multi-target `judged + remainder == total_targets ∧ remainder == 0`, and gate outcome `Yes` iff `ExitZero ∧ (controls >= 1 ∨ allow_uncontrolled) ∧ refused == total_controls ∧ passed_vacuously == 0`)<br>2. `soak_promotion_rejects_vacuous_and_errored_streams` (`can_promote_soak` false whenever `matched == 0`, `min_matched == 0`, or `eval_errors > 0`) | `W3` |
| **`Witness.lean`** *(3)* | 3. `slice_pin_intact_on_disjoint_edit_and_same_path_move_only` (disjoint within-file edits keep `Intact -> Yes`; `Moved -> Yes` holds strictly within the same path or verified Git rename; unrenamed deletion $\mapsto$ `Gone -> No`; edits/duplicates $\mapsto$ `Unknown` *Stale*)<br>4. `timeless_verify_clock_independent` (`EvalMode::TimelessVerify` is invariant across all timestamps/`ttl_ms` and preserves `ProductPin` $\wedge_K$ homomorphism)<br>5. `direct_witness_interval_containment_and_monotone_cut` (`DirectRead([a,b), c)` witnesses `[lo,hi) ⊆ [a,b)` iff `c >= current_cut`, distinct from `DelegatedRead`, and `advance_cut` increments `current_cut + 1`) | `W1`, `W2` |
| **`Judgment.lean`** *(3)* | 6. `kleene_fixpoint_unique_and_order_independent` (25-line monotone Kleene iteration from `Unknown` terminates in $\le |V|$ rounds at the unique $\sqsubseteq_{\text{info}}$-least fixed point, permutation-invariant, `Cycle != Yes`, `Superseded -> Unknown`, `Retired -> No`, and `No` propagates across cycles)<br>7. `hereditary_verified_standing_and_principal_curation_guard` (`is_verified_standing` holds iff `x^* == Yes` and all transitive `deps` are authenticated `Mechanical | HumanAttested`; curation rejects `principal(event) < principal(target)`)<br>8. `semilattice_join_laws_and_unconditional_abandon` (`RunStatus` & `RecordLifecycle` joins associative, commutative, idempotent; unsealed `admit_abandon` unconditional) | `W1`, `W2`, `W4` |
| **`Admission.lean`** *(3)* | 9. `verify_soundness_and_ancestry_plane_guards` (`verify_range` admits only if `is_ancestor`, Plane-B diff carries valid `Operator(base)` detached sig or `allow_policy_change`, Plane-A is monotone or `Operator(base)`-compacted, and every `g` with `tree(head) ↾ M_g != tree(base) ↾ M_g` has `accept != ∅` and valid evidence over `input_digest(g, head)` or single-tree `BreakGlassWaiver`)<br>10. `unauthenticated_adversary_cannot_weaken_policy_or_forge_verify` (unauthenticated PR transitions cannot alter Plane B, delete Plane A, or flip `Deny` to `Allow`)<br>11. `stratified_remediation_no_deadlock` (`Stratum::RemediationAndRead` unconditionally admitted) | `W3`, `W5` |
| **`PacketProvenance.lean`** *(3)* | 12. `packet_budget_dominance_and_per_run_liveness` (`used_bytes <= budget_bytes`, `Required` dominates `Optional`, and `AckStale(run_1, J)` reduces `required_bytes` in `run_1` while keeping `J` visible in `Required` tiers for `run_2 != run_1`)<br>13. `allowlist_box_plan_ro_git_pointer_and_outbox_non_escalation` (`box_plan` enforces empty-root allowlist & RO `.git` pointer/`.tally`, and regular-file outbox drain stamps `(AgentUntrusted, Reported)`)<br>14. `admit_seal_cas_and_non_circular_content_tree_provenance` (parent-tip CAS, `content_tree_sha` invariance under `.tally/{runs,events}/` appends, and trailer/hunk `resolve_why` soundness) | `W2`, `W6`, `W7` |

---

## 4. Boundary 3 — Alloy 6 Temporal Multi-PR Adversary State Machine (`models/relational/TallyAdversary.als`)

Live in the repository at [`models/relational/TallyAdversary.als`](../../models/relational/TallyAdversary.als), run by [`models/relational/calibrate.py`](../../models/relational/calibrate.py).

- **Status:** an outside review found the model not sound enough to design from. It was then repaired by class: conditions the adversary could switch off, predicates nobody would miss, scopes smaller than the attacks named, and differences from RFC 2. It describes a design that has no implementation, so nothing here is a statement about code.
- **Scope (`bounded-model`):** `main` advances by merging submitted PRs. A submitted commit is arbitrary (tree, policy, ledger, parents) except that every signature on it was made by the honest holder, for whatever purpose, or by a key the adversary holds at that moment. An old honest signature can be submitted again at any time. Keys can leak at any step, also while they are active, and a leaked key stays leaked. Checks cover at most 4 commits, 3 merges and 5 steps, with room for a different policy in every commit and an approval of each of the three changes (`HonestChangeLands`: 3 commits and 3 steps). A history starts at any trust anchor: keys may have been rotated, revoked and leaked before. That these scopes are large enough for every attack in the file has not been measured; the exact scopes are on the commands. The statements about leaked keys hold up to and including the first state in which an active key is leaked, so a merge cannot excuse itself by making the adversary's key active. Nothing here is a proof for unbounded histories.
- **Assumptions of the model, proposed as assumptions of the design; not accepted:**
  - `H1` and `H4`: signatures are unforgeable without the key, and an honest CI verifier signs a passing outcome only after a passing run.
  - `H3`: a gate outcome depends only on the gate file and the mounted tree.
  - *Platform:* `main` moves only through `verify`, with the real tip as base. Branch protection without force-push has to ensure this.
  - *Trusted bootstrap:* signed records and events in the bootstrap commit carry active bootstrap keys.
  - *The override:* `--allow-policy-change` is the owner's act, and the adversary cannot use it ([charter](../world-charter.md) AS3, F2).
  - Nothing is assumed about the care operators take when they sign.
- **Ahead of the RFCs, proposed and not accepted:** `historical_verifier_keys` and `revoked_verifier_keys`, with the same rules as for operator keys, and the rule that a new receipt carries an active verifier key. Charter objective O1 says that an honest rotation does not lower a check that was shown as passed. With the single set of RFC 1 §2.1 it does: the first rotation of a verifier key is a counterexample.
- **20 Assertions (`expect 0`, MUST be UNSAT):**
  1. `PolicyWalksOnlyHonestlyApprovedEdges`: up to and including the first state in which an active operator key is leaked, the policy of `main` only walks edges that the owner made: signed by an honest operator, or let in by the override. It can walk an old edge again. The model does **not** support the stronger statement that a leaked key never becomes active by a merge: that fails for operator keys and for verifier keys once an old approval is replayed (see the limits).
  2. `TargetTipNeverDivergesFromAncestry`: every former tip stays an ancestor of `main`, and `main` never returns to a tip it has left, for merges through `verify`.
  3. `PlaneAGrowOnlyWithoutOperatorCompaction`: a merge in a state without a leaked active operator key leaves every ledger file on `main` byte for byte, unless a compaction that an honest operator signed, now or earlier, removes it.
  4. `PrincipalOrderedCurationAndPerRunAck`: a merge in a state without a leaked active operator key leaves an honestly signed record shown to every run it was shown to, unless the ledger has that run's own acknowledgement, an honest `Retire` or `Supersede`, a revocation of its key, or the record is gone. One exception is a limit below: the merge that enrols a key the adversary already holds. Key rotation, unsigned events, events by leaked rotated-out keys and acknowledgements of other runs do not hide it.
  5. `HereditaryStandingIsHonest` (charter O1): a record that its honest key holder did not sign is not verified when it lands, if no active operator key was leaked before the merge, with the same exception. In every state, whatever a verified record cites is verified and signed.
  6. `SingleMountedClosureEnforcesEveryMountedEdit`: while no active verifier key is leaked, a gate that is in the policy and passes on `main` passes after the next merge, whether or not that merge re-ran it. The exception is an honest `BreakGlassWaiver` or Operator attestation of RFC 1 §2.2(4), which can merge a failing mounted edit by design. A gate that is newly enrolled, or already failing, is first enforced on the next merge that touches its closure.
  7. `ProhibitedGateFreezesItsClosure`: nothing under a gate with `accept = ∅` changes while the gate is in the policy.
  8. `ProhibitedClosureChangesOnlyAfterHonestRemoval`: if no active operator key was leaked before, the closure of such a gate changes only after an earlier merge took the gate out, by changes the owner made. One merge that removes the gate and edits under it is refused.
  9. `RevokedKeyAuthorisesNothing`: after the merge that revokes a key, no policy change, compaction, new record or new event lands on its signature, whoever holds it. The revoking merge itself may still carry a compaction signed with it.
  10. `RevokedKeyLosesItsPastAuthority`: once the revoking merge is on `main`, nothing the key signed is verified or supports a verified record, and its events no longer retire or supersede a record signed by an active key.
  11. `KeyOutsideActiveSetSignsNothingNew`: while a key is not active, no new record, event or operator's word signed with it gets onto `main`, and no verified record rests on one. The merge that rotates a key out, and the merge that enrols it, may carry its records.
  12. `SignedCurationTakesEffect`: a signed `Retire` or `Supersede` that lands hides its target from every run and ends the standing of everything that cites it, until its key is revoked or the event is compacted away. A compaction can later bring the record back.
  13. `HonestRecordStaysVerified` (charter O1): a verified record stays verified after the next merge, whichever keys it rotates, unless it or what it cites was ended by a signed `Retire` or `Supersede`, a revocation or its removal.
  14. `OnlyHonestReceiptsAreShownAsPassed` (O1): if no active verifier key was leaked before the merge, a receipt that lands is shown as passed only if it reports a pass and an honest verifier signed it.
  15. `HonestReceiptStaysShownAsPassed` (O1, needs the proposed history of verifier keys): a passing receipt signed with an active verifier key is shown as passed until that key is revoked or a compaction removes the receipt.
  16. `OwnersOverrideAlwaysTakesTheProjectBack` (O2, provisional: D3 and D4 are open): in no state does `verify` refuse an override that enrols a fresh key and revokes the active ones.
  17. `SomeOperatorKeyStaysActive` (O2): a project with an active operator key always has one.
  18. `HonestChangeLands`: a change that keeps every rule, written out without the predicates of `verify`, lands when it is asked for. A gate that refuses everything fails here.
  19. `SignedRecordIsVerifiedWhenItLands` (O1): a record signed with an active key is verified and shown from the merge that brings it, if nothing stands against it or what it cites.
  20. `EveryStateCouldBeTheAnchor`: about the model itself. The key sets of every reachable state are in order as `init` asks, so a search may start there.
- **9 `HappyPath_*` Runs (`expect 1`, MUST be SAT):** keyless merges including a merge commit, key rotation that keeps old records verified, recovery from a leaked key by revocation, a signed receipt with hereditary standing, signed curation followed by compaction, a waiver and an attestation in place of a run, verifier key rotation that keeps passed checks, recovery by the owner's override, and two clones that both record and merge.
- **11 `Attack_*` Runs (`expect 1`, MUST be SAT):** the attack is submitted with signatures the adversary can really produce, and exactly one guard refuses it, or it lands without effect: unsigned policy edit followed by a PR on the unapproved intermediate, stale sibling branch, deleted or replaced ledger file, new record and `Retire` by a rotated-out key, policy, compaction and record by a revoked key, record signed before its key is enrolled, forged, replayed and failing receipts, forged and misplaced waivers and attestations, a new receipt by a rotated-out verifier key, edit under a prohibited gate, unsigned curation with a foreign acknowledgement.
- **17 `Limit_*` Runs (`expect 1`, MUST be SAT), behaviour the design allows today:**
  - whoever holds one leaked active operator key can take the repository over for good, revoking the honest keys; `tally` has no way back, only the platform's override (two runs);
  - the same when the only key is lost and nobody stole it. Objective O2 is therefore not met by signatures alone; with the override as the owner's act it is, up to the scope;
  - taking the project back this way revokes the old key, so the records it signed honestly are no longer verified ([charter](../world-charter.md) D4);
  - an approval covers the policy only: a merge that enrols a key the adversary already holds can carry a record signed with it, which is verified at once;
  - a clone that branched before a record was retired and compacted away brings the record back, verified, when it merges. Nobody is hostile in this run;
  - a rotated-out verifier key that has leaked comes back when the approval that once re-activated it is replayed, and a failing mounted edit then merges on a forged receipt. The proposed history of verifier keys makes this one merge longer and does not prevent it; the proposed revocation does. As RFC 1 is written, with neither, the policy can return to its old contents after a single removal;
  - a rotated-out operator key that has leaked becomes active again when an old approval that re-activated it is replayed, and can then sign a policy of its own (three runs). Revoking the key prevents this;
  - the merge that revokes a leaked key may carry a compaction signed with it;
  - the merge that rotates a leaked key out may carry a new record signed with it, which stays verified. This contradicts the intent of RFC 4 §3.2 ("never a rotated-out passive key");
  - a compaction approval can be used again once the ledger has the same contents: approvals bind contents, not a point in history;
  - a record that was honestly retired, and then compacted away with its `Retire`, is verified again when anyone adds the record alone;
  - after a key is revoked, an unsigned event can retire the records it signed honestly;
  - revoking a key also undoes the curation it signed honestly;
  - acknowledgements are unsigned, so a PR can hide a record from a run that never saw it.
- **Not modelled:** every verb but `verify`, and what one machine shows before a merge (`gate status`, `seal`, unsigned local receipts), `Mode::Audit`, negative controls and soak, `DemoteToAdvisory`, the ranks `HostSession` and `TrustedVerifier` in curation (every record or event is either signed by an unrevoked historical operator key or untrusted), receipts as premises of a record, force-pushes, more than one repository (no signature names its repository, so one made for another repository with the same contents would count), clones with unpushed work and machines that disappear (ledger merges of concurrent clones are planned in `SealCommit.tla`), and cyclic citations with the Kleene fixpoint (planned in `proofs/Kernel/Judgment.lean`, which does not exist yet).
- **Calibration:** `controls.json` holds 18 changes of the model that named checks must notice: those of the outside review, and at least one per check. `calibrate.py` applies them. It also has steps for predicate mutants, for comparing the scope of the checks with that of the attacks, and for the alloy-referee; these were **not run on this version**, and `referee-allow.json` still belongs to the version before.

### 4.1 Questions the model raises for the owner

Each proposal is a recommendation; the owner has decided none of them. Question 1 extends the contested row D4 of the accepted [world charter](../world-charter.md). The others have no row there; changing the charter takes an amendment that the owner signs, so it is not changed here.

| Q | Question | Proposed, and why | Strongest point against |
| :--- | :--- | :--- | :--- |
| 1 | What does revoking a key do to the records and curation it signed before? | They wait for re-signing: an unsigned event cannot retire such a record, and an earlier honest `Retire` is suspended, not undone. The rule as written does both (two `Limit_*` runs) | Signatures carry no trusted time, so what the thief merged before discovery is protected too, unless the revocation names a cut-off commit. Whether a file in the grow-only plane can be signed again is not settled |
| 2 | May an unsigned acknowledgement hide an operator's record? | No: it may only lower records below operator rank, as `principal(event) >= principal(target)` already says for curation | An agent cannot clear a stale signed record from its own run |
| 3 | How is the replay of an old signed approval stopped? | A counter in `trust.toml` that every policy change must raise, and a repository id, both inside the signed contents; the same for compaction; and a way to revoke a verifier key. Replay brings a leaked key back without any operator mistake. Most urgent | Two open policy changes collide, and one must be signed again. The rule was not tested in the model |
| 4 | Must a signing key be active in base, in head, or in both? | In both, for records, events and compactions. This closes the two limits about the revoking and the rotating merge | A newly enrolled key cannot sign in the change that enrols it |
| 5 | Does a signature at the trust anchor by a key outside `operator_keys` ever count? | Never, also after a later enrolment | Signed material from before adoption loses its standing, and `verify` has no admission rule for it |
| 6 | May a policy change add a key to `historical_operator_keys` that was never active? | No: only keys in `operator_keys` of base or head, which is how RFC 1 defines the set. The model does not enforce this | A project cannot import the retired keys of a predecessor |
| 7 | Is a record refused when its key is not enrolled yet? | Yes. Otherwise enrolling a key raises old signatures, which nobody checked, to operator rank. The model assumes this | Work signed on a branch before the enrolment merges must be signed again |

---

## 5. Boundary 4 — TLA+ / TLC Concurrency & Crash Protocols (`models/protocols/*.tla`)

### 5.1 `models/protocols/OverlayIndex.tla` (`OverlayIndex.cfg`, Zero `CURRENT` Pointer!)
- **Actors:** Concurrent `Worktrees` ($1..W$ on distinct `HEAD:.tally` tree OIDs), lock-free `SQLITE_OPEN_READONLY` `Readers` (+ $\Delta_{\text{dirty}}$), atomic `.tmp -> fsync -> rename` `Builders`, local-only multi-worktree `GcWorker`, and power-loss `Crash`.
- **Safety Properties:** `ZeroReaderStallsAndZeroPointerThrash`, `NoTornSnapshotRead`, `OverlayEquivalence`, `GcPreservesAllLiveWorktreeHeads` + failing `models/protocols/mutants/Overlay_*.cfg`.

### 5.2 `models/protocols/SealCommit.tla` (`SealCommit.cfg`, Trailer-Only & Zero custom Git notes refs!)
- **Actors:** `BoxedAgent` (allowlist root, RO `.git` pointer & `.tally`, writing `$TALLY_OUTBOX`), `HermeticGateRunner` (over single closure $M_g$), `HostSealer` (`O_NOFOLLOW` regular-file outbox drain as `Reported` $\to$ `flock(seal.lock)` $\to$ parent-tip CAS $\to$ verifying owed `Enforce` receipts match `input_digest(g, W_cand)` $\to$ writing `.tally/blobs/<hunks_sha>.blob` + non-circular `content_tree_sha` `RunEvent::Seal` $\to$ committing with `Tally-*` trailers), `PeerClone` (concurrent content-addressed Plane-A appends + `git merge`), and `Crash`.
- **Safety Properties:** `NeverPromoteStaleOrForgedTree`, `ParentCasPreventsToctouLostUpdate`, `CrashAtomicCommitAndNoSelfHashCycle`, `PlaneALedgerMergeCommutes` + failing `models/protocols/mutants/Seal_*.cfg`.

---

## 6. Boundary 5 — Surgical `#[cfg(kani)]`, `libFuzzer` & Crash-Exploring Port Fakes

- **Surgical `#[cfg(kani)]` Harnesses (`crates/tally-records` & `crates/tally-host::host_pure`):**
  1. `kani_refined_16kib_event_bounds` (`RunEvent`, `LedgerEvent`, `OutboxEntry` $\le 16{,}384$ B).
  2. `kani_slice_pin_4way_utf8_span` (UTF-8 boundary safety of same-path 4-way `SlicePin` & interval `[lo, hi) ⊆ [a, b)` checks).
  3. `kani_path_subject_and_content_addr_id` (`RelPath`, `SubjectKey`, `<slug>-<sha12>` canonicalizer rejecting `..`, NUL, leading `/`).
  4. `kani_cite_and_trailer_scanner` (`⟦cite …⟧` and `Tally-*` commit trailer parsers).
  5. `kani_o_append_telemetry_and_detached_sig_domain_tag` (`HookEventRow <= 4096` B with zero internal `\n`, plus NUL-delimited domain-tag preimage framing for detached Ed25519/`SSHSIG` verification).
- **`cargo fuzz` Targets:** `fuzz_schema_and_trust_toml`, `fuzz_judgment_markdown`, `fuzz_run_and_ledger_event_json`, `fuzz_jsonl_wire`, `fuzz_unified_diff_hunks`.
- **Crash-Exploring Fakes & OS Conformance:** `MemFs::explore_cuts` across `IndexPublishTx`, `SealTx`, `SandboxTx` (`O_NOFOLLOW` `$TALLY_OUTBOX` drain), and `.tally/blobs/` CAS writes, paired with `(MemFs, FakeGit)` vs `(RealFs, RealGix)` conformance tests.

---

## 7. Boundary 6 — Two-Phase Completeness & Behavioral E2E Gate (`tests/basis.rs` + `tests/e2e_basis.rs`)

1. **Phase 1 — Pure Typed-Morphism BFS & 14-Command Irredundancy (`crates/tally-basis-tests/tests/basis.rs`, `effects = []`):** Verifies all **33 domain-outcome workflows (`T01–T33`)** resolve in $k \le 3$ under **C1–C5**, forbids untyped carriers, domain nouns, and circular CLI-flag task definitions, and proves **14-command deletion irredundancy**.
2. **Phase 2 — 1-to-1 Real-Binary Behavioral Verification (`crates/tally/tests/e2e_basis.rs` + `scripts/check_basis_e2e.py`):** Enforces that every passing task `T01..T33` has a matching real-binary E2E test (`// basis: Txx`).
