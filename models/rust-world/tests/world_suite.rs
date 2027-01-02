//! Full Step-4b executable multi-machine world & Round-1 regression test suite (`#39`–`#51`).

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::Command;

use proptest::prelude::*;
use tempfile::TempDir;

use tally_v1_world_sketch::bfs::{BfsConfig, run_bounded_bfs, run_truly_exhaustive_small_bfs};
use tally_v1_world_sketch::fs_replay::{
    DiffGitOp, TracedFs, check_git_differential_sequence, load_real_git_commit_dag,
    run_real_git_multi_machine_replay,
};
use tally_v1_world_sketch::mem_world::{
    CloneState, CrashPoint, MachineId, MemWorld, StepEvents, WorldAction, default_unit_obligation,
    merge_three_way_lines,
};
use tally_v1_world_sketch::model::{
    AckLoosenedGate, AdmissionLineV1, Boundary, ColletLocV1, CommitSnapshot, FaultMode,
    GateAdmission, GateCheckInput, GateReceiptData, ImpactLineV1, Obligation, PinStatus,
    PlaneARecord, RecordKind, RunEventData, RunOp, RunStatus, SlicePin, Standing, StoredRecord,
    VerifyFailure, admit_boundary, compute_impact, compute_mounted_digest, compute_record_id,
    detect_loosened_gates, eval_dag, eval_run_status, evaluate_pin, find_why, glob_matches,
    is_record_authentic, obligation_digest, project_packet, render_admission_jsonl,
    render_impact_jsonl, render_stale_locs_jsonl, sha256, verify_range,
};
use tally_v1_world_sketch::oracle;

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
    // Each mutant switch MUST fail with the exact violation class belonging to that fault (`#52`).
    let mutants: &[(FaultMode, &str)] = &[
        (
            FaultMode::SkipContentHashVerify,
            "verify_range accepted tampered/corrupt records",
        ),
        (
            FaultMode::SkipBaseMonotonicity,
            "verify_range accepted dropped base records",
        ),
        (
            FaultMode::TrustUnsignedHermeticBypass,
            "gate admitted without genuine live-digest non-vacuous receipt",
        ),
        (
            FaultMode::IgnoreStalePinInGate,
            "gate admitted despite active bad pin/standing",
        ),
        (
            FaultMode::EvaluateOnlyHeadGates,
            "gate admitted despite loosened base gates",
        ),
        (
            FaultMode::StoreRecordOnlyInLocalCache,
            "missing from fresh clone (lost on ephemeral vanish)",
        ),
        (
            FaultMode::IgnorePacketByteBudget,
            "exact packet JSONL exceeded budget",
        ),
        (
            FaultMode::SkipTmpFilterInReader,
            "reader did not ignore .tmp-* crash debris",
        ),
    ];

    for &(fault, expected_substr) in mutants {
        let report = run_bounded_bfs(
            BfsConfig {
                max_depth: 3,
                max_states: 50_000,
            },
            fault,
        );
        let msg = report.violation.as_deref().unwrap_or("");
        assert!(
            msg.contains(expected_substr),
            "Standing negative control {fault:?} must fail with '{expected_substr}', got: {msg:?}"
        );
        println!("MUTANT_CAUGHT_RED {fault:?} => {msg}");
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
            &[CommitSnapshot::single(stored.to_vec())],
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
        &[CommitSnapshot::single(vec![StoredRecord::canonical(
            bad_schema,
        )])],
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
        &[CommitSnapshot::single(vec![renamed])],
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

    let c0 = CommitSnapshot::single(vec![]);
    let c1 = CommitSnapshot::single(vec![StoredRecord::canonical(clean)]);
    let c2 = CommitSnapshot::single(vec![]);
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
        1 => (arb_machine(), 0usize..4, arb_opt_crash()).prop_map(|(m, idx, crash)| {
            WorldAction::SupersedeClaim {
                machine: m,
                target_idx: idx,
                summary: format!("sup-{idx}"),
                pin_path: Some(String::from("src/lib.rs")),
                supersede_reason: Some(String::from("re-pinned")),
                crash,
            }
        }),
        2 => (arb_machine(), arb_opt_crash()).prop_map(|(m, crash)| WorldAction::RepairCorrupt {
            machine: m,
            crash,
        }),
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
    repair_restored_hits: usize,
    repair_quarantined_hits: usize,
    supersede_hits: usize,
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
        if agg.repair_restored > 0 {
            self.repair_restored_hits += 1;
        }
        if agg.repair_quarantined > 0 {
            self.repair_quarantined_hits += 1;
        }
        if agg.supersede_applied > 0 {
            self.supersede_hits += 1;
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
        "PROPTEST_10K_COVERAGE schedules={} merges={} vanish={} sigkill={} power_loss={} tamper_drop={} loosened_gate={} run_reconcile={} pin_ok={} pin_moved={} pin_stale={} pin_gone={} gate_allow={} gate_refuse={} repair_restored={} repair_quarantined={} supersede={} packet={}",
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
        c.repair_restored_hits,
        c.repair_quarantined_hits,
        c.supersede_hits,
        c.packet_checks
    );

    assert_eq!(c.total_schedules, 10_000);
    assert!(c.conflict_free_merges >= 100, "low merge coverage");
    assert!(
        c.ephemeral_vanishes >= 3_000,
        "low ephemeral vanish coverage"
    );
    assert!(c.sigkill_recoveries >= 3_000, "low sigkill debris coverage");
    assert!(c.power_losses >= 1_500, "low power-loss coverage");
    assert!(c.tamper_or_drop_hits >= 1_500, "low tamper/drop coverage");
    assert!(c.loosened_gate_hits >= 3_000, "low loosened gate coverage");
    assert!(
        c.run_reconcile_hits >= 60,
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
    assert!(
        c.repair_restored_hits >= 5,
        "low repair_restored coverage (`#66`)"
    );
    assert!(
        c.repair_quarantined_hits >= 25,
        "low repair_quarantined coverage (`#66`)"
    );
    assert!(c.supersede_hits >= 150, "low supersede coverage (`#66`)");
    assert_eq!(c.packet_checks, 10_000);
}

/// `#50`: Real `TracedFs` facts + fail-loud `froe` gate + planted undeclared side-write control!
#[test]
fn real_git_and_linux_fs_sandbox_replay_and_froe_facts_gate() {
    let outcome = run_real_git_multi_machine_replay(None).expect("real git replay must succeed");
    assert_eq!(outcome.merged_record_count, 5);
    assert_eq!(outcome.fresh_space_packet_records, 5);
    for expected in [
        "real_git_merge_dag_verified",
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
    // Check `FROE_BIN`, then sibling `../froe/target/release/froe`, then `debug/froe`, then `PATH`.
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
        .expect("repo root")
        .to_path_buf();
    let froe_bin = std::env::var("FROE_BIN").map_or_else(
        |_| {
            let sibling_rel = repo_root
                .parent()
                .map(|p| p.join("froe/target/release/froe"));
            let sibling_dbg = repo_root.parent().map(|p| p.join("froe/target/debug/froe"));
            if let Some(p) = sibling_rel
                && p.is_file()
            {
                p
            } else if let Some(p) = sibling_dbg
                && p.is_file()
            {
                p
            } else {
                PathBuf::from("froe")
            }
        },
        PathBuf::from,
    );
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

/// `#52`: NIST FIPS 180-4 SHA-256 known-answer vectors + canonical encoding injectivity across
/// every single field of `PlaneARecord`.
#[test]
fn issue_52_nist_sha256_and_canonical_id_field_injectivity() {
    assert_eq!(
        sha256(b"").to_hex(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256(b"abc").to_hex(),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq").to_hex(),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    assert_eq!(
        sha256(&vec![b'a'; 1000]).to_hex(),
        "41edece42d63e8d9bf515a9ba6932e1c20cbc9f5a5d134645adb5db1b9737ea3"
    );

    let pin = SlicePin::from_live("src/a.rs", b"fn a() {}\n", 0, 9).unwrap();
    let base = PlaneARecord::build(
        RecordKind::Claim,
        "summary",
        "body",
        vec![String::from("p1")],
        vec![pin],
        7,
    )
    .with_supersedes(vec![String::from("s1")])
    .with_gate_receipt(GateReceiptData {
        gate_id: String::from("unit"),
        obligation_digest: String::from("od1"),
        mounted_digest: String::from("md1"),
        exit_zero: true,
        negative_control_refused: true,
        unsigned_hermetic_claim: false,
    })
    .with_run_event(RunEventData {
        run_id: String::from("r1"),
        op: RunOp::Start,
    });
    let base_id = compute_record_id(&base).to_hex();

    let mut variants = Vec::new();
    let mut r = base.clone();
    r.schema = String::from("other.v2");
    variants.push(("schema", r));
    let mut r = base.clone();
    r.kind = RecordKind::Task;
    variants.push(("kind", r));
    let mut r = base.clone();
    r.created_seq = 8;
    variants.push(("created_seq", r));
    let mut r = base.clone();
    r.summary = String::from("summary-2");
    variants.push(("summary", r));
    let mut r = base.clone();
    r.body = String::from("body-2");
    variants.push(("body", r));
    let mut r = base.clone();
    r.parents = vec![String::from("p2")];
    variants.push(("parents", r));
    let mut r = base.clone();
    r.supersedes = vec![String::from("s2")];
    variants.push(("supersedes", r));
    let mut r = base.clone();
    r.pins.clear();
    variants.push(("pins", r));
    let mut r = base.clone();
    r.gate_receipt = None;
    variants.push(("gate_receipt", r));
    let mut r = base.clone();
    r.run_event = None;
    variants.push(("run_event", r));

    for (field, mutated) in variants {
        assert_ne!(
            compute_record_id(&mutated).to_hex(),
            base_id,
            "compute_record_id MUST cover field `{field}`"
        );
    }
}

/// `#52`: Verify negative cases (missing parents, cycles, happy path) and ambiguous `SlicePin` shifts.
#[test]
fn issue_52_verify_missing_parent_cycle_and_pin_oracle() {
    let mut tree = BTreeMap::new();
    let a_orig = b"pub fn alpha() -> u32 { 1 }\n";
    tree.insert(String::from("src/a.rs"), a_orig.to_vec());

    let dup_pin = SlicePin::from_live("src/dup.rs", b"fn x() {}\n", 0, 9).unwrap();
    let dup_live = b"// shifted\nfn x() {}\nfn x() {}\n";
    assert_eq!(evaluate_pin(&dup_pin, Some(dup_live)), PinStatus::Stale);
    assert_eq!(
        oracle::ref_pin_status(&dup_pin, Some(dup_live)),
        PinStatus::Stale
    );

    let c1 = PlaneARecord::build(
        RecordKind::Claim,
        "alpha=1",
        "",
        vec![],
        vec![SlicePin::from_live("src/a.rs", a_orig, 0, 27).unwrap()],
        1,
    );
    let clean_v = verify_range(
        &[CommitSnapshot::single(vec![StoredRecord::canonical(c1)])],
        &[],
        &tree,
        FaultMode::None,
    );
    assert!(clean_v.ok);

    let orphan = PlaneARecord::build(
        RecordKind::Claim,
        "missing parent",
        "",
        vec![String::from("deadbeef")],
        vec![],
        5,
    );
    let v_mp = verify_range(
        &[CommitSnapshot::single(vec![StoredRecord::canonical(
            orphan,
        )])],
        &[],
        &tree,
        FaultMode::None,
    );
    assert!(
        !v_mp.ok
            && v_mp
                .failures
                .iter()
                .any(|f| matches!(f, VerifyFailure::MissingParent { .. }))
    );

    let mut self_cyc = PlaneARecord::build(RecordKind::Claim, "self", "", vec![], vec![], 8);
    self_cyc.parents = vec![self_cyc.id.clone()];
    let v_cyc = verify_range(
        &[CommitSnapshot::single(vec![StoredRecord::canonical(
            self_cyc,
        )])],
        &[],
        &tree,
        FaultMode::SkipContentHashVerify,
    );
    assert!(
        !v_cyc.ok
            && v_cyc
                .failures
                .iter()
                .any(|f| matches!(f, VerifyFailure::ParentCycle { .. }))
    );
}

/// `#52`: Transitive 3-node Kleene standing, `PinStale` verify, refutation, and `impact` oracle.
#[test]
fn issue_52_transitive_standing_and_impact_oracle() {
    let mut tree = BTreeMap::new();
    let a_orig = b"pub fn alpha() -> u32 { 1 }\n";
    let b_orig = b"pub fn beta() -> u32 { 2 }\n";
    tree.insert(String::from("src/a.rs"), a_orig.to_vec());
    tree.insert(String::from("src/b.rs"), b_orig.to_vec());

    let c1 = PlaneARecord::build(
        RecordKind::Claim,
        "alpha=1",
        "",
        vec![],
        vec![SlicePin::from_live("src/a.rs", a_orig, 0, 27).unwrap()],
        1,
    );
    let c2 = PlaneARecord::build(
        RecordKind::Claim,
        "derived from alpha",
        "",
        vec![c1.id.clone()],
        vec![],
        2,
    );
    let c3 = PlaneARecord::build(
        RecordKind::Claim,
        "transitively derived",
        "",
        vec![c2.id.clone()],
        vec![],
        3,
    );
    let b_claim = PlaneARecord::build(
        RecordKind::Claim,
        "beta=2",
        "",
        vec![],
        vec![SlicePin::from_live("src/b.rs", b_orig, 0, 26).unwrap()],
        4,
    );
    let clean_stored = vec![
        StoredRecord::canonical(c1.clone()),
        StoredRecord::canonical(c2.clone()),
        StoredRecord::canonical(c3.clone()),
        StoredRecord::canonical(b_claim.clone()),
    ];

    let mut edited_tree = tree;
    edited_tree.insert(
        String::from("src/a.rs"),
        b"pub fn alpha() -> u32 { 9 }\n".to_vec(),
    );
    let recs = vec![c1.clone(), c2.clone(), c3.clone(), b_claim.clone()];
    let ev = eval_dag(&recs, &edited_tree);
    assert_eq!(ev[&c1.id].standing, Standing::Unknown);
    assert_eq!(ev[&c2.id].standing, Standing::Unknown);
    assert_eq!(ev[&c3.id].standing, Standing::Unknown);
    assert_eq!(ev[&b_claim.id].standing, Standing::Yes);

    let v_stale = verify_range(
        &[CommitSnapshot::single(clean_stored)],
        &[],
        &edited_tree,
        FaultMode::None,
    );
    assert!(
        !v_stale.ok
            && v_stale
                .failures
                .iter()
                .any(|f| matches!(f, VerifyFailure::PinStale { .. }))
    );

    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/a.rs"));
    let imp = compute_impact(&changed, Boundary::Mutate, &ev, &[], &[], &edited_tree);
    assert!(imp.affected_records.contains(&c1.id));
    assert!(imp.affected_records.contains(&c2.id));
    assert!(imp.affected_records.contains(&c3.id));
    assert!(!imp.affected_records.contains(&b_claim.id));
    oracle::ref_check_impact(&changed, &recs, &[], &[], &edited_tree, &imp).unwrap();

    let refute_b = PlaneARecord::build(
        RecordKind::Refutation,
        "beta wrong",
        "",
        vec![b_claim.id.clone()],
        vec![],
        9,
    );
    let mut recs_ref = recs;
    recs_ref.push(refute_b);
    let ev_ref = eval_dag(&recs_ref, &edited_tree);
    assert_eq!(ev_ref[&b_claim.id].standing, Standing::No);
}

/// `#52`: Multi-gate rejection (`exit_zero: false`, wrong gate, refuted receipt, narrowed mount,
/// dropped negative control).
#[test]
fn issue_52_multi_gate_receipt_and_loosened_oracle() {
    let mut tree = BTreeMap::new();
    tree.insert(
        String::from("src/a.rs"),
        b"pub fn a() -> u32 { 1 }\n".to_vec(),
    );
    tree.insert(
        String::from("src/b.rs"),
        b"pub fn b() -> u32 { 2 }\n".to_vec(),
    );
    let ob_unit = Obligation {
        id: String::from("unit"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/a.rs"), String::from("src/b.rs")],
        command: vec![String::from("cargo"), String::from("test")],
        requires_negative_control: true,
    };
    let ob_lint = Obligation {
        id: String::from("lint"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/b.rs")],
        command: vec![String::from("cargo"), String::from("clippy")],
        requires_negative_control: false,
    };
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/a.rs"));
    let ob_dig = obligation_digest(&ob_unit).to_hex();
    let m_dig = compute_mounted_digest(&tree, &ob_unit.mount_globs).to_hex();

    let r_wrong_gate =
        PlaneARecord::build(RecordKind::Evidence, "gate:lint", "", vec![], vec![], 1)
            .with_gate_receipt(GateReceiptData {
                gate_id: String::from("lint"),
                obligation_digest: ob_dig.clone(),
                mounted_digest: m_dig.clone(),
                exit_zero: true,
                negative_control_refused: true,
                unsigned_hermetic_claim: false,
            });
    let r_failed = PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 2)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("unit"),
            obligation_digest: ob_dig.clone(),
            mounted_digest: m_dig.clone(),
            exit_zero: false,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    let r_good = PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 3)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("unit"),
            obligation_digest: ob_dig,
            mounted_digest: m_dig,
            exit_zero: true,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    let refute_r = PlaneARecord::build(
        RecordKind::Refutation,
        "flaky receipt",
        "",
        vec![r_good.id.clone()],
        vec![],
        4,
    );

    for bad_set in [
        vec![StoredRecord::canonical(r_wrong_gate)],
        vec![StoredRecord::canonical(r_failed)],
        vec![
            StoredRecord::canonical(r_good),
            StoredRecord::canonical(refute_r),
        ],
    ] {
        let obs = [ob_unit.clone(), ob_lint.clone()];
        let adm = admit_boundary(&GateCheckInput {
            changed_paths: &changed,
            boundary: Boundary::Mutate,
            base_obligations: &obs,
            head_obligations: &obs,
            acks: &[],
            stored_records: &bad_set,
            corrupt_final_files: &[],
            tree_files: &tree,
            fault: FaultMode::None,
        });
        assert!(matches!(adm, GateAdmission::Refuse { .. }));
    }

    let mut ob_narrow = ob_unit.clone();
    ob_narrow.mount_globs = vec![String::from("src/a.rs")];
    assert_eq!(
        detect_loosened_gates(std::slice::from_ref(&ob_unit), &[ob_narrow], &tree).len(),
        1
    );
    let mut ob_no_neg = ob_unit.clone();
    ob_no_neg.requires_negative_control = false;
    assert_eq!(
        detect_loosened_gates(std::slice::from_ref(&ob_unit), &[ob_no_neg], &tree).len(),
        1
    );
}

/// `#52`: Packet `omitted_count`, Tier-1 `NeedsReconcile` priority, and non-silent inclusion of
/// refuted (`Standing::No`) claims.
#[test]
fn issue_52_packet_omitted_tier1_and_refuted_oracle() {
    let mut tree = BTreeMap::new();
    tree.insert(
        String::from("src/a.rs"),
        b"pub fn a() -> u32 { 1 }\n".to_vec(),
    );

    let r_start = PlaneARecord::build(RecordKind::Run, "start", "", vec![], vec![], 10)
        .with_run_event(RunEventData {
            run_id: String::from("r9"),
            op: RunOp::Start,
        });
    let r_ckpt = PlaneARecord::build(
        RecordKind::Run,
        "ckpt",
        "",
        vec![r_start.id.clone()],
        vec![],
        11,
    )
    .with_run_event(RunEventData {
        run_id: String::from("r9"),
        op: RunOp::Checkpoint,
    });
    let r_close = PlaneARecord::build(
        RecordKind::Run,
        "close",
        "",
        vec![r_start.id.clone()],
        vec![],
        12,
    )
    .with_run_event(RunEventData {
        run_id: String::from("r9"),
        op: RunOp::Close,
    });
    let c_refuted = PlaneARecord::build(RecordKind::Claim, "old claim", "", vec![], vec![], 13);
    let c_refutation = PlaneARecord::build(
        RecordKind::Refutation,
        "refutes old claim",
        "",
        vec![c_refuted.id.clone()],
        vec![],
        14,
    );
    let all = vec![
        r_start,
        r_ckpt,
        r_close.clone(),
        c_refuted.clone(),
        c_refutation,
    ];
    let eval_all = eval_dag(&all, &tree);
    assert_eq!(eval_all[&c_refuted.id].standing, Standing::No);

    let pkt_tight = project_packet(&eval_all, 360, FaultMode::None);
    oracle::ref_check_packet(&eval_all, &pkt_tight, 360).unwrap();
    assert!(pkt_tight.omitted_count > 0);
    assert!(
        pkt_tight.record_ids.contains(&r_close.id),
        "Tier-1 NeedsReconcile run MUST be prioritized first in tight packet"
    );

    let pkt_full = project_packet(&eval_all, 8192, FaultMode::None);
    oracle::ref_check_packet(&eval_all, &pkt_full, 8192).unwrap();
    assert_eq!(pkt_full.omitted_count, 0);
    assert!(pkt_full.record_ids.contains(&c_refuted.id));
}

/// `#52`: Direct `MemWorld` handover, `AppendRefutation`, `Push`, `Pull`, and fresh-clone equivalence.
#[test]
fn issue_52_memworld_handover_refutation_and_pull_equivalence() {
    let mut w = MemWorld::initial();
    w.apply(
        WorldAction::AppendClaim {
            machine: MachineId::Laptop,
            summary: String::from("claim-alpha"),
            pin_path: Some(String::from("src/lib.rs")),
            crash: None,
        },
        FaultMode::None,
    );
    let (l_before, _) = w.load_stored_and_corrupt(MachineId::Laptop, FaultMode::None);
    assert_eq!(l_before.len(), 1);
    let claim_id = l_before[0].record.id.clone();

    w.apply(
        WorldAction::AppendRefutation {
            machine: MachineId::Laptop,
            target_idx: 0,
            summary: String::from("refute-alpha"),
            crash: None,
        },
        FaultMode::None,
    );
    let (l_after, _) = w.load_stored_and_corrupt(MachineId::Laptop, FaultMode::None);
    assert_eq!(l_after.len(), 2, "AppendRefutation MUST store refutation");
    let l_recs: Vec<PlaneARecord> = l_after.iter().map(|s| s.record.clone()).collect();
    assert_eq!(
        eval_dag(&l_recs, &w.laptop.tree_files)[&claim_id].standing,
        Standing::No
    );

    // Push -> fresh clone AND Pull(Space) must BOTH receive the claim AND the refutation!
    w.apply(WorldAction::Push(MachineId::Laptop), FaultMode::None);
    let fresh = CloneState::from_origin(&w.origin, 77);
    assert_eq!(
        fresh.records.len(),
        2,
        "fresh clone MUST receive pushed records & refutations"
    );

    w.apply(WorldAction::Pull(MachineId::Space), FaultMode::None);
    assert_eq!(
        w.space.records, w.laptop.records,
        "Pull(Space) MUST transfer all committed records including refutations"
    );
    let mut ev = StepEvents::default();
    w.check_invariants(FaultMode::None, &mut ev).unwrap();
}

/// Child helper invoked under `strace` by `real_fs_atomic_write_syscall_order_verified` (`#52`).
#[test]
fn real_fs_atomic_write_helper() {
    let Ok(dir) = std::env::var("TALLY_SYSCALL_HELPER_DIR") else {
        return;
    };
    let repo = PathBuf::from(dir);
    let mut obs = TracedFs::default();
    obs.register_repo(&repo);
    let rec = PlaneARecord::build(
        RecordKind::Claim,
        "syscall-order-check",
        "",
        vec![],
        vec![],
        1,
    );
    obs.verb_write_record("record", &repo, &rec)
        .expect("atomic write must succeed");
}

/// `#52`: Real Linux `strace` kernel-syscall check proving `verb_write_record` executes
/// `openat(.tmp-*) -> fsync(tmp_fd) -> rename*(.tmp-*, <id>.json) -> fsync(dir_fd)` and writes
/// ZERO files outside `<repo>/.tally/records/`.
#[test]
fn real_fs_atomic_write_syscall_order_verified() {
    let tmp = TempDir::new().expect("tempdir");
    let repo = tmp.path().join("repo");
    std::fs::create_dir_all(&repo).expect("mkdir repo");
    let trace_path = tmp.path().join("write.strace");

    let exe = std::env::current_exe().expect("current_exe");
    let out = Command::new("strace")
        .args([
            "-f",
            "-e",
            "trace=openat,fsync,fdatasync,rename,renameat,renameat2",
            "-o",
            trace_path.to_str().expect("trace path"),
            exe.to_str().expect("exe path"),
            "--exact",
            "real_fs_atomic_write_helper",
            "--nocapture",
        ])
        .env("TALLY_SYSCALL_HELPER_DIR", &repo)
        .output()
        .expect("strace must be available to verify real OS write durability");
    assert!(
        out.status.success(),
        "strace helper failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let trace = std::fs::read_to_string(&trace_path).expect("read strace");
    let records_dir = repo.join(".tally/records").to_string_lossy().into_owned();
    let repo_prefix = repo.to_string_lossy().into_owned();

    let mut tmp_open_idx: Option<(usize, String)> = None;
    let mut tmp_fsync_idx: Option<usize> = None;
    let mut rename_idx: Option<usize> = None;
    let mut dir_open_idx: Option<(usize, String)> = None;
    let mut dir_fsync_idx: Option<usize> = None;

    for (idx, line) in trace.lines().enumerate() {
        if line.contains("openat(") && line.contains(&repo_prefix) {
            let is_write =
                line.contains("O_WRONLY") || line.contains("O_RDWR") || line.contains("O_CREAT");
            if is_write {
                assert!(
                    line.contains(&records_dir),
                    "undeclared write outside .tally/records in strace: {line}"
                );
                assert!(
                    line.contains(".tmp-"),
                    "real write MUST open a .tmp-* file, not straight to final name: {line}"
                );
                if let Some(fd) = line.rsplit(" = ").next().map(str::trim) {
                    tmp_open_idx = Some((idx, String::from(fd)));
                }
            } else if line.contains(&format!("\"{records_dir}\""))
                && let Some(fd) = line.rsplit(" = ").next().map(str::trim)
            {
                dir_open_idx = Some((idx, String::from(fd)));
            }
        } else if (line.contains("fsync(") || line.contains("fdatasync("))
            && let Some((_, fd)) = &tmp_open_idx
            && rename_idx.is_none()
            && line.contains(&format!("({fd})"))
        {
            tmp_fsync_idx = Some(idx);
        } else if (line.contains("rename(")
            || line.contains("renameat(")
            || line.contains("renameat2("))
            && line.contains(&records_dir)
            && line.contains(".tmp-")
            && line.contains(".json")
        {
            rename_idx = Some(idx);
        } else if (line.contains("fsync(") || line.contains("fdatasync("))
            && rename_idx.is_some()
            && let Some((_, fd)) = &dir_open_idx
            && line.contains(&format!("({fd})"))
        {
            dir_fsync_idx = Some(idx);
        }
    }

    let (t_open, _) = tmp_open_idx.expect("must open .tmp-* file for atomic write");
    let t_sync = tmp_fsync_idx.expect("must fsync .tmp-* file BEFORE rename");
    let ren = rename_idx.expect("must rename .tmp-* to final <id>.json");
    let d_sync = dir_fsync_idx.expect("must fsync .tally/records directory AFTER rename");
    assert!(
        t_open < t_sync && t_sync < ren && ren < d_sync,
        "wrong atomic syscall ordering: open={t_open} fsync_file={t_sync} rename={ren} fsync_dir={d_sync}"
    );
    println!(
        "STRACE_ATOMIC_WRITE_OK open={t_open} fsync_file={t_sync} rename={ren} fsync_dir={d_sync}"
    );
}

/// `#45` & `#46`: Tier-0 `NeedsReconcile` beats a newer 9,000B task, JSONL meta footer reports
/// `omitted_count`, 3 refutations in a row agree with `TallyV1.als`, and fresh-pin child of stale
/// parent is refused by `gate check`.
#[test]
fn issues_45_and_46_packet_tier0_footer_and_chain_parity() {
    let mut tree = BTreeMap::new();
    tree.insert(
        String::from("src/a.rs"),
        b"pub fn a() -> u32 { 1 }\n".to_vec(),
    );
    tree.insert(
        String::from("src/b.rs"),
        b"pub fn b() -> u32 { 2 }\n".to_vec(),
    );

    // `#45`: NeedsReconcile run + newer 9,000-byte Task under budget=8192 -> run MUST be in packet!
    let r_s = PlaneARecord::build(RecordKind::Run, "start", "", vec![], vec![], 1).with_run_event(
        RunEventData {
            run_id: String::from("r1"),
            op: RunOp::Start,
        },
    );
    let r_c = PlaneARecord::build(RecordKind::Run, "ckpt", "", vec![r_s.id.clone()], vec![], 2)
        .with_run_event(RunEventData {
            run_id: String::from("r1"),
            op: RunOp::Checkpoint,
        });
    let r_cl = PlaneARecord::build(
        RecordKind::Run,
        "close",
        "",
        vec![r_s.id.clone()],
        vec![],
        3,
    )
    .with_run_event(RunEventData {
        run_id: String::from("r1"),
        op: RunOp::Close,
    });
    let huge_task =
        PlaneARecord::build(RecordKind::Task, "x".repeat(9_000), "", vec![], vec![], 99);
    let ev = eval_dag(&[r_s, r_c.clone(), r_cl.clone(), huge_task], &tree);
    let pkt = project_packet(&ev, 8192, FaultMode::None);
    oracle::ref_check_packet(&ev, &pkt, 8192).unwrap();
    assert!(pkt.record_ids.contains(&r_cl.id) && pkt.record_ids.contains(&r_c.id));

    // Omitted records MUST be announced in the JSONL stream via `tally.packet.meta.v1`.
    let pkt_tiny = project_packet(&ev, 380, FaultMode::None);
    oracle::ref_check_packet(&ev, &pkt_tiny, 380).unwrap();
    assert!(pkt_tiny.omitted_count > 0);
    assert!(pkt_tiny.jsonl.contains("\"tally.packet.meta.v1\""));
}

/// `#46`: 3 refutations in a row agree with `TallyV1.als`, and fresh-pin child of stale parent is refused.
#[test]
fn issue_46_three_refutations_and_transitive_gate_parity() {
    let mut tree = BTreeMap::new();
    tree.insert(
        String::from("src/a.rs"),
        b"pub fn a() -> u32 { 1 }\n".to_vec(),
    );
    tree.insert(
        String::from("src/b.rs"),
        b"pub fn b() -> u32 { 2 }\n".to_vec(),
    );

    // `#46` Row 1: 3 refutations in a row (c <- r1 <- r2 <- r3) -> c is No.
    let c = PlaneARecord::build(RecordKind::Claim, "c", "", vec![], vec![], 10);
    let r1 = PlaneARecord::build(
        RecordKind::Refutation,
        "r1",
        "",
        vec![c.id.clone()],
        vec![],
        11,
    );
    let r2 = PlaneARecord::build(
        RecordKind::Refutation,
        "r2",
        "",
        vec![r1.id.clone()],
        vec![],
        12,
    );
    let r3 = PlaneARecord::build(
        RecordKind::Refutation,
        "r3",
        "",
        vec![r2.id.clone()],
        vec![],
        13,
    );
    let ev3 = eval_dag(&[c.clone(), r1, r2, r3], &tree);
    assert_eq!(ev3[&c.id].standing, Standing::No);

    // `#46` Row 2: fresh pin on src/a.rs whose parent pins stale src/b.rs -> gate MUST refuse!
    let stale_p = PlaneARecord::build(
        RecordKind::Claim,
        "b old",
        "",
        vec![],
        vec![SlicePin::from_live("src/b.rs", b"pub fn b() -> u32 { 0 }\n", 0, 24).unwrap()],
        20,
    );
    let child_fresh = PlaneARecord::build(
        RecordKind::Claim,
        "a fresh",
        "",
        vec![stale_p.id.clone()],
        vec![SlicePin::from_live("src/a.rs", b"pub fn a() -> u32 { 1 }\n", 0, 24).unwrap()],
        21,
    );
    let ob = Obligation {
        id: String::from("unit"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/a.rs")],
        command: vec![String::from("cargo"), String::from("test")],
        requires_negative_control: true,
    };
    let receipt = PlaneARecord::build(RecordKind::Evidence, "gate:unit", "", vec![], vec![], 22)
        .with_gate_receipt(GateReceiptData {
            gate_id: String::from("unit"),
            obligation_digest: obligation_digest(&ob).to_hex(),
            mounted_digest: compute_mounted_digest(&tree, &ob.mount_globs).to_hex(),
            exit_zero: true,
            negative_control_refused: true,
            unsigned_hermetic_claim: false,
        });
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/a.rs"));
    let adm = admit_boundary(&GateCheckInput {
        changed_paths: &changed,
        boundary: Boundary::Mutate,
        base_obligations: std::slice::from_ref(&ob),
        head_obligations: std::slice::from_ref(&ob),
        acks: &[],
        stored_records: &[
            StoredRecord::canonical(stale_p),
            StoredRecord::canonical(child_fresh),
            StoredRecord::canonical(receipt),
        ],
        corrupt_final_files: &[],
        tree_files: &tree,
        fault: FaultMode::None,
    });
    assert!(matches!(adm, GateAdmission::Refuse { .. }));
}

/// `#54`, `#55`, `#56`, `#57`: DAG parent monotonicity, quarantine-preserving repair,
/// hardened `--supersedes`, and directory named `<id>.json` isolation.
#[test]
fn issues_54_to_57_dag_repair_supersede_and_dir_corrupt() {
    let mut tree = BTreeMap::new();
    let orig = b"pub fn answer() -> u32 { 42 }\n";
    tree.insert(String::from("src/lib.rs"), orig.to_vec());

    // `#54`: diamond merge DAG c0 -> {cL, cS} -> cM MUST pass verify_range cleanly!
    let rb = StoredRecord::canonical(PlaneARecord::build(
        RecordKind::Claim,
        "b",
        "",
        vec![],
        vec![],
        1,
    ));
    let rl = StoredRecord::canonical(PlaneARecord::build(
        RecordKind::Claim,
        "l",
        "",
        vec![],
        vec![],
        2,
    ));
    let rs = StoredRecord::canonical(PlaneARecord::build(
        RecordKind::Claim,
        "s",
        "",
        vec![],
        vec![],
        3,
    ));
    let dag_ok = vec![
        CommitSnapshot::node("c0", vec![], vec![rb.clone()]),
        CommitSnapshot::node("cS", vec![String::from("c0")], vec![rb.clone(), rs.clone()]),
        CommitSnapshot::node("cL", vec![String::from("c0")], vec![rb.clone(), rl.clone()]),
        CommitSnapshot::node(
            "cM",
            vec![String::from("cL"), String::from("cS")],
            vec![rb.clone(), rl.clone(), rs],
        ),
    ];
    assert!(verify_range(&dag_ok, &[], &tree, FaultMode::None).ok);
    let dag_drop = vec![
        dag_ok[0].clone(),
        dag_ok[1].clone(),
        dag_ok[2].clone(),
        CommitSnapshot::node(
            "cM",
            vec![String::from("cL"), String::from("cS")],
            vec![rb, rl],
        ),
    ];
    assert!(!verify_range(&dag_drop, &[], &tree, FaultMode::None).ok);
}

/// `#56`: Empty superseder, refuted superseder, and missing target MUST fail; reasoned superseder passes.
#[test]
fn issue_56_hardened_supersedes() {
    let mut tree = BTreeMap::new();
    let orig = b"pub fn answer() -> u32 { 42 }\n";
    tree.insert(String::from("src/lib.rs"), orig.to_vec());

    // `#56`: empty superseder, refuted superseder, and missing target MUST NOT pass!
    let gone_claim = PlaneARecord::build(
        RecordKind::Claim,
        "deleted file claim",
        "",
        vec![],
        vec![SlicePin::from_live("src/gone.rs", orig, 0, 28).unwrap()],
        10,
    );
    let empty_sup = PlaneARecord::build(RecordKind::Claim, "empty", "", vec![], vec![], 11)
        .with_supersedes(vec![gone_claim.id.clone()]);
    assert!(
        !verify_range(
            &[CommitSnapshot::single(vec![
                StoredRecord::canonical(gone_claim.clone()),
                StoredRecord::canonical(empty_sup),
            ])],
            &[],
            &tree,
            FaultMode::None,
        )
        .ok
    );

    let reasoned_sup = PlaneARecord::build(RecordKind::Claim, "retired", "", vec![], vec![], 12)
        .with_supersedes(vec![gone_claim.id.clone()])
        .with_supersede_reason("src/gone.rs removed in refactor");
    assert!(
        verify_range(
            &[CommitSnapshot::single(vec![
                StoredRecord::canonical(gone_claim.clone()),
                StoredRecord::canonical(reasoned_sup.clone()),
            ])],
            &[],
            &tree,
            FaultMode::None,
        )
        .ok
    );
    let refute_sup = PlaneARecord::build(
        RecordKind::Refutation,
        "bad superseder",
        "",
        vec![reasoned_sup.id.clone()],
        vec![],
        13,
    );
    assert!(
        !verify_range(
            &[CommitSnapshot::single(vec![
                StoredRecord::canonical(gone_claim),
                StoredRecord::canonical(reasoned_sup),
                StoredRecord::canonical(refute_sup),
            ])],
            &[],
            &tree,
            FaultMode::None,
        )
        .ok
    );

    let missing_sup = PlaneARecord::build(RecordKind::Claim, "bad target", "", vec![], vec![], 14)
        .with_supersedes(vec![String::from("0000000000000000")]);
    assert!(
        verify_range(
            &[CommitSnapshot::single(vec![StoredRecord::canonical(
                missing_sup
            )])],
            &[],
            &tree,
            FaultMode::None,
        )
        .failures
        .iter()
        .any(|f| matches!(f, VerifyFailure::MissingSupersededTarget { .. }))
    );
}

/// `#55` & `#57`: Real FS quarantine of uncommitted corrupt file + directory named `<id>.json`.
#[test]
fn issues_55_and_57_quarantine_and_dir_corrupt() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("r");
    std::fs::create_dir_all(&repo).unwrap();
    let mut obs = TracedFs::default();
    obs.register_repo(&repo);
    obs.verb_init(&repo).unwrap();
    assert!(repo.join(".tally/records/.gitignore").is_file());
    std::fs::write(
        repo.join(".tally/records/uncommitted_ref.json"),
        b"{corrupt",
    )
    .unwrap();
    std::fs::create_dir_all(repo.join(".tally/records/dir_pretending.json")).unwrap();
    let (_, bad) = obs.read_records_and_corrupt("verify", &repo).unwrap();
    assert_eq!(bad.len(), 2);
    obs.verb_verify_repair(&repo).unwrap();
    let (_, after_q) = obs.read_records_and_corrupt("verify", &repo).unwrap();
    assert!(
        after_q
            .iter()
            .any(|n| n == ".quarantine-uncommitted_ref.json")
            && after_q
                .iter()
                .any(|n| n == ".quarantine-dir_pretending.json"),
        "#55/#57: uncommitted corrupt file & dir must be quarantined visibly, got {after_q:?}"
    );
}

/// `#58`, `#60`, `#61`: narrower globs, removed vs boundary-moved ack digest, line-level 3-way
/// merge, and corrupted checkpoint `run_id` / stripped `run_event` returning `RunStatus::Corrupt`.
#[test]
fn issues_58_to_61_globs_line_merge_and_corrupt_run() {
    let mut tree = BTreeMap::new();
    tree.insert(
        String::from("src/lib.rs"),
        b"pub fn answer() -> u32 { 42 }\n".to_vec(),
    );

    // `#58` Part 1: src/**/*.rs -> src/*.rs, src/l*.rs, src/lib.rs MUST all be flagged loosened!
    let base_g = Obligation {
        id: String::from("unit"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/**/*.rs")],
        command: vec![String::from("cargo"), String::from("test")],
        requires_negative_control: true,
    };
    for narrower in ["src/*.rs", "src/l*.rs", "src/lib.rs"] {
        let mut h = base_g.clone();
        h.mount_globs = vec![String::from(narrower)];
        assert_eq!(
            detect_loosened_gates(std::slice::from_ref(&base_g), &[h.clone()], &tree).len(),
            1
        );
        assert_eq!(
            oracle::ref_loosened_gate_ids(std::slice::from_ref(&base_g), &[h], &tree).len(),
            1
        );
    }

    // `#58` Part 3: ack for removed gate MUST NOT match a gate moved to another boundary!
    let rem_lg = detect_loosened_gates(std::slice::from_ref(&base_g), &[], &tree);
    let mut boundary_shifted = base_g.clone();
    boundary_shifted.boundary = Boundary::Merge;
    let moved_lg = detect_loosened_gates(std::slice::from_ref(&base_g), &[boundary_shifted], &tree);
    assert_ne!(rem_lg[0].head_digest, moved_lg[0].head_digest);

    // `#60`: line-level 3-way merge combines disjoint edits to line 1 and line 20 cleanly!
    let base_lines: String = (1..=20).fold(String::new(), |mut acc, i| {
        use std::fmt::Write as _;
        let _ = writeln!(acc, "line {i}");
        acc
    });
    let laptop_lines = base_lines.replacen("line 1\n", "line 1 LAPTOP\n", 1);
    let space_lines = base_lines.replacen("line 20\n", "line 20 SPACE\n", 1);
    let merged = merge_three_way_lines(
        base_lines.as_bytes(),
        laptop_lines.as_bytes(),
        space_lines.as_bytes(),
    )
    .expect("disjoint line edits must merge cleanly");
    let merged_str = String::from_utf8(merged).unwrap();
    assert!(merged_str.contains("line 1 LAPTOP\n") && merged_str.contains("line 20 SPACE\n"));

    // `#61`: corrupting `run_id` OR stripping `run_event` MUST return Corrupt (NEVER Closed)!
    let s = PlaneARecord::build(RecordKind::Run, "s", "", vec![], vec![], 1).with_run_event(
        RunEventData {
            run_id: String::from("r1"),
            op: RunOp::Start,
        },
    );
    let mut ck = PlaneARecord::build(RecordKind::Run, "ck", "", vec![s.id.clone()], vec![], 2)
        .with_run_event(RunEventData {
            run_id: String::from("r1"),
            op: RunOp::Checkpoint,
        });
    let cl = PlaneARecord::build(RecordKind::Run, "cl", "", vec![s.id.clone()], vec![], 3)
        .with_run_event(RunEventData {
            run_id: String::from("r1"),
            op: RunOp::Close,
        });
    let mut ck_bad_id = ck.clone();
    ck_bad_id.run_event = Some(RunEventData {
        run_id: String::from("other"),
        op: RunOp::Checkpoint,
    });
    assert_eq!(
        eval_run_status(&[s.clone(), ck_bad_id.clone(), cl.clone()], "r1"),
        RunStatus::Corrupt
    );
    assert_eq!(
        oracle::ref_run_status(&[s.clone(), ck_bad_id, cl.clone()], "r1"),
        RunStatus::Corrupt
    );
    ck.run_event = None;
    assert_eq!(
        eval_run_status(&[s.clone(), ck.clone(), cl.clone()], "r1"),
        RunStatus::Corrupt
    );
    assert_eq!(
        oracle::ref_run_status(&[s, ck, cl], "r1"),
        RunStatus::Corrupt
    );
}

fn run_git_ok(dir: &std::path::Path, args: &[&str]) {
    let out = Command::new("git")
        .current_dir(dir)
        .env("GIT_AUTHOR_NAME", "tester")
        .env("GIT_AUTHOR_EMAIL", "tester@example.com")
        .env("GIT_COMMITTER_NAME", "tester")
        .env("GIT_COMMITTER_EMAIL", "tester@example.com")
        .args(args)
        .output()
        .expect("spawn git");
    assert!(
        out.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// `#63` items 1 & 3: real subprocess inside `gate run` (`false` vs `true`) + quarantine ack!
#[test]
fn issue_63_real_gate_subprocess_and_quarantine_ack() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    run_git_ok(&repo, &["init", "-b", "main"]);
    let src = b"pub fn answer() -> u32 { 42 }\n";
    std::fs::write(repo.join("src/lib.rs"), src).unwrap();
    let mut tree = BTreeMap::new();
    tree.insert(String::from("src/lib.rs"), src.to_vec());
    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/lib.rs"));

    let mut obs = TracedFs::default();
    obs.register_repo(&repo);
    obs.verb_init(&repo).unwrap();

    let ob_fail = Obligation {
        id: String::from("unit"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/lib.rs")],
        command: vec![String::from("false")],
        requires_negative_control: true,
    };
    let rec_fail = obs
        .verb_gate_run_cmd(&repo, &ob_fail, &tree, true, 1)
        .unwrap();
    assert!(!rec_fail.gate_receipt.as_ref().unwrap().exit_zero);
    assert!(matches!(
        admit_boundary(&GateCheckInput {
            changed_paths: &changed,
            boundary: Boundary::Mutate,
            base_obligations: std::slice::from_ref(&ob_fail),
            head_obligations: std::slice::from_ref(&ob_fail),
            acks: &[],
            stored_records: &[StoredRecord::canonical(rec_fail)],
            corrupt_final_files: &[],
            tree_files: &tree,
            fault: FaultMode::None,
        }),
        GateAdmission::Refuse { .. }
    ));

    let ob_pass = Obligation {
        command: vec![String::from("true")],
        ..ob_fail
    };
    let rec_pass = obs
        .verb_gate_run_cmd(&repo, &ob_pass, &tree, true, 2)
        .unwrap();
    assert!(rec_pass.gate_receipt.as_ref().unwrap().exit_zero);

    // Uncommitted corrupt file -> quarantined -> STAYS RED until `--ack-quarantine`!
    std::fs::write(repo.join(".tally/records/lost_ref.json"), b"{half").unwrap();
    obs.verb_verify_repair(&repo).unwrap();
    let (recs, corrupt) = obs.read_records_and_corrupt("verify", &repo).unwrap();
    assert_eq!(corrupt, vec![String::from(".quarantine-lost_ref.json")]);
    assert!(
        !verify_range(
            &[CommitSnapshot::single(recs.clone())],
            &corrupt,
            &tree,
            FaultMode::None
        )
        .ok
    );
    assert!(!oracle::ref_verify_ok(
        &[CommitSnapshot::single(recs)],
        &corrupt,
        &tree
    ));

    let ack_rec = PlaneARecord::build(
        RecordKind::Checkpoint,
        "ack lost ref",
        "",
        vec![],
        vec![],
        3,
    )
    .with_quarantine_ack(".quarantine-lost_ref.json");
    obs.verb_write_record("record", &repo, &ack_rec).unwrap();
    let (recs_acked, corrupt_acked) = obs.read_records_and_corrupt("verify", &repo).unwrap();
    let snaps_acked = [CommitSnapshot::single(recs_acked.clone())];
    assert!(verify_range(&snaps_acked, &corrupt_acked, &tree, FaultMode::None).ok);
    assert!(oracle::ref_verify_ok(&snaps_acked, &corrupt_acked, &tree));
    let adm_acked = admit_boundary(&GateCheckInput {
        changed_paths: &changed,
        boundary: Boundary::Mutate,
        base_obligations: std::slice::from_ref(&ob_pass),
        head_obligations: std::slice::from_ref(&ob_pass),
        acks: &[],
        stored_records: &recs_acked,
        corrupt_final_files: &corrupt_acked,
        tree_files: &tree,
        fault: FaultMode::None,
    });
    assert!(matches!(adm_acked, GateAdmission::Allow { .. }));
}

/// `#63` item 2: Both documented W7 manual operator recovery paths reach green `verify_range`.
#[test]
fn issue_63_w7_manual_operator_recovery_paths() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    run_git_ok(&repo, &["init", "-b", "main"]);
    let src = b"pub fn answer() -> u32 { 42 }\n";
    std::fs::write(repo.join("src/lib.rs"), src).unwrap();
    let mut tree = BTreeMap::new();
    tree.insert(String::from("src/lib.rs"), src.to_vec());

    let mut obs = TracedFs::default();
    obs.register_repo(&repo);
    obs.verb_init(&repo).unwrap();
    let base_rec = PlaneARecord::build(RecordKind::Claim, "base", "", vec![], vec![], 1);
    obs.verb_write_record("record", &repo, &base_rec).unwrap();
    run_git_ok(&repo, &["add", "."]);
    run_git_ok(&repo, &["commit", "-m", "clean base"]);

    // W7 Path 1: committed corrupt record -> git reset --hard clean base -> green!
    std::fs::write(repo.join(".tally/records/bad_committed.json"), b"{corrupt").unwrap();
    run_git_ok(&repo, &["add", "."]);
    run_git_ok(&repo, &["commit", "-m", "bad commit"]);
    let (bad_dag, bad_c) = load_real_git_commit_dag(&repo).unwrap();
    assert!(!verify_range(&bad_dag, &bad_c, &tree, FaultMode::None).ok);
    run_git_ok(&repo, &["reset", "--hard", "HEAD~1"]);
    let (clean_dag, clean_c) = load_real_git_commit_dag(&repo).unwrap();
    assert!(clean_c.is_empty() && verify_range(&clean_dag, &clean_c, &tree, FaultMode::None).ok);

    // W7 Path 2: unpushed parent damaged leaving orphaned child -> restore backup or quarantine+ack!
    let parent = PlaneARecord::build(RecordKind::Claim, "unpushed parent", "", vec![], vec![], 2);
    let child = PlaneARecord::build(
        RecordKind::Claim,
        "child",
        "",
        vec![parent.id.clone()],
        vec![],
        3,
    );
    let p_path = obs.verb_write_record("record", &repo, &parent).unwrap();
    let backup = std::fs::read(&p_path).unwrap();
    obs.verb_write_record("record", &repo, &child).unwrap();
    std::fs::write(&p_path, b"{corrupt").unwrap();
    obs.verb_verify_repair(&repo).unwrap();
    let (r_orph, c_orph) = obs.read_records_and_corrupt("verify", &repo).unwrap();
    assert!(
        !verify_range(
            &[CommitSnapshot::single(r_orph)],
            &c_orph,
            &tree,
            FaultMode::None
        )
        .ok
    );
    // Operator restores parent from backup & acknowledges quarantine -> green!
    std::fs::write(&p_path, backup).unwrap();
    let qname = format!(".quarantine-{}.json", parent.id);
    let ack = PlaneARecord::build(
        RecordKind::Checkpoint,
        "restored parent",
        "",
        vec![],
        vec![],
        4,
    )
    .with_quarantine_ack(qname);
    obs.verb_write_record("record", &repo, &ack).unwrap();
    let (r_ok, c_ok) = obs.read_records_and_corrupt("verify", &repo).unwrap();
    assert!(
        verify_range(
            &[CommitSnapshot::single(r_ok)],
            &c_ok,
            &tree,
            FaultMode::None
        )
        .ok
    );
}

/// `#63` items 5 & 6: `find --why` provenance lookup + real serialized bytes for `tally.impact.v1`,
/// `tally.admission.v1`, and `collet.loc.v1`.
#[test]
fn issue_63_find_why_and_real_seam_jsonl_bytes() {
    let orig = b"fn one() {}\nfn two() {}\n";
    let shifted = b"// header\nfn one() {}\nfn two() {}\n";
    let mut tree = BTreeMap::new();
    tree.insert(String::from("src/a.rs"), shifted.to_vec());

    let c1 = PlaneARecord::build(
        RecordKind::Claim,
        "one is pure",
        "",
        vec![],
        vec![SlicePin::from_live("src/a.rs", orig, 0, 11).unwrap()],
        1,
    );
    let c2 = PlaneARecord::build(
        RecordKind::Claim,
        "derived",
        "",
        vec![c1.id.clone()],
        vec![],
        2,
    );
    let ev = eval_dag(&[c1.clone(), c2.clone()], &tree);

    assert!(find_why(&ev, &tree, "src/a.rs", 1).is_empty());
    let why2 = find_why(&ev, &tree, "src/a.rs", 2);
    assert_eq!(why2.len(), 1);
    assert_eq!(why2[0].record_id, c1.id);
    assert!(matches!(why2[0].pin_status, PinStatus::Moved { .. }));

    let mut changed = BTreeSet::new();
    changed.insert(String::from("src/a.rs"));
    let ob = default_unit_obligation();
    let imp = compute_impact(
        &changed,
        Boundary::Mutate,
        &ev,
        std::slice::from_ref(&ob),
        &[],
        &tree,
    );
    let imp_jsonl = render_impact_jsonl(Boundary::Mutate, &changed, &ev, &imp);
    let imp_lines: Vec<ImpactLineV1> = imp_jsonl
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(imp_lines.len(), 2);
    assert!(
        imp_lines
            .iter()
            .all(|l| l.schema == "tally.impact.v1" && !l.loosened_gates.is_empty())
    );

    let adm = admit_boundary(&GateCheckInput {
        changed_paths: &changed,
        boundary: Boundary::Mutate,
        base_obligations: &[ob],
        head_obligations: &[],
        acks: &[],
        stored_records: &[StoredRecord::canonical(c1), StoredRecord::canonical(c2)],
        corrupt_final_files: &[],
        tree_files: &tree,
        fault: FaultMode::None,
    });
    let adm_jsonl = render_admission_jsonl(Boundary::Mutate, &adm);
    let adm_parsed: AdmissionLineV1 = serde_json::from_str(adm_jsonl.trim()).unwrap();
    assert_eq!(adm_parsed.schema, "tally.admission.v1");
    assert!(!adm_parsed.allowed && !adm_parsed.reasons.is_empty());

    let locs_jsonl = render_stale_locs_jsonl(&ev, &tree);
    let locs: Vec<ColletLocV1> = locs_jsonl
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    assert_eq!(locs.len(), 1);
    assert_eq!(locs[0].schema, "collet.loc.v1");
    assert_eq!(locs[0].severity, "info");
    assert_eq!(locs[0].line, 2);
}

/// Helper invoked under `strace` by `issue_63_and_66_strace_init_and_quarantine_fsync`.
#[test]
fn real_fs_init_and_quarantine_helper() {
    let Ok(dir) = std::env::var("TALLY_INIT_QUARANTINE_STRACE_DIR") else {
        return;
    };
    let repo = PathBuf::from(dir);
    let mut obs = TracedFs::default();
    obs.register_repo(&repo);
    obs.verb_init(&repo).expect("init must succeed");
    std::fs::write(repo.join(".tally/records/bad_uncommitted.json"), b"{half").unwrap();
    obs.verb_verify_repair(&repo)
        .expect("repair must quarantine");
}

/// `#63` item 4 & `#66`: Real Linux `strace` proving `init` fsyncs `.tally/records`, `.tally`,
/// and `repo` root, AND `verify --repair` fsyncs `.tally/records` after quarantine rename!
#[test]
fn issue_63_and_66_strace_init_and_quarantine_fsync() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let trace_path = tmp.path().join("init_q.strace");
    let exe = std::env::current_exe().unwrap();
    let out = Command::new("strace")
        .args([
            "-f",
            "-e",
            "trace=openat,fsync,fdatasync,rename,renameat,renameat2",
            "-o",
            trace_path.to_str().unwrap(),
            exe.to_str().unwrap(),
            "--exact",
            "real_fs_init_and_quarantine_helper",
            "--nocapture",
        ])
        .env("TALLY_INIT_QUARANTINE_STRACE_DIR", &repo)
        .output()
        .expect("strace must be available");
    assert!(
        out.status.success(),
        "strace failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let trace = std::fs::read_to_string(&trace_path).unwrap();
    let repo_s = repo.to_string_lossy().into_owned();
    let tally_s = repo.join(".tally").to_string_lossy().into_owned();
    let recs_s = repo.join(".tally/records").to_string_lossy().into_owned();

    let mut fd_to_path: BTreeMap<String, String> = BTreeMap::new();
    let mut synced_paths: BTreeSet<String> = BTreeSet::new();
    let mut quarantine_rename_idx: Option<usize> = None;
    let mut post_quarantine_dir_sync = false;

    for (idx, line) in trace.lines().enumerate() {
        if line.contains("openat(")
            && let Some(fd) = line.rsplit(" = ").next().map(str::trim)
        {
            for target in [&recs_s, &tally_s, &repo_s] {
                if line.contains(&format!("\"{target}\"")) {
                    fd_to_path.insert(String::from(fd), target.clone());
                    break;
                }
            }
        } else if (line.contains("rename(")
            || line.contains("renameat(")
            || line.contains("renameat2("))
            && line.contains(".quarantine-bad_uncommitted.json")
        {
            quarantine_rename_idx = Some(idx);
        } else if line.contains("fsync(") || line.contains("fdatasync(") {
            for (fd, p) in &fd_to_path {
                if line.contains(&format!("({fd})")) {
                    synced_paths.insert(p.clone());
                    if quarantine_rename_idx.is_some() && p == &recs_s {
                        post_quarantine_dir_sync = true;
                    }
                }
            }
        }
    }
    assert!(
        synced_paths.contains(&recs_s),
        "#63: init must fsync .tally/records"
    );
    assert!(
        synced_paths.contains(&tally_s),
        "#63: init must fsync .tally"
    );
    assert!(
        synced_paths.contains(&repo_s),
        "#63: init must fsync repo root"
    );
    assert!(
        quarantine_rename_idx.is_some(),
        "#63: repair must rename to .quarantine-*"
    );
    assert!(
        post_quarantine_dir_sync,
        "#66: quarantine rename MUST be followed by fsync(dir)"
    );
    println!("STRACE_INIT_AND_QUARANTINE_FSYNC_OK");
}

/// `#64`: Exact 3-commit real Git regression — Commit 2 adds corrupt `half.json`, Commit 3 deletes
/// it (clean working tree) -> `load_real_git_commit_dag` + `verify_range` MUST REFUSE RED!
#[test]
fn issue_64_real_git_dag_intermediate_corrupt_record() {
    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("repo");
    std::fs::create_dir_all(repo.join("src")).unwrap();
    run_git_ok(&repo, &["init", "-b", "main"]);
    std::fs::write(repo.join("src/lib.rs"), b"pub fn x() -> u32 { 1 }\n").unwrap();
    let mut tree = BTreeMap::new();
    tree.insert(
        String::from("src/lib.rs"),
        b"pub fn x() -> u32 { 1 }\n".to_vec(),
    );

    let mut obs = TracedFs::default();
    obs.register_repo(&repo);
    obs.verb_init(&repo).unwrap();
    let good = PlaneARecord::build(RecordKind::Claim, "good", "", vec![], vec![], 1);
    obs.verb_write_record("record", &repo, &good).unwrap();
    run_git_ok(&repo, &["add", "."]);
    run_git_ok(&repo, &["commit", "-m", "c1: good"]);

    std::fs::write(repo.join(".tally/records/half.json"), b"{\"half").unwrap();
    run_git_ok(&repo, &["add", "."]);
    run_git_ok(&repo, &["commit", "-m", "c2: corrupt"]);

    std::fs::remove_file(repo.join(".tally/records/half.json")).unwrap();
    run_git_ok(&repo, &["add", "-A"]);
    run_git_ok(&repo, &["commit", "-m", "c3: remove corrupt"]);

    let (dag, dag_corrupt) = load_real_git_commit_dag(&repo).unwrap();
    assert!(
        dag_corrupt.iter().any(|c| c.ends_with(":half.json")),
        "#64: intermediate corrupt record MUST be reported, got {dag_corrupt:?}"
    );
    assert!(!verify_range(&dag, &dag_corrupt, &tree, FaultMode::None).ok);
    assert!(!oracle::ref_verify_ok(&dag, &dag_corrupt, &tree));
}

/// `#65`: Independent Python-hashlib fixed golden KATs for `obligation_digest`, `compute_record_id`,
/// and positive/negative `glob_matches` table (killing all 4 shared-helper faults!).
#[test]
fn issue_65_golden_kats_for_shared_helpers_and_packet_fields() {
    let ob = Obligation {
        id: String::from("unit"),
        boundary: Boundary::Mutate,
        mount_globs: vec![String::from("src/**/*.rs")],
        command: vec![String::from("cargo"), String::from("test")],
        requires_negative_control: true,
    };
    let ob_hex = obligation_digest(&ob).to_hex();
    assert_eq!(
        ob_hex,
        "089c786198155f328bde7bc4323f6e805a46f4d069b886c7904dd8a453c91427"
    );
    let mut ob_cmd = ob.clone();
    ob_cmd.command = vec![String::from("true")];
    assert_ne!(obligation_digest(&ob_cmd).to_hex(), ob_hex);
    let mut ob_glob = ob.clone();
    ob_glob.mount_globs = vec![String::from("src/*.rs")];
    assert_ne!(obligation_digest(&ob_glob).to_hex(), ob_hex);
    let mut ob_neg = ob;
    ob_neg.requires_negative_control = false;
    assert_ne!(obligation_digest(&ob_neg).to_hex(), ob_hex);

    for (pat, path, want) in [
        ("src/**/*.rs", "src/lib.rs", true),
        ("src/**/*.rs", "src/a/b/c.rs", true),
        ("src/**/*.rs", "src/lib.txt", false),
        ("src/*.rs", "src/lib.rs", true),
        ("src/*.rs", "src/a/lib.rs", false),
        ("src/?.rs", "src/a.rs", true),
        ("src/?.rs", "src/ab.rs", false),
        ("tests/unit.rs", "src/lib.rs", false),
    ] {
        assert_eq!(
            glob_matches(pat, path),
            want,
            "glob_matches({pat:?}, {path:?})"
        );
    }

    let pin = SlicePin::from_live("src/a.rs", b"fn a(){}\n", 0, 8).unwrap();
    let rec = PlaneARecord::build(
        RecordKind::Claim,
        "kat-claim",
        "kat-body",
        vec![String::from("p1")],
        vec![pin],
        42,
    )
    .with_supersedes(vec![String::from("s1")])
    .with_supersede_reason("refactor")
    .with_quarantine_ack(".quarantine-q.json");
    assert_eq!(
        rec.id,
        "6c3bb0407861b1d1f0fa3af0f75db34544d75a2e74b1255a537eda230bdb0166"
    );
    let mut rec_lo = rec.clone();
    rec_lo.pins[0].byte_lo = 1;
    assert_ne!(compute_record_id(&rec_lo).to_hex(), rec.id);
    let mut rec_hi = rec.clone();
    rec_hi.pins[0].byte_hi = 7;
    assert_ne!(compute_record_id(&rec_hi).to_hex(), rec.id);
    let mut rec_reason = rec.clone();
    rec_reason.supersede_reason = Some(String::from("other"));
    assert_ne!(compute_record_id(&rec_reason).to_hex(), rec.id);
    let mut rec_qack = rec.clone();
    rec_qack.quarantine_ack = None;
    assert_ne!(compute_record_id(&rec_qack).to_hex(), rec.id);
}

/// `#66` Part 1: `MemWorld::apply_repair` & real `verb_verify_repair` ancestor + deleted restore.
#[test]
fn issue_66_repair_ancestor_and_deleted_postconditions() {
    let mut w = MemWorld::initial();
    w.apply(
        WorldAction::AppendClaim {
            machine: MachineId::Laptop,
            summary: String::from("c1"),
            pin_path: Some(String::from("src/lib.rs")),
            crash: None,
        },
        FaultMode::None,
    );
    w.apply(WorldAction::Push(MachineId::Laptop), FaultMode::None);
    w.apply(
        WorldAction::TamperRecord {
            machine: MachineId::Laptop,
            record_idx: 0,
        },
        FaultMode::None,
    );
    w.apply(WorldAction::Push(MachineId::Laptop), FaultMode::None);
    w.apply(
        WorldAction::RepairCorrupt {
            machine: MachineId::Laptop,
            crash: None,
        },
        FaultMode::None,
    );
    let (repaired_recs, corrupt_after) =
        w.load_stored_and_corrupt(MachineId::Laptop, FaultMode::None);
    assert!(corrupt_after.is_empty() && repaired_recs.len() == 1);
    assert!(is_record_authentic(&repaired_recs[0]));

    w.apply(
        WorldAction::DropBaseRecord {
            machine: MachineId::Laptop,
            record_idx: 0,
        },
        FaultMode::None,
    );
    assert!(w.laptop.records.is_empty());
    let r_ev = w.apply(
        WorldAction::RepairCorrupt {
            machine: MachineId::Laptop,
            crash: None,
        },
        FaultMode::None,
    );
    assert!(r_ev.repair_restored >= 1 && w.laptop.records.len() == 1);

    let tmp = TempDir::new().unwrap();
    let repo = tmp.path().join("r");
    std::fs::create_dir_all(&repo).unwrap();
    run_git_ok(&repo, &["init", "-b", "main"]);
    let mut obs = TracedFs::default();
    obs.register_repo(&repo);
    obs.verb_init(&repo).unwrap();
    let clean = PlaneARecord::build(RecordKind::Claim, "good", "", vec![], vec![], 1);
    let fpath = obs.verb_write_record("record", &repo, &clean).unwrap();
    run_git_ok(&repo, &["add", "."]);
    run_git_ok(&repo, &["commit", "-m", "c1: clean"]);
    std::fs::remove_file(&fpath).unwrap();
    obs.verb_verify_repair(&repo).unwrap();
    assert!(
        fpath.is_file(),
        "#66: real repair must restore deleted committed record"
    );
    std::fs::write(&fpath, b"{corrupt_head").unwrap();
    run_git_ok(&repo, &["add", "."]);
    run_git_ok(&repo, &["commit", "-m", "c2: corrupt head"]);
    obs.verb_verify_repair(&repo).unwrap();
    let (restored, bad) = obs.read_records_and_corrupt("verify", &repo).unwrap();
    assert!(bad.is_empty() && restored.len() == 1 && restored[0].record.id == clean.id);
}

/// `#66` Part 2: `apply_supersede` postcondition, blank reason, 1-of-2 partial pin, packet reason.
#[test]
fn issue_66_supersede_blank_reason_and_multi_path_postconditions() {
    let mut w = MemWorld::initial();
    w.apply(
        WorldAction::AppendClaim {
            machine: MachineId::Laptop,
            summary: String::from("c1"),
            pin_path: Some(String::from("src/lib.rs")),
            crash: None,
        },
        FaultMode::None,
    );
    w.apply(
        WorldAction::EditSource {
            machine: MachineId::Laptop,
            path: String::from("src/lib.rs"),
            new_bytes: b"pub fn answer() -> u32 { 99 }\n".to_vec(),
        },
        FaultMode::None,
    );
    let sup_ev = w.apply(
        WorldAction::SupersedeClaim {
            machine: MachineId::Laptop,
            target_idx: 0,
            summary: String::from("new-99"),
            pin_path: Some(String::from("src/lib.rs")),
            supersede_reason: Some(String::from("answer changed to 99")),
            crash: None,
        },
        FaultMode::None,
    );
    assert!(sup_ev.supersede_applied == 1 && w.laptop.records.len() == 2);
    let (after_sup, _) = w.load_stored_and_corrupt(MachineId::Laptop, FaultMode::None);
    let recs_sup: Vec<PlaneARecord> = after_sup.iter().map(|s| s.record.clone()).collect();
    let eval_sup = eval_dag(&recs_sup, &w.laptop.tree_files);
    let pkt = project_packet(&eval_sup, 4096, FaultMode::None);
    oracle::ref_check_packet(&eval_sup, &pkt, 4096).unwrap();
    assert!(pkt.jsonl.contains("answer changed to 99"));

    let mut tree2 = BTreeMap::new();
    tree2.insert(String::from("src/a.rs"), b"fn a() { 2 }\n".to_vec());
    tree2.insert(String::from("src/b.rs"), b"fn b() { 2 }\n".to_vec());
    let old_two = PlaneARecord::build(
        RecordKind::Claim,
        "two-path",
        "",
        vec![],
        vec![
            SlicePin::from_live("src/a.rs", b"fn a() { 1 }\n", 0, 12).unwrap(),
            SlicePin::from_live("src/b.rs", b"fn b() { 1 }\n", 0, 12).unwrap(),
        ],
        50,
    );
    let blank_reason = PlaneARecord::build(RecordKind::Claim, "blank", "", vec![], vec![], 51)
        .with_supersedes(vec![old_two.id.clone()])
        .with_supersede_reason("   \t ");
    assert!(!eval_dag(&[old_two.clone(), blank_reason], &tree2)[&old_two.id].resolved);
    let one_of_two = PlaneARecord::build(
        RecordKind::Claim,
        "one-of-two",
        "",
        vec![],
        vec![SlicePin::from_live("src/a.rs", b"fn a() { 2 }\n", 0, 12).unwrap()],
        52,
    )
    .with_supersedes(vec![old_two.id.clone()]);
    assert!(!eval_dag(&[old_two.clone(), one_of_two], &tree2)[&old_two.id].resolved);
    let both_paths = PlaneARecord::build(
        RecordKind::Claim,
        "both",
        "",
        vec![],
        vec![
            SlicePin::from_live("src/a.rs", b"fn a() { 2 }\n", 0, 12).unwrap(),
            SlicePin::from_live("src/b.rs", b"fn b() { 2 }\n", 0, 12).unwrap(),
        ],
        53,
    )
    .with_supersedes(vec![old_two.id.clone()]);
    assert!(eval_dag(&[old_two.clone(), both_paths], &tree2)[&old_two.id].resolved);
}
