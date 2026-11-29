#!/usr/bin/env python3
"""The W-14 stage 1 plan's plan-owned spec, TRACE, FOLLOWUPS and tool edits
(the plan PR's first commit). Run from the repo root of a tree at the plan
branch's base `96fcc847`: python3 -I design/plan-w14s1-parts/planowned.py.
Each edit asserts its anchor occurs exactly once; nothing is written unless
every edit applies.
"""
import pathlib
import sys

ROOT = pathlib.Path(".")
SPEC = ROOT / "design/SPEC_refugium_mr1.md"
TRACE = ROOT / "design/TRACE_mr_v0_1.md"
FU = ROOT / "design/FOLLOWUPS.md"
PROBE = ROOT / "design/w14-tools/stage1probe.py"

TEXT = {}


def rep(path, old, new, count=1):
    s = TEXT.setdefault(path, path.read_text())
    n = s.count(old)
    assert n == count, f"{path}: {n} occurrences of {old[:80]!r}"
    TEXT[path] = s.replace(old, new)


def rep_in_entry(slug, old, new):
    """Replace `old` (once) inside FOLLOWUPS entry `slug` only."""
    s = TEXT.setdefault(FU, FU.read_text())
    head = f"### `{slug}` "
    assert s.count(head) == 1, f"FOLLOWUPS: entry {slug}: {s.count(head)} headings"
    a = s.index(head)
    b = s.find("\n### ", a + 1)
    b = len(s) if b < 0 else b
    body = s[a:b]
    assert body.count(old) == 1, f"FOLLOWUPS {slug}: {body.count(old)} occurrences of {old[:60]!r}"
    TEXT[FU] = s[:a] + body.replace(old, new) + s[b:]


# ---- Fable final M1 (`w14-stage1-spec-final-deferred-minors`): the list of
# the tests the stage-1 text fails gains `fj3_proc_page_kept_as_lost`; its
# fix text verbatim (design/agent-reports/w14-stage1-spec-final-fable.md).
rep(SPEC, "`--grown` flag and the new value name added; 21, 7 and 74 tests fail,\n98 distinct, 95 of them TRACE rows):",
    "`--grown` flag and the new value name added; 21, 7 and 74 tests fail, and one more\n"
    "test, `fj3_pages`'s `fj3_proc_page_kept_as_lost`, fails on the stage-1 text alone (its page's\n"
    "frozen text held no phrase for probe c to mark, and it reads the spec at test time; measured by\n"
    "one run of the suite at this PR's head: 12 fail, the 11 page and help tests of list (c) and\n"
    "this one); 99 distinct, 96 of them TRACE rows):")
rep(SPEC, "- The tests that pin a text of items 3 to 6 (74, probe `c`):",
    "- The tests that pin a text of items 3 to 6 (75: 74 by probe `c`, and `fj3_proc_page_kept_as_lost`):")
rep(SPEC, "`fj3_proc_page_journal_first`, `fj3_proc_page_root_stolen`, `fj3_proc_rpi_restoring_when`; `m1_cli`'s `corpus_drift_gate`.",
    "`fj3_proc_page_journal_first`, `fj3_proc_page_kept_as_lost`, `fj3_proc_page_root_stolen`, `fj3_proc_rpi_restoring_when`; `m1_cli`'s `corpus_drift_gate`.")
rep(TRACE, "7 and 74 fail, 98 distinct, 95 of them TRACE rows, the other three the\ncorpus tests",
    "7 and 74 fail, and one more test, `fj3_proc_page_kept_as_lost`, fails on the stage-1 text\n"
    "alone (its page's frozen text held no phrase for probe c to mark; measured by one run of the\n"
    "suite at the spec's head); 99 distinct, 96 of them TRACE rows, the other three the\ncorpus tests")
rep(TRACE, "`fj3_proc_page_journal_first`, `fj3_proc_page_root_stolen`, `fj3_proc_rpi_restoring_when` (73 rows); and the corpus test `corpus_drift_gate`",
    "`fj3_proc_page_journal_first`, `fj3_proc_page_kept_as_lost`, `fj3_proc_page_root_stolen`, `fj3_proc_rpi_restoring_when` (74 rows); and the corpus test `corpus_drift_gate`")
rep(PROBE, "# Measured 2026-10-27 (4,229 tests run each): a fails 21, b 7, c 74; 98\n# distinct, 95 of them TRACE rows.\n",
    "# Measured 2026-10-27 (4,229 tests run each): a fails 21, b 7, c 74; with\n"
    "# `fj3_proc_page_kept_as_lost`, which the stage-1 text alone fails (Fable\n"
    "# final M1), 99 distinct, 96 of them TRACE rows.\n")
rep(PROBE, "# rows cover those). A test failing for a probe's own artefact would be\n# listed too; none was seen (each failure was read against its probe).\n",
    "# rows cover those). (c) marks only phrases the frozen code text holds; a\n"
    "# page whose frozen text had no such phrase (`a-lost-item-kept-as-lost`) is\n"
    "# found by running the suite at the spec's head. A test failing for a\n"
    "# probe's own artefact would be listed too; none was seen (each failure was\n"
    "# read against its probe).\n")

