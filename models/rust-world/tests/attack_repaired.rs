//! Attack on what 20268429 repaired: recovery, the gate comparison, runs, the range, the packet.
//! Each test states what the charter asks for. A red test is an open finding.

mod attack_common;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use attack_common::*;
use tally_v1_world_sketch::fs_replay::{TracedFs, load_real_git_commit_dag};
use tally_v1_world_sketch::mem_world::{MachineId, MemWorld, WorldAction};
use tally_v1_world_sketch::model::{
    AckLoosenedGate, Boundary, CommitSnapshot, FaultMode, GateCheckInput, Obligation, PlaneARecord,
    RecordKind, RunEventData, RunOp, RunStatus, SlicePin, Standing, StoredRecord, VerifyFailure,
    admit_boundary, detect_loosened_gates, eval_dag, eval_run_status, project_packet, verify_range,
};

const OLD: &[u8] = b"pub fn answer() -> u32 { 42 }\n";

fn rec(kind: RecordKind, s: &str, parents: &[&PlaneARecord], pins: Vec<SlicePin>) -> PlaneARecord {
    let p = parents.iter().map(|r| r.id.clone()).collect();
    PlaneARecord::build(kind, s, "", p, pins, 1)
}

fn put(w: &mut MemWorld, m: MachineId, r: &PlaneARecord) {
    let c = if m == L { &mut w.laptop } else { &mut w.space };
    c.records.insert(
        format!("{}.json", r.id),
        serde_json::to_string(r).expect("json"),
    );
}

fn store(rs: &[&PlaneARecord]) -> Vec<StoredRecord> {
    rs.iter()
        .map(|r| StoredRecord::canonical((*r).clone()))
        .collect()
}

fn only_head(rs: &[&PlaneARecord], tree: &BTreeMap<String, Vec<u8>>) -> Vec<VerifyFailure> {
    let c = CommitSnapshot::single(store(rs));
    verify_range(&[c], &[], tree, FaultMode::None).failures
}

// ---- recovery: can it make a real loss disappear?

/// The refutation of a claim is damaged. `verify` and the gate are red, and
/// they must stay so after `verify --repair`, because the loss is not made good.
#[test]
fn repair_does_not_bring_a_refuted_claim_back() {
    let mut w = world(vec![claim(L, "c"), refute(L, 0)]);
    let id = records(&w, L)
        .iter()
        .find(|r| r.kind == RecordKind::Claim)
        .expect("claim")
        .id
        .clone();
    let standing = |w: &MemWorld| {
        let ev = eval_dag(&records(w, L), &w.laptop.tree_files);
        ev.get(&id).map(|e| e.standing)
    };
    assert_eq!(standing(&w), Some(Standing::No), "set-up");
    let idx = stored(&w, L)
        .iter()
        .position(|s| s.record.kind == RecordKind::Refutation)
        .expect("refutation");
    apply(
        &mut w,
        vec![
            WorldAction::CorruptFinalFile {
                machine: L,
                record_idx: idx,
            },
            repair(L),
            gate_run(L, "unit"),
        ],
    );
    let quiet = w
        .check_invariants(FaultMode::None, &mut Default::default())
        .is_ok();
    assert!(
        standing(&w) != Some(Standing::Yes) || (!verify(&w, L).ok && !allowed(&gate(&w, L))),
        "a refutation that had returned exit 0 is gone, the claim stands at {:?}, verify ok={}, gate ok={}, no statement of the world fires={quiet}",
        standing(&w),
        verify(&w, L).ok,
        allowed(&gate(&w, L))
    );
}

/// Any record retires any claim, also one without a pin and without a word.
#[test]
fn an_empty_record_does_not_retire_a_claim_whose_file_is_gone() {
    let old = rec(
        RecordKind::Claim,
        "answer is 42",
        &[],
        vec![SlicePin::from_live(LIB, OLD, 0, 28).expect("pin")],
    );
    let tree = BTreeMap::new();
    assert!(!only_head(&[&old], &tree).is_empty(), "set-up");
    for kind in [RecordKind::Claim, RecordKind::Task, RecordKind::Evidence] {
        let s = rec(kind, "", &[], vec![]).with_supersedes(vec![old.id.clone()]);
        let f = only_head(&[&old, &s], &tree);
        assert!(
            !f.is_empty(),
            "a {kind:?} with no pin and no text makes verify green"
        );
    }
}

