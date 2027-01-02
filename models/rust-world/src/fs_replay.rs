//! Real Git + Linux filesystem sandbox replay (`W2`) and disk-observed
//! `froe --facts` JSONL emission (`W8`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;
use tempfile::TempDir;

use crate::model::{
    Boundary, FaultMode, GateAdmission, GateReceiptData, Obligation, PinStatus, PlaneARecord,
    RecordKind, RunEventData, RunOp, RunStatus, SlicePin, admit_boundary, compute_impact,
    compute_mounted_digest, eval_dag, eval_run_status, project_packet, verify_range,
};

/// One `froe --facts` observed fact record (`froe` wire format).
#[derive(Debug, Clone, Serialize)]
pub struct FroeObservedFact {
    pub verb: String,
    pub observed_writes: Vec<String>,
    pub observed_atomic_groups: Vec<Vec<String>>,
    pub evidence: String,
}

/// Real filesystem wrapper that records exact durable stores written by each verb (`W8`).
#[derive(Debug, Default)]
pub struct ObservedFsLedger {
    writes_by_verb: BTreeMap<String, BTreeSet<String>>,
    atomic_groups_by_verb: BTreeMap<String, Vec<Vec<String>>>,
}

impl ObservedFsLedger {
    fn record_store_write(&mut self, verb: &str, store_entity: &str) {
        self.writes_by_verb
            .entry(String::from(verb))
            .or_default()
            .insert(String::from(store_entity));
        self.atomic_groups_by_verb
            .entry(String::from(verb))
            .or_default()
            .push(vec![String::from(store_entity)]);
    }

    fn record_readonly_verb(&mut self, verb: &str) {
        self.writes_by_verb.entry(String::from(verb)).or_default();
    }

    /// Initialize `.tally/records` on disk (`init`).
    pub fn verb_init(&mut self, repo: &Path) -> Result<(), String> {
        let dir = repo.join(".tally").join("records");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        self.record_store_write("init", "plane_a_records");
        Ok(())
    }

    /// Atomically write a content-addressed Plane-A record via `.tmp` -> `sync_all` -> `rename`.
    pub fn verb_write_record(
        &mut self,
        verb: &str,
        repo: &Path,
        rec: &PlaneARecord,
    ) -> Result<PathBuf, String> {
        let dir = repo.join(".tally").join("records");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;

        let tmp_path = dir.join(format!(".tmp-{}-{}.json", rec.id, rec.created_seq));
        let final_path = dir.join(format!("{}.json", rec.id));
        let json = serde_json::to_string_pretty(rec).map_err(|e| e.to_string())?;

        {
            let mut f = File::create(&tmp_path).map_err(|e| e.to_string())?;
            f.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
            f.sync_all().map_err(|e| e.to_string())?;
        }
        fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;
        self.record_store_write(verb, "plane_a_records");
        Ok(final_path)
    }

    /// Read all `.tally/records/*.json` files (strictly ignoring `.tmp-*` crash debris),
    /// returning both valid records and any corrupt/truncated final filenames (AS2).
    pub fn read_records_and_corrupt(
        &mut self,
        verb: &str,
        repo: &Path,
    ) -> Result<(Vec<PlaneARecord>, Vec<String>), String> {
        self.record_readonly_verb(verb);
        let dir = repo.join(".tally").join("records");
        if !dir.exists() {
            return Ok((Vec::new(), Vec::new()));
        }
        let mut records = Vec::new();
        let mut corrupt = Vec::new();
        let mut entries: Vec<PathBuf> = fs::read_dir(&dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok().map(|d| d.path()))
            .collect();
        entries.sort();

        for path in entries {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let is_json = path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
            if name.starts_with(".tmp-") || !is_json {
                continue;
            }
            let text = fs::read_to_string(&path).map_err(|e| e.to_string())?;
            match serde_json::from_str::<PlaneARecord>(&text) {
                Ok(rec) => records.push(rec),
                Err(_) => corrupt.push(String::from(name)),
            }
        }
        Ok((records, corrupt))
    }

