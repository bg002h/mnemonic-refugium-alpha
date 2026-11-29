# PLAN: W1 phase 0 — `mr create --root-record`, `mr child`'s seed passphrase, the texts a run cannot tell

Slim build plan for `design/SPEC_mr_sitting.md` §14 (phase 0), at spec head 6fd59467b (review loop closed r3,
0 Critical / 0 Important; ruling B47). Step order, RED rows with expected output, a spec-sentence coverage map,
the tests that change, and a gate. The spec decides every text, exit code and expected output; where plan and
spec disagree the plan is the defect. Plan author: Claude Sonnet 5.5 (claude-sonnet-5-5), 2026-11-15.

Status: for review. STOP-1 … STOP-5 are ruled (design/agent-reports/architect-w1-phase0-plan-stops.md, folded 392df9a2c); section 10 records the rulings.

**Class B.** Phase 0 changes funds-path code (`create`'s root-mode run decides which keys a card seats:
the record check replaces T20r/T20c; `mr child` derives the keys a holder loads). The whole-diff review
(`agent-reports/whole-diff-mr-w1-phase0.md`) is mandatory, by a model other than the builder.

## 1. Inputs, base and tools

- Spec: §14 whole, §2.2, §5, §15 (ST-RR-01 … ST-RR-19, ST-C-01, ST-C-03 … ST-C-19), §16/§17 phase-0 cites,
  §18.1/§18.2 phase-0 rows, §19 phase-0 lists, §20 E79/E81/E84-E86, §21 items 1a, 14, 16, 19, 20, §23.
- Rulings B1-B52 (`coordinator/status/brainstorm-seed-utility.md`: B47 :156, B51 :176, B52 :180) bind.
- Code base: mr master 4e927cc7 (the worktree `design/refugium-os` differs from it in `design/` and `scripts/`
  only; `git diff --stat 4e927cc7 HEAD -- crates Cargo.toml Cargo.lock vendor` is empty). The build branch name
  and base are the coordinator's (STOP-4); the gate takes `BUILD=<tree>` and reads spec, plan, coverage map and
  FOLLOWUPS from the checkout that holds it.
- Toolchain: `$HOME/.cargo/bin` first in PATH; `cargo --version` = 1.85.0 (`rust-toolchain.toml`); always
  `--locked`; `cargo nextest run --locked`, never `--release`; `CARGO_TARGET_DIR` and the worktree under
  `/scratch`, never `/tmp`. Capture each gate run once to a file and grep it.
- Baseline measured at plan time on 4e927cc7: `cargo nextest run --locked --workspace`: 4712 tests run,
  4712 passed, 34 skipped (98 s with a warm target). The build's full run must show 4712 + the rows below,
  34 skipped, 0 failed (section 8, `--full`).
- Gate: `bash scripts/plan-w1-phase0-gate.sh [--built [--full]]` (section 9). Coverage map:
  `design/PLAN_w1_phase0-coverage.tsv` (184 rows, every quote checked against the spec).
- Existing repo scripts that stay green and are NOT edited: `scripts/trace-quote-check.py`,
  `scripts/trace-runs-check.py` (both read `design/TRACE_mr_v0_1.md` only; they never read the new
  `TRACE_mr_sitting.md`, so the build adds no allowlist or `trace-runs-rows.txt` entry).

## 2. Phases and step order (one implementer, one worktree)

One phase, eleven steps. Every RED commit is tests, test data, the TRACE rows and (C1 only) a compiling
skeleton, never a production behaviour; every GREEN commit makes exactly its RED set pass and leaves the whole
`cli_tests` suite unchanged apart from the tests the step lists. A RED row is run with the printed command and
seen to fail for the stated reason (section 3) before its GREEN commit is written; the failing output goes in
the build report.

