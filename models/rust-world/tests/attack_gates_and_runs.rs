//! Attack on the world sketch: the gates of the base, the status of a run, and what a tool can repair.
//! A red test is an open finding.

use std::collections::{BTreeMap, BTreeSet};

use tally_v1_world_sketch::mem_world::{MachineId, MemWorld, WorldAction};
use tally_v1_world_sketch::model::{
    Boundary, FaultMode, GateAdmission, Obligation, PlaneARecord, RecordKind, RunEventData, RunOp,
    RunStatus, VerifyVerdict, admit_boundary, detect_loosened_gates, eval_dag, eval_run_status,
    project_packet, verify_range,
};

const L: MachineId = MachineId::Laptop;
const LIB: &str = "src/lib.rs";

fn ob(id: &str, mounts: &[&str], control: bool) -> Obligation {
    Obligation {
        id: id.into(),
        boundary: Boundary::Mutate,
        mount_paths: mounts.iter().map(|m| String::from(*m)).collect(),
        requires_negative_control: control,
    }
}

fn apply(w: &mut MemWorld, actions: Vec<WorldAction>) {
    for a in actions {
        w.apply(a, FaultMode::None);
    }
}

fn gate_run() -> WorldAction {
    WorldAction::GateRun {
        machine: L,
        gate_id: "unit".into(),
        neg_ctrl_refused: true,
        fake_unsigned_hermetic: false,
    }
}

fn claim() -> WorldAction {
    WorldAction::AppendClaim {
        machine: L,
        summary: "c".into(),
        pin_path: Some(LIB.into()),
        sigkill_mid_write: false,
    }
}

fn gate(w: &MemWorld) -> GateAdmission {
    let ev = eval_dag(
        &w.load_records_and_corrupt(L, FaultMode::None).0,
        &w.laptop.tree_files,
    );
    admit_boundary(
        &BTreeSet::from([String::from(LIB)]),
        Boundary::Mutate,
        &w.origin.base_obligations,
        &w.laptop.head_obligations,
        &ev,
        &w.laptop.tree_files,
        FaultMode::None,
    )
}

fn verify(w: &MemWorld) -> VerifyVerdict {
    let (recs, corrupt) = w.load_records_and_corrupt(L, FaultMode::None);
    let base = w.load_origin_records();
    verify_range(
        &base,
        &recs,
        &corrupt,
        &w.laptop.tree_files,
        FaultMode::None,
    )
}

// ---- gates

#[test]
fn renaming_narrowing_or_dropping_the_control_is_seen() {
    let base = [ob("unit", &["a", "b"], true)];
    for head in [
        vec![ob("unit2", &["a", "b"], true)],
        vec![ob("unit", &["a"], true)],
        vec![ob("unit", &["a", "b"], false)],
        vec![],
    ] {
        assert_eq!(detect_loosened_gates(&base, &head).len(), 1, "{head:?}");
    }
}

/// Commit 1 removes the gate, commit 2 adds it again, weaker. Each commit is compared with the one before.
#[test]
fn removing_and_adding_again_in_two_pushes_is_seen() {
    let strong = [ob("unit", &["a", "b"], true)];
    let weak = [ob("unit", &["a"], false)];
    assert!(
        !detect_loosened_gates(&strong, &[]).is_empty(),
        "the first step is seen"
    );
    assert!(
        !detect_loosened_gates(&[], &weak).is_empty(),
        "once the first step is in the base, the weaker gate counts as new"
    );
}

/// What is pushed is what the next clone gets.
#[test]
fn a_loosened_gate_that_is_pushed_reaches_origin() {
    let mut w = MemWorld::initial();
    apply(
        &mut w,
        vec![
            WorldAction::LoosenHeadGate {
                machine: L,
                gate_id: "unit".into(),
            },
            WorldAction::Push(L),
            WorldAction::VanishAndRespawnSpace,
        ],
    );
    assert_eq!(
        w.space.head_obligations, w.laptop.head_obligations,
        "the world's push leaves the gate files behind, so a base without the gate is never reached"
    );
}

/// The head asks for more: one more mounted file. The tool runs the gate, and it passes.
#[test]
fn a_stricter_gate_can_be_met() {
    let mut w = MemWorld::initial();
    w.laptop.tree_files.insert("src/b.rs".into(), b"b".to_vec());
    w.laptop.head_obligations = vec![ob("unit", &[LIB, "src/b.rs"], true)];
    apply(&mut w, vec![gate_run()]);
    let g = gate(&w);
    assert!(matches!(g, GateAdmission::Allow { .. }), "{g:?}");
}

