//! Real Git + Linux filesystem sandbox replay (`W2`), `TracedFs` real-path `froe --facts`
//! derivation (`#50`), `fsync(dir)` durability (`#49`), invalid-UTF-8 tolerance + `verify --repair`
//! (`#40`), and 300-sequence differential verification of `MemWorld` against real `git` (`#47`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;
use tempfile::TempDir;

use crate::mem_world::{GitOpOutcome, MachineId, MemWorld, WorldAction, default_unit_obligation};
use crate::model::{
    Boundary, CommitSnapshot, FaultMode, GateAdmission, GateCheckInput, GateReceiptData,
    Obligation, PinStatus, PlaneARecord, RecordKind, RunEventData, RunOp, RunStatus, SlicePin,
    StoredRecord, admit_boundary, compute_impact, compute_mounted_digest, eval_dag,
    eval_run_status, is_record_authentic, obligation_digest, project_packet, verify_range,
};

/// One `froe --facts` observed fact record (`froe` wire format).
#[derive(Debug, Clone, Serialize)]
pub struct FroeObservedFact {
    pub verb: String,
    pub observed_writes: Vec<String>,
    pub observed_atomic_groups: Vec<Vec<String>>,
    pub evidence: String,
}

/// Real OS-path tracing filesystem wrapper (`#50`): intercepts every actual `PathBuf` touched
/// during each verb (including crashed/refused runs) and derives `froe --facts` purely from
/// observed OS paths rather than hand-written labels!
#[derive(Debug, Default)]
pub struct TracedFs {
    active_verb: String,
    repo_roots: Vec<PathBuf>,
    /// Observed canonical store/path targets written per verb (derived strictly from real OS paths!).
    observed_writes: BTreeMap<String, BTreeSet<String>>,
    observed_atomic_groups: BTreeMap<String, Vec<Vec<String>>>,
    /// Optional planted side-write hook used by the `#50` negative control test!
    planted_extra_write: Option<PathBuf>,
}

impl TracedFs {
    pub fn register_repo(&mut self, repo: &Path) {
        self.repo_roots.push(repo.to_path_buf());
    }

    pub fn set_planted_extra_write(&mut self, path: PathBuf) {
        self.planted_extra_write = Some(path);
    }

    pub fn begin_verb(&mut self, verb: &str) {
        self.active_verb = String::from(verb);
        self.observed_writes
            .entry(self.active_verb.clone())
            .or_default();
    }

    /// Map a real OS `Path` to its durable store entity ONLY if it is strictly inside
    /// `<registered_repo>/.tally/records`; EVERY other path (`.git/...`, outside repo, etc.) is
    /// recorded verbatim so `froe check --facts` immediately catches undeclared writes (`#50`)!
    fn classify_real_path(&self, path: &Path) -> String {
        for root in &self.repo_roots {
            if let Ok(rel) = path.strip_prefix(root) {
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                if rel_str == ".tally/records" || rel_str.starts_with(".tally/records/") {
                    return String::from("plane_a_records");
                }
                return rel_str;
            }
        }
        path.to_string_lossy().into_owned()
    }

    fn record_path_write(&mut self, path: &Path) {
        let entity = self.classify_real_path(path);
        let verb = self.active_verb.clone();
        self.observed_writes
            .entry(verb.clone())
            .or_default()
            .insert(entity.clone());
        self.observed_atomic_groups
            .entry(verb)
            .or_default()
            .push(vec![entity]);
    }

    pub fn create_dir_all(&mut self, path: &Path) -> Result<(), String> {
        fs::create_dir_all(path).map_err(|e| e.to_string())?;
        self.record_path_write(path);
        Ok(())
    }

    pub fn write_atomic_with_dir_fsync(
        &mut self,
        dir: &Path,
        tmp_name: &str,
        final_name: &str,
        bytes: &[u8],
    ) -> Result<PathBuf, String> {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let tmp_path = dir.join(tmp_name);
        let final_path = dir.join(final_name);

        {
            let mut f = File::create(&tmp_path).map_err(|e| e.to_string())?;
            f.write_all(bytes).map_err(|e| e.to_string())?;
            f.sync_all().map_err(|e| e.to_string())?;
        }
        fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;
        // Sync directory before returning Ok so AS2 durability holds across power loss (`#49`)!
        let dir_fd = File::open(dir).map_err(|e| e.to_string())?;
        dir_fd.sync_all().map_err(|e| e.to_string())?;

        let mut group = BTreeSet::new();
        group.insert(self.classify_real_path(&tmp_path));
        group.insert(self.classify_real_path(&final_path));

        if let Some(extra) = self.planted_extra_write.clone() {
            if let Some(parent) = extra.parent() {
                let _ = fs::create_dir_all(parent);
            }
            let _ = fs::write(&extra, b"planted-side-store");
            group.insert(self.classify_real_path(&extra));
        }

        let verb = self.active_verb.clone();
        let entry = self.observed_writes.entry(verb.clone()).or_default();
        for g in &group {
            entry.insert(g.clone());
        }
        self.observed_atomic_groups
            .entry(verb)
            .or_default()
            .push(group.into_iter().collect());
        Ok(final_path)
    }

