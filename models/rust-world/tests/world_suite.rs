//! Full Step-4b executable multi-machine world & Round-1 regression test suite (`#39`–`#51`).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::Command;

use proptest::prelude::*;
use tempfile::TempDir;

use tally_v1_world_sketch::bfs::{BfsConfig, run_bounded_bfs, run_truly_exhaustive_small_bfs};
use tally_v1_world_sketch::fs_replay::{
    DiffGitOp, check_git_differential_sequence, run_real_git_multi_machine_replay,
};
use tally_v1_world_sketch::mem_world::{
    CrashPoint, MachineId, MemWorld, StepEvents, WorldAction, default_unit_obligation,
};
use tally_v1_world_sketch::model::{
    AckLoosenedGate, Boundary, CommitSnapshot, FaultMode, GateAdmission, GateCheckInput,
    GateReceiptData, Obligation, PlaneARecord, RecordKind, RunEventData, RunOp, RunStatus,
    SlicePin, Standing, StoredRecord, VerifyFailure, admit_boundary, compute_mounted_digest,
    detect_loosened_gates, eval_dag, eval_run_status, obligation_digest, project_packet,
    verify_range,
};

#[test]
fn exhaustive_bfs_small_world_truly_exhausted() {
    let report = run_truly_exhaustive_small_bfs(FaultMode::None);
    println!(
        "BFS_TRULY_EXHAUSTED states={} transitions={} depth_pruned={} bound_hit={} sigkill={} power_loss={} vanish={} merges={} exhausted={}",
        report.states_visited,
        report.transitions_explored,
        report.depth_pruned_states,
        report.bound_hit,
        report.sigkill_transitions,
        report.power_loss_transitions,
        report.vanish_transitions,
        report.conflict_free_merges,
        report.exhausted
    );
    report.assert_truly_exhausted_clean();
    assert!(report.sigkill_transitions > 0);
    assert!(report.power_loss_transitions > 0);
    assert!(report.vanish_transitions > 0);
}

#[test]
fn bounded_bfs_full_multi_machine_alphabet_reports_depth_cap_honestly() {
    let report = run_bounded_bfs(
        BfsConfig {
            max_depth: 3,
            max_states: 50_000,
        },
        FaultMode::None,
    );
    println!(
        "BFS_BOUNDED states={} transitions={} depth_pruned={} bound_hit={} exhausted={} sigkill={} power_loss={} vanish={} loosened_gates={}",
        report.states_visited,
        report.transitions_explored,
        report.depth_pruned_states,
        report.bound_hit,
        report.exhausted,
        report.sigkill_transitions,
        report.power_loss_transitions,
        report.vanish_transitions,
        report.loosened_gate_transitions,
    );
    report.assert_bounded_clean();
    assert!(
        report.depth_pruned_states > 0 && !report.exhausted,
        "#48: depth-capped BFS MUST report depth_pruned_states > 0 and exhausted = false"
    );
}

