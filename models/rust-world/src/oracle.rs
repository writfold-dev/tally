//! Independent reference oracle for `models/rust-world` (`W9`, `#52`).
//!
//! Deliberately does NOT call `model.rs`'s `eval_dag`, `evaluate_pin`, `compute_mounted_digest`,
//! `detect_loosened_gates`, `compute_impact`, `eval_run_status`, `verify_range`, or
//! `admit_boundary`. Every objective is recomputed directly from raw structs and raw bytes so a
//! fault in any tool function cannot mask itself by corrupting both the tool and the invariant.

use std::collections::{BTreeMap, BTreeSet};

use crate::model::{
    AckLoosenedGate, Boundary, CommitSnapshot, EvaluatedRecord, GateAdmission, GateReceiptData,
    HandoverPacket, ImpactReport, Obligation, PacketLineV1, PacketMetaLineV1, PinStatus,
    PlaneARecord, RECORD_SCHEMA_V1, RecordKind, RunOp, RunStatus, SlicePin, Standing, StoredRecord,
    compute_record_id, glob_matches, obligation_digest, sha256,
};

/// Independent raw-byte 4-way `SlicePin` classifier (`W9`).
pub fn ref_pin_status(pin: &SlicePin, live: Option<&[u8]>) -> PinStatus {
    let Some(bytes) = live else {
        return PinStatus::Gone;
    };
    let lo = pin.byte_lo as usize;
    let hi = pin.byte_hi as usize;
    if lo > hi || hi > bytes.len() {
        return PinStatus::Gone;
    }
    let slice_len = hi - lo;
    if sha256(&bytes[lo..hi]).to_hex() == pin.expected_slice_hash {
        return PinStatus::Ok;
    }
    if slice_len == 0 || slice_len > bytes.len() {
        return PinStatus::Stale;
    }
    let mut matches = Vec::new();
    for start in 0..=bytes.len() - slice_len {
        if sha256(&bytes[start..start + slice_len]).to_hex() == pin.expected_slice_hash {
            matches.push(start);
            if matches.len() > 1 {
                return PinStatus::Stale;
            }
        }
    }
    if matches.len() == 1 {
        let new_byte_lo = u32::try_from(matches[0]).unwrap_or(u32::MAX);
        PinStatus::Moved {
            new_byte_lo,
            new_byte_hi: new_byte_lo.saturating_add(pin.byte_hi - pin.byte_lo),
        }
    } else {
        PinStatus::Stale
    }
}

/// Independent raw authenticity check.
pub fn ref_is_authentic(sr: &StoredRecord) -> bool {
    sr.record.schema == RECORD_SCHEMA_V1
        && sr.filename == format!("{}.json", sr.record.id)
        && compute_record_id(&sr.record).to_hex() == sr.record.id
}

