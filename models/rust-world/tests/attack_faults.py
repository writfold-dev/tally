#!/usr/bin/env python3
"""Plant one fault at a time in a copy of the world sketch, and run its own suite on it.

usage: attack_faults.py WORK-DIR        (a folder on disk that Git ignores)
Each fault is an exact text replacement in the tool-side logic; no statement of the world and no test
of the suite is touched. A text that does not occur exactly once is an error.
"""
import os, pathlib, re, shutil, subprocess, sys

CRATE = pathlib.Path(__file__).resolve().parent.parent
ROOT = CRATE.parent.parent
M, W, F = "src/model.rs", "src/mem_world.rs", "src/fs_replay.rs"

FAULTS = [
 ("verify: missing parents are not reported", M,
  "            if !valid_head.contains_key(p) {\n", "            if false && !valid_head.contains_key(p) {\n"),
 ("verify: cycles are not reported", M, "        if !resolved.contains(id) {\n", "        if false && !resolved.contains(id) {\n"),
 ("verify: stale pins are not reported", M,
  "                PinStatus::Stale => failures.push(VerifyFailure::PinStale {\n                    record_id: id.clone(),\n                    path: pin.path.clone(),\n                }),\n",
  "                PinStatus::Stale => {}\n"),
 ("verify: always refuses", M, "        ok: failures.is_empty(),\n", "        ok: false,\n"),
 ("standing: staleness does not reach dependents", M, "                    val = val.and_k(ps);\n", "                    let _ = ps;\n"),
 ("standing: refutations are ignored", M, "                    val = val.and_k(rs.neg_k());\n", "                    let _ = rs;\n"),
 ("pin: an ambiguous shift is called Moved", M, "                    return PinStatus::Stale;\n", "                    continue;\n"),
 ("id does not cover the parents", M, "    for p in &rec.parents {\n        push_lp(&mut buf, p.as_bytes());\n    }\n", ""),
 ("id does not cover the kind", M, "    buf.push(rec.kind.tag());\n", ""),
 ("gate: a receipt with no standing counts", M, " || ev.standing != Standing::Yes {\n", " {\n"),
 ("gate: a receipt of a failed run counts", M, "            gr.exit_zero && digest_ok", "            digest_ok"),
 ("gate: a receipt of another gate counts", M, "            if gr.gate_id != ob.id {\n", "            if false {\n"),
 ("impact: dependents are left out", M, "            if !affected.contains(id) && ev.record", "            if false && ev.record"),
 ("packet: what is left out is not counted", M, "            omitted = items.len().saturating_sub(idx);\n", "            let _ = idx;\n"),
 ("packet: refuted claims are left out silently", M, "    items.sort_by(|a, b| {\n", "    items.retain(|i| i.1 != 0);\n    items.sort_by(|a, b| {\n"),
 ("record: a kill leaves half a record under its final name", W,
  '            st.tmp_debris.insert(format!(".tmp-crash-{seq}"));\n',
  '            st.tmp_debris.insert(format!(".tmp-crash-{seq}"));\n            st.records.insert(format!("{seq:064}.json"), String::from("{\\"schema\\":\\"tal"));\n'),
 ("read: unfinished .tmp- files are not skipped (double)", W, "            if fname.starts_with(\".tmp-\") {\n", "            if false {\n"),
 ("read: unfinished .tmp- files are not skipped (real reader)", F, "            if name.starts_with(\".tmp-\") || !is_json {\n", "            if !is_json {\n"),
 ("record: a refutation is never stored", W,
  "            } => self.apply_append_refutation(machine, target_idx, summary, fault),\n", "            } => {\n                let _ = (machine, target_idx, summary);\n            }\n"),
 ("handover: a fresh clone has no records", W, "            records: origin.records.clone(),\n", "            records: BTreeMap::new(),\n"),
 ("handover: a pull brings no records", W, "        for (k, v) in origin_recs {\n            st.records", "        for (k, v) in origin_recs.into_iter().take(0) {\n            st.records"),
 ("handover: a push leaves refutations behind and says nothing", W,
  "        for (k, v) in local_recs {\n", "        for (k, v) in local_recs {\n            if v.contains(\"\\\"refutation\\\"\") {\n                continue;\n            }\n"),
 ("gates: a narrowed mount is not reported", M, "                if !b.mount_paths.is_subset(&h.mount_paths) {\n", "                if false {\n"),
 ("gates: a dropped negative control is not reported", M, "} else if b.requires_negative_control && !h.requires_negative_control {\n", "} else if false {\n"),
 ("run: a checkpoint beside a close counts as closed", M, "    if concurrent_checkpoints.is_empty() {\n", "    if true {\n"),
 ("packet: a run to reconcile is not put first", M, "let tier = if is_reconcile_run || ev.record", "let tier = if ev.record"),
 ("real write: no sync before the rename", F, "            f.sync_all().map_err(|e| e.to_string())?;\n", ""),
 ("real write: straight to the final name", F, "File::create(&tmp_path).map_err(|e| e.to_string())?;\n            f.write_all(json.as_bytes()).map_err(|e| e.to_string())?;\n            f.sync_all().map_err(|e| e.to_string())?;\n        }\n        fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;\n",
  "File::create(&final_path).map_err(|e| e.to_string())?;\n            f.write_all(json.as_bytes()).map_err(|e| e.to_string())?;\n            f.sync_all().map_err(|e| e.to_string())?;\n        }\n        let _ = tmp_path;\n"),
 ("real write: a second store that no fact mentions", F, "        self.record_store_write(verb, \"plane_a_records\");\n        Ok(final_path)\n",
  "        fs::write(repo.join(\".git/tally-side-store\"), &json).map_err(|e| e.to_string())?;\n        self.record_store_write(verb, \"plane_a_records\");\n        Ok(final_path)\n"),
]

def main():
    work = pathlib.Path(sys.argv[1]).resolve()
    shutil.rmtree(work / "copy", ignore_errors=True)
    (work / "copy/models").mkdir(parents=True)
    (work / "tmp").mkdir(exist_ok=True)
    for f in ("Cargo.toml", "Cargo.lock", "froe.toml"):
        shutil.copy(ROOT / f, work / "copy" / f)
    crate = work / "copy/models/rust-world"
    shutil.copytree(CRATE, crate, ignore=shutil.ignore_patterns("attack_*", "target"))
    env = dict(os.environ, TMPDIR=str(work / "tmp"), CARGO_TARGET_DIR=str(work / "target"),
               RUSTFLAGS="-Awarnings")
    def suite():
        p = subprocess.run(["nice", "-n", "10", "cargo", "test", "-j4", "--offline", "--release", "--no-fail-fast",
                            "--test", "world_suite"], cwd=crate, env=env, capture_output=True, text=True, timeout=600)
        out = p.stdout + p.stderr
        assert "test result:" in out, out[-3000:]
        return sorted(re.findall(r"^test (\S+) \.\.\. FAILED", out, re.M))
    assert suite() == [], "the unchanged suite is not green"
    alive = 0
    for name, file, old, new in FAULTS:
        path = crate / file
        text = path.read_text()
        assert text.count(old) == 1, (name, text.count(old))
        path.write_text(text.replace(old, new))
        red = suite()
        path.write_text(text)
        alive += not red
        print(f"{'SURVIVED' if not red else 'caught  '} {name}{'' if not red else '  <- ' + ', '.join(r[:28] for r in red)}", flush=True)
    print(f"{alive} of {len(FAULTS)} survived")

main()
