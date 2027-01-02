//! Full Step-4b executable multi-machine world test suite (`W1`–`W10`).

use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;

use proptest::prelude::*;
use tempfile::TempDir;

use tally_v1_world_sketch::bfs::{BfsConfig, run_bounded_bfs};
use tally_v1_world_sketch::fs_replay::run_real_git_multi_machine_replay;
use tally_v1_world_sketch::mem_world::{MachineId, MemWorld, StepEvents, WorldAction};
use tally_v1_world_sketch::model::FaultMode;

#[test]
fn exhaustive_bfs_multi_machine_with_sigkill_and_vanish() {
    let report = run_bounded_bfs(
        BfsConfig {
            max_depth: 4,
            max_states: 50_000,
        },
        FaultMode::None,
    );
    println!(
        "BFS_SUMMARY states={} transitions={} sigkill={} vanish={} merges={} exhausted={}",
        report.states_visited,
        report.transitions_explored,
        report.sigkill_transitions,
        report.vanish_transitions,
        report.conflict_free_merges,
        report.exhausted
    );
    report.assert_exhausted_clean();
    assert!(
        report.conflict_free_merges > 0,
        "BFS must observe conflict-free concurrent laptop/space merges"
    );
}

#[test]
fn standing_negative_controls_all_six_mutants_fail_red() {
    let mutants = [
        FaultMode::SkipContentHashVerify,
        FaultMode::SkipBaseMonotonicity,
        FaultMode::TrustUnsignedHermeticBypass,
        FaultMode::IgnoreStalePinInGate,
        FaultMode::StoreRecordOnlyInLocalCache,
        FaultMode::IgnorePacketByteBudget,
    ];

    for fault in mutants {
        let report = run_bounded_bfs(
            BfsConfig {
                max_depth: 4,
                max_states: 50_000,
            },
            fault,
        );
        assert!(
            report.violation.is_some(),
            "Standing negative control mutant {fault:?} MUST fail RED, but passed!"
        );
        println!(
            "MUTANT_CAUGHT_RED {:?} => {}",
            fault,
            report.violation.as_deref().unwrap_or("")
        );
    }
}

fn arb_machine() -> impl Strategy<Value = MachineId> {
    prop_oneof![Just(MachineId::Laptop), Just(MachineId::Space)]
}

fn arb_action() -> impl Strategy<Value = WorldAction> {
    prop_oneof![
        5 => (arb_machine(), any::<bool>(), 0u8..8).prop_map(|(m, crash, tag)| {
            WorldAction::AppendClaim {
                machine: m,
                summary: format!("claim-{tag}"),
                pin_path: Some(String::from("src/lib.rs")),
                sigkill_mid_write: crash,
            }
        }),
        2 => (arb_machine(), 0usize..4, 0u8..4).prop_map(|(m, idx, tag)| {
            WorldAction::AppendRefutation {
                machine: m,
                target_idx: idx,
                summary: format!("refute-{tag}"),
            }
        }),
        3 => (arb_machine(), any::<bool>(), any::<bool>()).prop_map(|(m, neg, fake)| {
            WorldAction::GateRun {
                machine: m,
                gate_id: String::from("unit"),
                neg_ctrl_refused: neg,
                fake_unsigned_hermetic: fake,
            }
        }),
        3 => arb_machine().prop_map(WorldAction::Push),
        3 => arb_machine().prop_map(WorldAction::Pull),
        2 => Just(WorldAction::VanishAndRespawnSpace),
        2 => (arb_machine(), 0u8..3).prop_map(|(m, v)| WorldAction::EditSource {
            machine: m,
            path: String::from("src/lib.rs"),
            new_bytes: format!("pub fn answer() -> u32 {{ {} }}\n", 42 + u32::from(v)).into_bytes(),
        }),
        2 => arb_machine().prop_map(|m| WorldAction::ShiftSource {
            machine: m,
            path: String::from("src/lib.rs"),
            prefix: b"// shifted\n".to_vec(),
        }),
        1 => arb_machine().prop_map(|m| WorldAction::DeleteSource {
            machine: m,
            path: String::from("src/lib.rs"),
        }),
        1 => (arb_machine(), 0usize..4).prop_map(|(m, idx)| WorldAction::TamperRecord {
            machine: m,
            record_idx: idx,
        }),
        1 => (arb_machine(), 0usize..4).prop_map(|(m, idx)| WorldAction::DropBaseRecord {
            machine: m,
            record_idx: idx,
        }),
    ]
}

#[derive(Default)]
struct CoverageCounts {
    total_schedules: usize,
    conflict_free_merges: usize,
    ephemeral_vanishes: usize,
    sigkill_recoveries: usize,
    tamper_or_drop_hits: usize,
    pin_ok_hits: usize,
    pin_moved_hits: usize,
    pin_stale_hits: usize,
    pin_gone_hits: usize,
    gate_allow_hits: usize,
    gate_refuse_hits: usize,
    packet_checks: usize,
}

