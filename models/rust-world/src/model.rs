//! Pure design-stage model of `tally` v1:
//! - FIPS 180-4 SHA-256 content addressing and prefix-free canonical encoding
//! - 4-way `SlicePin` staleness (`Ok`, `Moved`, `Stale`, `Gone`)
//! - Monotone Kleene 3-valued DAG fixpoint (`Standing::{No, Unknown, Yes}`)
//! - Commutative/associative/idempotent two-machine run-lifecycle join-semilattice (`eval_run_status`)
//! - Honest `verify_range` (zero caller-supplied `RangeFacts`, zero unsigned `"hermetic"`,
//!   explicitly flagging truncated/corrupt final `.json` files as tampered)
//! - Base-anchored single-closure $M$ `impact` & `gate check` (`base ∪ head` + loosened-gate detection)
//! - Deterministic byte-bounded handover `packet` projection
//! - Seven single-switch `FaultMode` standing negative controls

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Domain separation prefix for canonical v1 record encoding.
pub const RECORD_DOMAIN_TAG: &[u8] = b"tally.record.v1\0";
/// Domain separation prefix for single-closure $M$ mounted tree hashing.
pub const MOUNTED_DOMAIN_TAG: &[u8] = b"tally.mounted.v1\0";

/// Standing negative-control fault switches (`W5`/`W6`/`W9`).
///
/// Every non-`None` variant plants exactly one defect that MUST be caught RED by
/// the world's objective invariants (`O1`–`O3`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FaultMode {
    /// Honest v1 design (all invariants must pass).
    None,
    /// O1 mutant: skip content-hash verification inside `verify_range`.
    SkipContentHashVerify,
    /// O1 mutant: skip append-only `base ⊆ head` check inside `verify_range`.
    SkipBaseMonotonicity,
    /// O2 mutant: allow unsigned `"hermetic": true` bypass in `gate check`.
    TrustUnsignedHermeticBypass,
    /// O2 mutant: ignore stale/gone pins on changed paths during `gate check`.
    IgnoreStalePinInGate,
    /// O2 mutant: evaluate only `head` `.tally/gates/*.toml`, ignoring removed/loosened `base` gates.
    EvaluateOnlyHeadGates,
    /// O3 mutant: store new records only in machine-local cache (lost on space-machine vanish).
    StoreRecordOnlyInLocalCache,
    /// O3 mutant: ignore `budget_bytes` when projecting handover packets.
    IgnorePacketByteBudget,
}

/// Pure 32-byte SHA-256 digest.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Digest(pub [u8; 32]);

impl Digest {
    pub fn to_hex(self) -> String {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        let mut out = String::with_capacity(64);
        for b in self.0 {
            out.push(char::from(HEX[usize::from(b >> 4)]));
            out.push(char::from(HEX[usize::from(b & 0x0f)]));
        }
        out
    }

    pub fn from_hex(text: &str) -> Result<Self, String> {
        let bytes = text.as_bytes();
        if bytes.len() != 64 {
            return Err(String::from("hex digest must be 64 lowercase hex chars"));
        }
        let mut out = [0u8; 32];
        for (idx, slot) in out.iter_mut().enumerate() {
            let hi = nibble(bytes[idx * 2])?;
            let lo = nibble(bytes[idx * 2 + 1])?;
            *slot = (hi << 4) | lo;
        }
        Ok(Self(out))
    }
}

fn nibble(b: u8) -> Result<u8, String> {
    match b {
        b'0'..=b'9' => Ok(b - b'0'),
        b'a'..=b'f' => Ok(b - b'a' + 10),
        _ => Err(format!("invalid lowercase hex byte: {b}")),
    }
}