    pub fn remove_file(&mut self, path: &Path) -> Result<(), String> {
        fs::remove_file(path).map_err(|e| e.to_string())?;
        // `#49`: fsync parent directory after unlink so removal is durable across power loss!
        if let Some(parent) = path.parent() {
            let dir_fd = File::open(parent).map_err(|e| e.to_string())?;
            dir_fd.sync_all().map_err(|e| e.to_string())?;
        }
        self.record_path_write(path);
        Ok(())
    }

    /// Initialize `.tally/records` + `.tally/records/.gitignore` (ignoring `.tmp-*`, `#60`),
    /// syncing `.tally/records`, `.tally`, AND `repo` root (`#49`), and snapshotting the entire
    /// repo before/after so any undeclared side-store write is captured (`#52`).
    pub fn verb_init(&mut self, repo: &Path) -> Result<(), String> {
        self.begin_verb("init");
        let before = snapshot_repo_tree(repo);
        let tally_dir = repo.join(".tally");
        let dir = tally_dir.join("records");
        self.create_dir_all(&dir)?;
        self.write_atomic_with_dir_fsync(&dir, ".tmp-gitignore", ".gitignore", b".tmp-*\n")?;
        // `#49`: fsync `.tally` and repository root after creating directories!
        for d in [&tally_dir, repo] {
            let fd = File::open(d).map_err(|e| e.to_string())?;
            fd.sync_all().map_err(|e| e.to_string())?;
        }
        self.record_disk_diff(repo, &before);
        Ok(())
    }

    /// Execute a real gate subprocess (`#63` item 3) and write a content-addressed gate receipt
    /// capturing the actual subprocess `exit_zero = status.success()`.
    pub fn verb_gate_run_cmd(
        &mut self,
        repo: &Path,
        ob: &Obligation,
        tree_files: &BTreeMap<String, Vec<u8>>,
        neg_ctrl_refused: bool,
        seq: u64,
    ) -> Result<PlaneARecord, String> {
        let Some((prog, args)) = ob.command.split_first() else {
            return Err(String::from("gate command must not be empty"));
        };
        let status = Command::new(prog)
            .current_dir(repo)
            .args(args)
            .status()
            .map_err(|e| format!("failed to run gate process {prog}: {e}"))?;
        let receipt = GateReceiptData {
            gate_id: ob.id.clone(),
            obligation_digest: obligation_digest(ob).to_hex(),
            mounted_digest: compute_mounted_digest(tree_files, &ob.mount_globs).to_hex(),
            exit_zero: status.success(),
            negative_control_refused: neg_ctrl_refused,
            unsigned_hermetic_claim: false,
        };
        let rec = PlaneARecord::build(
            RecordKind::Evidence,
            format!("gate:{}", ob.id),
            "",
            vec![],
            vec![],
            seq,
        )
        .with_gate_receipt(receipt);
        self.verb_write_record("gate", repo, &rec)?;
        Ok(rec)
    }

    /// Write a content-addressed Plane-A record atomically (`create -> write -> fsync -> rename -> dir fsync`),
    /// snapshotting the entire repo before/after so even raw `fs::write` bypassing `TracedFs` is caught (`#52`).
    pub fn verb_write_record(
        &mut self,
        verb: &str,
        repo: &Path,
        rec: &PlaneARecord,
    ) -> Result<PathBuf, String> {
        self.begin_verb(verb);
        let before = snapshot_repo_tree(repo);
        let dir = repo.join(".tally").join("records");
        let tmp_name = format!(".tmp-{}-{}.json", rec.id, rec.created_seq);
        let final_name = format!("{}.json", rec.id);
        let json = serde_json::to_string_pretty(rec).map_err(|e| e.to_string())?;
        let res = self.write_atomic_with_dir_fsync(&dir, &tmp_name, &final_name, json.as_bytes());
        self.record_disk_diff(repo, &before);
        res
    }

    fn record_disk_diff(&mut self, repo: &Path, before: &BTreeMap<PathBuf, Vec<u8>>) {
        let after = snapshot_repo_tree(repo);
        let mut diff_entities = BTreeSet::new();
        for (path, bytes) in &after {
            if before.get(path) != Some(bytes) {
                diff_entities.insert(self.classify_real_path(path));
            }
        }
        if !diff_entities.is_empty() {
            let verb = self.active_verb.clone();
            let entry = self.observed_writes.entry(verb.clone()).or_default();
            for e in &diff_entities {
                entry.insert(e.clone());
            }
            if diff_entities.len() > 1 {
                self.observed_atomic_groups
                    .entry(verb)
                    .or_default()
                    .push(diff_entities.into_iter().collect());
            }
        }
    }

