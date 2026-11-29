**⚠ r1: 0C/13I/6M/1N**

# Review r1: plan PR 139 "excise gift" (design/PLAN_gift_excision.md)

Reviewer: Opus, medium effort, round 1 (whole artifact). Worktree
/scratch/code/shibboleth/mr-gift-excision-plan-r1, head 0697b846 (author
commits 47582edd, 0697b846). Spec baseline: master 4fdd5bd6 §14.
All findings are [plan] (round 1, no fold yet).

## Findings

### I-1 [plan] `red-green` misparses nextest 0.9.140 output: the check cannot pass in `red` mode and passes in `implementation` only by luck of scheduling
`scripts/plan-gift-excision-check.py:164`. The regex
`^\s+(PASS|FAIL|SIGABRT|SIGSEGV)\s+\[[^\]]*\]\s+\S+\s+(\S+)\s+(\S+)` assumes one
token between the duration and the binary. nextest 0.9.140 (the installed one)
prints a right-aligned counter, `PASS [   0.277s] ( 207/4500) mr-cli::cli_tests
fi6_create_root::fi_create_root_t6_no_role_form`; for every test numbered below
1000 the counter is two tokens, so group 3 is the binary (`mr-cli::cli_tests`)
and the test is recorded as `cli_tests`. Measured on the author's own
`implementation` log (`/scratch/cache/gift-excision-plan-logs/test.log`, 4500
PASS lines): the regex records 3502 names (tests 1000-4500 plus `cli_tests`);
`fi_create_root_t6_no_role_form` (line 211, `( 207/4500)`) is reported "not
run" although it ran and passed. The author's report lists that FAIL as the
expected RED of master; it is a parser fault. Consequences: (a) `red` mode runs
a filtered set of 58 tests, so the counters of positions 1-9 are `( N/58)`
(two tokens; measured: a 13-test run printed `( 1/13)` .. `( 9/13)` then
`(10/13)`), and those nine rows read "not run": P1 step 5 can never see its
expected outcome; (b) `implementation`
mode passes only if all 40 named rows happen to be scheduled at position 1000
or later, so a correct build can FAIL step 10 (and a later nextest format change
can silently drop rows). TIMEOUT is also not matched (a hung RED row reads "not
run", which still fails closed).
Fix (run on the author's log: 4499 distinct names, `fi_create_root_t6_no_role_form`
= PASS, no binary names recorded): replace the regex with
`^\s+(PASS|FAIL|SIGABRT|SIGSEGV|TIMEOUT)\s+\[[^\]]*\]\s+(?:\(\s*\d+/\d+\)\s+)?(\S+)\s+(\S+)`,
and add a self-test of `redgreen` over a three-line fixture holding a `(  1/58)`,
a `( 207/4500)` and a `(1000/4500)` line.

### I-2 [plan] `gate red` cannot pass after a correct P1: `plan-inventory` and `plan-inventory-tests` fail by design
`scripts/plan-gift-excision-gate.sh:50-51` run both inventory checks in every
mode; PLAN L41-42 says "Do not touch `design/w14s2-plan-existing-tests.json`
yet" and P1 rewrites 27 of the 32 red rows plus the 3 renamed controls, all of
which hold a `body_sha256` row in that json (measured: 27 red, 5 control and
17 deleted names are json rows). `scripts/w14s2-plan/inventory.py:240` then
raises "preserved test body changed". Run on a scratch copy of 0697b846 with
one comment line added to `w14s2_help_lines`'s body:
`python3 -I scripts/w14s2-plan/inventory.py` -> "FAIL: preserved test body
changed: w14s2_help_lines", exit 1; `python3 -I
scripts/w14s2-plan/test_inventory.py` -> "FAILED (errors=2)". So P1 step 5's
`gate red` prints `GATE red: FAIL` on a correct RED commit, and the plan never
says what the gate's final line should be. An implementer either STOPs or
"fixes" by recomputing hashes in P1 (forbidden by L41-42).
Fix: gate.sh, move lines 50-51 into the `plan)` and `implementation)` arms and
in `red)` print `SKIP plan-inventory (body hashes are recomputed in P2 step 8)`;
PLAN step 5 add "and the gate's last line is `GATE red: PASS`".

### I-3 [plan] P3's printed `gate plan` fails after P2 (plan-count is hard-coded to 127)
PLAN L61-62: "P3 ... then `gate plan` again (quotes move)". Gate L53-54: the
`plan` arm runs `plan-count 127`, but P2 step 8 leaves the json at 110 rows.
Run on a scratch copy with the 17 deleted-test rows removed (110 rows):
`python3 -I scripts/plan-gift-excision-check.py plan-count 127` -> "plan-count:
110 rows, expected 127 / FAIL: plan json row count", exit 1. The P3 command as
printed fails on a correct build; also P3 edits spec and FOLLOWUPS text after
the GREEN commit, so only `gate implementation` re-checks everything that P3
can break (coverage, trace-quote on moved quotes, docs CI).
Fix: PLAN L61-62 read "then run `gate implementation` once to a file; every
check PASS (the P3 docs edits can move quotes)". Optionally give `plan-count`
in the `plan` arm `${PLAN_ROWS:-127}`.

### I-4 [plan] the three new TRACE rows: their trace-runs class, place and quote are undecided (implementer must choose)
PLAN L38-40: "add them to TRACE with a quote of the spec sentence they test".
Run: on a scratch copy, three rows inserted after `w14s2_role_unknown_text`
(quotes taken from §14 Build impact 1-3) pass `trace-quote-check.py` (exit 0)
but `python3 -I scripts/trace-runs-check.py` fails: "UNLISTED: TRACE L7723
w23_help_text_clean [quote]: looks printed and the rows list does not hold it:
add [..., "printed"] to scripts/trace-runs-rows.txt (then its test must run the
printed command), or [..., "not printed"]". The plan never names
`scripts/trace-runs-rows.txt`, nor which class each `w23_*` row takes, nor the
Section/Line/Quote/P-or-O/phase cells, nor where the rows go. Choosing
"printed" for a help-text row makes trace-runs demand a printed-command run the
row cannot have; both RED and GREEN `trace-runs` depend on the choice.
Fix: PLAN step 3 decide each row literally, e.g. "Insert after the
`w14s2_role_unknown_text` row: `| §14 *Build impact* | L<line> | "<quote>" |
<the section 3 expected text> | P | W23 | w23_role_value_refused | |` with quote
"unknown role (creator, heir, cosigner, executor or helper); write `--role
NAME=ROLE[:LETTERS]`"; `w23_preset_value_refused` quote "exits 1 with the
unknown-preset refusal"; `w23_help_text_clean` quote "print no \"gift\"" class
O. Add `["w23_help_text_clean", "not printed"]` to
`scripts/trace-runs-rows.txt`" (the reviewer ran these three quotes: trace-quote
exit 0; with the rows entry trace-runs then reports only the master baseline).

### I-5 [plan] "Keep the 18 deleted tests in place (they still pass)" is false once step 1 moves the shared helpers: `gate red` fails on two deleted rows
PLAN L29-30 (step 1: move every one of the 70 fixtures and helpers, which
include `qsgf`, `qsga`, `qsg_args`, `rg1`, `rg1_run`, `x_run`, `notes_at`,
`qgf_roles_args`, `preset_run_args`, `gift_plan`) vs L41 (step 4: "they still
pass") and L43-44 / gate L65 (`red-green ... control+delete` must PASS). 11 of
the 18 deleted tests call one of those helpers (measured by scanning their
bodies: e.g. `w14s2_gift_later_plate_check_runs` uses `qsgf`+`qsga`,
`w14s2_gift_presets` `preset_run_args`+`qsgf`, `w14s2_plan_gift_never`
`gift_plan`). Run on a scratch copy of 0697b846 (old production code) with only
the move TRACE L7642-7650 decides for QSG/QSGA (`dana=gift:A` ->
`dana=cosigner:A`, `erin=gift:H` -> `erin=cosigner:H`):
`w14s2_gift_every_seat_recovery_runs` FAIL, `w14s2_gift_later_plate_check_runs`
FAIL (4 others PASS). So a faithful P1 makes `red-green` report "delete ...:
FAIL, expected PASS", and the plan's only remedies are a STOP or keeping a gift
copy of the helpers (which the residue rule then has to tolerate).
Fix: PLAN step 4 read "Delete the 18 tests of section 4 in this commit (their
helpers move in step 1); their `body_sha256` rows go in P2 step 8"; step 5 read
"the 5 control rows PASS, counts 0, 5, 32, 3"; step 7 read "Delete everything
only the deleted tests used"; gate L58 `run count-delete count delete 0` and
L65 `run red-green python3 -I $chk redgreen "$out" red+new control`, with
L63-64's filter `red+new+control`. (Ran: `python3 -I
scripts/plan-gift-excision-check.py filter red+new+control` prints a 40-name
filter; `redgreen <log> red+new control` parses.)

### I-6 [plan] the gate's `manual-lint` fails as printed, lints the old manual, and checks nothing of Build impact 11
`scripts/plan-gift-excision-gate.sh:95` runs `bash docs/manual/tests/lint.sh`
with no arguments. Ran in a scratch clone of the toolkit at the pin
(c2b09861): `docs/manual/tests/lint.sh: line 37: SRC_DIR: SRC_DIR is
required`, exit 1. So with `TOOLKIT_REPO` set, `GATE implementation` always
FAILs. Three further faults: (a) without `MR_BIN` the lint skips every `mr` line
(CI's job, ci.yml L384-399, passes `MR_BIN` and fails on "MR_BIN unset"); (b)
the default rev is `ci/toolkit-manual.rev` (c2b09861, the OLD chapter), and the
plan (P4: "the manual PR merges first, then ... the pin moves in the landing")
never tells the implementer to set `TOOLKIT_LINT_REV` to the manual PR's head,
so step 10 lints the pre-excision chapter; (c) the excision removes no flag, so
the flag lint passes on the unchanged chapter: nothing checks the 61
`gift|birthday` lines of `45-mr.md@368ec33a` (counted) go. Coverage tsv L74 and
PLAN L241 still claim Build impact 11 is covered by `check:manual-lint`. The
gate also runs `git checkout --detach` inside the user's own toolkit checkout.
Fix: replace gate L94-98 with (ran it: against mr built at 0697b846 and the
toolkit at c2b09861 it prints `[lint] OK`, exit 0; cspell needs the `cd`):
`if [ -n "${TOOLKIT_REPO:-}" ]; then run manual-lint bash -c 'set -euo pipefail;
cargo build -q --locked --bin mr; m="$TOOLKIT_REPO/docs/manual"; t=$(mktemp -d
"$CARGO_TARGET_DIR/manual-mr-tests.XXXXXX"); cp -R "$m/tests/." "$t/"; grep -E
"^mr( |$)" "$m/tests/cli-subcommands.list" > "$t/cli-subcommands.list"; cd
"$m"; bash "$m/tests/lint.sh" SRC_DIR="$m/src" TESTS_DIR="$t" MNEMONIC_BIN=true
MD_BIN=true MS_BIN=true MK_BIN=true MR_BIN="$CARGO_TARGET_DIR/debug/mr" >
"$t/lint.log" 2>&1; ! grep -q "MR_BIN unset" "$t/lint.log"'; run
manual-residue bash -c '! grep -n -i -E "gift|birthday"
"$TOOLKIT_REPO/docs/manual/src/40-cli-reference/45-mr.md"'; else echo "SKIP
manual-lint, manual-residue (set TOOLKIT_REPO to a toolkit checkout at the
manual PR's head)"; fi` (manual-residue ran at 368ec33a: exit 1, as RED should),
and PLAN P4 add "run `gate implementation` with `TOOLKIT_REPO` a checkout of
the manual PR's head; both PASS before that PR merges". Tsv L74 add
`check:manual-residue`.

### I-7 [plan] not every "rewritten" row can be RED: a row whose TRACE output is unchanged passes on old code, and the plan's remedy ("fix the test") has nothing to assert
PLAN L44-46 ("A rewritten row that PASSES here is a vacuous test: fix the test,
never the expectation") and L85-86 ("Every row is RED after P1 because the old
code still prints the old text or still accepts gift"); gate L65 requires every
`red` row to FAIL. `w14s2_upgrade_flag_accept_creator_cannot_spend` (PLAN L109)
is a flag row whose TRACE expected output did not change in PR 138 (only its
Quote did: `git diff fb3fbfcc 4fdd5bd6 -- design/TRACE_mr_v0_1.md` shows the
same "taken, exit 0 (row `w14s2_wloud_upgrade`)"); its body change is the
fixture, U1's roles per TRACE L7715-7718 (`dana=cosigner:H` for
`dana=gift:H`). Ran on a scratch copy (old production code, that one line
changed): `w14s2_upgrade_flag_accept_creator_cannot_spend` PASS. So a faithful
P1 fails `red-green`, and "fix the test" asks the implementer to invent an
assertion TRACE does not hold (forbidden by L72-74 "This plan decides none of
them"). Other rows whose change is a fixture or a Quote only are at the same
risk (candidates: `w14s2_shapes_name_not_on_card`, `w14s2_refuges_block_multi`,
`w14s2_shapes_name_refusals`, `w14s2_carry_over_no_names`); the plan never
measured which of the 32 can be RED.
Fix: the plan author measures each of the 32 rows with its TRACE fixture
against unmodified production before freezing the kinds, and gives every row
that passes there a new tsv kind `fixture` (GREEN at RED and GREEN; gate red
`redgreen "$out" red+new control+fixture`, implementation
`red+new+control+fixture`, coverage `want` gains its count). PLAN L44-46 read:
"A `red` row that passes here is reported (a STOP), never edited to fail."

### I-8 [plan] how the two `runs.json` files change is undecided, and the plan describes their content wrongly
PLAN L52 "Re-bless ... both `runs.json`" and L170-172 "(epoch-0 and epoch-1
entries use `--role bob=heir:H`, FOLLOWUPS `gift-excision-runs-owed` (1) and
(3))". Measured: the files have no epoch-0/epoch-1 entries (keys `addwait`,
`heir`, `j1`, `j3`, `oh`, `p35`, ... in fj1; `j1`, `j1c`, `j2c`, `j3b`, ... in
fj2); `gift-excision-runs-owed` (FOLLOWUPS L6555-6563) is about the three
renamed `w14s2_fixed_advice` tests, not these files. Their gift text is two
printed forms in 19 runs' stdout: "an heir or gift role not named is sealed"
(re-mint note) and the privacy note's ", a gift preset's executor lock
`after(1312560)` plus the same,". There is no "re-bless" mechanism: the files
are the base captures of `fj1_capture_base` / the fj2 capture (`#[ignore]`,
`FJ1_CAPTURE=1` / `FJ2_CAPTURE=1`), whose doc says "run once ... at the RED
step ... and never again"; recapturing at the GREEN head would replace every
base output and blind the fj1/fj2 guards. The implementer must choose between
recapture and hand-edit.
Fix: PLAN L52 and L170-172 read "the two `runs.json` files: hand-edit, never
recapture: replace each `an heir or gift role not named is sealed` with `an
heir role not named is sealed` (§5c, D5) and each `, a gift preset's executor
lock \`after(1312560)\` plus the same, and heir 1` with `, and heir 1` (§7
*Privacy*'s E63 text)". Ran on a scratch copy: both files then hold 0 "gift",
parse as JSON, 19 lines change in each direction, and both new texts are the
spec's (the privacy text matched after whitespace normalisation).

### I-9 [plan] deferred minor r2-M1 is applied to the wrong spec sentence, writing a false statement into §14
PLAN L213-215: "r2-M1 (spec §14 Tests that change, data row for `runs.json`:
add '(for the epoch-0 and epoch-1 entries, `--role bob=heir:H`, as FOLLOWUPS
`gift-excision-runs-owed` items (1) and (3) say)')". FOLLOWUPS
`gift-excision-r2-m1` (L6624) places that text at "SPEC L36514 ... the build
moves its body to the fixture named above", the *Renamed* paragraph (§14 L81 of
the section at master 4fdd5bd6), where it names the fixture of
`w14s2_fixed_epoch0_destination_runs` and `w14s2_fixed_epoch1_destination_runs`.
Applied to the Data row as the plan says, the normative spec would claim the
`runs.json` files have epoch-0/epoch-1 entries that take `--role bob=heir:H`
(they have neither, I-8).
Fix: PLAN L213-215 read "r2-M1 (spec §14 *Renamed*, after 'the build moves its
body to the fixture named above': add '(for the epoch-0 and epoch-1 entries,
`--role bob=heir:H`, as FOLLOWUPS `gift-excision-runs-owed` items (1) and (3)
say)', FOLLOWUPS `gift-excision-r2-m1`'s own fix text)".

