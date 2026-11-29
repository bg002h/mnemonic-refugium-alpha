#!/usr/bin/env python3
"""Section H scratch: one-line mutations of H's code, each run against the rows
it should kill, in the integration worktree (mr-j3-sec-H2). Each mutation is
an exact (file, find, replace); the file is restored after its run. Prints one
line per mutation: its id, and which named rows failed (KILLED) or passed."""
import os
import subprocess
import sys
from pathlib import Path

WT = Path(os.environ.get("WT", "/scratch/code/shibboleth/mr-j3-sec-H2"))
SW = "crates/mr-cli/src/lost_or_stolen/sweep.rs"
LT = "crates/mr-codec/src/lost_text.rs"
LO = "crates/mr-codec/src/lost.rs"

M = [
    ("M1", SW, "if opening.is_some_and(|o| o.form == Form::Now) {\n        return None;", "if opening.is_some_and(|o| o.form == Form::Now && false) {\n        return None;",
     ["fj3_held_hot_seat", "fj3_compute_renumbered_shape"]),
    ("M2", SW, "let first = matches!(opening.map(|o| o.form), Some(Form::Relative(_)));", "let first = false;",
     ["fj3_at48_text", "fj3_at48_member_no_plates", "fj3_at48_time_and_both_forms", "fj3_at48_chain_cards_order"]),
    ("M3", SW, "        .map(|ca| ca.runner.clone())", "        .map(|_ca| std::collections::BTreeSet::new())",
     ["fj3_held_hot_seat", "fj3_at48_shortfall", "fj3_at48_text"]),
    ("M4", LO, "            .filter(|j| !ca.runner.contains(j) && !ca.thief.contains(j) && !ca.gone.contains(j))", "            .filter(|j| !ca.runner.contains(j) && !ca.gone.contains(j))",
     ["fj3_at48_shortfall", "fj3_compute_renumbered_shape"]),
    ("M5", LO, "            .filter(|j| !ca.runner.contains(j) && !ca.thief.contains(j) && !ca.gone.contains(j))", "            .filter(|j| !ca.runner.contains(j) && !ca.thief.contains(j))",
     ["fj3_at48_not_gone"]),
    ("M7a", SW, "            .is_some_and(|ca| ca.compromised.contains(&shape));", "            .is_some_and(|_ca| true);",
     ["fj3_od_at43_reads_e_s", "fj3_om_at43_not_compromised_older_epoch"]),
    ("M7b", SW, "            .is_some_and(|ca| ca.compromised.contains(&shape));", "            .is_some_and(|_ca| false);",
     ["fj3_od_at48_reads_e_s", "fj3_od_at43_compromised_older_epoch", "fj3_at48_time_and_both_forms"]),
    ("M8", SW, "        if !out.older_epoch_printed && could_change(run, c, k, &base, &line.text) {", "        if !out.older_epoch_printed && false && could_change(run, c, k, &base, &line.text) {",
     ["fj3_od_at48_reads_e_s", "fj3_at48_time_and_both_forms", "fj3_at48_older_epoch_once"]),
    ("M9", SW, "        if !out.older_epoch_printed && could_change(run, c, k, &base, &line.text) {", "        if !out.older_epoch_printed && (true || could_change(run, c, k, &base, &line.text)) {",
     ["fj3_at48_text", "fj3_at48_time_and_both_forms"]),
    ("M10", SW, "    if !out.older_epoch_printed {\n        let compromised", "    if true {\n        let compromised",
     ["fj3_at48_older_epoch_once", "fj3_od_at43_compromised_older_epoch"]),
    ("M11", SW, "    if out.member_command_printed && !out.e_and_s_printed {", "    if out.member_command_printed {",
     ["fj3_at48_time_and_both_forms", "fj3_od_at43_compromised_older_epoch"]),
    ("M12", SW, "        if !out.older_epoch_printed && could_change(run, c, k, &base, &line.text) {\n            older_epoch(run, out, c, k);\n        }\n        e_and_s(out);", "        e_and_s(out);\n        if !out.older_epoch_printed && could_change(run, c, k, &base, &line.text) {\n            older_epoch(run, out, c, k);\n        }",
     ["fj3_od_at48_reads_e_s", "fj3_at48_older_epoch_once"]),
    ("M13", SW, "        .filter(|(j, _)| *j != c)", "        .filter(|(j, _)| *j != c && *j != 0)",
     ["fj3_at48_chain_cards_order"]),
    ("M14", SW, "        .filter(|(j, _)| *j != c)", "        .filter(|(_j, _)| true)",
     ["fj3_at48_text", "fj3_at48_chain_cards_order"]),
    ("M15", SW, "    let shape = (run.cards[c].shape_count() >= 2).then_some(k);", "    let shape = Some(k);",
     ["fj3_od_at48_reads_e_s", "fj3_od_at43_reads_e_s"]),
    ("M16", SW, "    let shape = (run.cards[c].shape_count() >= 2).then_some(k);", "    let shape: Option<usize> = None;",
     ["fj3_at48_text", "fj3_om_at43_not_compromised_older_epoch"]),
    ("M17", SW, "    let digest = (run.cards.len() > 1).then(|| card.digest().to_hex());", "    let digest: Option<String> = None;",
     ["fj3_at48_r_empty", "fj3_held_binds_by_seed", "fj3_at48_chain_cards_order"]),
    ("M18", LT, "            vec![format!(\"{k} of {{{}}}\", keys.join(\", \"))]", "            keys",
     ["fj3_compute_renumbered_shape", "fj3_at48_shortfall"]),
    ("M19", LT, "        .collect::<Vec<String>>()\n        .join(\" or \")", "        .collect::<Vec<String>>()\n        .join(\" and \")",
     ["fj3_at48_no_path"]),
    ("M20", LT, "    let what = if all { \"all of it\" } else { \"it\" };", "    let what = if all || true { \"all of it\" } else { \"it\" };",
     ["fj3_at48_shortfall"]),
    ("M21", SW, "        None if opening.is_none() => text.push_str(lost_text::AT48_NO_PATH),", "        None => text.push_str(lost_text::AT48_NO_PATH),",
     ["fj3_od_at48_reads_e_s"]),
    ("M22", LO, "        if form_of(&path.locks, tip).0 != Form::Now {\n            continue;\n        }\n        let Some(alternatives) = fewest_with(ev, &map, s, &path, &quorum, u, draw) else {\n            continue;\n        };\n        let d = alternatives.first().map_or(0, BTreeSet::len);\n        if best\n            .as_ref()\n            .is_none_or(|b| d < b.alternatives.first().map_or(0, BTreeSet::len))\n        {\n            best = Some(Shortfall {\n                alternatives,\n                epoch: e,", "        let Some(alternatives) = fewest_with(ev, &map, s, &path, &quorum, u, draw) else {\n            continue;\n        };\n        let d = alternatives.first().map_or(0, BTreeSet::len);\n        if best\n            .as_ref()\n            .is_none_or(|b| d < b.alternatives.first().map_or(0, BTreeSet::len))\n        {\n            best = Some(Shortfall {\n                alternatives,\n                epoch: e,",
     ["fj3_at48_text"]),
    ("M24", LT, "leave `--keys` out when THEIR_SEEDS fill every seat; KIT_SEAT_CHECKS", "KIT_SEAT_CHECKS",
     ["fj3_at48_time_and_both_forms"]),
    ("M25", SW, "    for &(c, k) in &run.analysis.sweep_order {", "    let mut so = run.analysis.sweep_order.clone();\n    so.sort();\n    for &(c, k) in &so {",
     ["fj3_at48_chain_cards_order"]),
    ("M26", SW, "            Form::Both(a, r) => lost_text::h_opening(a, Some(r)),", "            Form::Both(a, _r) => lost_text::h_opening(a, None),",
     ["fj3_at48_time_and_both_forms"]),
    ("M27", LT, "        crate::lost::Rel::Time { days, .. } => format!(\"{days} days\"),", "        crate::lost::Rel::Time { units, .. } => format!(\"{units} days\"),",
     ["fj3_at48_time_and_both_forms"]),
    ("M28", SW, "        for e in (0..p.epoch).rev().chain(p.epoch + 1..=se.last) {", "        for e in p.epoch + 1..=se.last {",
     ["fj3_od_at48_reads_e_s", "fj3_at48_older_epoch_once"]),
    ("M29", SW, "        for e in (0..p.epoch).rev().chain(p.epoch + 1..=se.last) {", "        for e in (0..p.epoch).rev() {",
     ["fj3_at48_time_and_both_forms"]),
    ("M1b", SW, "if opening.is_some_and(|o| o.form == Form::Now) {\n        return None;", "if opening.is_some_and(|o| o.wait_zero()) {\n        return None;",
     ["fj3_at48_text", "fj3_at48_member_no_plates", "fj3_at48_time_and_both_forms"]),
    ("M10c", SW, "    if !out.older_epoch_printed {\n        let compromised", "    if true {\n        let compromised",
     ["fj3_at48_older_epoch_once"]),
    ("M34", SW, "                &words(&o.path),\n                &command(run, c, k, true),\n", "                &words(&o.path),\n                &command(run, c, k, false),\n",
     ["fj3_at48_member_runs", "fj3_at48_text"]),
    ("M35", SW, "            &when,\n            &command(run, c, k, true),\n", "            &when,\n            &command(run, c, k, false),\n",
     ["fj3_od_at48_reads_e_s"]),
    ("M33", SW, "    if out.member_command_printed && !out.e_and_s_printed {", "    if !out.e_and_s_printed {",
     ["fj3_at48_no_path"]),
]