const K256: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// Pure FIPS 180-4 SHA-256.
pub fn sha256(data: &[u8]) -> Digest {
    let mut state: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let mut offset = 0usize;
    while data.len().saturating_sub(offset) >= 64 {
        let mut blk = [0u8; 64];
        blk.copy_from_slice(&data[offset..offset + 64]);
        compress(&mut state, &blk);
        offset += 64;
    }

    let rem = data.len().saturating_sub(offset);
    let mut tail = [0u8; 128];
    tail[..rem].copy_from_slice(&data[offset..]);
    tail[rem] = 0x80;
    let blocks = if rem < 56 { 1 } else { 2 };
    let len_pos = if blocks == 1 { 56 } else { 120 };
    let bit_len = (data.len() as u64).wrapping_mul(8);
    tail[len_pos..len_pos + 8].copy_from_slice(&bit_len.to_be_bytes());

    let mut b1 = [0u8; 64];
    b1.copy_from_slice(&tail[..64]);
    compress(&mut state, &b1);
    if blocks == 2 {
        let mut b2 = [0u8; 64];
        b2.copy_from_slice(&tail[64..128]);
        compress(&mut state, &b2);
    }

    let mut out = [0u8; 32];
    for (idx, word) in state.iter().enumerate() {
        out[idx * 4..idx * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    Digest(out)
}

fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
    let mut sched = [0u32; 64];
    for i in 0..16 {
        sched[i] = u32::from_be_bytes([
            block[i * 4],
            block[i * 4 + 1],
            block[i * 4 + 2],
            block[i * 4 + 3],
        ]);
    }
    for i in 16..64 {
        let s0 =
            sched[i - 15].rotate_right(7) ^ sched[i - 15].rotate_right(18) ^ (sched[i - 15] >> 3);
        let s1 =
            sched[i - 2].rotate_right(17) ^ sched[i - 2].rotate_right(19) ^ (sched[i - 2] >> 10);
        sched[i] = sched[i - 16]
            .wrapping_add(s0)
            .wrapping_add(sched[i - 7])
            .wrapping_add(s1);
    }

    let [
        mut va,
        mut vb,
        mut vc,
        mut vd,
        mut ve,
        mut vf,
        mut vg,
        mut vh,
    ] = *state;
    for i in 0..64 {
        let s1 = ve.rotate_right(6) ^ ve.rotate_right(11) ^ ve.rotate_right(25);
        let ch = (ve & vf) ^ ((!ve) & vg);
        let t1 = vh
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(K256[i])
            .wrapping_add(sched[i]);
        let s0 = va.rotate_right(2) ^ va.rotate_right(13) ^ va.rotate_right(22);
        let maj = (va & vb) ^ (va & vc) ^ (vb & vc);
        let t2 = s0.wrapping_add(maj);

        vh = vg;
        vg = vf;
        vf = ve;
        ve = vd.wrapping_add(t1);
        vd = vc;
        vc = vb;
        vb = va;
        va = t1.wrapping_add(t2);
    }

    let deltas = [va, vb, vc, vd, ve, vf, vg, vh];
    for (slot, delta) in state.iter_mut().zip(deltas) {
        *slot = slot.wrapping_add(delta);
    }
}

/// Plane-A record kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKind {
    Claim,
    Evidence,
    Refutation,
    Task,
    Checkpoint,
    Run,
}

impl RecordKind {
    const fn tag(self) -> u8 {
        match self {
            Self::Claim => 0,
            Self::Evidence => 1,
            Self::Refutation => 2,
            Self::Task => 3,
            Self::Checkpoint => 4,
            Self::Run => 5,
        }
    }
}

/// Lifecycle operation for an immutable `RecordKind::Run` record.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunOp {
    Start,
    Checkpoint,
    Close,
}

impl RunOp {
    const fn tag(self) -> u8 {
        match self {
            Self::Start => 0,
            Self::Checkpoint => 1,
            Self::Close => 2,
        }
    }
}

/// Run lifecycle metadata attached to `RecordKind::Run` records.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RunEventData {
    pub run_id: String,
    pub op: RunOp,
}

/// Deterministic merged status of a `run_id` across concurrent machines (O3 join-semilattice).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RunStatus {
    Absent,
    Started,
    Active,
    Closed,
    /// Concurrent `Close` and `Checkpoint` exist without causal ordering; requires a follow-up
    /// reconciling `Close` referencing both parents.
    NeedsReconcile {
        concurrent_checkpoints: BTreeSet<String>,
    },
}

/// Four-way `SlicePin` referencing a byte slice in a tracked file.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SlicePin {
    pub path: String,
    pub blob_hash: String,
    pub byte_lo: u32,
    pub byte_hi: u32,
    pub expected_slice_hash: String,
}