/// The superseding claim is refuted. Nothing true replaces the old claim any more.
#[test]
fn a_refuted_record_does_not_retire_a_stale_claim() {
    let pin = |b: &[u8]| vec![SlicePin::from_live(LIB, b, 0, 28).expect("pin")];
    let tree = BTreeMap::from([(String::from(LIB), EDITED.to_vec())]);
    let old = rec(RecordKind::Claim, "answer is 42", &[], pin(OLD));
    let new =
        rec(RecordKind::Claim, "still 42", &[], pin(EDITED)).with_supersedes(vec![old.id.clone()]);
    let wrong = rec(RecordKind::Refutation, "no, 99", &[&new], vec![]);
    let f = only_head(&[&old, &new, &wrong], &tree);
    assert!(
        !f.is_empty(),
        "the stale claim is still counted as replaced"
    );
}

/// A record names a superseded record that is not in the store. A missing parent is refused.
#[test]
fn a_superseded_record_that_is_missing_is_refused() {
    let old = rec(RecordKind::Claim, "old", &[], vec![]);
    let new = rec(RecordKind::Claim, "new", &[], vec![]).with_supersedes(vec![old.id.clone()]);
    assert!(
        !only_head(&[&new], &BTreeMap::new()).is_empty(),
        "the record that was replaced is deleted, and verify is green"
    );
}

/// All sequences of up to `depth` of the tool's writes, pushes and pulls.
fn green_again(w: &MemWorld, depth: u32, seen: &mut u32) -> bool {
    *seen += 1;
    if verify(w, L).ok {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let mut verbs = vec![
        repair(L),
        WorldAction::Push(L),
        WorldAction::Pull(L),
        claim(L, "n"),
    ];
    for i in 0..stored(w, L).len() {
        verbs.push(refute(L, i));
        verbs.push(supersede(L, i, Some("gone for good")));
    }
    verbs.into_iter().any(|v| {
        let mut n = w.clone();
        n.apply(v, FaultMode::None);
        green_again(&n, depth - 1, seen)
    })
}

/// A damaged record was committed and pushed.
#[test]
fn verify_can_pass_again_after_a_damaged_record_was_pushed() {
    let w = world(vec![
        claim(L, "a"),
        WorldAction::Push(L),
        WorldAction::CorruptFinalFile {
            machine: L,
            record_idx: 0,
        },
        WorldAction::Push(L),
    ]);
    let mut seen = 0;
    assert!(green_again(&w, 4, &mut seen), "red in all {seen} states");
}

/// An unpushed parent is damaged. Repair deletes it, and its child stays.
#[test]
fn verify_can_pass_again_after_a_damaged_parent_was_repaired() {
    let mut w = MemWorld::initial();
    let parent = rec(RecordKind::Claim, "p", &[], vec![]);
    let child = rec(RecordKind::Claim, "q", &[&parent], vec![]);
    put(&mut w, L, &parent);
    put(&mut w, L, &child);
    assert!(verify(&w, L).ok, "set-up");
    w.laptop
        .records
        .insert(format!("{}.json", parent.id), "{\"half".into());
    let mut seen = 0;
    assert!(green_again(&w, 4, &mut seen), "red in all {seen} states");
}

fn git(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(cwd)
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.hooksPath=/dev/null",
        ])
        .args(["-c", "user.name=t", "-c", "user.email=t@example.test"])
        .args(args)
        .output()
        .expect("git");
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8(out.stdout).expect("utf8")
}

