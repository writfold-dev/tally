//! Hostile multi-machine `MemWorld` modeling `laptop` + rotating ephemeral `space_machine`
//! synchronized exclusively via a faithful 3-way Git double (`#47`, `#49`).
//!
//! Pure deterministic Rust (`BTreeMap`/`BTreeSet` only, `#![forbid(unsafe_code)]`).

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    AckLoosenedGate, Boundary, CommitSnapshot, FaultMode, GateAdmission, GateCheckInput,
    GateReceiptData, Obligation, PinStatus, PlaneARecord, RecordKind, RunEventData, RunOp,
    RunStatus, SlicePin, Standing, StoredRecord, admit_boundary, compute_impact,
    compute_mounted_digest, eval_dag, eval_run_status, evaluate_pin, is_record_authentic,
    obligation_digest, project_packet, verify_range,
};
use crate::oracle;

/// Which clone executes an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MachineId {
    Laptop,
    Space,
}

/// All five POSIX crash cut points along `create -> write -> fsync(file) -> rename -> fsync(dir)` (`#49`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CrashPoint {
    AfterCreate,
    AfterPartialWrite,
    AfterFullWriteBeforeFsync,
    AfterFsyncBeforeRename,
    /// Power loss after `rename` before `fsync(dir)` completes: unreturned write is lost whole!
    AfterRenameBeforeDirFsync,
}

/// Outcome of a Git push or pull operation (`#47`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitOpOutcome {
    Ok,
    FastForward,
    MergedClean,
    RejectedNonFastForward,
    MergeConflict,
}

/// One committed snapshot on `origin` (enables full Git merge DAG `base..head` verification `#41`, `#54`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OriginCommit {
    pub id: usize,
    pub parents: Vec<usize>,
    pub records: BTreeMap<String, String>,
    pub tree_files: BTreeMap<String, Vec<u8>>,
    pub obligations: Vec<Obligation>,
}

/// Shared Git remote (`origin`) — the sole durable transport between machines.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OriginRepo {
    pub commits: Vec<OriginCommit>,
}

impl OriginRepo {
    pub fn head(&self) -> &OriginCommit {
        &self.commits[self.commits.len() - 1]
    }

    pub fn commit_by_id(&self, id: usize) -> &OriginCommit {
        &self.commits[id]
    }
}

/// Local clone state on one machine (`laptop` or rotating ephemeral `space_machine`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CloneState {
    pub initialized: bool,
    pub epoch: u32,
    /// Commit ID on `origin` that this clone last synced with (common ancestor `O` for 3-way merge).
    pub synced_origin_commit: usize,
    /// Merge-base commit ID on `origin` anchoring `.tally/gates/*.toml` comparison (`#58`).
    pub base_commit_id: usize,
    /// All files in `.tally/records/` — INCLUDING `.tmp-*` debris and `.quarantine-*` loss files (`#49`, `#55`)!
    pub records: BTreeMap<String, String>,
    /// Local working tree source files.
    pub tree_files: BTreeMap<String, Vec<u8>>,
    /// Local working tree `.tally/gates/*.toml` obligations (travels with Git push/pull `#43`/`#47`).
    pub head_obligations: Vec<Obligation>,
    /// Record IDs for which a local write returned Ok to the caller (pure return-value observation,
    /// zero fault-switch branching `W5`/`#52`).
    pub acknowledged_writes: BTreeSet<String>,
    /// Only used by `FaultMode::StoreRecordOnlyInLocalCache` mutant (never pushed to origin!).
    pub mutant_local_only_records: BTreeMap<String, String>,
}

impl CloneState {
    pub fn from_origin(origin: &OriginRepo, epoch: u32) -> Self {
        let h = origin.head();
        Self {
            initialized: !h.records.is_empty(),
            epoch,
            synced_origin_commit: h.id,
            base_commit_id: h.id,
            records: h.records.clone(),
            tree_files: h.tree_files.clone(),
            head_obligations: h.obligations.clone(),
            acknowledged_writes: BTreeSet::new(),
            mutant_local_only_records: BTreeMap::new(),
        }
    }
}

/// Complete multi-machine world state (comparable for exhaustive BFS).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct MemWorld {
    pub origin: OriginRepo,
    pub laptop: CloneState,
    pub space: CloneState,
    /// Ground-truth set of record IDs cleanly written and pushed to `origin`.
    pub pushed_clean_ids: BTreeSet<String>,
    /// Ground-truth tampered/corrupt filenames per machine (cleared on repair/pull/vanish).
    pub laptop_tampered: BTreeSet<String>,
    pub space_tampered: BTreeSet<String>,
    /// Ground-truth dropped base record IDs per machine.
    pub laptop_dropped_base: BTreeSet<String>,
    pub space_dropped_base: BTreeSet<String>,
    /// Ground-truth record IDs explicitly deleted by hostile `DropBaseRecord` (for O1 vs O3 separation).
    pub hostile_dropped_ids: BTreeSet<String>,
    /// Ground-truth filenames explicitly corrupted by hostile `CorruptFinalFile` (for AS2 crash check).
    pub hostile_corrupt_files: BTreeSet<String>,
    pub next_seq: u64,
}

/// Transitions in the hostile multi-machine world.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorldAction {
    Init(MachineId),
    AppendClaim {
        machine: MachineId,
        summary: String,
        pin_path: Option<String>,
        crash: Option<CrashPoint>,
    },
    SupersedeClaim {
        machine: MachineId,
        target_idx: usize,
        summary: String,
        pin_path: Option<String>,
        supersede_reason: Option<String>,
        crash: Option<CrashPoint>,
    },
    AppendRunOp {
        machine: MachineId,
        run_id: String,
        op: RunOp,
        crash: Option<CrashPoint>,
    },
    AppendRefutation {
        machine: MachineId,
        target_idx: usize,
        summary: String,
        crash: Option<CrashPoint>,
    },
    GateRun {
        machine: MachineId,
        gate_id: String,
        neg_ctrl_refused: bool,
        fake_unsigned_hermetic: bool,
        crash: Option<CrashPoint>,
    },
    LoosenHeadGate {
        machine: MachineId,
        gate_id: String,
    },
    RepairCorrupt {
        machine: MachineId,
        crash: Option<CrashPoint>,
    },
    Push(MachineId),
    Pull(MachineId),
    VanishAndRespawnSpace,
    EditSource {
        machine: MachineId,
        path: String,
        new_bytes: Vec<u8>,
    },
    ShiftSource {
        machine: MachineId,
        path: String,
        prefix: Vec<u8>,
    },
    DeleteSource {
        machine: MachineId,
        path: String,
    },
    TamperRecord {
        machine: MachineId,
        record_idx: usize,
    },
    CorruptFinalFile {
        machine: MachineId,
        record_idx: usize,
    },
    DropBaseRecord {
        machine: MachineId,
        record_idx: usize,
    },
}

/// Telemetry counters observed during execution.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StepEvents {
    pub conflict_free_merge: u32,
    pub sigkill_debris_created: u32,
    pub unsynced_power_loss: u32,
    pub ephemeral_vanish_respawn: u32,
    pub tamper_or_drop_injected: u32,
    pub loosened_gate_injected: u32,
    pub run_needs_reconcile: u32,
    pub git_push_rejected: u32,
    pub git_merge_conflict: u32,
    pub saw_pin_ok: u32,
    pub saw_pin_moved: u32,
    pub saw_pin_stale: u32,
    pub saw_pin_gone: u32,
    pub gate_allowed: u32,
    pub gate_refused: u32,
    pub packet_checked: u32,
    pub repair_restored: u32,
    pub repair_quarantined: u32,
    pub supersede_applied: u32,
}

