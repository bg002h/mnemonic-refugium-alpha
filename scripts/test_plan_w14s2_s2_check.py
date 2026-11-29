#!/usr/bin/env python3
"""Self-test of scripts/plan-w14s2-s2-check.py: each check must fail on a plant."""
import importlib.util, json, sys, unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
spec = importlib.util.spec_from_file_location("chk", ROOT / "scripts/plan-w14s2-s2-check.py")
chk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(chk)

SPEC = (ROOT / "design/SPEC_refugium_mr1.md").read_text(encoding="utf-8")
PLAN = (ROOT / "design/PLAN_w14s2_s2.md").read_text(encoding="utf-8")
FUP = (ROOT / "design/FOLLOWUPS.md").read_text(encoding="utf-8")
# The plan's merge into master (PR 150), the build's BASE: the spec and
# FOLLOWUPS before the spec delta (P1).
PRE_P1 = "e7bd96e7211d23511b57555080a91873a67f6203"


class T(unittest.TestCase):
    def test_coverage_clean(self):
        self.assertEqual(chk.coverage_problems(SPEC, PLAN), [])

    def test_coverage_missing_plan_row(self):
        plan = PLAN.replace("| `w14s2s2_plan_ending_c_no_later_epoch` | GREEN |", "| gone | GREEN |")
        # the row is still a coverage target in the tsv, so it is now unknown
        self.assertTrue(any("ending_c" in b for b in chk.coverage_problems(SPEC, plan)))

    def test_coverage_uncovered_spec_row(self):
        plan = PLAN + "\n| `w14s2s2_plan_extra_row` | RED | x | y | z |\n"
        self.assertIn("row with no coverage line: w14s2s2_plan_extra_row", chk.coverage_problems(SPEC, plan))

    def test_coverage_quote_gone(self):
        real = chk.read_tsv
        chk.read_tsv = lambda p: real(p) + [["SPEC", "a sentence the spec does not hold", "x", "spec-unrowed"]]
        try:
            self.assertTrue(any("quote not in SPEC" in b for b in chk.coverage_problems(SPEC, PLAN)))
        finally:
            chk.read_tsv = real

    def test_edits_pre_and_post(self):
        # The pre-state is the spec and FOLLOWUPS at PRE_P1, not the live files
        # (which P1 edits), so this test holds in every gate mode.
        s1 = chk.git("show", PRE_P1 + ":design/SPEC_refugium_mr1.md")
        f1 = chk.git("show", PRE_P1 + ":design/FOLLOWUPS.md")
        self.assertEqual(chk.edit_state(s1, f1, "pre"), [])
        self.assertTrue(chk.edit_state(s1, f1, "post"))
        s2, f2 = chk.apply_edits(s1, f1)
        self.assertEqual(chk.edit_state(s2, f2, "post"), [])
        self.assertTrue(chk.edit_state(s2, f2, "pre"))

    def test_rows_counts(self):
        rows, _ = chk.spec_rows()
        self.assertEqual(len(rows), 36)

    def test_redgreen(self):
        red = chk.names("redall")
        green = chk.names("greenall")
        self.assertEqual((len(red), len(green)), (23, 20))
        ok = "".join("        FAIL [   0.1s] ( 1/9) pkg bin::%s\n" % n for n in red) + \
             "".join("        PASS [   0.1s] ( 1/9) pkg bin::%s\n" % n for n in green)
        self.assertEqual(chk.redgreen_problems(ok, "redall", "greenall"), [])
        self.assertTrue(chk.redgreen_problems(ok.replace("FAIL", "PASS", 1), "redall", "greenall"))
        # the same line twice (status line and final summary) counts once
        self.assertEqual(chk.redgreen_problems(ok + ok, "redall", "greenall"), [])
        # the same test in a second binary is a duplicate
        self.assertTrue(chk.redgreen_problems(ok + ok.splitlines()[0].replace("pkg", "pkg2") + "\n", "redall", "greenall"))
        self.assertTrue(chk.redgreen_problems("", "redall", "greenall"))

    def test_count(self):
        want = chk.names("typed")
        js = {"rust-suites": {"b": {"testcases": {"x::%s" % want[0]: {"filter-match": {"status": "matches"}}}}}}
        self.assertEqual(len(chk.listed(js)), 1)
        self.assertEqual(chk.regex_for(want), "test(/(^|::)(%s)$/)" % want[0])


    # re-expected BASE: each check fails once on a plant
    GOOD = "+warning: refuge 0: spending path 3 opens before spending path 2 for a coin deposited at height 1,194,466 or later: give path 3 an older() of at least 65,535 blocks to keep the order for every coin"
    SNAP = chk.SNAP_DIR + "m13a_fold_r5__3of5_create.txt"
    RE = ["re-expect: S2 lines in existing outputs"]

    def reexp(self, entries, subjects=None, diff=None):
        return chk.re_expected_problems(entries, lambda p: subjects if subjects is not None else self.RE, lambda p: diff or [])

    def test_re_expected_clean(self):
        bad, changed = self.reexp([("M", self.SNAP), ("A", "crates/mr-cli/tests/new.rs"), ("M", "crates/mr-cli/tests/all.rs")],
                                  diff=["--- a/x", "+++ b/x", "@@ -1 +1,2 @@", self.GOOD])
        self.assertEqual((bad, changed), ([], [self.SNAP]))

    def test_re_expected_added_line_not_matching(self):
        bad, _ = self.reexp([("M", self.SNAP)], diff=["+warning: something else"])
        self.assertTrue(any("matches none" in b for b in bad))

    def test_re_expected_removed_line(self):
        bad, _ = self.reexp([("M", self.SNAP)], diff=["-old line", self.GOOD])
        self.assertTrue(any("removed line" in b for b in bad))

    def test_re_expected_outside_reexpect_commit(self):
        bad, _ = self.reexp([("M", self.SNAP)], subjects=["G1 order warning"], diff=[self.GOOD])
        self.assertTrue(any("not a re-expect" in b for b in bad))
        bad, _ = self.reexp([("M", "crates/mr-cli/tests/m11_current.rs")], subjects=["G1 order warning"])
        self.assertTrue(any("not a re-expect" in b for b in bad))

    def test_re_expected_deleted_or_renamed(self):
        for st in ("D", "R100"):
            bad, _ = self.reexp([(st, "crates/mr-cli/tests/m11_current.rs")])
            self.assertTrue(any("deleted or renamed" in b for b in bad))

    def test_re_expected_rs_listed_not_checked(self):
        bad, changed = self.reexp([("M", "crates/mr-cli/tests/m13a_fold_r5.rs")])
        self.assertEqual((bad, changed), ([], ["crates/mr-cli/tests/m13a_fold_r5.rs"]))

    def test_re_expected_each_pattern(self):
        for ok in ("note: refuge 1 \"n\": a spending path has a time lock, so mr checks the unlock order for every coin only between height after() and block older() locks",
                   "warning: refuge 0, spending path 4: its after() opens 30,000,000 seconds after the tip, under 39,321,000, so it can open before an older() wait at mr's cap",
                   "      epoch move: from block 316,060 (reached), a coin deposited in epoch 0 opens spending path 3 no earlier than spending path 4's after() date",
                   "warning: if path @3 is an heir's: at slot 0, epoch 0 passed its boundary at block 264,465: x"):
            self.assertEqual(self.reexp([("M", self.SNAP)], diff=["+" + ok])[0], [], ok)

    def test_re_expected_on_base_head(self):
        self.assertEqual(chk.cmd_re_expected(["HEAD"]), 0)

    def test_re_expected_refuses_uncommitted_tests(self):
        # JSON baselines are read at HEAD and subjects from the log, so an
        # uncommitted test change would be checked by neither.
        real = chk.git
        chk.git = lambda *a: " M crates/mr-codec/tests/vectors/x.json\n" if a[0] == "status" else real(*a)
        try:
            self.assertEqual(chk.cmd_re_expected(["HEAD"]), 1)
        finally:
            chk.git = real

    # I-5: JSON baselines are checked line by line, and the summary says what was machine-checked
    JS = "crates/mr-cli/tests/fj1_base/runs.json"

    def blobs(self, old, new):
        return lambda which, p: json.dumps(old if which == "BASE" else new)

    def reexp_json(self, old, new):
        return chk.re_expected_problems([("M", self.JS)], lambda p: self.RE, lambda p: [], self.blobs(old, new))

    def test_re_expected_json_rewritten_wholesale(self):
        old = {"a/create": {"code": 0, "stderr": "seed 1 read\nwarning: x\n"}}
        new = {"a/create": {"code": 0, "stderr": "totally different"}}
        self.assertTrue(any("removed or changed line" in b for b in self.reexp_json(old, new)[0]))

    def test_re_expected_json_added_lines_only(self):
        old = {"a/create": {"code": 0, "stderr": "seed 1 read\nwarning: x\n"}}
        new = {"a/create": {"code": 0, "stderr": "seed 1 read\n" + self.GOOD[1:] + "\nwarning: x\n"}}
        self.assertEqual(self.reexp_json(old, new)[0], [])
        bad = {"a/create": {"code": 0, "stderr": "seed 1 read\nwarning: other\nwarning: x\n"}}
        self.assertTrue(any("matches none" in b for b in self.reexp_json(old, bad)[0]))

    def test_re_expected_json_list_of_lines(self):
        # A list of strings (a vector's kit `notes`, one line per element) may gain
        # elements that match the five patterns, like a string gains lines.
        ep = "  epoch move: from block 1,255,000 (estimated between 2030-04-13 and 2030-12-16), a coin deposited in epoch 0 opens spending path 1 no earlier than spending path 2's after() date"
        old = {"kits": [{"notes": ["a", "b"]}]}
        self.assertEqual(self.reexp_json(old, {"kits": [{"notes": ["a", ep, "b"]}]})[0], [])
        self.assertTrue(any("matches none" in b for b in self.reexp_json(old, {"kits": [{"notes": ["a", "c", "b"]}]})[0]))
        self.assertTrue(any("removed or changed line" in b for b in self.reexp_json(old, {"kits": [{"notes": ["a"]}]})[0]))
        self.assertTrue(any("removed or changed line" in b for b in self.reexp_json(old, {"kits": [{"notes": ["a", ep]}]})[0]))
        self.assertTrue(any("list length changed" in b for b in self.reexp_json({"x": [1, 2]}, {"x": [1, 2, 3]})[0]))
        self.assertTrue(any("list length changed" in b for b in self.reexp_json({"x": ["a"]}, {"x": ["a", 3]})[0]))

    def test_re_expected_json_key_tree(self):
        old = {"a": {"code": 0, "stderr": "x"}}
        for new in ({"a": {"code": 0, "stderr": "x"}, "b": {}}, {"a": {"code": 1, "stderr": "x"}}, {"a": {"code": 0}}):
            self.assertTrue(any("key tree" in b for b in self.reexp_json(old, new)[0]), new)

    def test_re_expected_other_file_refused(self):
        bad, _ = self.reexp([("M", "crates/mr-cli/tests/fixtures/x.txt")])
        self.assertTrue(any("not a re-expectable file" in b for b in bad))

    def test_re_expected_summary_counts(self):
        s = chk.re_expected_summary([self.SNAP, self.JS, "crates/mr-cli/tests/m13a_fold_r5.rs"])
        self.assertIn("3 files (2 machine-checked, 1 `.rs` reviewed by hand", s)
        self.assertNotIn("added lines only", s)

    # I-6: the allowlist step takes the plan's printed row and `not printed` lines of this build's rows
    def al(self, extra_rows=(), al_names=None):
        printed = chk.PRINTED + chk.PLAN_PRINTED
        rows = [[n, "printed"] for n in printed] + [list(r) for r in extra_rows]
        al = [[n, "runs nothing printed"] for n in (printed if al_names is None else al_names)]
        return chk.allowlist_problems(rows, al, False)

    def test_allowlist_clean_with_plan_row_and_not_printed(self):
        self.assertEqual(self.al(), [])
        self.assertEqual(self.al([("w14s2s2_order_late_deposit_warns", "not printed")]), [])

    def test_allowlist_refuses_stray_printed(self):
        self.assertTrue(self.al([("w14s2s2_order_late_deposit_warns", "printed")]))
        self.assertTrue(self.al([("some_other_row", "not printed")]))
        self.assertTrue(self.al(al_names=chk.PRINTED))
        self.assertTrue(chk.allowlist_problems([[n, "printed"] for n in chk.PRINTED], [[n, "runs nothing printed"] for n in chk.PRINTED], False))


if __name__ == "__main__":
    unittest.main()
