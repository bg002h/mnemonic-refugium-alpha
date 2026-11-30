# Plan: pp-mr-read-verbs (the read verbs take a passphrase; `export` refuses an unchecked seed)

Slim plan for one implementer (Sonnet) in a git worktree, spec `design/SPEC_refugium_mr1.md` section 18 and erratum E107
(`design/SPEC_ERRATA_mr_v0_1.md`), spec `design/SPEC_refugium_mr1.md` section 18 and erratum E107 as on this branch
(`plan/pp-mr-read-verbs`, the spec fold ca8b77456 on top of spec head 5158a963e; build from this branch's spec, not the
spec branch's). Author: Claude Sonnet 5.5 (claude-sonnet-5-5). Master at plan time: e9789e446; its `crates/` and
`Cargo.lock` equal 725d131d8's (the spec's base), which the gate checks. This plan decides nothing a holder sees: every
text, refusal, exit code and expected output is the spec's. The points it could not decide were the report's STOP-1 to
STOP-5; plan review r1 (coordinator `agent-reports/review-plan-mr-read-verbs-r1.md`) answered them and the r1 fold
(Claude Opus 5.5, claude-opus-5-5, as spec and plan author) applied the answers: see "Open points".

This plan holds no code (RULES.md "Authors"). Machine-readable parts: the tables below (the gate reads them),
`design/PLAN_pp-mr-read-verbs-coverage.tsv` (every section 18 and E107 sentence -> row, step or gap), and
`scripts/plan-gate-mr-read-verbs.sh` with `scripts/plan_gate_mr_read_verbs.py`.

## Scope, crates and landing

- One build PR on `build/pp-mr-read-verbs` in mnemonic-refugium, cut from `origin/master` with `plan/pp-mr-read-verbs`
  merged in (spec, TSV, this plan) unless those PRs have merged; one PR in `mnemonic-toolkit` for the manual (step M), merged
  first; then the pin bump in the build PR (`ci/toolkit-manual.rev`, step P8).
- Crates: `mr-codec` (api, `app/*` including `app/verify/parentage.rs`, `seating.rs`, `error.rs`, `export.rs`, `kits.rs`,
  `guard.rs`, `chain_text.rs`, `root_procedures.in`, `handout.rs`), `mr-cli` (`common.rs`, `verify.rs`, the four verbs' clap
  twins, a reader for the two flags, `noecho`), `mr-sitting` (`closing.rs` at P1, `session.rs` at P7). Docs:
  `design/SPEC_mr_codec_api.md` (section 3.6 table, section 3.12 `MemberRequest`), `design/SPEC_w1t_mr_sitting_tui.md` (ST-CL-02),
  the section 5c/5d/6/7 sites item 10 names, `scripts/api-stub/`, `scripts/api-items --fields`, `scripts/api-stub-check.sh`.
- Worktree not under `/tmp`; `$HOME/.cargo/bin` first in PATH; `cargo --version` against `rust-toolchain.toml` (1.85.0); always
  `--locked`; `cargo nextest run --locked --build-jobs 6 -j 6`; never `--release`; private `CARGO_TARGET_DIR` under `/scratch/cache`,
  deleted at the end. Before each cargo build: wait for load average under 30 (`until [ "$(cut -d' ' -f1 /proc/loadavg | cut -d. -f1)" -lt 30 ]; do sleep 30; done`).
  Run each suite once to a file and grep it. Signet test seeds only.
- Where the new rows live (each test function carries its row name exactly): the gated rows, `crates/mr-cli/tests/pp_rv_items.rs`
  (new; STOP-5; add it to `tests/all.rs`); `pp_rv_stdin_terminal_label` in `crates/mr-cli/tests/m13a_fold_r2.rs`, in its
  pseudo-terminal harness (its `pty` module, `spawn_on`, `Tap`, `wait_echo`); item 11's rows in the file each names (default
  `crates/mr-cli/tests/pr51_build.rs`; `pp_rv_parentage_given_wrong_warning` in `jf8_e_pr69.rs`,
  `pp_rv_parentage_given_wrong_refusal` in `jf8_pr64.rs`); the three no-fingerprint AT5 and AT14 build rows in the harness of
  `fj1_add_at5_seat_checks_no_fingerprints` in `crates/mr-cli/tests/fj1_add.rs`; the two fingerprinted-card AT rows in
  `crates/mr-cli/tests/w14s2_cli.rs` (RG1A); `pp_rv_export_child_takes_passphrase` in `crates/mr-cli/tests/m12_export_bundle.rs`;
  `pp_rv_lib_entry_without_flag_names_passphrase` in `crates/mr-codec/tests/api.rs`; the kit-line and scan-line build rows beside
  the kit and hot-card tests that make those cards.

## Rules

