//! Pure design-stage model of `tally` v1 (hardened against Round-1 attack `#39`–`#51`):
//! - FIPS 180-4 SHA-256 content addressing + prefix-free canonical encoding (covering `schema`,
//!   `supersedes`, `gate_receipt`, `run_event`, and all fields)
//! - 4-way `SlicePin` staleness (`Ok`, `Moved`, `Stale`, `Gone`)
//! - Monotone Kleene 3-valued DAG fixpoint (`Standing::{No, Unknown, Yes}`) with `--supersedes`
//!   and `Refutation` controllability
//! - Causal-dominator `eval_run_status` over hash-verified immutable record sets
//! - Honest multi-commit `verify_range` checking filenames, `schema`, content hashes, intermediate
//!   commits (`c_0 ⊆ c_1 ⊆ ... ⊆ c_n`), corrupt final files, and active pins
//! - Base-anchored single-closure $M$ `impact` & `gate check` (real glob matching, `command`
//!   digest binding, missing mounted file refusal, bound `--ack-loosened`, stricter/new head gates)
//! - Exact-JSONL-byte handover `packet` projection with deterministic UTF-8 summary truncation
//! - Eight single-switch `FaultMode` standing negative controls

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// Canonical schema version for Plane-A records.
pub const RECORD_SCHEMA_V1: &str = "tally.record.v1";
/// Domain separation prefix for canonical v1 record encoding.
pub const RECORD_DOMAIN_TAG: &[u8] = b"tally.record.v1\0";
/// Domain separation prefix for single-closure $M$ mounted tree hashing.
pub const MOUNTED_DOMAIN_TAG: &[u8] = b"tally.mounted.v1\0";
/// Domain separation prefix for gate obligation definition hashing.
pub const OBLIGATION_DOMAIN_TAG: &[u8] = b"tally.obligation.v1\0";

/// Standing negative-control fault switches (`W5`/`W6`/`W9`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FaultMode {
    /// Honest v1 design (all invariants must pass).
    None,
    /// O1 mutant: skip content-hash verification inside `verify_range`.
    SkipContentHashVerify,
    /// O1 mutant: skip append-only `c_k ⊆ c_{k+1}` check inside `verify_range`.
    SkipBaseMonotonicity,
    /// O2 mutant: allow unsigned `"hermetic": true` bypass in `gate check`.
    TrustUnsignedHermeticBypass,
    /// O2 mutant: ignore stale/gone pins on changed paths during `gate check`.
    IgnoreStalePinInGate,
    /// O2 mutant: evaluate only `head` `.tally/gates/*.toml`, ignoring loosened `base` gates.
    EvaluateOnlyHeadGates,
    /// O3 mutant: store new records only in machine-local cache (lost on space-machine vanish).
    StoreRecordOnlyInLocalCache,
    /// O3 mutant: ignore `budget_bytes` when projecting handover packets.
    IgnorePacketByteBudget,
    /// AS2 mutant: fail to ignore `.tmp-*` crash debris in `.tally/records/`.
    SkipTmpFilterInReader,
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

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claim => "claim",
            Self::Evidence => "evidence",
            Self::Refutation => "refutation",
            Self::Task => "task",
            Self::Checkpoint => "checkpoint",
            Self::Run => "run",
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

/// Deterministic merged status of a `run_id` computed purely from the hash-verified set of
/// immutable records `(P(Record), ∪)` (`#44`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum RunStatus {
    Absent,
    Started,
    Active,
    Closed,
    /// A `Close` exists, but no single `Close` causally dominates all `Start`, `Checkpoint`, and
    /// `Close` records for this `run_id` (covers both concurrent `Close`+`Checkpoint` and
    /// concurrent unmerged `Close`+`Close`).
    NeedsReconcile {
        uncovered_tips: BTreeSet<String>,
    },
    /// One or more records for this `run_id` failed content-hash or schema verification.
    Corrupt,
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
    pub obligation_digest: String,
    pub mounted_digest: String,
    pub exit_zero: bool,
    pub negative_control_refused: bool,
    /// Ignored by honest `tally` v1; only honored under `FaultMode::TrustUnsignedHermeticBypass`.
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub supersedes: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supersede_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quarantine_ack: Option<String>,
    pub created_seq: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gate_receipt: Option<GateReceiptData>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub run_event: Option<RunEventData>,
}

/// A parsed record paired with the exact filename it was read from inside `.tally/records/`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct StoredRecord {
    pub filename: String,
    pub record: PlaneARecord,
}

