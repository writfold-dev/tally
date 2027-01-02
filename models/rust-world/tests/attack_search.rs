//! Attack on the world sketch: how far the search goes, and what its controls rest on.

use std::collections::BTreeMap;

use proptest::prelude::*;
use proptest::strategy::ValueTree;
use proptest::test_runner::{Config, TestRunner};
use tally_v1_world_sketch::bfs::{BfsConfig, run_bounded_bfs};
use tally_v1_world_sketch::mem_world::{MachineId, MemWorld, WorldAction};
use tally_v1_world_sketch::model::{FaultMode, RecordKind, RunOp, eval_dag};

const L: MachineId = MachineId::Laptop;
const S: MachineId = MachineId::Space;
const LIB: &str = "src/lib.rs";

/// The depth is a bound too. If a deeper search visits more states, the shallower one was cut.
#[test]
fn a_search_cut_by_its_depth_is_not_called_exhausted() {
    let mut seen = Vec::new();
    for max_depth in 2..=5 {
        let cfg = BfsConfig {
            max_depth,
            max_states: 400_000,
        };
        let r = run_bounded_bfs(cfg, FaultMode::None);
        println!(
            "DEPTH {max_depth} states={} exhausted={} violation={:?}",
            r.states_visited, r.exhausted, r.violation
        );
        seen.push((max_depth, r.states_visited, r.exhausted));
    }
    for w in seen.windows(2) {
        let ((d, n, done), (_, more, _)) = (w[0], w[1]);
        assert!(
            !done || more == n,
            "depth {d}: {n} states, `exhausted`, and {more} one deeper"
        );
    }
}

fn claim(machine: MachineId, crash: bool) -> WorldAction {
    WorldAction::AppendClaim {
        machine,
        summary: "x".into(),
        pin_path: Some(LIB.into()),
        sigkill_mid_write: crash,
    }
}

/// The tool keeps the record in a local cache. The harness is the ordinary one, which does not know it.
#[test]
fn the_local_cache_fault_is_red_without_help_from_the_harness() {
    let mut w = MemWorld::initial();
    w.apply(claim(S, false), FaultMode::StoreRecordOnlyInLocalCache);
    w.apply(WorldAction::Push(S), FaultMode::None);
    w.apply(WorldAction::VanishAndRespawnSpace, FaultMode::None);
    w.apply(WorldAction::Pull(L), FaultMode::None);
    let left = [L, S]
        .map(|m| w.load_records_and_corrupt(m, FaultMode::None).0.len())
        .iter()
        .sum::<usize>();
    assert_eq!(
        left, 0,
        "set-up: the pushed record is lost on both machines"
    );
    let seen = w.check_invariants(FaultMode::None, &mut Default::default());
    assert!(
        seen.is_err(),
        "a recorded and pushed claim is lost, and no statement fires"
    );
}

/// A fresh clone that comes up empty, and one that answers differently from the laptop.
#[test]
fn an_empty_fresh_clone_is_red() {
    let mut w = MemWorld::initial();
    w.apply(claim(L, false), FaultMode::None);
    w.apply(WorldAction::Push(L), FaultMode::None);
    w.apply(WorldAction::VanishAndRespawnSpace, FaultMode::None);
    w.space.records.clear();
    let seen = w.check_invariants(FaultMode::None, &mut Default::default());
    assert!(
        seen.is_err(),
        "O3 promises identical standing on a fresh clone; no statement compares them"
    );
}

/// A crash leaves a name in a list that no reader looks at.
#[test]
fn what_a_crash_leaves_is_in_the_store_that_is_read() {
    let mut w = MemWorld::initial();
    w.apply(claim(L, true), FaultMode::None);
    println!(
        "after the crash: records={:?} debris={:?}",
        w.laptop.records, w.laptop.tmp_debris
    );
    assert!(
        w.laptop.records.keys().any(|k| k.starts_with(".tmp-")),
        "the debris is kept apart from the store, so `ignored by readers` is never tried"
    );
}

fn machine() -> impl Strategy<Value = MachineId> {
    prop_oneof![Just(L), Just(S)]
}