    /// Read all `.tally/records/*.json` files tolerating invalid UTF-8 and truncated JSON (`#40`),
    /// ignoring `.tmp-*` crash debris.
    pub fn read_records_and_corrupt(
        &mut self,
        verb: &str,
        repo: &Path,
    ) -> Result<(Vec<StoredRecord>, Vec<String>), String> {
        self.begin_verb(verb);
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
            if name.starts_with(".tmp-") || name == ".gitignore" || name == ".gitkeep" {
                continue;
            }
            if name.starts_with(".quarantine-") {
                corrupt.push(String::from(name));
                continue;
            }
            let is_json = path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
            if !is_json {
                continue;
            }
            // `#57`: a directory named `<id>.json` inside `.tally/records/` MUST be isolated as a
            // corrupt entry rather than failing the whole store read with `Is a directory`!
            if path.is_dir() {
                corrupt.push(String::from(name));
                continue;
            }
            let raw_bytes = fs::read(&path).map_err(|e| e.to_string())?;
            let Ok(text) = std::str::from_utf8(&raw_bytes) else {
                corrupt.push(String::from(name));
                continue;
            };
            match serde_json::from_str::<PlaneARecord>(text) {
                Ok(record) => records.push(StoredRecord {
                    filename: String::from(name),
                    record,
                }),
                Err(_) => corrupt.push(String::from(name)),
            }
        }
        Ok((records, corrupt))
    }

    /// Walk local Git ancestor history from `HEAD` to find the latest CLEAN authentic bytes for
    /// `.tally/records/<name>` (`#55`: never copies corrupt bytes from `HEAD`!).
    fn find_clean_git_ancestor_bytes(repo: &Path, name: &str) -> Result<Option<Vec<u8>>, String> {
        let rev_out = Command::new("git")
            .current_dir(repo)
            .args(["rev-list", "HEAD"])
            .output()
            .map_err(|e| e.to_string())?;
        if !rev_out.status.success() {
            return Ok(None);
        }
        let revs = String::from_utf8_lossy(&rev_out.stdout);
        for sha in revs.lines() {
            let spec = format!("{sha}:.tally/records/{name}");
            let show = Command::new("git")
                .current_dir(repo)
                .args(["show", &spec])
                .output()
                .map_err(|e| e.to_string())?;
            if show.status.success()
                && let Ok(text) = std::str::from_utf8(&show.stdout)
                && let Ok(record) = serde_json::from_str::<PlaneARecord>(text)
                && is_record_authentic(&StoredRecord {
                    filename: String::from(name),
                    record,
                })
            {
                return Ok(Some(show.stdout));
            }
        }
        Ok(None)
    }

    /// `verify --repair` (`#40`, `#55`, `#57`):
    /// - Removes `.tmp-*` debris (with `fsync(dir)`).
    /// - Restores damaged OR deleted committed `.tally/records/<id>.json` files from the latest
    ///   clean ancestor commit in local Git history (`HEAD`, `HEAD~1`, ...).
    /// - Quarantines uncommitted corrupt files OR unexpected directories named `<id>.json` into
    ///   `.tally/records/.quarantine-<name>` (with `fsync(dir)`) so real losses remain visible!
    pub fn verb_verify_repair(&mut self, repo: &Path) -> Result<usize, String> {
        self.begin_verb("verify");
        let before = snapshot_repo_tree(repo);
        let dir = repo.join(".tally").join("records");
        if !dir.exists() {
            return Ok(0);
        }
        let mut repaired = 0usize;
        let mut entries: Vec<PathBuf> = fs::read_dir(&dir)
            .map_err(|e| e.to_string())?
            .filter_map(|e| e.ok().map(|d| d.path()))
            .collect();
        entries.sort();

        for path in entries {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if name.starts_with(".tmp-") {
                self.remove_file(&path)?;
                repaired += 1;
                continue;
            }
            if name.starts_with(".quarantine-") {
                continue;
            }
            let is_json = path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
            if !is_json {
                continue;
            }
            let is_dir = path.is_dir();
            let valid = !is_dir
                && fs::read(&path)
                    .ok()
                    .and_then(|b| String::from_utf8(b).ok())
                    .and_then(|t| serde_json::from_str::<PlaneARecord>(&t).ok())
                    .is_some_and(|record| {
                        is_record_authentic(&StoredRecord {
                            filename: String::from(name),
                            record,
                        })
                    });
            if !valid {
                if !is_dir
                    && let Some(clean_bytes) = Self::find_clean_git_ancestor_bytes(repo, name)?
                {
                    self.write_atomic_with_dir_fsync(
                        &dir,
                        &format!(".tmp-repair-{name}"),
                        name,
                        &clean_bytes,
                    )?;
                } else {
                    let qpath = dir.join(format!(".quarantine-{name}"));
                    fs::rename(&path, &qpath).map_err(|e| e.to_string())?;
                    let dir_fd = File::open(&dir).map_err(|e| e.to_string())?;
                    dir_fd.sync_all().map_err(|e| e.to_string())?;
                    self.record_path_write(&qpath);
                }
                repaired += 1;
            }
        }

        // Restore any committed `.tally/records/*.json` deleted on disk from local Git `HEAD` (`#55`).
        let ls_out = Command::new("git")
            .current_dir(repo)
            .args(["ls-tree", "--name-only", "HEAD", ".tally/records/"])
            .output()
            .map_err(|e| e.to_string())?;
        if ls_out.status.success() {
            for rel in String::from_utf8_lossy(&ls_out.stdout).lines() {
                if let Some(name) = Path::new(rel).file_name().and_then(|n| n.to_str())
                    && Path::new(name)
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
                    && !dir.join(name).exists()
                    && let Some(clean_bytes) = Self::find_clean_git_ancestor_bytes(repo, name)?
                {
                    self.write_atomic_with_dir_fsync(
                        &dir,
                        &format!(".tmp-repair-{name}"),
                        name,
                        &clean_bytes,
                    )?;
                    repaired += 1;
                }
            }
        }
        self.record_disk_diff(repo, &before);
        Ok(repaired)
    }

    /// Export real OS-path-derived facts as streaming JSONL for `froe check --facts` (`#50`).
    pub fn to_froe_facts_jsonl(&self) -> Result<String, String> {
        let mut lines = Vec::new();
        for (verb, writes) in &self.observed_writes {
            let mut groups = self
                .observed_atomic_groups
                .get(verb)
                .cloned()
                .unwrap_or_default();
            groups.sort();
            groups.dedup();
            let fact = FroeObservedFact {
                verb: verb.clone(),
                observed_writes: writes.iter().cloned().collect(),
                observed_atomic_groups: groups,
                evidence: String::from("traced-fs:models/rust-world/src/fs_replay.rs:TracedFs"),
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

fn run_git_status(cwd: &Path, args: &[&str]) -> Result<bool, String> {
    let out = Command::new("git")
        .current_dir(cwd)
        .args(args)
        .env("GIT_AUTHOR_NAME", "Tally Test")
        .env("GIT_AUTHOR_EMAIL", "tally@example.test")
        .env("GIT_COMMITTER_NAME", "Tally Test")
        .env("GIT_COMMITTER_EMAIL", "tally@example.test")
        .output()
        .map_err(|e| format!("failed to spawn git: {e}"))?;
    Ok(out.status.success())
}

fn run_git(cwd: &Path, args: &[&str]) -> Result<(), String> {
    if !run_git_status(cwd, args)? {
        return Err(format!("git {args:?} failed in {}", cwd.display()));
    }
    Ok(())
}

/// End-to-end real Git + Linux FS multi-machine replay (`W2`, `#40`, `#49`, `#50`).
pub fn run_real_git_multi_machine_replay(
    planted_extra_write: Option<PathBuf>,
) -> Result<ReplayOutcome, String> {
    let sandbox = TempDir::new().map_err(|e| e.to_string())?;
    let origin = sandbox.path().join("origin.git");
    let laptop = sandbox.path().join("laptop");
    let space1 = sandbox.path().join("space_1");
    let space2 = sandbox.path().join("space_2");

    fs::create_dir_all(&origin).map_err(|e| e.to_string())?;
    run_git(&origin, &["init", "--bare"])?;

    let mut obs = TracedFs::default();
    obs.register_repo(&laptop);
    obs.register_repo(&space1);
    obs.register_repo(&space2);
    if let Some(extra) = planted_extra_write {
        obs.set_planted_extra_write(extra);
    }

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
    obs: &mut TracedFs,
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
    let ob = default_unit_obligation();
    let digest = compute_mounted_digest(&tree, &ob.mount_globs).to_hex();
    let gate_ev = PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 3)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("unit"),
            obligation_digest: obligation_digest(&ob).to_hex(),
            mounted_digest: digest,
            exit_zero: true,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    obs.verb_write_record("gate", laptop, &gate_ev)?;

    run_git(laptop, &["add", "."])?;
    run_git(laptop, &["commit", "-m", "laptop: initial ledger"])?;
    run_git(laptop, &["push", "-u", "origin", "main"])?;
    Ok((claim1, run_start, vec![ob]))
}

fn run_concurrent_space_and_laptop_merge(
    root: &Path,
    origin: &Path,
    laptop: &Path,
    space1: &Path,
    run_start_id: &str,
    obs: &mut TracedFs,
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

fn verify_reconcile_on_space2(
    laptop_recs: &[PlaneARecord],
    found_recs: &[PlaneARecord],
    space_ckpt_id: &str,
    laptop_close_id: &str,
    checks: &mut BTreeSet<&'static str>,
) {
    let status_laptop = eval_run_status(laptop_recs, "run-1");
    let status_space2 = eval_run_status(found_recs, "run-1");
    assert_eq!(status_laptop, status_space2);
    if matches!(
        &status_space2,
        RunStatus::NeedsReconcile { uncovered_tips } if uncovered_tips.contains(space_ckpt_id)
    ) {
        checks.insert("concurrent_run_needs_reconcile");
    }

    let mut reconciled = found_recs.to_vec();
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
}

fn verify_fresh_space_handover(
    laptop: &Path,
    space2: &Path,
    claim1_id: &str,
    space_ckpt_id: &str,
    laptop_close_id: &str,
    obligations: &[Obligation],
    obs: &mut TracedFs,
) -> Result<ReplayOutcome, String> {
    // Plant `.tmp-*` crash debris directly on `space2` BEFORE reading so any real-reader
    // regression that fails to skip `.tmp-*.json` files fails immediately (`#52`)!
    fs::write(
        space2.join(".tally/records/.tmp-sigkill-reader-check.json"),
        b"{\"truncated_tmp_debris",
    )
    .map_err(|e| e.to_string())?;

    let (found_stored, c_find) = obs.read_records_and_corrupt("find", space2)?;
    let (stale_stored, _) = obs.read_records_and_corrupt("stale", space2)?;
    let (impact_stored, _) = obs.read_records_and_corrupt("impact", space2)?;
    let (packet_stored, _) = obs.read_records_and_corrupt("packet", space2)?;
    let (verify_stored, c_verify) = obs.read_records_and_corrupt("verify", space2)?;
    let (laptop_stored, _) = obs.read_records_and_corrupt("find", laptop)?;
    assert!(
        c_find.is_empty() && c_verify.is_empty(),
        "real reader must ignore .tmp-*.json crash debris, got c_find={c_find:?} c_verify={c_verify:?}"
    );
    assert_eq!(found_stored.len(), 5);
    assert_eq!(stale_stored.len(), 5);
    let _ = fs::remove_file(space2.join(".tally/records/.tmp-sigkill-reader-check.json"));

    let found_recs: Vec<PlaneARecord> = found_stored.iter().map(|s| s.record.clone()).collect();
    let laptop_recs: Vec<PlaneARecord> = laptop_stored.iter().map(|s| s.record.clone()).collect();
    let mut checks: BTreeSet<&'static str> = BTreeSet::new();
    verify_reconcile_on_space2(
        &laptop_recs,
        &found_recs,
        space_ckpt_id,
        laptop_close_id,
        &mut checks,
    );

    let mut live_tree_s2 = BTreeMap::new();
    let bytes = fs::read(space2.join("src/lib.rs")).map_err(|e| e.to_string())?;
    live_tree_s2.insert(String::from("src/lib.rs"), bytes);

    let impact_recs: Vec<PlaneARecord> = impact_stored.iter().map(|s| s.record.clone()).collect();
    let eval_s2 = eval_dag(&impact_recs, &live_tree_s2);
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/lib.rs"));
    let imp = compute_impact(
        &changed,
        Boundary::Mutate,
        &eval_s2,
        obligations,
        obligations,
        &live_tree_s2,
    );
    assert!(imp.affected_records.contains(claim1_id));
    assert_eq!(imp.owed_gates, vec![String::from("unit")]);

    let adm_ok = admit_boundary(&GateCheckInput {
        changed_paths: &changed,
        boundary: Boundary::Mutate,
        base_obligations: obligations,
        head_obligations: obligations,
        acks: &[],
        stored_records: &verify_stored,
        corrupt_final_files: &[],
        tree_files: &live_tree_s2,
        fault: FaultMode::None,
    });
    assert!(matches!(adm_ok, GateAdmission::Allow { .. }));
    // `#54` & `#64`: load the REAL Git merge DAG (`git rev-list --topo-order --reverse --parents HEAD`)
    // AND any per-commit corrupt files, passing both to `verify_range`!
    let (real_dag, dag_corrupt) = load_real_git_commit_dag(space2)?;
    assert!(
        real_dag.iter().any(|c| c.parents.len() >= 2),
        "#54: real Git replay MUST contain an actual 2-parent merge commit"
    );
    assert!(
        dag_corrupt.is_empty(),
        "clean replay must have 0 corrupt historical files, got {dag_corrupt:?}"
    );
    assert!(
        verify_range(&real_dag, &dag_corrupt, &live_tree_s2, FaultMode::None).ok,
        "#54: real Git merge DAG must pass verify_range cleanly!"
    );
    checks.insert("real_git_merge_dag_verified");

    let packet_recs: Vec<PlaneARecord> = packet_stored.iter().map(|s| s.record.clone()).collect();
    let eval_pkt = eval_dag(&packet_recs, &live_tree_s2);
    let pkt = project_packet(&eval_pkt, 8192, FaultMode::None);
    assert!(pkt.total_bytes <= 8192 && pkt.jsonl.len() == pkt.total_bytes);
    assert_eq!(pkt.record_ids.len(), 5);

    run_hostile_space2_checks(
        space2,
        claim1_id,
        &verify_stored,
        &live_tree_s2,
        obligations,
        obs,
        &mut checks,
    )?;

    Ok(ReplayOutcome {
        merged_record_count: found_stored.len(),
        fresh_space_packet_records: pkt.record_ids.len(),
        verified_checks: checks,
        facts_jsonl: obs.to_froe_facts_jsonl()?,
    })
}

fn run_hostile_space2_checks(
    space2: &Path,
    claim1_id: &str,
    verify_stored: &[StoredRecord],
    live_tree_s2: &BTreeMap<String, Vec<u8>>,
    obligations: &[Obligation],
    obs: &mut TracedFs,
    checks: &mut BTreeSet<&'static str>,
) -> Result<(), String> {
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/lib.rs"));

    if matches!(
        admit_boundary(&GateCheckInput {
            changed_paths: &changed,
            boundary: Boundary::Mutate,
            base_obligations: obligations,
            head_obligations: &[],
            acks: &[],
            stored_records: verify_stored,
            corrupt_final_files: &[],
            tree_files: live_tree_s2,
            fault: FaultMode::None,
        }),
        GateAdmission::Refuse { loosened_gates, .. } if !loosened_gates.is_empty()
    ) {
        checks.insert("loosened_base_gate_refused");
    }

    // Hostile AS2 + #40 + #55 check:
    // (a) Corrupt a COMMITTED record on disk with mid-UTF-8 truncation -> isolated, refused,
    //     and cleanly restored from Git history by `verify --repair`!
    let committed_path = space2.join(format!(".tally/records/{claim1_id}.json"));
    fs::write(
        &committed_path,
        b"{\"schema\":\"tally.record.v1\",\"summary\":\"caf\xc3",
    )
    .map_err(|e| e.to_string())?;
    let (recs_c, corrupt_list) = obs.read_records_and_corrupt("verify", space2)?;
    assert_eq!(recs_c.len(), 4, "sibling records must still be read");
    assert_eq!(corrupt_list, vec![format!("{claim1_id}.json")]);
    if !verify_range(
        &[CommitSnapshot::single(recs_c)],
        &corrupt_list,
        live_tree_s2,
        FaultMode::None,
    )
    .ok
    {
        checks.insert("invalid_utf8_isolated_and_refused");
    }

    let repaired_cnt = obs.verb_verify_repair(space2)?;
    assert!(repaired_cnt >= 1);
    let (recs_after, corrupt_after) = obs.read_records_and_corrupt("verify", space2)?;
    if corrupt_after.is_empty()
        && recs_after.len() == 5
        && verify_range(
            &[CommitSnapshot::single(recs_after)],
            &[],
            live_tree_s2,
            FaultMode::None,
        )
        .ok
    {
        checks.insert("repair_restored_green");
    }

    let mut tampered = verify_stored.to_vec();
    tampered[0].record.summary.push_str("_TAMPERED");
    if !verify_range(
        &[CommitSnapshot::single(tampered)],
        &[],
        live_tree_s2,
        FaultMode::None,
    )
    .ok
    {
        checks.insert("tamper_detected");
    }

    let mut edited_tree = BTreeMap::new();
    edited_tree.insert(
        String::from("src/lib.rs"),
        b"pub fn answer() -> u32 { 00 }\n".to_vec(),
    );
    let verify_recs: Vec<PlaneARecord> = verify_stored.iter().map(|s| s.record.clone()).collect();
    let eval_edited = eval_dag(&verify_recs, &edited_tree);
    assert_eq!(eval_edited[claim1_id].pin_statuses[0].1, PinStatus::Stale);
    if matches!(
        admit_boundary(&GateCheckInput {
            changed_paths: &changed,
            boundary: Boundary::Mutate,
            base_obligations: obligations,
            head_obligations: obligations,
            acks: &[],
            stored_records: verify_stored,
            corrupt_final_files: &[],
            tree_files: &edited_tree,
            fault: FaultMode::None,
        }),
        GateAdmission::Refuse { .. }
    ) {
        checks.insert("stale_pin_refused_gate");
    }
    Ok(())
}

/// Differential operation executed identically on BOTH `MemWorld` and real `git` clones (`#47`).
#[derive(Debug, Clone)]
pub enum DiffGitOp {
    AppendClaim(MachineId, u8),
    EditSource(MachineId, u8),
    Push(MachineId),
    Pull(MachineId),
}

/// Run one sequence on BOTH `MemWorld` and real `git` clones, asserting identical outcomes & trees (`#47`).
pub fn check_git_differential_sequence(ops: &[DiffGitOp]) -> Result<(), String> {
    let sandbox = TempDir::new().map_err(|e| e.to_string())?;
    let (laptop, space) = init_diff_git_sandbox(sandbox.path())?;

    let mut world = MemWorld::initial();
    for (step_idx, op) in ops.iter().enumerate() {
        apply_diff_step(&mut world, &laptop, &space, step_idx, op)?;
        compare_diff_clones(&world, &laptop, &space, step_idx)?;
    }
    Ok(())
}

fn init_diff_git_sandbox(root: &Path) -> Result<(PathBuf, PathBuf), String> {
    let origin = root.join("origin.git");
    let laptop = root.join("laptop");
    let space = root.join("space");
    fs::create_dir_all(&origin).map_err(|e| e.to_string())?;
    run_git(&origin, &["init", "--bare"])?;
    run_git(root, &["clone", origin.to_str().unwrap_or(""), "laptop"])?;
    run_git(&laptop, &["checkout", "-B", "main"])?;
    fs::create_dir_all(laptop.join("src")).map_err(|e| e.to_string())?;
    fs::create_dir_all(laptop.join(".tally/records")).map_err(|e| e.to_string())?;
    fs::write(
        laptop.join("src/lib.rs"),
        b"pub fn answer() -> u32 { 42 }\n",
    )
    .map_err(|e| e.to_string())?;
    fs::write(laptop.join(".tally/records/.gitkeep"), b"").map_err(|e| e.to_string())?;
    run_git(&laptop, &["add", "."])?;
    run_git(&laptop, &["commit", "-m", "init"])?;
    run_git(&laptop, &["push", "-u", "origin", "main"])?;
    run_git(root, &["clone", origin.to_str().unwrap_or(""), "space"])?;
    Ok((laptop, space))
}

fn apply_diff_step(
    world: &mut MemWorld,
    laptop: &Path,
    space: &Path,
    step_idx: usize,
    op: &DiffGitOp,
) -> Result<(), String> {
    match *op {
        DiffGitOp::AppendClaim(m, tag) => {
            let seq = world.next_seq;
            let dir = if m == MachineId::Laptop {
                laptop
            } else {
                space
            };
            world.apply(
                WorldAction::AppendClaim {
                    machine: m,
                    summary: format!("diff-{tag}"),
                    pin_path: None,
                    crash: None,
                },
                FaultMode::None,
            );
            let rec = PlaneARecord::build(
                RecordKind::Claim,
                format!("diff-{tag}"),
                "",
                vec![],
                vec![],
                seq,
            );
            let p = dir.join(format!(".tally/records/{}.json", rec.id));
            let json = serde_json::to_string(&rec).map_err(|e| e.to_string())?;
            fs::write(&p, json).map_err(|e| e.to_string())?;
            run_git(dir, &["add", ".tally/records"])?;
            let _ = run_git_status(dir, &["commit", "-m", "append"])?;
        }
        DiffGitOp::EditSource(m, v) => {
            let dir = if m == MachineId::Laptop {
                laptop
            } else {
                space
            };
            let new_bytes =
                format!("pub fn answer() -> u32 {{ {} }}\n", 50 + u32::from(v)).into_bytes();
            world.apply(
                WorldAction::EditSource {
                    machine: m,
                    path: String::from("src/lib.rs"),
                    new_bytes: new_bytes.clone(),
                },
                FaultMode::None,
            );
            fs::write(dir.join("src/lib.rs"), &new_bytes).map_err(|e| e.to_string())?;
            run_git(dir, &["add", "src/lib.rs"])?;
            let _ = run_git_status(dir, &["commit", "-m", "edit"])?;
        }
        DiffGitOp::Push(m) => {
            let dir = if m == MachineId::Laptop {
                laptop
            } else {
                space
            };
            let (_, mem_out) = world.apply_with_git_outcome(WorldAction::Push(m), FaultMode::None);
            let git_ok = run_git_status(dir, &["push", "origin", "main"])?;
            let mem_ok = mem_out != GitOpOutcome::RejectedNonFastForward;
            if git_ok != mem_ok {
                return Err(format!(
                    "step {step_idx} Push({m:?}) mismatch: real_git={git_ok} mem={mem_out:?}"
                ));
            }
        }
        DiffGitOp::Pull(m) => {
            let dir = if m == MachineId::Laptop {
                laptop
            } else {
                space
            };
            let (_, mem_out) = world.apply_with_git_outcome(WorldAction::Pull(m), FaultMode::None);
            let git_ok =
                run_git_status(dir, &["pull", "--no-rebase", "--no-edit", "origin", "main"])?;
            if !git_ok {
                let _ = run_git_status(dir, &["merge", "--abort"]);
            }
            let mem_ok = mem_out != GitOpOutcome::MergeConflict;
            if git_ok != mem_ok {
                return Err(format!(
                    "step {step_idx} Pull({m:?}) mismatch: real_git={git_ok} mem={mem_out:?}"
                ));
            }
        }
    }
    Ok(())
}

fn compare_diff_clones(
    world: &MemWorld,
    laptop: &Path,
    space: &Path,
    step_idx: usize,
) -> Result<(), String> {
    for (m, dir) in [(MachineId::Laptop, laptop), (MachineId::Space, space)] {
        let real_src = fs::read(dir.join("src/lib.rs")).map_err(|e| e.to_string())?;
        let mem_src = world
            .clone_ref(m)
            .tree_files
            .get("src/lib.rs")
            .cloned()
            .unwrap_or_default();
        if real_src != mem_src {
            return Err(format!(
                "step {step_idx} {m:?} src/lib.rs diverged: real={:?} mem={:?}",
                String::from_utf8_lossy(&real_src),
                String::from_utf8_lossy(&mem_src)
            ));
        }
        let real_recs: BTreeSet<String> = fs::read_dir(dir.join(".tally/records"))
            .map_err(|e| e.to_string())?
            .filter_map(Result::ok)
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| {
                Path::new(n)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("json"))
            })
            .collect();
        let mem_recs: BTreeSet<String> = world
            .clone_ref(m)
            .records
            .keys()
            .filter(|n| !n.starts_with(".tmp-"))
            .cloned()
            .collect();
        if real_recs != mem_recs {
            return Err(format!(
                "step {step_idx} {m:?} records diverged: real={real_recs:?} mem={mem_recs:?}"
            ));
        }
    }
    Ok(())
}

/// Recursively snapshot every regular file under `repo` (including `.tally/` and `.git/`) so even
/// undeclared raw `fs::write` calls bypassing `TracedFs` are observed on disk (`#52`).
fn snapshot_repo_tree(repo: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![repo.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(ft) = entry.file_type() else {
                continue;
            };
            if ft.is_dir() {
                stack.push(path);
            } else if ft.is_file()
                && let Ok(bytes) = fs::read(&path)
            {
                out.insert(path, bytes);
            }
        }
    }
    out
}