/// Independent Kleene 3-valued standing and resolution check (`W9`).
pub fn ref_eval_standing(
    records: &[PlaneARecord],
    tree_files: &BTreeMap<String, Vec<u8>>,
) -> BTreeMap<String, (Standing, bool, Vec<PinStatus>)> {
    let by_id: BTreeMap<String, &PlaneARecord> =
        records.iter().map(|r| (r.id.clone(), r)).collect();

    let mut pin_map: BTreeMap<String, Vec<PinStatus>> = BTreeMap::new();
    for (id, rec) in &by_id {
        let sts = rec
            .pins
            .iter()
            .map(|p| ref_pin_status(p, tree_files.get(&p.path).map(Vec::as_slice)))
            .collect();
        pin_map.insert(id.clone(), sts);
    }

    let mut standing: BTreeMap<String, Standing> = by_id
        .keys()
        .map(|id| (id.clone(), Standing::Unknown))
        .collect();

    for _ in 0..=by_id.len().saturating_add(2) {
        let mut next = standing.clone();
        for (id, rec) in &by_id {
            let mut val = Standing::Yes;
            if let Some(sts) = pin_map.get(id) {
                for st in sts {
                    match st {
                        PinStatus::Stale => val = kleene_and(val, Standing::Unknown),
                        PinStatus::Gone => val = kleene_and(val, Standing::No),
                        PinStatus::Ok | PinStatus::Moved { .. } => {}
                    }
                }
            }
            if rec.kind != RecordKind::Refutation {
                for p in &rec.parents {
                    let ps = standing.get(p).copied().unwrap_or(Standing::Unknown);
                    val = kleene_and(val, ps);
                }
            }
            for r in by_id.values() {
                if r.id != *id
                    && r.kind == RecordKind::Refutation
                    && r.parents.iter().any(|p| p == id)
                {
                    let rs = standing.get(&r.id).copied().unwrap_or(Standing::Unknown);
                    val = kleene_and(val, kleene_not(rs));
                }
            }
            next.insert(id.clone(), val);
        }
        if next == standing {
            break;
        }
        standing = next;
    }

    let mut out = BTreeMap::new();
    for (id, rec) in &by_id {
        let st = standing.get(id).copied().unwrap_or(Standing::Unknown);
        let superseded_by_fresh = by_id.values().any(|other| {
            other.id != *id
                && other.kind != RecordKind::Refutation
                && other.supersedes.iter().any(|t| t == id)
                && standing.get(&other.id).copied() == Some(Standing::Yes)
                && ((!rec.pins.is_empty()
                    && rec
                        .pins
                        .iter()
                        .all(|tp| other.pins.iter().any(|p| p.path == tp.path)))
                    || other
                        .supersede_reason
                        .as_deref()
                        .is_some_and(|s| !s.trim().is_empty()))
        });
        let refuted_by_intact = by_id.values().any(|other| {
            other.id != *id
                && other.kind == RecordKind::Refutation
                && other.parents.iter().any(|p| p == id)
                && standing.get(&other.id).copied() == Some(Standing::Yes)
        });
        let resolved = refuted_by_intact || superseded_by_fresh;
        let pins = pin_map.remove(id).unwrap_or_default();
        out.insert(id.clone(), (st, resolved, pins));
    }
    out
}

const fn kleene_and(a: Standing, b: Standing) -> Standing {
    match (a, b) {
        (Standing::No, _) | (_, Standing::No) => Standing::No,
        (Standing::Unknown, _) | (_, Standing::Unknown) => Standing::Unknown,
        (Standing::Yes, Standing::Yes) => Standing::Yes,
    }
}

const fn kleene_not(a: Standing) -> Standing {
    match a {
        Standing::Yes => Standing::No,
        Standing::Unknown => Standing::Unknown,
        Standing::No => Standing::Yes,
    }
}

/// Independent `verify_range` verdict (O1, `W9`) using explicit DFS cycle detection.
pub fn ref_verify_ok(
    commits: &[CommitSnapshot],
    corrupt_files: &[String],
    tree_files: &BTreeMap<String, Vec<u8>>,
) -> bool {
    if commits.is_empty() {
        return corrupt_files.is_empty();
    }
    let mut maps: Vec<BTreeMap<String, PlaneARecord>> = Vec::with_capacity(commits.len());
    for snap in commits {
        let mut seen = BTreeSet::new();
        let mut map = BTreeMap::new();
        for sr in &snap.records {
            if !seen.insert(sr.record.id.clone()) || !ref_is_authentic(sr) {
                return false;
            }
            map.insert(sr.record.id.clone(), sr.record.clone());
        }
        maps.push(map);
    }
    let acked_quarantines: BTreeSet<&str> = maps
        .last()
        .into_iter()
        .flat_map(|m| m.values())
        .filter_map(|r| r.quarantine_ack.as_deref())
        .collect();
    for fname in corrupt_files {
        if fname.starts_with(".quarantine-") && acked_quarantines.contains(fname.as_str()) {
            continue;
        }
        return false;
    }
    let has_dag_parents = commits.iter().any(|c| !c.parents.is_empty());
    if has_dag_parents {
        let by_cid: BTreeMap<&str, &BTreeMap<String, PlaneARecord>> = commits
            .iter()
            .zip(maps.iter())
            .filter(|(c, _)| !c.id.is_empty())
            .map(|(c, m)| (c.id.as_str(), m))
            .collect();
        for (snap, next) in commits.iter().zip(maps.iter()) {
            for p_cid in &snap.parents {
                if let Some(prev) = by_cid.get(p_cid.as_str()) {
                    for (id, rec) in *prev {
                        if next.get(id) != Some(rec) {
                            return false;
                        }
                    }
                }
            }
        }
    } else {
        for pair in maps.windows(2) {
            for (id, rec) in &pair[0] {
                if pair[1].get(id) != Some(rec) {
                    return false;
                }
            }
        }
    }
    let Some(head) = maps.last() else {
        return true;
    };
    for rec in head.values() {
        for p in &rec.parents {
            if !head.contains_key(p) {
                return false;
            }
        }
        for s in &rec.supersedes {
            if !head.contains_key(s) {
                return false;
            }
        }
    }
    if has_cycle_dfs(head) {
        return false;
    }
    let head_vec: Vec<PlaneARecord> = head.values().cloned().collect();
    let eval = ref_eval_standing(&head_vec, tree_files);
    for (_, resolved, pins) in eval.values() {
        if !*resolved
            && pins
                .iter()
                .any(|p| matches!(p, PinStatus::Stale | PinStatus::Gone))
        {
            return false;
        }
    }
    true
}