impl StoredRecord {
    pub fn canonical(record: PlaneARecord) -> Self {
        let filename = format!("{}.json", record.id);
        Self { filename, record }
    }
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
            schema: String::from(RECORD_SCHEMA_V1),
            id: String::new(),
            kind,
            summary: summary.into(),
            body: body.into(),
            parents,
            pins,
            supersedes: Vec::new(),
            supersede_reason: None,
            quarantine_ack: None,
            created_seq,
            gate_receipt: None,
            run_event: None,
        };
        rec.id = compute_record_id(&rec).to_hex();
        rec
    }

    #[must_use]
    pub fn with_supersedes(mut self, mut target_ids: Vec<String>) -> Self {
        target_ids.sort();
        target_ids.dedup();
        self.supersedes = target_ids;
        self.id = compute_record_id(&self).to_hex();
        self
    }

    #[must_use]
    pub fn with_supersede_reason(mut self, reason: impl Into<String>) -> Self {
        self.supersede_reason = Some(reason.into());
        self.id = compute_record_id(&self).to_hex();
        self
    }

    #[must_use]
    pub fn with_quarantine_ack(mut self, quarantine_filename: impl Into<String>) -> Self {
        self.quarantine_ack = Some(quarantine_filename.into());
        self.id = compute_record_id(&self).to_hex();
        self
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

/// Prefix-free injective canonical byte encoding covering EVERY field including `schema`
/// and `supersedes` (`#41`).
pub fn encode_canonical(rec: &PlaneARecord) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(RECORD_DOMAIN_TAG);
    push_lp(&mut buf, rec.schema.as_bytes());
    buf.push(rec.kind.tag());
    buf.extend_from_slice(&rec.created_seq.to_be_bytes());
    push_lp(&mut buf, rec.summary.as_bytes());
    push_lp(&mut buf, rec.body.as_bytes());

    buf.extend_from_slice(&(u32::try_from(rec.parents.len()).unwrap_or(u32::MAX)).to_be_bytes());
    for p in &rec.parents {
        push_lp(&mut buf, p.as_bytes());
    }

    buf.extend_from_slice(&(u32::try_from(rec.supersedes.len()).unwrap_or(u32::MAX)).to_be_bytes());
    for s in &rec.supersedes {
        push_lp(&mut buf, s.as_bytes());
    }

    match &rec.supersede_reason {
        None => buf.push(0),
        Some(reason) => {
            buf.push(1);
            push_lp(&mut buf, reason.as_bytes());
        }
    }

    match &rec.quarantine_ack {
        None => buf.push(0),
        Some(qname) => {
            buf.push(1);
            push_lp(&mut buf, qname.as_bytes());
        }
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
            push_lp(&mut buf, gr.obligation_digest.as_bytes());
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

/// Check if a stored record passes schema, filename, and content-hash integrity (`#41`/`#42`).
pub fn is_record_authentic(sr: &StoredRecord) -> bool {
    sr.record.schema == RECORD_SCHEMA_V1
        && sr.filename == format!("{}.json", sr.record.id)
        && compute_record_id(&sr.record).to_hex() == sr.record.id
}

/// Deterministic, order-independent, hash-verified run-status observer over the record set
/// (`#44`, `#61`: requires a SINGLE causal dominator `Close` covering all `Start`, `Checkpoint`,
/// and `Close` records for `run_id`, and returns `Corrupt` if ANY record in the store fails
/// schema/hash integrity — even if damage altered `run_id` or stripped `run_event`!).
pub fn eval_run_status(records: &[PlaneARecord], run_id: &str) -> RunStatus {
    let mut by_id: BTreeMap<String, &PlaneARecord> = BTreeMap::new();
    for rec in records {
        if rec.schema != RECORD_SCHEMA_V1 || compute_record_id(rec).to_hex() != rec.id {
            return RunStatus::Corrupt;
        }
        if let Some(prev) = by_id.insert(rec.id.clone(), rec)
            && encode_canonical(prev) != encode_canonical(rec)
        {
            return RunStatus::Corrupt;
        }
    }

    let mut all_run_ids: BTreeSet<String> = BTreeSet::new();
    let mut ckpts: BTreeSet<String> = BTreeSet::new();
    let mut closes: BTreeSet<String> = BTreeSet::new();

    for (id, rec) in &by_id {
        if let Some(re) = &rec.run_event
            && re.run_id == run_id
        {
            all_run_ids.insert(id.clone());
            match re.op {
                RunOp::Start => {}
                RunOp::Checkpoint => {
                    ckpts.insert(id.clone());
                }
                RunOp::Close => {
                    closes.insert(id.clone());
                }
            }
        }
    }

    if all_run_ids.is_empty() {
        return RunStatus::Absent;
    }
    if closes.is_empty() {
        return if ckpts.is_empty() {
            RunStatus::Started
        } else {
            RunStatus::Active
        };
    }

    // Find whether ANY single `Close` record causally dominates ALL records for `run_id`.
    for cl_id in &closes {
        let dom_set = causal_ancestors(&by_id, cl_id);
        if all_run_ids.is_subset(&dom_set) {
            return RunStatus::Closed;
        }
    }

    // Collect maximal tips (records for `run_id` that have no child for `run_id`).
    let mut has_child: BTreeSet<String> = BTreeSet::new();
    for id in &all_run_ids {
        if let Some(rec) = by_id.get(id) {
            for p in &rec.parents {
                if all_run_ids.contains(p) {
                    has_child.insert(p.clone());
                }
            }
        }
    }
    let uncovered_tips: BTreeSet<String> = all_run_ids
        .into_iter()
        .filter(|id| !has_child.contains(id))
        .collect();
    RunStatus::NeedsReconcile { uncovered_tips }
}

fn causal_ancestors(by_id: &BTreeMap<String, &PlaneARecord>, start: &str) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut stack = vec![String::from(start)];
    while let Some(curr) = stack.pop() {
        if !seen.insert(curr.clone()) {
            continue;
        }
        if let Some(rec) = by_id.get(&curr) {
            for p in &rec.parents {
                if !seen.contains(p) {
                    stack.push(p.clone());
                }
            }
        }
    }
    seen
}

/// Kleene 3-valued standing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Standing {
    No,
    Unknown,
    Yes,
}

impl Standing {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::No => "no",
            Self::Unknown => "unknown",
            Self::Yes => "yes",
        }
    }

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
    /// `true` iff this record has been resolved by an intact `Refutation` or a fresh
    /// superseding record (`#39` controllability).
    pub resolved: bool,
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

    // Determine resolved (retired/superseded) historical records (`#39`, `#56`):
    // - An intact `Refutation` (standing == Yes) resolves its targets.
    // - A superseding record `sp` resolves target `t` ONLY IF `sp`'s FULL evaluated standing is
    //   `Standing::Yes` (not refuted, not transitively stale) AND either `sp` freshly pins every
    //   path pinned by `t` OR carries an explicit non-empty `supersede_reason`.
    let mut resolved_ids: BTreeSet<String> = BTreeSet::new();
    for (id, rec) in &by_id {
        if rec.kind == RecordKind::Refutation && curr[id] == Standing::Yes {
            for target in &rec.parents {
                resolved_ids.insert(target.clone());
            }
        }
        if rec.kind != RecordKind::Refutation && curr[id] == Standing::Yes {
            let has_reason = rec
                .supersede_reason
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());
            for target_id in &rec.supersedes {
                if target_id == id {
                    continue;
                }
                let Some(target_rec) = by_id.get(target_id) else {
                    continue;
                };
                let covers_paths = !target_rec.pins.is_empty()
                    && target_rec
                        .pins
                        .iter()
                        .all(|tp| rec.pins.iter().any(|p| p.path == tp.path));
                if covers_paths || has_reason {
                    resolved_ids.insert(target_id.clone());
                }
            }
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
                resolved: resolved_ids.contains(&id),
            },
        );
    }
    out
}

/// One commit's `.tally/records/` snapshot in a Git merge DAG `base..head` (`#41`, `#54`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitSnapshot {
    pub id: String,
    pub parents: Vec<String>,
    pub records: Vec<StoredRecord>,
}

