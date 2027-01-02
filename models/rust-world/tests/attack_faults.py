#!/usr/bin/env python3
"""Plant one fault at a time in a copy of the world sketch, and run its own suite on it.

usage: attack_faults.py WORK-DIR [NAME-PART ...]        (a folder on disk that Git ignores)
Each fault is an exact text replacement in the tool-side logic; no statement of the world and no test
of the suite is touched. A text that does not occur exactly once is an error.
The 29 faults are those of 54756567 and the next 10 those of 20268429, both carried over to the texts
of c347493. AREAS are faults in what c347493 changed, and SHARED are faults in helpers that the tool side
and src/oracle.rs both call. FROE_BIN must name a froe program. The seed of proptest is fixed.
Up to 20268429 the fault "an ambiguous shift is called Moved" was planted in a way that changed nothing.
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
 ("pin: an ambiguous shift is called Moved", M, "                    return PinStatus::Stale;\n", "                    matches = 1;\n"),
 ("id does not cover the parents", M, "    for p in &rec.parents {\n        push_lp(&mut buf, p.as_bytes());\n    }\n", ""),
 ("id does not cover the kind", M, "    buf.push(rec.kind.tag());\n", ""),
 ("gate: a receipt with no standing counts", M, " || ev.standing != Standing::Yes {\n", " {\n"),
 ("gate: a receipt of a failed run counts", M, "            gr.exit_zero && digest_ok", "            digest_ok"),
 ("gate: a receipt of another gate counts", M, "            if gr.gate_id != ob.id {\n", "            if false {\n"),
 ("impact: dependents are left out", M, "            if !affected.contains(id) && ev.record", "            if false && ev.record"),
 ("packet: what is left out is not counted", M, "            omitted += 1;\n        }\n    }\n", "            let _ = &mut omitted;\n        }\n    }\n"),
 ("packet: refuted claims are left out silently", M, "    items.sort_by(|a, b| {\n", "    items.retain(|i| i.1 != 0);\n    items.sort_by(|a, b| {\n"),
 ("record: a kill leaves half a record under its final name", W,
  "                st.records.insert(tmp_name, String::from(&json[..cut]));\n",
  "                st.records.insert(tmp_name, String::from(&json[..cut]));\n                st.records.insert(final_name, String::from(&json[..cut]));\n"),
 ("read: unfinished .tmp- files are not skipped (double)", W,
  "            if fault != FaultMode::SkipTmpFilterInReader && fname.starts_with(\".tmp-\") {\n", "            if false {\n"),
 ("read: unfinished .tmp- files are not skipped (real reader)", F, "if name.starts_with(\".tmp-\") || name == \".gitignore\"", "if name == \".gitignore\""),
 ("record: a refutation is never stored", W,
  "            } => self.apply_append_refutation(machine, target_idx, summary, crash, fault, &mut ev),\n", "            } => {\n                let _ = (machine, target_idx, summary, crash);\n            }\n"),
 ("handover: a fresh clone has no records", W, "            records: h.records.clone(),\n", "            records: BTreeMap::new(),\n"),
 ("handover: a pull brings no records", W, "        st.records = merged_recs;\n", "        let _ = merged_recs;\n"),
 ("handover: a push leaves refutations behind and says nothing", W,
    ".map(|(k, v)| (k.clone(), v.clone()))\n            .collect();\n        let local_tree", ".filter(|(_, v)| !v.contains(\"\\\"refutation\\\"\"))\n            .map(|(k, v)| (k.clone(), v.clone()))\n            .collect();\n        let local_tree"),
 ("gates: a narrowed mount is not reported", M,
  "                } else if !base_files.is_subset(&head_files)\n                    || exact_dropped\n                    || !base_globs.is_subset(&head_globs)\n                {\n",
  "                } else if false && (exact_dropped || base_globs == head_globs || base_files == head_files) {\n"),
 ("gates: a dropped negative control is not reported", M, "} else if b.requires_negative_control && !h.requires_negative_control {\n", "} else if false {\n"),
 ("run: a checkpoint beside a close counts as closed", M, "        if all_run_ids.is_subset(&dom_set) {\n",
  "        if all_run_ids.iter().all(|i| ckpts.contains(i) || dom_set.contains(i)) {\n"),
 ("packet: a run to reconcile is not put first", M, "let tier = if is_reconcile_run {\n                0\n            } else if ev.record", "let _ = is_reconcile_run;\n            let tier = if ev.record"),
 ("real write: no sync before the rename", F, "            f.sync_all().map_err(|e| e.to_string())?;\n", ""),
 ("real write: straight to the final name", F, "            let mut f = File::create(&tmp_path).map_err(|e| e.to_string())?;\n            f.write_all(bytes).map_err(|e| e.to_string())?;\n            f.sync_all().map_err(|e| e.to_string())?;\n        }\n        fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;\n",
  "            let mut f = File::create(&final_path).map_err(|e| e.to_string())?;\n            f.write_all(bytes).map_err(|e| e.to_string())?;\n            f.sync_all().map_err(|e| e.to_string())?;\n        }\n"),
 ("real write: a second store that no fact mentions", F, "        let res = self.write_atomic_with_dir_fsync(&dir, &tmp_name",
  "        fs::write(repo.join(\".git/tally-side-store\"), &json).map_err(|e| e.to_string())?;\n        let res = self.write_atomic_with_dir_fsync(&dir, &tmp_name"),
]

DAG = "            for (snap, next) in commits.iter().zip(validated_commits.iter()) {\n"

# Faults in what 20268429 added. They are counted apart.
NEW = [
 ("supersedes: a record with a stale pin retires too", M, "        if rec.kind != RecordKind::Refutation && curr[id] == Standing::Yes {\n", "        if rec.kind != RecordKind::Refutation {\n"),
 ("refute: a refuted refutation retires too", M, "        if rec.kind == RecordKind::Refutation && curr[id] == Standing::Yes {\n", "        if rec.kind == RecordKind::Refutation {\n"),
 ("repair: the good bytes in Git are not used", F, "                if !is_dir\n                    && let Some(clean_bytes)", "                if false\n                    && let Some(clean_bytes)"),
 ("repair: a damaged file is left as it is (double)", W, "            if !valid {\n                if let Some(clean_json)", "            if false && !valid {\n                if let Some(clean_json)"),
 ("gates: another command is not reported", M, "                if b.command != h.command {\n", "                if false {\n"),
 ("gates: an acknowledgement fits every new definition", M,
  "                && a.base_digest == lg.base_digest\n                && a.head_digest == lg.head_digest\n        });\n        if !is_acked", "                && a.base_digest == lg.base_digest\n        });\n        if !is_acked"),
 ("verify: only the two ends of the range are compared", M, DAG,
  "            let n_all = commits.len();\n            let ends = [(CommitSnapshot::node(\"\", vec![commits[0].id.clone()], vec![]), &validated_commits[n_all - 1])];\n            for (snap, next) in ends.iter().map(|(a, b)| (a, *b)) {\n"),
 ("gate: a record that fails its hash is accepted", M, "        if !is_record_authentic(sr) {\n            reasons", "        if false {\n            reasons"),
 ("run: a damaged run record is left out in silence", M, "compute_record_id(rec).to_hex() != rec.id {\n            return RunStatus::Corrupt;", "compute_record_id(rec).to_hex() != rec.id {\n            continue;"),
 ("real write: the folder is not synced", F, "holds across power loss (`#49`)!\n        let dir_fd = File::open(dir).map_err(|e| e.to_string())?;\n        dir_fd.sync_all().map_err(|e| e.to_string())?;\n", "holds\n"),
]

# Faults in what c347493 changed, by area. They are counted apart.
AREAS = [
 ("merge DAG: only the first parent of a merge is compared", M, "                for parent_cid in &snap.parents {\n", "                for parent_cid in snap.parents.iter().take(1) {\n"),
 ("merge DAG: merge commits are passed over", M, "                for parent_cid in &snap.parents {\n", "                for parent_cid in snap.parents.iter().filter(|_| snap.parents.len() < 2) {\n"),
 ("merge DAG: a damaged record in an earlier commit is not reported", M, "validate_commit_chain(commits, fault, &mut failures);\n",
  "{\n        let mut all = Vec::new();\n        let v = validate_commit_chain(commits, fault, &mut all);\n        all.retain(|f| matches!(f, VerifyFailure::BaseRecordRemoved { .. }));\n        failures.extend(all);\n        let _ = validate_commit_chain(&commits[commits.len() - 1..], fault, &mut failures);\n        v\n    };\n"),
 ("merge DAG: every commit is compared with the head, not with its child", M, DAG, "            for (snap, _) in commits.iter().zip(validated_commits.iter()) {\n                let next = &validated_commits[commits.len() - 1];\n"),
 ("merge DAG: nothing is compared when commits name parents", M, "        if has_dag_parents {\n", "        if has_dag_parents && commits.is_empty() {\n            let _ = 0;\n        } else if has_dag_parents {\n            return validated_commits;\n        } else if false {\n"),
 ("repair: a quarantined loss is not reported (double)", W, "            if fname.starts_with(\".quarantine-\") {\n                corrupt.push(fname.clone());\n", "            if fname.starts_with(\".quarantine-\") {\n"),
 ("repair: a quarantined loss is not reported (real reader)", F, "            if name.starts_with(\".quarantine-\") {\n                corrupt.push(String::from(name));\n", "            if name.starts_with(\".quarantine-\") {\n"),
 ("repair: only HEAD is asked for good bytes (double)", W, "        for cid in (0..=cap).rev() {\n", "        for cid in cap..=cap {\n"),
 ("repair: only HEAD is asked for good bytes (real)", F, ".args([\"rev-list\", \"HEAD\"])", ".args([\"rev-list\", \"-1\", \"HEAD\"])"),
 ("repair: commits that were not fetched are used (double)", W, "        let cap = synced.min(self.origin.commits.len().saturating_sub(1));\n", "        let _ = synced;\n        let cap = self.origin.commits.len() - 1;\n"),
 ("repair: a deleted committed record is not restored (real)", F, "                    && !dir.join(name).exists()\n", "                    && false\n"),
 ("repair: a deleted committed record is not restored (double)", W, "            if !self.clone_ref(machine).records.contains_key(&hkey)\n", "            if false\n"),
 ("supersedes: a target that is missing is not reported", M, "            if !valid_head.contains_key(s) {\n", "            if false {\n"),
 ("supersedes: neither a pin nor a reason is needed", M, "                if covers_paths || has_reason {\n", "                if covers_paths || has_reason || true {\n"),
 ("supersedes: a blank reason is enough", M, "                .is_some_and(|s| !s.trim().is_empty());\n            for target_id", "                .is_some();\n            for target_id"),
 ("supersedes: one path of several is enough", M, "                        .all(|tp| rec.pins", "                        .any(|tp| rec.pins"),
 ("supersedes: the id does not cover the reason", M, "            push_lp(&mut buf, reason.as_bytes());\n", "            let _ = reason;\n"),
 ("supersedes: the packet does not show the reason", M, "                Some(reason) if !reason.trim().is_empty() => {\n", "                Some(reason) if reason.len() == usize::MAX => {\n"),
 ("packet: no last line about what was left out", M, "                meta_line = Some(mj);\n", "                let _ = mj;\n"),
 ("packet: lines taken out again are not counted", M, "                selected.pop();\n                omitted += 1;\n", "                selected.pop();\n"),
 ("packet: the last line is not counted into the budget", M, "            if used + mlen <= budget_bytes {\n", "            if used + mlen * 0 <= budget_bytes {\n"),
 ("packet: a line gives the wrong tier", M, "            fit_packet_line_in_budget(*tier, id,", "            fit_packet_line_in_budget(5 - *tier, id,"),
 ("packet: a line says yes for every standing", M, "            fit_packet_line_in_budget(*tier, id, *kind, *standing, summary, remaining)\n", "            fit_packet_line_in_budget(*tier, id, *kind, if *standing == Standing::No { Standing::Yes } else { *standing }, summary, remaining)\n"),
 ("packet: a shortened summary does not show it", M, "        candidate.push_str(\"...\");\n", ""),
 ("crash: a record lost before the folder sync is called written", W, "                ev.unsynced_power_loss = 1;\n            }\n            None => {\n", "                ev.unsynced_power_loss = 1;\n                st.acknowledged_writes.insert(rec.id.clone());\n            }\n            None => {\n"),
 ("crash: an unsynced file has its final name and half its bytes", W, "                st.records.insert(tmp_name, json);\n", "                let _ = tmp_name;\n                st.records.insert(final_name, String::from(&json[..json.len() / 3]));\n"),
 ("crash: a repair that is cut has already deleted the damaged files", W, "                self.clone_mut(machine)\n                    .records\n                    .insert(format!(\".tmp-repair-{seq}.json\"), String::from(\"{\"));\n",
  "                self.clone_mut(machine)\n                    .records\n                    .insert(format!(\".tmp-repair-{seq}.json\"), String::from(\"{\"));\n                let bad = self.load_stored_and_corrupt(machine, FaultMode::None).1;\n                for b in bad {\n                    self.clone_mut(machine).records.remove(&b);\n                }\n"),
 ("crash: a quarantine is not synced (real)", F, "                    let dir_fd = File::open(&dir).map_err(|e| e.to_string())?;\n                    dir_fd.sync_all().map_err(|e| e.to_string())?;\n                    self.record_path_write(&qpath);\n", "                    self.record_path_write(&qpath);\n"),
 ("crash: init does not sync the folders above (real)", F, "            fd.sync_all().map_err(|e| e.to_string())?;\n        }\n        self.record_disk_diff(repo, &before);\n", "            let _ = fd;\n        }\n        self.record_disk_diff(repo, &before);\n"),
 ("crash: the real writer renames first and syncs the file after", F, "            f.sync_all().map_err(|e| e.to_string())?;\n        }\n        fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;\n",
  "            fs::rename(&tmp_path, &final_path).map_err(|e| e.to_string())?;\n            f.sync_all().map_err(|e| e.to_string())?;\n        }\n"),
 ("facts: a reading verb writes a file that no fact names", F, "        self.begin_verb(verb);\n        let dir = repo.join(\".tally\").join(\"records\");\n        if !dir.exists() {\n            return Ok((Vec::new(), Vec::new()));\n", "        self.begin_verb(verb);\n        let _ = fs::write(repo.join(\".git/tally-cache\"), b\"x\");\n        let dir = repo.join(\".tally\").join(\"records\");\n        if !dir.exists() {\n            return Ok((Vec::new(), Vec::new()));\n"),
]
SHARED = [
 ("shared: the digest of a gate does not cover its command", M, "    for arg in &ob.command {\n        push_lp(&mut buf, arg.as_bytes());\n    }\n", ""),
 ("shared: the digest of a gate does not cover its files", M, "    for g in &globs {\n        push_lp(&mut buf, g.as_bytes());\n    }\n", ""),
 ("shared: `**` in a glob matches no folder at all", M, "                if prev[j] {\n                    seen = true;\n                }\n                curr[j] = seen;\n            }\n        } else {\n            for j in 0..n {\n                if prev[j] && seg_matches", "                let _ = &mut seen;\n                curr[j] = prev[j];\n            }\n        } else {\n            for j in 0..n {\n                if prev[j] && seg_matches"),
 ("shared: the id does not cover the bytes range of a pin", M, "        buf.extend_from_slice(&pin.byte_lo.to_be_bytes());\n        buf.extend_from_slice(&pin.byte_hi.to_be_bytes());\n", ""),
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
               FROE_BIN=os.environ["FROE_BIN"])
    def part(*args):
        p = subprocess.run(["nice", "-n", "10", "cargo", "test", "-j2", "--offline", "--release", "--no-fail-fast",
                            "--test", "world_suite", "--", *args], cwd=crate, env=env, capture_output=True, text=True, timeout=600)
        out = p.stdout + p.stderr
        if "test result:" not in out:
            print("NOT A RESULT", out[-1500:], flush=True)
            return ["no result"]
        return sorted(re.findall(r"^test (\S+) \.\.\. FAILED", out, re.M))
    def suite():  # the slow test against Git runs only where the others are green
        return part("--skip", "real_git_differential") or part("real_git_differential")
    groups = (("carried over", FAULTS), ("new at 20268429", NEW), ("new at c347493", AREAS), ("shared", SHARED))
    for _, faults in groups:
        for name, file, old, _ in faults:
            n = (crate / file).read_text().count(old)
            if n != 1:
                sys.exit(f"{name}: {n} places")
    only = sys.argv[2:]
    assert suite() == [], "the unchanged suite is not green"
    for title, faults in groups:
        alive = 0
        for name, file, old, new in faults:
            if only and not any(o in name for o in only):
                continue
            path = crate / file
            text = path.read_text()
            path.write_text(text.replace(old, new))
            red = suite()
            path.write_text(text)
            alive += not red
            print(f"{'SURVIVED' if not red else 'caught  '} {name}{'' if not red else '  <- ' + ', '.join(r[:28] for r in red)}", flush=True)
        print(f"{title}: {alive} of {len(faults)} survived", flush=True)

main()