impl SlicePin {
    pub fn from_live(path: &str, bytes: &[u8], byte_lo: u32, byte_hi: u32) -> Result<Self, String> {
        if path.is_empty() || path.starts_with('/') || path.contains("..") {
            return Err(format!("invalid pin path: {path}"));
        }
        let lo = usize::try_from(byte_lo).map_err(|_| String::from("lo overflow"))?;
        let hi = usize::try_from(byte_hi).map_err(|_| String::from("hi overflow"))?;
        if lo >= hi || hi > bytes.len() {
            return Err(String::from("slice bounds out of range"));
        }
        Ok(Self {
            path: String::from(path),
            blob_hash: sha256(bytes).to_hex(),
            byte_lo,
            byte_hi,
            expected_slice_hash: sha256(&bytes[lo..hi]).to_hex(),
        })
    }
}

/// Four-way `SlicePin` staleness verdict.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PinStatus {
    Ok,
    Moved { new_byte_lo: u32, new_byte_hi: u32 },
    Stale,
    Gone,
}

/// Pure 4-way evaluation of `pin` against optional live file bytes.
pub fn evaluate_pin(pin: &SlicePin, current_bytes: Option<&[u8]>) -> PinStatus {
    let Some(bytes) = current_bytes else {
        return PinStatus::Gone;
    };
    let Ok(lo) = usize::try_from(pin.byte_lo) else {
        return PinStatus::Gone;
    };
    let Ok(hi) = usize::try_from(pin.byte_hi) else {
        return PinStatus::Gone;
    };
    let slice_len = hi.saturating_sub(lo);
    if slice_len == 0 {
        return PinStatus::Gone;
    }

    if let Some(exact) = bytes.get(lo..hi)
        && sha256(exact).to_hex() == pin.expected_slice_hash
    {
        return PinStatus::Ok;
    }

    if bytes.len() >= slice_len {
        let mut matches = 0u32;
        let mut found_lo = 0usize;
        for pos in 0..=bytes.len().saturating_sub(slice_len) {
            if pos == lo {
                continue;
            }
            if sha256(&bytes[pos..pos + slice_len]).to_hex() == pin.expected_slice_hash {
                matches = matches.saturating_add(1);
                if matches == 1 {
                    found_lo = pos;
                } else {
                    return PinStatus::Stale;
                }
            }
        }
        if matches == 1
            && let (Ok(new_lo), Ok(new_hi)) =
                (u32::try_from(found_lo), u32::try_from(found_lo + slice_len))
        {
            return PinStatus::Moved {
                new_byte_lo: new_lo,
                new_byte_hi: new_hi,
            };
        }
    }

    if hi > bytes.len() {
        PinStatus::Gone
    } else {
        PinStatus::Stale
    }
}

/// Optional gate evidence metadata embedded inside an `Evidence` record.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GateReceiptData {
    pub gate_id: String,
    pub mounted_digest: String,
    pub exit_zero: bool,
    pub negative_control_refused: bool,
    /// Deliberately ignored by honest `tally` v1; only honored under `FaultMode::TrustUnsignedHermeticBypass`.
    #[serde(default)]
    pub unsigned_hermetic_claim: bool,
}

/// Immutable content-addressed Plane-A record stored at `.tally/records/<id>.json`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaneARecord {
    pub schema: String,
    pub id: String,
    pub kind: RecordKind,
    pub summary: String,
    pub body: String,
    pub parents: Vec<String>,
    pub pins: Vec<SlicePin>,
    pub created_seq: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate_receipt: Option<GateReceiptData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_event: Option<RunEventData>,
}

impl PlaneARecord {
    /// Construct a canonically hashed record.
    pub fn build(
        kind: RecordKind,
        summary: impl Into<String>,
        body: impl Into<String>,
        mut parents: Vec<String>,
        mut pins: Vec<SlicePin>,
        created_seq: u64,
    ) -> Self {
        parents.sort();
        parents.dedup();
        pins.sort();
        pins.dedup();
        let mut rec = Self {
            schema: String::from("tally.record.v1"),
            id: String::new(),
            kind,
            summary: summary.into(),
            body: body.into(),
            parents,
            pins,
            created_seq,
            gate_receipt: None,
            run_event: None,
        };
        rec.id = compute_record_id(&rec).to_hex();
        rec
    }

    #[must_use]
    pub fn with_gate_receipt(mut self, receipt: GateReceiptData) -> Self {
        self.gate_receipt = Some(receipt);
        self.id = compute_record_id(&self).to_hex();
        self
    }

    #[must_use]
    pub fn with_run_event(mut self, event: RunEventData) -> Self {
        self.run_event = Some(event);
        self.id = compute_record_id(&self).to_hex();
        self
    }
}

