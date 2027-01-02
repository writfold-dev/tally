//! Exhaustive bounded BFS explorer over `MemWorld` (`W3`/`W7`).
//!
//! Includes `SIGKILL` mid-write, rotating ephemeral `space_machine` vanish+respawn,
//! concurrent laptop/space conflict-free merges, base-gate loosening in-tree,
//! concurrent `RunClose` + `RunCheckpoint` reconciliation, corrupt final files,
//! file edits, tampering, and record drops directly inside the BFS state graph.

use std::collections::{BTreeSet, VecDeque};

use crate::mem_world::{MachineId, MemWorld, StepEvents, WorldAction};
use crate::model::{FaultMode, RunOp};

#[derive(Debug, Clone, Copy)]
pub struct BfsConfig {
    pub max_depth: usize,
    pub max_states: usize,
}

#[derive(Debug, Clone)]
pub struct BfsReport {
    pub states_visited: usize,
    pub transitions_explored: usize,
    pub sigkill_transitions: usize,
    pub vanish_transitions: usize,
    pub conflict_free_merges: usize,
    pub loosened_gate_transitions: usize,
    pub run_needs_reconcile_states: usize,
    pub exhausted: bool,
    pub violation: Option<String>,
}

impl BfsReport {
    /// Fail RED if BFS hit `max_states` before exhausting `max_depth`, or found any violation.
    pub fn assert_exhausted_clean(&self) {
        assert!(
            self.exhausted,
            "BFS hit state bound ({}) without exhausting depth — increase max_states or tighten alphabet",
            self.states_visited
        );
        assert!(
            self.violation.is_none(),
            "BFS found invariant violation: {:?}",
            self.violation
        );
        assert!(
            self.sigkill_transitions > 0,
            "BFS must explore SIGKILL mid-write transitions"
        );
        assert!(
            self.vanish_transitions > 0,
            "BFS must explore ephemeral space_machine vanish+respawn transitions"
        );
        assert!(
            self.loosened_gate_transitions > 0,
            "BFS must explore in-tree base-gate loosening transitions"
        );
    }
}

/// Finite action alphabet for exhaustive bounded BFS.
fn bfs_alphabet(state: &MemWorld) -> Vec<WorldAction> {
    let mut actions = Vec::new();
    let cap_recs = 2usize;

    if state.laptop.records.len() < cap_recs {
        actions.push(WorldAction::AppendClaim {
            machine: MachineId::Laptop,
            summary: String::from("laptop-claim"),
            pin_path: Some(String::from("src/lib.rs")),
            sigkill_mid_write: false,
        });
        actions.push(WorldAction::AppendClaim {
            machine: MachineId::Laptop,
            summary: String::from("laptop-crash"),
            pin_path: None,
            sigkill_mid_write: true,
        });
        actions.push(WorldAction::AppendRunOp {
            machine: MachineId::Laptop,
            run_id: String::from("r1"),
            op: RunOp::Close,
        });
    }
    if state.space.records.len() < cap_recs {
        actions.push(WorldAction::AppendClaim {
            machine: MachineId::Space,
            summary: String::from("space-claim"),
            pin_path: Some(String::from("src/lib.rs")),
            sigkill_mid_write: false,
        });
        actions.push(WorldAction::AppendRunOp {
            machine: MachineId::Space,
            run_id: String::from("r1"),
            op: RunOp::Checkpoint,
        });
    }
    actions.push(WorldAction::Push(MachineId::Laptop));
    actions.push(WorldAction::Push(MachineId::Space));
    actions.push(WorldAction::Pull(MachineId::Laptop));
    actions.push(WorldAction::VanishAndRespawnSpace);
    actions.push(WorldAction::EditSource {
        machine: MachineId::Laptop,
        path: String::from("src/lib.rs"),
        new_bytes: b"pub fn answer() -> u32 { 99 }\n".to_vec(),
    });
    actions.push(WorldAction::LoosenHeadGate {
        machine: MachineId::Laptop,
        gate_id: String::from("unit"),
    });
    actions.push(WorldAction::GateRun {
        machine: MachineId::Laptop,
        gate_id: String::from("unit"),
        neg_ctrl_refused: true,
        fake_unsigned_hermetic: false,
    });
    actions.push(WorldAction::GateRun {
        machine: MachineId::Laptop,
        gate_id: String::from("unit"),
        neg_ctrl_refused: false,
        fake_unsigned_hermetic: true,
    });
    if !state.laptop.records.is_empty() {
        actions.push(WorldAction::TamperRecord {
            machine: MachineId::Laptop,
            record_idx: 0,
        });
        actions.push(WorldAction::CorruptFinalFile {
            machine: MachineId::Laptop,
            record_idx: 0,
        });
    }
    if !state.origin.records.is_empty() {
        actions.push(WorldAction::DropBaseRecord {
            machine: MachineId::Space,
            record_idx: 0,
        });
    }
    actions
}

fn state_fingerprint(w: &MemWorld) -> (MemWorld, u64) {
    let mut norm = w.clone();
    norm.next_seq = 0;
    norm.space.epoch = norm.space.epoch.min(2);
    (norm, 0)
}

/// Run exhaustive bounded BFS over the multi-machine world under `fault`.
pub fn run_bounded_bfs(cfg: BfsConfig, fault: FaultMode) -> BfsReport {
    let start = MemWorld::initial();
    let mut visited: BTreeSet<(MemWorld, u64)> = BTreeSet::new();
    let mut queue: VecDeque<(MemWorld, usize)> = VecDeque::new();

    visited.insert(state_fingerprint(&start));
    queue.push_back((start, 0));

    let mut report = BfsReport {
        states_visited: 0,
        transitions_explored: 0,
        sigkill_transitions: 0,
        vanish_transitions: 0,
        conflict_free_merges: 0,
        loosened_gate_transitions: 0,
        run_needs_reconcile_states: 0,
        exhausted: true,
        violation: None,
    };

    while let Some((state, depth)) = queue.pop_front() {
        report.states_visited += 1;
        let mut ev = StepEvents::default();
        if let Err(err) = state.check_invariants(fault, &mut ev) {
            report.violation = Some(err);
            return report;
        }
        if ev.run_needs_reconcile > 0 {
            report.run_needs_reconcile_states += 1;
        }
        if depth >= cfg.max_depth {
            continue;
        }
        for action in bfs_alphabet(&state) {
            let mut next = state.clone();
            let step_ev = next.apply(action, fault);
            report.transitions_explored += 1;
            if step_ev.sigkill_debris_created > 0 {
                report.sigkill_transitions += 1;
            }
            if step_ev.ephemeral_vanish_respawn > 0 {
                report.vanish_transitions += 1;
            }
            if step_ev.conflict_free_merge > 0 {
                report.conflict_free_merges += 1;
            }
            if step_ev.loosened_gate_injected > 0 {
                report.loosened_gate_transitions += 1;
            }

            let fp = state_fingerprint(&next);
            if visited.insert(fp) {
                if visited.len() > cfg.max_states {
                    report.exhausted = false;
                    return report;
                }
                queue.push_back((next, depth + 1));
            }
        }
    }

    report
}