impl CommitSnapshot {
    pub fn single(records: Vec<StoredRecord>) -> Self {
        Self {
            id: String::new(),
            parents: Vec::new(),
            records,
        }
    }

    pub fn node(id: impl Into<String>, parents: Vec<String>, records: Vec<StoredRecord>) -> Self {
        Self {
            id: id.into(),
            parents,
            records,
        }
    }
}

/// Specific refusal reason from honest `verify_range`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerifyFailure {
    CorruptRecordFile { filename: String },
    InvalidSchema { id: String, schema: String },
    FilenameIdMismatch { filename: String, id: String },
    ContentHashMismatch { declared: String, computed: String },
    DuplicateRecordId { id: String },
    BaseRecordRemoved { id: String },
    MissingParent { record_id: String, parent: String },
    MissingSupersededTarget { record_id: String, target: String },
    ParentCycle { record_id: String },
    PinStale { record_id: String, path: String },
    PinGone { record_id: String, path: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifyVerdict {
    pub ok: bool,
    pub failures: Vec<VerifyFailure>,
}

/// Honest `verify_range` over ALL commits `c_0..=c_n` in `base..head` (`#39`, `#40`, `#41`).
pub fn verify_range(
    commits: &[CommitSnapshot],
    corrupt_final_files: &[String],
    tree_files: &BTreeMap<String, Vec<u8>>,
    fault: FaultMode,
) -> VerifyVerdict {
    let mut failures = Vec::new();
    let Some(head_snap) = commits.last() else {
        for fname in corrupt_final_files {
            failures.push(VerifyFailure::CorruptRecordFile {
                filename: fname.clone(),
            });
        }
        return VerifyVerdict {
            ok: failures.is_empty(),
            failures,
        };
    };

    let validated_commits = validate_commit_chain(commits, fault, &mut failures);
    let valid_head = validated_commits.last().cloned().unwrap_or_default();

    // `#63`: a `.quarantine-*` loss stays red UNTIL explicitly acknowledged by an authentic record
    // carrying `quarantine_ack == Some(fname)` in `valid_head`.
    let acked_quarantines: BTreeSet<&str> = valid_head
        .values()
        .filter_map(|r| r.quarantine_ack.as_deref())
        .collect();
    for fname in corrupt_final_files {
        if fname.starts_with(".quarantine-") && acked_quarantines.contains(fname.as_str()) {
            continue;
        }
        failures.push(VerifyFailure::CorruptRecordFile {
            filename: fname.clone(),
        });
    }
    check_parents_and_cycles(&valid_head, &mut failures);

    let head_vec: Vec<PlaneARecord> = valid_head.values().cloned().collect();
    let evaluated = eval_dag(&head_vec, tree_files);
    for (id, ev) in &evaluated {
        if ev.resolved {
            continue;
        }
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

    let _ = head_snap;
    VerifyVerdict {
        ok: failures.is_empty(),
        failures,
    }
}

fn validate_commit_chain(
    commits: &[CommitSnapshot],
    fault: FaultMode,
    failures: &mut Vec<VerifyFailure>,
) -> Vec<BTreeMap<String, PlaneARecord>> {
    let mut validated_commits: Vec<BTreeMap<String, PlaneARecord>> =
        Vec::with_capacity(commits.len());
    for snap in commits {
        let mut seen = BTreeSet::new();
        let mut valid_map = BTreeMap::new();
        for sr in &snap.records {
            if !seen.insert(sr.record.id.clone()) {
                failures.push(VerifyFailure::DuplicateRecordId {
                    id: sr.record.id.clone(),
                });
            }
            if sr.record.schema != RECORD_SCHEMA_V1 {
                failures.push(VerifyFailure::InvalidSchema {
                    id: sr.record.id.clone(),
                    schema: sr.record.schema.clone(),
                });
                continue;
            }
            if sr.filename != format!("{}.json", sr.record.id) {
                failures.push(VerifyFailure::FilenameIdMismatch {
                    filename: sr.filename.clone(),
                    id: sr.record.id.clone(),
                });
                continue;
            }
            if fault != FaultMode::SkipContentHashVerify {
                let computed = compute_record_id(&sr.record).to_hex();
                if computed != sr.record.id {
                    failures.push(VerifyFailure::ContentHashMismatch {
                        declared: sr.record.id.clone(),
                        computed,
                    });
                    continue;
                }
            }
            valid_map.insert(sr.record.id.clone(), sr.record.clone());
        }
        validated_commits.push(valid_map);
    }

    if fault != FaultMode::SkipBaseMonotonicity && validated_commits.len() >= 2 {
        let has_dag_parents = commits.iter().any(|c| !c.parents.is_empty());
        if has_dag_parents {
            // `#54`: Git merge-DAG parent monotonicity — every commit `c` MUST preserve every
            // record of each of its own parent commits `p` in the range!
            let by_cid: BTreeMap<&str, &BTreeMap<String, PlaneARecord>> = commits
                .iter()
                .zip(validated_commits.iter())
                .filter(|(c, _)| !c.id.is_empty())
                .map(|(c, m)| (c.id.as_str(), m))
                .collect();
            for (snap, next) in commits.iter().zip(validated_commits.iter()) {
                for parent_cid in &snap.parents {
                    if let Some(prev) = by_cid.get(parent_cid.as_str()) {
                        for (id, rec) in *prev {
                            match next.get(id) {
                                Some(n_rec) if encode_canonical(rec) == encode_canonical(n_rec) => {
                                }
                                _ => failures
                                    .push(VerifyFailure::BaseRecordRemoved { id: id.clone() }),
                            }
                        }
                    }
                }
            }
        } else {
            for pair in validated_commits.windows(2) {
                let prev = &pair[0];
                let next = &pair[1];
                for (id, rec) in prev {
                    match next.get(id) {
                        Some(n_rec) if encode_canonical(rec) == encode_canonical(n_rec) => {}
                        _ => failures.push(VerifyFailure::BaseRecordRemoved { id: id.clone() }),
                    }
                }
            }
        }
    }
    validated_commits
}

fn check_parents_and_cycles(
    valid_head: &BTreeMap<String, PlaneARecord>,
    failures: &mut Vec<VerifyFailure>,
) {
    for rec in valid_head.values() {
        for p in &rec.parents {
            if !valid_head.contains_key(p) {
                failures.push(VerifyFailure::MissingParent {
                    record_id: rec.id.clone(),
                    parent: p.clone(),
                });
            }
        }
        for s in &rec.supersedes {
            if !valid_head.contains_key(s) {
                failures.push(VerifyFailure::MissingSupersededTarget {
                    record_id: rec.id.clone(),
                    target: s.clone(),
                });
            }
        }
    }
    let mut resolved: BTreeSet<String> = BTreeSet::new();
    let mut progress = true;
    while progress {
        progress = false;
        for (id, rec) in valid_head {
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
}

/// Boundary for deterministic single-closure $M$ `impact` & `gate check`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Boundary {
    Mutate,
    Commit,
    Merge,
}

/// Plain Git-reviewed single-closure $M$ obligation (`.tally/gates/*.toml`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Obligation {
    pub id: String,
    pub boundary: Boundary,
    pub mount_globs: Vec<String>,
    pub command: Vec<String>,
    pub requires_negative_control: bool,
}

/// Compute canonical SHA-256 digest of a gate's definition (`#43`).
pub fn obligation_digest(ob: &Obligation) -> Digest {
    let mut buf = Vec::new();
    buf.extend_from_slice(OBLIGATION_DOMAIN_TAG);
    push_lp(&mut buf, ob.id.as_bytes());
    buf.push(match ob.boundary {
        Boundary::Mutate => 0,
        Boundary::Commit => 1,
        Boundary::Merge => 2,
    });
    let mut globs = ob.mount_globs.clone();
    globs.sort();
    globs.dedup();
    buf.extend_from_slice(&(u32::try_from(globs.len()).unwrap_or(u32::MAX)).to_be_bytes());
    for g in &globs {
        push_lp(&mut buf, g.as_bytes());
    }
    buf.extend_from_slice(&(u32::try_from(ob.command.len()).unwrap_or(u32::MAX)).to_be_bytes());
    for arg in &ob.command {
        push_lp(&mut buf, arg.as_bytes());
    }
    buf.push(u8::from(ob.requires_negative_control));
    sha256(&buf)
}

/// Pure glob matcher supporting `*`, `**`, and `?` (`#43`).
pub fn glob_matches(pattern: &str, path: &str) -> bool {
    let pattern_segs: Vec<&str> = pattern.split('/').filter(|s| !s.is_empty()).collect();
    let target_segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    let n = target_segs.len();
    let mut prev = vec![false; n + 1];
    prev[0] = true;
    for p_seg in &pattern_segs {
        let mut curr = vec![false; n + 1];
        if *p_seg == "**" {
            let mut seen = false;
            for j in 0..=n {
                if prev[j] {
                    seen = true;
                }
                curr[j] = seen;
            }
        } else {
            for j in 0..n {
                if prev[j] && seg_matches(p_seg.as_bytes(), target_segs[j].as_bytes()) {
                    curr[j + 1] = true;
                }
            }
        }
        prev = curr;
    }
    prev[n]
}

fn seg_matches(pat: &[u8], seg: &[u8]) -> bool {
    let n = seg.len();
    let mut prev = vec![false; n + 1];
    prev[0] = true;
    for &pb in pat {
        let mut curr = vec![false; n + 1];
        if pb == b'*' {
            let mut seen = false;
            for j in 0..=n {
                if prev[j] {
                    seen = true;
                }
                curr[j] = seen;
            }
        } else {
            for j in 0..n {
                if prev[j] && (pb == b'?' || pb == seg[j]) {
                    curr[j + 1] = true;
                }
            }
        }
        prev = curr;
    }
    prev[n]
}

pub fn path_matches_globs(path: &str, globs: &[String]) -> bool {
    globs.iter().any(|g| glob_matches(g, path))
}

fn is_exact_path_glob(glob: &str) -> bool {
    !glob.contains('*') && !glob.contains('?')
}

/// A `base` obligation removed, narrowed, or modified in `head` (`#43`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct LoosenedGate {
    pub gate_id: String,
    pub base_digest: String,
    pub head_digest: String,
    pub reason: String,
}

/// Explicit bound acknowledgement (`--ack-loosened`) for one exact `(gate_id, base_digest, head_digest)`
/// transition (`#43`).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AckLoosenedGate {
    pub gate_id: String,
    pub base_digest: String,
    pub head_digest: String,
    pub reason: String,
}

