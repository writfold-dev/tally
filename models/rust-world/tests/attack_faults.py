#!/usr/bin/env python3
"""Plant one fault at a time in a copy of the world sketch, and run its own suite on it.

usage: attack_faults.py WORK-DIR        (a folder on disk that Git ignores)
Each fault is an exact text replacement in the tool-side logic; no statement of the world and no test
of the suite is touched. A text that does not occur exactly once is an error.
The 29 faults are those of 54756567, carried over to the texts of 20268429. The suite is red by itself
for about half of all random seeds, so the seed is fixed to one that is green without a fault. The
program of froe is replaced by attack_froe_standin.py.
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
 ("verify: always refuses", M, "    let _ = head_snap;\n    VerifyVerdict {\n        ok: failures.is_empty(),\n",
  "    let _ = head_snap;\n    VerifyVerdict {\n        ok: false,\n"),
 ("standing: staleness does not reach dependents", M, "                    val = val.and_k(ps);\n", "                    let _ = ps;\n"),
 ("standing: refutations are ignored", M, "                    val = val.and_k(rs.neg_k());\n", "                    let _ = rs;\n"),
 ("pin: an ambiguous shift is called Moved", M, "                    return PinStatus::Stale;\n", "                    continue;\n"),
 ("id does not cover the parents", M, "    for p in &rec.parents {\n        push_lp(&mut buf, p.as_bytes());\n    }\n", ""),
 ("id does not cover the kind", M, "    buf.push(rec.kind.tag());\n", ""),
 ("gate: a receipt with no standing counts", M, " || ev.standing != Standing::Yes {\n", " {\n"),
 ("gate: a receipt of a failed run counts", M, "            gr.exit_zero && digest_ok", "            digest_ok"),
 ("gate: a receipt of another gate counts", M, "            if gr.gate_id != ob.id {\n", "            if false {\n"),
 ("impact: dependents are left out", M, "            if !affected.contains(id) && ev.record", "            if false && ev.record"),
 ("packet: what is left out is not counted", M, "            omitted += 1;\n", "            let _ = &mut omitted;\n"),
 ("packet: refuted claims are left out silently", M, "    items.sort_by(|a, b| {\n", "    items.retain(|i| i.1 != 0);\n    items.sort_by(|a, b| {\n"),
 ("record: a kill leaves half a record under its final name", W,
  "                st.records.insert(tmp_name, String::from(&json[..cut]));\n",
  "                st.records.insert(tmp_name, String::from(&json[..cut]));\n                st.records.insert(final_name, String::from(&json[..cut]));\n"),
 ("read: unfinished .tmp- files are not skipped (double)", W,
  "            if fault != FaultMode::SkipTmpFilterInReader && fname.starts_with(\".tmp-\") {\n", "            if false {\n"),
 ("read: unfinished .tmp- files are not skipped (real reader)", F, "            if name.starts_with(\".tmp-\") || !is_json {\n", "            if !is_json {\n"),
 ("record: a refutation is never stored", W,
  "            } => self.apply_append_refutation(machine, target_idx, summary, crash, fault, &mut ev),\n", "            } => {\n                let _ = (machine, target_idx, summary, crash);\n            }\n"),
 ("handover: a fresh clone has no records", W, "            records: h.records.clone(),\n", "            records: BTreeMap::new(),\n"),
 ("handover: a pull brings no records", W, "        st.records = merged_recs;\n", "        let _ = merged_recs;\n"),
 ("handover: a push leaves refutations behind and says nothing", W,
  ".map(|(k, v)| (k.clone(), v.clone()))\n            .collect();\n        let local_only_mutant", ".filter(|(_, v)| !v.contains(\"\\\"refutation\\\"\"))\n            .map(|(k, v)| (k.clone(), v.clone()))\n            .collect();\n        let local_only_mutant"),
 ("gates: a narrowed mount is not reported", M,
  "                } else if !base_files.is_subset(&head_files)\n                    || exact_dropped\n                    || (!base_globs.is_subset(&head_globs)\n                        && head_files == base_files\n                        && base_files.is_empty())\n                {\n",
  "                } else if false && (exact_dropped || base_globs == head_globs || base_files == head_files) {\n"),
 ("gates: a dropped negative control is not reported", M, "} else if b.requires_negative_control && !h.requires_negative_control {\n", "} else if false {\n"),
 ("run: a checkpoint beside a close counts as closed", M, "        if all_run_ids.is_subset(&dom_set) {\n",
  "        if all_run_ids.iter().all(|i| ckpts.contains(i) || dom_set.contains(i)) {\n"),
 ("packet: a run to reconcile is not put first", M, "let tier = if is_reconcile_run || ev.record", "let tier = if ev.record"),
 ("real write: no sync before the rename", F, "            f.sync_all().map_err(|e| e.to_string())?;\n", ""),
 ("real write: straight to the final name", F, "            let mut f = File::create(&tmp_path).map_err(|e| e.to_string())?;\n            f.write_all(bytes).map_err(|e| e.to_string())?;\n            f.sync_all().map_err(|e| e.to_string())?;\n        }\n        fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;\n",
  "            let mut f = File::create(&final_path).map_err(|e| e.to_string())?;\n            f.write_all(bytes).map_err(|e| e.to_string())?;\n            f.sync_all().map_err(|e| e.to_string())?;\n        }\n"),
 ("real write: a second store that no fact mentions", F, "        self.write_atomic_with_dir_fsync(&dir, &tmp_name, &final_name, json.as_bytes())\n",
  "        fs::write(repo.join(\".git/tally-side-store\"), &json).map_err(|e| e.to_string())?;\n        self.write_atomic_with_dir_fsync(&dir, &tmp_name, &final_name, json.as_bytes())\n"),
]

# Faults in what 20268429 added. They are counted apart.
NEW = [
 ("supersedes: a record with a stale pin retires too", M, "        if rec.kind != RecordKind::Refutation && local_standing[id] == Standing::Yes {\n", "        if rec.kind != RecordKind::Refutation {\n"),
 ("refute: a refuted refutation retires too", M, "        if rec.kind == RecordKind::Refutation && curr[id] == Standing::Yes {\n", "        if rec.kind == RecordKind::Refutation {\n"),
 ("repair: the good bytes in Git are not used, the file is deleted", F, "                if out.status.success() {\n", "                if false && out.status.success() {\n"),
 ("repair: a damaged file is left as it is (double)", W, "            if !valid {\n                to_remove", "            if false && !valid {\n                to_remove"),
 ("gates: another command is not reported", M, "                if b.command != h.command {\n", "                if false {\n"),
 ("gates: an acknowledgement fits every new definition", M,
  "            a.gate_id == lg.gate_id\n                && a.base_digest == lg.base_digest\n                && a.head_digest == lg.head_digest\n        });\n        if !is_acked", "            a.gate_id == lg.gate_id && a.base_digest == lg.base_digest\n        });\n        if !is_acked"),
 ("verify: only the two ends of the range are compared", M, "        for pair in validated_commits.windows(2) {\n",
  "        let ends = [[validated_commits[0].clone(), validated_commits[validated_commits.len() - 1].clone()]];\n        for pair in &ends {\n"),
 ("gate: a record that fails its hash is accepted", M, "        if !is_record_authentic(sr) {\n            reasons", "        if false {\n            reasons"),
 ("run: a damaged run record is left out in silence", M, "            if rec.run_event.as_ref().is_some_and(|re| re.run_id == run_id) {\n                return RunStatus::Corrupt;\n            }\n", ""),
 ("real write: the folder is not synced", F, "        dir_fd.sync_all().map_err(|e| e.to_string())?;\n", "        let _ = dir_fd;\n"),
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
               RUSTFLAGS="-Awarnings", PROPTEST_RNG_SEED="1",
               FROE_BIN=str(CRATE / "tests/attack_froe_standin.py"))
    def part(*args):
        p = subprocess.run(["nice", "-n", "10", "cargo", "test", "-j2", "--offline", "--release", "--no-fail-fast",
                            "--test", "world_suite", "--", *args], cwd=crate, env=env, capture_output=True, text=True, timeout=600)
        out = p.stdout + p.stderr
        assert "test result:" in out, out[-3000:]
        return sorted(re.findall(r"^test (\S+) \.\.\. FAILED", out, re.M))
    def suite():  # the slow test against Git runs only where the others are green
        return part("--skip", "real_git_differential") or part("real_git_differential")
    for faults in (FAULTS, NEW):
        for name, file, old, _ in faults:
            n = (crate / file).read_text().count(old)
            assert n == 1, (name, n)
    assert suite() == [], "the unchanged suite is not green"
    for title, faults in (("carried over", FAULTS), ("new", NEW)):
        alive = 0
        for name, file, old, new in faults:
            path = crate / file
            text = path.read_text()
            path.write_text(text.replace(old, new))
            red = suite()
            path.write_text(text)
            alive += not red
            print(f"{'SURVIVED' if not red else 'caught  '} {name}{'' if not red else '  <- ' + ', '.join(r[:28] for r in red)}", flush=True)
        print(f"{title}: {alive} of {len(faults)} survived", flush=True)

main()
