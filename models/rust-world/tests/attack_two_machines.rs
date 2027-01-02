//! Attack on the world sketch: two machines, and the double of Git against Git itself.

mod attack_common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use attack_common::*;
use tally_v1_world_sketch::fs_replay::TracedFs;
use tally_v1_world_sketch::mem_world::{GitOpOutcome, MachineId, MemWorld, WorldAction};
use tally_v1_world_sketch::model::{
    FaultMode, RunOp, RunStatus, Standing, eval_dag, eval_run_status,
};

fn standings(w: &MemWorld, m: MachineId) -> BTreeMap<String, Standing> {
    let ev = eval_dag(&records(w, m), &w.clone_ref(m).tree_files);
    ev.into_values()
        .map(|e| (e.record.summary, e.standing))
        .collect()
}

fn op(machine: MachineId, op: RunOp) -> WorldAction {
    WorldAction::AppendRunOp {
        machine,
        run_id: "r1".into(),
        op,
        crash: None,
    }
}

fn status(w: &MemWorld, m: MachineId) -> RunStatus {
    eval_run_status(&records(w, m), "r1")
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
                crash: None,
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
        w.apply(WorldAction::Pull(second), FaultMode::None); // a push is refused before this
        w.apply(WorldAction::Push(second), FaultMode::None);
        w.apply(WorldAction::Pull(first), FaultMode::None);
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
        fs::write(dirs[0].join(LIB), &w.origin.head().tree_files[LIB]).unwrap();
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
            let (label, same) = match rng.below(5) {
                0 | 1 => {
                    let before: BTreeSet<_> = w.clone_ref(m).records.keys().cloned().collect();
                    let a = WorldAction::AppendClaim {
                        machine: m,
                        summary: format!("c{step}"),
                        pin_path: None,
                        crash: None,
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
                    let out = w
                        .apply_with_git_outcome(WorldAction::Push(m), FaultMode::None)
                        .1;
                    let ok = git(dir, &["push", "-q", "origin", "main"]);
                    (
                        format!("push {m:?}"),
                        ok == (out != GitOpOutcome::RejectedNonFastForward),
                    )
                }
                _ => {
                    let out = w
                        .apply_with_git_outcome(WorldAction::Pull(m), FaultMode::None)
                        .1;
                    let ok = git(
                        dir,
                        &["pull", "-q", "--no-rebase", "--no-edit", "origin", "main"],
                    );
                    if !ok {
                        git(dir, &["merge", "--abort"]);
                    }
                    (
                        format!("pull {m:?}"),
                        ok == (out != GitOpOutcome::MergeConflict),
                    )
                }
            };
            let verb = label.split(' ').next().unwrap().to_string();
            trace.push(label);

            let mut diff = None;
            if !same {
                diff = Some(format!("{verb}: one of the two refuses, the other goes on"));
            }
            let (orecs, olib) = origin_state(&origin);
            let drecs: BTreeSet<_> = w.origin.head().records.keys().cloned().collect();
            if diff.is_none() && orecs != drecs {
                diff = Some(format!("{verb}: records in origin differ"));
            }
            if diff.is_none() && olib.as_ref() != w.origin.head().tree_files.get(LIB) {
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

/// A seeded origin and two clones, each with a file of 20 lines.
fn two_clones(root: &Path, body: &str) -> [PathBuf; 2] {
    let origin = root.join("origin.git");
    fs::create_dir(&origin).unwrap();
    must(&origin, &["init", "-q", "--bare", "-b", "main"]);
    let dirs = [root.join("l"), root.join("s")];
    must(root, &["clone", "-q", "origin.git", "l"]);
    must(&dirs[0], &["checkout", "-q", "-B", "main"]);
    fs::create_dir(dirs[0].join("src")).unwrap();
    fs::write(dirs[0].join(LIB), body).unwrap();
    must(&dirs[0], &["add", "-A"]);
    must(&dirs[0], &["commit", "-qm", "seed"]);
    must(&dirs[0], &["push", "-q", "origin", "main"]);
    must(root, &["clone", "-q", "origin.git", "s"]);
    dirs
}

/// Git merges lines, the double merges whole files. Source and gate files are both ordinary text.
#[test]
fn edits_of_two_places_in_one_file_merge_as_in_git() {
    let body: Vec<String> = (0..20).map(|i| format!("line {i}")).collect();
    let with = |i: usize| {
        let mut b = body.clone();
        b[i].push_str(" edited");
        b.join("\n") + "\n"
    };
    let tmp = tempfile::TempDir::new().unwrap();
    let dirs = two_clones(tmp.path(), &(body.join("\n") + "\n"));
    let mut w = MemWorld::initial();
    let set = |m, b: String| WorldAction::EditSource {
        machine: m,
        path: LIB.into(),
        new_bytes: b.into_bytes(),
    };
    for a in [
        set(L, body.join("\n") + "\n"),
        WorldAction::Push(L),
        WorldAction::Pull(S),
        set(L, with(0)),
        set(S, with(19)),
        WorldAction::Push(L),
    ] {
        w.apply(a, FaultMode::None);
    }
    for (d, i) in dirs.iter().zip([0, 19]) {
        fs::write(d.join(LIB), with(i)).unwrap();
        must(d, &["commit", "-qam", "e"]);
    }
    must(&dirs[0], &["push", "-q", "origin", "main"]);
    let real = git(
        &dirs[1],
        &["pull", "-q", "--no-rebase", "--no-edit", "origin", "main"],
    );
    let out = w
        .apply_with_git_outcome(WorldAction::Pull(S), FaultMode::None)
        .1;
    assert_eq!(
        real,
        out != GitOpOutcome::MergeConflict,
        "Git merges, the double says {out:?}"
    );
}

/// A killed write leaves `.tmp-*` in the store. The person commits with `git add -A`.
#[test]
fn debris_goes_to_origin_as_in_git() {
    let tmp = tempfile::TempDir::new().unwrap();
    let dirs = two_clones(tmp.path(), "x\n");
    let mut w = MemWorld::initial();
    w.apply(
        WorldAction::AppendClaim {
            machine: L,
            summary: "c".into(),
            pin_path: None,
            crash: Some(tally_v1_world_sketch::mem_world::CrashPoint::AfterPartialWrite),
        },
        FaultMode::None,
    );
    let mut fs_side = TracedFs::default();
    fs_side.register_repo(&dirs[0]);
    fs_side.verb_init(&dirs[0]).unwrap();
    for (k, v) in &w.laptop.records {
        fs::write(dirs[0].join(".tally/records").join(k), v).unwrap();
    }
    must(&dirs[0], &["add", "-A"]);
    must(&dirs[0], &["commit", "-qm", "c"]);
    must(&dirs[0], &["push", "-q", "origin", "main"]);
    w.apply(WorldAction::Push(L), FaultMode::None);
    let double: BTreeSet<String> = w.origin.head().records.keys().cloned().collect();
    let mut real = origin_state(&tmp.path().join("origin.git")).0;
    real.remove(".gitignore");
    assert_eq!(real, double, "Git, then the double");
}

/// What `git merge` and the double do with one file that both sides changed.
fn merge_both(base: &str, ours: &str, theirs: &str) -> (Option<String>, Option<String>) {
    let tmp = tempfile::TempDir::new().unwrap();
    for (n, s) in [("b", base), ("l", ours), ("r", theirs)] {
        fs::write(tmp.path().join(n), s).unwrap();
    }
    let out = Command::new("git")
        .current_dir(tmp.path())
        .args(["merge-file", "-p", "l", "b", "r"])
        .output()
        .unwrap();
    let git = out
        .status
        .success()
        .then(|| String::from_utf8(out.stdout).unwrap());
    let double = tally_v1_world_sketch::mem_world::merge_three_way_lines(
        base.as_bytes(),
        ours.as_bytes(),
        theirs.as_bytes(),
    )
    .map(|b| String::from_utf8(b).unwrap());
    (git, double)
}

/// Two neighbouring lines: Git calls it a conflict.
#[test]
fn edits_of_neighbouring_lines_conflict_as_in_git() {
    let (git, double) = merge_both("a\nb\nc\n", "A\nb\nc\n", "a\nB\nc\n");
    assert_eq!(git, double, "Git, then the double");
}

/// One side adds a line at the top, the other changes the last line: Git merges.
#[test]
fn an_added_line_merges_as_in_git() {
    let (git, double) = merge_both("a\nb\nc\nd\ne\n", "new\na\nb\nc\nd\ne\n", "a\nb\nc\nd\nE\n");
    assert_eq!(git, double, "Git, then the double");
}