fn has_cycle_dfs(head: &BTreeMap<String, PlaneARecord>) -> bool {
    let mut color: BTreeMap<&str, u8> = BTreeMap::new();
    for id in head.keys() {
        if color.get(id.as_str()).copied().unwrap_or(0) == 0 && dfs_visit(id, head, &mut color) {
            return true;
        }
    }
    false
}

fn dfs_visit<'a>(
    node: &'a str,
    head: &'a BTreeMap<String, PlaneARecord>,
    color: &mut BTreeMap<&'a str, u8>,
) -> bool {
    color.insert(node, 1);
    if let Some(rec) = head.get(node) {
        for p in &rec.parents {
            match color.get(p.as_str()).copied().unwrap_or(0) {
                1 => return true,
                0 if dfs_visit(p, head, color) => return true,
                _ => {}
            }
        }
    }
    color.insert(node, 2);
    false
}

/// Independent loosened-gate detector (`W9`, `#43`).
pub fn ref_loosened_gate_ids(
    base: &[Obligation],
    head: &[Obligation],
    tree_files: &BTreeMap<String, Vec<u8>>,
) -> BTreeSet<(String, String, String)> {
    let mut out = BTreeSet::new();
    for b in base {
        let b_dig = obligation_digest(b).to_hex();
        let found = head
            .iter()
            .find(|h| h.id == b.id && h.boundary == b.boundary);
        match found {
            None => {
                if let Some(moved) = head
                    .iter()
                    .find(|h| h.id == b.id && h.boundary != b.boundary)
                {
                    out.insert((
                        b.id.clone(),
                        b_dig,
                        format!(
                            "moved-boundary:{:?}:{}",
                            moved.boundary,
                            obligation_digest(moved).to_hex()
                        ),
                    ));
                } else {
                    out.insert((
                        b.id.clone(),
                        b_dig,
                        format!("removed:{}:{:?}", b.id, b.boundary),
                    ));
                }
            }
            Some(h) => {
                let h_dig = obligation_digest(h).to_hex();
                let b_files: BTreeSet<&str> = tree_files
                    .keys()
                    .filter(|p| b.mount_globs.iter().any(|g| glob_matches(g, p)))
                    .map(String::as_str)
                    .collect();
                let h_files: BTreeSet<&str> = tree_files
                    .keys()
                    .filter(|p| h.mount_globs.iter().any(|g| glob_matches(g, p)))
                    .map(String::as_str)
                    .collect();
                let exact_dropped = b
                    .mount_globs
                    .iter()
                    .filter(|g| !g.contains('*') && !g.contains('?'))
                    .any(|g| !h.mount_globs.iter().any(|hg| glob_matches(hg, g)));
                let b_set: BTreeSet<&str> = b.mount_globs.iter().map(String::as_str).collect();
                let h_set: BTreeSet<&str> = h.mount_globs.iter().map(String::as_str).collect();
                let narrowed =
                    !b_files.is_subset(&h_files) || exact_dropped || !b_set.is_subset(&h_set);
                if b.command != h.command
                    || narrowed
                    || (b.requires_negative_control && !h.requires_negative_control)
                {
                    out.insert((b.id.clone(), b_dig, h_dig));
                }
            }
        }
    }
    out
}