#[test]
fn ten_thousand_schedule_proptest_with_joint_coverage_floors() {
    let mut runner =
        proptest::test_runner::TestRunner::new(proptest::test_runner::Config::with_cases(10_000));
    let strategy = proptest::collection::vec(arb_action(), 4..16);
    let counts = RefCell::new(CoverageCounts::default());

    let res = runner.run(&strategy, |schedule| {
        let mut world = MemWorld::initial();
        let mut agg = StepEvents::default();
        for action in schedule {
            let step_ev = world.apply(action, FaultMode::None);
            agg.merge_from(&step_ev);
            world
                .check_invariants(FaultMode::None, &mut agg)
                .map_err(TestCaseError::fail)?;
        }
        let mut c = counts.borrow_mut();
        c.total_schedules += 1;
        if agg.conflict_free_merge > 0 {
            c.conflict_free_merges += 1;
        }
        if agg.ephemeral_vanish_respawn > 0 {
            c.ephemeral_vanishes += 1;
        }
        if agg.sigkill_debris_created > 0 {
            c.sigkill_recoveries += 1;
        }
        if agg.tamper_or_drop_injected > 0 {
            c.tamper_or_drop_hits += 1;
        }
        if agg.saw_pin_ok > 0 {
            c.pin_ok_hits += 1;
        }
        if agg.saw_pin_moved > 0 {
            c.pin_moved_hits += 1;
        }
        if agg.saw_pin_stale > 0 {
            c.pin_stale_hits += 1;
        }
        if agg.saw_pin_gone > 0 {
            c.pin_gone_hits += 1;
        }
        if agg.gate_allowed > 0 {
            c.gate_allow_hits += 1;
        }
        if agg.gate_refused > 0 {
            c.gate_refuse_hits += 1;
        }
        if agg.packet_checked > 0 {
            c.packet_checks += 1;
        }
        Ok(())
    });

    assert!(res.is_ok(), "proptest found counterexample: {res:?}");
    let c = counts.into_inner();
    println!(
        "PROPTEST_10K_COVERAGE schedules={} merges={} vanish={} sigkill={} tamper_drop={} pin_ok={} pin_moved={} pin_stale={} pin_gone={} gate_allow={} gate_refuse={} packet={}",
        c.total_schedules,
        c.conflict_free_merges,
        c.ephemeral_vanishes,
        c.sigkill_recoveries,
        c.tamper_or_drop_hits,
        c.pin_ok_hits,
        c.pin_moved_hits,
        c.pin_stale_hits,
        c.pin_gone_hits,
        c.gate_allow_hits,
        c.gate_refuse_hits,
        c.packet_checks
    );

    assert_eq!(c.total_schedules, 10_000);
    assert!(c.conflict_free_merges >= 300, "low merge coverage");
    assert!(
        c.ephemeral_vanishes >= 3_000,
        "low ephemeral vanish coverage"
    );
    assert!(c.sigkill_recoveries >= 3_000, "low sigkill debris coverage");
    assert!(c.tamper_or_drop_hits >= 1_000, "low tamper/drop coverage");
    assert!(c.pin_ok_hits >= 4_000, "low PinStatus::Ok coverage");
    assert!(c.pin_moved_hits >= 500, "low PinStatus::Moved coverage");
    assert!(c.pin_stale_hits >= 500, "low PinStatus::Stale coverage");
    assert!(c.pin_gone_hits >= 300, "low PinStatus::Gone coverage");
    assert!(
        c.gate_allow_hits >= 1_000,
        "low GateAdmission::Allow coverage"
    );
    assert!(
        c.gate_refuse_hits >= 5_000,
        "low GateAdmission::Refuse coverage"
    );
    assert_eq!(c.packet_checks, 10_000);
}

#[test]
fn real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate() {
    let outcome = run_real_git_multi_machine_replay().expect("real git replay must succeed");
    assert_eq!(outcome.merged_record_count, 5);
    assert_eq!(outcome.fresh_space_packet_records, 5);
    assert!(outcome.tamper_detected);
    assert!(outcome.stale_pin_refused_gate);

    let tmp = TempDir::new().expect("tempdir");
    let facts_path = tmp.path().join("observed-facts.jsonl");
    std::fs::write(&facts_path, &outcome.facts_jsonl).expect("write facts.jsonl");

    // Verify directly against `froe check froe.toml --facts <path>` when `FROE_BIN` is set
    // or `froe` is installed on PATH.
    let froe_bin = std::env::var("FROE_BIN").map_or_else(|_| PathBuf::from("froe"), PathBuf::from);
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("repo root")
        .to_path_buf();
    let manifest = repo_root.join("froe.toml");

    if manifest.exists()
        && let Ok(out) = Command::new(&froe_bin)
            .args([
                "check",
                manifest.to_str().expect("manifest utf8"),
                "--facts",
                facts_path.to_str().expect("facts utf8"),
            ])
            .output()
    {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        println!("FROE_FACTS_CHECK:\n{stdout}");
        assert_eq!(
            out.status.code(),
            Some(0),
            "froe check --facts failed:\nstdout={stdout}\nstderr={stderr}"
        );
        assert!(stdout.contains("facts verified"));
    }
}