### I-10 [plan] Build impact 6's dead-branch deletions have no check: a build that keeps `Kit::every_seat`, `no_plate` and `bag_plates` passes every gate step
Spec §14 Build impact 6 (section L223-231): "`Kit::every_seat` ... is deleted,
with every branch that served an heir-kind kit holding every seat ...:
`bag_label`'s `no_plate` parameter and branch, the open mode's no-`--keys`
form, and `heir_plate_check_chain`'s `bag_plates` parameter and false branch".
These branches are unreachable (D2), so no test can fail when they stay, and
none of their identifiers holds "gift", so `residue-src` cannot see them.
Coverage tsv L69 nevertheless maps Build impact 6 to five kit rows plus
`check:residue-src`, and PLAN L195-197 lists the deletion with no check; the
gate's "Not covered" line (L13-18, L101) does not admit the gap. Measured at
0697b846: the three identifiers occur 10 times in `crates/mr-codec/src`
(kits.rs 4, chainrun.rs 3, error.rs 2, rootrun.rs 1).
Fix: gate.sh `implementation)` add `run dead-branches bash -c '! grep -rn -w -E
"every_seat|no_plate|bag_plates" crates/mr-codec/src crates/mr-cli/src'` (ran at
0697b846: exit 1, the RED it should be), tsv L69 add `check:dead-branches`,
and the "Not covered" line add "the open mode's no-`--keys` form (kits.rs
L3288-3296 at fb3fbfcc; no identifier to grep: whole-diff review)".