/// Prefix-free injective canonical byte encoding of a record's content.
pub fn encode_canonical(rec: &PlaneARecord) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(RECORD_DOMAIN_TAG);
    buf.push(rec.kind.tag());
    buf.extend_from_slice(&rec.created_seq.to_be_bytes());
    push_lp(&mut buf, rec.summary.as_bytes());
    push_lp(&mut buf, rec.body.as_bytes());

    buf.extend_from_slice(&(u32::try_from(rec.parents.len()).unwrap_or(u32::MAX)).to_be_bytes());
    for p in &rec.parents {
        push_lp(&mut buf, p.as_bytes());
    }

    buf.extend_from_slice(&(u32::try_from(rec.pins.len()).unwrap_or(u32::MAX)).to_be_bytes());
    for pin in &rec.pins {
        push_lp(&mut buf, pin.path.as_bytes());
        push_lp(&mut buf, pin.blob_hash.as_bytes());
        buf.extend_from_slice(&pin.byte_lo.to_be_bytes());
        buf.extend_from_slice(&pin.byte_hi.to_be_bytes());
        push_lp(&mut buf, pin.expected_slice_hash.as_bytes());
    }

    match &rec.gate_receipt {
        None => buf.push(0),
        Some(gr) => {
            buf.push(1);
            push_lp(&mut buf, gr.gate_id.as_bytes());
            push_lp(&mut buf, gr.mounted_digest.as_bytes());
            buf.push(u8::from(gr.exit_zero));
            buf.push(u8::from(gr.negative_control_refused));
            buf.push(u8::from(gr.unsigned_hermetic_claim));
        }
    }

    match &rec.run_event {
        None => buf.push(0),
        Some(re) => {
            buf.push(1);
            push_lp(&mut buf, re.run_id.as_bytes());
            buf.push(re.op.tag());
        }
    }
    buf
}

fn push_lp(buf: &mut Vec<u8>, bytes: &[u8]) {
    let len = u32::try_from(bytes.len()).unwrap_or(u32::MAX);
    buf.extend_from_slice(&len.to_be_bytes());
    buf.extend_from_slice(bytes);
}

pub fn compute_record_id(rec: &PlaneARecord) -> Digest {
    sha256(&encode_canonical(rec))
}

/// Deterministic, order-independent, commutative/associative/idempotent run-status fold.
///
/// If a `Close` and a `Checkpoint` exist for `run_id` and the `Checkpoint` is NOT a causal
/// ancestor (`parents*`) of any `Close`, returns `RunStatus::NeedsReconcile`.
pub fn eval_run_status(records: &[PlaneARecord], run_id: &str) -> RunStatus {
    let mut by_id: BTreeMap<String, &PlaneARecord> = BTreeMap::new();
    for rec in records {
        by_id.entry(rec.id.clone()).or_insert(rec);
    }

    let mut starts: BTreeSet<String> = BTreeSet::new();
    let mut ckpts: BTreeSet<String> = BTreeSet::new();
    let mut closes: BTreeSet<String> = BTreeSet::new();

    for (id, rec) in &by_id {
        if let Some(re) = &rec.run_event
            && re.run_id == run_id
        {
            match re.op {
                RunOp::Start => {
                    starts.insert(id.clone());
                }
                RunOp::Checkpoint => {
                    ckpts.insert(id.clone());
                }
                RunOp::Close => {
                    closes.insert(id.clone());
                }
            }
        }
    }

    if starts.is_empty() && ckpts.is_empty() && closes.is_empty() {
        return RunStatus::Absent;
    }
    if closes.is_empty() {
        return if ckpts.is_empty() {
            RunStatus::Started
        } else {
            RunStatus::Active
        };
    }

    // Compute transitive causal ancestors of all `Close` records.
    let mut covered: BTreeSet<String> = BTreeSet::new();
    let mut frontier: Vec<String> = closes.iter().cloned().collect();
    while let Some(curr) = frontier.pop() {
        if !covered.insert(curr.clone()) {
            continue;
        }
        if let Some(rec) = by_id.get(&curr) {
            for parent in &rec.parents {
                if !covered.contains(parent) {
                    frontier.push(parent.clone());
                }
            }
        }
    }

    let concurrent_checkpoints: BTreeSet<String> = ckpts
        .into_iter()
        .filter(|ck| !covered.contains(ck))
        .collect();
    if concurrent_checkpoints.is_empty() {
        RunStatus::Closed
    } else {
        RunStatus::NeedsReconcile {
            concurrent_checkpoints,
        }
    }
}