impl StepEvents {
    pub fn merge_from(&mut self, other: &Self) {
        self.conflict_free_merge = self
            .conflict_free_merge
            .saturating_add(other.conflict_free_merge);
        self.sigkill_debris_created = self
            .sigkill_debris_created
            .saturating_add(other.sigkill_debris_created);
        self.unsynced_power_loss = self
            .unsynced_power_loss
            .saturating_add(other.unsynced_power_loss);
        self.ephemeral_vanish_respawn = self
            .ephemeral_vanish_respawn
            .saturating_add(other.ephemeral_vanish_respawn);
        self.tamper_or_drop_injected = self
            .tamper_or_drop_injected
            .saturating_add(other.tamper_or_drop_injected);
        self.loosened_gate_injected = self
            .loosened_gate_injected
            .saturating_add(other.loosened_gate_injected);
        self.run_needs_reconcile = self
            .run_needs_reconcile
            .saturating_add(other.run_needs_reconcile);
        self.git_push_rejected = self
            .git_push_rejected
            .saturating_add(other.git_push_rejected);
        self.git_merge_conflict = self
            .git_merge_conflict
            .saturating_add(other.git_merge_conflict);
        self.saw_pin_ok = self.saw_pin_ok.saturating_add(other.saw_pin_ok);
        self.saw_pin_moved = self.saw_pin_moved.saturating_add(other.saw_pin_moved);
        self.saw_pin_stale = self.saw_pin_stale.saturating_add(other.saw_pin_stale);
        self.saw_pin_gone = self.saw_pin_gone.saturating_add(other.saw_pin_gone);
        self.gate_allowed = self.gate_allowed.saturating_add(other.gate_allowed);
        self.gate_refused = self.gate_refused.saturating_add(other.gate_refused);
        self.packet_checked = self.packet_checked.saturating_add(other.packet_checked);
        self.repair_restored = self.repair_restored.saturating_add(other.repair_restored);
        self.repair_quarantined = self
            .repair_quarantined
            .saturating_add(other.repair_quarantined);
        self.supersede_applied = self
            .supersede_applied
            .saturating_add(other.supersede_applied);
    }
}

