# Decision brief: tally v1

Status: **draft, awaiting owner sign-off** (2 January 2027).

## 1. The problem

In daily solo engineering, coding agents are not primarily adversarial — **they forget**. Working context disappears across context compactions, fresh sessions, and switches between a laptop and rotating ephemeral cloud machines replaced between tasks.

Without durable repository-resident memory tied to code:
- Notes stay valid-looking after referenced code changes or disappears.
- Cold sessions retry already-refuted dead ends.
- Any work kept in machine-local caches, drafts, or hook logs vanishes when an ephemeral machine is destroyed.
- Before modifying, committing, or merging code, neither human nor agent can see which prior claims are affected or whether required repository checks actually passed on current files rather than stale assertions.

## 2. Tasks served

1. **Cross-machine handover:** Resume work on a laptop or brand-new ephemeral machine with a deterministic, byte-bounded summary of active work, open claims, refuted dead ends, and stale references.
2. **Code-pinned memory:** Store claims, evidence, refutations, and checkpoints inside Git, pinned to exact file slices so code edits surface staleness and propagate to dependent conclusions.
3. **Honest boundary awareness:** Determine which recorded claims and repository checks apply to changed paths, and refuse tampered, deleted, cyclic, or stale ledger ranges by computing every check directly from actual files and records.
4. **Conflict-free sync:** Append records concurrently from a laptop and rotating ephemeral machines and merge cleanly via ordinary Git push and pull with zero daily signing prompts and zero machine-local durable state.

## 3. Boundary & permanent v1 exclusions

One authority boundary and one durable store inside Git keep crash recovery simple and cross-machine continuity lossless. Split out of v1:
- **Cryptographic policy/key-rotation ceremonies:** repository check definitions travel as plain Git-reviewed files; operator signing belongs in a separate tool if multi-party threats arise.
- **OS process containment:** sandboxing belongs to a dedicated containment tool.
- **Machine-local hook, telemetry, trace, and draft stores:** local-only files break ephemeral machines and split crash boundaries.

Permanent non-goals: interactive chat TUIs, LLM API calls, network I/O, background daemons, custom query languages.

## 4. What would cancel this

If plain Markdown notes and standard CI match this workflow's handover speed and stale-premise detection over 20 real sessions across laptop and ephemeral machines with less friction, cancel the build.

Signed: not signed.