/// Detect any `base` obligation removed, narrowed in `mount_globs` (pattern OR matched files),
/// altered in `command`, or stripped of negative control requirements in `head` (`#43`).
pub fn detect_loosened_gates(
    base: &[Obligation],
    head: &[Obligation],
    tree_files: &BTreeMap<String, Vec<u8>>,
) -> Vec<LoosenedGate> {
    let mut out = Vec::new();
    for b in base {
        let b_dig = obligation_digest(b).to_hex();
        let matched = head
            .iter()
            .find(|h| h.id == b.id && h.boundary == b.boundary);
        match matched {
            None => {
                // `#58`: distinguish a gate moved to a different boundary from a true removal so
                // an acknowledgement for "removed" can NEVER cover a moved gate!
                if let Some(moved) = head
                    .iter()
                    .find(|h| h.id == b.id && h.boundary != b.boundary)
                {
                    out.push(LoosenedGate {
                        gate_id: b.id.clone(),
                        base_digest: b_dig,
                        head_digest: format!(
                            "moved-boundary:{:?}:{}",
                            moved.boundary,
                            obligation_digest(moved).to_hex()
                        ),
                        reason: String::from("moved-boundary"),
                    });
                } else {
                    out.push(LoosenedGate {
                        gate_id: b.id.clone(),
                        base_digest: b_dig,
                        head_digest: format!("removed:{}:{:?}", b.id, b.boundary),
                        reason: String::from("removed-in-head"),
                    });
                }
            }
            Some(h) => {
                let h_dig = obligation_digest(h).to_hex();
                let base_globs: BTreeSet<&str> = b.mount_globs.iter().map(String::as_str).collect();
                let head_globs: BTreeSet<&str> = h.mount_globs.iter().map(String::as_str).collect();
                let base_files: BTreeSet<&str> = tree_files
                    .keys()
                    .filter(|p| path_matches_globs(p, &b.mount_globs))
                    .map(String::as_str)
                    .collect();
                let head_files: BTreeSet<&str> = tree_files
                    .keys()
                    .filter(|p| path_matches_globs(p, &h.mount_globs))
                    .map(String::as_str)
                    .collect();
                let exact_dropped = b
                    .mount_globs
                    .iter()
                    .filter(|g| is_exact_path_glob(g))
                    .any(|g| !path_matches_globs(g, &h.mount_globs));

                if b.command != h.command {
                    out.push(LoosenedGate {
                        gate_id: b.id.clone(),
                        base_digest: b_dig,
                        head_digest: h_dig,
                        reason: String::from("command-changed"),
                    });
                } else if !base_files.is_subset(&head_files)
                    || exact_dropped
                    || !base_globs.is_subset(&head_globs)
                {
                    out.push(LoosenedGate {
                        gate_id: b.id.clone(),
                        base_digest: b_dig,
                        head_digest: h_dig,
                        reason: String::from("narrowed-mount-globs"),
                    });
                } else if b.requires_negative_control && !h.requires_negative_control {
                    out.push(LoosenedGate {
                        gate_id: b.id.clone(),
                        base_digest: b_dig,
                        head_digest: h_dig,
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

/// Compute single-closure $M$ digest directly from live tree file bytes with explicit presence
/// markers so missing exact mounted files NEVER collide with smaller sets (`#42`).
pub fn compute_mounted_digest(
    tree_files: &BTreeMap<String, Vec<u8>>,
    mount_globs: &[String],
) -> Digest {
    let mut keys: BTreeSet<String> = tree_files
        .keys()
        .filter(|p| path_matches_globs(p, mount_globs))
        .cloned()
        .collect();
    for g in mount_globs {
        if is_exact_path_glob(g) {
            keys.insert(g.clone());
        }
    }
    let mut buf = Vec::new();
    buf.extend_from_slice(MOUNTED_DOMAIN_TAG);
    buf.extend_from_slice(&(u32::try_from(keys.len()).unwrap_or(u32::MAX)).to_be_bytes());
    for path in &keys {
        push_lp(&mut buf, path.as_bytes());
        match tree_files.get(path) {
            Some(bytes) => {
                buf.push(1);
                buf.extend_from_slice(&sha256(bytes).0);
            }
            None => {
                buf.push(0);
            }
        }
    }
    sha256(&buf)
}

/// Select the effective obligations for a boundary (`#43`):
/// - If `head` has a stricter version of a `base` gate (not loosened), use `head`'s stricter
///   obligation so only ONE digest is owed for that `id`.
/// - If `head` adds a brand-new gate, include it.
/// - If `head` loosened/removed a `base` gate (unless explicitly acknowledged), keep `base` too.
pub fn effective_obligations(
    base: &[Obligation],
    head: &[Obligation],
    tree_files: &BTreeMap<String, Vec<u8>>,
    acks: &[AckLoosenedGate],
    fault: FaultMode,
) -> (Vec<Obligation>, Vec<LoosenedGate>) {
    if fault == FaultMode::EvaluateOnlyHeadGates {
        return (head.to_vec(), Vec::new());
    }
    let loosened = detect_loosened_gates(base, head, tree_files);
    let mut unacked = Vec::new();
    for lg in &loosened {
        let is_acked = acks.iter().any(|a| {
            a.gate_id == lg.gate_id
                && a.base_digest == lg.base_digest
                && a.head_digest == lg.head_digest
        });
        if !is_acked {
            unacked.push(lg.clone());
        }
    }

    let mut result = Vec::new();
    let mut seen_ids = BTreeSet::new();
    for h in head {
        let is_loosened_unacked = unacked.iter().any(|u| u.gate_id == h.id);
        if !is_loosened_unacked {
            result.push(h.clone());
            seen_ids.insert((h.id.clone(), h.boundary));
        }
    }
    for b in base {
        let key = (b.id.clone(), b.boundary);
        if !seen_ids.contains(&key) {
            // If explicitly acknowledged as removed/loosened, don't demand old base digest.
            let acked = loosened.iter().any(|lg| {
                lg.gate_id == b.id
                    && acks.iter().any(|a| {
                        a.gate_id == lg.gate_id
                            && a.base_digest == lg.base_digest
                            && a.head_digest == lg.head_digest
                    })
            });
            if !acked {
                result.push(b.clone());
                seen_ids.insert(key);
            }
        }
    }
    result.sort_by(|a, b| a.id.cmp(&b.id).then_with(|| a.boundary.cmp(&b.boundary)));
    (result, unacked)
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
    tree_files: &BTreeMap<String, Vec<u8>>,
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
    let (eff, _) = effective_obligations(
        base_obligations,
        head_obligations,
        tree_files,
        &[],
        FaultMode::None,
    );
    let mut owed: Vec<String> = eff
        .iter()
        .filter(|ob| {
            ob.boundary == boundary
                && changed_paths
                    .iter()
                    .any(|p| path_matches_globs(p, &ob.mount_globs))
        })
        .map(|ob| ob.id.clone())
        .collect();
    owed.sort();
    owed.dedup();
    ImpactReport {
        affected_records: affected,
        owed_gates: owed,
        loosened_gates: detect_loosened_gates(base_obligations, head_obligations, tree_files),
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

/// Inputs to [`admit_boundary`].
pub struct GateCheckInput<'a> {
    pub changed_paths: &'a BTreeSet<String>,
    pub boundary: Boundary,
    pub base_obligations: &'a [Obligation],
    pub head_obligations: &'a [Obligation],
    pub acks: &'a [AckLoosenedGate],
    pub stored_records: &'a [StoredRecord],
    pub corrupt_final_files: &'a [String],
    pub tree_files: &'a BTreeMap<String, Vec<u8>>,
    pub fault: FaultMode,
}

/// Single-closure $M$ deterministic boundary admission (`tally gate check`), hardening `#39`,
/// `#42`, `#43`, `#46`.
pub fn admit_boundary(input: &GateCheckInput<'_>) -> GateAdmission {
    let mut reasons = Vec::new();

    // 1. Refuse any tampered/corrupt/unacknowledged-quarantine store BEFORE evaluating standing (`#42`, `#63`).
    let acked_quarantines: BTreeSet<&str> = input
        .stored_records
        .iter()
        .filter(|sr| is_record_authentic(sr))
        .filter_map(|sr| sr.record.quarantine_ack.as_deref())
        .collect();
    for fname in input.corrupt_final_files {
        if fname.starts_with(".quarantine-") && acked_quarantines.contains(fname.as_str()) {
            continue;
        }
        reasons.push(format!("corrupt-record:{fname}"));
    }
    for sr in input.stored_records {
        if !is_record_authentic(sr) {
            reasons.push(format!("tampered-ledger:{}", sr.record.id));
        }
    }

    let raw_records: Vec<PlaneARecord> = input
        .stored_records
        .iter()
        .map(|sr| sr.record.clone())
        .collect();
    let evaluated = eval_dag(&raw_records, input.tree_files);

    // 2. Check base vs head gates (`#43`).
    let (eff_obs, unacked_loosened) = effective_obligations(
        input.base_obligations,
        input.head_obligations,
        input.tree_files,
        input.acks,
        input.fault,
    );
    for lg in &unacked_loosened {
        reasons.push(format!("loosened-base-gate:{}:{}", lg.gate_id, lg.reason));
    }

    // 3. Check active (unresolved) records pinning changed paths (`#39` + `#46`).
    if input.fault != FaultMode::IgnoreStalePinInGate {
        for (id, ev) in &evaluated {
            if ev.resolved {
                continue;
            }
            let mut touches = false;
            for (pin, st) in &ev.pin_statuses {
                if input.changed_paths.contains(&pin.path) {
                    touches = true;
                    match st {
                        PinStatus::Stale => reasons.push(format!("stale-pin:{id}:{}", pin.path)),
                        PinStatus::Gone => reasons.push(format!("gone-pin:{id}:{}", pin.path)),
                        PinStatus::Ok | PinStatus::Moved { .. } => {}
                    }
                }
            }
            if touches && ev.standing != Standing::Yes {
                reasons.push(format!("non-yes-standing:{id}:{:?}", ev.standing));
            }
        }
    }

    // 4. Evaluate owed effective obligations against live bytes + missing mounted files (`#42`/`#43`).
    let checked = check_owed_obligations(input, &eff_obs, &evaluated, &mut reasons);

    if reasons.is_empty() {
        GateAdmission::Allow {
            checked_gates: checked,
        }
    } else {
        GateAdmission::Refuse {
            reasons,
            loosened_gates: unacked_loosened,
        }
    }
}

fn check_owed_obligations(
    input: &GateCheckInput<'_>,
    eff_obs: &[Obligation],
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    reasons: &mut Vec<String>,
) -> Vec<String> {
    let mut checked = Vec::new();
    for ob in eff_obs {
        if ob.boundary != input.boundary
            || !input
                .changed_paths
                .iter()
                .any(|p| path_matches_globs(p, &ob.mount_globs))
        {
            continue;
        }
        checked.push(ob.id.clone());

        let mut missing_mount = false;
        for g in &ob.mount_globs {
            if is_exact_path_glob(g) && !input.tree_files.contains_key(g) {
                reasons.push(format!("missing-mounted-file:{}:{g}", ob.id));
                missing_mount = true;
            }
        }
        let matched_any = input
            .tree_files
            .keys()
            .any(|p| path_matches_globs(p, &ob.mount_globs));
        if !matched_any {
            reasons.push(format!("missing-mounted-file:{}", ob.id));
            missing_mount = true;
        }
        if missing_mount {
            continue;
        }

        let expected_mounted = compute_mounted_digest(input.tree_files, &ob.mount_globs).to_hex();
        let expected_ob_dig = obligation_digest(ob).to_hex();

        let satisfied = evaluated.values().any(|ev| {
            if ev.record.kind != RecordKind::Evidence || ev.standing != Standing::Yes {
                return false;
            }
            let Some(gr) = &ev.record.gate_receipt else {
                return false;
            };
            if gr.gate_id != ob.id {
                return false;
            }
            if input.fault == FaultMode::TrustUnsignedHermeticBypass && gr.unsigned_hermetic_claim {
                return true;
            }
            let digest_ok =
                gr.mounted_digest == expected_mounted && gr.obligation_digest == expected_ob_dig;
            let ctrl_ok = !ob.requires_negative_control || gr.negative_control_refused;
            gr.exit_zero && digest_ok && ctrl_ok
        });

        if !satisfied {
            reasons.push(format!("unmet-obligation:{}", ob.id));
        }
    }
    checked
}

/// Wire line matching `froe.toml`'s `tally.packet.v1` seam 1-to-1 (`#45`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacketLineV1 {
    pub schema: String,
    pub tier: u8,
    pub record_id: String,
    pub kind: String,
    pub standing: String,
    pub summary: String,
    pub bytes: usize,
}

/// Exact-byte deterministic handover packet (`#45`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandoverPacket {
    pub budget_bytes: usize,
    pub total_bytes: usize,
    pub omitted_count: usize,
    pub record_ids: Vec<String>,
    pub jsonl: String,
}

/// Serialize a `PacketLineV1` with exact self-consistent byte length (including trailing `\n`).
fn encode_exact_packet_line(
    tier: u8,
    record_id: &str,
    kind: RecordKind,
    standing: Standing,
    summary: &str,
) -> (String, usize) {
    let mut line = PacketLineV1 {
        schema: String::from("tally.packet.v1"),
        tier,
        record_id: String::from(record_id),
        kind: String::from(kind.as_str()),
        standing: String::from(standing.as_str()),
        summary: String::from(summary),
        bytes: 0,
    };
    // Converge in at most 2 iterations so `bytes` equals exact `json.len() + 1` (newline).
    for _ in 0..3 {
        let len = serde_json::to_string(&line).map_or(0, |s| s.len() + 1);
        if line.bytes == len {
            break;
        }
        line.bytes = len;
    }
    let json = serde_json::to_string(&line).unwrap_or_default();
    let total = json.len() + 1;
    (json, total)
}

/// Deterministically truncate `summary` on a valid UTF-8 boundary with `"..."` so its exact
/// serialized `tally.packet.v1` JSONL line fits within `max_bytes` (`#45`).
fn fit_packet_line_in_budget(
    tier: u8,
    record_id: &str,
    kind: RecordKind,
    standing: Standing,
    summary: &str,
    max_bytes: usize,
) -> Option<(String, usize)> {
    let (full_json, full_len) = encode_exact_packet_line(tier, record_id, kind, standing, summary);
    if full_len <= max_bytes {
        return Some((full_json, full_len));
    }
    // Check if even an empty truncated summary ("...") fits.
    let (min_json, min_len) = encode_exact_packet_line(tier, record_id, kind, standing, "...");
    if min_len > max_bytes {
        return None;
    }
    // Binary search largest UTF-8 prefix length such that `prefix + "..."` fits in `max_bytes`.
    let char_bounds: Vec<usize> = summary
        .char_indices()
        .map(|(idx, _)| idx)
        .chain(core::iter::once(summary.len()))
        .collect();
    let mut lo = 0usize;
    let mut hi = char_bounds.len().saturating_sub(1);
    let mut best = (min_json, min_len);
    while lo <= hi {
        let mid = lo + (hi - lo) / 2;
        let cut = char_bounds[mid];
        let mut candidate = String::from(&summary[..cut]);
        candidate.push_str("...");
        let (j, len) = encode_exact_packet_line(tier, record_id, kind, standing, &candidate);
        if len <= max_bytes {
            best = (j, len);
            lo = mid + 1;
        } else if mid == 0 {
            break;
        } else {
            hi = mid - 1;
        }
    }
    Some(best)
}

/// Explicit packet omission footer (`#45`: tells readers in the JSONL stream how many records
/// were omitted when `omitted_count > 0`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PacketMetaLineV1 {
    pub schema: String,
    pub omitted_count: usize,
    pub bytes: usize,
}

fn encode_packet_meta_line(omitted_count: usize) -> (String, usize) {
    let mut meta = PacketMetaLineV1 {
        schema: String::from("tally.packet.meta.v1"),
        omitted_count,
        bytes: 0,
    };
    for _ in 0..3 {
        let len = serde_json::to_string(&meta).map_or(0, |s| s.len() + 1);
        if meta.bytes == len {
            break;
        }
        meta.bytes = len;
    }
    let json = serde_json::to_string(&meta).unwrap_or_default();
    let total = json.len() + 1;
    (json, total)
}

/// Project evaluated records into an exact-byte-bounded handover packet (`#45`, `#56`):
/// - Tier 0: `NeedsReconcile` runs (strictly ahead of tasks so a 9 KB task NEVER starves a run!)
/// - Tier 1: `Task`
/// - Tier 2: Unresolved bad pins
/// - Tier 3: `Refutation`
/// - Tier 4: `Claim`
/// - Tier 5: Other
/// - Emits a `tally.packet.meta.v1` footer line reporting `omitted_count` within `budget_bytes`
///   whenever `omitted_count > 0`.
type RankedPacketItem = (u8, u8, u64, String, RecordKind, Standing, String);

fn rank_packet_items(evaluated: &BTreeMap<String, EvaluatedRecord>) -> Vec<RankedPacketItem> {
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
    let mut items: Vec<RankedPacketItem> = evaluated
        .values()
        .map(|ev| {
            let has_bad_pin = !ev.resolved
                && ev
                    .pin_statuses
                    .iter()
                    .any(|(_, st)| matches!(st, PinStatus::Stale | PinStatus::Gone));
            let is_reconcile_run = ev
                .record
                .run_event
                .as_ref()
                .is_some_and(|re| needs_reconcile_runs.contains(&re.run_id));
            let tier = if is_reconcile_run {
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
            let sev = match ev.standing {
                Standing::No => 0,
                Standing::Unknown => 1,
                Standing::Yes => 2,
            };
            let display_summary = match &ev.record.supersede_reason {
                Some(reason) if !reason.trim().is_empty() => {
                    format!("{} [supersede: {}]", ev.record.summary, reason)
                }
                _ => ev.record.summary.clone(),
            };
            (
                tier,
                sev,
                ev.record.created_seq,
                ev.record.id.clone(),
                ev.record.kind,
                ev.standing,
                display_summary,
            )
        })
        .collect();
    items.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then_with(|| a.1.cmp(&b.1))
            .then_with(|| b.2.cmp(&a.2))
            .then_with(|| a.3.cmp(&b.3))
    });
    items
}

pub fn project_packet(
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    budget_bytes: usize,
    fault: FaultMode,
) -> HandoverPacket {
    let items = rank_packet_items(evaluated);
    let mut lines: Vec<String> = Vec::new();
    let mut selected = Vec::new();
    let mut used = 0usize;
    let mut omitted = 0usize;

    for (tier, _, _, id, kind, standing, summary) in &items {
        if fault == FaultMode::IgnorePacketByteBudget {
            let (line, len) = encode_exact_packet_line(*tier, id, *kind, *standing, summary);
            lines.push(line);
            used += len;
            selected.push(id.clone());
            continue;
        }
        let remaining = budget_bytes.saturating_sub(used);
        if let Some((line, len)) =
            fit_packet_line_in_budget(*tier, id, *kind, *standing, summary, remaining)
        {
            lines.push(line);
            used += len;
            selected.push(id.clone());
        } else {
            omitted += 1;
        }
    }

    let mut meta_line: Option<String> = None;
    if fault != FaultMode::IgnorePacketByteBudget && omitted > 0 {
        loop {
            let (mj, mlen) = encode_packet_meta_line(omitted);
            if used + mlen <= budget_bytes {
                meta_line = Some(mj);
                break;
            }
            if let Some(popped) = lines.pop() {
                used = used.saturating_sub(popped.len() + 1);
                selected.pop();
                omitted += 1;
            } else {
                break;
            }
        }
    }

    let mut jsonl = String::new();
    for line in &lines {
        jsonl.push_str(line);
        jsonl.push('\n');
    }
    if let Some(mj) = meta_line {
        jsonl.push_str(&mj);
        jsonl.push('\n');
    }
    let total_bytes = jsonl.len();
    HandoverPacket {
        budget_bytes,
        total_bytes,
        omitted_count: omitted,
        record_ids: selected,
        jsonl,
    }
}

/// Result of `tally find --why <path>:<line>` (`#63`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhyMatch {
    pub record_id: String,
    pub kind: RecordKind,
    pub standing: Standing,
    pub pin_status: PinStatus,
}

/// Map a 1-based line number in `path` to every record whose `SlicePin` overlaps that line
/// (accounting for `PinStatus::Moved` byte shifts, `#63`).
pub fn find_why(
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    tree_files: &BTreeMap<String, Vec<u8>>,
    path: &str,
    line_1based: usize,
) -> Vec<WhyMatch> {
    if line_1based == 0 {
        return Vec::new();
    }
    let Some(bytes) = tree_files.get(path) else {
        return Vec::new();
    };
    let mut cur_line = 1usize;
    let mut line_lo = 0usize;
    let mut line_hi = bytes.len();
    let mut found_line = false;
    for (idx, &b) in bytes.iter().enumerate() {
        if cur_line == line_1based && !found_line {
            line_lo = idx;
            found_line = true;
        }
        if b == b'\n' {
            if cur_line == line_1based {
                line_hi = idx + 1;
                break;
            }
            cur_line += 1;
        }
    }
    if !found_line {
        return Vec::new();
    }

    let mut out = Vec::new();
    for ev in evaluated.values() {
        for (pin, status) in &ev.pin_statuses {
            if pin.path != path {
                continue;
            }
            let (pin_lo, pin_hi) = match *status {
                PinStatus::Moved {
                    new_byte_lo,
                    new_byte_hi,
                } => (new_byte_lo as usize, new_byte_hi as usize),
                _ => (pin.byte_lo as usize, pin.byte_hi as usize),
            };
            if pin_lo < line_hi && line_lo < pin_hi {
                out.push(WhyMatch {
                    record_id: ev.record.id.clone(),
                    kind: ev.record.kind,
                    standing: ev.standing,
                    pin_status: *status,
                });
                break;
            }
        }
    }
    out.sort_by(|a, b| a.record_id.cmp(&b.record_id));
    out
}

/// Real serialized `tally.impact.v1` JSONL line (`#63` item 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImpactLineV1 {
    pub schema: String,
    pub boundary: String,
    pub record_id: String,
    pub standing: String,
    pub direct: bool,
    pub loosened_gates: Vec<LoosenedGate>,
}

/// Real serialized `tally.admission.v1` JSONL line (`#63` item 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AdmissionLineV1 {
    pub schema: String,
    pub boundary: String,
    pub allowed: bool,
    pub reasons: Vec<String>,
    pub loosened_gates: Vec<LoosenedGate>,
}

/// Real serialized 7-field `collet.loc.v1` JSONL line (`#63` item 6).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ColletLocV1 {
    pub schema: String,
    pub path: String,
    pub line: usize,
    pub col: usize,
    pub severity: String,
    pub code: String,
    pub text: String,
}

