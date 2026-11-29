#!/usr/bin/env python3
"""Section G: one-line mutations of step G's code, each run against G's rows.
Usage: mutate.py <worktree> <out.txt>. Each mutation replaces one exact
string (which must occur once) in one file, runs the rows, records the
failing rows, and restores the file."""
import pathlib, subprocess, sys, os, re
w = pathlib.Path(sys.argv[1]); outp = pathlib.Path(sys.argv[2])
G = "crates/mr-cli/src/lost_or_stolen/gone.rs"; L = "crates/mr-codec/src/lost.rs"
M = [
 ("M1", G, "out.push(lost_text::NO_SEAT_GONE);\n        return;", "return;"),
 ("M2", G, "if seats.is_disjoint(&ca.gone) {", "if false {"),
 ("M3", G, "if o.form == Form::Now {", "if o.wait == 0 {"),
 ("M4", G, "if !a.at43_seats.is_empty() {", "if true {"),
 ("M5", G, ".filter(|i| Some(**i) != hot.map(|h| h.0))", ".filter(|_| true)"),
 ("M6", G, "let mut why = if seed.root_made && !seed.ms1_named {", "let mut why = if seed.root_made {"),
 ("M7", G, "if run.root_letters.is_none() {", "if !seed.root_made {"),
 ("M8", G, "let held_none = run.held == Held::None;", "let held_none = false;"),
 ("M9", G, "if a.replaced.contains(&h.seat) {", "if false {"),
 ("M10", G, "Item::Card => out.push(lost_text::CARD_GONE),", "Item::Card => {}"),
 ("M11", G, ".filter(|j| Some(*j) != hot)", ".filter(|_| true)"),
 ("M12", G, "let gone = (!pos.gone.is_empty()).then(|| seats_text(&pos.gone));", "let gone: Option<String> = None;"),
 ("M13", G, ".filter(|s| s.no_plate_left && !s.no_carrier_left)", ".filter(|s| s.no_plate_left)"),
 ("M14", G, "if pos.gone.contains(&i) || pos.thief.contains(&i) {", "if pos.gone.contains(&i) {"),
 ("M15", G, ".filter(|s| s.fills.first().and_then(|f| f.first()) == Some(&i))", ".filter(|s| s.fills.first().and_then(|f| f.last()) == Some(&i))"),
 ("M16", G, "    if seed.no_carrier_left {\n        return None;\n    }\n", ""),
 ("M17", G, "return Some(if seed.held {", "return Some(if false {"),
 ("M18", G, "} else if seed.root_made && !seed.ms1_named {", "} else if seed.root_made {"),
 ("M19", G, "if own_destroyed {", "if false {"),
 ("M20", G, "if run.cards.len() > 1 {", "if false {"),
 ("M21", G, "Rel::Time { days, .. } => lost_text::at43_after_days(days),", "Rel::Time { units, .. } => lost_text::at43_after_days(units),"),
 ("M22", G, "Form::Both(a, r) => lost_text::at43_both(shape, &until(a), &letters, &after(r), &path),", "Form::Both(a, _) => lost_text::at43_frozen(shape, &until(a), &letters, &path),"),
 ("M23", G, "Abs::Time(t) => lost_text::at43_until_time(t),", "Abs::Time(t) => lost_text::at43_until_height(t),"),
 ("M24", G, "let o = a.opening(&input, c, k, &survivors, At::Es);", "let o = a.opening(&input, c, k, &survivors, At::Zero);"),
 ("M25", G, "if !a.named.contains(&i) {", "if false {"),
 ("M26", L, "let k_rest = usize::from(*k).saturating_sub(mand.len());", "let k_rest = usize::from(*k);"),
 ("M27", L, "if k_rest > 0 && rest_words.len() > k_rest {", "if false {"),
 ("M28", L, "Tag::AndV | Tag::AndB => {\n                    let v = parts(c);\n                    (!v.is_empty()).then(|| and_of(v))", "Tag::AndV | Tag::AndB => {\n                    let v = parts(c);\n                    (!v.is_empty()).then(|| or_of(v))"),
 ("M30", G, "lost_text::AT50_SOURCE_ROOT,\n                lost_text::AT50_SOURCE_OWN_MS1", "lost_text::AT50_SOURCE_ROOT,\n                \"\""),
 ("M31", G, "lost_text::at50_source_ms1(l)\n", "lost_text::AT50_SOURCE_ROOT.to_owned()\n"),
 ("M29", G, "Item::Mk1(i) => out.push(lost_text::mk1_gone(*i)),", "Item::Mk1(_) => {}"),
]
rows_filter = "test(/fj3_(destroyed|carriers|at50|at46|hot_|held_hot_seat_not|addendum_alone)/)"
env = dict(os.environ)
env["PATH"] = os.path.expanduser("~/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin") + ":" + os.path.expanduser("~/.cargo/bin") + ":" + env["PATH"]
env["CARGO_BUILD_JOBS"] = "4"; env["MR_REQUIRE_TOOLS"] = "1"
base_fail = {"fj3_destroyed_at43","fj3_at46_both_kinds_order","fj3_destroyed_root_signer_gone","fj3_addendum_alone_gone_seat"}
only = set(sys.argv[3].split(",")) if len(sys.argv) > 3 else None
res = []
for mid, f, old, new in M:
    if only and mid not in only:
        continue
    p = w/f; t = p.read_text()
    if t.count(old) != 1:
        res.append(f"{mid}: FIND count {t.count(old)} (not run)"); continue
    p.write_text(t.replace(old, new))
    try:
        r = subprocess.run(["cargo","nextest","run","--locked","--no-fail-fast","-E",rows_filter], cwd=w, env=env, capture_output=True, text=True)
        log = r.stdout + r.stderr
        if "error[" in log or "could not compile" in log:
            res.append(f"{mid}: does not compile"); continue
        fails = sorted({l.split("::")[-1].strip() for l in log.splitlines() if re.match(r"^ +FAIL \[", l)} - base_fail)
        res.append(f"{mid}: killed by {', '.join(fails) if fails else 'NONE (survives)'}")
    finally:
        p.write_text(t)
    outp.write_text("\n".join(res) + "\n")
outp.write_text("\n".join(res) + "\n")
print("done")