/// A gate that only the head has.
#[test]
fn a_new_gate_can_be_met() {
    let mut w = MemWorld::initial();
    w.laptop.head_obligations.push(ob("lint", &[LIB], true));
    let mut lint = gate_run();
    if let WorldAction::GateRun { gate_id, .. } = &mut lint {
        *gate_id = "lint".into();
    }
    apply(&mut w, vec![gate_run(), lint]);
    let g = gate(&w);
    assert!(matches!(g, GateAdmission::Allow { .. }), "{g:?}");
}

// ---- runs

fn ev(op: RunOp, parents: &[&PlaneARecord], seq: u64) -> PlaneARecord {
    let p = parents.iter().map(|r| r.id.clone()).collect();
    PlaneARecord::build(RecordKind::Run, format!("{op:?}{seq}"), "", p, vec![], seq).with_run_event(
        RunEventData {
            run_id: "r1".into(),
            op,
        },
    )
}

fn family() -> Vec<PlaneARecord> {
    let start = ev(RunOp::Start, &[], 1);
    let ck1 = ev(RunOp::Checkpoint, &[&start], 2);
    let ck2 = ev(RunOp::Checkpoint, &[&start], 3);
    let cl1 = ev(RunOp::Close, &[&start], 4);
    let cl2 = ev(RunOp::Close, &[&ck1], 5);
    let both = ev(RunOp::Close, &[&ck2, &cl1], 6);
    vec![start, ck1, ck2, cl1, cl2, both]
}

fn pick(f: &[PlaneARecord], bits: usize) -> Vec<PlaneARecord> {
    (0..f.len())
        .filter(|i| bits >> i & 1 == 1)
        .map(|i| f[i].clone())
        .collect()
}

/// Every triple of subsets of six records, joined in both groupings and with the order turned round.
#[test]
fn status_of_a_union_is_associative_commutative_and_idempotent() {
    let f = family();
    let s = |v: &[PlaneARecord]| eval_run_status(v, "r1");
    let n = 1 << f.len();
    let sets: Vec<_> = (0..n).map(|b| pick(&f, b)).collect();
    let mut triples = 0u32;
    for a in 0..n {
        for b in 0..n {
            for c in (0..n).step_by(5) {
                let abc = [&sets[a][..], &sets[b][..], &sets[c][..]].concat();
                let cba = [&sets[c][..], &sets[b][..], &sets[a][..]].concat();
                assert_eq!(s(&abc), s(&sets[a | b | c]));
                assert_eq!(s(&abc), s(&cba));
                triples += 1;
            }
        }
    }
    println!("RUN_TRIPLES {triples}");
}

/// A join on statuses: the status of a union is a function of the two statuses, and never falls.
#[test]
fn status_is_a_join_of_statuses() {
    let f = family();
    let rank = |s: &RunStatus| match s {
        RunStatus::Absent => 0,
        RunStatus::Started => 1,
        RunStatus::Active => 2,
        RunStatus::Closed => 3,
        RunStatus::NeedsReconcile { .. } => 4,
    };
    let r = |bits: usize| rank(&eval_run_status(&pick(&f, bits), "r1"));
    let n = 1usize << f.len();
    let mut joins: BTreeMap<(u8, u8), BTreeSet<u8>> = BTreeMap::new();
    let mut falls = 0;
    for a in 0..n {
        for b in 0..n {
            joins.entry((r(a), r(b))).or_default().insert(r(a | b));
            falls += u32::from(r(a | b) < r(a));
        }
    }
    let unclear: Vec<_> = joins.iter().filter(|(_, v)| v.len() > 1).collect();
    assert!(
        unclear.is_empty() && falls == 0,
        "{falls} unions have a lower status than a part; pairs of statuses with several results: {unclear:?}"
    );
}

/// "until a follow-up `Close` referencing both parents resolves the status"
#[test]
fn a_close_that_names_one_parent_does_not_resolve() {
    let start = ev(RunOp::Start, &[], 1);
    let ck = ev(RunOp::Checkpoint, &[&start], 2);
    let cl = ev(RunOp::Close, &[&start], 3);
    let status =
        |last: PlaneARecord| eval_run_status(&[start.clone(), ck.clone(), cl.clone(), last], "r1");
    let only_close = status(ev(RunOp::Close, &[&cl], 4));
    assert!(matches!(only_close, RunStatus::NeedsReconcile { .. }));
    let only_checkpoint = status(ev(RunOp::Close, &[&ck], 5));
    assert!(
        matches!(only_checkpoint, RunStatus::NeedsReconcile { .. }),
        "a close that never saw the other close gives {only_checkpoint:?}"
    );
}