    /// Export disk-observed facts as streaming JSONL for `froe check froe.toml --facts <path>`.
    pub fn to_froe_facts_jsonl(&self) -> Result<String, String> {
        let mut lines = Vec::new();
        for (verb, writes) in &self.writes_by_verb {
            let mut groups = self
                .atomic_groups_by_verb
                .get(verb)
                .cloned()
                .unwrap_or_default();
            groups.sort();
            groups.dedup();
            let fact = FroeObservedFact {
                verb: verb.clone(),
                observed_writes: writes.iter().cloned().collect(),
                observed_atomic_groups: groups,
                evidence: String::from(
                    "fs-replay:models/rust-world/src/fs_replay.rs:run_real_git_multi_machine_replay",
                ),
            };
            lines.push(serde_json::to_string(&fact).map_err(|e| e.to_string())?);
        }
        Ok(lines.join("\n") + "\n")
    }
}

/// Summary of the real Git + Linux FS multi-machine replay.
#[derive(Debug, Clone)]
pub struct ReplayOutcome {
    pub merged_record_count: usize,
    pub fresh_space_packet_records: usize,
    pub verified_checks: BTreeSet<&'static str>,
    pub facts_jsonl: String,
}

fn run_git(cwd: &Path, args: &[&str]) -> Result<(), String> {
    let out = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .env("GIT_AUTHOR_NAME", "Tally Test")
        .env("GIT_AUTHOR_EMAIL", "tally@example.test")
        .env("GIT_COMMITTER_NAME", "Tally Test")
        .env("GIT_COMMITTER_EMAIL", "tally@example.test")
        .output()
        .map_err(|e| format!("failed to spawn git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "git {:?} failed: stdout={} stderr={}",
            args,
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        ));
    }
    Ok(())
}

/// End-to-end real Git + Linux FS multi-machine replay (`W2` + `W8`).
pub fn run_real_git_multi_machine_replay() -> Result<ReplayOutcome, String> {
    let sandbox = TempDir::new().map_err(|e| e.to_string())?;
    let origin = sandbox.path().join("origin.git");
    let laptop = sandbox.path().join("laptop");
    let space1 = sandbox.path().join("space_1");
    let space2 = sandbox.path().join("space_2");

    fs::create_dir_all(&origin).map_err(|e| e.to_string())?;
    run_git(&origin, &["init", "--bare"])?;

    let mut obs = ObservedFsLedger::default();
    let (claim1, run_start, obligations) =
        seed_laptop_initial_ledger(sandbox.path(), &origin, &laptop, &mut obs)?;
    let (space_ckpt, laptop_close) = run_concurrent_space_and_laptop_merge(
        sandbox.path(),
        &origin,
        &laptop,
        &space1,
        &run_start.id,
        &mut obs,
    )?;

    fs::remove_dir_all(&space1).map_err(|e| e.to_string())?;
    assert!(!space1.exists());
    run_git(
        sandbox.path(),
        &["clone", origin.to_str().unwrap_or(""), "space_2"],
    )?;

    verify_fresh_space_handover(
        &laptop,
        &space2,
        &claim1.id,
        &space_ckpt.id,
        &laptop_close.id,
        &obligations,
        &mut obs,
    )
}

fn seed_laptop_initial_ledger(
    root: &Path,
    origin: &Path,
    laptop: &Path,
    obs: &mut ObservedFsLedger,
) -> Result<(PlaneARecord, PlaneARecord, Vec<Obligation>), String> {
    run_git(root, &["clone", origin.to_str().unwrap_or(""), "laptop"])?;
    run_git(laptop, &["checkout", "-B", "main"])?;
    fs::create_dir_all(laptop.join("src")).map_err(|e| e.to_string())?;
    let src_bytes = b"pub fn answer() -> u32 { 42 }\n";
    fs::write(laptop.join("src/lib.rs"), src_bytes).map_err(|e| e.to_string())?;

    obs.verb_init(laptop)?;
    let pin = SlicePin::from_live("src/lib.rs", src_bytes, 0, 29)?;
    let claim1 = PlaneARecord::build(
        RecordKind::Claim,
        "answer returns 42",
        "verified on laptop",
        vec![],
        vec![pin],
        1,
    );
    obs.verb_write_record("record", laptop, &claim1)?;

    let run_start = PlaneARecord::build(
        RecordKind::Run,
        "run:start:run-1",
        "",
        vec![claim1.id.clone()],
        vec![],
        2,
    )
    .with_run_event(RunEventData {
        run_id: String::from("run-1"),
        op: RunOp::Start,
    });
    obs.verb_write_record("run", laptop, &run_start)?;

    let mut tree = BTreeMap::new();
    tree.insert(String::from("src/lib.rs"), src_bytes.to_vec());
    let mut mounts = BTreeSet::new();
    mounts.insert(String::from("src/lib.rs"));
    let obligations = vec![Obligation {
        id: String::from("unit"),
        boundary: Boundary::Mutate,
        mount_paths: mounts.clone(),
        requires_negative_control: true,
    }];
    let digest = compute_mounted_digest(&tree, &mounts).to_hex();
    let gate_ev = PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 3)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("unit"),
            mounted_digest: digest,
            exit_zero: true,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    obs.verb_write_record("gate", laptop, &gate_ev)?;

    run_git(laptop, &["add", "."])?;
    run_git(laptop, &["commit", "-m", "laptop: initial ledger"])?;
    run_git(laptop, &["push", "-u", "origin", "main"])?;
    Ok((claim1, run_start, obligations))
}