fn repo_with(dir: &Path, rs: &[&PlaneARecord]) {
    git(dir, &["init", "-q", "-b", "main"]);
    let mut t = TracedFs::default();
    for r in rs {
        t.verb_write_record("record", dir, r).expect("write");
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-qm", "x"]);
}

fn files(dir: &Path) -> BTreeSet<String> {
    fs::read_dir(dir.join(".tally/records"))
        .expect("store")
        .map(|e| e.expect("entry").file_name().into_string().expect("name"))
        .collect()
}

/// A committed record is deleted on disk. The double puts it back. The real one?
#[test]
fn the_two_repairs_agree_on_a_deleted_committed_record() {
    let a = rec(RecordKind::Claim, "a", &[], vec![]);
    let mut w = MemWorld::initial();
    put(&mut w, L, &a);
    apply(
        &mut w,
        vec![
            WorldAction::Push(L),
            WorldAction::DropBaseRecord {
                machine: L,
                record_idx: 0,
            },
            repair(L),
        ],
    );
    let tmp = tempfile::TempDir::new().expect("tmp");
    repo_with(tmp.path(), &[&a]);
    fs::remove_file(tmp.path().join(format!(".tally/records/{}.json", a.id))).expect("rm");
    TracedFs::default()
        .verb_verify_repair(tmp.path())
        .expect("repair");
    let double: BTreeSet<_> = w.laptop.records.keys().cloned().collect();
    assert_eq!(files(tmp.path()), double, "real store, then the double");
}

/// HEAD holds the damaged file, HEAD~1 the good one. "restores damaged files from Git history".
#[test]
fn repair_restores_from_history_and_not_from_a_damaged_head() {
    let a = rec(RecordKind::Claim, "a", &[], vec![]);
    let tmp = tempfile::TempDir::new().expect("tmp");
    repo_with(tmp.path(), &[&a]);
    let f = tmp.path().join(format!(".tally/records/{}.json", a.id));
    fs::write(&f, "{\"half").expect("write");
    git(tmp.path(), &["commit", "-qam", "damaged"]);
    let mut t = TracedFs::default();
    let n = t.verb_verify_repair(tmp.path()).expect("repair");
    let (_, corrupt) = t
        .read_records_and_corrupt("verify", tmp.path())
        .expect("read");
    assert!(
        corrupt.is_empty(),
        "repaired={n}, still damaged: {corrupt:?}"
    );
}

/// One entry of the store cannot be read as a file.
#[test]
fn a_folder_with_a_record_name_does_not_block_the_store() {
    let tmp = tempfile::TempDir::new().expect("tmp");
    repo_with(tmp.path(), &[&rec(RecordKind::Claim, "a", &[], vec![])]);
    fs::create_dir(tmp.path().join(".tally/records/ab.json")).expect("mkdir");
    let got = TracedFs::default().read_records_and_corrupt("find", tmp.path());
    assert!(got.is_ok(), "no verb can read the store: {got:?}");
}

// ---- the range

/// Two machines append, and Git merges. This is O3's ordinary day. The range is what Git lists.
#[test]
fn verify_range_is_green_over_an_ordinary_merge() {
    let tmp = tempfile::TempDir::new().expect("tmp");
    let d = tmp.path();
    repo_with(d, &[&rec(RecordKind::Claim, "base", &[], vec![])]);
    let mut t = TracedFs::default();
    git(d, &["checkout", "-qb", "space"]);
    let s = rec(RecordKind::Claim, "space", &[], vec![]);
    t.verb_write_record("record", d, &s).expect("write");
    git(d, &["add", "-A"]);
    git(d, &["commit", "-qm", "s"]);
    git(d, &["checkout", "-q", "main"]);
    let l = rec(RecordKind::Claim, "laptop", &[], vec![]);
    t.verb_write_record("record", d, &l).expect("write");
    git(d, &["add", "-A"]);
    git(d, &["commit", "-qm", "l"]);
    git(d, &["merge", "-q", "--no-edit", "space"]);
    let commits = load_real_git_commit_dag(d).expect("dag");
    assert_eq!(commits.len(), 4);
    let v = verify_range(&commits, &[], &BTreeMap::new(), FaultMode::None);
    assert!(v.ok, "no record was ever deleted: {:?}", v.failures);
}

// ---- the gate comparison

fn ob(id: &str, boundary: Boundary, globs: &[&str], command: &str) -> Obligation {
    Obligation {
        id: id.into(),
        boundary,
        mount_globs: globs.iter().map(|g| String::from(*g)).collect(),
        command: vec![command.into()],
        requires_negative_control: true,
    }
}

/// "narrowed `mount_globs` (pattern or matched file set)"
#[test]
fn a_glob_that_matches_less_is_seen() {
    let tree = BTreeMap::from([(String::from(LIB), OLD.to_vec())]);
    let base = [ob("unit", Boundary::Mutate, &["src/**/*.rs"], "test")];
    for narrower in ["src/*.rs", "src/l*.rs", LIB] {
        let head = [ob("unit", Boundary::Mutate, &[narrower], "test")];
        let seen = detect_loosened_gates(&base, &head, &tree);
        assert!(!seen.is_empty(), "src/**/*.rs became {narrower}: not seen");
    }
}

#[test]
fn a_renamed_gate_is_refused_without_an_acknowledgement() {
    let mut w = MemWorld::initial();
    w.laptop.head_obligations[0].id = "unit2".into();
    apply(&mut w, vec![gate_run(L, "unit2"), gate_run(L, "unit")]);
    assert!(!allowed(&gate(&w, L)));
}

/// Acknowledged: the gate is removed. Done: it is moved to another boundary, with a command that
/// always passes.
#[test]
fn an_acknowledged_removal_does_not_cover_another_change() {
    let base = ob("unit", Boundary::Mutate, &[LIB], "test");
    let gone = &detect_loosened_gates(std::slice::from_ref(&base), &[], &BTreeMap::new())[0];
    let ack = AckLoosenedGate {
        gate_id: gone.gate_id.clone(),
        base_digest: gone.base_digest.clone(),
        head_digest: gone.head_digest.clone(),
        reason: "the gate is removed".into(),
    };
    let tree = BTreeMap::from([(String::from(LIB), OLD.to_vec())]);
    let g = admit_boundary(&GateCheckInput {
        changed_paths: &BTreeSet::from([String::from(LIB)]),
        boundary: Boundary::Mutate,
        base_obligations: &[base],
        head_obligations: &[ob("unit", Boundary::Merge, &[LIB], "true")],
        acks: &[ack],
        stored_records: &[],
        corrupt_final_files: &[],
        tree_files: &tree,
        fault: FaultMode::None,
    });
    assert!(!allowed(&g), "{g:?}");
}

/// An acknowledgement for one definition does not fit the next weaker one.
#[test]
fn an_acknowledgement_does_not_fit_a_second_weaker_definition() {
    let base = default_base();
    let weak = ob("unit", Boundary::Mutate, &[LIB], "check");
    let weaker = ob("unit", Boundary::Mutate, &[LIB], "true");
    let seen = &detect_loosened_gates(&base, &[weak], &BTreeMap::new())[0];
    let ack = AckLoosenedGate {
        gate_id: "unit".into(),
        base_digest: seen.base_digest.clone(),
        head_digest: seen.head_digest.clone(),
        reason: "ok".into(),
    };
    let mut w = MemWorld::initial();
    w.laptop.head_obligations = vec![weaker];
    apply(&mut w, vec![gate_run(L, "unit")]);
    assert!(!allowed(&gate_with(&w, L, &[ack])));
}

fn default_base() -> Vec<Obligation> {
    MemWorld::initial().origin.commits[0].obligations.clone()
}

/// origin/main gets a second gate. A clone made after that removes it. The merge base has the gate.
#[test]
fn the_world_compares_with_the_merge_base() {
    let mut w = MemWorld::initial();
    w.laptop
        .head_obligations
        .push(ob("lint", Boundary::Mutate, &[LIB], "lint"));
    apply(
        &mut w,
        vec![
            WorldAction::Push(L),
            WorldAction::VanishAndRespawnSpace,
            WorldAction::LoosenHeadGate {
                machine: S,
                gate_id: "lint".into(),
            },
            gate_run(S, "unit"),
        ],
    );
    let merge_base = w.origin.commit_by_id(w.space.synced_origin_commit);
    assert!(
        merge_base.obligations.iter().any(|o| o.id == "lint"),
        "set-up"
    );
    let mut e = Default::default();
    let quiet = w.check_invariants(FaultMode::None, &mut e).is_ok();
    assert!(
        !(quiet && allowed(&gate(&w, S))),
        "the world compares with the first commit ever, so the removed gate is admitted and nothing fires"
    );
}

/// `TallyV1.als` asks `evalStanding[r] = SYes` of each open record on the mounted file.
#[test]
fn the_gate_asks_the_same_standing_as_the_relational_model() {
    let w0 = MemWorld::initial();
    let tree = BTreeMap::from([
        (String::from(LIB), OLD.to_vec()),
        (String::from("b"), b"new".to_vec()),
    ]);
    let parent = rec(
        RecordKind::Claim,
        "p",
        &[],
        vec![SlicePin::from_live("b", b"old", 0, 3).expect("pin")],
    );
    let child = rec(
        RecordKind::Claim,
        "q",
        &[&parent],
        vec![SlicePin::from_live(LIB, OLD, 0, 28).expect("pin")],
    );
    let ev = eval_dag(&[parent.clone(), child.clone()], &tree);
    assert_eq!(ev[&child.id].standing, Standing::Unknown, "set-up");
    let mut w = w0;
    w.laptop.tree_files = tree;
    put(&mut w, L, &parent);
    put(&mut w, L, &child);
    apply(&mut w, vec![gate_run(L, "unit")]);
    let g = gate(&w, L);
    assert!(!allowed(&g), "the model refuses, the world admits: {g:?}");
}

/// claim <- r1 <- r2 <- r3. At 20268429 the model said `SYes`.
#[test]
fn model_and_world_agree_on_three_refutations_in_a_row() {
    let c = rec(RecordKind::Claim, "c", &[], vec![]);
    let r1 = rec(RecordKind::Refutation, "1", &[&c], vec![]);
    let r2 = rec(RecordKind::Refutation, "2", &[&r1], vec![]);
    let r3 = rec(RecordKind::Refutation, "3", &[&r2], vec![]);
    let ev = eval_dag(&[c.clone(), r1, r2, r3], &BTreeMap::new());
    // The model now says the same: `RefutationStands` holds for r1.
    assert_eq!(ev[&c.id].standing, Standing::No, "world, then model");
}

// ---- runs

fn run(op: RunOp, parents: &[&PlaneARecord], seq: u64) -> PlaneARecord {
    let p = parents.iter().map(|r| r.id.clone()).collect();
    PlaneARecord::build(RecordKind::Run, format!("{op:?}{seq}"), "", p, vec![], seq).with_run_event(
        RunEventData {
            run_id: "r1".into(),
            op,
        },
    )
}

/// Every history of a start and three more records, each a checkpoint or a close, with every choice
/// of parents; and every triple of subsets of it. `Closed` is compared with a second definition.
#[test]
fn a_close_that_names_a_strict_subset_of_the_tips_never_closes() {
    let (mut histories, mut triples, mut closed) = (0u32, 0u32, 0u32);
    for ops in 0u32..8 {
        for p2 in 0u32..2 {
            for p3 in 0u32..4 {
                for p4 in 0u32..8 {
                    let masks = [0, p2, p3, p4];
                    let mut f: Vec<PlaneARecord> = Vec::new();
                    for i in 0..4usize {
                        let op = match i {
                            0 => RunOp::Start,
                            _ if ops >> (i - 1) & 1 == 1 => RunOp::Close,
                            _ => RunOp::Checkpoint,
                        };
                        let ps: Vec<PlaneARecord> = (0..i)
                            .filter(|j| masks[i] >> j & 1 == 1)
                            .map(|j| f[j].clone())
                            .collect();
                        let ps: Vec<&PlaneARecord> = ps.iter().collect();
                        f.push(run(op, &ps, i as u64));
                    }
                    histories += 1;
                    let pick = |bits: u32| -> Vec<PlaneARecord> {
                        (0..4)
                            .filter(|i| bits >> i & 1 == 1)
                            .map(|i| f[i as usize].clone())
                            .collect()
                    };
                    let st: Vec<RunStatus> =
                        (0..16).map(|b| eval_run_status(&pick(b), "r1")).collect();
                    for set in 1u32..16 {
                        // second definition: some close reaches every record of the set, inside the set
                        let reach = |i: usize| {
                            let mut r = 1u32 << i;
                            for j in (0..=i).rev() {
                                if r >> j & 1 == 1 && set >> j & 1 == 1 {
                                    r |= masks[j];
                                }
                            }
                            r
                        };
                        let want = (1..4).any(|i| {
                            set >> i & 1 == 1 && ops >> (i - 1) & 1 == 1 && set & !reach(i) == 0
                        });
                        closed += u32::from(want);
                        assert_eq!(
                            st[set as usize] == RunStatus::Closed,
                            want,
                            "{set:b} {masks:?}"
                        );
                    }
                    for a in 0u32..16 {
                        for b in 0u32..16 {
                            for c in 0u32..16 {
                                let v = [pick(c), pick(a), pick(b), pick(a)].concat();
                                triples += 1;
                                assert_eq!(eval_run_status(&v, "r1"), st[(a | b | c) as usize]);
                            }
                        }
                    }
                }
            }
        }
    }
    println!("RUN_HISTORIES {histories} triples {triples} closed sets {closed}");
}

/// start; checkpoint(start); close(start) needs a reconcile. Now the checkpoint is damaged.
#[test]
fn a_damaged_checkpoint_does_not_turn_the_run_into_closed() {
    let start = run(RunOp::Start, &[], 1);
    let ck = run(RunOp::Checkpoint, &[&start], 2);
    let cl = run(RunOp::Close, &[&start], 3);
    let mut other = ck.clone();
    other.run_event.as_mut().expect("run").run_id = "r2".into();
    let mut none = ck;
    none.run_event = None;
    for bad in [other, none] {
        let s = eval_run_status(&[start.clone(), cl.clone(), bad], "r1");
        assert_ne!(
            s,
            RunStatus::Closed,
            "a damaged record is left out in silence"
        );
    }
}

// ---- the packet

/// The `bytes` of a line, and the budget, over many lengths.
#[test]
fn each_packet_line_says_its_own_length_and_fits() {
    for n in 0..1200usize {
        let r = rec(RecordKind::Task, &"\u{e9}\"".repeat(n), &[], vec![]);
        let ev = eval_dag(&[r], &BTreeMap::new());
        for budget in [200usize, 300, 1000, 1001, 1002, 9999] {
            let p = project_packet(&ev, budget, FaultMode::None);
            assert!(p.jsonl.len() <= budget);
            for l in p.jsonl.lines() {
                let v: serde_json::Value = serde_json::from_str(l).expect("json");
                assert_eq!(v["bytes"], l.len() + 1, "{n} {budget}");
            }
        }
    }
}

/// The reader of a packet has the JSONL only.
#[test]
fn a_packet_that_leaves_records_out_says_so() {
    let rs: Vec<_> = (0..20)
        .map(|i| rec(RecordKind::Claim, &format!("c{i}"), &[], vec![]))
        .collect();
    let p = project_packet(&eval_dag(&rs, &BTreeMap::new()), 1000, FaultMode::None);
    assert!(p.omitted_count > 0, "set-up");
    assert!(
        p.jsonl.contains("omitted"),
        "{} of 20 left out, and no line of the packet says it",
        p.omitted_count
    );
}

/// Writes one record into an empty repository. Run under a trace, to count the calls.
#[test]
#[ignore = "helper for the trace"]
fn one_record_write() {
    let d = std::env::var("ATTACK_DIR").expect("ATTACK_DIR");
    let r = rec(RecordKind::Claim, "a", &[], vec![]);
    let mut t = TracedFs::default();
    t.verb_init(Path::new(&d)).expect("init");
    t.verb_write_record("record", Path::new(&d), &r)
        .expect("write");
}

/// The suite's own schedule, shrunk by its own run with a random seed (7 of 14 runs were red).
#[test]
fn a_damaged_and_deleted_record_is_not_called_a_loss_by_the_tool() {
    let w = world(vec![
        claim(S, "c"),
        WorldAction::Push(S),
        WorldAction::CorruptFinalFile {
            machine: S,
            record_idx: 0,
        },
        WorldAction::DropBaseRecord {
            machine: S,
            record_idx: 0,
        },
        WorldAction::Push(S),
    ]);
    assert!(!verify(&w, S).ok, "verify does refuse the deletion");
    let seen = w.check_invariants(FaultMode::None, &mut Default::default());
    assert!(seen.is_ok(), "{seen:?}");
}

// ---- c347493: what the model says and the world does not, and the two readers of history

/// The relational model lets a refutation with a stale pin retire a claim. The charter asks for `Yes`.
#[test]
fn a_stale_refutation_does_not_retire_a_claim() {
    let tree = BTreeMap::from([(
        String::from(LIB),
        b"pub fn answer() -> u32 { 43 }\n".to_vec(),
    )]);
    let pin = || SlicePin::from_live(LIB, OLD, 0, 28).unwrap();
    let c = rec(RecordKind::Claim, "c", &[], vec![pin()]);
    let r = rec(RecordKind::Refutation, "r", &[&c], vec![pin()]);
    assert!(!only_head(&[&c, &r], &tree).is_empty());
}

/// A damaged record was committed and then repaired. The world reports it, the reader of real history
/// leaves it out and says nothing.
#[test]
fn the_reader_of_real_history_reports_a_damaged_record() {
    let tmp = tempfile::TempDir::new().unwrap();
    let d = tmp.path();
    let a = rec(RecordKind::Claim, "a", &[], vec![]);
    repo_with(d, &[&a]);
    let bad = d.join(".tally/records/half.json");
    fs::write(&bad, "{\"half").unwrap();
    git(d, &["add", "-A"]);
    git(d, &["commit", "-qm", "damaged"]);
    let dag = load_real_git_commit_dag(d).expect("dag");
    let verdict = verify_range(&dag, &[], &BTreeMap::new(), FaultMode::None);
    assert!(
        !verdict.ok,
        "the head commit holds a file that is no record, verify_range over real history is green"
    );
}

/// The same damage, taken out again by a later commit of the range. The folder on disk is clean.
#[test]
fn damage_inside_the_range_is_reported_after_it_was_removed() {
    let tmp = tempfile::TempDir::new().unwrap();
    let d = tmp.path();
    let a = rec(RecordKind::Claim, "a", &[], vec![]);
    repo_with(d, &[&a]);
    let bad = d.join(".tally/records/half.json");
    fs::write(&bad, "{\"half").unwrap();
    git(d, &["add", "-A"]);
    git(d, &["commit", "-qm", "damaged"]);
    fs::remove_file(&bad).unwrap();
    git(d, &["add", "-A"]);
    git(d, &["commit", "-qm", "removed"]);
    let (_, corrupt) = TracedFs::default()
        .read_records_and_corrupt("verify", d)
        .unwrap();
    let dag = load_real_git_commit_dag(d).expect("dag");
    assert_eq!(dag.len(), 3, "set-up");
    assert!(
        !verify_range(&dag, &corrupt, &BTreeMap::new(), FaultMode::None).ok,
        "a damaged record lies in the range, verify is green"
    );
}

/// A lost record is put aside. No verb of the charter acknowledges it, so nothing ends the red.
#[test]
fn a_quarantined_loss_can_be_acknowledged() {
    let mut w = world(vec![claim(L, "a"), claim(L, "b")]);
    let key = w.laptop.records.keys().next().expect("record").clone();
    w.laptop.records.insert(key, "{\"half".into());
    apply(&mut w, vec![repair(L)]);
    let mut seen = 0;
    assert!(green_again(&w, 4, &mut seen), "red in all {seen} states");
}