/// The weights and lengths of the suite's own generator.
fn action() -> impl Strategy<Value = WorldAction> {
    let edit = |machine, bytes: String| WorldAction::EditSource {
        machine,
        path: LIB.into(),
        new_bytes: bytes.into_bytes(),
    };
    prop_oneof![
        4 => (machine(), any::<bool>(), 0u8..8).prop_map(|(m, c, t)| WorldAction::AppendClaim {
            machine: m, summary: format!("claim-{t}"), pin_path: Some(LIB.into()), sigkill_mid_write: c }),
        3 => (machine(), prop_oneof![Just(RunOp::Start), Just(RunOp::Checkpoint), Just(RunOp::Close)])
            .prop_map(|(m, op)| WorldAction::AppendRunOp { machine: m, run_id: "r1".into(), op }),
        2 => machine().prop_map(|m| WorldAction::LoosenHeadGate { machine: m, gate_id: "unit".into() }),
        1 => (machine(), 0usize..4).prop_map(|(m, i)| WorldAction::CorruptFinalFile { machine: m, record_idx: i }),
        2 => (machine(), 0usize..4, 0u8..4).prop_map(|(m, i, t)| WorldAction::AppendRefutation {
            machine: m, target_idx: i, summary: format!("refute-{t}") }),
        3 => (machine(), any::<bool>(), any::<bool>()).prop_map(|(m, n, f)| WorldAction::GateRun {
            machine: m, gate_id: "unit".into(), neg_ctrl_refused: n, fake_unsigned_hermetic: f }),
        3 => machine().prop_map(WorldAction::Push),
        3 => machine().prop_map(WorldAction::Pull),
        2 => Just(WorldAction::VanishAndRespawnSpace),
        2 => (machine(), 0u8..3).prop_map(move |(m, v)|
            edit(m, format!("pub fn answer() -> u32 {{ {} }}\n", 42 + u32::from(v)))),
        2 => machine().prop_map(|m| WorldAction::ShiftSource {
            machine: m, path: LIB.into(), prefix: b"// shifted\n".to_vec() }),
        1 => machine().prop_map(|m| WorldAction::DeleteSource { machine: m, path: LIB.into() }),
        1 => (machine(), 0usize..4).prop_map(|(m, i)| WorldAction::TamperRecord { machine: m, record_idx: i }),
        1 => (machine(), 0usize..4).prop_map(|(m, i)| WorldAction::DropBaseRecord { machine: m, record_idx: i }),
    ]
}

/// Shares of the windows that the charter is about, in 10,000 schedules. Prints; asserts a floor of 1%.
#[test]
fn schedules_reach_the_windows() {
    let strat = proptest::collection::vec(action(), 5..18);
    let mut runner = TestRunner::new(Config::default());
    let mut hit: BTreeMap<&str, u32> = BTreeMap::new();
    for w in [
        "space is destroyed with unpushed records",
        "crash, and later a push that adds a record from the same machine",
        "edit after a gate was admissible, before the next check",
        "a refutation made on one machine refutes a claim on the other",
        "a record whose parent is missing",
        "a parent cycle",
        "chain of three records",
        "two run records about one run",
    ] {
        hit.insert(w, 0);
    }
    for _ in 0..10_000 {
        let schedule = strat.new_tree(&mut runner).unwrap().current();
        let mut w = MemWorld::initial();
        let mut got = std::collections::BTreeSet::new();
        let mut crashed = [false; 2];
        for a in schedule {
            let idx = |m: &MachineId| usize::from(*m == S);
            let allowed = |w: &MemWorld, m| {
                let mut e = Default::default();
                let _ = m;
                let _ = w.check_invariants(FaultMode::None, &mut e);
                e.gate_allowed > 0
            };
            match &a {
                WorldAction::VanishAndRespawnSpace
                    if w.space
                        .records
                        .keys()
                        .any(|k| !w.origin.records.contains_key(k)) =>
                {
                    got.insert("space is destroyed with unpushed records");
                }
                WorldAction::AppendClaim {
                    machine,
                    sigkill_mid_write: true,
                    ..
                } => crashed[idx(machine)] = true,
                WorldAction::EditSource { machine, .. } if allowed(&w, *machine) => {
                    got.insert("edit after a gate was admissible, before the next check");
                }
                _ => {}
            }
            let before = w.origin.records.len();
            let push = if let WorldAction::Push(m) = &a {
                Some(idx(m))
            } else {
                None
            };
            w.apply(a, FaultMode::None);
            if push.is_some_and(|i| crashed[i]) && w.origin.records.len() > before {
                got.insert("crash, and later a push that adds a record from the same machine");
            }
            for m in [L, S] {
                let recs = w.load_records_and_corrupt(m, FaultMode::None).0;
                let ev = eval_dag(&recs, &w.clone_ref(m).tree_files);
                let other = w.clone_ref(if m == L { S } else { L });
                for r in &recs {
                    for p in &r.parents {
                        let Some(pr) = ev.get(p) else {
                            got.insert("a record whose parent is missing");
                            continue;
                        };
                        if pr.record.parents.iter().any(|g| ev.contains_key(g)) {
                            got.insert("chain of three records");
                        }
                        if pr.record.parents.contains(&r.id) {
                            got.insert("a parent cycle");
                        }
                        let here = format!("{}.json", r.id);
                        if r.kind == RecordKind::Refutation
                            && other.records.contains_key(&format!("{p}.json"))
                            && !other.records.contains_key(&here)
                        {
                            got.insert(
                                "a refutation made on one machine refutes a claim on the other",
                            );
                        }
                    }
                }
                if recs.iter().filter(|r| r.kind == RecordKind::Run).count() > 1 {
                    got.insert("two run records about one run");
                }
            }
        }
        for g in got {
            *hit.get_mut(g).unwrap() += 1;
        }
    }
    for (k, n) in &hit {
        println!("WINDOW {n:6} of 10000  {k}");
    }
    let low: Vec<_> = hit.iter().filter(|(_, n)| **n < 100).collect();
    assert!(low.is_empty(), "under 1%: {low:?}");
}