/// Kleene 3-valued standing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    No,
    Unknown,
    Yes,
}

impl Standing {
    #[must_use]
    pub const fn and_k(self, other: Self) -> Self {
        match (self, other) {
            (Self::No, _) | (_, Self::No) => Self::No,
            (Self::Unknown, _) | (_, Self::Unknown) => Self::Unknown,
            (Self::Yes, Self::Yes) => Self::Yes,
        }
    }

    #[must_use]
    pub const fn neg_k(self) -> Self {
        match self {
            Self::Yes => Self::No,
            Self::Unknown => Self::Unknown,
            Self::No => Self::Yes,
        }
    }

    pub const fn from_pin(status: PinStatus) -> Self {
        match status {
            PinStatus::Ok | PinStatus::Moved { .. } => Self::Yes,
            PinStatus::Stale => Self::Unknown,
            PinStatus::Gone => Self::No,
        }
    }
}

/// Evaluated record in the judgment DAG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvaluatedRecord {
    pub record: PlaneARecord,
    pub standing: Standing,
    pub pin_statuses: Vec<(SlicePin, PinStatus)>,
}

/// Monotone Kleene 3-valued fixpoint evaluation over content-addressed records.
pub fn eval_dag(
    records: &[PlaneARecord],
    tree_files: &BTreeMap<String, Vec<u8>>,
) -> BTreeMap<String, EvaluatedRecord> {
    let mut by_id: BTreeMap<String, PlaneARecord> = BTreeMap::new();
    for r in records {
        by_id.entry(r.id.clone()).or_insert_with(|| r.clone());
    }
    let ids: Vec<String> = by_id.keys().cloned().collect();
    let n = ids.len();

    let mut local_standing: BTreeMap<String, Standing> = BTreeMap::new();
    let mut pin_map: BTreeMap<String, Vec<(SlicePin, PinStatus)>> = BTreeMap::new();
    for (id, rec) in &by_id {
        let mut loc = Standing::Yes;
        let mut statuses = Vec::new();
        for pin in &rec.pins {
            let st = evaluate_pin(pin, tree_files.get(&pin.path).map(Vec::as_slice));
            loc = loc.and_k(Standing::from_pin(st));
            statuses.push((pin.clone(), st));
        }
        local_standing.insert(id.clone(), loc);
        pin_map.insert(id.clone(), statuses);
    }

    let mut curr: BTreeMap<String, Standing> = ids
        .iter()
        .map(|id| (id.clone(), Standing::Unknown))
        .collect();

    for _ in 0..=n {
        let mut next = curr.clone();
        let mut changed = false;
        for id in &ids {
            let rec = &by_id[id];
            let mut val = local_standing[id];

            if rec.kind != RecordKind::Refutation {
                for parent in &rec.parents {
                    let ps = curr.get(parent).copied().unwrap_or(Standing::Unknown);
                    val = val.and_k(ps);
                }
            }

            for (other_id, other) in &by_id {
                if other_id != id
                    && other.kind == RecordKind::Refutation
                    && other.parents.iter().any(|p| p == id)
                {
                    let rs = curr.get(other_id).copied().unwrap_or(Standing::Unknown);
                    val = val.and_k(rs.neg_k());
                }
            }

            if next[id] != val {
                next.insert(id.clone(), val);
                changed = true;
            }
        }
        curr = next;
        if !changed {
            break;
        }
    }

    let mut out = BTreeMap::new();
    for id in ids {
        out.insert(
            id.clone(),
            EvaluatedRecord {
                record: by_id[&id].clone(),
                standing: curr[&id],
                pin_statuses: pin_map.remove(&id).unwrap_or_default(),
            },
        );
    }
    out
}

