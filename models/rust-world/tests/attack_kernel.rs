//! Attack on the world sketch: what its verbs accept. Each test states what the charter asks for.
//! A red test is an open finding; it goes green when the finding is closed.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::process::{Command, Stdio};

use tally_v1_world_sketch::fs_replay::ObservedFsLedger;
use tally_v1_world_sketch::mem_world::{MachineId, MemWorld, WorldAction};
use tally_v1_world_sketch::model::{
    Boundary, FaultMode, GateAdmission, PlaneARecord, RecordKind, SlicePin, Standing,
    VerifyVerdict, admit_boundary, compute_mounted_digest, eval_dag, project_packet, sha256,
    verify_range,
};

const L: MachineId = MachineId::Laptop;
const S: MachineId = MachineId::Space;
const LIB: &str = "src/lib.rs";

fn claim(machine: MachineId, summary: &str) -> WorldAction {
    WorldAction::AppendClaim {
        machine,
        summary: summary.into(),
        pin_path: Some(LIB.into()),
        sigkill_mid_write: false,
    }
}

fn gate_run(machine: MachineId) -> WorldAction {
    WorldAction::GateRun {
        machine,
        gate_id: "unit".into(),
        neg_ctrl_refused: true,
        fake_unsigned_hermetic: false,
    }
}

fn world(actions: Vec<WorldAction>) -> MemWorld {
    let mut w = MemWorld::initial();
    for a in actions {
        w.apply(a, FaultMode::None);
    }
    w
}

fn verify(w: &MemWorld, m: MachineId) -> VerifyVerdict {
    let (recs, corrupt) = w.load_records_and_corrupt(m, FaultMode::None);
    verify_range(
        &w.load_origin_records(),
        &recs,
        &corrupt,
        &w.clone_ref(m).tree_files,
        FaultMode::None,
    )
}

fn gate(w: &MemWorld, m: MachineId) -> GateAdmission {
    let tree = &w.clone_ref(m).tree_files;
    let ev = eval_dag(&w.load_records_and_corrupt(m, FaultMode::None).0, tree);
    let changed = BTreeSet::from([String::from(LIB)]);
    let (base, head) = (&w.origin.base_obligations, &w.clone_ref(m).head_obligations);
    admit_boundary(
        &changed,
        Boundary::Mutate,
        base,
        head,
        &ev,
        tree,
        FaultMode::None,
    )
}

fn key_of(w: &MemWorld, kind: RecordKind) -> String {
    let recs = w.load_records_and_corrupt(L, FaultMode::None).0;
    let r = recs.iter().find(|r| r.kind == kind).expect("record");
    format!("{}.json", r.id)
}

/// The hash is written by hand, and nothing in the suite compares it with a known answer.
#[test]
fn hash_agrees_with_coreutils() {
    for len in [
        0usize, 1, 3, 55, 56, 57, 63, 64, 65, 119, 120, 127, 128, 1000,
    ] {
        let data: Vec<u8> = (0..len).map(|i| u8::try_from(i % 251).unwrap()).collect();
        let mut p = Command::new("sha256sum")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        p.stdin.take().unwrap().write_all(&data).unwrap();
        let out = String::from_utf8(p.wait_with_output().unwrap().stdout).unwrap();
        assert_eq!(out[..64], sha256(&data).to_hex(), "length {len}");
    }
}

#[test]
fn verify_refuses_a_changed_schema_field() {
    let mut w = world(vec![claim(L, "a"), WorldAction::Push(L)]);
    let k = key_of(&w, RecordKind::Claim);
    let json = w.laptop.records[&k].replace("tally.record.v1", "tally.record.v9");
    assert_ne!(json, w.laptop.records[&k]);
    w.laptop.records.insert(k, json);
    assert!(!verify(&w, L).ok, "a record changed on disk passes verify");
}

#[test]
fn verify_refuses_a_record_under_another_name() {
    let mut w = world(vec![claim(L, "a"), WorldAction::Push(L)]);
    let k = key_of(&w, RecordKind::Claim);
    let json = w.laptop.records.remove(&k).unwrap();
    w.laptop
        .records
        .insert(format!("{}.json", "0".repeat(64)), json);
    assert!(!verify(&w, L).ok, "file name is not the id, verify passes");
}

/// A half-written file with a final name.
#[test]
fn verify_reports_a_half_written_record() {
    let mut w = world(vec![claim(L, "a")]);
    let k = key_of(&w, RecordKind::Claim);
    let half = w.laptop.records[&k][..40].to_string();
    w.laptop.records.insert(k, half);
    let v = verify(&w, L);
    assert!(!v.ok, "the half-written record is skipped without a word");
}

/// The same file read by the two readers of this crate.
#[test]
fn both_readers_agree_on_a_half_written_record() {
    let mut w = world(vec![claim(L, "a"), claim(L, "b")]);
    let k = key_of(&w, RecordKind::Claim);
    let half = w.laptop.records[&k][..40].to_string();
    w.laptop.records.insert(k, half);

    let dir = tempfile::TempDir::new().unwrap();
    let store = dir.path().join(".tally/records");
    std::fs::create_dir_all(&store).unwrap();
    for (name, json) in &w.laptop.records {
        std::fs::write(store.join(name), json).unwrap();
    }
    let real = ObservedFsLedger::default().read_records_and_corrupt("verify", dir.path());
    let double = w.load_records_and_corrupt(L, FaultMode::None);
    assert_eq!(real.unwrap(), double);
}

