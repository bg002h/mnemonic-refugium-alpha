import subprocess, sys, os, re
os.chdir("/scratch/code/shibboleth/mr-w14s1-measure")
env = dict(os.environ, PATH=os.path.expanduser("~/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:~/.cargo/bin:") + os.environ["PATH"],
           CARGO_TARGET_DIR="/scratch/cache/w14s1-measure-target", MR_REQUIRE_TOOLS="1", MR_REQUIRE_SHELLS="fish,zsh")
MUTS = [
 ("X1", "crates/mr-codec/src/root_procedures.in", "   ran: a re-run at this sitting uses the same one", "   ran: a re-run at this sitting uses the same root",
  ["fh_1_help_prints_the_procedure_word_for_word", "fi_help_prints_the_thirteen_procedures_word_for_word"]),
 ("X2", "crates/mr-codec/src/fold_j_pages.in", "    (\"Adding a person (addendum)\", r####\"Adding a person: the new person gets an ordinary seed at a free", "    (\"Adding a person (addendum)\", r####\"Adding a person: the new person gets an ordinary seed at a fresh",
  ["fj2_proc_list_and_help", "fj2_proc_page_adding_a_person", "fi_help_prints_the_thirteen_procedures_word_for_word"]),
 ("X5", "crates/mr-codec/src/app/create/chainrun.rs", "    if kept.iter().all(|&i| Some(i) == h) {", "    if kept.is_empty() {",
  ["fj2_t21_hot_seat_only_kept"]),
 ("X6", "crates/mr-codec/src/corpus_m4.rs", "            \"a horizon of 63: 5 low bits 31, then the high bit 1 (W-14 stage 1)\",", "            \"a horizon of 63: 5 low bits 31, then the high bit 1\",",
  ["corpus_drift_gate", "m3_frozen_list_corpus_gate"]),
 ("X3", "crates/mr-codec/src/fold_j_pages.in", '    ("Replacing a seat", r####"Replacing a seat: the seat keeps its number and', '    ("Replacing a seat", r####"Replacing a seat: the seat keeps its numbers and',
  ["fj2_proc_page_replacing_a_seat", "fj2_proc_list_and_help"]),
 ("X4", "crates/mr-codec/src/fold_j_pages.in", 'r####"Something is lost or stolen: move nothing yet.', 'r####"Something is lost or stolen: move nothing now.',
  ["fj3_proc_page_first_steps", "fj3_proc_first_steps_live_card", "fj3_proc_list_and_help"]),
 ("X7", "crates/mr-codec/src/fold_j_pages.in", 'r####"The root plate is stolen (also when it is lost and you treat it as', 'r####"The root plate is stolen (also when it is lost and you see it as',
  ["fj3_proc_page_root_stolen"]),
 ("X8", "crates/mr-codec/src/fold_j_pages.in", 'r####"A lost item, kept as lost: only when you are certain no one has it or', 'r####"A lost item, kept as lost: only when you are sure no one has it or',
  ["fj3_proc_page_kept_as_lost"]),
 ("X9", "crates/mr-codec/src/fold_j_pages.in", 'r####"Pre-print three pages at the front of the journal.', 'r####"Print three pages at the front of the journal.',
  ["fj3_proc_page_journal_first"]),
 ("X10", "crates/mr-codec/src/root_procedures.in", "To tell the plates apart, run", "To tell plates apart, run",
  ["fj3_proc_rpi_restoring_when"]),
 ("X11", "crates/mr-codec/src/corpus_m4.rs", '            &["w14s1_hdr_horizon_vectors"],\n            "a horizon of 63', '            &["w14s1_hdr_horizon_six_bits"],\n            "a horizon of 63',
  ["corpus_drift_gate", "m3_frozen_list_corpus_gate"]),
]
]
only = sys.argv[1:] 
for mid, f, old, new, tests in MUTS:
    if only and mid not in only: continue
    s = open(f).read()
    assert s.count(old) == 1, (mid, s.count(old))
    open(f, "w").write(s.replace(old, new))
    try:
        flt = "test(/(^|::)(" + "|".join(tests) + ")$/)"
        r = subprocess.run(["cargo", "nextest", "run", "--locked", "--no-fail-fast", "-E", flt], capture_output=True, text=True, env=env)
        out = r.stdout + r.stderr
        res = {t: ("FAIL" if re.search(r"^ +FAIL \[.*::" + t + r"\s*$", out, re.M) else ("PASS" if re.search(r"^ +PASS \[.*::" + t + r"\s*$", out, re.M) else "?")) for t in tests}
        print(mid, res, flush=True)
    finally:
        subprocess.run(["git", "checkout", "--", f])