/// Specific refusal reason from honest `verify_range`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyFailure {
    /// A final `.tally/records/<id>.json` file was truncated or failed JSON parsing (AS2 tamper).
    CorruptRecordFile {
        filename: String,
    },
    ContentHashMismatch {
        declared: String,
        computed: String,
    },
    DuplicateRecordId {
        id: String,
    },
    BaseRecordRemoved {
        id: String,
    },
    MissingParent {
        record_id: String,
        parent: String,
    },
    ParentCycle {
        record_id: String,
    },
    PinStale {
        record_id: String,
        path: String,
    },
    PinGone {
        record_id: String,
        path: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyVerdict {
    pub ok: bool,
    pub failures: Vec<VerifyFailure>,
}

/// Honest `verify_range` computing all facts directly from raw records, corrupt final filenames,
/// and live file bytes.
pub fn verify_range(
    base: &[PlaneARecord],
    head: &[PlaneARecord],
    corrupt_final_files: &[String],
    tree_files: &BTreeMap<String, Vec<u8>>,
    fault: FaultMode,
) -> VerifyVerdict {
    let mut failures = Vec::new();
    for fname in corrupt_final_files {
        failures.push(VerifyFailure::CorruptRecordFile {
            filename: fname.clone(),
        });
    }

    let mut seen_head: BTreeSet<String> = BTreeSet::new();
    let mut valid_head: BTreeMap<String, PlaneARecord> = BTreeMap::new();

    for rec in head {
        if !seen_head.insert(rec.id.clone()) {
            failures.push(VerifyFailure::DuplicateRecordId { id: rec.id.clone() });
        }
        if fault != FaultMode::SkipContentHashVerify {
            let computed = compute_record_id(rec).to_hex();
            if computed != rec.id {
                failures.push(VerifyFailure::ContentHashMismatch {
                    declared: rec.id.clone(),
                    computed,
                });
                continue;
            }
        }
        valid_head.insert(rec.id.clone(), rec.clone());
    }

    if fault != FaultMode::SkipBaseMonotonicity {
        for b in base {
            match valid_head.get(&b.id) {
                Some(h) if encode_canonical(b) == encode_canonical(h) => {}
                _ => failures.push(VerifyFailure::BaseRecordRemoved { id: b.id.clone() }),
            }
        }
    }

    for rec in valid_head.values() {
        for p in &rec.parents {
            if !valid_head.contains_key(p) {
                failures.push(VerifyFailure::MissingParent {
                    record_id: rec.id.clone(),
                    parent: p.clone(),
                });
            }
        }
    }

    // Iterative Kahn topological peel for parent cycles.
    let mut resolved: BTreeSet<String> = BTreeSet::new();
    let mut progress = true;
    while progress {
        progress = false;
        for (id, rec) in &valid_head {
            if resolved.contains(id) {
                continue;
            }
            let ready = rec
                .parents
                .iter()
                .all(|p| !valid_head.contains_key(p) || resolved.contains(p));
            if ready {
                resolved.insert(id.clone());
                progress = true;
            }
        }
    }
    for id in valid_head.keys() {
        if !resolved.contains(id) {
            failures.push(VerifyFailure::ParentCycle {
                record_id: id.clone(),
            });
        }
    }

    let head_vec: Vec<PlaneARecord> = valid_head.values().cloned().collect();
    let evaluated = eval_dag(&head_vec, tree_files);
    for (id, ev) in &evaluated {
        for (pin, status) in &ev.pin_statuses {
            match status {
                PinStatus::Stale => failures.push(VerifyFailure::PinStale {
                    record_id: id.clone(),
                    path: pin.path.clone(),
                }),
                PinStatus::Gone => failures.push(VerifyFailure::PinGone {
                    record_id: id.clone(),
                    path: pin.path.clone(),
                }),
                PinStatus::Ok | PinStatus::Moved { .. } => {}
            }
        }
    }

    VerifyVerdict {
        ok: failures.is_empty(),
        failures,
    }
}

/// Boundary for deterministic single-closure $M$ `impact` & `gate check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Boundary {
    Mutate,
    Commit,
    Merge,
}

/// Plain Git-reviewed single-closure $M$ obligation (`.tally/gates/*.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Obligation {
    pub id: String,
    pub boundary: Boundary,
    pub mount_paths: BTreeSet<String>,
    pub requires_negative_control: bool,
}

/// A `base` obligation removed or weakened in `head`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LoosenedGate {
    pub gate_id: String,
    pub reason: String,
}