const fn boundary_str(b: Boundary) -> &'static str {
    match b {
        Boundary::Mutate => "mutate",
        Boundary::Commit => "commit",
        Boundary::Merge => "merge",
    }
}

/// Render `tally.impact.v1` JSONL lines (`#63`).
pub fn render_impact_jsonl(
    boundary: Boundary,
    changed_paths: &BTreeSet<String>,
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    report: &ImpactReport,
) -> String {
    let mut out = String::new();
    for id in &report.affected_records {
        if let Some(ev) = evaluated.get(id) {
            let direct = ev
                .pin_statuses
                .iter()
                .any(|(p, _)| changed_paths.contains(&p.path));
            let line = ImpactLineV1 {
                schema: String::from("tally.impact.v1"),
                boundary: String::from(boundary_str(boundary)),
                record_id: id.clone(),
                standing: String::from(ev.standing.as_str()),
                direct,
                loosened_gates: report.loosened_gates.clone(),
            };
            if let Ok(j) = serde_json::to_string(&line) {
                out.push_str(&j);
                out.push('\n');
            }
        }
    }
    out
}

/// Render `tally.admission.v1` JSONL line (`#63`).
pub fn render_admission_jsonl(boundary: Boundary, admission: &GateAdmission) -> String {
    let line = match admission {
        GateAdmission::Allow { .. } => AdmissionLineV1 {
            schema: String::from("tally.admission.v1"),
            boundary: String::from(boundary_str(boundary)),
            allowed: true,
            reasons: Vec::new(),
            loosened_gates: Vec::new(),
        },
        GateAdmission::Refuse {
            reasons,
            loosened_gates,
        } => AdmissionLineV1 {
            schema: String::from("tally.admission.v1"),
            boundary: String::from(boundary_str(boundary)),
            allowed: false,
            reasons: reasons.clone(),
            loosened_gates: loosened_gates.clone(),
        },
    };
    let mut out = serde_json::to_string(&line).unwrap_or_default();
    out.push('\n');
    out
}

