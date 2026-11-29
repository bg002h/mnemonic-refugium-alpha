# FIX: sec-seeds-from-file (mr reads `--seeds` from a file; rw's Minted `--seeds` legend)

Author: Claude Opus 5.5 (claude-opus-5-5), 2026-11-23. Class: secret handling (no funds path). Track: small
fix (no new flag, type, command or public API; mr: no spec or printed-text change; rw: one holder text and the
spec sentence that quotes it). Unit: security sweep `seeds-from-file` (coordinator
`reports/security-sweep/grade/routing.md:38`; graded in `agent-reports/grade-security-sweep-rw-misc.md` row 23,
`rw-mr-seeds-legend-on-argv`, I, secret). Bases: mnemonic-refugium origin/master 9956e5923 (step M);
refugium-wallet origin/main 3400a779335e11d21b481aec482aa468bb6f432c (step R). Every line number below is at
its repo's base. Gate: `scripts/seeds-from-file-fix-gate.sh` (committed with this document; its header says
what it does not cover).

Two steps, two PRs, in either order (step R does not need step M: rw's mr-codec pin already holds E92):

- **Step M** (mnemonic-refugium): one pin row that proves `--seeds -` reads the seeds from a file.
- **Step R** (refugium-wallet): the Minted `--seeds` legend line says where the seed is given.

## 1. Rows this closes

| Row | Grade | What this FIX does |
|---|---|---|
| sweep `rw-mr-seeds-legend-on-argv` (grade rw-misc row 23) | I | step R rewords the legend; step M's pin row and step R's pin row show the premise ("mr has no seeds-from-file input", kit notes print seeds on argv) no longer holds at either base |
| secret-criticals `k-seeds-argv` (refugium-wallet, I, open) | I | closes it: its cause, rw's pin 7fc61f6a predating mr#213, is gone (the pin is 2c67cebf, which holds mr#213's merge 312a80d5c); step R's pin row `create_step4_minted_seeds_on_prompt` is the proof |
| mr FOLLOWUPS `mr-create-seeds-from-file` (design/FOLLOWUPS.md:5203-5209, MANDATORY) | - | its "What" accepts "stdin redirected from a file"; E92 (mr#213) gave every seed-taking verb `--seeds -`, read to an empty line or the end of input; step M pins the file case. Closing it is STOP-1 below (Brian's word) |
| rw FOLLOWUPS create M-2 (design/FOLLOWUPS.md:244) | M | closes it with step R |

secret-criticals `mr-seeds-on-argv` (row 30) is already CLOSED (mr#213 312a80d5 + toolkit#176 50376fa0).

## 2. State at the bases (machine-checked)

- `git merge-base --is-ancestor 312a80d5c 371cb946` and `... 312a80d5c 2c67cebf` both succeed: the grade's head
  (371cb946) and rw's mr-codec pin (Cargo.toml:45, `rev = "2c67cebf..."`) both hold E92.
- mr: `crates/mr-cli/src/common.rs:1023-1031` `seeds_check` refuses every `--seeds` value but one `-` (exit 2);
  `:1035-1059` `ask_seeds` reads stdin through `ask_until_empty` (`:868-896`), which stops at an empty line or at
  end of input (`n == 0`) and has no terminal check on the read. A file on stdin therefore works today (step M's
  pin row passes on the base, section 3).
- mr-codec at 2c67cebf prints every seed-taking command with `--seeds -` (e.g. `app/create.rs:5122`,
  `app/export.rs:2243-2249`, `chain_text.rs:1356`), its placeholder named "(at its seeds prompt, ...)".
- rw: `crates/refugium-view/src/mr_panel.rs:200-202`, the Minted legend line, says "a check each holder runs with
  `mr` and their own seed on their own offline computer": it does not name argv, and it does not name the prompt.
  The spec sentence quoting it is `design/SPEC_ui_refugium_wallet.md:1515-1519` (it still says "Refugium does not
  run it"; D24-E36 owes prose quoting the old words an update, which this FIX does for this sentence).

## 3. Step M (mnemonic-refugium): pin `--seeds -` from a file

No production code, spec text, printed text, flag or exit code changes. No toolkit-manual lockstep (no `mr` or
`md-cli` text or flag changes). One test and one TRACE row.

**Test** (append to `crates/mr-cli/tests/fix_seeds_argv.rs`, after `fix_seeds_create_order`): row
`fix_seeds_stdin_from_file`. Fixture: `fx_seeds()` (the OH fixture's two owner seeds). It writes the seeds, one
per line (`sd` with its commas replaced by line ends), and one final line end, NO empty line, to `seeds.txt` in a
fresh directory under `std::env::temp_dir()` named with the process id; runs `mr` (`CARGO_BIN_EXE_mr`) with
`read_args("verify", &fx, &["-"])` and stdin the opened file (`Stdio::from(File)`, not a pipe); removes the file
and the directory; then asserts:

- exit code 0;
- stdout holds "seed 1 → seat @0", "seed 2 → seat @1" and "verify: passed";
- stderr holds the prompt "seeds: type each seed's words or its ms1 plate, one seed per line, seed 1 first, then
  an empty line to end:";
- stdout and stderr together do not hold the first seed word.

**TRACE row** (`design/TRACE_mr_v0_1.md`, section "FIX seeds argv (errata E92)", after the
`fix_seeds_create_order` row at :14719), exactly:

| §5c | L17201 | "which asks for them on stdin" | `verify --seeds -` with stdin a file (not a pipe or a terminal) holding the seeds one per line and no empty line: exit 0, "seed 1 → seat @0", "seed 2 → seat @1", "verify: passed", the seeds prompt on stderr, no seed word in the output | O | E92 | fix_seeds_stdin_from_file | GREEN |

(The quote occurs at SPEC_refugium_mr1.md:17201; `scripts/trace-quote-check.py` passes with the row added.)

**Not RED: a pin.** The row passes on the base: E92 already reads a file. Run on the base with the test added
(command, then output):

    cargo nextest run --locked -p mr-cli --test cli_tests --build-jobs 4 -j 4 -E 'test(/fix_seeds_stdin/)'
        PASS [   0.078s] (1/3) mr-cli::cli_tests fix_seeds_argv::fix_seeds_stdin_from_file
        PASS [   0.099s] (2/3) mr-cli::cli_tests fix_seeds_argv::fix_seeds_stdin_none_given
        PASS [   0.157s] (3/3) mr-cli::cli_tests fix_seeds_argv::fix_seeds_stdin_one_per_line
     Summary [   0.163s] 3 tests run: 3 passed, 3499 skipped

**The wrong implementation it catches** (and no existing row does): a seeds prompt that refuses a regular file
on stdin (e.g. a "no seed files" guard). Mutant run: `ask_seeds` given, after its `none` closure,
`if std::fs::metadata("/proc/self/fd/0").map(|m| m.is_file()).unwrap_or(false) { return Err(none()); }`;
filter `test(/fix_seeds_/)`:

        FAIL [   0.053s] (1/5) mr-cli::cli_tests fix_seeds_argv::fix_seeds_stdin_from_file
    thread 'fix_seeds_argv::fix_seeds_stdin_from_file' panicked at crates/mr-cli/tests/fix_seeds_argv.rs:165:5:
      left: 1
     right: 0
        PASS [   0.075s] (2/5) mr-cli::cli_tests fix_seeds_argv::fix_seeds_stdin_none_given
        PASS [   0.068s] (3/5) mr-cli::cli_tests fix_seeds_argv::fix_seeds_stdin_one_per_line
        PASS [   0.169s] (4/5) mr-cli::cli_tests fix_seeds_argv::fix_seeds_argv_value_refused
        PASS [   0.737s] (5/5) mr-cli::cli_tests fix_seeds_argv::fix_seeds_create_order
     Summary [   0.738s] 5 tests run: 4 passed, 1 failed, 3497 skipped

Tests that change in step M: none (one added).

## 4. Step R (refugium-wallet): the Minted `--seeds` legend names the prompt

**Text delta.** `crates/refugium-view/src/mr_panel.rs:201`, the `("--seeds", LegendContext::Minted)` line, from

> `--seeds` (in the kit notes): a check each holder runs with `mr` and their own seed on their own offline computer. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit.

to (W-SFF-1 below)

> `--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline computer, typing their own seed at its seeds prompt (`--seeds -`), never on the command line. Refugium Wallet does not run it and cannot (D13). It must pass before the first deposit.

(Both include the leading and trailing backticks around `--seeds` exactly as the code literal has them.) The
Restore and Default/Create `--seeds` lines (:203-208) and the placeholder legend (`create/texts.rs:636-648`,
"typed only on their own offline computer") are unchanged. No exit code, flag or other text changes; no
toolkit-manual lockstep (rw text, not `mr`/`md-cli`).

**Spec delta** (`design/SPEC_ui_refugium_wallet.md`):

1. :1515-1518, the Minted sentence, becomes (line breaks as the builder wraps them; the gate folds whitespace):
   On create's Minted state (§8.3 step 4) the legend line for `--seeds` reads instead [D24-E39]: "<the new text
   above, verbatim>" There, and only there, ... (the rest of the paragraph unchanged).
2. :290, "D24-E1 to D24-E38 are its only changes" becomes "D24-E1 to D24-E39 are its only changes".
3. After :982 (the D24-E38 note), one new note line, exactly:

> **Minted `--seeds` legend: erratum D24-E39** (security sweep 2026-11-23, unit seeds-from-file; coordinator `reports/security-sweep/grade/routing.md` row `seeds-from-file`; mr errata E92). D24-E39 (§4.1.1, create's Minted state): the Minted legend line for `--seeds` says each holder types their own seed at the seeds prompt of `--seeds -`, never on the command line. Why: since E92 mr takes seeds only at that prompt, and the line named no place to give a seed.

**Tests that change** (the old literal replaced by the new, nothing else):

| File:line | Row | Change |
|---|---|---|
| crates/refugium-view/tests/mr_panel.rs:261 | `legend_minted_seeds_variant` | `minted` literal |
| crates/refugium-view/tests/mr_panel.rs:316 | `legend_minted_lines` | the Minted `--seeds` element |
| crates/refugium-view/tests/create_round.rs:4303 | `create_step4_minted_seeds_legend` | the `contains` literal |

**New row** (append to `crates/refugium-view/tests/create_round.rs`): `create_step4_minted_seeds_on_prompt`. Same
setup as `create_step4_minted_seeds_legend` (`connected(100)`, `Recorder::default()`, `example()`, `mint`); with
`all = m.minted().unwrap().panel.copy_all()`, asserts `all` contains " --seeds -" and does not contain
`--seeds "`. A pin (passes on the base): it proves the panel the legend sits under shows mr's prompt form, the
premise of the new text, and fails if a pin bump or fixture ever brings back seeds on argv.

**RED** (run on the base with the three literals changed and the new row added; filter
`-E 'test(=legend_minted_seeds_variant) | test(=legend_minted_lines) | test(=create_step4_minted_seeds_legend) | test(=create_step4_minted_seeds_on_prompt)'`,
`nix develop .# -c cargo nextest run --locked -p refugium-view --build-jobs 4 -j 4 --no-fail-fast`, under
`env -u DISPLAY -u WAYLAND_DISPLAY` with /scratch/cache/fakebin first in PATH):

        FAIL [   0.021s] (1/4) refugium-view::mr_panel legend_minted_seeds_variant
        FAIL [   0.022s] (2/4) refugium-view::mr_panel legend_minted_lines
        FAIL [   0.207s] (3/4) refugium-view::create_round create_step4_minted_seeds_legend
        PASS [   0.272s] (4/4) refugium-view::create_round create_step4_minted_seeds_on_prompt
     Summary [   0.277s] 4 tests run: 1 passed, 3 failed, 1135 skipped

with, e.g., `legend_minted_seeds_variant` panicking at tests/mr_panel.rs:265:5, "assertion `left == right`
failed: the --keys and --seeds lines read Create's Minted texts", left holding "...a check each holder runs with
`mr` and their own seed on their own offline computer...", right "...a check each holder runs with `mr` on their
own offline computer, typing their own seed at its seeds prompt (...".

**GREEN** (mr_panel.rs:201 changed): the same command, "4 tests run: 4 passed".

**WORDING_REVIEW row proposal** (rw has no design/WORDING_REVIEW.md at 3400a779; the coordinator files it):

- **W-SFF-1** (refugium-wallet Create step 4, Minted state, the `--seeds` legend line under "What mr printed";
  spec UI §4.1.1, erratum D24-E39; security sweep unit seeds-from-file; wording decided by the FIX author;
  status: PROPOSED): > `--seeds` (in the kit notes): a check each holder runs with `mr` on their own offline
  computer, typing their own seed at its seeds prompt (`--seeds -`), never on the command line. Refugium Wallet
  does not run it and cannot (D13). It must pass before the first deposit.

## 5. Gate

`scripts/seeds-from-file-fix-gate.sh mr <mnemonic-refugium tree>` and `... rw <refugium-wallet tree>`. On the
unmodified bases (run 2026-11-23):

    FAIL: mr row fix_seeds_stdin_from_file: not exactly 1 passed (see /scratch/cache/seeds-from-file-gate-logs/mr-nextest.log)
    FAIL: TRACE row fix_seeds_stdin_from_file with Gate GREEN: 0, want 1
    seeds-from-file gate (mr): FAIL
    FAIL: old Minted --seeds legend still under crates/
    FAIL: new Minted --seeds legend in mr_panel.rs: 0, want 1
    FAIL: spec lacks the new Minted sentence
    FAIL: spec still holds the old Minted sentence
    FAIL: spec lacks the D24-E39 note
    FAIL: rw rows: not exactly 4 passed (see /scratch/cache/seeds-from-file-gate-logs/rw-nextest.log)
    seeds-from-file gate (rw): FAIL

With sections 3 and 4 applied to scratch copies of the bases (then discarded): "seeds-from-file gate (mr): PASS"
and "seeds-from-file gate (rw): PASS", exit 0 each. The builder also runs every CI job of the repo each step
touches (the gate does not; see its header).

## 6. After the merges (no FOLLOWUPS line in either PR)

Direct pushes, listed verbatim in the author report: the closing lines for `mr-create-seeds-from-file` (only
after STOP-1) and rw create M-2, and two new N lines (mr-codec's `SeedWordsShellSplit` text; rw's pre-E92 test
fixtures). The coordinator closes secret-criticals `k-seeds-argv` and `rw-mr-seeds-legend-on-argv` with step R's
merge sha.

## 7. Open (STOP-1, for Brian; does not block either step)

`mr-create-seeds-from-file` is MANDATORY and "may not be re-parked without Brian's word". This FIX closes it as
satisfied by E92 (`--seeds - < SEEDS_FILE` works and is pinned) and names no file form in any holder text. Options:
(a) close as is: no text names a file (recommended: E92's texts are ruled; a seed file on disk is the residue the
prompt avoids; the item's own "What" accepts stdin redirected from a file); (b) also add one sentence to the
toolkit manual's `mr` `--seeds` entry naming `--seeds - < SEEDS_FILE` (a manual-only change, a new wording row);
(c) a dedicated `--seeds-file PATH` flag (a new flag: full track).
