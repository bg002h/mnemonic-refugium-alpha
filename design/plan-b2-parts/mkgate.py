#!/usr/bin/env python3
"""Write gate.json: step 7's and step 8's expected lines and §7's text, as
the author's replay printed them (replay 1 at the draft plan, confirmed by
replay 2 at the plan's head). Usage: python3 -I mkgate.py"""
import json
import pathlib

P = pathlib.Path(__file__).parent
g = {}
repins = ["crates/mr-cli/tests/all.rs", "crates/mr-cli/tests/b1_items.rs", "crates/mr-cli/tests/fj1_add.rs",
          "crates/mr-cli/tests/fj1_kits.rs", "crates/mr-cli/tests/fj1_succ.rs", "crates/mr-cli/tests/jf5_items.rs",
          "crates/mr-cli/tests/jf6_items.rs", "crates/mr-cli/tests/jf8_e_pr69.rs", "crates/mr-cli/tests/jf8_pr64.rs",
          "crates/mr-cli/tests/jf8_runprint.rs", "crates/mr-cli/tests/jf_items.rs", "crates/mr-cli/tests/m13a_create_sibling.rs",
          "crates/mr-cli/tests/pr37_build_readings.rs", "crates/mr-codec/tests/all.rs", "crates/mr-codec/tests/jf8_pr64_codec.rs",
          "crates/mr-codec/tests/pr51_build.rs"]
g["NREPINS"] = str(len(repins))
g["REPINS"] = ", ".join(f"`{x}`" for x in repins)
g["GATESUMMARIES"] = ("`4336 tests run: 4336 passed, 34 skipped`; `32 tests run: 32 passed, 4338 skipped` (the B2 rows by exact name: 32, as TRACE "
                      "holds); `3 tests run: 3 passed, 4367 skipped` (the 3 spec-reading tests by exact name: 3); `31 tests run: 31 passed, 0 skipped` "
                      "(Core v31.1)")
g["DOCTESTS"] = "`      1 test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out`"
g["APISTUB"] = ("`api-stub exit 101`; `0` (`mr-codec` with the lib stub compiles); `     46 error[E0034]` and `     15 error[E0592]` (the cli "
                "stub: the same failure as at the base, measured at `c2a004aa`'s code, FOLLOWUPS `api-stub-check-cli-stub-duplicates`; the "
                "build changes no stub, D7)")
g["GATEREST"] = ("`vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.`; `{{QUOTEAFTER}}`; `{{RUNSAFTER}}`; "
                 "`fold-j1-identity: crates/mr-codec/tests/vectors/fold_j1_identity.json matches (6 cards)`; "
                 "`fold-i-identity: crates/mr-codec/tests/vectors/fold_i_identity.json matches (7 cards)`; `OK`, `OK`, `OK` (the three script "
                 "test suites)")
g["DECIDE"] = ("`run-decision tests: 52 passed, 0 failed`; `code-docs-check.test.sh: 41 passed, 0 failed`; `code-docs check: ok (… files "
               "scanned, … docs files)` (the counts move with each file the branch adds, such as a review report; measured at the plan's "
               "replay: 414 and 1162); `pr-merge-check tests: 23 passed, 0 failed`")
plines = ["p13s_at81_unkeepable_runs", "p13s_at81_unkeepable_text", "p13s_create_coin_lead_runs", "p13s_create_coin_lead_text",
          "p13s_hot_key_coin1_runs", "p13s_hot_key_coin1_text", "p13s_hot_key_coin_runs", "p13s_hot_key_coin_text",
          "p13s_nofp_note_remint_chain_runs", "p13s_nofp_note_text", "p13s_upgrade_witness_right_key_runs",
          "p13s_upgrade_zero_key_runs", "p13s_upgrade_zero_key_text"]
g["NPLINES"] = f"{len(plines)} lines, the (P) rows of §4.4 in the file's order: " + ", ".join(f"`+[\"{x}\"`" for x in plines)
g["TEXP"] = ("a line `HEAD is now at c6563779 …` (measured; with another hash the next line decides); `plan-edits: all 10 edit(s) of step T "
             "apply (--check: nothing written)` (any other line: stop and ask, and commit nothing: the chapter moved); a line `mr 0.1.0-dev "
             "(…)` (the build's head, `-dirty` when step 7's gate built it before the close commit); `pinned-clis-present` (the pinned tag "
             "builds of `mk` 0.13.0, `md` 0.20.3 and `ms` 0.20.1, the manual workflow's pins, made by the W-14 stage 1 plan's author at "
             "`/scratch/cache/w14s1-sec-t-clis`; missing: stop and ask); `plan-edits: applied 10 edit(s) of step T to 1 file(s)`; no line "
             "beginning `<`, then `flags-checked`; `pages: 27 checked, 0 differ` (every `mr procedure` page equal to the chapter's copy, the "
             "seat-key page's its first text block); `manual-mr exit 0`, `0` (the lint did not skip `mr`) and `[lint] OK` (mr's `manual-mr` "
             "job, as `.github/workflows/ci.yml` runs it); `guard-test exit 0`; `mnemonic-build exit 0`; `audit exit 0` and its three lines "
             "`[lint] OK`, `[verify-examples] OK (62 transcripts pass)`, `OK anchor-check: 9 danglers in current run match baseline (no new, "
             "no shrunk)`; `flag-lint-test exit 0` and `15 passed, 0 failed`; `pdf exit 0`; `html exit 0`; `git status --short` lists ` M "
             "docs/manual/src/40-cli-reference/45-mr.md` and nothing else.")
g["GATERAN"] = (P / "gateran.md").read_text().rstrip("\n")
g["NOTCOVERED"] = (P / "notcovered.md").read_text().rstrip("\n")
json.dump(g, open(P / "gate.json", "w"), indent=1, ensure_ascii=False)
print("mkgate:", len(g), "values")