I-6 addendum (this session): re-ran the fix block as printed (mr built at
0697b846 into its own target, toolkit scratch clone at c2b09861): `[lint] OK`,
exit 0; the manual-residue line exits 1 there (gift lines present), the RED it
should be. Build impact 11 also says "the chapter's doc-flag-lint and its
mutation test run as CI does"; the mutation test is the toolkit's
`ci/doc-flag-lint.test.sh` (toolkit `manual.yml` L193-203 at 368ec33a, mr via a
stub), which only the toolkit PR's CI runs. Add to the P4 fix: "the manual PR's
`manual` job, including `Mutation-test the flag lint (ci/doc-flag-lint.test.sh)`,
is green on its head before it merges".

### I-11 [plan] the three renamed rows are GREEN controls in the plan but RED rows in the spec (Build impact 12), and the plan raises no STOP
Spec §14 Build impact 12 (SPEC L36716-36718): "every row this PR rewrote or
renamed is the build's RED row, GREEN in the same build". PLAN L35 ("They are
GREEN controls both before and after"), L138-139 and tsv L20-22 (kind
`control`) make the 3 renamed rows controls, and gate L65 requires them to
PASS at RED. The plan's §2 says "This plan decides none of them" and the
project rule is "where the plan and the spec disagree, the plan is the defect";
§9 lists no STOP and §10 no observation for it. The renamed epoch-0/epoch-1
tests assert addresses through `Fixture::new` (w14s2_fixed_advice.rs L408-441,
roles at L70), not any gift text, so on the old code with `bob=heir:H` they
can pass and cannot be RED; the spec item is then unsatisfiable as written and
the implementer must choose between the spec and the plan.
Fix: PLAN §9 add "STOP 3: §14 Build impact 12 calls the 3 renamed rows RED
rows; with their new fixtures they assert no gift text and pass on the old
code, so the plan runs them as GREEN controls. Owed: an erratum to Build
impact 12 reading 'every row this PR rewrote is the build's RED row; the 3
renamed rows are GREEN before and after'." (Same class as I-7, which covers
rewritten rows.)

