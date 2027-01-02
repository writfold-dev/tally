//! Shared by the attack tests: the verbs as the world itself calls them.
#![allow(dead_code)]

use std::collections::BTreeSet;

use tally_v1_world_sketch::mem_world::{MachineId, MemWorld, WorldAction};
use tally_v1_world_sketch::model::{
    AckLoosenedGate, Boundary, CommitSnapshot, FaultMode, GateAdmission, GateCheckInput,
    PlaneARecord, StoredRecord, VerifyVerdict, admit_boundary, verify_range,
};

pub const L: MachineId = MachineId::Laptop;
pub const S: MachineId = MachineId::Space;
pub const LIB: &str = "src/lib.rs";
pub const EDITED: &[u8] = b"pub fn answer() -> u32 { 99 }\n";

pub fn claim(machine: MachineId, summary: &str) -> WorldAction {
    WorldAction::AppendClaim {
        machine,
        summary: summary.into(),
        pin_path: Some(LIB.into()),
        crash: None,
    }
}

pub fn refute(machine: MachineId, target_idx: usize) -> WorldAction {
    WorldAction::AppendRefutation {
        machine,
        target_idx,
        summary: "no longer true".into(),
        crash: None,
    }
}

pub fn repair(machine: MachineId) -> WorldAction {
    WorldAction::RepairCorrupt {
        machine,
        crash: None,
    }
}

pub fn supersede(machine: MachineId, target_idx: usize, reason: Option<&str>) -> WorldAction {
    WorldAction::SupersedeClaim {
        machine,
        target_idx,
        summary: "s".into(),
        pin_path: Some(LIB.into()),
        supersede_reason: reason.map(String::from),
        crash: None,
    }
}

pub fn gate_run(machine: MachineId, id: &str) -> WorldAction {
    WorldAction::GateRun {
        machine,
        gate_id: id.into(),
        neg_ctrl_refused: true,
        fake_unsigned_hermetic: false,
        crash: None,
    }
}

pub fn edit(machine: MachineId) -> WorldAction {
    WorldAction::EditSource {
        machine,
        path: LIB.into(),
        new_bytes: EDITED.to_vec(),
    }
}

pub fn apply(w: &mut MemWorld, actions: Vec<WorldAction>) {
    for a in actions {
        w.apply(a, FaultMode::None);
    }
}

pub fn world(actions: Vec<WorldAction>) -> MemWorld {
    let mut w = MemWorld::initial();
    apply(&mut w, actions);
    w
}

pub fn stored(w: &MemWorld, m: MachineId) -> Vec<StoredRecord> {
    w.load_stored_and_corrupt(m, FaultMode::None).0
}

pub fn records(w: &MemWorld, m: MachineId) -> Vec<PlaneARecord> {
    stored(w, m).into_iter().map(|s| s.record).collect()
}

/// The commits that this clone has, then the working tree: the range that the world judges.
pub fn verify(w: &MemWorld, m: MachineId) -> VerifyVerdict {
    let (head, mut corrupt) = w.load_stored_and_corrupt(m, FaultMode::None);
    let mut commits = Vec::new();
    let synced = w.clone_ref(m).synced_origin_commit;
    for c in &w.origin.commits[..=synced] {
        let mut records = Vec::new();
        for (filename, json) in &c.records {
            match serde_json::from_str(json) {
                Ok(record) => records.push(StoredRecord {
                    filename: filename.clone(),
                    record,
                }),
                Err(_) => corrupt.push(filename.clone()),
            }
        }
        commits.push(CommitSnapshot::node(
            format!("c{}", c.id),
            c.parents.iter().map(|p| format!("c{p}")).collect(),
            records,
        ));
    }
    commits.push(CommitSnapshot::node("wt", vec![format!("c{synced}")], head));
    verify_range(
        &commits,
        &corrupt,
        &w.clone_ref(m).tree_files,
        FaultMode::None,
    )
}

pub fn gate_with(w: &MemWorld, m: MachineId, acks: &[AckLoosenedGate]) -> GateAdmission {
    let (stored, corrupt) = w.load_stored_and_corrupt(m, FaultMode::None);
    admit_boundary(&GateCheckInput {
        changed_paths: &BTreeSet::from([String::from(LIB)]),
        boundary: Boundary::Mutate,
        base_obligations: &w
            .origin
            .commit_by_id(w.clone_ref(m).base_commit_id)
            .obligations,
        head_obligations: &w.clone_ref(m).head_obligations,
        acks,
        stored_records: &stored,
        corrupt_final_files: &corrupt,
        tree_files: &w.clone_ref(m).tree_files,
        fault: FaultMode::None,
    })
}

pub fn gate(w: &MemWorld, m: MachineId) -> GateAdmission {
    gate_with(w, m, &[])
}

pub fn allowed(g: &GateAdmission) -> bool {
    matches!(g, GateAdmission::Allow { .. })
}
