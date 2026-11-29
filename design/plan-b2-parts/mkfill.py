#!/usr/bin/env python3
"""Write fill.json: the plan's measured values and the texts the parts leave
as placeholders. Every value is a measurement of the author's build (the
measure logs under /scratch/cache/batch2-lead-logs/) or of the replay;
gate.json, when present, holds step 7's lines as the replay printed them.
Usage: python3 -I mkfill.py"""
import json
import pathlib

P = pathlib.Path(__file__).parent
f = {}
f["BASESUMMARY"] = "4304 tests run: 4301 passed, 3 failed, 34 skipped"
f["BASEQUOTE"] = "4254 rows with a Quote column: 3631 quote spec text, 623 cite none; 191 rows with a quote the spec does not hold (193 pieces: 0 new, 193 allowlisted); 0 stale allowlist entries; 0 unparsed"
f["BASERUNS"] = "796 printed-command rows (listed \"printed\"): 166 run a printed command, 600 run nothing printed, 30 name a test not found; 630 misses: 0 new, 630 allowlisted; 0 stale allowlist entries; 32 rows listed \"not printed\"; 0 stale rows entries; advisory check: 819 rows flagged (141 by their quote, 233 by a run note, 424 by a hint, 496 by their test), 0 not listed; 0 unparsed"
f["OWNEDQUOTE"] = f["BASEQUOTE"]
f["OWNEDRUNS"] = f["BASERUNS"]
f["QUOTEAFTER"] = "4254 rows with a Quote column: 3631 quote spec text, 623 cite none; 187 rows with a quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0 stale allowlist entries; 0 unparsed"
f["RUNSAFTER"] = "796 printed-command rows (listed \"printed\"): 182 run a printed command, 613 run nothing printed, 1 name a test not found; 614 misses: 0 new, 614 allowlisted; 0 stale allowlist entries; 33 rows listed \"not printed\"; 0 stale rows entries; advisory check: 822 rows flagged (141 by their quote, 235 by a run note, 424 by a hint, 514 by their test), 0 not listed; 0 unparsed"
f["SUM_RED"] = "4336 tests run: 4273 passed, 63 failed, 34 skipped"
f["SUM_O"] = "4336 tests run: 4289 passed, 47 failed, 34 skipped"
f["SUM_F"] = "4336 tests run: 4293 passed, 43 failed, 34 skipped"
f["SUM_N"] = "4336 tests run: 4315 passed, 21 failed, 34 skipped"
f["SUM_U"] = "4336 tests run: 4325 passed, 11 failed, 34 skipped"
f["SUM_C"] = "4336 tests run: 4336 passed, 34 skipped"
f.update({"LATER_O": "47", "LATER_F": "43", "LATER_N": "21", "LATER_U": "11", "LATER_C": "0"})
f.update({"NROWS": "32", "PLANROWS": "", "NTABLE": "65", "NREDFAIL": "63", "NOPEN": "0", "KITSN": "28"})
f["REDPASS"] = "['fj1_add_at4_runs', 'fj1_add_hot_parent_seat_unused']"
f["TABLEINTRO"] = (
    "the 32 B2 rows, the 30 existing tests §12 *Tests that change* names (with the plan-owned r3 I-2 and I-3 additions) and the 3 spec-reading tests of §1. "
    "63 fail at RED; the two r3 I-2 tests pass there by design (their old line prints no \"HOT_RECORD\"; step 1.5) and are homed at F, the step whose text they guard (D16). "
    "Not in the table: the 8 tests the skeleton changes only in a call's arguments (`fj1_add_at4_text`, `fj1_succ_at4_at5`, `fj1_add_order_of_an_addition`, "
    "`fj1_succ_order_and_at14`, `jf8_pr64_codec`'s three rows, `pr51_check_d_two_records_one_path_refused`), which take their text from the library and pass at every step; "
    "and the tests read and kept unedited (`jf5_q3r1_n6_create_other_coin_remedy_is_said_once_when_the_lead_has_it`, `m13b_upgrade_unspecified_origin_refused`, "
    "`m13b_upgrade_witness_seating_refused`; `fj1_kit_at53_runs`, re-quoted only; D14).")
f["AT53COUNTCMD"] = (
    "grep -l 'with every mr1 card in this kit as `--card` except one a move marked' crates/mr-cli/tests/snapshots/*.txt | wc -l\n"
    "grep -o 'with every mr1 card in this kit as `--card` except one a move marked' crates/mr-cli/tests/fj2_base/runs.json | wc -l\n"
    "grep -o 'with every card in this kit as `--card` (one' crates/mr-cli/tests/snapshots/*.txt crates/mr-cli/tests/fj2_base/runs.json | wc -l")
f["AT53COUNTEXP"] = "then `12`, `13` and `0` (every snapshot's AT53 and the 13 AT53 texts of `runs.json` in the new text, none of the old card clause left; D5)"
f["AT53COUNTS"] = "`12` files, `13` texts in `runs.json`, `0` old card clauses: step 1.3"
f["COUNTROW"] = ("`old: | **Total** |  | **3597** | 125 | 1421 | 144 | 912 | 257 | 239 | 499 | — | 14 |`, "
                 "`new: | **Total** |  | **3629** | 125 | 1434 | 144 | 930 | 257 | 239 | 500 | — | 14 |` and `B2: 32 [0, 13, 0, 18, 0, 0, 1]`")
f["PAGESSHA"] = "2202e88c647f7b64de0df2bb1c8a40b963b8c48b3a82d55c36646c838c5aaa3e"
f["PAGESSTAT"] = " 1 file changed, 13 insertions(+), 4 deletions(-)"
for k, v in zip(range(1, 15), "O O O F N U U C U C N O - C".split()):
    f[f"CLOSE{k}"] = "(toolkit PR)" if v == "-" else v