- R1 (rows). TRACE rows: the Rule cell is the spec row's Expected cell, quoted; this plan adds no plan legs. A step's RED commit
  adds its rows' tests and TRACE rows (section "Read verbs take a passphrase (§18)"), fixes the quotes, and lists printed-command
  rows in `scripts/trace-runs-rows.txt`. Each row is run by exact name, `-E 'test(/(^|::)<row>$/)'`, matched count 1 (0 for
  `pp_rv_kit_export_line_accepts_when_nothing_confirms` only where the builder reports, as the spec allows, that no `create` or
  `upgrade` input reaches item 6's kit-line condition), quoted in the step's close commit; a short or empty count is a FAIL.
- R2 (RED). Every row is seen to fail at its step's RED commit, on at least one of its Expected checks; the log keeps the failing
  check. The spec's Today cell is checked on master's code only (the plan gate's `red` stage); at a later step's base a row that
  uses a flag an earlier step added fails on the Expected check its own step adds, not on Today. A row whose test passes at its
  RED commit is R3's.
- R3 (born green). A row that already holds at its RED commit is not RED. The builder reports it, keeps it as a guard, and shows
  the mutant in the Rows table failing it (the mutant planted in the step's GREEN code, then removed). Known at plan time:
  `pp_rv_warn_none_at_100` (its Expected holds as soon as items 1 and 4 land; STOP-2 option (a); mutant: the limit `>= 100`,
  planted in P5's GREEN); `pp_rv_parentage_no_with_flag_refused` (the library refuses a request value under
  `--hot-parent-passphrase no`, `parentage.rs:339-349`, reached once P1 fills `VerifyRequest.passphrase`; mutant, in P1's mr-cli
  code: the request value not filled in the parentage form); `pp_rv_parentage_stdin_for_l` (the library takes a request value
  in the prompt's place with no question when seed L fills a seat, `parentage.rs:315-331`; mutant: mr leaves
  `VerifyRequest.passphrase` empty in the parentage form, so the prompt is asked); `pp_rv_parentage_warn_once` if P5 already
  warns in the parentage form (mutant: no warning in the parentage form); `pp_rv_lib_parentage_other_seed_no_flag` (today's
  library text; mutant: item 11 (a)'s text names `--passphrase-stdin` for an entry with no `passphrase_flag` entry). RED at P6:
  `pp_rv_parentage_file_no_seat_parent_once`, `pp_rv_lib_parentage_value_read_once` (the "type it again:" question,
  `parentage.rs:321-330`), `pp_rv_parentage_other_seed_refused` (the flag's name, `parentage.rs:113`) and item 11 (e)'s two rows.
- R4 (re-expected tests). The Tests table lists the spec's 132 tests (the TSV) with the step where each is first expected to
  fail. At each step, after the RED commit, the re-expect commit changes only that step's tests to the new
  expectation as the spec's "Tests that change" paragraph says per cause, each named in the message; they are seen to fail, then
  GREEN. A TSV test that fails at an earlier or later step than its table row is re-expected where it fails and noted in the
  commit (STOP-1 option (a): the spec now says one such commit per step). A failing test in neither the TSV nor the "Scan hits"
  table is a STOP for the builder, never re-expected silently (spec). Goldens, bases and snapshots change only for the texts
  the step changes; the corpus regenerates at every step whose production change makes `corpus_drift_gate` fail. Each step's
  commits, in order: RED (rows, TRACE rows); re-expect (the TSV tests by hand, and the `kit-golden` and `kit-base` files edited
  by hand: item 10's texts only); regenerated (the corpus by `mr vectors --out crates/mr-codec/tests/vectors` and the insta
  snapshots by `INSTA_UPDATE=always cargo nextest run --locked --build-jobs 6 -j 6 -p mr-cli -E 'test(/m12_golden/)'`
  (cargo-insta is not installed here; on master e9789e446 this command ran 5 tests, all passed, tree unchanged), both run
  on the working tree that holds the step's production change, uncommitted); GREEN (the production change, docs, API stub),
  on which R6's full gate runs. A step with nothing to regenerate has no regenerated commit.
- R5 (phase placement). Each row sits at the step where everything it asserts on exists; the gate checks the mechanical cases
  (a passphrase flag needs P1; "(a passphrase was given)" needs P2; the unconfirmed flag and its texts need P3; spend-line,
  recipe, note and stem texts and item 7 (g)'s help line need P4; warnings P5; the procedure words P7).
- R6 (gate per step). The step's close: the CLAUDE.md phase-close commands run once to a file (`cargo nextest run --locked
  --build-jobs 6 -j 6`; `cargo test --locked --doc`; `cargo fmt --check`; `cargo clippy --locked --all-targets -- -D warnings`;
  `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features`;
  `bash ci/repro/vendor-freshness.sh`; `python3 scripts/trace-quote-check.py`; `python3 scripts/trace-runs-check.py`;
  `bash scripts/api-stub-check.sh` (it makes its own detached worktree under target/) where the step touches the API), then grepped.
  The spec gate's `red` stage is a spec-time check and is expected to FAIL on the built tree; it is not part of the build gate.
- R7 (FOLLOWUPS). A step's GREEN commit closes its BI line (`owed-to-build` -> `closed@<sha>`) where the BI table says; the PR adds
  no other FOLLOWUPS line (RULES.md): new lines go in the builder's report.
- R8 (printed commands). Rows that run a command `mr` prints run it as printed (placeholders filled as a holder would); a printed
  command that fails when so run is a STOP for the builder (spec "Tests that change").

## Test seams

- Gated rows run the built `mr` as the spec gate does: the four fixture cards (`CARD_FP`, `CARD_NOFP`, `CARD_ZERO`, `CARD_MIX`)
  made with `create` from the spec's arguments, the files `F_*` written to a per-test temp directory, stdin supplied by the
  repo's `run_with_stdin` helper. Nothing reaches a node, a cookie or the network; `--network signet` throughout.
- The terminal row uses `m13a_fold_r2.rs`'s `pty` module, `Tap` and `wait_echo`, with a `spawn_on` twin that takes the argument list
  (`spawn_on` takes a `Cr`); it makes CARD_FP with the spec's `create` arguments, types seed A, seed Z and the empty line at the
  seeds prompt, then TREZOR after the label. Item 11's rows in `pr51_build.rs` use its `mint_yes` cards and run the parentage step
  the mint's closing checklist prints (as `pr51_record_mint_passphrase_yes_mints` reads it), adding the row's flag;
  `pp_rv_parentage_warn_once` and `pp_rv_parentage_stdin_for_l` use `seated_card` (seed L fills a seat) with `seated_sitting`'s
  arguments. Item 11 (e)'s rows rerun the named existing tests' commands (`jf8_e_pr69.rs`'s `parentage`, `jf8_pr64.rs`'s `sitting`)
  with the flag in the prompt's place. The no-fingerprint AT rows use `fj1_add.rs`'s addendum harness; the fingerprinted-card AT
  rows `w14s2_cli.rs`'s `rg1()` and `rg1a()` with `fj1_common::at4_line` and `at5_line`.
- In-process rows: `pp_rv_lib_entry_without_flag_names_passphrase` (`api.rs`'s `address_req()`, `ScriptedIo`), and
  `pp_rv_lib_parentage_value_read_once` and `pp_rv_lib_parentage_other_seed_no_flag` (`mr_codec::api::verify` with a
  `VerifyRequest` built from the parentage row's card and arguments, a `ScriptedIo` with no input), each on a thread with the
  codec's `par::STACK_BYTES` of stack (CLAUDE.md, mr-codec's calling convention).

## Steps, in order

Each step is: a RED commit (its rows and TRACE rows, every row seen to fail, R2), the re-expect commit and, where something
regenerates, the regenerated commit (R4's order), then a GREEN commit (production change, docs, API stub; its rows and every
earlier step's pass; the full gate). The order is forced by what each
row asserts on (R5), not chosen: the passphrase texts need the flags, the export refusals need the template, the spend lines
need the unconfirmed seats, the warnings' rows need the template and the seat-lines text, the parentage form needs the warning.

## Step P0 (setup, no rows)

Create the worktree and branch; check the toolchain; one baseline `cargo nextest run --locked --build-jobs 6 -j 6` to a file
(record the pass count); create a `mnemonic-toolkit` worktree off `origin/master` for step M; check that
`ci/toolkit-manual.rev` is on toolkit master's first-parent history, as CI's `manual-mr` job does (`.github/workflows/ci.yml`
411-417), from the mr worktree: `git -C <toolkit> fetch -q origin && git -C <toolkit> rev-list --first-parent origin/master >
<scratch>/tkfp.txt && grep -qxF -- "$(grep -vE '^[[:space:]]*(#|$)' ci/toolkit-manual.rev)" <scratch>/tkfp.txt` (exit 0 on
e9789e446). Closes nothing.

## Step P1 (BI-1 part: the flags, the reading, the refusals; item 8's request fields)

- `mr-cli`: `--passphrase-stdin <n>` and `--passphrase-file <n>=<path>` (repeatable) on `export`, `verify` (every form), `member`,
  `address`, with item 1's help texts; the reader for item 2's steps 1 to 6 in the spec's order (argument refusals exit 2, then
  item 3 (c), seeds, stdin values, file values, the byte rule); the terminal label with echo off and nothing on a pipe; the
  clap twins gain `passphrase_stdin`, `passphrase_file` (parsed, stay in `mr-cli`) and the skipped `passphrase`,
  `passphrase_flag` fields.
- `mr-codec`: `ExportRequest`, `AddressRequest`, `MemberRequest` gain `passphrase: Vec<Zeroizing<String>>` and
  `passphrase_flag: Vec<&'static str>`; `VerifyRequest.passphrase` becomes `Vec<Zeroizing<String>>` and it gains `passphrase_flag`;
  the two other places that set `VerifyRequest.passphrase` change with its type in P1's GREEN commit, a compile fix and not a
  re-expectation (behaviour unchanged): mr-sitting `closing.rs:343` (`run_card`) becomes `req.passphrase = passphrases;` (its
  `Vec<Zeroizing<String>>` moved in) and `crates/mr-codec/tests/sitting.rs:2374` (`ms_w1t_verify_card_passphrase`) becomes
  `a.passphrase = strs(pass).into_iter().map(zeroize::Zeroizing::new).collect();` the seats' keys derive from seed and passphrase;
  item 3 (h) to (j) with the flag named in the refusal. Field counts after this step: Export 18, Address 19, Member 17, Verify 24.
- Docs and stubs in this step's GREEN commit (so `api-stub-check` stays green): section 3.6 table and section 3.12,
  `scripts/api-stub/`, `scripts/api-items --fields` and `scripts/api-stub-check.sh` taught the two parsed fields.
- Rows: the P1 rows of the Rows table. Re-expected tests: none expected (a run without the flags is unchanged). Closes: part of BI-1 and BI-5 (their last parts are at P2 and P4).

## Step P2 (BI-1 close, BI-2: the fingerprint template)

Item 4's tail in `verify`, `member` (both forms), `address` and the three other `no_passphrase_note` clauses
(`error.rs` 2724, 5179, 5599); `<given>` from item 1; `create` and `upgrade` keep the old tail. Rows: the P2 rows (the
`pp_rv_two_seeds_stdin_and_file` row is here, not at P1, because its Expected holds item 4's "(a passphrase was given)").
Re-expected: the TSV tests whose Steps cell holds P2, and the corpus vectors that drift (own commit). Closes BI-1 and BI-2.

## Step P3 (BI-3, BI-4: `export` refuses; `--accept-unconfirmed-seeds`)

Items 5 and 6 together: the candidate path for a declared fingerprint is gone (`seating.rs` 4116, 4148-4185); the
unconfirmed refusal and its two texts; `--accept-unconfirmed-seeds` on `export` with `member`'s warning; the seat-check value
that confirms a `00000000` candidate; the flag carried by `export`'s repeating commands and `--next` commands, by the kit
`mr export` lines under item 6's condition, and by the cheap hot wallet's scan command; `ExportRequest.accept_unconfirmed_seeds`
(count 19); API docs and stub for that field; the two allowlist lines of `scripts/trace-quote-allowlist.txt` the spec PR added
are dropped here, where the two rows' quotes are rewritten. Items 5 and 6 are one step because the spec's prototype does not
tell their tests apart and three of item 5's rows use item 6's flag. Rows: the P3 rows. Re-expected: every TSV test with cause
`export` (rewritten or given the flag per the spec's rule), the corpus vectors that drift. Closes BI-3 and BI-4.

## Step P4 (BI-5: the other printed texts)

Item 7 (a) to (i): the two usage notes, the spend-line header clauses, the bundle-entry and plate-disagreement texts, the
seat-line next step, the parentage `--passphrase` refusal and help line, the hot-seat text, and the commands `mr` prints that
type the run's seeds (the flags renumbered, `--seat-check` values carried, header and gloss clauses). Rows: the P4 rows.
Re-expected: the `text` and `text-snapshot` TSV tests whose Steps cell holds P4 (the snapshots in the regenerated commit).
Closes BI-5 (API parts landed at P1 and P3).

## Step P5 (BI-11: the warning)

Item 12 through the library's `Io` warning, at item 2's step 8, once per seed, in seed-position order, in every form of the
four verbs. Rows: the P5 rows. Re-expected: none. Closes BI-11.

## Step P6 (BI-10: the parentage form)

Item 11 (a) to (e): a flag for another seed than L refused (exit 1, the flag named); `no` with a flag for L refused by step (1)'s
text; a flag value taken in the prompt's place and read once (the library drops its one more question for a request value);
item 12's warning there; the prompt unchanged when neither flag names L; (e): the two texts of `parentage.rs:390` and `:526`
for a flag value ("the passphrase given here is wrong", "run this check again with seed <L>'s right passphrase"). Rows: the
P6 rows (harness and in-process rows). Re-expected: none
(the spec: items 11 and 12 change no existing test). Closes BI-10.

## Step P7 (BI-9: kit notes, checklist, procedures, mr-sitting)

Item 10 (a) to (l): the texts in `guard.rs`, `error.rs`, `kits.rs`, `chain_text.rs`, `root_procedures.in`, mr-sitting
`session.rs`; their spec sites (the lines item 10 cites) and ST-CL-02 in `SPEC_w1t_mr_sitting_tui.md`; the two spec sentences that
give the old route's reasons are removed; the AT14 and AT5 sentence "this card carries no fingerprints" printed only on a card
without the Fingerprints TLV. Rows: the P7 rows. Re-expected: the `kit-text`, `kit-golden`, `kit-base` TSV tests, the goldens
and bases in the Scan hits table (hand-edited, in the re-expect commit), the corpus (regenerated commit). Closes BI-9.

## Step M (BI-6: the toolkit manual PR)

In `mnemonic-toolkit`, a PR that makes the `45-mr.md` and `46-mr-sitting.md` edits Build impact 6 lists, line by line against the
cited toolkit revision (7ff7de83 at the spec's head; use master when the build starts), plus the three flags in
`cli-subcommands.list` and the flag-table rows. Gate: the toolkit's own CI jobs including the `manual` job and the doc-flag-lint
mutation test, locally or as green CI on the PR head. The builder opens it after P7 (text final), the coordinator merges it.

## Step P8 (BI-7, BI-8: close)

Bump `ci/toolkit-manual.rev` to the merged toolkit commit; TRACE section complete and `trace-quote-check.py`,
`trace-runs-check.py` pass; the two quote-allowlist entries are gone; the WORDING_REVIEW row exists (the coordinator files it
before the PR is offered); corpus regenerated once more if drift remains; the whole gate of R6 plus the CI jobs of the build PR
(`manual-mr` included) green on the head. Closes BI-7 and BI-8; the PR description lists the new FOLLOWUPS lines.

## Rows

TRACE rows: the Rule cell is binding (R1). Kind: `gated` = in the spec's `<!-- gate:red -->` block (the spec gate runs it on
master's code); `terminal`, `harness`, `build` = the spec says the build writes it. The "wrong implementation" cell names the
mutant a reviewer should expect the row to fail; the gate does not run mutants (it cannot: no build exists).

| Row | Step | Kind | Expected (spec section 18, abridged) | Wrong implementation it catches |
|---|---|---|---|---|
| `pp_rv_address_passphrase_file_crlf` | P1 | gated | rc=0 ;; out~tb1 | strips only LF from a file |
| `pp_rv_export_child_takes_passphrase` | P1 | build | rc=1 ;; stderr holds `mr: seed 2 is not the hot child of set 9064b451a8b388fe` ;; no descriptor (the same run without the flag exits 0) | the passphrase not applied to a seed declared a child with `--child` |
| `pp_rv_export_passphrase_stdin` | P1 | gated | rc=0 ;; out~[88bca92b/ ;; out!~5436d724 | export ignores the flag, or reads the passphrase line before the seeds |
| `pp_rv_export_passphrase_stdin_crlf` | P1 | gated | rc=0 ;; out~[88bca92b/ ;; out!~5436d724 | strips only LF, so the CR stays in the passphrase; or a letter key matched case-sensitively |
| `pp_rv_extra_seed_letter_valid` | P1 | gated | rc=0 ;; out~[88bca92b/ ;; out!~5436d724 ;; err!~given seeds have letter H | a key's letter matched only among seeds that fill seats, so the extra seed's letter H is refused |
| `pp_rv_file_bom_refused` | P1 | gated | rc=1 ;; err~mr: `--passphrase-file 1`: the passphrase has a byte order mark (U+FEFF) at character 1: a... | U+FEFF accepted or stripped |
| `pp_rv_file_empty_refused` | P1 | gated | rc=1 ;; err~mr: `--passphrase-file 1`: the passphrase is empty: to use no passphrase, leave out `--pass... | an empty file means no passphrase |
| `pp_rv_file_newline_only_refused` | P1 | gated | rc=1 ;; err~mr: `--passphrase-file 1`: the passphrase is empty | the line end is dropped and the empty rest accepted |
| `pp_rv_file_not_utf8_refused` | P1 | gated | rc=1 ;; err~mr: `--passphrase-file 1`: the passphrase is not UTF-8 text | lossy decoding (U+FFFD) instead of a refusal |
| `pp_rv_file_two_newlines_refused` | P1 | gated | rc=1 ;; err~mr: `--passphrase-file 1`: the passphrase has a control character at character 7: a passphr... | trim() or all trailing line ends dropped, so the extra LF is accepted |
| `pp_rv_file_unreadable` | P1 | gated | rc=1 ;; err~mr: `--passphrase-file 1`: cannot read the file: No such file or directory (os error 2) | an unreadable file is taken as no passphrase, or panics |
| `pp_rv_file_value_not_echoed` | P1 | gated | rc=2 ;; err~mr: `--passphrase-file` value 1: give KEY=PATH, KEY the seed's position in `--seeds` (from... ;; err!~hunter2 | the refusal quotes the value or a path |
| `pp_rv_help_address_flags` | P1 | gated | rc=0 ;; out~--passphrase-stdin <n> ;; out~--passphrase-file <n>=<path> ;; out~A seed's BIP-39 passphrase, one line read from stdin after the seeds (echo off... | `address` given the flags but not their help texts |
| `pp_rv_help_export_flags` | P1 | gated | rc=0 ;; out~--passphrase-stdin <n> ;; out~--passphrase-file <n>=<path> ;; out~A seed's BIP-39 passphrase, one line read from stdin after the seeds (echo off... | a flag added without its help text, or with another first line |
| `pp_rv_help_member_flags` | P1 | gated | rc=0 ;; out~--passphrase-stdin <n> ;; out~--passphrase-file <n>=<path> ;; out~A seed's BIP-39 passphrase, one line read from stdin after the seeds (echo off... | `member` given the flags but not their help texts |
| `pp_rv_help_verify_flags` | P1 | gated | rc=0 ;; out~--passphrase-stdin <n> ;; out~--passphrase-file <n>=<path> ;; out~A seed's BIP-39 passphrase, one line read from stdin after the seeds (echo off... | `verify` given the flags but not their help texts |
| `pp_rv_key_letter_none` | P1 | gated | rc=1 ;; err~mr: `--passphrase-file C`: 0 given seeds have letter C; give it by position, `--passphrase-... | a letter no seed has is ignored, or its count shown as 1 |
| `pp_rv_key_mixed_flags_names_refused_entry` | P1 | gated | rc=1 ;; err~mr: `--passphrase-stdin 3`: there is no seed 3 (2 given) ;; err!~`--passphrase-file 5` | the refusal names the wrong flag (the first, or always `--passphrase-stdin`) |
| `pp_rv_key_no_seed` | P1 | gated | rc=1 ;; err~mr: `--passphrase-stdin 3`: there is no seed 3 (2 given) | a position counted from 0, so 3 of 2 is taken, or a position past the seeds panics |
| `pp_rv_lib_entry_without_flag_names_passphrase` | P1 | build | code 1, message `--passphrase 3`: there is no seed 3 (2 given); with `passphrase_flag` the entry --passphrase-file: `--passphrase-file 3`: there is no seed 3 (2 given) | an entry with no `passphrase_flag` entry named by a default mr flag, or the flag read at another index |
| `pp_rv_member_passphrase_file` | P1 | gated | rc=0 ;; out~[88bca92b/ ;; out!~5436d724 | keeps the file's trailing LF in the passphrase |
| `pp_rv_member_passphrase_file_no_newline` | P1 | gated | rc=0 ;; out~[88bca92b/ | drops the last byte unconditionally, or demands a line end |
| `pp_rv_no_seeds` | P1 | gated | rc=1 ;; err~mr: `--passphrase-stdin`: no --seeds given; a passphrase belongs to a seed given with --see... | a flag without `--seeds` reads its value from the seeds' stdin, or is refused after a question |
| `pp_rv_one_seed_two_passphrases` | P1 | gated | rc=1 ;; err~mr: seed 1 is given two passphrases | the last value wins silently, or a letter and a position are counted as two seeds |
| `pp_rv_order_file_read_before_byte_rule` | P1 | gated | rc=1 ;; err~mr: `--passphrase-file 2`: cannot read the file: No such file or directory (os error 2) ;; err!~control character | each stdin value checked by the byte rule as soon as it is read, before the files are read (step 6 run inside step 4) |
| `pp_rv_order_key_before_no_seeds` | P1 | gated | rc=2 ;; err~mr: `--passphrase-stdin` value 1: give the seed's position in `--seeds` (from 1) or its le... ;; err!~no --seeds given ;; err!~hunter2 | item 3 (c) (no `--seeds`) checked before the argument refusals of step 1 |
| `pp_rv_order_stdin_values_checked_first` | P1 | gated | rc=1 ;; err~mr: `--passphrase-stdin 2`: the passphrase has a control character at character 4: a passphrase holds none ;; err!~the passphrase is empty | values checked in command-line order, or file values before stdin values |
| `pp_rv_stdin_eof_refused` | P1 | gated | rc=1 ;; err~mr: `--passphrase-stdin 1`: the passphrase is empty: to use no passphrase, leave out `--pas... | end of input before the line is taken as no passphrase |
| `pp_rv_stdin_key_not_echoed` | P1 | gated | rc=2 ;; err~mr: `--passphrase-stdin` value 1: give the seed's position in `--seeds` (from 1) or its let... ;; err!~hunter2 | the refusal quotes the value (a passphrase typed as the key is printed) |
| `pp_rv_stdin_tab_refused` | P1 | gated | rc=1 ;; err~mr: `--passphrase-stdin 1`: the passphrase has a control character at character 4: a passph... | control characters accepted, or whitespace trimmed |
| `pp_rv_stdin_terminal_label` | P1 | terminal | rc=0 ;; stderr holds the label `seed 1's passphrase (not shown):` once ;; the passphrase is nowhere in the captured output | the label is printed on a pipe, or the echo stays on, or the passphrase is echoed |
| `pp_rv_verify_hot_record_flag_taken` | P1 | gated | rc=1 ;; err~mr: this card has no child entry: the parentage form checks the hot child a card names ;; err!~unexpected argument | clap refuses the flag on the parentage form |
| `pp_rv_verify_passphrase_stdin` | P1 | gated | rc=0 ;; out~verify: passed | verify's card form ignores the flag |
| `pp_rv_verify_seat_lines_passphrase_stdin` | P1 | gated | rc=0 ;; out~verify: passed for the seeds these lines name | the seat-lines form ignores the flag |
| `pp_rv_address_fp_template` | P2 | gated | rc=1 ;; err~a wrong seed or a wrong passphrase? check the seed words and its passphrase (no passphrase... | the old tail kept in `address` |
| `pp_rv_file_leading_space_kept` | P2 | gated | rc=1 ;; err~not the card's 88bca92b: a wrong seed or a wrong passphrase? check the seed words and its passphrase (a p... ;; err!~the passphrase has | the value trimmed of spaces, so " TREZOR" is taken as TREZOR and the run passes |
| `pp_rv_member_fp_template` | P2 | gated | rc=1 ;; err~mr: seat @0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp 543... | the old "take no passphrase yet" tail kept in `member` |
| `pp_rv_member_wrong_passphrase_given` | P2 | gated | rc=1 ;; err~seed 1 has this letter but fp 9f7e850a, not the card's 88bca92b: a wrong seed or a wrong pa... | <given> always says "no passphrase was given" |
| `pp_rv_two_seeds_stdin_and_file` | P2 | gated | rc=1 ;; err~mr: seat @1, letter P: no given seed has its fingerprint; seed 2 has this letter but fp d7b... | <given> computed from the first seed only, or the mixed flags taken in the wrong order |
| `pp_rv_verify_fp_template` | P2 | gated | rc=1 ;; err~a wrong seed or a wrong passphrase? check the seed words and its passphrase (no passphrase... | the old tail kept in `verify` |
| `pp_rv_export_accept_nothing_unconfirmed` | P3 | gated | rc=0 ;; out~[88bca92b/ ;; err!~nothing on this card checks | the flag prints the warning with no unconfirmed seat |
| `pp_rv_export_cards_first_refuses` | P3 | gated | rc=1 ;; err~mr: seat @1, letter A: no given seed has its fingerprint; seed 2 has this letter but fp 5436d724... ;; err!~mr: seat @0, letter A ;; out!~wsh( | every card seated before refusing, and the last card's refusal given |
| `pp_rv_export_fp_before_zero_same_letter` | P3 | gated | rc=1 ;; err~mr: seat @1, letter A: no given seed has its fingerprint ;; err!~is unconfirmed ;; out!~wsh( | the `00000000` seat's unconfirmed refusal or candidate path taken before item 5's refusal on the same letter |
| `pp_rv_export_fp_letter_order` | P3 | gated | rc=1 ;; err~mr: seat @1, letter A: no given seed has its fingerprint; seed 2 has this letter but fp 5436d724, not the card's 88bca92b... ;; err!~seat @0, letter P: no given seed ;; out!~wsh( | the refusal given at the first seat in seat order, or for the first seed in input order, not the first letter A to P |
| `pp_rv_export_fp_refused` | P3 | gated | rc=1 ;; err~mr: seat @0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp 543... ;; out!~wsh( | the candidate path kept for a declared fingerprint (exit 0 with a candidate line) |
| `pp_rv_export_fp_refused_flag_no_lift` | P3 | gated | rc=1 ;; err~not the card's 88bca92b: a wrong seed or a wrong passphrase? check the seed words and its p... ;; out!~wsh( | `--accept-unconfirmed-seeds` lifts the fingerprint refusal |
| `pp_rv_export_mixed_fp_first` | P3 | gated | rc=1 ;; err~mr: seat @0, letter A: no given seed has its fingerprint; seed 1 has this letter but fp 543... | the `00000000` seat is refused first, or the first seat in seat order is not the one named |
| `pp_rv_export_next_same_arguments` | P3 | gated | rc=0 ;; out~its history alone: mr export SAME_ARGUMENTS --history --next 0:A/12/0:44:0 ;; out!~--accept-unconfirmed-seeds | the flag appended to the `--next` commands (SAME_ARGUMENTS already carries it) or to another printed command |
| `pp_rv_export_nofp_accept_warns` | P3 | gated | rc=0 ;; err~warning: nothing on this card checks these seeds: a wrong seed or passphrase gives descript... ;; out~seat @0: unconfirmed | the flag accepted but the warning not printed |
| `pp_rv_export_nofp_refused` | P3 | gated | rc=1 ;; err~mr: seats @0, @1 are unconfirmed: nothing on this card checks their seeds; give their plate... ;; out!~wsh( | export still emits descriptors from an unchecked seed on a card without fingerprints |
| `pp_rv_export_zero_accept_candidate` | P3 | gated | rc=0 ;; err~seed 1 is tried there as a candidate: the card's fingerprint for this seat is 00000000, whi... ;; out~candidate: seat @0, letter A: the card's fingerprint for this seat is 00000000 (none is kno... | the flag drops the candidate warning and line of a `00000000` seat |
| `pp_rv_export_zero_refused` | P3 | gated | rc=1 ;; err~mr: seat @0 is unconfirmed: nothing on this card checks its seed; give its plate, or your k... ;; out!~wsh( | a `00000000` seat keeps its candidate path without the flag |
| `pp_rv_export_zero_value_confirms_candidate` | P3 | gated | rc=0 ;; out~seat @1: confirmed by `--seat-check` value 1 ;; out!~seat @1: undecided | a matching `--seat-check` value does not confirm the candidate, or still prints "undecided" |
| `pp_rv_help_export_accept` | P3 | gated | rc=0 ;; out~--accept-unconfirmed-seeds ;; out~Use seeds nothing on the card confirms | `export`'s flag added without its help text |
| `pp_rv_kit_export_line_accepts_when_nothing_confirms` | P3 | build | a kit meeting item 6's kit-line condition prints the flag and its gloss; a kit of the same card with a value does not; if no create or upgrade input reaches the condition, report that and print nothing | the kit command never carries the flag, or carries it when the kit has a value |
| `pp_rv_scan_line_carries_flag_nofp` | P3 | build | stdout holds `--next 0:A/24/<i>:86:0 --accept-unconfirmed-seeds` (<i> the card's hot child index; 24/1 on the spec's card); the printed command run as printed with the child's words: rc=0 and `seat @0: unconfirmed` | the scan command lacks the flag, or carries it on a card that fingerprints the seat |
| `pp_rv_export_spend_line_carries_passphrase_flag` | P4 | gated | rc=0 ;; out~spend line of [card cbaeb950]: GIVEN_SEED_1 is seed 1 (letter A, fp 88bca92b), GIVEN_SEED_2... ;; out~--height HEIGHT --time TIME --seeds - --passphrase-stdin 1 | the spend line drops the passphrase flag or its header clause |
| `pp_rv_export_spend_line_carries_seed_seat_value` | P4 | gated | rc=0 ;; out~--height HEIGHT --time TIME --seeds - --passphrase-stdin 1 --seat-check 402eae9e1b0034c1:@0... ;; err!~is unconfirmed | the spend line drops the `--seat-check` value that confirmed the seat, so a mistyped passphrase is not refused |
| `pp_rv_export_spend_line_flag_renumbered` | P4 | gated | rc=0 ;; out~GIVEN_SEED_2 is seed 2 (letter A, fp 88bca92b), GIVEN_SEED_3 is seed 3 (letter P, fp 244c26... ;; out~--height HEIGHT --time TIME --seeds - --passphrase-stdin 1 | the flag keeps the position in `--seeds` (2) instead of the position among the seeds the line types (1) |
| `pp_rv_export_stem_carries_passphrase_flag` | P4 | gated | rc=0 ;; out~stem: mr member MR1_CARD --network signet --for-spend --epoch EPOCH --slot SLOT --seeds - --passphrase-stdin 1 ;; out!~--passphrase-stdin 2 ;; out!~--passphrase-file ;; out!~F_TREZOR_NL | the stem keeps the run's position (2), copies `--passphrase-file` and its path, or carries no flag |
| `pp_rv_help_verify_passphrase_line` | P4 | gated | rc=0 ;; out~Refused (exit 2): give a seed's passphrase with `--passphrase-stdin` or `--passphrase-file` ;; out!~seed L's passphrase is asked on stdin | the old help line of `verify --passphrase` kept |
| `pp_rv_member_recipe_carries_passphrase_flag` | P4 | gated | rc=0 ;; err~--time 1700000000 --seeds - --passphrase-stdin 1 > import.json` (at its seeds prompt, GIVEN... | the recipe command lacks the flag or its gloss |
| `pp_rv_passphrase_note_new_flags` | P4 | gated | rc=2 ;; err~note: `member`, `address`, `export` and `verify` take a seed's passphrase with `--passphras... | the old usage note kept after `--passphrase` |
| `pp_rv_spend_line_value_refuses_mistyped_passphrase` | P4 | build | the spend line `pp_rv_export_spend_line_carries_seed_seat_value` prints, run as printed (EPOCH 0, SLOT 0, HEIGHT 300000, TIME 1700000000), stdin A, Z, empty line, `TREZOX`: rc=1, `not `--seat-check` value`; with `TREZOR`: rc=0 | the printed line accepts a mistyped passphrase (no value carried) |
| `pp_rv_verify_card_form_note` | P4 | gated | rc=2 ;; err~note: `verify` takes a seed's passphrase with `--passphrase-stdin N` or `--passphrase-file... | the old card-form note kept |
| `pp_rv_verify_hot_record_passphrase_text` | P4 | gated | rc=2 ;; err~mr: `verify` takes no `--passphrase`: give seed A's passphrase with `--passphrase-stdin A`... | the old `--passphrase` refusal text kept |
| `pp_rv_verify_seat_lines_text` | P4 | gated | rc=1 ;; err~mr: seat @0: no given seed of letter A has the line's fingerprint 88bca92b: a wrong seed or... | the old "takes no passphrase: compare the xpub" step kept |
| `pp_rv_warn_unconfirmed_verify_carries_flag` | P4 | gated | rc=0 ;; err~check with `mr verify MR1_CARD --network signet --seeds - --passphrase-stdin 1 --keys "KEY_... | the warning's `mr verify` command lacks the flag or its gloss |
| `pp_rv_warn_long_passphrase` | P5 | gated | rc=1 ;; err1~warning: seed 2's passphrase is longer than 100 characters, so it cannot go on a plate or... ;; err~(a passphrase was given) | the warning is missing, printed twice, or the limit is off by one (101 not warned) |
| `pp_rv_warn_non_ascii` | P5 | gated | rc=1 ;; err1~warning: seed 2's passphrase holds a character outside printable ASCII, so it cannot go on... ;; err~(a passphrase was given) | a non-ASCII value is not warned, or characters are counted as bytes |
| `pp_rv_warn_none_at_100` | P5 | gated | rc=1 ;; err!~cannot go on a plate ;; err~(a passphrase was given) | the limit `>= 100`, so exactly 100 characters is warned |
| `pp_rv_warn_seat_lines` | P5 | gated | rc=1 ;; err1~warning: seed 1's passphrase is longer than 100 characters, so it cannot go on a plate ;; err~no given seed of letter A has the line's fingerprint 88bca92b: a wrong seed or passphrase,... | the seat-lines form does not warn |
| `pp_rv_warn_two_seeds_once_each` | P5 | gated | rc=1 ;; err1~warning: seed 1's passphrase is longer than 100 characters, so ;; err1~warning: seed 2's passphrase is longer than 100 characters and holds a character outside p... | one warning for both seeds, or the "and" form missing, or seed order wrong |
| `pp_rv_lib_parentage_other_seed_no_flag` | P6 | harness | code 1 ;; message `--passphrase` names seed <k>, not seed <L>: the parentage form takes seed <L>'s passphrase only; ... | item 11 (a) names a flag of mr's for a value with no `passphrase_flag` entry |
| `pp_rv_lib_parentage_value_read_once` | P6 | harness | code 0 ;; the pass line ;; no question asked (no `type it again:`, no `typed a second time`) | the library keeps the no-seat parent's one more question for a request value |
| `pp_rv_parentage_file_no_seat_parent_once` | P6 | harness | rc=0 ;; the same pass line ;; stderr holds no `type it again:` | the no-seat parent is asked "type it again" after a flag value |
| `pp_rv_parentage_given_wrong_refusal` | P6 | harness | rc=1 ;; holds `the passphrase given here is wrong; run this check again with seed A's right passphrase; hot child 24/<i> of seed A does not match` ;; neither `typed here is wrong` nor `type it again` | the refusal's old "typed here ... type it again" kept for a flag value |
| `pp_rv_parentage_given_wrong_warning` | P6 | harness | rc=0 ;; stderr holds the `parentage.rs:390` warning reading `the passphrase given here is wrong` and ending `run this check again with seed A's right passphrase` ;; none of `typed here is wrong`, `type seed A's passphrase again`, `typed a second time` | the warning's old words kept for a flag value, or the prompt still asked |
| `pp_rv_parentage_no_with_flag_refused` | P6 | harness | rc=1 ;; step (1)'s mismatch text, `(with a passphrase)` | a flag for seed L with `--hot-parent-passphrase no` is taken |
| `pp_rv_parentage_other_seed_refused` | P6 | harness | rc=1 ;; item 11 (a)'s text naming `--passphrase-stdin` | a flag for another seed is taken, or the refusal names `--passphrase` |
| `pp_rv_parentage_stdin_for_l` | P6 | harness | rc=0 ;; stdout holds `verify: passed for hot child <len>/<i>'s parentage` ;; stderr holds neither `typed a second time` nor `the hot child's parent's:` | the prompt is still asked after a flag value (second typing) |
| `pp_rv_parentage_warn_once` | P6 | harness | rc=1 ;; on `seated_card`, stderr holds item 12's warning for seed L's position exactly once, then step (1)'s fingerprint refusal `seed <L> as given here has master fingerprint` | item 12's warning is missing or printed twice in the parentage form |
| `pp_rv_at14_fp_card_no_nofp_sentence` | P7 | build | RG1A's AT14 step holds `(this kit holds no seed) and` and `the empty line that ends the seeds; H and T are the tip's block height` ;; no `this card carries no fingerprints` ;; no `takes no passphrase yet` | the no-fingerprint sentence printed on every card, or the old route kept |
| `pp_rv_at14_nofp_no_value_record` | P7 | build | AT14 with the kept record: a wrong passphrase rc=1, the right one rc=0 | AT14 drops the kept-record check |
| `pp_rv_at5_fp_card_no_nofp_sentence` | P7 | build | RG1A's AT5 step for seat @0 holds `the empty line that ends the seeds; for another member, ask the creator` ;; none of `this card carries no fingerprints`, `takes no passphrase yet`, `until mr takes passphrases` | the no-fingerprint sentence printed on every card, or the old route kept |
| `pp_rv_at5_nofp_no_value_record_route` | P7 | build | a kit with no value: the `verify` step with a wrong passphrase rc=1; its `sc:X` in AT5 with a wrong passphrase rc=1, with the right one rc=0 | the record route is dropped for a kit with no value |
| `pp_rv_at5_nofp_value_checks_passphrase` | P7 | build | AT5's line as printed, seed B with `--passphrase-stdin 1`, stdin B, empty line, `x`, the kit's seat-check values: rc=1, `a wrong seed or passphrase there`; with no flag: rc=0 | AT5 still tells a holder to leave the seed out, or the value no longer checks the passphrase |
| `pp_rv_root_procedure_words` | P7 | gated | rc=0 ;; outw~every other seed your role lists (a seed of yours no root made: its ms1 plate, or its words); a seed with a passphrase... ;; outw!~that has no passphrase of its own (a seed of yours ;; outw!~is only for a seed that really has its own passphrase ;; outw!~it is then left out of `--seeds` | one of the three procedure texts left in its old words |

## Tests that change

The spec's 132 tests (`design/pp-mr-read-verbs-tests.tsv`), each with the step where it is first expected to fail (R4). `text`
tests are placed by the old text their body holds (item 4 -> P2, item 7 -> P4); `export` -> P3; `kit-*` -> P7; `text-snapshot` -> P4;
`corpus` at each step whose output they pin. Files the spec names with them: insta snapshots
`cli_tests__m12_golden__*.snap` (P4), the goldens `gs__*`, `pe__*`, `m13a_fold_r5__*` under `crates/mr-cli/tests/snapshots/` (P7),
the bases `tests/fj1_base/runs.json` and `tests/fj2_base/runs.json` (P7), the corpus vectors under `crates/mr-codec/tests/vectors/`.

| Test | File | Cause | Steps |
|---|---|---|---|
| `b3_at5_unchecked_runs` | `crates/mr-cli/tests/b3_items.rs` | kit-text | P7 |
| `current_chain_export_spend_line_carries_only_its_set` | `crates/mr-cli/tests/current_chain_address.rs` | export | P3 |
| `fi_shapes_export_stem_per_shape` | `crates/mr-cli/tests/fi4_shapes.rs` | export | P3 |
| `t20` | `crates/mr-cli/tests/fi8_checklist.rs` | kit-text | P7 |
| `today_first_line` | `crates/mr-cli/tests/fi8_checklist.rs` | kit-text | P7 |
| `fj1_add_at5_seat_checks_no_fingerprints` | `crates/mr-cli/tests/fj1_add.rs` | export | P3 |
| `fj1_first_card_outputs_gain_only_j1_lines` | `crates/mr-cli/tests/fj1_guard.rs` | kit-base | P7 |
| `fj1_kit_addendum_check_line_names_parent` | `crates/mr-cli/tests/fj1_kits.rs` | export | P3 |
| `fj1_kit_at53_sheet_values_confirm_without_fingerprints` | `crates/mr-cli/tests/fj1_kits.rs` | export | P3 |
| `fj1_x2_unused_parent_seats_need_no_key` | `crates/mr-cli/tests/fj1_read.rs` | export | P3 |
| `fj2_root_outputs_gain_only_j2_lines` | `crates/mr-cli/tests/fj2_guard.rs` | kit-base | P7 |
| `gs_create_height31_output_unchanged` | `crates/mr-cli/tests/gs_items.rs` | kit-golden | P7 |
| `jf2_20_export_candidate_shows_own_fingerprint` | `crates/mr-cli/tests/jf2_items.rs` | export+text | P3,P4 |
| `jf2_48_export_wrong_parent_once` | `crates/mr-cli/tests/jf2_items.rs` | export | P3 |
| `jf2_7_create_checklist_passphrase_records_only` | `crates/mr-cli/tests/jf2_items.rs` | kit-text | P7 |
| `jf2_m1_export_candidate_marked_on_stdout_and_heir_file` | `crates/mr-cli/tests/jf2_items.rs` | export+text | P3,P4 |
| `no_pass` | `crates/mr-cli/tests/jf2_items.rs` | text | P2 |
| `jf3_6_export_restore_names_child` | `crates/mr-cli/tests/jf3_items.rs` | export | P3 |
| `jf3_nit_next_entry_on_the_card_but_not_derived` | `crates/mr-cli/tests/jf3_items.rs` | text | P4 |
| `jf3_nit_passphrase_flag_in_read_verbs_is_explained` | `crates/mr-cli/tests/jf3_items.rs` | text | P4 |
| `jf3_nit_zero_fingerprint_candidate_is_not_a_wrong_seed` | `crates/mr-cli/tests/jf3_items.rs` | export | P3 |
| `jf4_13a_hot_seat_missing_says_no_kit_holds_its_plate` | `crates/mr-cli/tests/jf4_items.rs` | text | P4 |
| `jf4_1m5_declared_child_line_is_flagged` | `crates/mr-cli/tests/jf4_items.rs` | export | P3 |
| `jf4_26_next_names_a_given_seed_of_the_entry_letter` | `crates/mr-cli/tests/jf4_items.rs` | text | P4 |
| `jf4_nit_j7n3_export_candidate_warning_has_a_next_step` | `crates/mr-cli/tests/jf4_items.rs` | export+text | P3,P4 |
| `jf4_r1_m3_checklist_keys_placeholders_stand_for_one_value_each` | `crates/mr-cli/tests/jf4_items.rs` | kit-text | P7 |
| `jf5_4b_seat_lines_file_name_typo_is_named` | `crates/mr-cli/tests/jf5_items.rs` | text | P4 |
| `jf5_q3_no_seed_header_does_not_advise_a_passphrased_seed` | `crates/mr-cli/tests/jf5_items.rs` | text | P4 |
| `jf6_n_j7_n2_export_seed_against_its_plate_says_it_signs_nothing` | `crates/mr-cli/tests/jf6_items.rs` | text | P4 |
| `jf6_s50_7_open_heir_kit_names_verify_then_export` | `crates/mr-cli/tests/jf6_items.rs` | kit-text | P7 |
| `jf7_r7_20_missing_hot_seat_names_the_re_derive_and_the_passphrase` | `crates/mr-cli/tests/jf7_items.rs` | text | P4 |
| `jf7_n_j7n1_verify_card_form_passphrase_gets_the_note` | `crates/mr-cli/tests/jf7_nits.rs` | text | P4 |
| `jf7_rr_b_n1_missing_hot_seat_names_no_other_verb` | `crates/mr-cli/tests/jf7_rr.rs` | text | P4 |
| `jf8_e_pr69_17_missing_hot_seat_names_its_plate_and_followed_hands_out` | `crates/mr-cli/tests/jf8_e_pr69.rs` | text | P4 |
| `jf8_pr64_2_bag_label_names_the_sheets_values` | `crates/mr-cli/tests/jf8_pr64.rs` | kit-text | P7 |
| `jf8_pr64_2_bag_label_passphrase_clause_names_the_value_sources` | `crates/mr-cli/tests/jf8_pr64.rs` | kit-text | P7 |
| `jf8_pr64_2_open_kit_note_names_its_values` | `crates/mr-cli/tests/jf8_pr64.rs` | kit-text | P7 |
| `jf8_rp_d8_the_record_offers_mk_encode_run_under_mk_gives_a_plate_the_verb_takes` | `crates/mr-cli/tests/jf8_runprint.rs` | export | P3 |
| `jf_verify_hot_parent_named_letter_refused` | `crates/mr-cli/tests/jf_wrong_seed.rs` | text | P2 |
| `jf_verify_sibling_same_letter_seed_text` | `crates/mr-cli/tests/jf_wrong_seed.rs` | text | P2 |
| `jf_verify_warnings_before_error` | `crates/mr-cli/tests/jf_wrong_seed.rs` | text | P2 |
| `m12_export_17th_seed_refused` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_cheap_wallet` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_child_discovery` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_child_entry_four_purposes` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_child_parent_conflict_warn` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_child_position` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_child_unconfirmed_label` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_flag_child` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_kind2_derivation` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_print_child_hint` | `crates/mr-cli/tests/m12_export_bundle.rs` | export | P3 |
| `m12_export_discovery_skip_exact_account` | `crates/mr-cli/tests/m12_export_fold.rs` | export | P3 |
| `m12_export_vec_a0_keyed_card` | `crates/mr-cli/tests/m12_export_keyed.rs` | export | P3 |
| `m12_export_fp_unmatched_candidates` | `crates/mr-cli/tests/m12_export_seating.rs` | export | P3 |
| `m12_export_tlv_seating_factor` | `crates/mr-cli/tests/m12_export_seating.rs` | export | P3 |
| `m12_export_vec_r21i1_no_child_tried` | `crates/mr-cli/tests/m12_export_seating.rs` | export | P3 |
| `m12_export_vec_stranger_seed` | `crates/mr-cli/tests/m12_export_seating.rs` | export | P3 |
| `m12_export_vec_tlv_factor_6_12_20_30` | `crates/mr-cli/tests/m12_export_seating.rs` | export | P3 |
| `m12_export_vec_two_parent` | `crates/mr-cli/tests/m12_export_seating.rs` | export | P3 |
| `m12_fold_usage_error_closed_list` | `crates/mr-cli/tests/m12_fold_e45.rs` | text | P4 |
| `m12_export_seatings_property_seed_in_group` | `crates/mr-cli/tests/m12_fold_e46.rs` | export | P3 |
| `m12_export_try_seatings_seed_in_group_emitted` | `crates/mr-cli/tests/m12_fold_e46.rs` | export | P3 |
| `m12_export_seatings_property_seed_fill_kept` | `crates/mr-cli/tests/m12_fold_r2.rs` | export | P3 |
| `m12_export_vec_seed_fills_letter_beside_plate` | `crates/mr-cli/tests/m12_fold_r2.rs` | export | P3 |
| `m12_golden_export_oh_history` | `crates/mr-cli/tests/m12_golden.rs` | text-snapshot | P4 |
| `m12_golden_export_oh_plates` | `crates/mr-cli/tests/m12_golden.rs` | text-snapshot | P4 |
| `m12_golden_export_try_seatings` | `crates/mr-cli/tests/m12_golden.rs` | text-snapshot | P4 |
| `m13a_create_print_closing_checklist` | `crates/mr-cli/tests/m13a_create_close.rs` | kit-text | P7 |
| `m13a_fold_r5_block_table_not_masked` | `crates/mr-cli/tests/m13a_fold_r5.rs` | kit-golden | P7 |
| `m13a_fold_r5_decaying_units_unchanged` | `crates/mr-cli/tests/m13a_fold_r5.rs` | kit-golden | P7 |
| `m13a_fold_r5_golden_create_unchanged` | `crates/mr-cli/tests/m13a_fold_r5.rs` | kit-golden | P7 |
| `m13a_fold_r5_nums_template_unchanged` | `crates/mr-cli/tests/m13a_fold_r5.rs` | kit-golden | P7 |
| `m13a_fold_r5_older12_template_unchanged` | `crates/mr-cli/tests/m13a_fold_r5.rs` | kit-golden | P7 |
| `m13a_fold_r5_role_beside_phrase_word` | `crates/mr-cli/tests/m13a_fold_r5.rs` | kit-golden | P7 |
| `m13a_fold_r5_stress_template_unchanged` | `crates/mr-cli/tests/m13a_fold_r5.rs` | kit-golden | P7 |
| `m13a_fold_r5_word1_block_line_kept` | `crates/mr-cli/tests/m13a_fold_r5.rs` | kit-golden | P7 |
| `m13b_fold_vec_partial_keyed_other_legs` | `crates/mr-cli/tests/m13b_fold_review.rs` | export | P3 |
| `corpus_drift_gate` | `crates/mr-cli/tests/m1_cli.rs` | corpus | P2,P3,P7 |
| `p13s_at4_passphrase_unchecked_runs` | `crates/mr-cli/tests/p13s_items.rs` | kit-text | P7 |
| `p13s_nofp_note_remint_chain_runs` | `crates/mr-cli/tests/p13s_items.rs` | export | P3 |
| `p13s_successor_step2_runs` | `crates/mr-cli/tests/p13s_items.rs` | kit-text | P7 |
| `pe_create_height_table_output_unchanged` | `crates/mr-cli/tests/pe_items.rs` | kit-golden | P7 |
| `pr31_create_checklist_passphrase_clause` | `crates/mr-cli/tests/pr31_heir_cards.rs` | kit-text | P7 |
| `pr31_create_default_heir_kit_sealed` | `crates/mr-cli/tests/pr31_heir_cards.rs` | kit-text | P7 |
| `pr31_create_executor_heir_kit` | `crates/mr-cli/tests/pr31_heir_cards.rs` | kit-text | P7 |
| `pr31_verify_seat_lines_failures` | `crates/mr-cli/tests/pr31_heir_cards.rs` | text | P4 |
| `pr37_verify_seat_lines_unagreed_line_names_each_seed` | `crates/mr-cli/tests/pr37_build_readings.rs` | text | P4 |
| `label_export` | `crates/mr-cli/tests/pr43_journeys_r5.rs` | kit-text | P7 |
| `pr43_bag_label_export_step` | `crates/mr-cli/tests/pr43_journeys_r5.rs` | kit-text | P7 |
| `pr43_executor_heir_note_export` | `crates/mr-cli/tests/pr43_journeys_r5.rs` | kit-text | P7 |
| `r5_1_export_no_seed_header_without_plates` | `crates/mr-cli/tests/pr43_journeys_r5.rs` | text | P4 |
| `r5_1_export_spend_line_no_seed_says_add_seeds` | `crates/mr-cli/tests/pr43_journeys_r5.rs` | text | P4 |
| `fix_pp_verify_passphrase_refused` | `crates/mr-cli/tests/pr51_build.rs` | text | P4 |
| `pr51_per_seed_checklist_line_card_form` | `crates/mr-cli/tests/pr51_build.rs` | kit-text | P7 |
| `pp_refused` | `crates/mr-cli/tests/pr51_build.rs` | text | P4 |
| `old_form` | `crates/mr-cli/tests/seeds_stdin/mod.rs` | kit-text | P7 |
| `sw1122b_holder_check_names_wrong_card` | `crates/mr-cli/tests/sw1122b_items.rs` | text | P4 |
| `passphrase_tail` | `crates/mr-cli/tests/w14s2_cli.rs` | kit-text | P7 |
| `w14s2_at4_bare_creator_runs` | `crates/mr-cli/tests/w14s2_cli.rs` | kit-text | P7 |
| `st_rr_08` | `crates/mr-cli/tests/w1p0_root_record.rs` | kit-text | P7 |
| `jf2_7_passphrase_hot_parent_with_seats` | `crates/mr-codec/tests/jf2_items.rs` | kit-text | P7 |
| `jf2_7_passphrase_seed_lines` | `crates/mr-codec/tests/jf2_items.rs` | kit-text | P7 |
| `jf3_m5_hot_seat_plate_fp_compared_with_child` | `crates/mr-codec/tests/jf3_items.rs` | export | P3 |
| `jf9_unengraved_verify_lines_name_card` | `crates/mr-codec/tests/jf_items.rs` | kit-text | P7 |
| `jf_seat_hot_parent_letter_not_exempt` | `crates/mr-codec/tests/jf_seating.rs` | text | P2 |
| `jf_seat_plate_seat_wrong_seed_refused` | `crates/mr-codec/tests/jf_seating.rs` | text | P2 |
| `jf_seat_record_disagree_names_record` | `crates/mr-codec/tests/jf_seating.rs` | text | P2 |
| `jf_seat_swapped_letters_refused` | `crates/mr-codec/tests/jf_seating.rs` | text | P2 |
| `jf_seat_wrong_passphrase_refused` | `crates/mr-codec/tests/jf_seating.rs` | text | P2 |
| `m10a_kit_vec_card_length` | `crates/mr-codec/tests/m10a_kits.rs` | corpus | P7 |
| `m10a_seat_a0_export_set_aside` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_a0_no_fp_letter_seed` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_child_declared_pins` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_extra_seeds_shared_letter_ok` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_hot_parent_fills_own_seat_divergent` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_no_fp_match_refused` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_prec_d_candidates_no_tlv` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_prec_d_drop_warning` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_seed_plate_disagree_warn` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_shared_letter_no_tlv_refused` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_shared_letter_tlv` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_unconfirmed_child_label` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_seat_vec_a0_keyed_card` | `crates/mr-codec/tests/m10a_seating.rs` | export+text | P2,P3 |
| `m10a_try_seatings_bound_checked` | `crates/mr-codec/tests/m10a_seating.rs` | export | P3 |
| `m10a_corpus_committed` | `crates/mr-codec/tests/m10a_seeds.rs` | corpus | P2,P3,P7 |
| `m9_guard_unengraved_text` | `crates/mr-codec/tests/m9_guard.rs` | kit-text | P7 |
| `m9_guard_unrecoverable_line_keys` | `crates/mr-codec/tests/m9_guard.rs` | kit-text | P7 |
| `pr37_seatkey_unagreed_line_fails_per_seed` | `crates/mr-codec/tests/pr37_seatkey.rs` | text | P4 |
| `pr41_placeholder_passphrase_holder` | `crates/mr-codec/tests/pr41_build.rs` | kit-text | P7 |
| `rr_text_legs` | `crates/mr-codec/tests/sitting.rs` | kit-text | P7 |
| `ms_w1t_glossary_unknown` | `crates/mr-sitting/tests/w1t_line.rs` | kit-text | P7 |
| `ms_w1t_skip_passphrased` | `crates/mr-sitting/tests/w1t_line.rs` | kit-text | P7 |

### Scan hits (existing tests and files that hold an old text and are not in the TSV)

The gate's `tests` stage greps `crates/*/tests` and `src/w1t_tests` for the old texts of items 4, 7 and 10 and requires each
(file, fn) outside the TSV in this table, with its disposition. Plan review r1's STOP-4 candidates and I-3's `pp_refused` are TSV
tests now (the spec's r1 fold), so no CANDIDATE row is left; a failing test outside the TSV and this table is a builder STOP.

| Scan file | Scan fn | Disposition |
|---|---|---|
| `crates/mr-cli/tests/b3_items.rs` | `co_pair` | helper of TSV test b3_at5_unchecked_runs (stands for its callers); re-expected with it at P7 |
| `crates/mr-cli/tests/fi8_checklist.rs` | `fi_checklist_t20_seeds_placeholder_names_other_seeds` | caller of TSV helper `t20` (fi8_checklist.rs:347; the helper stands for it); re-expected with it at P7 |
| `crates/mr-cli/tests/fj1_base/runs.json` | `<file>` | kit-base: captured base of a TSV kit-base test (fj1_guard / fj2_guard); item 10 texts replaced at P7, own commit |
| `crates/mr-cli/tests/fj2_base/runs.json` | `<file>` | kit-base: captured base of a TSV kit-base test (fj1_guard / fj2_guard); item 10 texts replaced at P7, own commit |
| `crates/mr-cli/tests/jf2_items.rs` | `jf2_6_create_seed_no_letter_named` | a create refusal that keeps the old tail (item 4: create and upgrade keep it); unchanged |
| `crates/mr-cli/tests/jf5_items.rs` | `jf5_6a_passphrase_parent_gets_the_child_route` | the old words are in a comment; the asserted text is unchanged; unchanged |
| `crates/mr-cli/tests/jf7_nits.rs` | `jf7_n_r1_upgrade_passphrase_gets_no_verify_note` | asserts the verify note is absent for upgrade; unchanged |
| `crates/mr-cli/tests/jf8_d_items.rs` | `jf8_d_parentage_seeds_you_hold_names_its_separator` | the parentage line's SEEDS_YOU_HOLD gloss (hotrun.rs:1403), unchanged by item 10 (final paragraph); unchanged |
| `crates/mr-cli/tests/jf_wrong_seed.rs` | `<top>` | a top-level const the TSV tests of this file use (jf_verify_*); re-expected with them at P2 |
| `crates/mr-cli/tests/pr45_build.rs` | `pr45_record_prints_and_checklist` | the parentage line's SEEDS_YOU_HOLD gloss (hotrun.rs:1403), unchanged by item 10; unchanged |
| `crates/mr-cli/tests/pr51_build.rs` | `m11_verify_flag_passphrase` | the const `PP_V1` (item 7 (g)'s old refusal, pr51_build.rs:889), written after this fn and read by TSV helper `pp_refused` and TSV test `fix_pp_verify_passphrase_refused`; re-expected with them at P4 |
| `crates/mr-cli/tests/pr51_build.rs` | `pr51_checklist_gloss_no_has_no_passphrase_clause` | the parentage line's gloss, unchanged by item 10; unchanged |
| `crates/mr-cli/tests/pr51_build.rs` | `pr51_record_mint_passphrase_yes_mints` | the parentage line's gloss, unchanged by item 10; unchanged |
| `crates/mr-cli/tests/snapshots/cli_tests__m12_golden__export_oh_history.snap` | `<file>` | insta snapshot compared by TSV test m12_golden_*; re-blessed at P4 (item 7 (c)), own commit |
| `crates/mr-cli/tests/snapshots/cli_tests__m12_golden__export_oh_plates.snap` | `<file>` | insta snapshot compared by TSV test m12_golden_*; re-blessed at P4 (item 7 (c)), own commit |
| `crates/mr-cli/tests/snapshots/cli_tests__m12_golden__export_try_seatings.snap` | `<file>` | insta snapshot compared by TSV test m12_golden_*; re-blessed at P4 (item 7 (c)), own commit |
| `crates/mr-cli/tests/snapshots/gs__create_height31_out.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__block_table_seeds.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__decaying_create.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__nums_create.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_create.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_tr_create.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__role_vault.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__stress_create.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/m13a_fold_r5__word1_abandon.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/snapshots/pe__create_height8_out.txt` | `<file>` | kit-golden file compared whole by a TSV kit-golden test; item 10 texts replaced at P7, nothing else, own commit |
| `crates/mr-cli/tests/synopses.txt` | `<file>` | a comment line about the old build; unchanged |
| `crates/mr-codec/tests/vectors/m10a_kit_vec_card_length.json` | `<file>` | corpus vector; regenerated with `mr vectors --out crates/mr-codec/tests/vectors` at the step that changes it |
| `crates/mr-codec/tests/vectors/m10a_refuse_seat_keyed_needs_fingerprint.json` | `<file>` | corpus vector; regenerated with `mr vectors --out crates/mr-codec/tests/vectors` at the step that changes it |
| `crates/mr-codec/tests/vectors/m10a_refuse_seat_no_fingerprint_match.json` | `<file>` | corpus vector; regenerated with `mr vectors --out crates/mr-codec/tests/vectors` at the step that changes it |
| `crates/mr-codec/tests/vectors/m10a_refuse_seat_seed_plate_disagree.json` | `<file>` | corpus vector; regenerated with `mr vectors --out crates/mr-codec/tests/vectors` at the step that changes it |
| `crates/mr-codec/tests/vectors/m10a_seat_vec_a0_keyed_card.json` | `<file>` | corpus vector; regenerated with `mr vectors --out crates/mr-codec/tests/vectors` at the step that changes it |

## Build impact map

Each BI is a FOLLOWUPS line (`owed-to-build`), closed by the GREEN commit of the step named (R7). The gate checks that no row of
an item lands after the step that closes it.

| BI | Closed at | Owed id | Parts |
|---|---|---|---|
| BI-1 | P2 | `pp-mr-read-verbs-bi-1` | items 1 to 3: flags, reading order, byte rule, refusals (rows land at P1 and P2: the one row that needs item 4's text closes it) |
| BI-2 | P2 | `pp-mr-read-verbs-bi-2` | item 4: the template in four verbs and the three other clauses |
| BI-3 | P3 | `pp-mr-read-verbs-bi-3` | item 5: export's fingerprint refusal (its flag-using rows need item 6, so it closes with items 5 and 6 together) |
| BI-4 | P3 | `pp-mr-read-verbs-bi-4` | item 6: `--accept-unconfirmed-seeds`, kit line, scan line, API field |
| BI-5 | P4 | `pp-mr-read-verbs-bi-5` | items 7 and 8: texts, spend-line flags, API docs and stub (fields land at P1 and P3), TSV text tests, corpus |
| BI-6 | M | `pp-mr-read-verbs-bi-6` | the toolkit manual `mr` chapter, `cli-subcommands.list`; the pin moves at P8 |
| BI-7 | P8 | `pp-mr-read-verbs-bi-7` | TRACE section and Rule cells (rows added at each step's RED commit), the two allowlist entries dropped |
| BI-8 | P8 | `pp-mr-read-verbs-bi-8` | the WORDING_REVIEW row: the coordinator files it before the build PR is offered for merge |
| BI-9 | P7 | `pp-mr-read-verbs-bi-9` | item 10: kit, checklist, procedure and mr-sitting texts; spec sites; kit-text, kit-golden, kit-base tests |
| BI-10 | P6 | `pp-mr-read-verbs-bi-10` | item 11: the parentage form, (e)'s two texts, the library's read-once value (its first row, `pp_rv_verify_hot_record_flag_taken`, and the seat-lines row are GREEN at P1) |
| BI-11 | P5 | `pp-mr-read-verbs-bi-11` | item 12: the warning |

## Open points (none left open after plan review r1)

Plan review r1 answered the five STOPs; the r1 fold applied them: STOP-1 option (a) (the spec's "Tests that change" now says one
re-expect commit per step; R4 gives each step's commit order); STOP-2 option (a) (guard rows with their mutants, R3's list);
STOP-3: the spec now has a row for each gap G1 to G13 (G13 is item 11 (e), review I-2), so no coverage owner is a gap;
STOP-4: the four real candidates and the twelve `pp_refused` callers are TSV tests; STOP-5: `pp_rv_items.rs` kept.

| Gap | Sentence | Recommended row (expected output is the spec's, the name and fixture are the spec author's) (empty: every gap G1-G13 has its row, below) | |---|---|---|

The gaps and the rows that close them: G1 `pp_rv_export_child_takes_passphrase` (with `pp_rv_extra_seed_letter_valid`); G2 the
four `pp_rv_help_*_flags` rows, `pp_rv_help_export_accept`, `pp_rv_help_verify_passphrase_line`; G3 the three
`pp_rv_order_*` rows; G4 `pp_rv_file_leading_space_kept`; G5 `pp_rv_extra_seed_letter_valid`; G6
`pp_rv_export_fp_letter_order`, `pp_rv_export_fp_before_zero_same_letter`; G7 `pp_rv_export_cards_first_refuses`; G8
`pp_rv_export_next_same_arguments`; G9 `pp_rv_export_stem_carries_passphrase_flag`; G10 `pp_rv_root_procedure_words`; G11
`pp_rv_at14_fp_card_no_nofp_sentence`, `pp_rv_at5_fp_card_no_nofp_sentence`; G12 `pp_rv_lib_entry_without_flag_names_passphrase`,
`pp_rv_lib_parentage_value_read_once`, `pp_rv_lib_parentage_other_seed_no_flag`; G13 `pp_rv_parentage_given_wrong_warning`,
`pp_rv_parentage_given_wrong_refusal`.

## What the gate does and does not cover

`scripts/plan-gate-mr-read-verbs.sh coverage|rows|tests|red|all|selftest` (no stage or an unknown one exits 2). It checks:
every section 18 and E107 unit has a coverage row and every quote occurs in the spec; the Rows, Tests, BI and Gaps tables
against the spec and the TSV; the scan of existing tests; and every gated row run on an `mr` built from master's code
through the spec gate's `red` stage (Today holds, Expected fails). It does NOT cover: the build; the mutants; whether a row's
step is right beyond R5's mechanical cases; the printed nextest filters and their counts; the terminal row and the harness,
in-process and build rows (no `mr` can run them today); the manual, WORDING_REVIEW, TRACE and CI; completeness of the TSV and
the scan list (the scan's patterns are hand-picked old phrases); that an owner cell's rows really exercise its sentence.
