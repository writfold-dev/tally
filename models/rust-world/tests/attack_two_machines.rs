//! Attack on the world sketch: two machines, and the double of Git against Git itself.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tally_v1_world_sketch::mem_world::{MachineId, MemWorld, WorldAction};
use tally_v1_world_sketch::model::{
    FaultMode, RunOp, RunStatus, Standing, eval_dag, eval_run_status,
};

const L: MachineId = MachineId::Laptop;
const S: MachineId = MachineId::Space;
const LIB: &str = "src/lib.rs";

fn standings(w: &MemWorld, m: MachineId) -> BTreeMap<String, Standing> {
    let ev = eval_dag(
        &w.load_records_and_corrupt(m, FaultMode::None).0,
        &w.clone_ref(m).tree_files,
    );
    ev.into_values()
        .map(|e| (e.record.summary, e.standing))
        .collect()
}

fn op(machine: MachineId, op: RunOp) -> WorldAction {
    WorldAction::AppendRunOp {
        machine,
        run_id: "r1".into(),
        op,
    }
}

fn status(w: &MemWorld, m: MachineId) -> RunStatus {
    eval_run_status(&w.load_records_and_corrupt(m, FaultMode::None).0, "r1")
}

/// Closed on the laptop, checkpointed on the space machine, merged in both orders.
#[test]
fn closed_and_checkpointed_is_the_same_in_both_orders() {
    let merged = |first, second| {
        let mut w = MemWorld::initial();
        for a in [
            op(L, RunOp::Start),
            WorldAction::Push(L),
            WorldAction::Pull(S),
            op(L, RunOp::Close),
            op(S, RunOp::Checkpoint),
            WorldAction::Push(first),
            WorldAction::Pull(second),
            WorldAction::Push(second),
            WorldAction::Pull(first),
        ] {
            w.apply(a, FaultMode::None);
        }
        w
    };
    let (a, b) = (merged(L, S), merged(S, L));
    println!("RUN_MERGE {:?}", status(&a, L));
    assert!(matches!(status(&a, L), RunStatus::NeedsReconcile { .. }));
    for (w, m) in [(&a, S), (&b, L), (&b, S)] {
        assert_eq!(status(&a, L), status(w, m));
    }
}

/// Both machines edit the same file; the answer after the merge must not depend on who pushed last.
#[test]
fn standing_after_a_merge_does_not_depend_on_the_order_of_pushes() {
    let result = |first, second| {
        let mut w = MemWorld::initial();
        w.apply(
            WorldAction::AppendClaim {
                machine: L,
                summary: "c".into(),
                pin_path: Some(LIB.into()),
                sigkill_mid_write: false,
            },
            FaultMode::None,
        );
        w.apply(
            WorldAction::EditSource {
                machine: S,
                path: LIB.into(),
                new_bytes: b"pub fn answer() -> u32 { 99 }\n".to_vec(),
            },
            FaultMode::None,
        );
        w.apply(WorldAction::Push(first), FaultMode::None);
        w.apply(WorldAction::Push(second), FaultMode::None);
        w.apply(WorldAction::Pull(first), FaultMode::None);
        w.apply(WorldAction::Pull(second), FaultMode::None);
        standings(&w, L)
    };
    assert_eq!(result(L, S), result(S, L));
}

// ---- the double of Git against Git

fn git(cwd: &Path, args: &[&str]) -> bool {
    let out = Command::new("git")
        .current_dir(cwd)
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(args)
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@example.test")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@example.test")
        .output()
        .unwrap();
    out.status.success()
}

fn must(cwd: &Path, args: &[&str]) {
    assert!(git(cwd, args), "git {args:?}");
}

fn names(dir: &Path) -> BTreeSet<String> {
    let Ok(rd) = fs::read_dir(dir.join(".tally/records")) else {
        return BTreeSet::new();
    };
    rd.map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect()
}

fn origin_state(origin: &Path) -> (BTreeSet<String>, Option<Vec<u8>>) {
    let ls = Command::new("git")
        .current_dir(origin)
        .args(["ls-tree", "-r", "--name-only", "main"])
        .output()
        .unwrap();
    let recs = String::from_utf8(ls.stdout).unwrap();
    let recs = recs
        .lines()
        .filter_map(|l| l.strip_prefix(".tally/records/").map(String::from))
        .collect();
    let show = Command::new("git")
        .current_dir(origin)
        .args(["show", &format!("main:{LIB}")])
        .output()
        .unwrap();
    (recs, show.status.success().then_some(show.stdout))
}

/// A small generator, so that a run is the same each time.
struct Lcg(u64);
impl Lcg {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (self.0 >> 33) % n
    }
}

