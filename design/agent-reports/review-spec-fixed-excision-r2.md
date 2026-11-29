**⚠ r2: 0C/1I/2M/2N**

# Review r2: spec PR 142 (FIXED excision), fold of r1

Reviewer: round 2, Sonnet. Worktree /scratch/code/shibboleth/mr-fixed-excision-r2,
branch review/fixed-excision-r2, head 0b40287a, r1 head 9295a1e4.
Fold commits: fd5d1110 (I-1), 96bb51fe (I-2), 76cbea6d (I-3), 8d7cd50e
(minors filed), 592369f4 (fold report), 0b40287a (E67 item 10). Fold
author: Sonnet xhigh; 0b40287a: Opus (coordinator).

## The one question

Do the fold commits fix I-1, I-2 and I-3 exactly? I-1 yes. I-3 yes (all
five positions measured). I-2 no: it applies r1's fix text verbatim, and
that text is not closed, so a literal build of Build impact 9 does not
compile (I-1 below). No other fold text introduces a defect.

## Findings

### I-1 [fold, 96bb51fe; Sonnet xhigh applying r1's own fix text verbatim] Build impact 9's keep rule is not closed: followed literally, `m11_member.rs` does not compile

- **Where:** `design/SPEC_refugium_mr1.md` §15 Build impact 9 (L36925-36935 at 0b40287a), the clause "and keeping `crates/mr-cli/tests/advice_runs/mod.rs` (item 8 edits it in place), `all.rs`'s `mod advice_runs;` line and every line the reverse diff would remove that calls `advice_runs::printed_current` or `advice_runs::printed_members` or binds or reads their result".
- **What fails (run).** In a scratch worktree at 0b40287a I applied item 9 literally: reverse-apply `git diff c51d1898^1 c51d1898`, then `git diff 5b9a17bb^1 5b9a17bb`, per file over `crates/mr-cli/tests` and `crates/mr-codec/tests`, leaving out `w14s2_fixed_advice.rs`, `api_parity.rs`, `mr-codec/tests/api.rs`, `advice_runs/mod.rs` and `all.rs`, and converting to context every added line that calls `advice_runs::printed_current` or `printed_members` or names the variable such a call binds (`reruns`, `query`). Every hunk applied (rc 0; 29 added lines kept). Script: `/scratch/code/shibboleth/mr-r2-tools/literal_item9.py`. Then `cargo check --locked -p mr-cli --tests` (own target dir) gave 7 errors; 3 are the `w14s2_fixed_advice` references that items 6 to 8's own edits remove, and 4 are in `crates/mr-cli/tests/m11_member.rs`:
  - `:1238` `cannot find value fx`: in `m11_member_migrate_on_spend_text`, PR 127 added `let fx = Fx::new(OH);` and changed `member_es(&Fx::new(OH), …)` to `member_es(&fx, …)`. The reverse diff restores the inline form and drops `let fx`, but the kept call line reads `seeds(&fx, &[0, 1])`.
  - `:1378` `cannot find value source` and `fx`, `:1379` `cannot find value lock`: in `m11_member_print_migration_deadline`, PR 127 added `let relative`, `let shifted` and a `for (fx, slot, lock) in [(&relative, 0, "older(52560)"), (&shifted, 1, "after(1312560)")] { let source = member_es(fx, 0, slot, &["--for-spend"]); code(&source, 0); … }` loop. The literal rule keeps only the `let reruns = …printed_members(&source, …)` line and the `assert!(reruns…contains(lock))` line, and drops the `for` header, `let source`, `code(&source, 0)` and the loop's closing brace.
  - The literal reading therefore gives uncompilable test code for 2 of the tests whose runs item 9 says stay. The rule covers lines that call, bind or read the result of the helper; it does not cover the lines that define the names the call's arguments use or that enclose it. The implementer must decide which supporting lines to keep, in an artifact whose postcondition is "the 29 pass … `trace-runs-check.py` reports 0 new". Fails closed (compile error), but on every literal build, so it blocks.
  - The r1 report's fix text, which the fold copied exactly, has the same gap; r1 checked the postcondition by deleting the call statements, not by applying the keep rule.
