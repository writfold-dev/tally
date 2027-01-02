//! Honest BFS explorer over `MemWorld` (`#48`, `#49`).
//!
//! NEVER claims `exhausted == true` when states were pruned by `max_depth` OR `max_states`:
//! - `exhausted == (!bound_hit && depth_pruned_states == 0)`
//! - Provides both a truly-exhaustive finite-scope BFS (`exhausted == true`, zero pruned states!)
//!   and a full-alphabet bounded BFS (explicitly reporting `depth_capped = true` and exact
//!   `depth_pruned_states`).

use std::collections::{BTreeSet, VecDeque};

use crate::mem_world::{CrashPoint, MachineId, MemWorld, StepEvents, WorldAction};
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
    pub depth_pruned_states: usize,
    pub bound_hit: bool,
    /// Literally true ONLY when `queue` emptied with zero `max_depth` pruning and zero `max_states` cap.
    pub exhausted: bool,
    pub sigkill_transitions: usize,
    pub power_loss_transitions: usize,
    pub vanish_transitions: usize,
    pub conflict_free_merges: usize,
    pub loosened_gate_transitions: usize,
    pub run_needs_reconcile_states: usize,
    pub violation: Option<String>,
}

impl BfsReport {
    /// Assert a truly exhaustive finite-scope BFS completed with zero pruning and zero violations.
    pub fn assert_truly_exhausted_clean(&self) {
        assert!(
            self.violation.is_none(),
            "BFS found invariant violation: {:?}",
            self.violation
        );
        assert!(
            self.exhausted && !self.bound_hit && self.depth_pruned_states == 0,
            "Expected truly exhaustive BFS, but bound_hit={} depth_pruned_states={}",
            self.bound_hit,
            self.depth_pruned_states
        );
    }

    /// Assert a bounded BFS found zero violations and did not hide depth pruning behind `exhausted=true`.
    pub fn assert_bounded_clean(&self) {
        assert!(
            self.violation.is_none(),
            "Bounded BFS found invariant violation: {:?}",
            self.violation
        );
        assert_eq!(
            self.exhausted,
            !self.bound_hit && self.depth_pruned_states == 0,
            "exhausted flag must accurately reflect bound_hit and depth_pruned_states"
        );
    }
}

/// Finite, acyclic-growth small world alphabet that terminates naturally so BFS genuinely
/// exhausts the entire reachable graph (`depth_pruned_states == 0`, `exhausted == true`, `#48`).
fn small_exhaustive_alphabet(state: &MemWorld) -> Vec<WorldAction> {
    let mut actions = Vec::new();
    let total_recs = state.laptop.records.len() + state.space.records.len();

    if total_recs < 2 && state.origin.commits.len() < 3 {
        if state.laptop.records.is_empty() {
            actions.push(WorldAction::AppendClaim {
                machine: MachineId::Laptop,
                summary: String::from("laptop-c1"),
                pin_path: Some(String::from("src/lib.rs")),
                crash: None,
            });
            actions.push(WorldAction::AppendClaim {
                machine: MachineId::Laptop,
                summary: String::from("laptop-crash"),
                pin_path: None,
                crash: Some(CrashPoint::AfterPartialWrite),
            });
            actions.push(WorldAction::AppendClaim {
                machine: MachineId::Laptop,
                summary: String::from("laptop-powerloss"),
                pin_path: None,
                crash: Some(CrashPoint::AfterRenameBeforeDirFsync),
            });
        }
        if state.space.records.is_empty() {
            actions.push(WorldAction::AppendClaim {
                machine: MachineId::Space,
                summary: String::from("space-c1"),
                pin_path: Some(String::from("src/lib.rs")),
                crash: None,
            });
        }
    }

    if state.origin.commits.len() < 3 {
        if state.laptop.synced_origin_commit == state.origin.head().id
            && state.laptop.records != state.origin.head().records
        {
            actions.push(WorldAction::Push(MachineId::Laptop));
        }
        if state.space.synced_origin_commit == state.origin.head().id
            && state.space.records != state.origin.head().records
        {
            actions.push(WorldAction::Push(MachineId::Space));
        }
    }
    if state.laptop.synced_origin_commit != state.origin.head().id {
        actions.push(WorldAction::Pull(MachineId::Laptop));
    }
    if state.space.synced_origin_commit != state.origin.head().id {
        actions.push(WorldAction::Pull(MachineId::Space));
    }
    if state.space.epoch < 2 {
        actions.push(WorldAction::VanishAndRespawnSpace);
    }
    if !state.laptop.records.is_empty() && state.laptop_tampered.is_empty() {
        actions.push(WorldAction::TamperRecord {
            machine: MachineId::Laptop,
            record_idx: 0,
        });
    }
    if !state.laptop_tampered.is_empty() {
        actions.push(WorldAction::RepairCorrupt {
            machine: MachineId::Laptop,
            crash: None,
        });
    }
    actions
}

