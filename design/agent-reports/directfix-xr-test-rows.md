# Direct fix report: rows for six rules no test could fail (mr, test-only)

Branch `fix/xr-test-rows` from origin/master fe4e09b8fb08da7f902b0bb88944c34a12882e0b.
Toolchain: cargo 1.85.0. Logs: /scratch/cache/xr-fix-rows-log/.

## Rows (head result, planted result)
Head: all nine rows pass (`9 tests run: 9 passed`, head3.log). The six-row planted run is
plantA.log; each U-1 plant has its own log (plant_seedrun.log, plant_parentage.log,
plant_uprun.log). Plants were applied as scratch changes and reverted (`git checkout --`
on the two `src` trees; `git status` after shows tests, design and scripts only).

| Row | Where | Plant | Planted result |
|---|---|---|---|
| fi_root_form_words_bad_checksum_refused (s2 I-1) | mr-codec fi2_root.rs, end | root.rs:229 `|| true` | FAIL `assertion failed: root::words_entropy(&bad).is_none()` |
| pr51_tried_child_free_letter_refused (s2 I-2) | mr-codec pr51_build.rs, before `pr51_check_g_by_key_refused` | hotrecord.rs:183 `false &&` | FAIL `called Result::unwrap_err() on an Ok value` |
| m3_eval_first_receivable_kind_past_range_drops_out (s4 M-1) | mr-codec m3_eval.rs, end | P4-plain.diff | FAIL `left: Some(16)` `right: Some(15)` |
| jf8_pr64_6_same_key_other_chain_code_is_refused (s5 I-2) | mr-cli jf8_pr64.rs, after the forged-plates row | I-2-P4-against-chain-code.patch | FAIL exit `Some(0)` where `Some(1)` |
| fj3_member_md1_command_of_a_later_shape_seats_its_own_card_seats (s6 I-1) | mr-cli fj3_member.rs, end | P4-member-md1-order-unmapped.patch | FAIL the printed `md descriptor` command lacks `--seat '@1=<card seat 2 id>'` |
| fj3_member_forspend_recipe_command_runs_as_printed_on_a_chain_run (s6 I-2) | mr-cli fj3_member.rs, end | P3-member-recipe-seatcheck-setid.patch | FAIL the recipe, run as printed, exits 2 "a second value for one seat" |

## s5 U-1 leg (one row per site, key = true public key, chain code 0x42 x 32)
Each plant is that site's single-file hunk of batch2-same_key-pubkey-only.patch
(`git apply --include`), so a pass could not be blamed on another site.
| Site | Row | Head | Planted | Outcome |
|---|---|---|---|---|
| create/seedrun.rs:151 | m13a_create_seed_0x00_same_key_other_chain_code_is_no_language_match (m13a_create_seeds.rs) | pass | FAIL unexpected "re-back up seed 1 as a `0x02` plate" | covered, row kept |
| verify/parentage.rs:68 | pr47_sitting_zero_fp_seat_same_key_other_chain_code_refused (pr45_build.rs) | pass | FAIL left Some(0) right Some(1) | covered, row kept |
| create/uprun.rs:657 | m13b_upgrade_keyed_seat_same_key_other_chain_code_refused (m13b_upgrade_core.rs) | pass | FAIL missing "`@0`: the md1 card carries this seat's xpub, and record 1 is another key ..." | covered, row kept |
No site is shadowed. No row failed at the unmodified head (no defect found).

## TRACE
Nine rows added beside the spec rows they guard (design/TRACE_mr_v0_1.md); the quote check
reports 0 new misses and 0 unparsed. The tables are 8-column (Kind, Phase) where the neighbour
is; the jf8_pr64 row follows its neighbour's 6-column form.

## Decisions I made (not in the brief), for the coordinator
- Homes and names of the two s6 rows: both in fj3_member.rs (it already imports
  fj1_common), named `fj3_member_<what it does>`. The brief gave only s5 I-2's name.
- Names of the three U-1 rows (above), each in the suite that holds the sibling refusal row.
- scripts/trace-runs-rows.txt (not a test, TRACE or FOLLOWUPS file) gained two lines listing
  the s6 rows "printed", because CLAUDE.md requires it of a row about a printed command and CI's
  trace job fails without it. No production code, spec or `.github/` file changed.
- The two s6 tests build their `mr member` call in two helpers (`later_shape_md1`,
  `chain_for_spend`) that run it through `run(&c.0)`: with `Cmd::new("member")` in the test
  body, scripts/trace-runs-check.py read the verb as typed by the test and judged it to run
  nothing printed (reproduced in a scratch copy; the helper form passes: 217 run a printed command).
- No FOLLOWUPS entry covers the U-1 sites (only N-2, a different site, mentions chain code),
  so no `Closed` line was added.

## Gate (final head content; FOLLOWUPS/report commits touch no code)
fmt, clippy (-D warnings, all targets and features), `cargo nextest run --locked --workspace
--all-targets --all-features --no-fail-fast` (4558 run, 4558 passed, 34 skipped), the API
inventory test and check, doc tests, `cargo doc` with `-D warnings`, vendor-freshness and its
test, trace-quote-check (+ its tests), trace-runs-check (+ its tests), and the decide job's
scripts (run-decision test, shared-CI hash check, code-docs check and test, pr-merge-check test)
all exit 0.
Not run locally: test-windows and test-macos (other platforms), regtest (needs a bitcoin
binary; bitcoin.service and ~/.bitcoin untouched), manual-mr (needs the network checkout of the
toolkit; no mr flag or printed text changed, so the manual is unchanged). No mutation gate (no production change).

Counts: Critical 0, Important 0, Minor 0, Nit 0.
