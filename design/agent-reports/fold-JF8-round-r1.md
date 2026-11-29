# Fold: JF8 round r1, BRIEF 15 item 1 (printed md/mk commands run without the tools)

Implementer's record. Folds one Important: whole-round review r1 B I-1
(`whole-diff-mr-JF8-round-r1-B.md`) and run-what-you-print review r1 I-1,
I-2, I-3 (`review-jf8-run-what-you-print-r1.md`). Minors and Nits not
touched (owner ruling "stop at 0C/0I"). Base `c7dd43fe`, branch jf8m.

## Shas

- GREEN (test code): `a5fc99e8`
- Docs (TRACE "JF8 round r1 fold", E58 "BRIEF 15 item 1: printed md/mk
  commands run without the tools"): `107d518c`
- This report: the commit that adds this file.

RED was shown in a scratch copy (below), not committed: the RED is the
existing rows passing a mutated printed command when the tools are absent.

## Counts

- Gate (`mr-gate`, captured once, at the GREEN tree): fmt 0, nextest 0
  (3368 tests run: 3368 passed, 31 skipped), doctest 0, clippy 0, rustdoc
  0, vendor 0.
- No-tools full run (`MR_TEST_MD_BIN=/nonexistent/md
  MR_TEST_MK_BIN=/nonexistent/mk cargo nextest run --locked --workspace
  --all-targets --all-features --no-fail-fast`): 3368 tests run: 3368
  passed, 31 skipped.
- `jf8_` rows with md 0.20.3 and mk 0.13.0 present: 210/210 (every
  in-process run agrees with the real tool).
- `MR_REQUIRE_TOOLS=1` with no tools: 16 `jf8_` rows fail ("… is required
  (MR_REQUIRE_TOOLS) but /nonexistent/… is not a file"), as intended.
- Core rows (`scripts/regtest-spend/run.sh`, bitcoind 31.1): 31 passed, 0
  failed.
- TRACE: JF8 216 to 218, Total 2,688 to 2,690 (P 1,084 to 1,086); phase
  rows and Total re-summed by script; all 218 `jf8_` fns in
  `crates/*/tests/jf8_*.rs` are TRACE rows.
- Run-what-you-print count corrected in E58: 29 "already run" was 28 run +
  1 env-dependent (line 41); now 29 run with or without the tools.

## Skip sites found and fixed

1. `crates/mr-cli/tests/jf8_pr64.rs` `run_md` returned `None` without
   md-cli; callers at the `jf8_pr64_8_plates_for_every_seat_…_and_md_runs_it`
   and `jf8_pr64_8_a_fully_keyed_card_…_and_md_runs_it` rows printed "no
   md-cli binary: … not run" and passed. Now `run_md(cmd) -> (i32, String)`
   always runs `md_in_process` and, where md-cli is present, runs it too
   and asserts agreement (same stdout, or both refuse).
2. `crates/mr-cli/tests/jf8_runprint.rs` `jf8_rp_c8_…` the same `None`
   arm. Now the same `run_md`.
3. `crates/mr-cli/tests/jf8_b_advice.rs` `follow` / `mint_in_process`:
   minted from four flags, ignored any other word. Replaced by
   `mk_in_process`, which parses the whole argv (split by
   `jf8_pr64::sh_words`) at mk-cli 0.13.0's behaviour and errors on an
   unknown flag, `--x=v`, a missing value, a repeated flag or an extra word;
   `follow` runs mk-cli too where present and asserts agreement. Reaches
   `jf8_rp_b4a`, `jf8_rp_d8_the_record_offers…`,
   `jf8_pr64_9_printed_commands_followed_literally_pass_verify` and every
   other `follow` caller.
4. `tool_bin` (shared by md and mk): with `MR_REQUIRE_TOOLS` set, a missing
   binary panics.

md-codec reproduced md-cli 0.20.3's output for every printed command the
rows run (agreement asserted with md-cli present). Not modelled by
`md_in_process`, so not refused by it: N1's repeated-placeholder door check
and the auto-partition of colliding mk1 groups (a `#k` ordinal is refused
as unmodelled). No CI file was edited.

New rows: `jf8_pr64_8_a_changed_md_command_is_refused_with_or_without_md`,
`jf8_pr64_9_a_changed_mk_command_is_refused_with_or_without_mk` (each
mutated command refused in-process and, where the tool is present, by the
tool).

## Mutation proofs (scratch copy, own CARGO_TARGET_DIR, removed)

Mutations at `c7dd43fe`: (md-1) ` --bogus` before `--network` in the plain
`md descriptor` line (`member.rs:686`); (md-2) `--seat '{d}0'` (six-digit
id) in the `--from-mk1` line (`member.rs:779`); (mk) ` --bogus` appended to
the bag-step route (`kits.rs:2567`).

- RED, old tests, tools present: FAIL `jf8_pr64_8_a_fully_keyed_card_…`,
  `jf8_pr64_8_plates_for_every_seat_…`, `jf8_rp_c8_…`, `jf8_rp_b4a_…` (and
  the text row `jf8_pr63_4a_…`): 203/208 passed.
- RED, old tests, no tools: only `jf8_pr63_4a_…` (text) fails; the four run
  rows PASS (the false PASS): 207/208 passed.
- GREEN tests, same mutations, no tools: FAIL `jf8_pr64_8_a_fully_keyed_card_…`
  (rc 1, md-1), `jf8_pr64_8_plates_for_every_seat_…` (rc 1, md-2),
  `jf8_rp_c8_…` (md-2), `jf8_rp_b4a_…` ("`--bogus` is not modelled", mk),
  the new md row, and `jf8_pr63_4a_…`: 204/210 passed.

## Sibling list

Grepped every file in `crates/*/tests` for `not run` / `in-process only`
`eprintln!`, `is_file`/`exists`, `env::var`/`var_os`, early `return`.

- Changed: the three `run_md` sites (`jf8_pr64.rs` ×2, `jf8_runprint.rs`)
  and `jf8_b_advice::follow`.
- Ruled out: `m11_fold.rs` `/dev/full` and `/bin/sh` probes (platform
  probes, no printed tool command); `jf_items.rs`/`jf2_items.rs` shell lists
  (the printed line always runs under `sh`; fish/zsh required in CI via
  `MR_REQUIRE_SHELLS`); `MR_GS_BASELINE_BIN`, `MR_PE_BASELINE_BIN`,
  `MR_R5_BASELINE_BIN`, `MR_PR39_DUMP` (opt-in regeneration/dump modes);
  `jf_items.rs` `MR_JF_TEST_BIND_SOCKET` (child-process mode);
  `m14_regtest.rs` (`#[ignore]`, run by the Core script); the remaining
  `exists`/`is_file` calls (assertions or fixture setup).

Items 2-8 of BRIEF 15 not built, filed as FOLLOWUPS per the 2026-10-06 21:25 ruling.
