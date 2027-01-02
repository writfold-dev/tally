# Design Sketch: Executable Multi-Machine World for tally v1

> **Status (W1):** This crate is a **Step-4b design-stage executable world sketch** validating `docs/v1/decision-brief.md`, `docs/v1/world-charter.md`, `froe.toml`, and `models/relational/TallyV1.als` **before** Step-5 production crate implementation (`crates/tally-kernel`). Nothing here is claimed as shipped production code.

## What This Executable World Tests (`W1`–`W10`)

- **Multi-machine hostile `MemWorld` (`src/mem_world.rs`):** Models a long-lived `laptop` clone and a rotating ephemeral `space_machine` clone synchronized exclusively through Git `origin`, with zero machine-local durable state:
  - Content-addressed Plane-A records in `.tally/records/<sha256>.json` (pure FIPS 180-4 SHA-256 + prefix-free canonical encoding).
  - Concurrent appends on `laptop` and `space_machine` merging conflict-free via Git.
  - `SIGKILL` crashes mid-record-write leaving ignorable `.tmp-*` debris without corrupting existing records.
  - Complete destruction and fresh respawn of `space_machine` mid-task (`VanishAndRespawnSpace`), verifying zero loss of pushed knowledge.
  - Hostile tampering, record deletion (`base ⊆ head` violation), missing parents, cycles, and file edits/shifts/deletions (`SlicePin` 4-way staleness + Kleene fixpoint + single-closure $M$ `impact` & `gate check`).
  - Deterministic byte-bounded handover `packet` projection (`total_bytes <= budget_bytes`).
- **Exhaustive bounded BFS (`src/bfs.rs`, `W3`/`W7`):** Explores the bounded multi-machine transition graph including `SIGKILL` mid-write and ephemeral machine vanish/respawn, asserting `exhausted == true` (`assert_exhausted_clean()` — fails red if the state bound is hit before full exhaustion).
- **10,000-schedule `proptest` (`tests/world_suite.rs`, `W4`):** Runs 10,000 adversarial schedules and asserts strict joint coverage floors printed on stdout.
- **Standing negative controls (`FaultMode`, `W5`/`W6`/`W9`):** Seven single-switch planted faults (`SkipContentHashVerify`, `SkipBaseMonotonicity`, `TrustUnsignedHermeticBypass`, `IgnoreStalePinInGate`, `EvaluateOnlyHeadGates`, `StoreRecordOnlyInLocalCache`, `IgnorePacketByteBudget`) that **must fail red** against the exact same invariants.
- **Real Git + Linux FS sandbox replay & disk-observed `froe --facts` (`src/fs_replay.rs`, `W2`/`W8`):** Executes real `git init --bare`, `git clone`, atomic `.tmp` -> `fsync` -> `rename` writes, concurrent conflict-free merges, `rm -rf` of an ephemeral space machine, fresh clone handover, tamper refusal, and emits real disk-observed `froe --facts` JSONL verified directly by `froe check froe.toml --facts ...`.