- **Fix (run).** I made the kept code compile in the scratch tree (restored `let fx` in the first test; the `let relative`, `let shifted` and whole `for` loop in the second), applied item 8's deletions of `OLD_ROLLOVER_ITEM`, `expected_rollover_line` and `expected_rollover_text` from `advice_runs/mod.rs`, and dropped the deleted `fixed_advice_cli_parity`: `cargo check --locked -p mr-cli --tests` reports 0 errors and `python3 -I scripts/trace-runs-check.py` reports "616 misses: 0 new, 616 allowlisted; 0 stale allowlist entries". Item 9 wording, to append after "or binds or reads their result":
  ", together with the added lines those lines need to compile: `m11_member_migrate_on_spend_text` keeps `let fx = Fx::new(OH);` and calls `member_es(&fx, …)`; `m11_member_print_migration_deadline` keeps `let relative = Fx::new(OLDER);`, `let shifted = oh(&["keep shift:+1"]);` and the whole `for (fx, slot, lock) in [...] { … }` loop; the reverse diff restores only the expected-text lines of those two tests. After item 9 and items 6 to 8, `cargo check --locked -p mr-cli --tests` reports no error".

## Minors (one line each)

- **M-1 [fold, 76cbea6d]** TRACE `:7760` (`w14s2_wloud_flag_unneeded`, X 26 and RG1 21) and the FOLLOWUPS (14) line: the positions hold only for the test helpers' argument order, which TRACE does not state. Measured: X with the flag after `--heir-card carol=open` (X's TRACE command ends with it; the existing test appends the flag there) is position 28, 26 only with the flag after the roles and before `--heir-card`; RG1 21 is `rg1_run`'s argv (`--network testnet`, `--no-other-cards-on-these-paths` and the tip appended after the flag), while TRACE's RG1 text lists `--network testnet` before `--preset`, which puts the flag after the roles at 23 (hand count). Fails closed (the RED row shows the mismatch at once; the wording "the flag after X's roles" decides X), and it needs an implementer to build the fixture from TRACE's text instead of the `x_run` / `rg1_run` helpers. Fix: in the X cell say "(the flag between X's last `--role` value and `--heir-card`)", in the RG1 cell "(`rg1_run`'s argv: the flag right after the roles, the network and tip flags after it)".
- **M-2 [fold, 0b40287a; Opus, coordinator]** `design/SPEC_ERRATA_mr_v0_1.md:15333` says "Each item's number is §15's item of the same number", which item 10 breaks: §15 has no change item 10 (its Build impact item 10 is the tests item), and E67 item 10 is Build impact 14's. Fix: append to that sentence "(items 1 to 9; item 10 is Build impact 14's)".

## Nits (one line each)

- **N-1 [fold, 96bb51fe]** `SPEC_refugium_mr1.md` item 8: the edited line "and `printed_members` and every call to them stay). The void documents (E67 item 8) stay, among" is 91 columns, the rest of the section wraps at 72; rewrap.
- **N-2 [fold, 76cbea6d]** Build impact 14 (`:36978-36983`) has no run command, unlike items 1 to 13 (the five flag rows and `jf8_d_r8_18_*` do the work); add "the five flag rows pass and `cargo nextest run --locked -E 'test(/r8_18/)'` stays green".

## I-1, I-2, I-3 of r1: status

| r1 | fold commit | result |
|---|---|---|
| I-1 (plan tsv and legs json) | fd5d1110 | Fixed. The 8 rows C025, C057, C058, C068, C070, C077, C079, C097 carry the paragraph text verbatim, targets unchanged; `base_rule` follows the Rule. Re-run on 0b40287a: `inventory.py --require-legs` exit 0 (`paragraphs 104, plan_legs 7, preserved_tests 110, schema 44, tests 22`); `test_inventory.py` Ran 20 tests, OK. §15 item 7's sentence stays true. |
| I-2 (item 8 and 9 deletions) | 96bb51fe | Item 8's parenthesis is right: the deletion of the three FIXED helpers leaves `printed_current` and `printed_members` standing; checked, the helpers' bodies name nothing in `w14s2_fixed_advice`. Item 9's new clause is not closed (I-1 above); with the two tests repaired as above, trace-runs-check reports 0 new. |
| I-3 (one-value hint) | 76cbea6d, 0b40287a | Fixed. See the table. |

## I-3 measured: item 14 applied in a scratch tree

