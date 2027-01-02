//! Hostile multi-machine `MemWorld` modeling `laptop` + rotating ephemeral `space_machine`
//! synchronized exclusively via Git `origin`.
//!
//! Pure deterministic Rust (`BTreeMap`/`BTreeSet` only, `#![forbid(unsafe_code)]`).

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    Boundary, EvaluatedRecord, FaultMode, GateAdmission, GateReceiptData, Obligation, PinStatus,
    PlaneARecord, RecordKind, RunEventData, RunOp, RunStatus, SlicePin, Standing, admit_boundary,
    compute_impact, compute_mounted_digest, compute_record_id, detect_loosened_gates, eval_dag,
    eval_run_status, evaluate_pin, project_packet, verify_range,
};

/// Which clone executes an action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MachineId {
    Laptop,
    Space,
}

/// Shared Git remote (`origin`) — the sole durable transport between machines.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct OriginRepo {
    /// Committed content-addressed `.tally/records/<id>.json` files.
    pub records: BTreeMap<String, String>,
    /// Committed source tree files.
    pub tree_files: BTreeMap<String, Vec<u8>>,
    /// Base-commit `.tally/gates/*.toml` obligations (base anchor for `impact` and `gate check`).
    pub base_obligations: Vec<Obligation>,
}

/// Local clone state on one machine (`laptop` or rotating ephemeral `space_machine`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct CloneState {
    pub initialized: bool,
    /// Generation counter for ephemeral space machines (increments on every vanish+respawn).
    pub epoch: u32,
    /// Local `.tally/records/<id>.json` files (may include tampered or truncated final files).
    pub records: BTreeMap<String, String>,
    /// Leftover `.tmp-*` crash debris files from `SIGKILL` mid-write (ignored by all readers).
    pub tmp_debris: BTreeSet<String>,
    /// Local working tree source files.
    pub tree_files: BTreeMap<String, Vec<u8>>,
    /// Local working tree `.tally/gates/*.toml` obligations (editable by candidate!).
    pub head_obligations: Vec<Obligation>,
    /// Strictly ephemeral rebuildable cache (wiped on vanish; deleting changes zero answers).
    pub ephemeral_overlay_count: usize,
    /// Only used by `FaultMode::StoreRecordOnlyInLocalCache` mutant (never pushed to origin!).
    pub mutant_local_only_records: BTreeMap<String, String>,
}

impl CloneState {
    fn from_origin(origin: &OriginRepo, epoch: u32) -> Self {
        Self {
            initialized: !origin.records.is_empty(),
            epoch,
            records: origin.records.clone(),
            tmp_debris: BTreeSet::new(),
            tree_files: origin.tree_files.clone(),
            head_obligations: origin.base_obligations.clone(),
            ephemeral_overlay_count: 0,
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
    /// Ground-truth set of record IDs that were cleanly created and pushed to `origin`.
    pub pushed_clean_ids: BTreeSet<String>,
    /// Ground-truth set of tampered or truncated-final record keys per machine.
    pub laptop_tampered: BTreeSet<String>,
    pub space_tampered: BTreeSet<String>,
    /// Ground-truth set of base record IDs dropped from disk per machine.
    pub laptop_dropped_base: BTreeSet<String>,
    pub space_dropped_base: BTreeSet<String>,
    /// Monotonic logical sequence counter.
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
        sigkill_mid_write: bool,
    },
    AppendRunOp {
        machine: MachineId,
        run_id: String,
        op: RunOp,
    },
    AppendRefutation {
        machine: MachineId,
        target_idx: usize,
        summary: String,
    },
    GateRun {
        machine: MachineId,
        gate_id: String,
        neg_ctrl_refused: bool,
        fake_unsigned_hermetic: bool,
    },
    /// Candidate edits `.tally/gates/*.toml` in-tree to drop a base obligation!
    LoosenHeadGate {
        machine: MachineId,
        gate_id: String,
    },
    Push(MachineId),
    Pull(MachineId),
    /// Destroys the ephemeral `space_machine` mid-task and respawns a fresh clone from `origin`.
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
    /// Writes truncated/corrupt bytes to a final `.tally/records/<id>.json` path (AS2).
    CorruptFinalFile {
        machine: MachineId,
        record_idx: usize,
    },
    DropBaseRecord {
        machine: MachineId,
        record_idx: usize,
    },
}

/// Telemetry counters observed during a multi-machine execution or schedule.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct StepEvents {
    pub conflict_free_merge: u32,
    pub sigkill_debris_created: u32,
    pub ephemeral_vanish_respawn: u32,
    pub tamper_or_drop_injected: u32,
    pub loosened_gate_injected: u32,
    pub run_needs_reconcile: u32,
    pub saw_pin_ok: u32,
    pub saw_pin_moved: u32,
    pub saw_pin_stale: u32,
    pub saw_pin_gone: u32,
    pub gate_allowed: u32,
    pub gate_refused: u32,
    pub packet_checked: u32,
}