# M10c also drops `at48`'s own guard (the pair is one rule: once per run).
EXTRA = {"M10c": (SW, "        if !out.older_epoch_printed && could_change(run, c, k, &base, &line.text) {",
                  "        if could_change(run, c, k, &base, &line.text) {")}

env = dict(os.environ)
env["PATH"] = f"{os.environ['HOME']}/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:{os.environ['HOME']}/.cargo/bin:" + env["PATH"]
env["CARGO_BUILD_JOBS"] = "4"
env["MR_REQUIRE_TOOLS"] = "1"
only = set(sys.argv[1:])
for mid, f, find, repl, rows in M:
    if only and mid not in only:
        continue
    p = WT / f
    t = p.read_text()
    n = t.count(find)
    if n != 1:
        print(f"{mid}: FIND occurs {n} times in {f}: skipped", flush=True)
        continue
    new = t.replace(find, repl)
    if mid in EXTRA:
        ef, efind, erepl = EXTRA[mid]
        assert ef == f and new.count(efind) == 1, mid
        new = new.replace(efind, erepl)
    p.write_text(new)
    try:
        expr = "|".join(rows)
        r = subprocess.run(
            ["cargo", "nextest", "run", "--locked", "-p", "mr-cli", "--test", "cli_tests",
             "-E", f"test(/^fj3_at47::({expr})$/)", "--no-fail-fast"],
            cwd=WT, env=env, capture_output=True, text=True)
        log = r.stdout + r.stderr
        (WT / "target/gate").mkdir(parents=True, exist_ok=True)
        (WT / f"target/gate/mut-{mid}.log").write_text(log)
        if "error[" in log or "could not compile" in log:
            print(f"{mid}: does not compile (see target/gate/mut-{mid}.log)", flush=True)
            continue
        killed = [x for x in rows if any(
            l.strip().startswith("FAIL") and l.rstrip().endswith(f"fj3_at47::{x}") for l in log.splitlines())]
        passed = [x for x in rows if x not in killed]
        print(f"{mid}: KILLED by {killed}; passed {passed}", flush=True)
    finally:
        p.write_text(t)