fn run_concurrent_space_and_laptop_merge(
    root: &Path,
    origin: &Path,
    laptop: &Path,
    space1: &Path,
    run_start_id: &str,
    obs: &mut ObservedFsLedger,
) -> Result<(PlaneARecord, PlaneARecord), String> {
    run_git(root, &["clone", origin.to_str().unwrap_or(""), "space_1"])?;
    let space_ckpt = PlaneARecord::build(
        RecordKind::Run,
        "run:checkpoint:run-1",
        "space_1 checkpoint before vanish",
        vec![String::from(run_start_id)],
        vec![],
        4,
    )
    .with_run_event(RunEventData {
        run_id: String::from("run-1"),
        op: RunOp::Checkpoint,
    });
    obs.verb_write_record("run", space1, &space_ckpt)?;
    fs::write(
        space1.join(".tally/records/.tmp-sigkill-999.json"),
        b"{\"partial_corrupt",
    )
    .map_err(|e| e.to_string())?;
    run_git(
        space1,
        &["add", &format!(".tally/records/{}.json", space_ckpt.id)],
    )?;
    run_git(space1, &["commit", "-m", "space_1: concurrent checkpoint"])?;
    run_git(space1, &["push", "origin", "main"])?;

    let laptop_close = PlaneARecord::build(
        RecordKind::Run,
        "run:close:run-1",
        "laptop closed run-1 concurrently",
        vec![String::from(run_start_id)],
        vec![],
        5,
    )
    .with_run_event(RunEventData {
        run_id: String::from("run-1"),
        op: RunOp::Close,
    });
    obs.verb_write_record("run", laptop, &laptop_close)?;
    run_git(laptop, &["add", ".tally/records"])?;
    run_git(laptop, &["commit", "-m", "laptop: concurrent close"])?;
    run_git(
        laptop,
        &["pull", "--no-rebase", "--no-edit", "origin", "main"],
    )?;
    run_git(laptop, &["push", "origin", "main"])?;
    Ok((space_ckpt, laptop_close))
}