/// Independent impact & transitive dependent closure check (`W9`).
pub fn ref_check_impact(
    changed_paths: &BTreeSet<String>,
    records: &[PlaneARecord],
    base_obs: &[Obligation],
    head_obs: &[Obligation],
    tree_files: &BTreeMap<String, Vec<u8>>,
    report: &ImpactReport,
) -> Result<(), String> {
    let mut expected_affected = BTreeSet::new();
    for rec in records {
        if rec.pins.iter().any(|p| changed_paths.contains(&p.path)) {
            expected_affected.insert(rec.id.clone());
        }
    }
    loop {
        let before = expected_affected.len();
        for rec in records {
            if rec.parents.iter().any(|p| expected_affected.contains(p)) {
                expected_affected.insert(rec.id.clone());
            }
        }
        if expected_affected.len() == before {
            break;
        }
    }
    if report.affected_records != expected_affected {
        return Err(format!(
            "O2 oracle mismatch: impact affected_records={:?} != expected={expected_affected:?}",
            report.affected_records
        ));
    }
    let expected_loosened = ref_loosened_gate_ids(base_obs, head_obs, tree_files);
    let actual_loosened: BTreeSet<(String, String, String)> = report
        .loosened_gates
        .iter()
        .map(|l| {
            (
                l.gate_id.clone(),
                l.base_digest.clone(),
                l.head_digest.clone(),
            )
        })
        .collect();
    if actual_loosened != expected_loosened {
        return Err(format!(
            "O2 oracle mismatch: impact loosened_gates={actual_loosened:?} != expected={expected_loosened:?}"
        ));
    }
    Ok(())
}

/// Independent mounted digest computed directly from raw files.
fn ref_mounted_digest_hex(
    tree_files: &BTreeMap<String, Vec<u8>>,
    mount_globs: &[String],
) -> String {
    let mut keys: BTreeSet<String> = tree_files
        .keys()
        .filter(|p| mount_globs.iter().any(|g| glob_matches(g, p)))
        .cloned()
        .collect();
    for g in mount_globs {
        if !g.contains('*') && !g.contains('?') {
            keys.insert(g.clone());
        }
    }
    let mut buf = Vec::from(&b"tally.mounted.v1\0"[..]);
    buf.extend_from_slice(&(u32::try_from(keys.len()).unwrap_or(u32::MAX)).to_be_bytes());
    for k in &keys {
        buf.extend_from_slice(&(u32::try_from(k.len()).unwrap_or(u32::MAX)).to_be_bytes());
        buf.extend_from_slice(k.as_bytes());
        if let Some(bytes) = tree_files.get(k) {
            buf.push(1);
            buf.extend_from_slice(&sha256(bytes).0);
        } else {
            buf.push(0);
        }
    }
    sha256(&buf).to_hex()
}

fn ref_effective_obligations(
    base_obs: &[Obligation],
    head_obs: &[Obligation],
    loosened: &BTreeSet<(String, String, String)>,
    acks: &[AckLoosenedGate],
) -> Vec<Obligation> {
    let mut eff = Vec::new();
    let mut seen = BTreeSet::new();
    for h in head_obs {
        eff.push(h.clone());
        seen.insert((h.id.clone(), h.boundary));
    }
    for b in base_obs {
        let k = (b.id.clone(), b.boundary);
        if !seen.contains(&k) {
            let acked = loosened.iter().any(|(gid, bdig, hdig)| {
                gid == &b.id
                    && acks.iter().any(|a| {
                        &a.gate_id == gid && &a.base_digest == bdig && &a.head_digest == hdig
                    })
            });
            if !acked {
                eff.push(b.clone());
            }
        }
    }
    eff
}