Scratch tree: 0b40287a with `#[arg(long)]` of `accept_creator_cannot_spend` turned into `#[arg(skip)]` in `create.rs` and `upgrade.rs` (stands in for item 1: the flag is no longer in the grammar) and `|| args.get(n)?.starts_with('-')` added to `common.rs:779`'s test (item 14). Own target dir. A scratch test ran the five fixtures through the repo's own helpers (`qsg_args`, `qms_args`, `x_run`, `rg1_run`, `u1_md1`), each with the flag after the roles, and printed the first stderr line:

| row | fixture | exit | first line |
|---|---|---|---|
| `w14s2_create_flag_accept_creator_cannot_spend` | QSG | 2 | `error: unexpected argument at position 24 (not echoed)` (TRACE 24) |
| `w14s2_wloud_flag` | QMS | 2 | position 24 (TRACE 24) |
| `w14s2_wloud_flag_unneeded` | X, flag after the roles | 2 | position 26 (TRACE 26); position 28 with the flag after `--heir-card carol=open` (M-1) |
| `w14s2_wloud_flag_unneeded` | RG1 (`rg1_run`) | 2 | position 21 (TRACE 21) |
| `w14s2_upgrade_flag_accept_creator_cannot_spend`, `w14s2_wloud_upgrade` | U1, flag after the roles | 2 | position 22 (TRACE 22); the existing `u1_upgrade_flag` helper puts the flag mid-argv, position 18, which the row's "after U1's roles" supersedes |

The rest of the stderr is clap's tip "a similar argument exists: '--accept-anchor'" and the usage line (r1 N-2, filed). With item 14 applied, `jf8_d_r8_18_bundle_account_given_several_values_names_the_flag`, `jf8_d_r8_18_seat_check_given_several_values_names_the_flag` and the other `one_value` rows pass (10 of 11); the one failure, `fj3_flag_card_one_value`, is in item 10's re-fixtured list ("c2": its fixture passes the removed flag). No test expects "takes one value" for an unknown flag (grep of `crates/*/tests`: only the two R8-18 rows). The toolkit manual at `origin/master` holds neither "takes one value" nor "unexpected argument at position", so item 12 owes nothing for item 14. `common.rs@5ed5b66f:L779` is the `if !flag.starts_with("--") …` line, and `crates/` is unchanged between 5ed5b66f and 0b40287a.

## Checks that passed

- Gate re-run on 0b40287a by this reviewer: `trace-quote-check.py` (187 rows with a quote the spec does not hold, 189 pieces, 0 new, 0 stale, 0 unparsed); `trace-runs-check.py` (616 misses, 0 new, 0 stale); `inventory.py --require-legs`; `test_inventory.py`.
- `fixed-excision-spec-r1-minors` lists M-1..M-6 and N-1..N-4 as r1 gave them; the cited FOLLOWUPS lines (6507, 6509) and TRACE blank line (`:7914`) are where the entry says. FOLLOWUPS `(14)` matches item 14 and the five rows (positions 24, 24, 26, 21, 22).
- The five flag tests and `w14s2_wloud_upgrade` are all in *Tests that change* (rewritten or re-fixtured).
- Deferred minors in touched text: r1 M-2 (item 9's `crates/*/tests`) was touched by 96bb51fe; re-graded still Minor: `git diff --stat c51d1898^1 c51d1898 -- 'crates/*/tests'` prints nothing (measured again) and the unquoted paths give 10 files, so it fails closed. The others (M-1, M-3 to M-6, N-1 to N-4) are in text the fold did not change.
- E67 item 10's wording matches item 14 and the I-3 behavior; no other §7 text needs to change (the spec never states the hint).

## Fold accounting (C/I/M/N by commit)

| commit | author | C/I/M/N |
|---|---|---|
| fd5d1110 (I-1) | Sonnet xhigh | 0/0/0/0 |
| 96bb51fe (I-2) | Sonnet xhigh | 0/1/0/1 (I-1 and N-1 above; the I is r1's own fix text copied) |
| 76cbea6d (I-3) | Sonnet xhigh | 0/0/1/1 (M-1, N-2) |
| 8d7cd50e (minors filed) | Sonnet xhigh | 0/0/0/0 |
| 592369f4 (fold report) | Sonnet xhigh | 0/0/0/0 |
| 0b40287a (E67 item 10) | Opus (coordinator) | 0/0/1/0 (M-2) |

Design concern (ungraded): item 9's keep rule asks the reader to judge which diff lines to keep; a per-test list of the 20 call sites and the lines each keeps would make the compiler the check instead.

0 C / 1 I / 2 M / 2 N