### I-12 [plan] Build impact 12's "the matched count is quoted in the GREEN commit" has no step
SPEC L36716-36718 and FOLLOWUPS `gift-excision-build-impact` (12) ("run by
exact name, the matched count quoted"); project CLAUDE.md phase close ("the
matched count quoted against TRACE in the phase-close commit"). PLAN P2 step 10
says only "Run `gate implementation` once to a file. Every check PASS." and
nothing tells the implementer to quote the counts, so FOLLOWUPS (12) closes
without its evidence.
Fix: PLAN step 10 add "and quote the gate's `count red`, `count new` and `count
control` lines (`matched 32`, `matched 3`, `matched 5`) and its `redgreen:`
line in the GREEN commit message; that commit sets FOLLOWUPS
`gift-excision-build-impact` (12) closed".

### I-13 [plan] `gate implementation` claims "full CI commands" but omits five CI steps, two of them on surfaces this build changes
Gate L7-8 ("full CI commands") and RULES "Build gate = full CI". Missing from
gate L67-99: ci.yml `test` job "Required typed API tests are compiled and
selected" (`test_w14s2_api_inventory.py`, then `w14s2-api-inventory.py
--nextest-json`; Build impact 7 removes typed API variants and rewrites
`w14s2_typed_matches_print`); "Required FIXED advice tests are compiled and
selected" (`test_w14s2_fixed_inventory.py`, then `w14s2-fixed-inventory.py
--filter` / `--nextest-json`; the gate runs only the static
`w14s2-fixed-inventory.py`, while Build impact 9 moves the three renamed FIXED
tests); trace.yml's `test_trace_quote_check.py`, `test_trace_runs_check.py`,
`check-w14s2-fixed-spec.py`, `test_w14s2_fixed_spec.py` and `bash -n
scripts/gate-w14s2-fixed.sh` (P3 edits spec text). A build that breaks any of
these passes the gate and goes red in CI.
Fix: gate.sh `implementation)` add, after `run doc ...` (ran all five at
0697b846 with their own CARGO_TARGET_DIR and GATE_LOG_DIR: PASS each):
`run api-inventory-test python3 -I scripts/test_w14s2_api_inventory.py`;
`run api-inventory bash -c 'cargo nextest list --locked --workspace
--all-targets --all-features --message-format json > "$GATE_LOG_DIR/api-tests.json"
&& python3 -I scripts/w14s2-api-inventory.py --nextest-json
"$GATE_LOG_DIR/api-tests.json"'`; `run fixed-inventory-test python3 -I -X utf8
scripts/test_w14s2_fixed_inventory.py`; `run fixed-inventory-compiled bash -c
'f=$(python3 -I -X utf8 scripts/w14s2-fixed-inventory.py --filter) && cargo
nextest list --locked --workspace --all-targets --all-features --message-format
json -E "$f" > "$GATE_LOG_DIR/fixed-tests.json" && python3 -I -X utf8
scripts/w14s2-fixed-inventory.py --nextest-json "$GATE_LOG_DIR/fixed-tests.json"'`;
`run trace-selftests bash -c 'python3 -I scripts/test_trace_quote_check.py &&
python3 -I scripts/test_trace_runs_check.py && python3 -I
scripts/check-w14s2-fixed-spec.py && python3 -I scripts/test_w14s2_fixed_spec.py
&& bash -n scripts/gate-w14s2-fixed.sh'`.

