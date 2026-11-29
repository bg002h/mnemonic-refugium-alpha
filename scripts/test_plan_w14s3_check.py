#!/usr/bin/env python3
"""Self-test of scripts/plan-w14s3-check.py: runs it on a temp copy of the design
files, plants one wrong thing at a time and checks each is caught (exit 1).
Run: python3 -I scripts/test_plan_w14s3_check.py ; exit 0 iff every plant is caught."""
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
CHK = REPO / "scripts" / "plan-w14s3-check.py"
FILES = ["SPEC_w14_stage3_root.md", "PLAN_w14s3.md", "PLAN_w14s3-coverage.tsv", "PLAN_w14s3-edits.tsv",
         "FOLLOWUPS.md", "SPEC_ERRATA_mr_v0_1.md"]
fails = []


def run(root, *args, stdin=None):
    env = dict(os.environ, PLAN_W14S3_ROOT=str(root))
    r = subprocess.run([sys.executable, "-I", str(CHK), *args], env=env, input=stdin, capture_output=True, text=True)
    return r.returncode, r.stdout + r.stderr


def fresh():
    d = Path(tempfile.mkdtemp(prefix="plan-w14s3-selftest-", dir=os.environ.get("SELFTEST_DIR") or str(REPO.parent)))
    (d / "design").mkdir()
    for f in FILES:
        shutil.copy(REPO / "design" / f, d / "design" / f)
    return d


def edit(d, f, old, new):
    p = d / "design" / f
    t = p.read_text(encoding="utf-8")
    assert old in t, (f, old)
    p.write_text(t.replace(old, new, 1), encoding="utf-8")


def expect(label, got, want_rc):
    ok = got[0] == want_rc
    print(("ok   " if ok else "FAIL ") + label + ("" if ok else " (rc %d: %s)" % (got[0], got[1][:200].replace("\n", " | "))))
    if not ok:
        fails.append(label)


d = fresh()
for cmd in ("rows", "steps", "coverage"):
    expect("clean copy: " + cmd, run(d, cmd), 0)
expect("clean copy: edits pre", run(d, "edits", "pre"), 0)
expect("clean copy: edits post is red", run(d, "edits", "post"), 1)
expect("clean copy: followups P0", run(d, "followups", "P0"), 0)
expect("clean copy: followups P1 is red (owners not applied)", run(d, "followups", "P1"), 1)
expect("clean copy: followups B is red", run(d, "followups", "B"), 1)
rc, out = run(d, "filter", "new")
print(("ok   " if out.count("w14s3_") == 27 else "FAIL ") + "filter new holds 27 names")
if out.count("w14s3_") != 27:
    fails.append("filter")
rc, out = run(d, "followups-apply")
rc, out = run(d, "followups", "P1")
left = [l.split(":")[0] for l in out.strip().split("\n") if l.strip()]
print(("ok   " if rc == 1 and sorted(left) == ["w14s3-spec-r1-m4", "w14s3-spec-r1-n1"] else "FAIL ") + "followups-apply leaves only the two P1-closed entries to close by hand: %s" % left)
if not (rc == 1 and sorted(left) == ["w14s3-spec-r1-m4", "w14s3-spec-r1-n1"]):
    fails.append("followups-apply")
shutil.rmtree(d)

d = fresh()
edit(d, "PLAN_w14s3.md", "| `w14s3_root_g14_line` | `mr root --letters B,D` | keeps \"this root makes letters\"; prints \"B, D\" in place of \"B and D\" | G1 |",
     "| `w14s3_root_g14_line` | `mr root --letters B,D` | x | G9 |")
expect("plant: a row with step G9", run(d, "rows"), 1)
shutil.rmtree(d)

d = fresh()
edit(d, "PLAN_w14s3.md", "- **G7 pages", "- **X7 pages")
expect("plant: step G7 undefined", run(d, "steps"), 1)
shutil.rmtree(d)

d = fresh()
edit(d, "PLAN_w14s3-coverage.tsv", "Q\tmr: `--letters none` names no letter: give it alone", "Q\tmr: `--letters none` names no letter: give it ALONE")
expect("plant: a quote not in the spec", run(d, "coverage"), 1)
shutil.rmtree(d)

d = fresh()
t = (d / "design" / "PLAN_w14s3-coverage.tsv").read_text().split("\n")
t = [l for l in t if not l.startswith("FU\tw14s3-spec-r3-m4")]
(d / "design" / "PLAN_w14s3-coverage.tsv").write_text("\n".join(t))
expect("plant: a FOLLOWUPS entry with no disposition", run(d, "coverage"), 1)
shutil.rmtree(d)

d = fresh()
t = (d / "design" / "PLAN_w14s3-coverage.tsv").read_text().split("\n")
import re as _re
sp = (d / "design" / "SPEC_w14_stage3_root.md").read_text().split("\n")
i = next(k for k, l in enumerate(sp) if l.startswith("4. **Exit code**"))
j = i + 1
while j < len(sp) and sp[j].strip() and not _re.match(r"^\s*(- |\d+\. )", sp[j]):
    j += 1
unit = " ".join(x.strip() for x in sp[i:j])
t = [l for l in t if not (l.startswith("Q\t") and l.split("\t")[1].replace("  ", " ") in unit)]
(d / "design" / "PLAN_w14s3-coverage.tsv").write_text("\n".join(t))
expect("plant: a spec unit with no quote", run(d, "coverage"), 1)
shutil.rmtree(d)

d = fresh()
names = run(d, "filter", "upto:G1")[1]
import re
rows = re.findall(r"w14s3_[a-z0-9_]+", names)
log = "".join("        PASS [   0.1s] mr-cli::all  w14s3_cli::%s\n" % n for n in rows)
(d / "ok.log").write_text(log)
expect("passes upto:G1 on a log of passes", run(d, "passes", str(d / "ok.log"), "upto:G1"), 0)
(d / "twice.log").write_text(log + log)
expect("passes upto:G1 when nextest's final summary repeats each line", run(d, "passes", str(d / "twice.log"), "upto:G1"), 0)
(d / "bad.log").write_text(log.replace("PASS", "FAIL", 1))
expect("plant: one row failed", run(d, "passes", str(d / "bad.log"), "upto:G1"), 1)
expect("fails on that log: only one row failed", run(d, "fails", str(d / "bad.log"), "upto:G1"), 1)
(d / "gate.log").write_text("".join("ok   %s (exit 0)\n" % g for g in ["w14s3_gate_t23_wrong_passphrase", "w14s3_gate_other_root_plate", "w14s3_gate_create_no_seat_remedy", "w14s3_gate_root_g14", "w14s3_gate_root_none", "w14s3_gate_root_none_with_letter", "w14s3_gate_root_letter_a"]))
expect("specrows G1 on the seven due rows", run(d, "specrows", str(d / "gate.log"), "G1"), 0)
(d / "gate2.log").write_text((d / "gate.log").read_text().replace("ok   w14s3_gate_root_none ", "FAIL w14s3_gate_root_none ", 1))
expect("plant: a due gate row failed", run(d, "specrows", str(d / "gate2.log"), "G1"), 1)
shutil.rmtree(d)

print("self-test: %s" % ("all plants caught" if not fails else "FAILED: %s" % fails))
sys.exit(1 if fails else 0)