impl StepEvents {
    pub fn merge_from(&mut self, other: &Self) {
        self.conflict_free_merge = self
            .conflict_free_merge
            .saturating_add(other.conflict_free_merge);
        self.sigkill_debris_created = self
            .sigkill_debris_created
            .saturating_add(other.sigkill_debris_created);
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
        self.saw_pin_ok = self.saw_pin_ok.saturating_add(other.saw_pin_ok);
        self.saw_pin_moved = self.saw_pin_moved.saturating_add(other.saw_pin_moved);
        self.saw_pin_stale = self.saw_pin_stale.saturating_add(other.saw_pin_stale);
        self.saw_pin_gone = self.saw_pin_gone.saturating_add(other.saw_pin_gone);
        self.gate_allowed = self.gate_allowed.saturating_add(other.gate_allowed);
        self.gate_refused = self.gate_refused.saturating_add(other.gate_refused);
        self.packet_checked = self.packet_checked.saturating_add(other.packet_checked);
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
        let mut mount_paths = BTreeSet::new();
        mount_paths.insert(String::from("src/lib.rs"));
        let base_obligations = vec![Obligation {
            id: String::from("unit"),
            boundary: Boundary::Mutate,
            mount_paths,
            requires_negative_control: true,
        }];
        let origin = OriginRepo {
            records: BTreeMap::new(),
            tree_files,
            base_obligations,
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

    /// Load valid records AND collect any truncated/corrupt final `.json` filenames (AS2).
    /// Strictly ignores `.tmp-*` crash debris.
    pub fn load_records_and_corrupt(
        &self,
        m: MachineId,
        fault: FaultMode,
    ) -> (Vec<PlaneARecord>, Vec<String>) {
        let st = self.clone_ref(m);
        let mut records = Vec::new();
        let mut corrupt = Vec::new();
        for (fname, json) in &st.records {
            if fname.starts_with(".tmp-") {
                continue;
            }
            match serde_json::from_str::<PlaneARecord>(json) {
                Ok(rec) => records.push(rec),
                Err(_) => corrupt.push(fname.clone()),
            }
        }
        if fault == FaultMode::StoreRecordOnlyInLocalCache {
            for json in st.mutant_local_only_records.values() {
                if let Ok(rec) = serde_json::from_str::<PlaneARecord>(json) {
                    records.push(rec);
                }
            }
        }
        (records, corrupt)
    }

    pub fn load_origin_records(&self) -> Vec<PlaneARecord> {
        self.origin
            .records
            .values()
            .filter_map(|json| serde_json::from_str::<PlaneARecord>(json).ok())
            .collect()
    }

    /// Apply one hostile or honest transition.
    pub fn apply(&mut self, action: WorldAction, fault: FaultMode) -> StepEvents {
        let mut ev = StepEvents::default();
        match action {
            WorldAction::Init(m) => {
                self.clone_mut(m).initialized = true;
            }
            WorldAction::AppendClaim {
                machine,
                summary,
                pin_path,
                sigkill_mid_write,
            } => self.apply_append_claim(
                machine,
                summary,
                pin_path,
                sigkill_mid_write,
                fault,
                &mut ev,
            ),
            WorldAction::AppendRunOp {
                machine,
                run_id,
                op,
            } => self.apply_append_run_op(machine, run_id, op, fault),
            WorldAction::AppendRefutation {
                machine,
                target_idx,
                summary,
            } => self.apply_append_refutation(machine, target_idx, summary, fault),
            WorldAction::GateRun {
                machine,
                gate_id,
                neg_ctrl_refused,
                fake_unsigned_hermetic,
            } => self.apply_gate_run(machine, gate_id, neg_ctrl_refused, fake_unsigned_hermetic),
            WorldAction::LoosenHeadGate { machine, gate_id } => {
                let st = self.clone_mut(machine);
                let before = st.head_obligations.len();
                st.head_obligations.retain(|o| o.id != gate_id);
                if st.head_obligations.len() < before {
                    ev.loosened_gate_injected = 1;
                }
            }
            WorldAction::Push(machine) => self.apply_push(machine, fault, &mut ev),
            WorldAction::Pull(machine) => self.apply_pull(machine, &mut ev),
            WorldAction::VanishAndRespawnSpace => {
                let next_epoch = self.space.epoch.saturating_add(1);
                self.space = CloneState::from_origin(&self.origin, next_epoch);
                self.space_tampered.clear();
                self.space_dropped_base.clear();
                ev.ephemeral_vanish_respawn = 1;
            }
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
            } => {
                if let Some(existing) = self.clone_mut(machine).tree_files.get_mut(&path) {
                    let mut shifted = prefix;
                    shifted.extend_from_slice(existing);
                    *existing = shifted;
                }
            }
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
        ev
    }

    fn apply_append_claim(
        &mut self,
        machine: MachineId,
        summary: String,
        pin_path: Option<String>,
        sigkill_mid_write: bool,
        fault: FaultMode,
        ev: &mut StepEvents,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let st = self.clone_mut(machine);
        st.initialized = true;
        if sigkill_mid_write {
            st.tmp_debris.insert(format!(".tmp-crash-{seq}"));
            ev.sigkill_debris_created = 1;
            return;
        }
        let mut pins = Vec::new();
        if let Some(path) = pin_path
            && let Some(bytes) = st.tree_files.get(&path)
            && bytes.len() >= 28
            && let Ok(pin) = SlicePin::from_live(&path, bytes, 0, 28)
        {
            pins.push(pin);
        }
        let rec = PlaneARecord::build(RecordKind::Claim, summary, "", vec![], pins, seq);
        let fname = format!("{}.json", rec.id);
        if let Ok(json) = serde_json::to_string(&rec) {
            if fault == FaultMode::StoreRecordOnlyInLocalCache {
                st.mutant_local_only_records.insert(fname, json);
            } else {
                st.records.insert(fname, json);
            }
            st.ephemeral_overlay_count = st.records.len();
        }
    }

    fn apply_append_run_op(
        &mut self,
        machine: MachineId,
        run_id: String,
        op: RunOp,
        fault: FaultMode,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let (existing, _) = self.load_records_and_corrupt(machine, fault);
        let parents: Vec<String> = existing
            .iter()
            .filter(|r| r.run_event.as_ref().is_some_and(|re| re.run_id == run_id))
            .map(|r| r.id.clone())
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
        let fname = format!("{}.json", rec.id);
        if let Ok(json) = serde_json::to_string(&rec) {
            let st = self.clone_mut(machine);
            st.initialized = true;
            st.records.insert(fname, json);
            st.ephemeral_overlay_count = st.records.len();
        }
    }

    fn apply_append_refutation(
        &mut self,
        machine: MachineId,
        target_idx: usize,
        summary: String,
        fault: FaultMode,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let (existing, _) = self.load_records_and_corrupt(machine, fault);
        if existing.is_empty() {
            return;
        }
        let target = &existing[target_idx % existing.len()];
        let rec = PlaneARecord::build(
            RecordKind::Refutation,
            summary,
            "",
            vec![target.id.clone()],
            vec![],
            seq,
        );
        let fname = format!("{}.json", rec.id);
        if let Ok(json) = serde_json::to_string(&rec) {
            let st = self.clone_mut(machine);
            st.initialized = true;
            st.records.insert(fname, json);
            st.ephemeral_overlay_count = st.records.len();
        }
    }

    fn apply_gate_run(
        &mut self,
        machine: MachineId,
        gate_id: String,
        neg_ctrl_refused: bool,
        fake_unsigned_hermetic: bool,
    ) {
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        let Some(ob) = self
            .origin
            .base_obligations
            .iter()
            .find(|o| o.id == gate_id)
            .cloned()
        else {
            return;
        };
        let st = self.clone_ref(machine);
        let digest = if fake_unsigned_hermetic {
            String::from("0000000000000000000000000000000000000000000000000000000000000000")
        } else {
            compute_mounted_digest(&st.tree_files, &ob.mount_paths).to_hex()
        };
        let receipt = GateReceiptData {
            gate_id,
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
        let fname = format!("{}.json", rec.id);
        if let Ok(json) = serde_json::to_string(&rec) {
            let st_mut = self.clone_mut(machine);
            st_mut.initialized = true;
            st_mut.records.insert(fname, json);
        }
    }

    fn apply_push(&mut self, machine: MachineId, fault: FaultMode, ev: &mut StepEvents) {
        let is_tampered = match machine {
            MachineId::Laptop => !self.laptop_tampered.is_empty(),
            MachineId::Space => !self.space_tampered.is_empty(),
        };
        let has_dropped = match machine {
            MachineId::Laptop => !self.laptop_dropped_base.is_empty(),
            MachineId::Space => !self.space_dropped_base.is_empty(),
        };
        if is_tampered || has_dropped {
            return;
        }
        let local_recs = self.clone_ref(machine).records.clone();
        let local_only_mutant = self.clone_ref(machine).mutant_local_only_records.clone();
        let local_tree = self.clone_ref(machine).tree_files.clone();
        let origin_had_others = self
            .origin
            .records
            .keys()
            .any(|k| !local_recs.contains_key(k));
        let local_has_new = local_recs
            .keys()
            .any(|k| !self.origin.records.contains_key(k));
        if origin_had_others && local_has_new {
            ev.conflict_free_merge = 1;
        }
        for (k, v) in local_recs {
            if let Ok(rec) = serde_json::from_str::<PlaneARecord>(&v) {
                self.pushed_clean_ids.insert(rec.id);
            }
            self.origin.records.insert(k, v);
        }
        if fault == FaultMode::StoreRecordOnlyInLocalCache {
            for v in local_only_mutant.values() {
                if let Ok(rec) = serde_json::from_str::<PlaneARecord>(v) {
                    self.pushed_clean_ids.insert(rec.id);
                }
            }
        }
        self.origin.tree_files = local_tree;
    }

    fn apply_pull(&mut self, machine: MachineId, ev: &mut StepEvents) {
        let origin_recs = self.origin.records.clone();
        let origin_tree = self.origin.tree_files.clone();
        let mut restored_ids = Vec::new();
        let st = self.clone_mut(machine);
        let local_has_others = st.records.keys().any(|k| !origin_recs.contains_key(k));
        let origin_has_new = origin_recs.keys().any(|k| !st.records.contains_key(k));
        if local_has_others && origin_has_new {
            ev.conflict_free_merge = 1;
        }
        for (k, v) in origin_recs {
            st.records.entry(k).or_insert_with(|| {
                if let Ok(rec) = serde_json::from_str::<PlaneARecord>(&v) {
                    restored_ids.push(rec.id);
                }
                v
            });
        }
        st.tree_files = origin_tree;
        st.ephemeral_overlay_count = st.records.len();
        let dropped = self.dropped_mut(machine);
        for id in &restored_ids {
            dropped.remove(id);
        }
        let tampered = self.tampered_mut(machine);
        for id in &restored_ids {
            tampered.remove(id);
        }
    }

    fn apply_tamper(&mut self, machine: MachineId, record_idx: usize, ev: &mut StepEvents) {
        let keys: Vec<String> = self.clone_ref(machine).records.keys().cloned().collect();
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
                self.clone_mut(machine).records.insert(key, bad_json);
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
        let keys: Vec<String> = self.clone_ref(machine).records.keys().cloned().collect();
        if keys.is_empty() {
            return;
        }
        let key = keys[record_idx % keys.len()].clone();
        self.clone_mut(machine)
            .records
            .insert(key.clone(), String::from("{\"truncated_half_written"));
        self.tampered_mut(machine).insert(key);
        ev.tamper_or_drop_injected = 1;
    }

    fn apply_drop_base(&mut self, machine: MachineId, record_idx: usize, ev: &mut StepEvents) {
        let base_keys: Vec<String> = self.origin.records.keys().cloned().collect();
        if base_keys.is_empty() {
            return;
        }
        let key = base_keys[record_idx % base_keys.len()].clone();
        if let Some(removed_json) = self.clone_mut(machine).records.remove(&key) {
            self.tampered_mut(machine).remove(&key);
            if let Ok(rec) = serde_json::from_str::<PlaneARecord>(&removed_json) {
                self.tampered_mut(machine).remove(&rec.id);
                self.dropped_mut(machine).insert(rec.id);
                ev.tamper_or_drop_injected = 1;
            }
        }
    }

    /// Observe and check all three charter objectives (`O1`, `O2`, `O3`) on both machines.
    pub fn check_invariants(
        &self,
        fault: FaultMode,
        events: &mut StepEvents,
    ) -> Result<(), String> {
        let origin_recs = self.load_origin_records();
        for machine in [MachineId::Laptop, MachineId::Space] {
            self.check_machine_invariants(machine, &origin_recs, fault, events)?;
        }

        // O3: run join-semilattice order-independence & commutativity on merged origin records.
        let mut rev_origin = origin_recs.clone();
        rev_origin.reverse();
        let st_fwd = eval_run_status(&origin_recs, "r1");
        let st_rev = eval_run_status(&rev_origin, "r1");
        if st_fwd != st_rev {
            return Err(format!(
                "O3 violation: eval_run_status not order-independent ({st_fwd:?} != {st_rev:?})"
            ));
        }
        if matches!(st_fwd, RunStatus::NeedsReconcile { .. }) {
            events.run_needs_reconcile = 1;
        }

        for pushed_id in &self.pushed_clean_ids {
            let key = format!("{pushed_id}.json");
            if !self.origin.records.contains_key(&key) {
                return Err(format!(
                    "O3 violation: pushed record {pushed_id} missing from origin (lost when ephemeral space machine vanishes)"
                ));
            }
        }

        for rec in &origin_recs {
            for pin in &rec.pins {
                let st = evaluate_pin(
                    pin,
                    self.origin.tree_files.get(&pin.path).map(Vec::as_slice),
                );
                if !self.origin.tree_files.contains_key(&pin.path) && st != PinStatus::Gone {
                    return Err(String::from(
                        "O2 violation: missing file did not yield Gone",
                    ));
                }
            }
        }
        Ok(())
    }

    fn check_machine_invariants(
        &self,
        machine: MachineId,
        origin_recs: &[PlaneARecord],
        fault: FaultMode,
        events: &mut StepEvents,
    ) -> Result<(), String> {
        let st = self.clone_ref(machine);
        let (head_recs, corrupt_files) = self.load_records_and_corrupt(machine, fault);
        let tampered = match machine {
            MachineId::Laptop => &self.laptop_tampered,
            MachineId::Space => &self.space_tampered,
        };
        let dropped = match machine {
            MachineId::Laptop => &self.laptop_dropped_base,
            MachineId::Space => &self.space_dropped_base,
        };

        let verdict = verify_range(
            origin_recs,
            &head_recs,
            &corrupt_files,
            &st.tree_files,
            fault,
        );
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

        if matches!(
            eval_run_status(&head_recs, "r1"),
            RunStatus::NeedsReconcile { .. }
        ) {
            events.run_needs_reconcile = 1;
        }

        let evaluated = eval_dag(&head_recs, &st.tree_files);
        for ev in evaluated.values() {
            for (_, ps) in &ev.pin_statuses {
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
        let _impact = compute_impact(
            &changed,
            Boundary::Mutate,
            &evaluated,
            &self.origin.base_obligations,
            &st.head_obligations,
        );
        self.check_gate_invariant(machine, &changed, &head_recs, &evaluated, fault, events)?;

        for budget in [120usize, 260, 1024] {
            let pkt = project_packet(&evaluated, budget, fault);
            events.packet_checked = 1;
            if pkt.total_bytes > budget {
                return Err(format!(
                    "O3 violation on {machine:?}: packet exceeded budget ({} > {budget})",
                    pkt.total_bytes
                ));
            }
        }
        Ok(())
    }

    fn check_gate_invariant(
        &self,
        machine: MachineId,
        changed: &BTreeSet<String>,
        head_recs: &[PlaneARecord],
        evaluated: &BTreeMap<String, EvaluatedRecord>,
        fault: FaultMode,
        events: &mut StepEvents,
    ) -> Result<(), String> {
        let st = self.clone_ref(machine);
        match admit_boundary(
            changed,
            Boundary::Mutate,
            &self.origin.base_obligations,
            &st.head_obligations,
            evaluated,
            &st.tree_files,
            fault,
        ) {
            GateAdmission::Allow { .. } => {
                events.gate_allowed = 1;
                let loosened =
                    detect_loosened_gates(&self.origin.base_obligations, &st.head_obligations);
                if !loosened.is_empty() {
                    return Err(format!(
                        "O2 violation on {machine:?}: gate admitted despite loosened base gates {loosened:?}"
                    ));
                }
                for ev in evaluated.values() {
                    for (pin, st_pin) in &ev.pin_statuses {
                        if pin.path == "src/lib.rs"
                            && (matches!(st_pin, PinStatus::Stale | PinStatus::Gone)
                                || ev.standing == Standing::No)
                        {
                            return Err(format!(
                                "O2 violation on {machine:?}: gate admitted despite bad pin/standing on src/lib.rs"
                            ));
                        }
                    }
                }
                let expected = compute_mounted_digest(
                    &st.tree_files,
                    &self.origin.base_obligations[0].mount_paths,
                )
                .to_hex();
                let genuine = head_recs.iter().any(|r| {
                    r.kind == RecordKind::Evidence
                        && compute_record_id(r).to_hex() == r.id
                        && r.gate_receipt.as_ref().is_some_and(|gr| {
                            gr.gate_id == "unit"
                                && gr.exit_zero
                                && gr.negative_control_refused
                                && gr.mounted_digest == expected
                        })
                });
                if !genuine {
                    return Err(format!(
                        "O2 violation on {machine:?}: gate admitted without genuine live-digest non-vacuous receipt"
                    ));
                }
            }
            GateAdmission::Refuse { .. } => {
                events.gate_refused = 1;
            }
        }
        Ok(())
    }
}