/// Extract the REAL Git commit DAG (`git rev-list --topo-order --reverse --parents HEAD`) into
/// `(commits, corrupt_files)` for honest DAG-monotone `verify_range` (`#54`, `#64`).
/// Any `.tally/records/*.json` blob (excluding `.tmp-*`) in ANY commit that fails UTF-8 or JSON
/// parsing is reported in `corrupt_files` rather than silently skipped!
pub fn load_real_git_commit_dag(repo: &Path) -> Result<(Vec<CommitSnapshot>, Vec<String>), String> {
    let out = Command::new("git")
        .current_dir(repo)
        .args(["rev-list", "--topo-order", "--reverse", "--parents", "HEAD"])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    let mut dag = Vec::new();
    let mut corrupt_files = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let mut parts = line.split_whitespace();
        let Some(sha) = parts.next() else {
            continue;
        };
        let parents: Vec<String> = parts.map(String::from).collect();
        let ls = Command::new("git")
            .current_dir(repo)
            .args(["ls-tree", "--name-only", sha, ".tally/records/"])
            .output()
            .map_err(|e| e.to_string())?;
        let mut records = Vec::new();
        if ls.status.success() {
            for rel in String::from_utf8_lossy(&ls.stdout).lines() {
                if let Some(name) = Path::new(rel).file_name().and_then(|n| n.to_str())
                    && !name.starts_with(".tmp-")
                    && Path::new(name)
                        .extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case("json"))
                {
                    let show = Command::new("git")
                        .current_dir(repo)
                        .args(["show", &format!("{sha}:{rel}")])
                        .output()
                        .map_err(|e| e.to_string())?;
                    if !show.status.success() {
                        corrupt_files.push(format!("{sha}:{name}"));
                        continue;
                    }
                    let Ok(text) = std::str::from_utf8(&show.stdout) else {
                        corrupt_files.push(format!("{sha}:{name}"));
                        continue;
                    };
                    match serde_json::from_str::<PlaneARecord>(text) {
                        Ok(record) => records.push(StoredRecord {
                            filename: String::from(name),
                            record,
                        }),
                        Err(_) => corrupt_files.push(format!("{sha}:{name}")),
                    }
                }
            }
        }
        dag.push(CommitSnapshot::node(sha, parents, records));
    }
    Ok((dag, corrupt_files))
}