#[test]
fn standing_negative_controls_all_eight_mutants_fail_red() {
    let mutants = [
        FaultMode::SkipContentHashVerify,
        FaultMode::SkipBaseMonotonicity,
        FaultMode::TrustUnsignedHermeticBypass,
        FaultMode::IgnoreStalePinInGate,
        FaultMode::EvaluateOnlyHeadGates,
        FaultMode::StoreRecordOnlyInLocalCache,
        FaultMode::IgnorePacketByteBudget,
        FaultMode::SkipTmpFilterInReader,
    ];

    for fault in mutants {
        let report = run_bounded_bfs(
            BfsConfig {
                max_depth: 3,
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

/// Regression test for `#39`: resolving a stale pin via `--supersedes` or `Refutation`
/// restores green `verify_range` and `gate check`.
fn assert_verify_and_admit_green(
    stored: &[StoredRecord],
    ob: &Obligation,
    changed: &BTreeSet<String>,
    tree: &BTreeMap<String, Vec<u8>>,
) {
    assert!(
        verify_range(
            &[CommitSnapshot {
                records: stored.to_vec()
            }],
            &[],
            tree,
            FaultMode::None
        )
        .ok
    );
    assert!(matches!(
        admit_boundary(&GateCheckInput {
            changed_paths: changed,
            boundary: Boundary::Mutate,
            base_obligations: std::slice::from_ref(ob),
            head_obligations: std::slice::from_ref(ob),
            acks: &[],
            stored_records: stored,
            corrupt_final_files: &[],
            tree_files: tree,
            fault: FaultMode::None,
        }),
        GateAdmission::Allow { .. }
    ));
}

#[test]
fn issue_39_controllability_supersede_and_refute() {
    let mut tree = BTreeMap::new();
    let orig = b"pub fn answer() -> u32 { 42 }\n";
    let edited = b"pub fn answer() -> u32 { 99 }\n";
    tree.insert(String::from("src/lib.rs"), edited.to_vec());

    let old_pin = SlicePin::from_live("src/lib.rs", orig, 0, 29).unwrap();
    let old_claim = PlaneARecord::build(
        RecordKind::Claim,
        "answer is 42",
        "",
        vec![],
        vec![old_pin],
        1,
    );
    let new_pin = SlicePin::from_live("src/lib.rs", edited, 0, 29).unwrap();
    let superseding_claim = PlaneARecord::build(
        RecordKind::Claim,
        "answer is now 99",
        "",
        vec![],
        vec![new_pin],
        2,
    )
    .with_supersedes(vec![old_claim.id.clone()]);
    let ob = default_unit_obligation();
    let receipt = PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 3)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("unit"),
            obligation_digest: obligation_digest(&ob).to_hex(),
            mounted_digest: compute_mounted_digest(&tree, &ob.mount_globs).to_hex(),
            exit_zero: true,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/lib.rs"));

    let stored = vec![
        StoredRecord::canonical(old_claim.clone()),
        StoredRecord::canonical(superseding_claim),
        StoredRecord::canonical(receipt.clone()),
    ];
    assert_verify_and_admit_green(&stored, &ob, &changed, &tree);

    let refutation = PlaneARecord::build(
        RecordKind::Refutation,
        "42 was replaced by 99",
        "",
        vec![old_claim.id.clone()],
        vec![],
        4,
    );
    let stored_ref = vec![
        StoredRecord::canonical(old_claim),
        StoredRecord::canonical(refutation),
        StoredRecord::canonical(receipt),
    ];
    assert_verify_and_admit_green(&stored_ref, &ob, &changed, &tree);
}

/// Regression tests for `#41`: schema tamper, renamed filename, intermediate-commit drop.
#[test]
fn issue_41_verify_range_hardening() {
    let mut tree = BTreeMap::new();
    let edited = b"pub fn answer() -> u32 { 99 }\n";
    tree.insert(String::from("src/lib.rs"), edited.to_vec());

    let clean = PlaneARecord::build(RecordKind::Claim, "c", "", vec![], vec![], 10);
    let mut bad_schema = clean.clone();
    bad_schema.schema = String::from("evil.schema.v9");
    let v_schema = verify_range(
        &[CommitSnapshot {
            records: vec![StoredRecord::canonical(bad_schema)],
        }],
        &[],
        &tree,
        FaultMode::None,
    );
    assert!(
        v_schema
            .failures
            .iter()
            .any(|f| matches!(f, VerifyFailure::InvalidSchema { .. }))
    );

    let renamed = StoredRecord {
        filename: String::from("0000000000000000.json"),
        record: clean.clone(),
    };
    let v_ren = verify_range(
        &[CommitSnapshot {
            records: vec![renamed],
        }],
        &[],
        &tree,
        FaultMode::None,
    );
    assert!(
        v_ren
            .failures
            .iter()
            .any(|f| matches!(f, VerifyFailure::FilenameIdMismatch { .. }))
    );

    let c0 = CommitSnapshot { records: vec![] };
    let c1 = CommitSnapshot {
        records: vec![StoredRecord::canonical(clean)],
    };
    let c2 = CommitSnapshot { records: vec![] };
    let v_mid = verify_range(&[c0, c1, c2], &[], &tree, FaultMode::None);
    assert!(
        v_mid
            .failures
            .iter()
            .any(|f| matches!(f, VerifyFailure::BaseRecordRemoved { .. }))
    );
}

/// Regression tests for `#42`: tampered refutation and missing mounted file.
#[test]
fn issue_42_gate_check_hardening() {
    let mut tree = BTreeMap::new();
    let edited = b"pub fn answer() -> u32 { 99 }\n";
    tree.insert(String::from("src/lib.rs"), edited.to_vec());
    let ob = default_unit_obligation();
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/lib.rs"));

    let fresh_claim = PlaneARecord::build(
        RecordKind::Claim,
        "valid claim",
        "",
        vec![],
        vec![SlicePin::from_live("src/lib.rs", edited, 0, 29).unwrap()],
        20,
    );
    let mut tampered_ref = PlaneARecord::build(
        RecordKind::Refutation,
        "refute claim",
        "",
        vec![fresh_claim.id.clone()],
        vec![],
        21,
    );
    tampered_ref.parents.clear();
    let r_valid = PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 22)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("unit"),
            obligation_digest: obligation_digest(&ob).to_hex(),
            mounted_digest: compute_mounted_digest(&tree, &ob.mount_globs).to_hex(),
            exit_zero: true,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    assert!(matches!(
        admit_boundary(&GateCheckInput {
            changed_paths: &changed,
            boundary: Boundary::Mutate,
            base_obligations: std::slice::from_ref(&ob),
            head_obligations: std::slice::from_ref(&ob),
            acks: &[],
            stored_records: &[
                StoredRecord::canonical(fresh_claim),
                StoredRecord::canonical(tampered_ref),
                StoredRecord::canonical(r_valid.clone()),
            ],
            corrupt_final_files: &[],
            tree_files: &tree,
            fault: FaultMode::None,
        }),
        GateAdmission::Refuse { .. }
    ));

    let empty_tree: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    assert!(matches!(
        admit_boundary(&GateCheckInput {
            changed_paths: &changed,
            boundary: Boundary::Mutate,
            base_obligations: std::slice::from_ref(&ob),
            head_obligations: std::slice::from_ref(&ob),
            acks: &[],
            stored_records: &[StoredRecord::canonical(r_valid)],
            corrupt_final_files: &[],
            tree_files: &empty_tree,
            fault: FaultMode::None,
        }),
        GateAdmission::Refuse { .. }
    ));
}

/// Regression test for `#43`: command change detected, bound ack works, stricter & new head gates reachable.
#[test]
fn issue_43_base_gate_comparison_and_stricter_gates() {
    let mut tree = BTreeMap::new();
    tree.insert(
        String::from("src/lib.rs"),
        b"pub fn answer() -> u32 { 99 }\n".to_vec(),
    );
    let ob = default_unit_obligation();
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/lib.rs"));

    let mut weak_cmd_ob = ob.clone();
    weak_cmd_ob.command = vec![String::from("true")];
    let loosened = detect_loosened_gates(std::slice::from_ref(&ob), &[weak_cmd_ob.clone()], &tree);
    assert_eq!(loosened.len(), 1);
    assert_eq!(loosened[0].reason, "command-changed");

    let ack = AckLoosenedGate {
        gate_id: loosened[0].gate_id.clone(),
        base_digest: loosened[0].base_digest.clone(),
        head_digest: loosened[0].head_digest.clone(),
        reason: String::from("reviewed in diff"),
    };
    let weak_receipt =
        PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 30)
            .with_gate_receipt(GateReceiptData {
                gate_id: String::from("unit"),
                obligation_digest: obligation_digest(&weak_cmd_ob).to_hex(),
                mounted_digest: compute_mounted_digest(&tree, &weak_cmd_ob.mount_globs).to_hex(),
                exit_zero: true,
                negative_control_refused: true,
                unsigned_hermetic_claim: false,
            });
    assert!(matches!(
        admit_boundary(&GateCheckInput {
            changed_paths: &changed,
            boundary: Boundary::Mutate,
            base_obligations: std::slice::from_ref(&ob),
            head_obligations: &[weak_cmd_ob],
            acks: &[ack],
            stored_records: &[StoredRecord::canonical(weak_receipt)],
            corrupt_final_files: &[],
            tree_files: &tree,
            fault: FaultMode::None,
        }),
        GateAdmission::Allow { .. }
    ));

    let mut tree2 = tree;
    tree2.insert(String::from("src/b.rs"), b"pub fn b() {}\n".to_vec());
    let stricter_unit = Obligation {
        id: String::from("unit"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/lib.rs"), String::from("src/b.rs")],
        command: ob.command.clone(),
        requires_negative_control: true,
    };
    let new_lint = Obligation {
        id: String::from("lint"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/**/*.rs")],
        command: vec![String::from("cargo"), String::from("clippy")],
        requires_negative_control: false,
    };
    let r_strict = PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 31)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("unit"),
            obligation_digest: obligation_digest(&stricter_unit).to_hex(),
            mounted_digest: compute_mounted_digest(&tree2, &stricter_unit.mount_globs).to_hex(),
            exit_zero: true,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    let r_lint = PlaneARecord::build(RecordKind::Evidence, "gate:lint", "", vec![], vec![], 32)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("lint"),
            obligation_digest: obligation_digest(&new_lint).to_hex(),
            mounted_digest: compute_mounted_digest(&tree2, &new_lint.mount_globs).to_hex(),
            exit_zero: true,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    assert!(matches!(
        admit_boundary(&GateCheckInput {
            changed_paths: &changed,
            boundary: Boundary::Mutate,
            base_obligations: std::slice::from_ref(&ob),
            head_obligations: &[stricter_unit, new_lint],
            acks: &[],
            stored_records: &[
                StoredRecord::canonical(r_strict),
                StoredRecord::canonical(r_lint),
            ],
            corrupt_final_files: &[],
            tree_files: &tree2,
            fault: FaultMode::None,
        }),
        GateAdmission::Allow { .. }
    ));
}

/// Regression tests for `#44` (causal dominator close) and `#46` (Alloy/Rust standing parity).
#[test]
fn issues_44_and_46_run_dominator_and_parity() {
    let r_start = PlaneARecord::build(RecordKind::Run, "start", "", vec![], vec![], 40)
        .with_run_event(RunEventData {
            run_id: String::from("rx"),
            op: RunOp::Start,
        });
    let r_ck = PlaneARecord::build(
        RecordKind::Run,
        "ck",
        "",
        vec![r_start.id.clone()],
        vec![],
        41,
    )
    .with_run_event(RunEventData {
        run_id: String::from("rx"),
        op: RunOp::Checkpoint,
    });
    let r_cl1 = PlaneARecord::build(
        RecordKind::Run,
        "cl1",
        "",
        vec![r_start.id.clone()],
        vec![],
        42,
    )
    .with_run_event(RunEventData {
        run_id: String::from("rx"),
        op: RunOp::Close,
    });
    let r_cl2_onesided = PlaneARecord::build(
        RecordKind::Run,
        "cl2",
        "",
        vec![r_ck.id.clone()],
        vec![],
        43,
    )
    .with_run_event(RunEventData {
        run_id: String::from("rx"),
        op: RunOp::Close,
    });
    assert!(matches!(
        eval_run_status(
            &[
                r_start.clone(),
                r_ck.clone(),
                r_cl1.clone(),
                r_cl2_onesided.clone(),
            ],
            "rx"
        ),
        RunStatus::NeedsReconcile { .. }
    ));
    let r_cl3_dom = PlaneARecord::build(
        RecordKind::Run,
        "cl3",
        "",
        vec![r_cl1.id.clone(), r_cl2_onesided.id.clone()],
        vec![],
        44,
    )
    .with_run_event(RunEventData {
        run_id: String::from("rx"),
        op: RunOp::Close,
    });
    assert_eq!(
        eval_run_status(&[r_start, r_ck, r_cl1, r_cl2_onesided, r_cl3_dom], "rx"),
        RunStatus::Closed
    );

    let claim_p = PlaneARecord::build(RecordKind::Claim, "c", "", vec![], vec![], 50);
    let ref1 = PlaneARecord::build(
        RecordKind::Refutation,
        "r1",
        "",
        vec![claim_p.id.clone()],
        vec![],
        51,
    );
    let ref2 = PlaneARecord::build(
        RecordKind::Refutation,
        "r2",
        "",
        vec![ref1.id.clone()],
        vec![],
        52,
    );
    let ev_parity = eval_dag(&[claim_p.clone(), ref1.clone(), ref2], &BTreeMap::new());
    assert_eq!(ev_parity[&ref1.id].standing, Standing::No);
    assert_eq!(ev_parity[&claim_p.id].standing, Standing::Yes);
}

/// `#45`: Exact serialized JSONL byte budget + oversized single record + Tier-1 `NeedsReconcile` order.
#[test]
fn packet_exact_bytes_and_oversized_record() {
    let huge_summary = "X".repeat(9_000);
    let huge_task = PlaneARecord::build(RecordKind::Task, huge_summary, "", vec![], vec![], 1);
    let start = PlaneARecord::build(RecordKind::Run, "start", "", vec![], vec![], 2)
        .with_run_event(RunEventData {
            run_id: String::from("r-rec"),
            op: RunOp::Start,
        });
    let ck = PlaneARecord::build(RecordKind::Run, "ck", "", vec![start.id.clone()], vec![], 3)
        .with_run_event(RunEventData {
            run_id: String::from("r-rec"),
            op: RunOp::Checkpoint,
        });
    let cl = PlaneARecord::build(RecordKind::Run, "cl", "", vec![start.id.clone()], vec![], 4)
        .with_run_event(RunEventData {
            run_id: String::from("r-rec"),
            op: RunOp::Close,
        });

    let eval = eval_dag(&[huge_task.clone(), start, ck, cl], &BTreeMap::new());
    let pkt = project_packet(&eval, 8_192, FaultMode::None);
    assert_eq!(pkt.total_bytes, pkt.jsonl.len());
    assert!(
        pkt.jsonl.len() <= 8_192,
        "exact JSONL bytes exceeded budget"
    );
    assert!(
        !pkt.record_ids.is_empty(),
        "#45: one 9,000-byte summary must NOT empty an 8,192-byte packet!"
    );
    assert!(
        pkt.record_ids.len() >= 4,
        "truncated huge task + Tier-1 NeedsReconcile records should all surface"
    );

    // Tight 1,050-byte budget over 10 records: exact JSONL bytes must never exceed 1,050!
    let mut ten = Vec::new();
    for i in 0..10u64 {
        ten.push(PlaneARecord::build(
            RecordKind::Claim,
            format!("record summary number {i}"),
            "",
            vec![],
            vec![],
            100 + i,
        ));
    }
    let eval10 = eval_dag(&ten, &BTreeMap::new());
    let pkt10 = project_packet(&eval10, 1_050, FaultMode::None);
    assert_eq!(pkt10.total_bytes, pkt10.jsonl.len());
    assert!(pkt10.jsonl.len() <= 1_050);
    assert!(pkt10.record_ids.len() >= 4);
}

/// `#49`: Exercise all 5 crash cut points across all 4 writers (Claim, Refutation, Run, Gate).
#[test]
fn crash_five_cut_points_all_writers() {
    let cuts = [
        CrashPoint::AfterCreate,
        CrashPoint::AfterPartialWrite,
        CrashPoint::AfterFullWriteBeforeFsync,
        CrashPoint::AfterFsyncBeforeRename,
        CrashPoint::AfterRenameBeforeDirFsync,
    ];
    for cut in cuts {
        let mut world = MemWorld::initial();
        world.apply(
            WorldAction::AppendClaim {
                machine: MachineId::Laptop,
                summary: String::from("seed"),
                pin_path: Some(String::from("src/lib.rs")),
                crash: None,
            },
            FaultMode::None,
        );
        let actions = [
            WorldAction::AppendClaim {
                machine: MachineId::Laptop,
                summary: String::from("c-crash"),
                pin_path: None,
                crash: Some(cut),
            },
            WorldAction::AppendRefutation {
                machine: MachineId::Laptop,
                target_idx: 0,
                summary: String::from("r-crash"),
                crash: Some(cut),
            },
            WorldAction::AppendRunOp {
                machine: MachineId::Space,
                run_id: String::from("r1"),
                op: RunOp::Checkpoint,
                crash: Some(cut),
            },
            WorldAction::GateRun {
                machine: MachineId::Laptop,
                gate_id: String::from("unit"),
                neg_ctrl_refused: true,
                fake_unsigned_hermetic: false,
                crash: Some(cut),
            },
        ];
        for act in actions {
            let ev = world.apply(act, FaultMode::None);
            if cut == CrashPoint::AfterRenameBeforeDirFsync {
                assert_eq!(ev.unsynced_power_loss, 1);
            } else {
                assert_eq!(ev.sigkill_debris_created, 1);
            }
            let mut check_ev = StepEvents::default();
            world
                .check_invariants(FaultMode::None, &mut check_ev)
                .expect("crash at any cut point must preserve O1-O3");
        }
    }
}

/// `#47`: Differential verification of `MemWorld`'s Git double against real `git` over 300 sequences!
#[test]
fn real_git_differential_300_sequences() {
    let mut seed: u64 = 0x5eed_cafe_1234_5678;
    let mut next_u64 = || {
        seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        seed
    };

    for seq_idx in 0..300usize {
        let len = 4 + usize::try_from(next_u64() % 7).unwrap_or(0);
        let mut ops = Vec::with_capacity(len);
        for _ in 0..len {
            let m = if next_u64().is_multiple_of(2) {
                MachineId::Laptop
            } else {
                MachineId::Space
            };
            let op = match next_u64() % 4 {
                0 => DiffGitOp::AppendClaim(m, u8::try_from(next_u64() % 8).unwrap_or(0)),
                1 => DiffGitOp::EditSource(m, u8::try_from(next_u64() % 4).unwrap_or(0)),
                2 => DiffGitOp::Push(m),
                _ => DiffGitOp::Pull(m),
            };
            ops.push(op);
        }
        check_git_differential_sequence(&ops).unwrap_or_else(|e| {
            panic!("Git differential failure on sequence {seq_idx} ({ops:?}): {e}");
        });
    }
    println!("GIT_DIFFERENTIAL_300 sequences=300 mismatches=0");
}

fn arb_machine() -> impl Strategy<Value = MachineId> {
    prop_oneof![Just(MachineId::Laptop), Just(MachineId::Space)]
}

fn arb_run_op() -> impl Strategy<Value = RunOp> {
    prop_oneof![
        Just(RunOp::Start),
        Just(RunOp::Checkpoint),
        Just(RunOp::Close)
    ]
}

fn arb_opt_crash() -> impl Strategy<Value = Option<CrashPoint>> {
    prop_oneof![
        4 => Just(None),
        1 => Just(Some(CrashPoint::AfterCreate)),
        1 => Just(Some(CrashPoint::AfterPartialWrite)),
        1 => Just(Some(CrashPoint::AfterFsyncBeforeRename)),
        1 => Just(Some(CrashPoint::AfterRenameBeforeDirFsync)),
    ]
}

fn arb_action() -> impl Strategy<Value = WorldAction> {
    prop_oneof![
        4 => (arb_machine(), arb_opt_crash(), 0u8..8).prop_map(|(m, crash, tag)| {
            WorldAction::AppendClaim {
                machine: m,
                summary: format!("claim-{tag}"),
                pin_path: Some(String::from("src/lib.rs")),
                crash,
            }
        }),
        3 => (arb_machine(), arb_run_op(), arb_opt_crash()).prop_map(|(m, op, crash)| {
            WorldAction::AppendRunOp {
                machine: m,
                run_id: String::from("r1"),
                op,
                crash,
            }
        }),
        2 => (arb_machine(), 0usize..4, 0u8..4, arb_opt_crash()).prop_map(|(m, idx, tag, crash)| {
            WorldAction::AppendRefutation {
                machine: m,
                target_idx: idx,
                summary: format!("refute-{tag}"),
                crash,
            }
        }),
        3 => (arb_machine(), any::<bool>(), any::<bool>(), arb_opt_crash()).prop_map(
            |(m, neg, fake, crash)| WorldAction::GateRun {
                machine: m,
                gate_id: String::from("unit"),
                neg_ctrl_refused: neg,
                fake_unsigned_hermetic: fake,
                crash,
            }
        ),
        2 => arb_machine().prop_map(|m| WorldAction::LoosenHeadGate {
            machine: m,
            gate_id: String::from("unit"),
        }),
        3 => arb_machine().prop_map(WorldAction::Push),
        4 => arb_machine().prop_map(WorldAction::Pull),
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
        1 => (arb_machine(), 0usize..4).prop_map(|(m, idx)| WorldAction::CorruptFinalFile {
            machine: m,
            record_idx: idx,
        }),
        1 => (arb_machine(), 0usize..4).prop_map(|(m, idx)| WorldAction::DropBaseRecord {
            machine: m,
            record_idx: idx,
        }),
        1 => arb_machine().prop_map(WorldAction::RepairCorrupt),
    ]
}

#[derive(Default)]
struct CoverageCounts {
    total_schedules: usize,
    conflict_free_merges: usize,
    ephemeral_vanishes: usize,
    sigkill_recoveries: usize,
    power_losses: usize,
    tamper_or_drop_hits: usize,
    loosened_gate_hits: usize,
    run_reconcile_hits: usize,
    pin_ok_hits: usize,
    pin_moved_hits: usize,
    pin_stale_hits: usize,
    pin_gone_hits: usize,
    gate_allow_hits: usize,
    gate_refuse_hits: usize,
    packet_checks: usize,
}

impl CoverageCounts {
    fn record(&mut self, agg: &StepEvents) {
        self.total_schedules += 1;
        if agg.conflict_free_merge > 0 {
            self.conflict_free_merges += 1;
        }
        if agg.ephemeral_vanish_respawn > 0 {
            self.ephemeral_vanishes += 1;
        }
        if agg.sigkill_debris_created > 0 {
            self.sigkill_recoveries += 1;
        }
        if agg.unsynced_power_loss > 0 {
            self.power_losses += 1;
        }
        if agg.tamper_or_drop_injected > 0 {
            self.tamper_or_drop_hits += 1;
        }
        if agg.loosened_gate_injected > 0 {
            self.loosened_gate_hits += 1;
        }
        if agg.run_needs_reconcile > 0 {
            self.run_reconcile_hits += 1;
        }
        if agg.saw_pin_ok > 0 {
            self.pin_ok_hits += 1;
        }
        if agg.saw_pin_moved > 0 {
            self.pin_moved_hits += 1;
        }
        if agg.saw_pin_stale > 0 {
            self.pin_stale_hits += 1;
        }
        if agg.saw_pin_gone > 0 {
            self.pin_gone_hits += 1;
        }
        if agg.gate_allowed > 0 {
            self.gate_allow_hits += 1;
        }
        if agg.gate_refused > 0 {
            self.gate_refuse_hits += 1;
        }
        if agg.packet_checked > 0 {
            self.packet_checks += 1;
        }
    }
}

#[test]
fn ten_thousand_schedule_proptest_with_joint_coverage_floors() {
    let mut runner =
        proptest::test_runner::TestRunner::new(proptest::test_runner::Config::with_cases(10_000));
    let strategy = proptest::collection::vec(arb_action(), 5..18);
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
        counts.borrow_mut().record(&agg);
        Ok(())
    });

    assert!(res.is_ok(), "proptest found counterexample: {res:?}");
    let c = counts.into_inner();
    println!(
        "PROPTEST_10K_COVERAGE schedules={} merges={} vanish={} sigkill={} power_loss={} tamper_drop={} loosened_gate={} run_reconcile={} pin_ok={} pin_moved={} pin_stale={} pin_gone={} gate_allow={} gate_refuse={} packet={}",
        c.total_schedules,
        c.conflict_free_merges,
        c.ephemeral_vanishes,
        c.sigkill_recoveries,
        c.power_losses,
        c.tamper_or_drop_hits,
        c.loosened_gate_hits,
        c.run_reconcile_hits,
        c.pin_ok_hits,
        c.pin_moved_hits,
        c.pin_stale_hits,
        c.pin_gone_hits,
        c.gate_allow_hits,
        c.gate_refuse_hits,
        c.packet_checks
    );

    assert_eq!(c.total_schedules, 10_000);
    assert!(c.conflict_free_merges >= 150, "low merge coverage");
    assert!(
        c.ephemeral_vanishes >= 3_000,
        "low ephemeral vanish coverage"
    );
    assert!(c.sigkill_recoveries >= 3_000, "low sigkill debris coverage");
    assert!(c.power_losses >= 1_500, "low power-loss coverage");
    assert!(c.tamper_or_drop_hits >= 1_500, "low tamper/drop coverage");
    assert!(c.loosened_gate_hits >= 3_000, "low loosened gate coverage");
    assert!(
        c.run_reconcile_hits >= 100,
        "low run NeedsReconcile coverage"
    );
    assert!(c.pin_ok_hits >= 3_000, "low PinStatus::Ok coverage");
    assert!(c.pin_moved_hits >= 300, "low PinStatus::Moved coverage");
    assert!(c.pin_stale_hits >= 300, "low PinStatus::Stale coverage");
    assert!(c.pin_gone_hits >= 200, "low PinStatus::Gone coverage");
    assert!(
        c.gate_allow_hits >= 300,
        "low GateAdmission::Allow coverage"
    );
    assert!(
        c.gate_refuse_hits >= 5_000,
        "low GateAdmission::Refuse coverage"
    );
    assert_eq!(c.packet_checks, 10_000);
}