/// The same generated sequences on `MemWorld` and on real clones. The person commits after each change
/// and pulls with a merge, as the world's own replay does. Stops a sequence at its first difference.
#[test]
fn the_double_of_git_behaves_as_git() {
    let sequences = 300;
    let mut kinds: BTreeMap<String, (u32, String)> = BTreeMap::new();
    for seed in 0..sequences {
        let mut rng = Lcg(seed * 7_919 + 1);
        let tmp = tempfile::TempDir::new().unwrap();
        let root = tmp.path();
        let origin = root.join("origin.git");
        fs::create_dir(&origin).unwrap();
        must(&origin, &["init", "-q", "--bare", "-b", "main"]);
        let dirs: [PathBuf; 2] = [root.join("l"), root.join("s")];
        let mut w = MemWorld::initial();
        must(root, &["clone", "-q", "origin.git", "l"]);
        must(&dirs[0], &["checkout", "-q", "-B", "main"]);
        fs::create_dir(dirs[0].join("src")).unwrap();
        fs::write(dirs[0].join(LIB), &w.origin.tree_files[LIB]).unwrap();
        must(&dirs[0], &["add", "-A"]);
        must(&dirs[0], &["commit", "-qm", "seed"]);
        must(&dirs[0], &["push", "-q", "origin", "main"]);
        must(root, &["clone", "-q", "origin.git", "s"]);

        let mut trace = Vec::new();
        for step in 0..8 {
            let i = usize::try_from(rng.below(2)).unwrap();
            let (m, dir) = ([L, S][i], &dirs[i]);
            let commit = || {
                must(dir, &["add", "-A"]);
                git(dir, &["commit", "-qm", "x"])
            };
            let (label, real_ok) = match rng.below(5) {
                0 | 1 => {
                    let before: BTreeSet<_> = w.clone_ref(m).records.keys().cloned().collect();
                    let a = WorldAction::AppendClaim {
                        machine: m,
                        summary: format!("c{step}"),
                        pin_path: None,
                        sigkill_mid_write: false,
                    };
                    w.apply(a, FaultMode::None);
                    fs::create_dir_all(dir.join(".tally/records")).unwrap();
                    for (k, v) in &w.clone_ref(m).records {
                        if !before.contains(k) {
                            fs::write(dir.join(".tally/records").join(k), v).unwrap();
                        }
                    }
                    (format!("append {m:?}"), commit())
                }
                2 => {
                    let b = format!("pub fn answer() -> u32 {{ {} }}\n", 50 + rng.below(3));
                    fs::write(dir.join(LIB), &b).unwrap();
                    w.apply(
                        WorldAction::EditSource {
                            machine: m,
                            path: LIB.into(),
                            new_bytes: b.into_bytes(),
                        },
                        FaultMode::None,
                    );
                    commit();
                    (format!("edit {m:?}"), true)
                }
                3 => {
                    w.apply(WorldAction::Push(m), FaultMode::None);
                    (
                        format!("push {m:?}"),
                        git(dir, &["push", "-q", "origin", "main"]),
                    )
                }
                _ => {
                    w.apply(WorldAction::Pull(m), FaultMode::None);
                    let ok = git(
                        dir,
                        &["pull", "-q", "--no-rebase", "--no-edit", "origin", "main"],
                    );
                    (format!("pull {m:?}"), ok)
                }
            };
            let verb = label.split(' ').next().unwrap().to_string();
            trace.push(label);

            let mut diff = None;
            if !real_ok {
                diff = Some(format!("{verb}: Git refuses, the double goes on"));
            }
            let (orecs, olib) = origin_state(&origin);
            let drecs: BTreeSet<_> = w.origin.records.keys().cloned().collect();
            if diff.is_none() && orecs != drecs {
                diff = Some(format!("{verb}: records in origin differ"));
            }
            if diff.is_none() && olib.as_ref() != w.origin.tree_files.get(LIB) {
                diff = Some(format!("{verb}: source in origin differs"));
            }
            for (j, mm) in [L, S].into_iter().enumerate() {
                let st = w.clone_ref(mm);
                if diff.is_none() && names(&dirs[j]) != st.records.keys().cloned().collect() {
                    diff = Some(format!("{verb}: records in a clone differ"));
                }
                if diff.is_none()
                    && fs::read(dirs[j].join(LIB)).ok().as_ref() != st.tree_files.get(LIB)
                {
                    diff = Some(format!(
                        "{verb}: source in a clone differs (an edit is lost)"
                    ));
                }
            }
            if let Some(d) = diff {
                let e = kinds.entry(d).or_insert((0, trace.join(", ")));
                e.0 += 1;
                if trace.join(", ").len() < e.1.len() {
                    e.1 = trace.join(", ");
                }
                break;
            }
        }
    }
    let total: u32 = kinds.values().map(|k| k.0).sum();
    println!("GIT_DIFF {total} of {sequences} sequences differ");
    for (k, (n, t)) in &kinds {
        println!("  {n:4} {k}; shortest: {t}");
    }
    assert!(
        kinds.is_empty(),
        "{total} of {sequences} sequences differ from Git"
    );
}