/// Independent `gate check` decision (`W9`, O2).
#[allow(clippy::too_many_arguments)]
pub fn ref_gate_should_allow(
    changed_paths: &BTreeSet<String>,
    boundary: Boundary,
    base_obs: &[Obligation],
    head_obs: &[Obligation],
    acks: &[AckLoosenedGate],
    stored: &[StoredRecord],
    corrupt: &[String],
    tree_files: &BTreeMap<String, Vec<u8>>,
) -> bool {
    if stored.iter().any(|sr| !ref_is_authentic(sr)) {
        return false;
    }
    let acked_quarantines: BTreeSet<&str> = stored
        .iter()
        .filter_map(|sr| sr.record.quarantine_ack.as_deref())
        .collect();
    for fname in corrupt {
        if fname.starts_with(".quarantine-") && acked_quarantines.contains(fname.as_str()) {
            continue;
        }
        return false;
    }
    let loosened = ref_loosened_gate_ids(base_obs, head_obs, tree_files);
    for (gid, bdig, hdig) in &loosened {
        let acked = acks
            .iter()
            .any(|a| &a.gate_id == gid && &a.base_digest == bdig && &a.head_digest == hdig);
        if !acked {
            return false;
        }
    }

    let raw: Vec<PlaneARecord> = stored.iter().map(|s| s.record.clone()).collect();
    let eval = ref_eval_standing(&raw, tree_files);
    for rec in &raw {
        let Some((standing, resolved, pins)) = eval.get(&rec.id) else {
            continue;
        };
        if *resolved {
            continue;
        }
        let mut touches = false;
        for (pin, st) in rec.pins.iter().zip(pins.iter()) {
            if changed_paths.contains(&pin.path) {
                touches = true;
                if matches!(st, PinStatus::Stale | PinStatus::Gone) {
                    return false;
                }
            }
        }
        if touches && *standing != Standing::Yes {
            return false;
        }
    }

    let eff = ref_effective_obligations(base_obs, head_obs, &loosened, acks);

    for ob in &eff {
        if ob.boundary != boundary
            || !changed_paths
                .iter()
                .any(|p| ob.mount_globs.iter().any(|g| glob_matches(g, p)))
        {
            continue;
        }
        let exact_missing = ob
            .mount_globs
            .iter()
            .filter(|g| !g.contains('*') && !g.contains('?'))
            .any(|g| !tree_files.contains_key(g));
        let any_matched = tree_files
            .keys()
            .any(|p| ob.mount_globs.iter().any(|g| glob_matches(g, p)));
        if exact_missing || !any_matched {
            return false;
        }
        let want_mounted = ref_mounted_digest_hex(tree_files, &ob.mount_globs);
        let want_ob = obligation_digest(ob).to_hex();
        let ok = raw.iter().any(|r| {
            let standing = eval.get(&r.id).map(|t| t.0);
            r.kind == RecordKind::Evidence
                && standing == Some(Standing::Yes)
                && matches!(
                    &r.gate_receipt,
                    Some(GateReceiptData {
                        gate_id,
                        obligation_digest,
                        mounted_digest,
                        exit_zero: true,
                        negative_control_refused,
                        ..
                    }) if gate_id == &ob.id
                        && obligation_digest == &want_ob
                        && mounted_digest == &want_mounted
                        && (!ob.requires_negative_control || *negative_control_refused)
                )
        });
        if !ok {
            return false;
        }
    }
    true
}

/// Independent check comparing tool `GateAdmission` against `ref_gate_should_allow`.
pub fn ref_check_gate_verdict(actual: &GateAdmission, expected_allow: bool) -> Result<(), String> {
    let actual_allow = matches!(actual, GateAdmission::Allow { .. });
    if actual_allow != expected_allow {
        return Err(format!(
            "O2 oracle mismatch: gate actual_allow={actual_allow} != oracle_expected={expected_allow} ({actual:?})"
        ));
    }
    Ok(())
}