pub fn default_unit_obligation() -> Obligation {
    Obligation {
        id: String::from("unit"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/lib.rs")],
        command: vec![String::from("cargo"), String::from("test")],
        requires_negative_control: true,
    }
}

impl MemWorld {
    /// Create a fresh repository with one tracked file (`src/lib.rs`) and one base obligation (`unit`).
    pub fn initial() -> Self {
        let mut tree_files = BTreeMap::new();
        tree_files.insert(
            String::from("src/lib.rs"),
            b"pub fn answer() -> u32 { 42 }\n".to_vec(),
        );
        let init_commit = OriginCommit {
            id: 0,
            parents: Vec::new(),
            records: BTreeMap::new(),
            tree_files,
            obligations: vec![default_unit_obligation()],
        };
        let origin = OriginRepo {
            commits: vec![init_commit],
        };
        let laptop = CloneState::from_origin(&origin, 0);
        let space = CloneState::from_origin(&origin, 1);
        Self {
            origin,
            laptop,
            space,
            pushed_clean_ids: BTreeSet::new(),
            laptop_tampered: BTreeSet::new(),
            space_tampered: BTreeSet::new(),
            laptop_dropped_base: BTreeSet::new(),
            space_dropped_base: BTreeSet::new(),
            hostile_dropped_ids: BTreeSet::new(),
            hostile_corrupt_files: BTreeSet::new(),
            next_seq: 1,
        }
    }

    pub fn clone_ref(&self, m: MachineId) -> &CloneState {
        match m {
            MachineId::Laptop => &self.laptop,
            MachineId::Space => &self.space,
        }
    }

    fn clone_mut(&mut self, m: MachineId) -> &mut CloneState {
        match m {
            MachineId::Laptop => &mut self.laptop,
            MachineId::Space => &mut self.space,
        }
    }

    fn tampered_mut(&mut self, m: MachineId) -> &mut BTreeSet<String> {
        match m {
            MachineId::Laptop => &mut self.laptop_tampered,
            MachineId::Space => &mut self.space_tampered,
        }
    }

    fn dropped_mut(&mut self, m: MachineId) -> &mut BTreeSet<String> {
        match m {
            MachineId::Laptop => &mut self.laptop_dropped_base,
            MachineId::Space => &mut self.space_dropped_base,
        }
    }

    /// Parse all `.tally/records/` files on `m`, filtering `.tmp-*` unless `SkipTmpFilterInReader`
    /// mutant is active (`#49`), and collecting any corrupt final filenames.
    pub fn load_stored_and_corrupt(
        &self,
        m: MachineId,
        fault: FaultMode,
    ) -> (Vec<StoredRecord>, Vec<String>) {
        let st = self.clone_ref(m);
        let mut stored = Vec::new();
        let mut corrupt = Vec::new();
        for (fname, json) in &st.records {
            if fault != FaultMode::SkipTmpFilterInReader && fname.starts_with(".tmp-") {
                continue;
            }
            if fname.starts_with(".quarantine-") {
                corrupt.push(fname.clone());
                continue;
            }
            match serde_json::from_str::<PlaneARecord>(json) {
                Ok(record) => stored.push(StoredRecord {
                    filename: fname.clone(),
                    record,
                }),
                Err(_) => corrupt.push(fname.clone()),
            }
        }
        if fault == FaultMode::StoreRecordOnlyInLocalCache {
            for (fname, json) in &st.mutant_local_only_records {
                if let Ok(record) = serde_json::from_str::<PlaneARecord>(json) {
                    stored.push(StoredRecord {
                        filename: fname.clone(),
                        record,
                    });
                }
            }
        }
        (stored, corrupt)
    }

    pub fn load_origin_stored(&self) -> Vec<StoredRecord> {
        parse_record_map(&self.origin.head().records)
    }

    /// Write a record with optional crash at any of the 5 POSIX cut points (`#49`).
    fn write_record_with_crash(
        &mut self,
        machine: MachineId,
        rec: &PlaneARecord,
        crash: Option<CrashPoint>,
        fault: FaultMode,
        ev: &mut StepEvents,
    ) {
        let st = self.clone_mut(machine);
        st.initialized = true;
        let tmp_name = format!(".tmp-{}-{}.json", rec.id, rec.created_seq);
        let final_name = format!("{}.json", rec.id);
        let Ok(json) = serde_json::to_string(rec) else {
            return;
        };

        match crash {
            Some(CrashPoint::AfterCreate) => {
                st.records.insert(tmp_name, String::new());
                ev.sigkill_debris_created = 1;
            }
            Some(CrashPoint::AfterPartialWrite) => {
                let mut cut = json.len() / 2;
                while cut > 0 && !json.is_char_boundary(cut) {
                    cut -= 1;
                }
                st.records.insert(tmp_name, String::from(&json[..cut]));
                ev.sigkill_debris_created = 1;
            }
            Some(CrashPoint::AfterFullWriteBeforeFsync | CrashPoint::AfterFsyncBeforeRename) => {
                st.records.insert(tmp_name, json);
                ev.sigkill_debris_created = 1;
            }
            Some(CrashPoint::AfterRenameBeforeDirFsync) => {
                // Power loss before fsync(dir): unreturned rename is lost whole (allowed by AS2)!
                ev.unsynced_power_loss = 1;
            }
            None => {
                if fault == FaultMode::StoreRecordOnlyInLocalCache {
                    st.mutant_local_only_records.insert(final_name, json);
                } else {
                    st.records.insert(final_name, json);
                }
                st.acknowledged_writes.insert(rec.id.clone());
            }
        }
    }

    /// Apply one action, returning both telemetry events and Git outcome (for `#47` differential).
    pub fn apply_with_git_outcome(
        &mut self,
        action: WorldAction,
        fault: FaultMode,
    ) -> (StepEvents, GitOpOutcome) {
        let mut ev = StepEvents::default();
        let mut git_out = GitOpOutcome::Ok;
        match action {
            WorldAction::Init(m) => {
                self.clone_mut(m).initialized = true;
            }
            WorldAction::AppendClaim {
                machine,
                summary,
                pin_path,
                crash,
            } => self.apply_append_claim(machine, summary, pin_path, crash, fault, &mut ev),
            WorldAction::SupersedeClaim {
                machine,
                target_idx,
                summary,
                pin_path,
                supersede_reason,
                crash,
            } => self.apply_supersede(
                machine,
                target_idx,
                summary,
                pin_path,
                supersede_reason,
                crash,
                fault,
                &mut ev,
            ),
            WorldAction::AppendRunOp {
                machine,
                run_id,
                op,
                crash,
            } => self.apply_append_run_op(machine, run_id, op, crash, fault, &mut ev),
            WorldAction::AppendRefutation {
                machine,
                target_idx,
                summary,
                crash,
            } => self.apply_append_refutation(machine, target_idx, summary, crash, fault, &mut ev),
            WorldAction::GateRun {
                machine,
                gate_id,
                neg_ctrl_refused,
                fake_unsigned_hermetic,
                crash,
            } => self.apply_gate_run(
                machine,
                gate_id,
                neg_ctrl_refused,
                fake_unsigned_hermetic,
                crash,
                fault,
                &mut ev,
            ),
            WorldAction::LoosenHeadGate { machine, gate_id } => {
                self.apply_loosen_gate(machine, &gate_id, &mut ev);
            }
            WorldAction::RepairCorrupt { machine, crash } => {
                self.apply_repair(machine, crash, &mut ev);
            }
            WorldAction::Push(machine) => git_out = self.apply_push_git(machine, &mut ev),
            WorldAction::Pull(machine) => git_out = self.apply_pull_git(machine, &mut ev),
            WorldAction::VanishAndRespawnSpace => self.apply_vanish_space(&mut ev),
            WorldAction::EditSource {
                machine,
                path,
                new_bytes,
            } => {
                self.clone_mut(machine).tree_files.insert(path, new_bytes);
            }
            WorldAction::ShiftSource {
                machine,
                path,
                prefix,
            } => self.apply_shift_source(machine, &path, prefix),
            WorldAction::DeleteSource { machine, path } => {
                self.clone_mut(machine).tree_files.remove(&path);
            }
            WorldAction::TamperRecord {
                machine,
                record_idx,
            } => self.apply_tamper(machine, record_idx, &mut ev),
            WorldAction::CorruptFinalFile {
                machine,
                record_idx,
            } => self.apply_corrupt_final_file(machine, record_idx, &mut ev),
            WorldAction::DropBaseRecord {
                machine,
                record_idx,
            } => self.apply_drop_base(machine, record_idx, &mut ev),
        }
        (ev, git_out)
    }

    fn apply_loosen_gate(&mut self, machine: MachineId, gate_id: &str, ev: &mut StepEvents) {
        let st = self.clone_mut(machine);
        let before = st.head_obligations.len();
        st.head_obligations.retain(|o| o.id != gate_id);
        if st.head_obligations.len() < before {
            ev.loosened_gate_injected = 1;
        }
    }

    fn apply_vanish_space(&mut self, ev: &mut StepEvents) {
        let next_epoch = self.space.epoch.saturating_add(1);
        self.space = CloneState::from_origin(&self.origin, next_epoch);
        self.space_tampered.clear();
        self.space_dropped_base.clear();
        ev.ephemeral_vanish_respawn = 1;
    }

    fn apply_shift_source(&mut self, machine: MachineId, path: &str, prefix: Vec<u8>) {
        if let Some(existing) = self.clone_mut(machine).tree_files.get_mut(path) {
            let mut shifted = prefix;
            shifted.extend_from_slice(existing);
            *existing = shifted;
        }
    }

    pub fn apply(&mut self, action: WorldAction, fault: FaultMode) -> StepEvents {
        self.apply_with_git_outcome(action, fault).0
    }

    fn apply_append_claim(
        &mut self,
        machine: MachineId,
        summary: String,
        pin_path: Option<String>,
        crash: Option<CrashPoint>,
        fault: FaultMode,
        ev: &mut StepEvents,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let mut pins = Vec::new();
        if let Some(path) = pin_path
            && let Some(bytes) = self.clone_ref(machine).tree_files.get(&path)
            && bytes.len() >= 28
            && let Ok(pin) = SlicePin::from_live(&path, bytes, 0, 28)
        {
            pins.push(pin);
        }
        let rec = PlaneARecord::build(RecordKind::Claim, summary, "", vec![], pins, seq);
        self.write_record_with_crash(machine, &rec, crash, fault, ev);
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_supersede(
        &mut self,
        machine: MachineId,
        target_idx: usize,
        summary: String,
        pin_path: Option<String>,
        supersede_reason: Option<String>,
        crash: Option<CrashPoint>,
        fault: FaultMode,
        ev: &mut StepEvents,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let (existing, _) = self.load_stored_and_corrupt(machine, fault);
        if existing.is_empty() {
            return;
        }
        let target_id = existing[target_idx % existing.len()].record.id.clone();
        let mut pins = Vec::new();
        if let Some(path) = pin_path
            && let Some(bytes) = self.clone_ref(machine).tree_files.get(&path)
            && !bytes.is_empty()
            && let Ok(len_u32) = u32::try_from(bytes.len())
            && let Ok(pin) = SlicePin::from_live(&path, bytes, 0, len_u32)
        {
            pins.push(pin);
        }
        let mut rec = PlaneARecord::build(RecordKind::Claim, summary, "", vec![], pins, seq)
            .with_supersedes(vec![target_id]);
        if let Some(reason) = supersede_reason {
            rec = rec.with_supersede_reason(reason);
        }
        if crash.is_none() {
            ev.supersede_applied = 1;
        }
        self.write_record_with_crash(machine, &rec, crash, fault, ev);
    }

    fn apply_append_run_op(
        &mut self,
        machine: MachineId,
        run_id: String,
        op: RunOp,
        crash: Option<CrashPoint>,
        fault: FaultMode,
        ev: &mut StepEvents,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let (existing, _) = self.load_stored_and_corrupt(machine, fault);
        let parents: Vec<String> = existing
            .iter()
            .filter(|sr| {
                sr.record
                    .run_event
                    .as_ref()
                    .is_some_and(|re| re.run_id == run_id)
            })
            .map(|sr| sr.record.id.clone())
            .collect();
        let rec = PlaneARecord::build(
            RecordKind::Run,
            format!("run:{op:?}:{run_id}"),
            "",
            parents,
            vec![],
            seq,
        )
        .with_run_event(RunEventData { run_id, op });
        self.write_record_with_crash(machine, &rec, crash, fault, ev);
    }

    fn apply_append_refutation(
        &mut self,
        machine: MachineId,
        target_idx: usize,
        summary: String,
        crash: Option<CrashPoint>,
        fault: FaultMode,
        ev: &mut StepEvents,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let (existing, _) = self.load_stored_and_corrupt(machine, fault);
        if existing.is_empty() {
            return;
        }
        let target = &existing[target_idx % existing.len()].record;
        let rec = PlaneARecord::build(
            RecordKind::Refutation,
            summary,
            "",
            vec![target.id.clone()],
            vec![],
            seq,
        );
        self.write_record_with_crash(machine, &rec, crash, fault, ev);
    }

    #[allow(clippy::too_many_arguments)]
    fn apply_gate_run(
        &mut self,
        machine: MachineId,
        gate_id: String,
        neg_ctrl_refused: bool,
        fake_unsigned_hermetic: bool,
        crash: Option<CrashPoint>,
        fault: FaultMode,
        ev: &mut StepEvents,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let st = self.clone_ref(machine);
        // Look up gate in head first (so new/stricter head gates are runnable `#43`), then base.
        let ob = st
            .head_obligations
            .iter()
            .find(|o| o.id == gate_id)
            .or_else(|| {
                self.origin
                    .head()
                    .obligations
                    .iter()
                    .find(|o| o.id == gate_id)
            })
            .cloned();
        let Some(ob) = ob else {
            return;
        };
        let digest = if fake_unsigned_hermetic {
            String::from("0000000000000000000000000000000000000000000000000000000000000000")
        } else {
            compute_mounted_digest(&st.tree_files, &ob.mount_globs).to_hex()
        };
        let receipt = GateReceiptData {
            gate_id,
            obligation_digest: obligation_digest(&ob).to_hex(),
            mounted_digest: digest,
            exit_zero: true,
            negative_control_refused: neg_ctrl_refused,
            unsigned_hermetic_claim: fake_unsigned_hermetic,
        };
        let rec = PlaneARecord::build(
            RecordKind::Evidence,
            format!("gate:{}", receipt.gate_id),
            "",
            vec![],
            vec![],
            seq,
        )
        .with_gate_receipt(receipt);
        self.write_record_with_crash(machine, &rec, crash, fault, ev);
    }

    /// Find the latest CLEAN authentic bytes for `fname` in this clone's local ancestor history
    /// `0..=synced` (`#55`: never copies corrupt bytes from `HEAD` and never pulls unfetched origin!).
    fn find_clean_ancestor_record(&self, synced: usize, fname: &str) -> Option<String> {
        let cap = synced.min(self.origin.commits.len().saturating_sub(1));
        for cid in (0..=cap).rev() {
            if let Some(json) = self.origin.commits[cid].records.get(fname)
                && serde_json::from_str::<PlaneARecord>(json).is_ok_and(|record| {
                    is_record_authentic(&StoredRecord {
                        filename: String::from(fname),
                        record,
                    })
                })
            {
                return Some(json.clone());
            }
        }
        None
    }

    /// `verify --repair` (`#40`, `#49`, `#55`):
    /// - Restores damaged or deleted committed files from the latest clean ancestor in local Git
    ///   history (`0..=synced`), never pulling unfetched origin commits.
    /// - Quarantines uncommitted corrupt files into `.quarantine-<fname>` (preserving damaged bytes
    ///   visibly so a lost refutation NEVER disappears silently!).
    /// - Removes `.tmp-*` debris and supports crash injection at all 5 cut points (`#49`).
    fn apply_repair_crash(&mut self, machine: MachineId, cp: CrashPoint, ev: &mut StepEvents) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let synced = self.clone_ref(machine).synced_origin_commit;
        let first_bad = self
            .clone_ref(machine)
            .records
            .iter()
            .find(|(k, v)| {
                !k.starts_with(".tmp-")
                    && !k.starts_with(".quarantine-")
                    && !serde_json::from_str::<PlaneARecord>(v).is_ok_and(|record| {
                        is_record_authentic(&StoredRecord {
                            filename: (*k).clone(),
                            record,
                        })
                    })
            })
            .map(|(k, _)| k.clone());
        if cp == CrashPoint::AfterRenameBeforeDirFsync {
            ev.unsynced_power_loss = 1;
        } else {
            if cp == CrashPoint::AfterFsyncBeforeRename
                && let Some(bad_name) = first_bad
                && let Some(clean) = self.find_clean_ancestor_record(synced, &bad_name)
            {
                self.clone_mut(machine)
                    .records
                    .insert(format!(".tmp-repair-{seq}-{bad_name}"), clean);
            } else {
                self.clone_mut(machine)
                    .records
                    .insert(format!(".tmp-repair-{seq}.json"), String::from("{"));
            }
            ev.sigkill_debris_created = 1;
        }
    }

    fn apply_repair(&mut self, machine: MachineId, crash: Option<CrashPoint>, ev: &mut StepEvents) {
        if let Some(cp) = crash {
            self.apply_repair_crash(machine, cp, ev);
            return;
        }

        let synced = self.clone_ref(machine).synced_origin_commit;
        let head_keys: Vec<String> = self
            .origin
            .commit_by_id(synced)
            .records
            .keys()
            .cloned()
            .collect();
        let local_entries: Vec<(String, String)> = self
            .clone_ref(machine)
            .records
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();

        let mut restored_ids = BTreeSet::new();
        let mut quarantined_names = Vec::new();
        let mut to_remove = Vec::new();
        let mut to_insert = Vec::new();

        for (fname, json) in local_entries {
            if fname.starts_with(".tmp-") {
                to_remove.push(fname);
                continue;
            }
            if fname.starts_with(".quarantine-") {
                continue;
            }
            let valid = serde_json::from_str::<PlaneARecord>(&json).is_ok_and(|record| {
                is_record_authentic(&StoredRecord {
                    filename: fname.clone(),
                    record,
                })
            });
            if !valid {
                if let Some(clean_json) = self.find_clean_ancestor_record(synced, &fname) {
                    to_insert.push((fname.clone(), clean_json));
                    restored_ids.insert(fname.clone());
                    if let Some(id) = fname.strip_suffix(".json") {
                        restored_ids.insert(String::from(id));
                    }
                } else {
                    // `#55`: quarantine uncommitted corrupt bytes visibly instead of silently erasing!
                    let qname = format!(".quarantine-{fname}");
                    to_remove.push(fname);
                    to_insert.push((qname.clone(), json));
                    quarantined_names.push(qname);
                }
            }
        }

        // Restore any committed file that was deleted on disk from its latest clean local ancestor.
        for hkey in head_keys {
            if !self.clone_ref(machine).records.contains_key(&hkey)
                && let Some(clean_json) = self.find_clean_ancestor_record(synced, &hkey)
            {
                to_insert.push((hkey.clone(), clean_json));
                restored_ids.insert(hkey.clone());
                if let Some(id) = hkey.strip_suffix(".json") {
                    restored_ids.insert(String::from(id));
                }
            }
        }

        let st = self.clone_mut(machine);
        for fname in to_remove {
            st.records.remove(&fname);
        }
        for (fname, json) in to_insert {
            st.records.insert(fname, json);
        }
        let surviving: BTreeSet<String> = st.records.keys().cloned().collect();
        st.acknowledged_writes
            .retain(|id| surviving.contains(&format!("{id}.json")));

        // `#55` & `#66`: NEVER wipe tampered/dropped blindly! Only clear records genuinely restored
        // cleanly; add quarantined loss markers to `tampered` and `hostile_corrupt_files`, and
        // record telemetry counters so proptest coverage floors enforce repair & quarantine!
        if !restored_ids.is_empty() {
            ev.repair_restored = ev.repair_restored.saturating_add(1);
        }
        if !quarantined_names.is_empty() {
            ev.repair_quarantined = ev.repair_quarantined.saturating_add(1);
        }
        self.tampered_mut(machine)
            .retain(|id| !restored_ids.contains(id));
        self.dropped_mut(machine)
            .retain(|id| !restored_ids.contains(id));
        for q in quarantined_names {
            self.tampered_mut(machine).insert(q.clone());
            self.hostile_corrupt_files.insert(q);
        }
    }

    /// Faithful Git `push` (`#47`, `W5`/`#52`): refuses non-fast-forward when
    /// `synced_origin_commit != origin.head().id`, moves committed records (excluding `.tmp-*`),
    /// `tree_files`, and `head_obligations` to `origin`. Zero `FaultMode` branching!
    fn apply_push_git(&mut self, machine: MachineId, ev: &mut StepEvents) -> GitOpOutcome {
        let origin_head_id = self.origin.head().id;
        let synced = self.clone_ref(machine).synced_origin_commit;
        if synced != origin_head_id {
            ev.git_push_rejected = 1;
            return GitOpOutcome::RejectedNonFastForward;
        }

        let local_clean_records: BTreeMap<String, String> = self
            .clone_ref(machine)
            .records
            .iter()
            .filter(|(k, _)| !k.starts_with(".tmp-"))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let local_tree = self.clone_ref(machine).tree_files.clone();
        let local_obs = self.clone_ref(machine).head_obligations.clone();

        // Purely observe every record ID whose write returned Ok on this clone before push returned Ok.
        let acked: Vec<String> = self
            .clone_mut(machine)
            .acknowledged_writes
            .iter()
            .cloned()
            .collect();
        self.clone_mut(machine).acknowledged_writes.clear();
        for id in acked {
            if !self.hostile_dropped_ids.contains(&id) {
                self.pushed_clean_ids.insert(id);
            }
        }

        // Check whether anything actually changed relative to origin head.
        let head = self.origin.head();
        let changed = local_clean_records != head.records
            || local_tree != head.tree_files
            || local_obs != head.obligations;
        if !changed {
            return GitOpOutcome::Ok;
        }

        for (fname, v) in &local_clean_records {
            if let Ok(rec) = serde_json::from_str::<PlaneARecord>(v)
                && is_record_authentic(&StoredRecord {
                    filename: fname.clone(),
                    record: rec.clone(),
                })
            {
                self.pushed_clean_ids.insert(rec.id);
            }
        }

        let new_id = self.origin.commits.len();
        self.origin.commits.push(OriginCommit {
            id: new_id,
            parents: vec![origin_head_id],
            records: local_clean_records,
            tree_files: local_tree,
            obligations: local_obs,
        });
        self.clone_mut(machine).synced_origin_commit = new_id;
        GitOpOutcome::Ok
    }

    /// Faithful 3-way Git `pull --no-rebase` (`#47`): merges `(O, L, R)` per file across
    /// `tree_files`, `records`, and `obligations`; preserves local edits when remote didn't touch
    /// a file, and returns `MergeConflict` when both sides modified the same file differently.
    fn apply_pull_git(&mut self, machine: MachineId, ev: &mut StepEvents) -> GitOpOutcome {
        let origin_head_id = self.origin.head().id;
        let synced = self.clone_ref(machine).synced_origin_commit;
        if synced == origin_head_id {
            return GitOpOutcome::Ok;
        }

        let base = self.origin.commit_by_id(synced).clone();
        let remote = self.origin.head().clone();
        let local = self.clone_ref(machine).clone();

        // Line-level 3-way merge of source tree files (`#60`: disjoint line edits merge cleanly!).
        let Ok(merged_tree) =
            merge_three_way_text_map(&base.tree_files, &local.tree_files, &remote.tree_files)
        else {
            ev.git_merge_conflict = 1;
            return GitOpOutcome::MergeConflict;
        };

        // 3-way merge committed Plane-A records (leaving local `.tmp-*` debris intact on disk).
        let local_committed_recs: BTreeMap<String, String> = local
            .records
            .iter()
            .filter(|(k, _)| !k.starts_with(".tmp-"))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let Ok(mut merged_recs) =
            merge_three_way_map(&base.records, &local_committed_recs, &remote.records)
        else {
            ev.git_merge_conflict = 1;
            return GitOpOutcome::MergeConflict;
        };
        for (k, v) in &local.records {
            if k.starts_with(".tmp-") {
                merged_recs.insert(k.clone(), v.clone());
            }
        }

        // 3-way merge `.tally/gates/*.toml` obligations keyed by gate `id`.
        let base_obs_map = obligations_by_id(&base.obligations);
        let local_obs_map = obligations_by_id(&local.head_obligations);
        let remote_obs_map = obligations_by_id(&remote.obligations);
        let Ok(merged_obs_map) =
            merge_three_way_map(&base_obs_map, &local_obs_map, &remote_obs_map)
        else {
            ev.git_merge_conflict = 1;
            return GitOpOutcome::MergeConflict;
        };
        let merged_obs: Vec<Obligation> = merged_obs_map.into_values().collect();

        let local_added_rec = local_committed_recs
            .keys()
            .any(|k| !base.records.contains_key(k));
        let remote_added_rec = remote.records.keys().any(|k| !base.records.contains_key(k));
        if local_added_rec && remote_added_rec {
            ev.conflict_free_merge = 1;
        }

        let is_ff = local_committed_recs == base.records
            && local.tree_files == base.tree_files
            && local.head_obligations == base.obligations;

        let local_untouched_gates = local.head_obligations == base.obligations;
        let remote_did_not_loosen = oracle::ref_loosened_gate_ids(
            &base.obligations,
            &remote.obligations,
            &remote.tree_files,
        )
        .is_empty();
        let st = self.clone_mut(machine);
        st.tree_files = merged_tree;
        st.records = merged_recs;
        st.head_obligations = merged_obs;
        st.synced_origin_commit = origin_head_id;
        if local_untouched_gates && remote_did_not_loosen {
            st.base_commit_id = origin_head_id;
        }

        // Reconcile ground-truth tampered/dropped trackers for any restored records.
        let mut present_valid = BTreeSet::new();
        for (fname, json) in &st.records {
            if !fname.starts_with(".tmp-")
                && let Ok(rec) = serde_json::from_str::<PlaneARecord>(json)
                && is_record_authentic(&StoredRecord {
                    filename: fname.clone(),
                    record: rec.clone(),
                })
            {
                present_valid.insert(rec.id);
            }
        }
        self.dropped_mut(machine)
            .retain(|id| !present_valid.contains(id));
        self.tampered_mut(machine)
            .retain(|id| !present_valid.contains(id));

        if is_ff {
            GitOpOutcome::FastForward
        } else {
            GitOpOutcome::MergedClean
        }
    }

    fn apply_tamper(&mut self, machine: MachineId, record_idx: usize, ev: &mut StepEvents) {
        let keys: Vec<String> = self
            .clone_ref(machine)
            .records
            .keys()
            .filter(|k| !k.starts_with(".tmp-"))
            .cloned()
            .collect();
        if keys.is_empty() {
            return;
        }
        let key = keys[record_idx % keys.len()].clone();
        if let Some(json) = self.clone_ref(machine).records.get(&key).cloned()
            && let Ok(mut rec) = serde_json::from_str::<PlaneARecord>(&json)
        {
            let orig_id = rec.id.clone();
            rec.summary.push_str("_TAMPERED");
            if let Ok(bad_json) = serde_json::to_string(&rec) {
                let st = self.clone_mut(machine);
                st.records.insert(key, bad_json);
                st.acknowledged_writes.remove(&orig_id);
                self.tampered_mut(machine).insert(orig_id);
                ev.tamper_or_drop_injected = 1;
            }
        }
    }

    fn apply_corrupt_final_file(
        &mut self,
        machine: MachineId,
        record_idx: usize,
        ev: &mut StepEvents,
    ) {
        let keys: Vec<String> = self
            .clone_ref(machine)
            .records
            .keys()
            .filter(|k| !k.starts_with(".tmp-"))
            .cloned()
            .collect();
        if keys.is_empty() {
            return;
        }
        let key = keys[record_idx % keys.len()].clone();
        self.clone_mut(machine)
            .records
            .insert(key.clone(), String::from("{\"truncated_half_written"));
        if let Some(id) = key.strip_suffix(".json") {
            self.clone_mut(machine).acknowledged_writes.remove(id);
        }
        self.tampered_mut(machine).insert(key.clone());
        self.hostile_corrupt_files.insert(key);
        ev.tamper_or_drop_injected = 1;
    }

    fn apply_drop_base(&mut self, machine: MachineId, record_idx: usize, ev: &mut StepEvents) {
        let synced = self.clone_ref(machine).synced_origin_commit;
        let base_keys: Vec<String> = self
            .origin
            .commit_by_id(synced)
            .records
            .keys()
            .cloned()
            .collect();
        if base_keys.is_empty() {
            return;
        }
        let key = base_keys[record_idx % base_keys.len()].clone();
        if let Some(removed_json) = self.clone_mut(machine).records.remove(&key) {
            self.tampered_mut(machine).remove(&key);
            let id = serde_json::from_str::<PlaneARecord>(&removed_json).map_or_else(
                |_| key.strip_suffix(".json").unwrap_or(&key).to_string(),
                |rec| rec.id,
            );
            self.tampered_mut(machine).remove(&id);
            self.dropped_mut(machine).insert(id.clone());
            self.hostile_dropped_ids.insert(id);
            ev.tamper_or_drop_injected = 1;
        }
    }

    /// Observe and check all three charter objectives (`O1`, `O2`, `O3`) on both machines.
    pub fn check_invariants(
        &self,
        fault: FaultMode,
        events: &mut StepEvents,
    ) -> Result<(), String> {
        let base_commit = self.origin.head();
        let origin_stored = parse_record_map(&base_commit.records);
        let origin_recs: Vec<PlaneARecord> =
            origin_stored.iter().map(|s| s.record.clone()).collect();

        for machine in [MachineId::Laptop, MachineId::Space] {
            self.check_machine_invariants(machine, fault, events)?;
        }

        // O3: run status observer is order-independent AND agrees with independent oracle (`W9`).
        let mut rev_origin = origin_recs.clone();
        rev_origin.reverse();
        let st_fwd = eval_run_status(&origin_recs, "r1");
        let st_rev = eval_run_status(&rev_origin, "r1");
        let st_oracle = oracle::ref_run_status(&origin_recs, "r1");
        if st_fwd != st_rev || st_fwd != st_oracle {
            return Err(format!(
                "O3 violation: eval_run_status diverged (fwd={st_fwd:?} rev={st_rev:?} oracle={st_oracle:?})"
            ));
        }
        if matches!(st_fwd, RunStatus::NeedsReconcile { .. }) {
            events.run_needs_reconcile = 1;
        }

        // O3: real fresh-clone equivalence (`#52`) — spawning a brand-new clone from `origin`
        // must see every cleanly pushed record (catching local-cache bugs, dropped refutations,
        // and broken fresh clones without any FaultMode branching in the harness!).
        let fresh_clone = CloneState::from_origin(&self.origin, 99);
        if fresh_clone.records != self.origin.head().records {
            return Err(String::from(
                "O3 violation: fresh clone records diverged from origin head",
            ));
        }
        let mut origin_corrupt = Vec::new();
        let mut origin_chain: Vec<CommitSnapshot> = Vec::with_capacity(self.origin.commits.len());
        for c in &self.origin.commits {
            let (recs, mut c_corrupt) = parse_record_map_with_corrupt(&c.records);
            origin_corrupt.append(&mut c_corrupt);
            let parents = c.parents.iter().map(|p| format!("c{p}")).collect();
            origin_chain.push(CommitSnapshot::node(format!("c{}", c.id), parents, recs));
        }
        let origin_verdict = verify_range(
            &origin_chain,
            &origin_corrupt,
            &self.origin.head().tree_files,
            fault,
        );
        for pushed_id in &self.pushed_clean_ids {
            let key = format!("{pushed_id}.json");
            if !fresh_clone.records.contains_key(&key) {
                if !self.hostile_dropped_ids.contains(pushed_id) {
                    return Err(format!(
                        "O3 violation: pushed record {pushed_id} missing from fresh clone (lost on ephemeral vanish)"
                    ));
                } else if origin_verdict.ok {
                    return Err(format!(
                        "O1 violation: pushed hostile deletion of {pushed_id} accepted by origin verify_range"
                    ));
                }
            }
        }

        for rec in &origin_recs {
            for pin in &rec.pins {
                let live = self
                    .origin
                    .head()
                    .tree_files
                    .get(&pin.path)
                    .map(Vec::as_slice);
                let st = evaluate_pin(pin, live);
                let ref_st = oracle::ref_pin_status(pin, live);
                if st != ref_st {
                    return Err(format!(
                        "O2 violation: evaluate_pin ({st:?}) != oracle ({ref_st:?})"
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_machine_invariants(
        &self,
        machine: MachineId,
        fault: FaultMode,
        events: &mut StepEvents,
    ) -> Result<(), String> {
        let st = self.clone_ref(machine);
        let (head_stored, corrupt_files) = self.load_stored_and_corrupt(machine, fault);
        let head_recs: Vec<PlaneARecord> = head_stored.iter().map(|s| s.record.clone()).collect();
        let tampered = match machine {
            MachineId::Laptop => &self.laptop_tampered,
            MachineId::Space => &self.space_tampered,
        };
        let dropped = match machine {
            MachineId::Laptop => &self.laptop_dropped_base,
            MachineId::Space => &self.space_dropped_base,
        };

        // AS2: `.tmp-*` debris must be filtered by reader (`#49`) AND crashes must never leave
        // unexpected corrupt final files (`#52`)!
        let has_tmp = st.records.keys().any(|k| k.starts_with(".tmp-"));
        if has_tmp && corrupt_files.iter().any(|f| f.starts_with(".tmp-")) {
            return Err(format!(
                "AS2 violation on {machine:?}: reader did not ignore .tmp-* crash debris"
            ));
        }
        for cf in &corrupt_files {
            if !cf.starts_with(".tmp-")
                && !tampered.contains(cf)
                && !self.hostile_corrupt_files.contains(cf)
            {
                return Err(format!(
                    "AS2 violation on {machine:?}: crash left corrupt final file {cf}"
                ));
            }
        }

        // O3: synced clean clone must contain all committed records from origin head (`#52`).
        if st.synced_origin_commit == self.origin.head().id
            && dropped.is_empty()
            && tampered.is_empty()
        {
            for key in self.origin.head().records.keys() {
                if !st.records.contains_key(key) {
                    return Err(format!(
                        "O3 violation on {machine:?}: synced clone missing committed record {key}"
                    ));
                }
            }
        }

        // O1: verify_range over this clone's fetched commit DAG `0..=synced_origin_commit` + local working tree (`#54`).
        let mut all_corrupt = corrupt_files.clone();
        let synced_end = st
            .synced_origin_commit
            .min(self.origin.commits.len().saturating_sub(1));
        let mut commits: Vec<CommitSnapshot> = Vec::with_capacity(synced_end + 2);
        for c in &self.origin.commits[..=synced_end] {
            let (recs, mut c_corrupt) = parse_record_map_with_corrupt(&c.records);
            all_corrupt.append(&mut c_corrupt);
            let parents = c.parents.iter().map(|p| format!("c{p}")).collect();
            commits.push(CommitSnapshot::node(format!("c{}", c.id), parents, recs));
        }
        commits.push(CommitSnapshot::node(
            "wt",
            vec![format!("c{synced_end}")],
            head_stored.clone(),
        ));

        let verdict = verify_range(&commits, &all_corrupt, &st.tree_files, fault);
        if (!tampered.is_empty() || !corrupt_files.is_empty()) && verdict.ok {
            return Err(format!(
                "O1 violation on {machine:?}: verify_range accepted tampered/corrupt records {tampered:?}"
            ));
        }
        if !dropped.is_empty() && verdict.ok {
            return Err(format!(
                "O1 violation on {machine:?}: verify_range accepted dropped base records {dropped:?}"
            ));
        }
        let ref_verify = oracle::ref_verify_ok(&commits, &all_corrupt, &st.tree_files);
        if verdict.ok != ref_verify {
            return Err(format!(
                "O1 oracle mismatch on {machine:?}: verify_range.ok={} != oracle={ref_verify} ({:?})",
                verdict.ok, verdict.failures
            ));
        }

        self.check_machine_against_oracle(
            machine,
            &head_stored,
            &head_recs,
            &corrupt_files,
            fault,
            events,
        )
    }

    fn check_machine_against_oracle(
        &self,
        machine: MachineId,
        head_stored: &[StoredRecord],
        head_recs: &[PlaneARecord],
        corrupt_files: &[String],
        fault: FaultMode,
        events: &mut StepEvents,
    ) -> Result<(), String> {
        let st = self.clone_ref(machine);
        let run_st = eval_run_status(head_recs, "r1");
        let ref_run = oracle::ref_run_status(head_recs, "r1");
        if run_st != ref_run {
            return Err(format!(
                "O3 oracle mismatch on {machine:?}: eval_run_status={run_st:?} != oracle={ref_run:?}"
            ));
        }
        if matches!(run_st, RunStatus::NeedsReconcile { .. }) {
            events.run_needs_reconcile = 1;
        }

        let evaluated = eval_dag(head_recs, &st.tree_files);
        let ref_eval = oracle::ref_eval_standing(head_recs, &st.tree_files);
        for (id, ev) in &evaluated {
            let Some((ref_st, ref_res, ref_pins)) = ref_eval.get(id) else {
                return Err(format!(
                    "O2 oracle mismatch on {machine:?}: missing id {id}"
                ));
            };
            let actual_pins: Vec<PinStatus> = ev.pin_statuses.iter().map(|(_, s)| *s).collect();
            if ev.standing != *ref_st || ev.resolved != *ref_res || actual_pins != *ref_pins {
                return Err(format!(
                    "O2 oracle mismatch on {machine:?} for {id}: standing/resolved/pins diverged"
                ));
            }
            for ps in actual_pins {
                match ps {
                    PinStatus::Ok => events.saw_pin_ok = 1,
                    PinStatus::Moved { .. } => events.saw_pin_moved = 1,
                    PinStatus::Stale => events.saw_pin_stale = 1,
                    PinStatus::Gone => events.saw_pin_gone = 1,
                }
            }
        }

        let mut changed = BTreeSet::new();
        changed.insert(String::from("src/lib.rs"));
        let base_obs = &self.origin.commit_by_id(st.base_commit_id).obligations;
        let impact = compute_impact(
            &changed,
            Boundary::Mutate,
            &evaluated,
            base_obs,
            &st.head_obligations,
            &st.tree_files,
        );
        oracle::ref_check_impact(
            &changed,
            head_recs,
            base_obs,
            &st.head_obligations,
            &st.tree_files,
            &impact,
        )?;
        self.check_gate_invariant(
            machine,
            &changed,
            head_stored,
            corrupt_files,
            &evaluated,
            fault,
            events,
        )?;

        for budget in [240usize, 512, 2048] {
            let pkt = project_packet(&evaluated, budget, fault);
            events.packet_checked = 1;
            if pkt.total_bytes > budget || pkt.jsonl.len() > budget {
                return Err(format!(
                    "O3 violation on {machine:?}: exact packet JSONL exceeded budget ({} > {budget})",
                    pkt.jsonl.len()
                ));
            }
            oracle::ref_check_packet(&evaluated, &pkt, budget)?;
        }
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn check_gate_invariant(
        &self,
        machine: MachineId,
        changed: &BTreeSet<String>,
        head_stored: &[StoredRecord],
        corrupt_files: &[String],
        evaluated: &BTreeMap<String, crate::model::EvaluatedRecord>,
        fault: FaultMode,
        events: &mut StepEvents,
    ) -> Result<(), String> {
        let st = self.clone_ref(machine);
        let base_obs = &self.origin.commit_by_id(st.base_commit_id).obligations;
        let acks: &[AckLoosenedGate] = &[];
        let input = GateCheckInput {
            changed_paths: changed,
            boundary: Boundary::Mutate,
            base_obligations: base_obs,
            head_obligations: &st.head_obligations,
            acks,
            stored_records: head_stored,
            corrupt_final_files: corrupt_files,
            tree_files: &st.tree_files,
            fault,
        };
        let verdict = admit_boundary(&input);
        match &verdict {
            GateAdmission::Allow { .. } => {
                events.gate_allowed = 1;
                if !corrupt_files.is_empty()
                    || head_stored.iter().any(|sr| !oracle::ref_is_authentic(sr))
                {
                    return Err(format!(
                        "O2 violation on {machine:?}: gate admitted over tampered/corrupt ledger"
                    ));
                }
                let loosened =
                    oracle::ref_loosened_gate_ids(base_obs, &st.head_obligations, &st.tree_files);
                if !loosened.is_empty() {
                    return Err(format!(
                        "O2 violation on {machine:?}: gate admitted despite loosened base gates {loosened:?}"
                    ));
                }
                let mounts_lib = base_obs
                    .iter()
                    .chain(st.head_obligations.iter())
                    .any(|o| o.mount_globs.iter().any(|g| g == "src/lib.rs"));
                if mounts_lib && !st.tree_files.contains_key("src/lib.rs") {
                    return Err(format!(
                        "O2 violation on {machine:?}: gate admitted with missing mounted file src/lib.rs"
                    ));
                }
                let head_recs: Vec<PlaneARecord> =
                    head_stored.iter().map(|s| s.record.clone()).collect();
                let ref_eval = oracle::ref_eval_standing(&head_recs, &st.tree_files);
                for ev in evaluated.values() {
                    let Some((ref_standing, ref_resolved, ref_pins)) = ref_eval.get(&ev.record.id)
                    else {
                        continue;
                    };
                    if *ref_resolved {
                        continue;
                    }
                    for (pin, st_pin) in ev.record.pins.iter().zip(ref_pins.iter()) {
                        if pin.path == "src/lib.rs"
                            && (matches!(st_pin, PinStatus::Stale | PinStatus::Gone)
                                || *ref_standing != Standing::Yes)
                        {
                            return Err(format!(
                                "O2 violation on {machine:?}: gate admitted despite active bad pin/standing"
                            ));
                        }
                    }
                }
                let oracle_allow = oracle::ref_gate_should_allow(
                    changed,
                    Boundary::Mutate,
                    base_obs,
                    &st.head_obligations,
                    acks,
                    head_stored,
                    corrupt_files,
                    &st.tree_files,
                );
                if !oracle_allow {
                    return Err(format!(
                        "O2 violation on {machine:?}: gate admitted without genuine live-digest non-vacuous receipt"
                    ));
                }
            }
            GateAdmission::Refuse { .. } => {
                events.gate_refused = 1;
                let oracle_allow = oracle::ref_gate_should_allow(
                    changed,
                    Boundary::Mutate,
                    base_obs,
                    &st.head_obligations,
                    acks,
                    head_stored,
                    corrupt_files,
                    &st.tree_files,
                );
                oracle::ref_check_gate_verdict(&verdict, oracle_allow)?;
            }
        }
        Ok(())
    }
}

fn parse_record_map(map: &BTreeMap<String, String>) -> Vec<StoredRecord> {
    parse_record_map_with_corrupt(map).0
}

fn parse_record_map_with_corrupt(
    map: &BTreeMap<String, String>,
) -> (Vec<StoredRecord>, Vec<String>) {
    let mut out = Vec::new();
    let mut corrupt = Vec::new();
    for (fname, json) in map {
        if fname.starts_with(".tmp-") {
            continue;
        }
        match serde_json::from_str::<PlaneARecord>(json) {
            Ok(record) => out.push(StoredRecord {
                filename: fname.clone(),
                record,
            }),
            Err(_) => corrupt.push(fname.clone()),
        }
    }
    (out, corrupt)
}

fn obligations_by_id(list: &[Obligation]) -> BTreeMap<String, Obligation> {
    list.iter().map(|o| (o.id.clone(), o.clone())).collect()
}

/// Pure 3-way merge of key->value maps matching Git's per-file 3-way merge semantics (`#47`).
fn merge_three_way_map<V: Clone + PartialEq>(
    base: &BTreeMap<String, V>,
    local: &BTreeMap<String, V>,
    remote: &BTreeMap<String, V>,
) -> Result<BTreeMap<String, V>, ()> {
    let mut all_keys: BTreeSet<&String> = BTreeSet::new();
    all_keys.extend(base.keys());
    all_keys.extend(local.keys());
    all_keys.extend(remote.keys());

    let mut merged = BTreeMap::new();
    for k in all_keys {
        let o = base.get(k);
        let l = local.get(k);
        let r = remote.get(k);
        if l == r {
            if let Some(v) = l {
                merged.insert(k.clone(), v.clone());
            }
        } else if l == o {
            if let Some(v) = r {
                merged.insert(k.clone(), v.clone());
            }
        } else if r == o {
            if let Some(v) = l {
                merged.insert(k.clone(), v.clone());
            }
        } else {
            return Err(());
        }
    }
    Ok(merged)
}

/// Line-level 3-way text merge for source files (`#60`): disjoint line edits on two clones merge
/// cleanly into combined bytes just like real `git merge`!
fn merge_three_way_text_map(
    base: &BTreeMap<String, Vec<u8>>,
    local: &BTreeMap<String, Vec<u8>>,
    remote: &BTreeMap<String, Vec<u8>>,
) -> Result<BTreeMap<String, Vec<u8>>, ()> {
    let mut all_keys: BTreeSet<&String> = BTreeSet::new();
    all_keys.extend(base.keys());
    all_keys.extend(local.keys());
    all_keys.extend(remote.keys());

    let mut merged = BTreeMap::new();
    for k in all_keys {
        let o = base.get(k);
        let l = local.get(k);
        let r = remote.get(k);
        if l == r {
            if let Some(v) = l {
                merged.insert(k.clone(), v.clone());
            }
        } else if l == o {
            if let Some(v) = r {
                merged.insert(k.clone(), v.clone());
            }
        } else if r == o {
            if let Some(v) = l {
                merged.insert(k.clone(), v.clone());
            }
        } else if let (Some(ob), Some(lb), Some(rb)) = (o, l, r)
            && let Some(combined) = merge_three_way_lines(ob, lb, rb)
        {
            merged.insert(k.clone(), combined);
        } else {
            return Err(());
        }
    }
    Ok(merged)
}

/// Line-by-line 3-way merge for UTF-8 files with disjoint single-line edits (`#60`).
pub fn merge_three_way_lines(base: &[u8], local: &[u8], remote: &[u8]) -> Option<Vec<u8>> {
    let (Ok(bs), Ok(ls), Ok(rs)) = (
        std::str::from_utf8(base),
        std::str::from_utf8(local),
        std::str::from_utf8(remote),
    ) else {
        return None;
    };
    let b_lines: Vec<&str> = bs.split_inclusive('\n').collect();
    let l_lines: Vec<&str> = ls.split_inclusive('\n').collect();
    let r_lines: Vec<&str> = rs.split_inclusive('\n').collect();
    if b_lines.len() != l_lines.len() || b_lines.len() != r_lines.len() {
        return None;
    }
    let mut out = String::new();
    for i in 0..b_lines.len() {
        let (bl, ll, rl) = (b_lines[i], l_lines[i], r_lines[i]);
        if ll == rl {
            out.push_str(ll);
        } else if ll == bl {
            out.push_str(rl);
        } else if rl == bl {
            out.push_str(ll);
        } else {
            return None;
        }
    }
    Some(out.into_bytes())
}