# ---- review r3 N3: §11.1's status.
rep(SPEC, "**Status.** Spec PR 112 (branch `spec/w14-stage1`), draft, not reviewed.\n",
    "**Status.** Spec PR 112 (branch `spec/w14-stage1`), reviewed (r1 to r4 and the\n"
    "final review) and frozen at `96fcc847`; built by `design/PLAN_build_w14-stage1.md`.\n")

# ---- review r4 S2 N5: TRACE *Rows stage 1 changes*' "Of these".
rep(TRACE, "Of these, the 24 rows whose quotes this PR's spec text strands are in",
    "Of these and three more (`fi_chain_two_miss_rules_count_toward_window`,\n"
    "`fj3_destroyed_root_letters_rerun` and `m4_hdr_horizon_field`, whose quotes stage 1's text\n"
    "strands though no probe fails their tests), the 24 rows whose quotes this PR's spec text strands are in")

# ---- FOLLOWUPS: the plan's dispositions (plan §3.3), and its must-decide.
PLAN = "W-14 stage 1 plan, `design/PLAN_build_w14-stage1.md` §3.3, 2026-10-28"
DISP = {
    "w14-stage1-spec-r1-deferred-minors": (
        "M1 re-parked to the wording review (`design/WORDING_REVIEW.md` Part B, W14S1-WI1); "
        "M2 re-parked to the W-14 stage 3 spec (it changes `mr child`'s exit rule, C'-0); "
        "M4 built (rows `w14s1_later_card_line_later_card`, `w14s1_page_kept_as_lost_root_letters`, "
        "`w14s1_at47_line10_root_letters` and `w14s1_gone_seat_why_root_letters` run what they print); "
        "M5 built (plan step 8: the toolkit chapter's T3g, walk 2b and RPI texts); "
        "M6 built (plan D10, row `w14s1_hdr_cards_unchanged_at_31_or_less`); "
        "M7 stays Minor, re-parked to the W-14 stage 2 spec (AT28's \"never\" sentence; the bare union's exit 2 is pinned by "
        "`w14s1_at28_root_off_card_not_named`, and G31's \"this set has 1 root\" is its catch); "
        "M8 re-parked to the wording review (W14S1-WI2); "
        "N1 and N2 re-parked to the W-14 stage 2 spec (§3 prose); "
        "N3 built (`mr child` grows every mask letter; row `w14s1_child_walk2b_indexes`); "
        "N4 built (plan D8; row `w14s1_grown_g18_coin_refused`); "
        "N5 closed, decided: `str::trim` is kept (a tab or a newline around a letter gives the same letters)."),
    "w14-stage1-spec-r2-deferred-minors": (
        "M1 built (plan D14; `w14s1_common::with_root_letters`); "
        "N1 built (plan D3: step W moves `fi3_root_child.rs`'s helper to `grown`); "
        "N2 built (row `w14s1_at47_root_line_last_value` names its fill); "
        "N3 built (row `w14s1_hdr_no_floor_refusal`'s Rule says what it checks); "
        "N4 re-parked to the wording review (W14S1-WI3)."),
    "w14-stage1-spec-r3-deferred-minors": (
        "M1 built (plan D4); M2 built (plan D14, row `w14s1_root_letters_union`); "
        "N1 built (step H's doc comments); N2 built (`GrownValue` derives `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq`); "
        "N3 built (the plan's edit of §11.1 *Status*)."),
    "w14-stage1-spec-r4-deferred-minors": (
        "S1 M1 built (plan D14, `w14s1_common::r3_stdin`); S1 M2 built (row `w14s1_part1b_per_value` runs R3's command); "
        "S1 M3 closed, decided: no input can fail \"other than the hot seat\" (the hot child's letter is fresh of every seat; a mask letter is a seat's); "
        "S1 M4 built (plan D7, `at26b(&RootLetters, &[u8])`); S1 N1 built (`contains`); S1 N2 built (the library legs build their requests); "
        "S1 N3 closed, decided: the leg is kept as TRACE writes it (the row's other legs carry its rule); "
        "S2 M1 built (plan D14, ITEM `@0`); S2 M2 built (plan D12, step 7's closing-check command); S2 M3 built (plan D15); "
        "S2 M4 built (plan D13); S2 M5 built (plan D7); S2 N1 and S2 N2 closed (as built; 36 line numbers measured by step T); "
        "S2 N3 built (plan D6); S2 N4 built (plan D12); S2 N5 built (the plan's edit of TRACE *Rows stage 1 changes*); "
        "S3 M1, S3 N1, S3 N3 and S3 N4 re-parked to the W-14 stage 2 spec (§4, §9, §5e and §7 prose); "
        "S3 N2 and S3 N5 re-parked to the wording review (W14S1-WI4, W14S1-WI5)."),
}
for slug, text in DISP.items():
    rep_in_entry(slug, "- **Status:** deferred-minor.\n",
                 f"- **Status:** deferred-minor.\n- **Dispositions ({PLAN}):** {text} The built items close with the build's step 7.\n")