**C0.** Preflight, no commit. Read this repo's `CLAUDE.md` and `AGENTS.md`. `bash scripts/plan-w1-phase0-gate.sh`
is PASS on the starting head (plan mode); a FAIL means an input moved: stop and report. Build a baseline `mr`
from 4e927cc7 in a second worktree (`git worktree add /scratch/cache/wt-mr-w1p0-baseline 4e927cc7`, build
`CARGO_TARGET_DIR=/scratch/cache/wt-mr-w1p0-baseline-target cargo build --locked --bin mr` there: its own target directory, never the build's, so no later build of the branch replaces the baseline binary): the legs of `ms_child_pass_unchanged` and `ms_child_pass_no_card` record
its whole stdout, stderr and exit code as literals.

**C1.** RED, codec: `crates/mr-codec/src/sitting/{mod,text,handback}.rs` as a compiling skeleton (the public
items of §2.2: `handback::parse`, `handback::write`, the I2 value type, `FileError` with line and reason; every
body `unimplemented!()`; `pub mod sitting;` in `lib.rs`, `pub mod text;` and `pub mod handback;` in
`sitting/mod.rs`), `crates/mr-codec/tests/sitting.rs` listed in
`crates/mr-codec/tests/all.rs`, rows `ms_rr_handback_reader` and `ms_rr_handback_strict`; `design/TRACE_mr_sitting.md`
created holding these two rows. The skeleton exists so the RED is a panic, not a compile error that reddens every
codec test (section 6). Nothing but `mod.rs`, `text.rs`, `handback.rs` is created under `sitting/`. J1's hand-back bytes are a literal file, `crates/mr-codec/tests/fixtures/j1-lf.handback` (§18.1's J1 hand-back: the §5 lines in grammar order, FX1's walk 2b children B and D on coin 1 and J1's two signet records), its values written out once at C1 from a scratch run of `bip85::grown` on FX1's master and `root_fixtures`' J1 keys (that run's output in the build report); `sitting.rs` reads it with `include_str!("fixtures/j1-lf.handback")`, and `ms_rr_handback_reader`'s expected values are literals in `sitting.rs`, never values `handback::write` made.

**C2.** GREEN, codec: the §4.1 text rules in `text.rs`, I2's parser and writer in `handback.rs` (§5; `write(parse(b)) == b`).
Closes FOLLOWUPS `w1-bi-01a`.

**C3.** RED, `create`: `crates/mr-cli/tests/w1p0_root_record.rs` (listed in `all.rs`), the J1/J3/J3b/J4 hand-back
builders and the J1p fixture in `root_fixtures/mod.rs` (hand-backs written with `handback::write`, §18.1),
the 22 rows of section 3, `fj2_flag_root_first_card_needs_root` rewritten (section 5), TRACE rows appended. `ms_rr_matches_root_run` first asserts `handback::write(<J1's built value>)` equals `include_str!("../../mr-codec/tests/fixtures/j1-lf.handback")`, so the J1 builder and the codec row share one byte source.

**C4.** GREEN, `create` (class B): `--root-record` and its clap group `root_source`, conflicts and requirements (§14.1,
§19), the hand-back read and refusals ST-RR-01 … ST-RR-05 (§14.2), the record roots (§14.3), the run (§14.4), the
record check ST-RR-06 (§14.5), the line table including ST-RR-07 … ST-RR-13 and ST-RR-15 … ST-RR-18 (§14.6), ST-RR-19,
ST-RR-14 help text. `root_mode` (K50) true for either source. K44, K46, K63, K66, K67, K68 and the other shipped
texts are NOT edited (a `--root -` run prints them as before); the record run prints the new texts in their place.
Closes `w1-bi-21`; `Part-of: w1-bi-16` (code part).

**C5.** RED, `mr child`: `crates/mr-cli/tests/w1p0_child_pass.rs` (listed in `all.rs`), the 10 rows of section 3,
`fi3_root_child.rs` `WORDS_END` and `w14s2_cli.rs` L1778/L1785/L1789 changed (section 5), TRACE rows appended.
It needs C4: J1p's card is made by a `--root-record` run.

**C6.** GREEN, `mr child` (class B): ST-C-01 in place of K13 in `error.rs`; the asked letters, ST-C-03 on stderr
read with `ask_secret` (K69), the re-check, ST-C-04 on stdout, the exit codes (§14.9). `Part-of: w1-bi-19` (code part).

**C7.** RED, texts a run cannot tell: `crates/mr-cli/tests/w1p0_stop7_texts.rs` (listed in `all.rs`), the 6 rows, the §19
B49 test list rewritten (section 5), TRACE rows appended.

**C8.** GREEN: ST-C-05 … ST-C-19 in `chain_text.rs` (K75-K77), `kits/refuges.rs` (K78), `root_procedures.in` (K79-K89),
re-wrapped greedily at 76 columns (§14.10). `Part-of: w1-bi-20` (code part). STOP 1 (architect 2026-11-16): the
production texts are commit "C8 WIP"; then one RED commit holds section 5's STOP-1 test changes (RED: the 10 tests
fail with C7's three production files in a scratch copy, the two `fj2_t21` rows at "C8 WIP" itself), then this GREEN
commit (the gate's wrap check, FOLLOWUPS `w1-bi-20` code part).

**C9.** Goldens: none change in phase 0 (§19: no `runs.json` holds AT28, AT29 or the successor line; the K86 line of the
`fj1_base`/`fj2_base` goldens is mapped by their guards, never re-blessed;
ST-C-02 is the sitting phases'). No commit. `--built` fails if the diff holds a `runs.json` or `.snap` file: a golden
that changes is a miss of the §19 list, a STOP, never a re-bless.

**C10.** Toolkit manual lockstep, in the toolkit repo (`/scratch/code/shibboleth/mnemonic-toolkit`, a worktree on a
new branch cut from toolkit master, one commit, never pushed by the build): file
`docs/manual/src/40-cli-reference/45-mr.md` only (`docs/manual/tests/cli-subcommands.list` lists verbs; no verb
changes, so it is untouched). Changes: (a) the `mr create` flag table gains the `--root-record <file>` row with
ST-RR-14 (after the `--root-first-card` row); (b) `--root-first-card`'s row and `--accept-grown-cosigner`'s row say
they need one of `--root` and `--root-record`; (c) the `mr child` section (toolkit 9069ad83 L5345-5397): stdin
sentence gains "then, with a card, one line per letter it asks (below)", the card paragraph a sentence for §14.9
items 2 and 4, the words-end sentence ST-C-01; "`mr child` texts" (L7385) gains ST-C-03 (stderr) and ST-C-04
(stdout); (d) the `45-mr.md` lines listed in §14.10's last paragraph take the new words (ST-C-05 … ST-C-19);
(e) FOLLOWUPS `w1-spec-r1p-m4`: L7311-7313 lists K13 after ST-C-01 becomes ST-C-01, and the root-mode text lists
(L7566, L7693, L7726, L7756, L7760) are NOT edited: as §21 item 16 says (STOP-3 ruled (a)), a new last subsection of "## Root-mode texts", "`create --root-record` texts", appended at the file's end, lists ST-RR-01 … ST-RR-13 and ST-RR-15 … ST-RR-19 once each, a replacing text under the bold name of the shipped text it replaces; (f) the `mr create` synopsis is unchanged (STOP-1 ruled (a): it is clap's `mr create [OPTIONS] [template]`). The toolkit PR's own CI (its `manual` job and the doc-flag-lint mutation self-test) is green on
its head before C11. Locally: `TOOLKIT_DIR=<toolkit worktree> bash scripts/plan-w1-phase0-gate.sh --built` runs CI's
`manual-mr` lint (the toolkit's `lint.sh`, unmodified) against the built `mr`.

**C11.** After the toolkit PR merges (the coordinator merges it; the build does not): `ci/toolkit-manual.rev` set to
that toolkit master commit (one line, 40 hex, on toolkit master's first-parent history). Until then the mr PR is not
offered for merge. Closes `w1-bi-16`, `w1-bi-19`, `w1-bi-20` and `w1-spec-r1p-m4` (their manual and pin parts): one `Closes:` line each in its message, and the four FOLLOWUPS lines read `(resolved C11)`.

**Final.** `bash scripts/plan-w1-phase0-gate.sh --built --full` to a file (once), grep `MISS|RESULT|GATE`; the
whole-diff review follows (class B). Report the matched counts of every printed filter quoted against TRACE.

## 3. Rows (RED first)

Rows are in the spec's §18.2 (columns Covers, Run, Expected: the plan does not restate them) and the plan rows
below; a test function carries the row name exactly. The TRACE file is `design/TRACE_mr_sitting.md`, columns
Row | Covers | Run | Expected, each spec row copied verbatim from §18.2, each plan row and plan leg written
in the same four columns; "the TRACE row's Rule cell" of the template is the Expected cell, and the plan legs of
section 4 are appended to it by the RED commit that writes the test (Covers cell unchanged for spec rows).
TRACE rows: the Rule cell and its plan legs are binding.

Kinds: RED = fails at the RED commit for the stated reason; REG = passes on 4e927cc7 and after (seen passing at
the RED commit, kept to catch the mutant); MIX = a row with several commands, some RED, some passing.

Printed RED commands (each run once per RED commit, output to a file):
C1: `cargo nextest run --locked -p mr-codec -E 'test(/^sitting::ms_rr_/)'` ;
C3: `cargo nextest run --locked -p mr-cli -E 'test(/^w1p0_root_record::/) | test(/(^|::)fj2_flag_root_first_card_needs_root$/)'` ;
C5: `cargo nextest run --locked -p mr-cli -E 'test(/^w1p0_child_pass::/) | test(/^fi3_root_child::/)'` ;
C7: `cargo nextest run --locked -p mr-cli -E 'test(/^w1p0_stop7_texts::/) | test(/^fj2_root::/) | test(/^fj2_t21::/) | test(/^fj1_guard::/) | test(/^w14s1_cli::/) | test(/^w14s2_cli::/) | test(/^fi10_pointer::/)'`.
At C3, C5, C7 every failure must be a row of the printed set or a test of §5's list for that step; any other
failure is a STOP (never edit the test to pass).

"unknown flag" below means clap's `error: unexpected argument '--root-record' found`, exit 2, which the row's
own assertion (exit code or text) rejects.

<!-- rows:begin -->
| Row | Kind | File | RED failure (stated reason) | Wrong implementation it catches |
|---|---|---|---|---|
| `ms_rr_handback_reader` | RED | sitting.rs | `parse` panics `not implemented` | a parser that accepts `refugium-handback 2`; a writer that reorders blocks or normalises, so `write(parse(b)) != b` |
| `ms_rr_handback_strict` | RED (plan row) | sitting.rs | `parse` panics `not implemented` | a reader that accepts a tab, a BOM, a missing final LF, an unknown or repeated key, a block out of order, a line out of grammar order in its block; ST-FILE-09 returning Ok; a `record` or `hot-key` xpub of the other network's kind accepted |
| `ms_rr_matches_root_run` | RED | w1p0_root_record.rs | unknown flag: record run exits 2, expected 0 | a record run that still prints a K30 prompt, K51 line, an ms1 plate line or K41 for `verified yes`; a K44/K46/K63/K66/K67/K68 edited globally (breaks the `--root -` side of the same row); a card whose seat fingerprints differ |
| `ms_rr_matches_root_run_seven` | RED | w1p0_root_record.rs | unknown flag | an implementation hard-wired to J1's two letters (seven seats, letters B,C,D,E,F,G,H) |
| `ms_rr_grown_passphrase_minted` | RED | w1p0_root_record.rs | unknown flag | a record run that derives the child's fingerprint with no passphrase (card declares the bare child), prints `no passphrase` kit lines, or leaves a shipped K63/K66/K67/K68 text in place; `own-pass-D` echoed anywhere |
| `ms_rr_root_dash_refuses_grown_passphrase` | REG | w1p0_root_record.rs | none: T20c for seat @1 on 4e927cc7 and after | the record check wired into the `--root -` path, loosening T20c/T20r |
| `ms_rr_flag_conflicts` | RED | w1p0_root_record.rs | unknown flag: exit 2 matches, the stderr assertion (conflict text naming `--root-record <file>`) fails | a missing `conflicts_with` for `root`, `addendum_to` or `supersedes`; a repeatable flag |
| `ms_rr_needs_first_card` | RED | w1p0_root_record.rs | unknown flag text, not AT23 | AT23 with a constant root count; AT23 raised after the file read |
| `ms_rr_group_requirement` | RED | w1p0_root_record.rs | clap names `--root <->` alone | the group missing `--root-record`, or `--accept-grown-cosigner` left `requires = "root"` |
| `ms_rr_label_set_id` | MIX | w1p0_root_record.rs | first command: unknown flag (expected exit 0 with T24 once); second command passes today (Q31 text) | T24 printed twice or never; the label accepted with no source |
| `ms_rr_file_refusals` | RED | w1p0_root_record.rs | unknown flag | version or network test before the read; wrong text for ST-RR-01 … ST-RR-04; a `network main` hand-back with tpub records refused as ST-RR-03, not ST-RR-02 |
| `ms_rr_record_holds_together` | RED | w1p0_root_record.rs | unknown flag | wrong item priority on the tie case; the wrong line named; `letters none` not excepted |
| `ms_rr_reads_only_its_fields` | RED | w1p0_root_record.rs | unknown flag | an implementation that reads `networked`, `plan-id`, a `person` or a key's `verified` and changes its output |
| `ms_rr_record_check` | RED | w1p0_root_record.rs | unknown flag | a check on the fingerprint only (case b passes), on the path only, or skipped when the record line is missing (case c) |
| `ms_rr_has_no_key_tail` | RED | w1p0_root_record.rs | unknown flag | K47's shipped tail left in place; the second ST-RR-11 form used for key D |
| `ms_rr_root_not_verified` | RED | w1p0_root_record.rs | unknown flag | K41 printed for `verified no`; ST-RR-07 in only one of the two places |
| `ms_rr_hot_record_route` | RED | w1p0_root_record.rs | unknown flag | the hot record route refused by ST-RR-19; an `engrave this ms1 string` line printed |
| `ms_rr_hot_search_refused` | RED | w1p0_root_record.rs | unknown flag | hot search proceeding for a record root and minting a child |
| `ms_rr_remint_grown_passphrase` | RED | w1p0_root_record.rs | unknown flag (J1p's card cannot be made) | a re-mint sheet whose `create` carries no `--passphrase <n>=…`, so its card differs from J1p's |
| `ms_rr_usage_checks_as_root_run` | RED (plan row) | w1p0_root_record.rs | unknown flag: exit 2 where `--no-fingerprints` expects exit 1 and T16/T2/passphrase texts expected | a usage check skipped when `--root-record` replaces `--root -` |
| `ms_rr_same_refusals_as_root_run` | RED (plan row) | w1p0_root_record.rs | unknown flag | a warning or refusal that reads the root's mask instead of the `child` lines, or compares the `--seeds` seed without its `--passphrase` |
| `ms_rr_two_roots_in_order` | RED (plan row) | w1p0_root_record.rs | unknown flag | roots read out of order; T24 once instead of per root; ST-RR-07 for the wrong root |
| `ms_rr_letters_none_root` | RED (plan row) | w1p0_root_record.rs | unknown flag | children taken from the mask letters (a `letters none` root gets none) |
| `ms_rr_help_text` | RED (plan row) | w1p0_root_record.rs | `mr create --help` lacks `--root-record` | ST-RR-14 missing from `-h`, or in a flag's place other than under `--root-record` |
| `ms_child_words_end_text` | RED | w1p0_child_pass.rs | stdout/stderr holds K13's text, not ST-C-01 | ST-C-01 put in one print site only (`mr procedure`, kit notes) |
| `ms_child_pass_check_matches` | RED | w1p0_child_pass.rs | no ST-C-03 on stderr; D fails, exit 1 (expected 0) | asking every letter (B too); accepting any answer with no re-check; echoing the passphrase |
| `ms_child_pass_words` | RED | w1p0_child_pass.rs | `no words printed` for D, exit 1 | words printed without ST-C-01; K13 kept |
| `ms_child_pass_empty` | RED | w1p0_child_pass.rs | no ST-C-03 on stderr | an empty answer re-checked (ST-C-04 printed); end of input treated as an error |
| `ms_child_pass_wrong` | RED | w1p0_child_pass.rs | no ST-C-03, no ST-C-04 | ST-C-04 on stderr or before the letter line; a second prompt; the T22 form warning printed |
| `ms_child_pass_default_walk` | MIX | w1p0_child_pass.rs | part (a) passes today; part (b): no ST-C-03 for B and D | asking D in (a) although a seat matched; not asking in (b); T23 text missing in (b) |
| `ms_child_pass_no_card` | RED | w1p0_child_pass.rs | words end is K13, not ST-C-01 (the rest passes today) | asking with no card |
| `ms_child_pass_unchanged` | REG | w1p0_child_pass.rs | none: passes on 4e927cc7 and after | ST-C-03 for a matched letter, or a changed stdout byte |
| `ms_child_pass_both_letters_own` | RED (plan row) | w1p0_child_pass.rs | no ST-C-03 for B or D; exit 1 | asking D before B; T23's "made no seat" printed after a re-check matched B |
| `ms_child_pass_two_seats_one_differs` | RED (plan row) | w1p0_child_pass.rs | no ST-C-03 for D | checking only the first seat; ST-C-04 naming a seat that did not fail |
| `ms_stop7_at29_text` | RED | w1p0_stop7_texts.rs | AT29 still holds `at this sitting with no passphrase` | the change made in a `--root-record` run only |
| `ms_stop7_at28_text` | RED | w1p0_stop7_texts.rs | AT28 still holds `export it again with none` | only one of ST-C-06's two spans changed; the one-root form losing `AT28_ONE_ROOT` |
| `ms_stop7_successor_line_text` | RED | w1p0_stop7_texts.rs | K77's text unchanged | the span changed in the kit notes' base form (`G_RS_REHEARSAL_BASE`) too |
| `ms_stop7_refuge_regrow_text` | RED | w1p0_stop7_texts.rs | K78's text unchanged | the `; and … with root <m>'s plate` tail altered |
| `ms_stop7_procedures_text` | RED | w1p0_stop7_texts.rs | pages hold the old spans | a page changed but `mr --help` not (or the reverse); a span applied to a section it does not belong to |
| `ms_stop7_first_card_unchanged` | REG | w1p0_stop7_texts.rs | none: passes on 4e927cc7 and after | K44, K46, K47, K63, K66, K67, K68 or the two `--root -` pages edited |
<!-- rows:end -->

Rows that the plan adds (a plan row covers a spec sentence no §18.2 row covers; each is defined here and
appended to TRACE like a spec row; the coverage map names the sentence):

- `ms_rr_handback_strict` (§4.1, §2.2). Fixtures: J1's hand-back bytes with one change per case. Expected, each a
  `FileError` with the 1-based line of the bad line and the reason text of §15: the eight ST-FILE-01 `<what>`s
  (`not UTF-8`, `a byte-order mark`, `a tab`, `a carriage return`, `a space at the end of the line`, `no line end at
  the end of the file`, `two empty lines in a row`, `an empty line at the end`); line 1 `refugium-handbacks 1` ST-FILE-02;
  an unknown key ST-FILE-04; a repeated `network` ST-FILE-05 (a repeated `child` is NOT an error); a root block
  without `verified` ST-FILE-06 at the block's first line; a block `keys B` ST-FILE-07; a key block before a root
  block ST-FILE-08; key B's `role` and `fingerprint` lines swapped (line 16 `fingerprint`, line 17 `role`): ST-FILE-10 at line 17, reason `role must come before fingerprint in this block`; `network mainnet`: ST-FILE-09 at line 2, reason starting `network mainnet: network is ` and equal to the build's one constant for that key; `child B 0<B's index> <fp>` (a leading zero): ST-FILE-09 at line 10, reason starting `child B 0`; key D's record xpub re-encoded at main's kind: ST-FILE-09 at line 25, reason `<line 25>: ` + RULE_RECORD; `network main` alone: ST-FILE-09 at line 18 (B's tpub record), reason `<line 18>: ` + RULE_RECORD; `network main` with both records at main's kind: parses, network `main`; a hot block whose `hot-key` is main's kind: ST-FILE-09 at that line, reason `hot-key <value>: ` + RULE_HOT_KEY, and the same block at signet's kind parses.
- `ms_rr_usage_checks_as_root_run` (§14.1 bullet 5). J1's `--root-record` command, one change per case:
  without `--seat-map`; with `--no-fingerprints`; with `--passphrase root=x` (a value whose name part is `root`, the form K29's step 1 refuses).
  Expected: stderr and exit code equal those of J1's `--root -` run with the same change (T16's text exit 2; T2's
  text exit 1; the shipped root-passphrase usage text exit 2), no card.
- `ms_rr_same_refusals_as_root_run` (§14.4 rows "the same"). For each scenario the `--root -` run and the
  `--root-record` run are made with the same flags but the root source: two roots sharing a letter; T11m; a letter
  on a co-signer's seat; a letter on an executor's seat; a letter no role lists (the scenarios of
  `fi_create_root_t11m_general_and_no_seat_forms` in `fi6_create_root.rs`, `w14s3_create_no_seat` and `g5_run`
  in `w14s3_cli.rs`); T10 (`fj2_t10_old_root_on_sibling` form); G5, G6,
  G11; the no-seat refusal. Expected: exit equal; stderr equal after §14.6's table is applied; stdout equal likewise.
  The test loops over the scenarios and names the failing scenario in its message. Outside the loop (no `--root -` run seats a grown seed's own passphrase): J1p's `--root-record` command plus D's child words in `--seeds` (J3c OldCInSeeds's form), once with `--passphrase <n>=own-pass-D` (<n> that seed's input position): exit 0, no `--seeds` warning for seed <n>; once without it: exit 1, stderr holding the shipped `--seeds` warning for seed <n>, letter D, root 1 (the bare child's fingerprint is not the `child` line's) and ending `mr: seed <n> (letter D, fp <the bare child D's fingerprint>) derives no seat's key: a wrong seed or a wrong passphrase? drop it or fix it`; then, with the J1 hand-back (not J1p) and another seed's words (J3c OldCInSeeds's form) at letter D: exit 1, the same `--seeds` warning, ending `mr: seed <n> (letter D, fp <that seed's fingerprint>) derives no seat's key: ...` (the `--root -` run's `two different seeds` line does not occur in a record run: §14.4, K36 not done); `own-pass-D` in no output. Not runnable before C4.
- `ms_rr_two_roots_in_order` (§14.3, §14.4 T24, §14.6). J3b as a record run (two roots) with `--root-label-set-id`;
  and the same hand-back with root 2 `verified no`. Expected: exit 0; T24's warning twice, root 1's then root 2's;
  ST-RR-07 for root 2 only, in the closing checklist and the kit notes; no K41 anywhere.
- `ms_rr_letters_none_root` (§14.2 item 2, §14.3). J1's hand-back with root 1 `letters none` and both `child` lines
  kept. Expected: exit 0; stdout holds `root 1 makes seats @0 and @1`; no ST-RR-05; with key D's record `@1` changed,
  ST-RR-06 for seat @1 (the record check runs for a `letters none` root's children).
- `ms_rr_help_text` (§14.1 last bullet, ST-RR-14). `mr create --help` and `mr create -h`. Expected: exit 0; ST-RR-14's
  text once, directly under `--root-record <file>` (the `fj2_at24_help_text` shape: whitespace-squeezed).
- `ms_child_pass_both_letters_own` (§14.9 items 2, 3, 5). J1pp: J1's hand-back with BOTH grown seeds given their own
  passphrases (`own-pass-B`, `own-pass-D`) and `--keys` of both, as J1p is made. `mr child --check --network signet
  <J1pp's card>` with the child stdin, then (i) `own-pass-B`, `own-pass-D`; (ii) `own-pass-B`, `own-pass-X`.
  Expected: stderr holds ST-C-03 for B then ST-C-03 for D, once each; (i) exit 0, both letters matched, no ST-C-04;
  (ii) exit 0 (the shipped default-walk rule: B matched after its re-check; D's failing letter leaves the exit code unchanged, as in ms_child_pass_default_walk (a) and w14s3_child_exit_rule); stdout holds D's K70 line `letter D: not grown from this plate (an independent seed, or one grown from another parent): no words printed`, then ST-C-04 for D and seat @1 as the next line; no ST-C-04 for B; `letter B: matched`; and no T23 "this root made no seat of this card" (B matched after its re-check).
- `ms_child_pass_two_seats_one_differs` (§14.9 item 4, "every checked seat" and "the first seat of `<L>` that fails").
  A card with two seats of letter D from one root: the first seat holds D's key with `own-pass-D`, the second a key of
  another seed; the build makes it by the route its fixtures already have (a `create` run with `--keys` and `--seeds`,
  the J3c/J8 `own_seed` form of `root_fixtures`). `mr child --check --letters D <that card>` with the child stdin then
  `own-pass-D`. Expected: ST-C-03 for D once; exit 1; D stays failed (no `letter D: matched`); ST-C-04 for D directly
  after D's letter line; `own-pass-D` in no output; with `@<a>` < `@<b>` the first and second D seats: D's letter line is `letter D (seat @<a>): not a child of this root as read: no words printed`, the next stdout line is exactly `letter D (seat @<b>): not a child of this root with the passphrase typed for seed D either; a mistyped passphrase gives another fingerprint: run again and type it`, and no line is ST-C-04 with `@<a>`. Second case, the two seats' keys swapped (@<a> another seed's key, @<b> D's own-pass key): the same, ST-C-04 naming `@<a>` (kills "the seat after the letter line's"). Third case, a letter with a matching seat (item 2(a) violated): w14s3_child_exit_rule's mixed card, built in `w1p0_child_pass.rs` the same way (that test's `create` arguments: template J2, `--seat-map B,D,D`, keys @0 B, @1 and @2 D, `--same-seed`; then seat @2's fingerprint rewritten to `01020304` by a local copy of `with_fps`, the `mr_codec::chunked` round trip of w14s3_cli.rs:825-830, since w14s3's helpers are private and `w14s3_cli.rs` is not in the gate's allow-list), `mr child --check --network signet --letters D <that card>` with that test's root stdin (ROOT1's words, an empty line, two empty lines, as its `root_stdin` writes it) then `own-pass-D`: exit 1; no ST-C-03 on stderr; stdout holds `letter D (seat @2): not a child of this root as read: no words printed` and no ST-C-04; whole stdout and stderr equal the C0 baseline binary's for the same command and stdin. If no
  `create` run can make this card the build STOPs; the row is not dropped.

## 4. Plan legs (cases the spec decides on a sentence a TRACE row covers, that the row's Rule cell does not pin)

Each leg is appended to its row's Expected cell by the RED commit that writes the test; its state is stated at the RED.

1. `ms_rr_needs_first_card` leg 1 (§14.1 "its root count the hand-back's number of `root` blocks"): J3b's record
   command without `--root-first-card`. Expected: AT23 with root count 2, verbatim, exit 2. RED at C3 (unknown flag).
   Mutant: AT23 with a constant 1.
2. `ms_rr_file_refusals` leg 1 (§14.2 "read once, at the start of K29's step 1, before AT23"): a missing path with no
   `--root-first-card`. Expected: ST-RR-01, exit 1 (not AT23, not exit 2). RED. Mutant: AT23 checked before the read.
   Leg 2 (§14.2 refusal order): a hand-back with `network main` and no `root` block, run on signet. Expected:
   ST-RR-03, exit 1 (not ST-RR-04). RED. Mutant: the root-block test before the network test.
3. `ms_rr_record_holds_together` leg 1 (§14.2 "the first of these in file order of the line named"): J1's hand-back with
   `letters B,D,F` and key D's `fingerprint` changed. Expected: form (a) at the `letters` line, not form (e). RED.
   Mutant: refusals ordered by form, not by line.
4. `ms_rr_record_check` leg 1 (§14.5 "ascending seat order", "first seat that fails"): `--keys` @0 and @1 both wrong.
   Expected: ST-RR-06 for seat @0 only. RED. Mutant: the last failing seat, or both. Leg 2 (§14.5 exclusions): J1's
   hand-back with key D's `record @1` changed and D's child words in `--seeds` (J3c OldCInSeeds's form; `--keys` as J1's), so seat @1's letter is a `--seeds` seed's (K59). Expected: exit 0; no ST-RR-06; no `--seeds` warning (the seed is the child, as on a re-mint). RED. Mutant: no exclusions.
5. `ms_rr_hot_search_refused` leg 1 (§14.4 "refused after the record check"): J4's record command with `--keys` @1 wrong
   and the hot-search flags. Expected: ST-RR-06 for seat @1, not ST-RR-19, exit 1. RED. Mutant: ST-RR-19 first.
6. `ms_child_pass_wrong` leg 1 (§14.9 item 3 "Asked once ... and no warning (T22's forms, ST-PP-06) after it"): the row's
   command with the child stdin then `own-pass-X`, then a further line `own-pass-D`. Expected: stderr holds ST-C-03 for D
   once, no line starting `warning: passphrases are hard to remember over years`; stdout as the row's; exit 1. RED.
   Mutant: a second prompt that would read `own-pass-D` and match.
7. `ms_child_pass_unchanged` leg 1 (§14.9 intro "prints the same bytes ... as on mr master 4e927cc7"): both commands;
   whole stdout, whole stderr and the exit code equal the literals recorded from the C0 baseline binary. State at RED:
   passes (REG). Mutant: any changed byte of a run that asks nothing. `ms_child_pass_no_card` leg 1: the same, the
   baseline's literals with K13's text replaced by ST-C-01. RED (words end only).

## 5. Tests that change (a rule per file)

`CHANGE` lines are machine-checked: the needle is on that line of the file at 4e927cc7.

```text
CHANGE crates/mr-cli/tests/fj2_root.rs 51 --root <->
CHANGE crates/mr-cli/tests/fj2_root.rs 156 before you engrave this card
CHANGE crates/mr-cli/tests/fj2_root.rs 550 before you engrave this card
CHANGE crates/mr-cli/tests/fj2_root.rs 1497 before you engrave this card
CHANGE crates/mr-cli/tests/w14s1_cli.rs 1385 before you engrave this card
CHANGE crates/mr-cli/tests/w14s1_cli.rs 1407 rehearse yearly
CHANGE crates/mr-cli/tests/fj2_t21.rs 88 is root-made and on no signer of yours
CHANGE crates/mr-cli/tests/fj1_guard.rs 206 rehearse yearly
CHANGE crates/mr-cli/tests/w14s2_cli.rs 1685 has no seat of creator
CHANGE crates/mr-cli/tests/w14s2_cli.rs 2020 has no seat of creator
CHANGE crates/mr-cli/tests/w14s2_cli.rs 2242 has no seat of creator
CHANGE crates/mr-cli/tests/fi10_pointer.rs 395 ROOT_PROCEDURES
CHANGE crates/mr-cli/tests/fi3_root_child.rs 67 these words carry no passphrase
CHANGE crates/mr-cli/tests/w14s2_cli.rs 1778 these words carry no passphrase
CHANGE crates/mr-cli/tests/w14s2_cli.rs 1785 these words carry no passphrase
CHANGE crates/mr-cli/tests/w14s2_cli.rs 1789 these words carry no passphrase
CHANGE crates/mr-cli/tests/fj1_guard.rs 246 const G_ROOT_RUNS
CHANGE crates/mr-cli/tests/fj2_guard.rs 158 g_once(&hl, &to
CHANGE crates/mr-cli/tests/fj3_kits.rs 592 k_sha(&g_unstage1(
CHANGE crates/mr-cli/tests/fj3_pages.rs 603 p_spec_5c_body("Restoring from the root plate"
CHANGE crates/mr-cli/tests/fh_items.rs 539 let want = block.join
CHANGE crates/mr-cli/tests/fi10_pointer.rs 313 let block = spec_block();
CHANGE crates/mr-cli/tests/fi10_pointer.rs 1099 let want = section(8);
CHANGE crates/mr-cli/tests/w14s1_cli.rs 723 (none if it has none).
CHANGE crates/mr-cli/tests/fj2_common/mod.rs 1439 backticked(&line, "mr child")
CHANGE ci/code-docs-exempt.txt 57 mr-output-sink-ro-fix-gate
```

- Rewritten in the RED commit of the step that changes the behaviour, never in a GREEN commit:
  C3: `fj2_root.rs` L51 (`fj2_flag_root_first_card_needs_root`): the held text reads
  `the following required arguments were not provided:\n  <--root <->|--root-record <file>>`, its comment's "naming `--root`"
  reads "naming the root-source group" (RED: old clap text). C5: `fi3_root_child.rs` L67 `WORDS_END` -> ST-C-01 (RED: K13
  printed); `w14s2_cli.rs` L1778, L1785, L1789 also assert `lacks(…, "load these words with the pass")`, ST-C-01's first
  30 bytes (passes at RED: no change of meaning). C7: AT28 text in `fj2_root.rs` L156, L550, L1497 and `w14s1_cli.rs`
  L1385 -> ST-C-06; AT29 in `fj2_t21.rs` L88 -> ST-C-05; `fj1_guard.rs` L206 `g_successor_rehearsal_head` -> ST-C-07;
  `w14s1_cli.rs` L1407 `k_rehearsal` (its own literal of K77, used by `fj2_t21.rs` L339, L478, L560, L636 and `w14s1_cli.rs` L1952) -> ST-C-07;
  `w14s2_cli.rs` L1685 `RG2_WREGROW`, L2020 `regrow`, L2242 `RG1_WREGROW` -> ST-C-08; `fi10_pointer.rs` L395 loop applies
  the spans of ST-C-09 … ST-C-19 to the sections they belong to and compares those sections whitespace-normalised, the
  other sections exactly (RED: the pages hold the old spans). All RED for the old text.
- STOP 1 (architect 2026-11-16; the RED commit after "C8 WIP", C8): ST-C-16 in the creator kit notes' no-`mr` sheet:
  `fj1_guard.rs` gains `G_K86_BASE`, `G_ST_C16_HEAD` and `g_st_c16` (base line -> ST-C-16's two lines, each once) used in
  its `G_ROOT_RUNS` loop and by `fj2_guard.rs` after its pairs; `fj3_kits.rs` gains `g_unstage_c8` (the two lines back to
  K86's, `run/rn` only) in its hash, its L355 `G_RS_REHEARSAL_BASE` unchanged; `w1p0_stop7_texts.rs` gains `c8_body` and
  `c8_block`, used by `fj3_pages.rs` L603, `fh_items.rs` L539, `fi10_pointer.rs` L313 and L1099; `w14s1_cli.rs` L723 ->
  ST-C-17; `fj2_common/mod.rs` L1439 `at28_command` takes the first span beginning `mr child ` (ST-C-06's `mr child`).
- `ci/code-docs-exempt.txt` (whole-diff s1 I-5, not a test): after L57 it gains the hand-run gate pattern's three lines,
  a comment that CI does not run `scripts/plan-w1-phase0-gate.sh` and `^scripts/plan-w1-phase0-gate\.sh$`; with it
  `bash ci/code-docs-check.sh` exits 0.
- Unchanged by construction (the full `cli_tests` run is the check; a failure there is a STOP): `fj3_kits.rs` L355
  `G_RS_REHEARSAL_BASE` (the frozen J3 base: `--built` fails if that line differs from 4e927cc7's); the `mr create --help` tests
  (`fjf_create.rs` L204, `fj1_add.rs` L1990-2008, `fj1_succ.rs` L1446-1456); `fj1_proc.rs`, `fj2_pages.rs`;
  `api_parity.rs`; `fi6_create_root.rs`, `fi7_kits.rs` and the `fj1_base`/`fj2_base` `runs.json` goldens (their
  passphrase line is ST-C-02, FOLLOWUPS `w1-bi-12`, the sitting build's).
- Goldens: none re-blessed (C9). `design/TRACE_mr_v0_1.md` is not edited; `python3 scripts/trace-quote-check.py` passes
  (`--built` runs it).
- New files: `crates/mr-codec/tests/sitting.rs`, `crates/mr-cli/tests/w1p0_root_record.rs`, `w1p0_child_pass.rs`,
  `w1p0_stop7_texts.rs`, each listed in its crate's `tests/all.rs` (`every_test_file_is_listed` passes); and the fixture
  `crates/mr-codec/tests/fixtures/j1-lf.handback` (not a `.rs` file, so `every_test_file_is_listed` skips it).

## 6. Test seams

- A hand-back is built in the test with `handback::write` from FX1/FX2/FX3/FX4's `bip85::grown` indexes and fingerprints,
  the journeys' keys and records (`root_fixtures`: `Journey::create_args`, `keys_for`), never by a `sit` session (none
  exists). `--root-record` is a file in a temp dir; no network, no cookie, nothing outside the temp dir is read. Phase 0
  writes the helper once in `root_fixtures/mod.rs` (shared) and each row builds its variant from it.
- J1p = J1 with D's own passphrase `own-pass-D` in the child fingerprint, key D `fingerprint`, `record @1` and `--keys` @1;
  J1pp = the same for B (`own-pass-B`) too.
- The C1 skeleton is the only production code in a RED commit: it turns a missing module (which fails every codec test at
  compile time) into a panic confined to the two rows.
- C0's baseline `mr` is read-only; nothing in the build links it.
- Terminal echo (§14.9 item 3, "echo off on a terminal") cannot be driven by a piped test: the call to `ask_secret` (K69) is
  a review check (section 7), not a row.

## 7. FOLLOWUPS (`design/FOLLOWUPS.md` :8677-8762)

Owned by the build, closed by a named GREEN commit on the build branch (STOP-4): the commit's message carries `Closes: <id>`
and the commit changes the line's `(owed-to-build)` to `(resolved <step>)`, e.g. `(resolved C2)`; a line closed in parts
(`w1-bi-16`, `-19`, `-20`) is changed by C11 only, each earlier commit of it carrying `Part-of: <id>`; `w1-spec-r1p-m4`
likewise reads `(resolved C11)` from C11. Plan mode passes only while every OWNED line is open (C0); `--built` accepts
either form; the Final `--built --full` requires every OWNED line `(resolved <step>)`:

```text
OWNED w1-bi-01a
OWNED w1-bi-16
OWNED w1-bi-19
OWNED w1-bi-20
OWNED w1-bi-21
```

- `w1-bi-01a` -> C2. `w1-bi-21` -> C4 (ST-RR-19, `ms_rr_hot_search_refused`, `ms_rr_remint_grown_passphrase`, the tie case;
  the `G_RS_REHEARSAL_BASE` sentence is the "unchanged" check of section 5). `w1-bi-16` -> code at C4, manual at C10, pin at C11.
  `w1-bi-19` -> code at C6, manual C10, pin C11. `w1-bi-20` -> code at C8, manual C10, pin C11.
- `w1-spec-r1p-m4` (deferred-minor, owner "W1 phase 0 build (manual lockstep, items 16, 19)") is built, at C10 (e) and C11.
- Checked and NOT owned: `w1-bi-12` (E79's ST-C-02 in K16 and the fi6/fi7/runs.json passphrase line are the sitting build's:
  phase 0 needs only ST-C-01, which moved to `w1-bi-19`, and `ms_stop7_first_card_unchanged` compares every line but that
  one); `w1-bi-22` (B51: the sitting's passphrase asking, `sit`/`verify`; §14.4's B51 note is spec text);
  `w1-bi-01`, `-03` … `-11`, `-13` … `-15`, `-17`, `-18`, `-23`, `-24`: W1 build, W1-R or plate-titles; `-02` withdrawn.
  Phase 0 needs no part of `w1-bi-03` (`mr_cli` library target): its tests call the `mr` binary.

```text
NOTOWNED w1-bi-01
NOTOWNED w1-bi-02
NOTOWNED w1-bi-03
NOTOWNED w1-bi-04
NOTOWNED w1-bi-05
NOTOWNED w1-bi-06
NOTOWNED w1-bi-07
NOTOWNED w1-bi-08
NOTOWNED w1-bi-09
NOTOWNED w1-bi-10
NOTOWNED w1-bi-11
NOTOWNED w1-bi-12
NOTOWNED w1-bi-13
NOTOWNED w1-bi-14
NOTOWNED w1-bi-15
NOTOWNED w1-bi-17
NOTOWNED w1-bi-18
NOTOWNED w1-bi-22
NOTOWNED w1-bi-23
NOTOWNED w1-bi-24
```

Deferred minors owned by the phase-0 build REVIEW (or, for `m4`, the build): listed, not planned. The review also checks
what no row can: that the prompt calls `ask_secret` (K69) and zeroises the typed passphrase after its check (§14.9 item 3).

```text
MINOR w1-spec-r1p-m1
MINOR w1-spec-r1p-m2
MINOR w1-spec-r1p-m3
MINOR w1-spec-r1p-m4
MINOR w1-spec-r1p-m5
MINOR w1-spec-r1p-m6
MINOR w1-spec-r1p-m7
MINOR w1-spec-r1p-m8
MINOR w1-spec-r1p-n1
MINOR w1-spec-r1p-n2
MINOR w1-spec-r1p-n3
MINOR w1-spec-r2p-m1
MINOR w1-spec-r2p-m2
MINOR w1-spec-r2p-m3
MINOR w1-spec-r2p-m4
MINOR w1-spec-r2p-n1
MINOR w1-spec-r3p-m1
MINOR w1-spec-r3p-m2
MINOR w1-spec-r3p-m3
MINOR w1-spec-r3p-n1
MINOR w1-spec-r3p-n2
```

## 8. Filters and the finished build's counts

Machine-read by the gate: `FILTER <package> <count at the finished build> <count now> <nextest expression>`. A short or
zero count is a miss; `--built` also requires every row of section 3's table to be exactly one test of its package.
Counts: codec 2 (reader, strict); `w1p0_root_record` 22 (17 spec rows + 5 plan rows); `w1p0_child_pass` 10 (8 + 2);
`w1p0_stop7_texts` 6; 40 rows in all, 32 of them the spec's (§18.2). The fifth filter is the one existing test whose
text changes at C3 (it exists now and then).

```text
FILTER mr-codec 2 0 test(/^sitting::ms_rr_/)
FILTER mr-cli 22 0 test(/^w1p0_root_record::/)
FILTER mr-cli 10 0 test(/^w1p0_child_pass::/)
FILTER mr-cli 6 0 test(/^w1p0_stop7_texts::/)
FILTER mr-cli 1 1 test(/(^|::)fj2_flag_root_first_card_needs_root$/)
```

The full gate (`--built --full`) runs, to files under `GATE_LOG_DIR`: `cargo fmt --check`; `cargo clippy --locked
--all-targets -- -D warnings`; `cargo nextest run --locked --workspace` (expect 4712 + 40 tests run, 0 failed, 34
skipped); `cargo test --locked --doc`; rustdoc with `-D warnings` (CI's doc job); `bash ci/repro/vendor-freshness.sh`;
`python3 scripts/trace-quote-check.py`. CI's other jobs (`test-windows`, `test-macos`, `regtest`) run on the PR; the
regtest job needs Bitcoin Core and runs there. The toolkit's `manual` job runs on the toolkit PR.

## 9. The gate and its coverage map

`design/PLAN_w1_phase0-coverage.tsv`: one row per normative sentence of §14 and the phase-0 parts of §2.2, §4.1, §5, §18,
§19, §20, §21 (quote, section, "row" | "covered by <row>" | "not this plan's: <owner>"). `bash scripts/plan-w1-phase0-gate.sh`
checks: the spec gate passes; every quote occurs in the spec; every row, step and FOLLOWUPS id an owner cell names exists;
all 32 spec rows and every plan row are in the plan's table and the map; the FILTER counts; every CHANGE needle; the
OWNED, NOTOWNED and MINOR lists against FOLLOWUPS; and with `--built` the exact-one-test check per row, the diff
allow-list (no `crates/mr-sitting`, no `runs.json`, `.snap` or `fj3_base/kits.json`, `fj3_kits.rs`'s `G_RS_REHEARSAL_BASE`
line as at 4e927cc7; `sitting/` holds exactly three files),
greedy 76-column wrapping of every changed `root_procedures.in` hunk (§14.10 "Line breaks"), `trace-quote-check.py`, and
with `TOOLKIT_DIR` CI's `manual-mr` lint.

The gate does NOT check: that a RED test fails for the stated reason, or that a named wrong implementation is caught (the
build shows each RED run and the whole-diff review reads the mutants); that a test's expected output equals the spec's;
that the manual's words equal the spec's (the lint checks flags only; the toolkit `verify-examples-skips-mr` gap stands); the
start of a wrapped hunk; whether the step order is the best one; the toolkit PR's own CI.

## 10. STOP (undecided; the spec and rulings do not decide; none changes the step order)

- **STOP-1, the manual's `mr create` synopsis.** §21 item 16 says the toolkit manual gains the flag-table row "and its
  synopsis line Q30's form of E84". `45-mr.md` at toolkit 9069ad83 has no such line: its `mr create` synopsis is
  `mr create [OPTIONS] [template]` (L2784 of the chapter; `[(--root - … | --root-record <file>) --root-first-card …]`
  is the SPEC's §7 synopsis, Q30). Options: (a) no manual synopsis change (the flag table row only); (b) write the Q30
  form into the manual. Recommendation (a). Ruled (a): design/agent-reports/architect-w1-phase0-plan-stops.md Q1.
- **STOP-2, ST-FILE-09's `<rule>` for I2 values.** §15 gives `<rule>` as "the value's rule of §4.2 or §5 in words" with I1
  examples only; no I2 value's rule wording is decided (`network`, `<fp>` 8 lowercase hex, `<index>`, `letters`, `record`,
  `verified`). `create` prints it through ST-RR-02. Options: (a) the spec fixes one sentence per I2 key; (b) the build writes
  them and a reviewer reads them. Recommendation (a), a one-table erratum to §15. Ruled (b): design/agent-reports/architect-w1-phase0-plan-stops.md Q2 (plus §5's value rules).
- **STOP-3, where the manual lists the ST-RR texts.** FOLLOWUPS `w1-spec-r1p-m4` (owned by this build) says the root-mode text
  lists of `45-mr.md` (L7566, L7693, L7726, L7756, L7760) "gain no ST-RR-07 … ST-RR-18 form". Where and how they are listed
  is not decided. Options: (a) a new subsection "`create --root-record` texts" listing ST-RR-01 … ST-RR-19 once, each with
  the shipped text it replaces; (b) a second line under each shipped text. Recommendation (a). Ruled (a): design/agent-reports/architect-w1-phase0-plan-stops.md Q3.
- **STOP-4, base of the build branch and where FOLLOWUPS lines are closed.** The brief says the build branches from mr
  master 4e927cc7, but the spec, this plan, the gate, `TRACE_mr_sitting.md`'s source rows and the `w1-bi-*` FOLLOWUPS lines
  live only on `design/refugium-os` (master has none of them), so a build branch cut from master cannot edit those lines. Options:
  (a) cut the build branch from `design/refugium-os` (master plus `design/` and `scripts/` only; the diff in `crates` is empty);
  (b) cut from master and let the coordinator close the lines on `design/refugium-os` after each GREEN commit named in section 7.
  Recommendation (a); the gate works with either (`BUILD=<tree>`). Ruled (a): design/agent-reports/architect-w1-phase0-plan-stops.md Q4 (one PR, build branch cut from `design/refugium-os`, merged never rebased).
- **STOP-5, `<i>` in ST-C-04 when seats differ.** §14.9 item 4: ST-C-04 names "`<i>` the first seat of `<L>` that fails". With
  two seats of `<L>`, one failing the bare walk and the other failing only the typed passphrase, "fails" may mean the bare
  walk or the re-check. Options: (a) the first seat that fails the re-check; (b) the first seat that failed the bare walk.
  Recommendation (a). Ruled (a): design/agent-reports/architect-w1-phase0-plan-stops.md Q5.