/// Render `collet.loc.v1` JSONL lines for stale/gone/moved pins (`#63`).
pub fn render_stale_locs_jsonl(
    evaluated: &BTreeMap<String, EvaluatedRecord>,
    tree_files: &BTreeMap<String, Vec<u8>>,
) -> String {
    let mut out = String::new();
    for ev in evaluated.values() {
        for (pin, st) in &ev.pin_statuses {
            let (sev, code, offset) = match *st {
                PinStatus::Ok => continue,
                PinStatus::Moved { new_byte_lo, .. } => ("info", "PIN_MOVED", new_byte_lo as usize),
                PinStatus::Stale => ("warning", "PIN_STALE", pin.byte_lo as usize),
                PinStatus::Gone => ("error", "PIN_GONE", 0usize),
            };
            let (line, col) = tree_files
                .get(&pin.path)
                .map_or((1, 1), |b| byte_offset_to_line_col(b, offset));
            let loc = ColletLocV1 {
                schema: String::from("collet.loc.v1"),
                path: pin.path.clone(),
                line,
                col,
                severity: String::from(sev),
                code: String::from(code),
                text: format!("{}: {}", ev.record.id, ev.record.summary),
            };
            if let Ok(j) = serde_json::to_string(&loc) {
                out.push_str(&j);
                out.push('\n');
            }
        }
    }
    out
}

fn byte_offset_to_line_col(bytes: &[u8], offset: usize) -> (usize, usize) {
    let clamped = offset.min(bytes.len());
    let mut line = 1usize;
    let mut col = 1usize;
    for &b in &bytes[..clamped] {
        if b == b'\n' {
            line += 1;
            col = 1;
        } else {
            col += 1;
        }
    }
    (line, col)
}