f["OPENQS"] = (
    "None. No section met a point where the frozen spec, with the plan-owned edits, is silent or contradicts itself on what a holder sees or must do "
    "(each section's report, item (e)). S5 settled one by measurement: CL0's \"if not\" branch with each key exported again in the mainnet xpub form on signet "
    "also exits 0, so the advice holds whatever form the device exports. The plan's own choices are tool and code choices (§3.1).")
f["REGRADE"] = (
    "r1 M-2 (Build impact (5), whose last clause the plan-owned r3 I-3 edit changed): built here, stays Minor. Next to AT4's `--seeds` clause, which r3 I-1 changed: "
    "`mr-fold-j1-spec-r2-deferred-minors` N-2 (several seeds in one pair of quotes) stays Minor, measured by S2 (refused, exit 1, \"mr: seed 1: these words are not a "
    "valid BIP-39 phrase in any wordlist: 48 words, …\"); `mr-fold-j1-spec-r4-deferred-minors` r4 M-3 (a replaced seed in KIT_SEEDS) stays Minor, measured by S2: no "
    "longer refused but warned, exit 0, the same address (\"warning: seed 2 (letter F, fp c022b94b) fills no seat of this card: not checked here; …\"), so its FOLLOWUPS "
    "text is stale (for its owner). None is now Critical or Important.")
f["I1MEASURE"] = (
    "the AT4 line the build prints equals §5d's text with the edit (checked mechanically against the spec's quote at GREEN F; `p13s_at4_text` pins it), "
    "and the PPC RED measured exactly as stated: `--seeds \"\"` (KIT_SEEDS empty) gives exit 1, stderr \"mr: seed 1 is empty: a stray comma? remove it, or give "
    "the seed's words\" (S2, `p13s_at4_passphrase_runs`); the PPC leg, `--seeds` left out, runs to CO's address. The refusal is `Error::SeedEmpty`, raised while "
    "the seeds are parsed, so it holds at any kit whose every seed has a passphrase (r3's PP).")
f["I2MEASURE"] = (
    "at GREEN F (the author's build, whole suite) the only new failures are `fj1_add_at4_runs` and `fj1_add_hot_parent_seat_unused` (\"\\\"HOT_RECORD\\\" found\"); "
    "with the two edits all 35 `fj1_add` tests pass at C (S2). Both pass at RED by design (the old line prints no \"HOT_RECORD\" on those shapes), so step 1.5 "
    "names them; S2.M6 kills both.")
f["I3MEASURE"] = (
    "at GREEN N (whole suite) `fj3_kit_outputs_gain_only_j3_lines` (\"run/n: differs from the base by more than the J3 lines that end its kits' notes\") and "
    "`fj1_kit_helper_at53_runs` fail, as r3 says; 28 of `kits.json`'s 43 hashes are of outputs that print AT53 (42 AT53 lines), and each put-back check matched "
    "its recorded hash (D4, S3); `fi_every_printed_pointer_names_a_section` passes at U with the pointer formatted from the constant, and fails with it written "
    "as a literal (`fi10_pointer.rs:487`, left 3, right 2; S4).")
f["MOREDECISIONS"] = (P / "moredecisions.md").read_text().rstrip("\n")
f["TITEMS"] = (
    "the chapter's passages that quote a text §12 changes, each now as the GREEN `mr` prints it (nine passages, ten blocks): \"If a seat's key is in doubt\" step 3 "
    "(item 6) and the \"For a co-signer\" page (item 5), each a copy of `mr procedure <name>`; `mr create`'s order of a move, step (2) (item 1); the typed-letter "
    "(\"seat map unverified\") prose, the closed heirs' clause (item 2, new: the chapter quoted no form of the line); the coin-type paragraph's lead (item 8); "
    "`mr upgrade`'s KEY at a `00000000` seat (item 7) and its witness remedies for a key from `--keys` (item 9, a new sentence); the NOFP note in *Heir card modes* "
    "(item 12); the AT4 block of \"Later cards (fold J, slice J1)\" (item 4, with r3 I-1's text) and its note. Not quoted by the chapter, so unchanged (the toolkit "
    "author grepped every old text): the orders' step 2 (item 3), AT53 outside the page, AT81 (item 11), the row-paths words (item 10), the `--hot-key` record "
    "text. No flag changes; `docs/manual/tests/cli-subcommands.list` and `ci/doc-flag-lint.test.sh` are unchanged (`mr --help`'s last line did not change).")
f["CLIS"] = "/scratch/cache/w14s1-sec-t-clis/bin"
f["TRUN"] = (P / "step8run.sh").read_text().rstrip("\n")
f["TFILES"] = "docs/manual/src/40-cli-reference/45-mr.md"
f["TCOMMITEXP"] = "the file as `M  docs/manual/src/40-cli-reference/45-mr.md`"
f["TMSG"] = (
    "\"If a seat's key is in doubt\" step 3's NETWORK clause and the \"For a\nco-signer\" page word for word as mr --help and mr procedure print them;\n"
    "the order of a move's step (2); the typed-letter (\"seat map\nunverified\") line's closed-heir clause; create's coin-type lead;\n"
    "upgrade's KEY at a 00000000 seat and its --keys witness remedies; AT4's\n--seeds and passphrase clauses with <FP_SEATS>; the NOFP kit note's\n"
    "re-mint in order. No flag changes.")
g = P / "gate.json"
if g.exists():
    f.update(json.load(open(g)))
json.dump(f, open(P / "fill.json", "w"), indent=1, ensure_ascii=False)
print("mkfill:", len(f), "values")