/// Independent causal-dominator run status observer (`W9`, `#44`, `#61`).
pub fn ref_run_status(records: &[PlaneARecord], run_id: &str) -> RunStatus {
    let mut by_id: BTreeMap<&str, &PlaneARecord> = BTreeMap::new();
    for r in records {
        if r.schema != RECORD_SCHEMA_V1 || compute_record_id(r).to_hex() != r.id {
            return RunStatus::Corrupt;
        }
        if let Some(prev) = by_id.insert(r.id.as_str(), r)
            && prev != r
        {
            return RunStatus::Corrupt;
        }
    }
    let mut all_ids = BTreeSet::new();
    let mut closes = Vec::new();
    let mut has_ckpt = false;
    for r in by_id.values() {
        if let Some(re) = &r.run_event
            && re.run_id == run_id
        {
            all_ids.insert(r.id.clone());
            match re.op {
                RunOp::Start => {}
                RunOp::Checkpoint => has_ckpt = true,
                RunOp::Close => closes.push(r.id.clone()),
            }
        }
    }
    if all_ids.is_empty() {
        return RunStatus::Absent;
    }
    if closes.is_empty() {
        return if has_ckpt {
            RunStatus::Active
        } else {
            RunStatus::Started
        };
    }
    let mut dominating = Vec::new();
    for cid in &closes {
        let mut seen = BTreeSet::new();
        let mut stack = vec![cid.as_str()];
        while let Some(cur) = stack.pop() {
            if seen.insert(cur.to_string())
                && let Some(rec) = by_id.get(cur)
            {
                for p in &rec.parents {
                    stack.push(p.as_str());
                }
            }
        }
        if all_ids.is_subset(&seen) {
            dominating.push(cid.clone());
        }
    }
    if dominating.len() == 1 {
        return RunStatus::Closed;
    }
    let mut tips = BTreeSet::new();
    for id in &all_ids {
        let is_parent = all_ids.iter().any(|other| {
            other != id
                && by_id
                    .get(other.as_str())
                    .is_some_and(|r| r.parents.iter().any(|p| p == id))
        });
        if !is_parent {
            tips.insert(id.clone());
        }
    }
    RunStatus::NeedsReconcile {
        uncovered_tips: tips.into_iter().collect(),
    }
}

/// Independent packet verification (`W9`, `#45`, `#52`): exact JSONL bytes, exact `omitted_count`,
/// monotonic Tier-1..5 priority ordering (with `NeedsReconcile` runs first), and no silent drop
/// of refuted (`Standing::No`) claims!
pub fn ref_check_packet(
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    pkt: &HandoverPacket,
    budget_bytes: usize,
) -> Result<(), String> {
    if pkt.total_bytes != pkt.jsonl.len() || pkt.jsonl.len() > budget_bytes {
        return Err(format!(
            "O3 oracle mismatch: packet bytes mismatch/exceeded (total={} len={} budget={budget_bytes})",
            pkt.total_bytes,
            pkt.jsonl.len()
        ));
    }

    if pkt.record_ids.len() + pkt.omitted_count != evaluated.len() {
        return Err(format!(
            "O3 oracle mismatch: packet omitted_count wrong (included={} + omitted={} != total={})",
            pkt.record_ids.len(),
            pkt.omitted_count,
            evaluated.len()
        ));
    }

    let raw_recs: Vec<PlaneARecord> = evaluated.values().map(|e| e.record.clone()).collect();
    let all_lines: Vec<&str> = pkt.jsonl.lines().collect();
    let mut item_lines = all_lines.as_slice();
    let mut saw_meta = false;
    if let Some(last) = all_lines.last()
        && last.contains("\"tally.packet.meta.v1\"")
    {
        let meta: PacketMetaLineV1 = serde_json::from_str(last)
            .map_err(|e| format!("O3 oracle mismatch: invalid packet meta line: {e}"))?;
        if meta.omitted_count != pkt.omitted_count {
            return Err(format!(
                "O3 oracle mismatch: packet meta omitted_count={} != {}",
                meta.omitted_count, pkt.omitted_count
            ));
        }
        saw_meta = true;
        item_lines = &all_lines[..all_lines.len() - 1];
    }
    if pkt.omitted_count > 0 && budget_bytes >= 80 && !saw_meta {
        return Err(String::from(
            "O3 oracle mismatch: omitted records not reported in packet JSONL meta footer",
        ));
    }

    let parsed_lines: Vec<PacketLineV1> = item_lines
        .iter()
        .map(|l| serde_json::from_str(l))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("O3 oracle mismatch: invalid packet JSONL line: {e}"))?;
    if parsed_lines.len() != pkt.record_ids.len() {
        return Err(String::from(
            "O3 oracle mismatch: packet line count != record_ids.len()",
        ));
    }

    let mut last_tier = 0u8;
    for ((raw_line, line), id) in item_lines
        .iter()
        .zip(parsed_lines.iter())
        .zip(pkt.record_ids.iter())
    {
        last_tier = ref_check_packet_line(raw_line, line, id, evaluated, &raw_recs, last_tier)?;
    }
    Ok(())
}