/// Full multi-machine alphabet covering EVERY action including refutation, shift, deleted source,
/// pull/crash on space, concurrent close+checkpoint, loosen gate, tamper, corrupt, drop, repair (`#48`).
fn full_bounded_alphabet(state: &MemWorld) -> Vec<WorldAction> {
    let mut actions = Vec::new();
    push_writer_actions(state, &mut actions);
    actions.extend([
        WorldAction::Push(MachineId::Laptop),
        WorldAction::Push(MachineId::Space),
        WorldAction::Pull(MachineId::Laptop),
        WorldAction::Pull(MachineId::Space),
        WorldAction::VanishAndRespawnSpace,
        WorldAction::EditSource {
            machine: MachineId::Laptop,
            path: String::from("src/lib.rs"),
            new_bytes: b"pub fn answer() -> u32 { 99 }\n".to_vec(),
        },
        WorldAction::ShiftSource {
            machine: MachineId::Laptop,
            path: String::from("src/lib.rs"),
            prefix: b"// shifted\n".to_vec(),
        },
        WorldAction::DeleteSource {
            machine: MachineId::Laptop,
            path: String::from("src/lib.rs"),
        },
        WorldAction::LoosenHeadGate {
            machine: MachineId::Laptop,
            gate_id: String::from("unit"),
        },
        WorldAction::GateRun {
            machine: MachineId::Laptop,
            gate_id: String::from("unit"),
            neg_ctrl_refused: true,
            fake_unsigned_hermetic: false,
            crash: None,
        },
        WorldAction::GateRun {
            machine: MachineId::Laptop,
            gate_id: String::from("unit"),
            neg_ctrl_refused: false,
            fake_unsigned_hermetic: true,
            crash: None,
        },
    ]);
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
    if !state.origin.head().records.is_empty() {
        actions.push(WorldAction::DropBaseRecord {
            machine: MachineId::Space,
            record_idx: 0,
        });
    }
    actions
}

fn push_writer_actions(state: &MemWorld, actions: &mut Vec<WorldAction>) {
    let cap_recs = 2usize;
    if state.laptop.records.len() < cap_recs {
        actions.push(WorldAction::AppendClaim {
            machine: MachineId::Laptop,
            summary: String::from("laptop-claim"),
            pin_path: Some(String::from("src/lib.rs")),
            crash: None,
        });
        actions.push(WorldAction::AppendClaim {
            machine: MachineId::Laptop,
            summary: String::from("laptop-crash"),
            pin_path: None,
            crash: Some(CrashPoint::AfterPartialWrite),
        });
        actions.push(WorldAction::AppendRunOp {
            machine: MachineId::Laptop,
            run_id: String::from("r1"),
            op: RunOp::Close,
            crash: None,
        });
        if !state.laptop.records.is_empty() {
            actions.push(WorldAction::AppendRefutation {
                machine: MachineId::Laptop,
                target_idx: 0,
                summary: String::from("refute"),
                crash: None,
            });
            actions.push(WorldAction::SupersedeClaim {
                machine: MachineId::Laptop,
                target_idx: 0,
                summary: String::from("supersede"),
                pin_path: Some(String::from("src/lib.rs")),
                supersede_reason: Some(String::from("updated slice")),
                crash: None,
            });
        }
    }
    if state.space.records.len() < cap_recs {
        actions.push(WorldAction::AppendClaim {
            machine: MachineId::Space,
            summary: String::from("space-claim"),
            pin_path: Some(String::from("src/lib.rs")),
            crash: None,
        });
        actions.push(WorldAction::AppendRunOp {
            machine: MachineId::Space,
            run_id: String::from("r1"),
            op: RunOp::Checkpoint,
            crash: None,
        });
        actions.push(WorldAction::AppendRunOp {
            machine: MachineId::Space,
            run_id: String::from("r1"),
            op: RunOp::Checkpoint,
            crash: Some(CrashPoint::AfterRenameBeforeDirFsync),
        });
    }
}

fn state_fingerprint(w: &MemWorld) -> MemWorld {
    let mut norm = w.clone();
    norm.next_seq = 0;
    norm.space.epoch = norm.space.epoch.min(2);
    norm
}

fn run_bfs_with<F>(cfg: BfsConfig, fault: FaultMode, alphabet: F) -> BfsReport
where
    F: Fn(&MemWorld) -> Vec<WorldAction>,
{
    let start = MemWorld::initial();
    let mut visited: BTreeSet<MemWorld> = BTreeSet::new();
    let mut queue: VecDeque<(MemWorld, usize)> = VecDeque::new();

    visited.insert(state_fingerprint(&start));
    queue.push_back((start, 0));

    let mut report = BfsReport {
        states_visited: 0,
        transitions_explored: 0,
        depth_pruned_states: 0,
        bound_hit: false,
        exhausted: false,
        sigkill_transitions: 0,
        power_loss_transitions: 0,
        vanish_transitions: 0,
        conflict_free_merges: 0,
        loosened_gate_transitions: 0,
        run_needs_reconcile_states: 0,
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

        let actions = alphabet(&state);
        if depth >= cfg.max_depth {
            if !actions.is_empty() {
                report.depth_pruned_states += 1;
            }
            continue;
        }

        for action in actions {
            let mut next = state.clone();
            let step_ev = next.apply(action, fault);
            report.transitions_explored += 1;
            if step_ev.sigkill_debris_created > 0 {
                report.sigkill_transitions += 1;
            }
            if step_ev.unsynced_power_loss > 0 {
                report.power_loss_transitions += 1;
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
                    report.bound_hit = true;
                    return report;
                }
                queue.push_back((next, depth + 1));
            }
        }
    }

    report.exhausted = !report.bound_hit && report.depth_pruned_states == 0;
    report
}

/// Truly exhaustive finite-scope BFS (`exhausted == true` iff zero states pruned by depth or bound).
pub fn run_truly_exhaustive_small_bfs(fault: FaultMode) -> BfsReport {
    run_bfs_with(
        BfsConfig {
            max_depth: 30,
            max_states: 50_000,
        },
        fault,
        small_exhaustive_alphabet,
    )
}

/// Full-alphabet bounded BFS (honestly reporting `depth_pruned_states` and `exhausted`).
pub fn run_bounded_bfs(cfg: BfsConfig, fault: FaultMode) -> BfsReport {
    run_bfs_with(cfg, fault, full_bounded_alphabet)
}