fn verify_fresh_space_handover(
    laptop: &Path,
    space2: &Path,
    claim1_id: &str,
    space_ckpt_id: &str,
    laptop_close_id: &str,
    obligations: &[Obligation],
    obs: &mut ObservedFsLedger,
) -> Result<ReplayOutcome, String> {
    let (found_recs, c_find) = obs.read_records_and_corrupt("find", space2)?;
    let (stale_recs, _) = obs.read_records_and_corrupt("stale", space2)?;
    let (impact_recs, _) = obs.read_records_and_corrupt("impact", space2)?;
    let (packet_recs, _) = obs.read_records_and_corrupt("packet", space2)?;
    let (verify_recs, c_verify) = obs.read_records_and_corrupt("verify", space2)?;
    let (laptop_recs, _) = obs.read_records_and_corrupt("find", laptop)?;
    assert!(c_find.is_empty() && c_verify.is_empty());
    assert_eq!(found_recs.len(), 5);
    assert_eq!(stale_recs.len(), 5);

    let mut checks: BTreeSet<&'static str> = BTreeSet::new();
    let status_laptop = eval_run_status(&laptop_recs, "run-1");
    let status_space2 = eval_run_status(&found_recs, "run-1");
    assert_eq!(status_laptop, status_space2);
    if matches!(
        &status_space2,
        RunStatus::NeedsReconcile {
            concurrent_checkpoints
        } if concurrent_checkpoints.contains(space_ckpt_id)
    ) {
        checks.insert("concurrent_run_needs_reconcile");
    }

    let mut reconciled = found_recs.clone();
    reconciled.push(
        PlaneARecord::build(
            RecordKind::Run,
            "run:close:run-1-reconciled",
            "",
            vec![String::from(space_ckpt_id), String::from(laptop_close_id)],
            vec![],
            6,
        )
        .with_run_event(RunEventData {
            run_id: String::from("run-1"),
            op: RunOp::Close,
        }),
    );
    if eval_run_status(&reconciled, "run-1") == RunStatus::Closed {
        checks.insert("reconciled_run_closed");
    }

    let mut live_tree_s2 = BTreeMap::new();
    let bytes = fs::read(space2.join("src/lib.rs")).map_err(|e| e.to_string())?;
    live_tree_s2.insert(String::from("src/lib.rs"), bytes);

    let eval_s2 = eval_dag(&impact_recs, &live_tree_s2);
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/lib.rs"));
    let imp = compute_impact(
        &changed,
        Boundary::Mutate,
        &eval_s2,
        obligations,
        obligations,
    );
    assert!(imp.affected_records.contains(claim1_id));
    assert_eq!(imp.owed_gates, vec![String::from("unit")]);

    let adm_ok = admit_boundary(
        &changed,
        Boundary::Mutate,
        obligations,
        obligations,
        &eval_s2,
        &live_tree_s2,
        FaultMode::None,
    );
    assert!(matches!(adm_ok, GateAdmission::Allow { .. }));
    assert!(verify_range(&[], &verify_recs, &[], &live_tree_s2, FaultMode::None).ok);

    let eval_pkt = eval_dag(&packet_recs, &live_tree_s2);
    let pkt = project_packet(&eval_pkt, 8192, FaultMode::None);
    assert!(pkt.total_bytes <= 8192);
    assert_eq!(pkt.record_ids.len(), 5);

    run_hostile_space2_checks(
        space2,
        claim1_id,
        &verify_recs,
        &live_tree_s2,
        obligations,
        obs,
        &mut checks,
    )?;

    Ok(ReplayOutcome {
        merged_record_count: found_recs.len(),
        fresh_space_packet_records: pkt.record_ids.len(),
        verified_checks: checks,
        facts_jsonl: obs.to_froe_facts_jsonl()?,
    })
}

fn run_hostile_space2_checks(
    space2: &Path,
    claim1_id: &str,
    verify_recs: &[PlaneARecord],
    live_tree_s2: &BTreeMap<String, Vec<u8>>,
    obligations: &[Obligation],
    obs: &mut ObservedFsLedger,
    checks: &mut BTreeSet<&'static str>,
) -> Result<(), String> {
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/lib.rs"));
    let eval_s2 = eval_dag(verify_recs, live_tree_s2);

    if matches!(
        admit_boundary(
            &changed,
            Boundary::Mutate,
            obligations,
            &[],
            &eval_s2,
            live_tree_s2,
            FaultMode::None,
        ),
        GateAdmission::Refuse { loosened_gates, .. } if !loosened_gates.is_empty()
    ) {
        checks.insert("loosened_base_gate_refused");
    }

    let corrupt_path = space2.join(".tally/records/deadbeef.json");
    fs::write(&corrupt_path, b"{\"half_written").map_err(|e| e.to_string())?;
    let (recs_c, corrupt_list) = obs.read_records_and_corrupt("verify", space2)?;
    if !verify_range(&[], &recs_c, &corrupt_list, live_tree_s2, FaultMode::None).ok {
        checks.insert("corrupt_final_file_detected");
    }
    fs::remove_file(&corrupt_path).map_err(|e| e.to_string())?;

    let mut tampered = verify_recs.to_vec();
    tampered[0].summary.push_str("_TAMPERED");
    if !verify_range(&[], &tampered, &[], live_tree_s2, FaultMode::None).ok {
        checks.insert("tamper_detected");
    }

    let mut edited_tree = BTreeMap::new();
    edited_tree.insert(
        String::from("src/lib.rs"),
        b"pub fn answer() -> u32 { 00 }\n".to_vec(),
    );
    let eval_edited = eval_dag(verify_recs, &edited_tree);
    assert_eq!(eval_edited[claim1_id].pin_statuses[0].1, PinStatus::Stale);
    if matches!(
        admit_boundary(
            &changed,
            Boundary::Mutate,
            obligations,
            obligations,
            &eval_edited,
            &edited_tree,
            FaultMode::None,
        ),
        GateAdmission::Refuse { .. }
    ) {
        checks.insert("stale_pin_refused_gate");
    }
    Ok(())
}