rep_in_entry("w14-stage1-spec-final-deferred-minors", "- **Status:** deferred-minor.\n",
             f"- **Status:** `resolved` ({PLAN}: M1's fix text applied in the plan's first commit: §11.1, TRACE *Rows stage 1 changes*, `design/w14-tools/stage1probe.py`).\n")
rep_in_entry("w14s1-runs-changed-allowlisted-rows", "- **Status:** open.\n",
             f"- **Status:** `resolved` ({PLAN} D11 and §4.4: the build drops 10 of the 29 lines, each test then running its printed command; it keeps 19, each with its reason in §4.4).\n")
s = TEXT.setdefault(FU, FU.read_text())
anchor = "### `trace-runs-lint-r1-deferred-minors` "
assert s.count(anchor) == 1
entry = ("### `api-stub-check-cli-stub-duplicates` — `scripts/api-stub-check.sh` fails on the cli stub since the move\n\n"
         "- **Surfaced:** 2026-10-28, W-14 stage 1 plan (`design/PLAN_build_w14-stage1.md` §3.1 D16), measured at `96fcc847` with "
         "`api-stub-check-extern-crate-dup`'s fix applied.\n"
         "- **Text:** with the duplicate `extern crate self as mr_codec;` dropped, the script exits 101: `mr-codec` with the lib stub "
         "compiles, and `mr-cli` fails with 61 errors (E0592, E0034) because `scripts/api-stub/cli_stub.rs`'s `take_request`, "
         "`request` and `view` duplicate the methods the move (32ecf6bd, \"P4 C1: the move\") put in `mr-cli` itself. The stub was "
         "the pre-move signature check (`design/SPEC_mr_codec_api.md` §11); after the move it can no longer compile beside the code "
         "it describes. Fix: retire the cli half (check the lib stub alone), or the whole check if the API spec no longer needs it.\n"
         "- **Owning phase:** the next PR that changes `scripts/api-stub/` or `design/SPEC_mr_codec_api.md` §11.\n"
         "- **Status:** `open`.\n\n")
TEXT[FU] = s.replace(anchor, entry + anchor)

# ---- WORDING_REVIEW Part B: the wording issues the plan re-parks (§3.3).
WR = ROOT / "design/WORDING_REVIEW.md"
w = TEXT.setdefault(WR, WR.read_text())
assert w.endswith("- Source: J3 author.\n")
w += ("\n### W14S1\n\n"
      "#### W14S1-WI1\n- Spec: W-14 stage 1. Location: §5e AT87c (W14S1-W24, \"or leave <L> out\").\n"
      "- Issue: with one `--root-letters` value per root, \"leave <L> out\" means editing that root's value; when <L> is the value's only letter the value empties and the parser refuses it (exit 2, it fails closed).\n"
      "- Suggested: \"or leave <L> out of its root's value\".\n- Source: spec review r1 M1 (`w14-stage1-spec-r1-deferred-minors`), re-parked by the stage 1 plan.\n\n"
      "#### W14S1-WI2\n- Spec: W-14 stage 1. Location: every stage-1 pointer (AT34, AT87, AT87c, the pages, the gone seat's <why>).\n"
      "- Issue: each names only \"the line \\\"later cards …\\\" in the kit notes of this set's newest card\"; a holder with an older kit at hand is not told an older card's line may be short.\n"
      "- Suggested: none (the newest card's line holds every root's value, step L).\n- Source: spec review r1 M8, re-parked by the stage 1 plan.\n\n"
      "#### W14S1-WI3\n- Spec: W-14 stage 1. Location: §5c \"The first sitting\", its worked example.\n"
      "- Issue: it prints a bare `mr child --network mainnet` beside step 3's `--letters LETTERS` form (the same words: a bare run prints every mask letter's).\n"
      "- Suggested: add `--letters B,D` to the example.\n- Source: spec review r2 N4, re-parked by the stage 1 plan.\n\n"
      "#### W14S1-WI4\n- Spec: W-14 stage 1. Location: G31 (W14S1-W26) and the later-card line (W14S1-W28).\n"
      "- Issue: a lone `1:B,D` prints back as `--root-letters 1:B,D` (G31, part 1b) and as `--root-letters B,D` (the later-card line).\n"
      "- Suggested: none (both forms are taken).\n- Source: spec review r4 S3 N2, re-parked by the stage 1 plan.\n\n"
      "#### W14S1-WI5\n- Spec: W-14 stage 1. Location: AT31, printed right after the later-card line (W14S1-W28).\n"
      "- Issue: AT31 also starts \"later cards\", so \"the line \\\"later cards …\\\"\" reads two lines; only the first holds flags.\n"
      "- Suggested: name the line by its flags (\"the line that ends `… --grown none`\").\n- Source: spec review r4 S3 N5, re-parked by the stage 1 plan.\n")
TEXT[WR] = w

for p, s in TEXT.items():
    p.write_text(s)
print(f"planowned: {len(TEXT)} file(s) edited")