fn ref_check_packet_line(
    raw_line: &str,
    line: &PacketLineV1,
    id: &str,
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    raw_recs: &[PlaneARecord],
    last_tier: u8,
) -> Result<u8, String> {
    if line.schema != "tally.packet.v1" {
        return Err(format!(
            "O3 oracle mismatch: bad packet schema {}",
            line.schema
        ));
    }
    if line.record_id != id {
        return Err(format!(
            "O3 oracle mismatch: packet line record_id {} != {id}",
            line.record_id
        ));
    }
    if line.bytes != raw_line.len() + 1 {
        return Err(format!(
            "O3 oracle mismatch: packet line bytes {} != {}",
            line.bytes,
            raw_line.len() + 1
        ));
    }
    let Some(ev) = evaluated.get(id) else {
        return Err(format!("O3 oracle mismatch: unknown packet record {id}"));
    };
    if line.kind != ev.record.kind.as_str() {
        return Err(format!(
            "O3 oracle mismatch: packet line kind {} != {}",
            line.kind,
            ev.record.kind.as_str()
        ));
    }
    if line.standing != ev.standing.as_str() {
        return Err(format!(
            "O3 oracle mismatch: packet line standing {} != {} for {id}",
            line.standing,
            ev.standing.as_str()
        ));
    }
    let is_reconcile = ev.record.run_event.as_ref().is_some_and(|re| {
        matches!(
            ref_run_status(raw_recs, &re.run_id),
            RunStatus::NeedsReconcile { .. }
        )
    });
    let has_bad_pin = !ev.resolved
        && ev
            .pin_statuses
            .iter()
            .any(|(_, s)| matches!(s, PinStatus::Stale | PinStatus::Gone));
    let expected_tier = if is_reconcile {
        0
    } else if ev.record.kind == RecordKind::Task {
        1
    } else if has_bad_pin {
        2
    } else if ev.record.kind == RecordKind::Refutation {
        3
    } else if ev.record.kind == RecordKind::Claim {
        4
    } else {
        5
    };
    if line.tier != expected_tier {
        return Err(format!(
            "O3 oracle mismatch: packet line tier {} != expected {expected_tier} for {id}",
            line.tier
        ));
    }
    if expected_tier < last_tier {
        return Err(format!(
            "O3 oracle mismatch: packet tier regressed ({expected_tier} < {last_tier}) at {id}"
        ));
    }
    let expected_summary = match &ev.record.supersede_reason {
        Some(reason) if !reason.trim().is_empty() => {
            format!("{} [supersede: {}]", ev.record.summary, reason)
        }
        _ => ev.record.summary.clone(),
    };
    if line.summary != expected_summary {
        if !line.summary.ends_with("...") {
            return Err(format!(
                "O3 oracle mismatch: truncated packet summary for {id} missing '...' suffix: {:?}",
                line.summary
            ));
        }
        let prefix = &line.summary[..line.summary.len() - 3];
        if !expected_summary.starts_with(prefix) {
            return Err(format!(
                "O3 oracle mismatch: truncated packet summary prefix mismatch for {id}"
            ));
        }
    }
    Ok(expected_tier)
}