/// Detect any `base` obligation removed, narrowed in `mount_paths`, or stripped of negative
/// control requirements in `head`.
pub fn detect_loosened_gates(base: &[Obligation], head: &[Obligation]) -> Vec<LoosenedGate> {
    let mut out = Vec::new();
    for b in base {
        let matched = head
            .iter()
            .find(|h| h.id == b.id && h.boundary == b.boundary);
        match matched {
            None => out.push(LoosenedGate {
                gate_id: b.id.clone(),
                reason: String::from("removed-in-head"),
            }),
            Some(h) => {
                if !b.mount_paths.is_subset(&h.mount_paths) {
                    out.push(LoosenedGate {
                        gate_id: b.id.clone(),
                        reason: String::from("narrowed-mount-paths"),
                    });
                } else if b.requires_negative_control && !h.requires_negative_control {
                    out.push(LoosenedGate {
                        gate_id: b.id.clone(),
                        reason: String::from("dropped-negative-control"),
                    });
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Compute single-closure $M$ digest directly from live tree file bytes.
pub fn compute_mounted_digest(
    tree_files: &BTreeMap<String, Vec<u8>>,
    mount_paths: &BTreeSet<String>,
) -> Digest {
    let mut buf = Vec::new();
    buf.extend_from_slice(MOUNTED_DOMAIN_TAG);
    for path in mount_paths {
        if let Some(bytes) = tree_files.get(path) {
            push_lp(&mut buf, path.as_bytes());
            buf.extend_from_slice(&sha256(bytes).0);
        }
    }
    sha256(&buf)
}

/// Impact report for changed paths at a boundary (base-anchored).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpactReport {
    pub affected_records: BTreeSet<String>,
    pub owed_gates: Vec<String>,
    pub loosened_gates: Vec<LoosenedGate>,
}

pub fn compute_impact(
    changed_paths: &BTreeSet<String>,
    boundary: Boundary,
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    base_obligations: &[Obligation],
    head_obligations: &[Obligation],
) -> ImpactReport {
    let mut affected: BTreeSet<String> = BTreeSet::new();
    for (id, ev) in evaluated {
        if ev
            .pin_statuses
            .iter()
            .any(|(p, _)| changed_paths.contains(&p.path))
        {
            affected.insert(id.clone());
        }
    }
    let mut changed = true;
    while changed {
        changed = false;
        for (id, ev) in evaluated {
            if !affected.contains(id) && ev.record.parents.iter().any(|p| affected.contains(p)) {
                affected.insert(id.clone());
                changed = true;
            }
        }
    }
    let mut owed: Vec<String> = base_obligations
        .iter()
        .chain(head_obligations.iter())
        .filter(|ob| {
            ob.boundary == boundary && ob.mount_paths.iter().any(|m| changed_paths.contains(m))
        })
        .map(|ob| ob.id.clone())
        .collect();
    owed.sort();
    owed.dedup();
    ImpactReport {
        affected_records: affected,
        owed_gates: owed,
        loosened_gates: detect_loosened_gates(base_obligations, head_obligations),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateAdmission {
    Allow {
        checked_gates: Vec<String>,
    },
    Refuse {
        reasons: Vec<String>,
        loosened_gates: Vec<LoosenedGate>,
    },
}

/// Single-closure $M$ deterministic boundary admission (`tally gate check`), anchored against
/// `base_obligations ∪ head_obligations` and refusing any unacknowledged loosened `base` gates.
pub fn admit_boundary(
    changed_paths: &BTreeSet<String>,
    boundary: Boundary,
    base_obligations: &[Obligation],
    head_obligations: &[Obligation],
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    tree_files: &BTreeMap<String, Vec<u8>>,
    fault: FaultMode,
) -> GateAdmission {
    let mut reasons = Vec::new();
    let loosened = if fault == FaultMode::EvaluateOnlyHeadGates {
        Vec::new()
    } else {
        detect_loosened_gates(base_obligations, head_obligations)
    };

    for lg in &loosened {
        reasons.push(format!("loosened-base-gate:{}:{}", lg.gate_id, lg.reason));
    }

    if fault != FaultMode::IgnoreStalePinInGate {
        for (id, ev) in evaluated {
            let mut touches = false;
            for (pin, st) in &ev.pin_statuses {
                if changed_paths.contains(&pin.path) {
                    touches = true;
                    match st {
                        PinStatus::Stale => {
                            reasons.push(format!("stale-pin:{id}:{}", pin.path));
                        }
                        PinStatus::Gone => {
                            reasons.push(format!("gone-pin:{id}:{}", pin.path));
                        }
                        PinStatus::Ok | PinStatus::Moved { .. } => {}
                    }
                }
            }
            if touches && ev.standing == Standing::No {
                reasons.push(format!("refuted-record:{id}"));
            }
        }
    }

    let effective_obligations: Vec<&Obligation> = if fault == FaultMode::EvaluateOnlyHeadGates {
        head_obligations.iter().collect()
    } else {
        base_obligations
            .iter()
            .chain(head_obligations.iter())
            .collect()
    };

    let mut checked = Vec::new();
    for ob in effective_obligations {
        if ob.boundary != boundary || !ob.mount_paths.iter().any(|m| changed_paths.contains(m)) {
            continue;
        }
        if !checked.contains(&ob.id) {
            checked.push(ob.id.clone());
        }
        let expected_digest = compute_mounted_digest(tree_files, &ob.mount_paths).to_hex();

        let satisfied = evaluated.values().any(|ev| {
            if ev.record.kind != RecordKind::Evidence || ev.standing != Standing::Yes {
                return false;
            }
            if compute_record_id(&ev.record).to_hex() != ev.record.id {
                return false;
            }
            let Some(gr) = &ev.record.gate_receipt else {
                return false;
            };
            if gr.gate_id != ob.id {
                return false;
            }
            if fault == FaultMode::TrustUnsignedHermeticBypass && gr.unsigned_hermetic_claim {
                return true;
            }
            let digest_ok = gr.mounted_digest == expected_digest;
            let ctrl_ok = !ob.requires_negative_control || gr.negative_control_refused;
            gr.exit_zero && digest_ok && ctrl_ok
        });

        if !satisfied {
            let tag = format!("unmet-obligation:{}", ob.id);
            if !reasons.contains(&tag) {
                reasons.push(tag);
            }
        }
    }

    if reasons.is_empty() {
        GateAdmission::Allow {
            checked_gates: checked,
        }
    } else {
        GateAdmission::Refuse {
            reasons,
            loosened_gates: loosened,
        }
    }
}

/// Deterministic byte-bounded handover packet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandoverPacket {
    pub budget_bytes: usize,
    pub total_bytes: usize,
    pub omitted_count: usize,
    pub record_ids: Vec<String>,
}

const PACKET_ENTRY_OVERHEAD: usize = 96;

pub fn project_packet(
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    budget_bytes: usize,
    fault: FaultMode,
) -> HandoverPacket {
    let all_recs: Vec<PlaneARecord> = evaluated.values().map(|e| e.record.clone()).collect();
    let mut needs_reconcile_runs: BTreeSet<String> = BTreeSet::new();
    for rec in &all_recs {
        if let Some(re) = &rec.run_event
            && matches!(
                eval_run_status(&all_recs, &re.run_id),
                RunStatus::NeedsReconcile { .. }
            )
        {
            needs_reconcile_runs.insert(re.run_id.clone());
        }
    }

    let mut items: Vec<(u8, u8, u64, String, usize)> = evaluated
        .values()
        .map(|ev| {
            let has_bad_pin = ev
                .pin_statuses
                .iter()
                .any(|(_, st)| matches!(st, PinStatus::Stale | PinStatus::Gone));
            let is_reconcile_run = ev
                .record
                .run_event
                .as_ref()
                .is_some_and(|re| needs_reconcile_runs.contains(&re.run_id));
            let tier = if is_reconcile_run || ev.record.kind == RecordKind::Task {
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
            let sev = match ev.standing {
                Standing::No => 0,
                Standing::Unknown => 1,
                Standing::Yes => 2,
            };
            let bytes = PACKET_ENTRY_OVERHEAD + ev.record.summary.len();
            (
                tier,
                sev,
                ev.record.created_seq,
                ev.record.id.clone(),
                bytes,
            )
        })
        .collect();

    items.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| a.3.cmp(&b.3))
    });

    let mut total_bytes = 0usize;
    let mut omitted = 0usize;
    let mut selected = Vec::new();
    for (idx, (_, _, _, id, bytes)) in items.iter().enumerate() {
        if fault == FaultMode::IgnorePacketByteBudget
            || total_bytes.saturating_add(*bytes) <= budget_bytes
        {
            total_bytes = total_bytes.saturating_add(*bytes);
            selected.push(id.clone());
        } else {
            omitted = items.len().saturating_sub(idx);
            break;
        }
    }

    HandoverPacket {
        budget_bytes,
        total_bytes,
        omitted_count: omitted,
        record_ids: selected,
    }
}