## Minors and Nits

- M-1 [plan] PLAN L34 "give them their new bodies (executor or heir roles ...)": `w14s2_fixed_seatless_creator_runs` takes `bob=cosigner:A` (SPEC L77-78, FOLLOWUPS `gift-excision-runs-owed` (2)); heir there hits the every-seat refusal and the control fails closed (a STOP). Fix: "(`bob=heir:H` for epoch0/epoch1; `--role alice=creator --role bob=cosigner:A --accept-creator-cannot-spend` for seatless_creator)".
- M-2 [plan] PLAN L29-30 "70, listed in section 5": section 5 lists about a dozen; the 70 are in SPEC §14 *Fixtures and helpers* (s14 L99-136). Fix: point there.
- M-3 [plan] `plan-gift-excision-check.py:110-115` `enclosing()` attributes a file-level line to the preceding fn; ran: a `const STALE: &str = "bob=gift:H";` after `w14s2_role_parse_codec` is attributed to it, so `residue` allows it. Needs a stale gift item placed after an allowed fn. Fix: stop the upward scan at a line matching `^\S` that is not `fn`/`}`.
- M-4 [plan] tsv L80 and PLAN L236 cover E63 item 5 (FIXED neutral) with `w14s2_fixed_epoch1_destination_runs`, which asserts no FIXED text; the FIXED item is asserted via `fixed_item` (w14s2_fixed_advice.rs L364, L373, L403, L458, L1178: `w14s2_fixed_all_fixed` and others). Covered in effect by `residue-src`'s birthday rule; name the real rows.
- M-5 [plan] FOLLOWUPS closing is stated only for Build impact 1-8 (PLAN L49-50); items 9, 10, 12, `gift-excision-runs-owed` (1)-(3) and the deferred-minor statuses P3 applies have no named closing commit (the RULES default, GREEN commit, decides 9/10/12/runs-owed).
- M-6 [plan] `w23_preset_value_refused` "with the fixture keys" (PLAN L129) names no fixture; write "Q, K0 and K1 (as `w14s2_preset_menu`)".
- N-1 [plan] check.py L76 `secs.replace("Build impact 1 ", "Build impact 1 ")` is a no-op.

## Provenance and not run

Round 1: all findings are on the author commits 47582edd and 0697b846 (plan
author model and effort are not recorded in the author report; no fold yet).
Not run: `gate red` (needs the P1 commit), the regtest rows, the toolkit
`doc-flag-lint.test.sh` (toolkit-side). This report was resumed from an
earlier attempt's partial file; I re-verified I-1 (regex on the author's
test.log: 4499 names with the fix, `fi_create_root_t6_no_role_form` PASS),
I-2 (inventory.py L226/L240), I-3 (gate L54), I-6 (fix block re-run), I-7
(TRACE diff: expected unchanged), I-9 (FOLLOWUPS r2-m1 text) and I-10 (counts)
myself; I-4, I-5 and I-8 rest on the earlier attempt's runs, with the
mechanism checked by reading the cited lines.

C / I / M / N: 0 / 13 / 6 / 1