/// `#50`: Real `TracedFs` facts + fail-loud `froe` gate + planted undeclared side-write control!
#[test]
fn real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate() {
    let outcome = run_real_git_multi_machine_replay(None).expect("real git replay must succeed");
    assert_eq!(outcome.merged_record_count, 5);
    assert_eq!(outcome.fresh_space_packet_records, 5);
    for expected in [
        "tamper_detected",
        "invalid_utf8_isolated_and_refused",
        "repair_restored_green",
        "loosened_base_gate_refused",
        "concurrent_run_needs_reconcile",
        "reconciled_run_closed",
        "stale_pin_refused_gate",
    ] {
        assert!(
            outcome.verified_checks.contains(expected),
            "missing real FS replay check: {expected}"
        );
    }

    let tmp = TempDir::new().expect("tempdir");
    let facts_path = tmp.path().join("observed-facts.jsonl");
    std::fs::write(&facts_path, &outcome.facts_jsonl).expect("write facts.jsonl");

    // Fail loudly (NEVER silently skip) if `froe` is missing or returns non-zero (`#50`)!
    let froe_bin = std::env::var("FROE_BIN").map_or_else(|_| PathBuf::from("froe"), PathBuf::from);
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("repo root")
        .to_path_buf();
    let manifest = repo_root.join("froe.toml");

    let out = Command::new(&froe_bin)
        .args([
            "check",
            "--strict-hubs",
            manifest.to_str().expect("manifest utf8"),
            "--facts",
            facts_path.to_str().expect("facts utf8"),
        ])
        .output()
        .expect("froe binary must be installed or provided via FROE_BIN");
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    println!("FROE_FACTS_CHECK:\n{stdout}");
    assert_eq!(
        out.status.code(),
        Some(0),
        "froe check --facts failed:\nstdout={stdout}\nstderr={stderr}"
    );
    assert!(stdout.contains("facts verified"));

    // Planted `#50` negative control: writing a side store outside `.tally/records` MUST show up
    // in `TracedFs` facts and be REFUSED by `froe check --facts` (exit 1)!
    let planted_path = tmp.path().join("planted-outside-repo-side-store");
    let planted_outcome =
        run_real_git_multi_machine_replay(Some(planted_path.clone())).expect("planted replay");
    assert!(
        planted_outcome
            .facts_jsonl
            .contains(&planted_path.to_string_lossy().into_owned()),
        "#50: TracedFs MUST record real planted side-store path in facts.jsonl"
    );
    let bad_facts = tmp.path().join("planted-facts.jsonl");
    std::fs::write(&bad_facts, &planted_outcome.facts_jsonl).expect("write bad facts");
    let bad_out = Command::new(&froe_bin)
        .args([
            "check",
            "--strict-hubs",
            manifest.to_str().expect("manifest utf8"),
            "--facts",
            bad_facts.to_str().expect("bad facts utf8"),
        ])
        .output()
        .expect("spawn froe on planted facts");
    assert_eq!(
        bad_out.status.code(),
        Some(1),
        "#50: froe check --facts MUST refuse planted undeclared write!"
    );
}