/// A record is cut in the middle of a letter that takes two bytes.
#[test]
fn a_record_cut_inside_a_letter_is_reported_as_corrupt() {
    let dir = tempfile::TempDir::new().unwrap();
    let store = dir.path().join(".tally/records");
    std::fs::create_dir_all(&store).unwrap();
    let bytes = "{\"schema\":\"tally.record.v1\",\"summary\":\"caf\u{e9}".as_bytes();
    std::fs::write(store.join("ab.json"), &bytes[..bytes.len() - 1]).unwrap();
    let got = ObservedFsLedger::default().read_records_and_corrupt("verify", dir.path());
    assert!(got.is_ok(), "no verb can read the store any more: {got:?}");
}

/// The charter protects "records present in any commit of the judged range". The range is c0..c2:
/// c1 adds `a`, c2 deletes it again. `verify_range` is given the two ends only.
#[test]
fn deletion_inside_the_judged_range_is_noticed() {
    let mut w = world(vec![claim(L, "a"), claim(L, "b")]);
    let k = key_of(&w, RecordKind::Claim);
    w.laptop.records.remove(&k); // c2; c0 is the empty origin
    assert!(
        !verify(&w, L).ok,
        "a record of commit c1 is gone and verify passes"
    );
}

/// The store that gates read holds a refutation whose parent link was cut by hand.
#[test]
fn gate_refuses_over_a_tampered_refutation() {
    let mut w = world(vec![claim(L, "a")]);
    w.apply(
        WorldAction::AppendRefutation {
            machine: L,
            target_idx: 0,
            summary: "wrong".into(),
        },
        FaultMode::None,
    );
    w.apply(gate_run(L), FaultMode::None);
    assert!(
        matches!(gate(&w, L), GateAdmission::Refuse { .. }),
        "set-up"
    );

    let k = key_of(&w, RecordKind::Refutation);
    let mut r: PlaneARecord = serde_json::from_str(&w.laptop.records[&k]).unwrap();
    r.parents.clear();
    w.laptop
        .records
        .insert(k, serde_json::to_string(&r).unwrap());
    assert!(!verify(&w, L).ok, "verify does see it");
    let g = gate(&w, L);
    assert!(matches!(g, GateAdmission::Refuse { .. }), "admitted: {g:?}");
}

/// The relational model asks for `some World.live[g.mount]`.
#[test]
fn gate_refuses_when_the_mounted_file_is_gone() {
    let w = world(vec![
        WorldAction::DeleteSource {
            machine: L,
            path: LIB.into(),
        },
        gate_run(L),
    ]);
    let g = gate(&w, L);
    assert!(matches!(g, GateAdmission::Refuse { .. }), "admitted: {g:?}");
}

/// claim <- refutation <- refutation of the refutation. `TallyV1.als` gives the claim `SNo`.
#[test]
fn model_and_world_agree_on_a_refuted_refutation() {
    let c = PlaneARecord::build(RecordKind::Claim, "c", "", vec![], vec![], 1);
    let refute = |t: &PlaneARecord, seq| {
        let p = vec![t.id.clone()];
        PlaneARecord::build(RecordKind::Refutation, "r", "", p, vec![], seq)
    };
    let r1 = refute(&c, 2);
    let r2 = refute(&r1, 3);
    let ev = eval_dag(&[c.clone(), r1, r2], &BTreeMap::new());
    assert_eq!(
        ev[&c.id].standing,
        Standing::No,
        "the world differs from the model"
    );
}

/// The bytes of the line that `froe.toml` declares for `tally.packet.v1`, against the budget.
#[test]
fn packet_lines_fit_the_budget() {
    let src = b"pub fn answer() -> u32 { 42 }\n";
    let tree = BTreeMap::from([(String::from(LIB), src.to_vec())]);
    let recs: Vec<_> = (0..10)
        .map(|i| {
            let pin = SlicePin::from_live(LIB, src, 0, 28).unwrap();
            let s = format!("claim \"{i}\"");
            PlaneARecord::build(RecordKind::Claim, s, "", vec![], vec![pin], i)
        })
        .collect();
    let ev = eval_dag(&recs, &tree);
    let budget = 1050;
    let pkt = project_packet(&ev, budget, FaultMode::None);
    let bytes: usize = pkt
        .record_ids
        .iter()
        .map(|id| {
            let line = serde_json::json!({
                "schema": "tally.packet.v1", "tier": 4, "record_id": id, "kind": "claim",
                "standing": "yes", "summary": ev[id].record.summary, "bytes": 100,
            });
            line.to_string().len() + 1
        })
        .sum();
    assert!(
        bytes <= budget,
        "{} lines, {bytes} bytes, counted as {}, budget {budget}",
        pkt.record_ids.len(),
        pkt.total_bytes
    );
}

/// A tampered or shortened store is pushed by an ordinary `git push`; nothing in Git stops it.
#[test]
fn a_tampered_record_can_reach_origin_in_the_world() {
    let mut w = world(vec![claim(L, "a"), claim(L, "b")]);
    w.apply(
        WorldAction::TamperRecord {
            machine: L,
            record_idx: 0,
        },
        FaultMode::None,
    );
    w.apply(WorldAction::Push(L), FaultMode::None);
    assert!(
        !w.origin.records.is_empty(),
        "the push did nothing: the harness looked at its own list of tampered ids"
    );
}

/// The same content gives the same digest as the kernel uses: no second opinion on the mount.
#[test]
fn mount_digest_says_that_a_file_is_missing() {
    let mounts = BTreeSet::from([String::from("a"), String::from("b")]);
    let only_b = BTreeSet::from([String::from("b")]);
    let tree = BTreeMap::from([(String::from("b"), b"x".to_vec())]);
    assert_ne!(
        compute_mounted_digest(&tree, &mounts),
        compute_mounted_digest(&tree, &only_b),
        "a missing mounted file leaves no mark in the digest"
    );
    let _ = S;
}