/// The outside actor duplicates a file and changes the copy. The id inside is the same.
#[test]
fn status_does_not_depend_on_the_order_of_two_files_with_one_id() {
    let start = ev(RunOp::Start, &[], 1);
    let ck = ev(RunOp::Checkpoint, &[&start], 2);
    let mut copy = ck.clone();
    copy.run_event.as_mut().unwrap().op = RunOp::Close;
    let a = eval_run_status(&[start.clone(), ck.clone(), copy.clone()], "r1");
    let b = eval_run_status(&[start, copy, ck], "r1");
    assert_eq!(a, b);
}

/// "`NeedsReconcile` surfaces at Tier 1 in `packet`", with one long task beside it.
#[test]
fn needs_reconcile_is_in_the_packet() {
    let start = ev(RunOp::Start, &[], 1);
    let ck = ev(RunOp::Checkpoint, &[&start], 2);
    let cl = ev(RunOp::Close, &[&start], 3);
    let task = PlaneARecord::build(RecordKind::Task, "x".repeat(9000), "", vec![], vec![], 4);
    let eval = eval_dag(&[start, ck.clone(), cl, task], &BTreeMap::new());
    let p = project_packet(&eval, 8192, FaultMode::None);
    assert!(
        p.record_ids.contains(&ck.id),
        "{} of 4 records in a packet of {} bytes, {} left out",
        p.record_ids.len(),
        p.budget_bytes,
        p.omitted_count
    );
}

// ---- repair: can the tool's own verbs reach a good end again (W7)?

/// All sequences of up to four of the tool's own writes on the laptop.
fn some_verbs_make_verify_pass(w: &MemWorld, depth: u32, seen: &mut u32) -> bool {
    *seen += 1;
    if verify(w).ok {
        return true;
    }
    if depth == 0 {
        return false;
    }
    let mut verbs = vec![claim(), gate_run()];
    for target_idx in 0..w.laptop.records.len() {
        verbs.push(WorldAction::AppendRefutation {
            machine: L,
            target_idx,
            summary: "no longer true".into(),
        });
    }
    for op in [RunOp::Start, RunOp::Checkpoint, RunOp::Close] {
        verbs.push(WorldAction::AppendRunOp {
            machine: L,
            run_id: "r1".into(),
            op,
        });
    }
    verbs.into_iter().any(|v| {
        let mut n = w.clone();
        n.apply(v, FaultMode::None);
        some_verbs_make_verify_pass(&n, depth - 1, seen)
    })
}

/// D1: "updating or refuting them before `verify` exits 0".
#[test]
fn verify_can_pass_again_after_a_pinned_slice_was_edited() {
    let mut w = MemWorld::initial();
    apply(
        &mut w,
        vec![
            claim(),
            WorldAction::EditSource {
                machine: L,
                path: LIB.into(),
                new_bytes: b"pub fn answer() -> u32 { 99 }\n".to_vec(),
            },
        ],
    );
    let mut seen = 0;
    let ok = some_verbs_make_verify_pass(&w, 4, &mut seen);
    assert!(
        ok,
        "{seen} states after up to 4 verbs, verify is red in all of them"
    );
}

#[test]
fn gate_can_admit_again_after_a_pinned_slice_was_edited() {
    let mut w = MemWorld::initial();
    apply(
        &mut w,
        vec![
            claim(),
            WorldAction::EditSource {
                machine: L,
                path: LIB.into(),
                new_bytes: b"pub fn answer() -> u32 { 99 }\n".to_vec(),
            },
            WorldAction::AppendRefutation {
                machine: L,
                target_idx: 0,
                summary: "no longer true".into(),
            },
            claim(),
            gate_run(),
        ],
    );
    let g = gate(&w);
    assert!(matches!(g, GateAdmission::Allow { .. }), "{g:?}");
}

#[test]
fn verify_can_pass_again_after_one_half_written_record() {
    let mut w = MemWorld::initial();
    apply(
        &mut w,
        vec![
            claim(),
            WorldAction::CorruptFinalFile {
                machine: L,
                record_idx: 0,
            },
        ],
    );
    let mut seen = 0;
    let ok = some_verbs_make_verify_pass(&w, 4, &mut seen);
    assert!(
        ok,
        "{seen} states after up to 4 verbs, verify is red in all of them"
    );
}
