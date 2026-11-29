**⚠ r1: 0C/11I/12M/2N** (Claude Opus 5.5, claude-opus-5-5)

# Review r1: W1 phase-0 build plan

Reviewer: Claude Opus 5.5 (claude-opus-5-5), agent type reviewer, 2026-11-16. Brief:
`coordinator/briefs/review-w1-phase0-plan-r1.md`. Read-only at mr `design/refugium-os` be679e247
(crates equal to master 4e927cc7). Round 1: no prior fix commit; every finding is from the artifact
as authored (plan: Claude Sonnet 5.5 medium, a0af2d05f; fold: Claude Haiku 5.5, 392df9a2c).

## Findings (appended as found)

### I-1 [plan] `ms_child_pass_both_letters_own` (ii) expects exit 1; the shipped default-walk rule gives 0

Location: `design/PLAN_w1_phase0.md:208-213` (row text, "(ii) exit 1").

The command is `mr child --check --network signet <J1pp's card>`, no `--letters`: a default walk. In
(ii) B matches after its re-check and D still fails. §14.9 item 4 ("Match": "`<L>` is a matched letter
from here on, exactly as one whose bare child matched") and item 5 ("the shipped scheme, unchanged")
put the run in exactly the state of `ms_child_pass_default_walk` (a), which the spec row says exits
0 with K70's line for D. Shipped `child.rs:276-285` prints K70 for an unnamed failing letter of a
default walk without setting `bad`, and `child.rs:356-360` returns `bad || !matched_any` → 0;
`w14s3_cli.rs:879-881` (`w14s3_child_exit_rule`, "A matched letter and an independent seed: the
default walk exits 0") pins that. So the correct GREEN exits 0, and the row's (ii) assertion
`exit 1` can only be met by changing the shipped exit scheme for asked letters, which §14.9 item 5
forbids. A Sonnet implementer either writes a wrong exit rule to pass the row or stalls. D's letter
line in (ii) is K70's (`letter D: not grown from this plate …`), which the row also leaves unstated.

Fix (plan row, replace "(ii) exit 1, ST-C-04 for D after D's letter line, no ST-C-04 for B, and no T23
"this root made no seat of this card" (B matched after its re-check)." with):
`(ii) exit 0 (the shipped default-walk rule: B matched after its re-check; D's failing letter leaves the exit code unchanged, as in ms_child_pass_default_walk (a) and w14s3_child_exit_rule); stdout holds D's K70 line `letter D: not grown from this plate (an independent seed, or one grown from another parent): no words printed`, then ST-C-04 for D and seat @1 as the next line; no ST-C-04 for B; `letter B: matched`; and no T23 "this root made no seat of this card" (B matched after its re-check).`
Alternative (author's choice, equally consistent with the spec): give both commands `--letters B,D`;
then (ii) exits 1 and D's letter line is `letter D (seat @1): not a child of this root as read: no
words printed`. Not runnable before C6 (no ST-C-03 exists at head:
`grep -rn "own passphrase, if it was given one" crates/ | wc -l` → 0).

### I-2 [fold] The plan still sends the implementer to STOP-1/2/3/5 as open; C10 (e) contradicts the STOP-3 ruling

Location: `design/PLAN_w1_phase0.md:8` (Status: "DRAFT … Open points are in section 10"), `:96-98`
(C10 (e) "the root-mode text lists (L7566, L7693, L7726, L7756, L7760) gain the ST-RR-07 … ST-RR-18
forms (placement: STOP-3); (f) the `mr create` synopsis: STOP-1"), `:418-443` (§10 unchanged).

The architect report asked for two plan appends ("Ruled (b) …" to STOP-2, "Ruled (a) …" to STOP-5;
architect report §2, §5); 392df9a2c applied neither (`grep -n Ruled design/PLAN_w1_phase0.md` → no
line). STOP-1/STOP-3 were ruled into spec §21 item 16 (:1659) only; the plan's C10 still says the
five shipped lists "gain the ST-RR-07 … ST-RR-18 forms", which is option (b), the rejected one, and
the wrong range (the ruling lists ST-RR-01 … ST-RR-13 and ST-RR-15 … ST-RR-19 in one new last
subsection). The STOP-2 bullet ("Until ruled `ms_rr_handback_strict` asserts the line number and
`Err` for ST-FILE-09 only") and STOP-5 bullet ("asserts `<i>` only after the ruling") contradict the
folded row texts at :186 and :218. A Sonnet implementer reading C10 either edits the five lists
(wrong manual), or stops on an "open" STOP. STOP-4's ruling (branch from `design/refugium-os`, merge
never rebase, one PR after `--built --full`) is in no plan line either (§1 :21 still "the
coordinator's (STOP-4)"); the architect left that to the build brief, acceptable, but the plan
should point at it.

Fix (plan):
- :8 old `Status: DRAFT for review. Open points are in section 10 (STOP-1 … STOP-5): none changes the step order.`
  new `Status: for review. STOP-1 … STOP-5 are ruled (design/agent-reports/architect-w1-phase0-plan-stops.md, folded 392df9a2c); section 10 records the rulings.`
- :96-98 old `(L7566, L7693, L7726, L7756, L7760) gain the ST-RR-07 … ST-RR-18 forms (placement: STOP-3); (f) the `mr create`
synopsis: STOP-1.`
  new `(L7566, L7693, L7726, L7756, L7760) are NOT edited: as §21 item 16 says (STOP-3 ruled (a)), a new last subsection of "## Root-mode texts", "`create --root-record` texts", appended at the file's end, lists ST-RR-01 … ST-RR-13 and ST-RR-15 … ST-RR-19 once each, a replacing text under the bold name of the shipped text it replaces; (f) the `mr create` synopsis is unchanged (STOP-1 ruled (a): it is clap's `mr create [OPTIONS] [template]`).`
- §10: append to each bullet ` Ruled (<letter>): design/agent-reports/architect-w1-phase0-plan-stops.md Q<n>.` with
  STOP-1 (a) Q1, STOP-2 (b) plus §5's value rules Q2, STOP-3 (a) Q3, STOP-4 (a) Q4 (one PR, build branch cut
  from `design/refugium-os`, merged never rebased), STOP-5 (a) Q5; and delete the STOP-2 sentence
  "Until ruled … ST-FILE-09 only." and the STOP-5 sentence "`ms_child_pass_two_seats_one_differs` asserts `<i>` only after the ruling."
(Text edits; nothing to run. `grep -c 'Ruled' design/PLAN_w1_phase0.md` must then print 5.)

### I-3 [plan] The C10 local manual lint, as printed, fails on this machine for a reason unrelated to the manual

Location: `scripts/plan-w1-phase0-gate.sh:250-252` (the `lint.sh` call inherits `cwd=BUILD`, the mr tree);
plan C10 `:99-100` (`TOOLKIT_DIR=<toolkit worktree> bash scripts/plan-w1-phase0-gate.sh --built`).

`lint.sh` step 2 runs `cspell --no-progress "$SRC_DIR/**/*.md"`, which reads `.cspell.json` from the
current directory. Run from the mr tree, as the gate does, cspell checks 0 files and the lint FAILs
on the unmodified toolkit master manual with the baseline mr:
- cwd = `/scratch/cache/wt-mr-refugium-os`: `CSpell: Files checked: 0 …`, `[lint] FAIL: cspell reported issues`, exit 1;
- cwd = `$TOOLKIT/docs/manual`: `CSpell: Files checked: 44, Issues found: 0`, `[lint] OK`, exit 0
(both with `SRC_DIR=$man/src TESTS_DIR=<copy> MNEMONIC_BIN=true MD_BIN=true MS_BIN=true MK_BIN=true MR_BIN=<baseline mr>`, the
gate's arguments). The gate then prints `MISS: manual-mr lint fails …` with the last 300 characters,
which do not name cspell, so the implementer cannot tell the manual is fine. (CI's job does not hit
this only because its runners have no cspell.)

Fix (gate, `scripts/plan-w1-phase0-gate.sh`): the call
`lint = sh(["bash", os.path.join(man, "tests", "lint.sh"), …, f"MR_BIN={mr_bin}"])` gains `, cwd=man`
before its closing parenthesis: `… f"MR_BIN={mr_bin}"], cwd=man)`; and the miss message prints
`(lint.stdout + lint.stderr)` lines matching `FAIL` rather than the last 300 characters. Run as
printed (cwd = manual dir): exit 0 above. The `--built` run of the unmodified gate, below, shows the
MISS.

### I-4 [plan] §14.9 item 2(a)'s "and none matches" is tested only met, never violated

Location: plan §3 rows `ms_child_pass_*` (:162-171, :208-219); coverage TSV line 106.

Item 2(a): a letter is asked when "at least one seat of `<L>` fails and none matches". Every plan and
spec row has either every seat of the letter matching or every seat failing. The violated case, a
letter with one matching and one failing seat, is the shipped "One seat matches, another fails"
branch (`child.rs:265-270`), and the only existing test of it (`w14s3_cli.rs:910-932`,
`w14s3_child_exit_rule`, the `B,D,D` mixed card) asserts the exit code only, which an
implementation that asks such a letter keeps (exit 1 either way; the re-check against a seat that
matched bare never matches, and the end of input reads as empty). So the mutant "ask when some seat
fails" (dropping "none matches") survives the whole suite while printing ST-C-03 on a run that
prints "the same bytes … as on mr master 4e927cc7" per §14.9's intro.

Fix (plan row `ms_child_pass_two_seats_one_differs`, append a third case):
`Third case, a letter with a matching seat (item 2(a) violated): w14s3_child_exit_rule's mixed card, built in `w1p0_child_pass.rs` the same way (that test's `create` arguments: template J2, `--seat-map B,D,D`, keys @0 B, @1 and @2 D, `--same-seed`; then seat @2's fingerprint rewritten to `01020304` by a local copy of `with_fps`, the `mr_codec::chunked` round trip of w14s3_cli.rs:825-830, since w14s3's helpers are private and `w14s3_cli.rs` is not in the gate's allow-list), `mr child --check --network signet --letters D <that card>` with that test's root stdin (ROOT1's words, an empty line, two empty lines, as its `root_stdin` writes it) then `own-pass-D`: exit 1; no ST-C-03 on stderr; stdout holds `letter D (seat @2): not a child of this root as read: no words printed` and no ST-C-04; whole stdout and stderr equal the C0 baseline binary's for the same command and stdin.`
Not runnable before C6 (ST-C-03 does not exist at head). The route is the one `w14s3_cli.rs:911-929`
already uses, so this case cannot STOP for want of a card.

### I-5 [plan] C1/C2's codec rows have no source for "J1's hand-back bytes"

Location: plan C1 `:47-52`, C3 `:58-60`, §6 `:296-300`; spec row `ms_rr_handback_reader` (:1513).

`ms_rr_handback_reader` parses "J1's hand-back bytes" and checks "the values written". J1, FX1 and
`keys_for`/`record` live only in `crates/mr-cli/tests/root_fixtures/mod.rs` (FX1 at :52; `grep -rn
'FX1\b' crates/mr-codec/` → nothing), which a `crates/mr-codec/tests/sitting.rs` test cannot use,
and the plan writes the J1 builder at C3, after C2. The plan does not say where the codec test's
bytes and expected values come from: a literal (computed how, checked against what), a second
copy of FX1 and the record derivation in the codec tests, or the row moved. And if the bytes are
made by `handback::write` itself, `write(parse(b)) == b` and "the values written" test the writer
against itself. Implementer must choose.

Fix (plan C1, append): `sitting.rs` holds J1's hand-back as a literal `const J1_HANDBACK: &str` (the
§18.1 text, FX1's walk-2b children on coin 1 and J1's two signet records, the values written out by
hand from `bip85::grown` and `root_fixtures::record` once at C1), and the row's expected values are
literals too; C3's `root_fixtures` J1 builder is then checked against it: `ms_rr_matches_root_run`
also asserts `handback::write(<J1's built value>) == <the bytes of crates/mr-codec/tests/sitting.rs's
literal>` (both crates' tests read one file: put the literal in `crates/mr-codec/tests/fixtures/j1.handback`
and `include_str!` it from both; the gate's check-8 allow-list then gains `r"^crates/mr-codec/tests/fixtures/j1\.handback$"`). A choice (literal file vs a codec-side builder); the author's.

### I-6 [plan] C1 says `mod sitting;`: an integration test cannot reach a private module

Location: plan C1 `:48-49` ("`mod sitting;` in `lib.rs`").

`crates/mr-codec/tests/sitting.rs` is an integration test (one `codec_tests` binary via `all.rs`); it
sees only `pub` items. Every module of `crates/mr-codec/src/lib.rs` is `pub mod` (`:9-49`), and the
spec names the path `mr_codec::sitting::handback::parse` (§14.2 :762). Followed literally, C1's RED
is a compile error of the whole `codec_tests` binary (1254 tests), the exact failure C1 says the
skeleton exists to avoid (§6 :301-302), not "`parse` panics `not implemented`".

Fix (plan C1): old ``every body `unimplemented!()`; `mod sitting;` in `lib.rs`)`` new ``every body
`unimplemented!()`; `pub mod sitting;` in `lib.rs`, `pub mod text;` and `pub mod handback;` in
`sitting/mod.rs`)``. Not runnable before C1 exists.

### I-7 [plan] `ms_rr_same_refusals_as_root_run`'s `--passphrase` scenario has no `--root -` twin, so its expected is undecided

Location: plan `:192-200` ("a `--seeds` seed at a listed letter that is not the child, once without
and once with a `--passphrase` that makes it equal the `child` line's fingerprint").

The row's expected is "exit equal; stderr equal after §14.6's table is applied" between a `--root -`
run and a `--root-record` run "with the same flags but the root source". For a seed "not the child"
to equal the `child` line's fingerprint with a passphrase, the `child` line must carry an own
passphrase (J1p's hand-back). No `--root -` run has that set (K35/T20c refuse it, §14.4), and with
J1's bare hand-back the case cannot be built at all. In the shipped run the warning compares
`Seed::same_seed` (BIP-39 seed bytes, passphrase included, `seeds.rs:809`) with the bare child, so
the two runs differ by design. The implementer must invent the expected output of the one case
that kills the row's named mutant ("compares the `--seeds` seed without its `--passphrase`").

Fix (plan row): replace `a `--seeds` seed at a listed letter that is not the child, once without and once with a `--passphrase` that makes it equal the `child` line's fingerprint;`
with `a `--seeds` seed at a listed letter that is not the child (J3c OldCInSeeds's form: another seed's words at letter D);`
and append after "The test loops over the scenarios and names the failing scenario in its message.":
`Outside the loop (no `--root -` run seats a grown seed's own passphrase): J1p's `--root-record` command plus D's child words in `--seeds` (J3c OldCInSeeds's form), once with `--passphrase <n>=own-pass-D` (<n> that seed's input position): exit 0, no `--seeds` warning for seed <n>; once without it: exit 0 and the shipped `--seeds` warning for seed <n>, letter D, root 1 (the bare child's fingerprint is not the `child` line's); `own-pass-D` in no output.`
Not runnable before C4.

### I-8 [plan] `ms_rr_record_check` leg 2 leaves its input and expected output undecided

Location: plan §4 leg 4, `:236-238` ("seat @1 given as a `--seeds` seed's letter (K59). Expected: no
ST-RR-06; the shipped `--seeds` warning of `ms_rr_same_refusals_as_root_run` may print").

Which seed goes in `--seeds` (D's child, so no warning, or another seed, so a warning), whether
`--keys @1` stays, and the exit code are not stated; "may print" is not an expected value. The
exclusion is the one place §14.5 lets a keyed seat of a root's letter skip the record check, so its
output should be pinned, not left to the implementer.

Fix (plan leg 4, leg 2): old `seat @1 given as a `--seeds` seed's letter (K59). Expected: no
   ST-RR-06; the shipped `--seeds` warning of `ms_rr_same_refusals_as_root_run` may print.`
new `D's child words in `--seeds` (J3c OldCInSeeds's form; `--keys` as J1's), so seat @1's letter is a `--seeds` seed's (K59). Expected: exit 0; no ST-RR-06; no `--seeds` warning (the seed is the child, as on a re-mint).`
Not runnable before C4.

### I-9 [plan] The plan never says how a GREEN commit closes its FOLLOWUPS line, and the gate fails a build that closes one

Location: plan §7 `:307-320` ("closed by a named GREEN commit (the commit message carries `Closes:
<id>`; where the lines live is STOP-4)"); gate check 6, `scripts/plan-w1-phase0-gate.sh:185-191`.

STOP-4 ruled the lines live on the build branch so that "each FOLLOWUPS `owed-to-build` line [is]
closed by its GREEN commit" (§21 header). FOLLOWUPS' own rule (`design/FOLLOWUPS.md:23`) is "change
`Status:` to `resolved <COMMIT>`", written for the multi-line entries; the `w1-bi-*` lines are
one-line bullets `- `<id>` (owed-to-build): …` with no Status field, and no line of that form has
ever been closed (25 `owed-to-build`, 0 closed). So the implementer must invent the closed form. And
whatever it is, the final `--built --full` gate then fails: check 6 requires every OWNED id to match
`\(([a-z-]+)\)` with group `owed-to-build`. Run: FOLLOWUPS with `w1-bi-01a`'s `(owed-to-build)`
replaced by `(resolved 0000000)`, plan mode → `MISS: OWNED w1-bi-01a: not in FOLLOWUPS`, `GATE FAIL`.
Leaving the lines open passes the gate but leaves the GREEN commits not closing their lines. Also
undecided: `w1-bi-16/-19/-20` close in three parts (C4/C6/C8 code, C10 manual, C11 pin). Which commit
flips the line?

Fix (plan §7, replace "(the commit message carries `Closes: <id>`; where the lines live is STOP-4)" with):
`(on the build branch, STOP-4 ruled (a): the commit's message carries `Closes: <id>` and the commit changes the line's `(owed-to-build)` to `(resolved <step>)`, e.g. `(resolved C2)`; a line closed in parts, `w1-bi-16`, `-19`, `-20`, is changed by C11 only, its earlier GREEN commits carrying `Part-of: <id>`)`
and (gate, `scripts/plan-w1-phase0-gate.sh`):
old `    mm = re.search(r"^- `%s` \(([a-z-]+)\).*$" % re.escape(i), fu, re.M)`
new `    mm = re.search(r"^- `%s` \(([a-z-]+)[^)]*\).*$" % re.escape(i), fu, re.M)`
old `    if mm.group(1) != "owed-to-build" or "Owning phase: W1 phase 0." not in mm.group(0):`
new `    if mm.group(1) not in (("owed-to-build",) if mode == "plan" else ("owed-to-build", "resolved")) or "Owning phase: W1 phase 0." not in mm.group(0):`
Run (patched copy of the gate, FOLLOWUPS with `w1-bi-01a` `(resolved 0000000)`): plan mode →
`MISS: OWNED w1-bi-01a: not an owed-to-build line of W1 phase 0` (still RED before the build, as it
should be); `--built` → no OWNED miss; plan mode on the real FOLLOWUPS → python part `RESULT: PASS (0
misses …)`. The closed-line wording is a choice (author or coordinator); the gate fix is needed for
any choice.

### I-10 [plan][spec] `w14s1_cli.rs` L1407 is its own K77 literal; no rule says it changes, and §19 says it uses the helper

Location: plan §5 `:259` (`CHANGE crates/mr-cli/tests/w14s1_cli.rs 1407 rehearse yearly`) and the C7
rule list `:279-281` (which rewrites `fj1_guard.rs` L206 only); spec §19 `:1580-1581` ("`fj1_guard.rs`
L206 (`g_successor_rehearsal_head`, which `fj3_kits.rs` and `w14s1_cli.rs` L1407 use)").

`w14s1_cli.rs:1405-1410` is `k_rehearsal`, a second, independent literal of K77 (`grep -n
g_successor_rehearsal_head crates/mr-cli/tests/*.rs` → only `fj1_guard.rs:195` and `fj3_kits.rs`;
none in `w14s1_cli.rs`). It is used by `fj2_t21.rs:339, 478, 560, 636` and `w14s1_cli.rs:1952`
(`w14s1_successor_rehearsal_line_per_root`, the test the spec row `ms_stop7_successor_line_text` runs).
When C8 changes K77 to ST-C-07 in every run, those five assertions fail; the plan's C7 list does not
tell the implementer to rewrite L1407, and the "a test outside this list that changes … STOP" rule
then stops the build (or the implementer guesses).

Fix (plan §5, C7 bullet): after ``fj1_guard.rs` L206 `g_successor_rehearsal_head` -> ST-C-07;`` insert
`` `w14s1_cli.rs` L1407 `k_rehearsal` (its own literal of K77, used by `fj2_t21.rs` L339, L478, L560, L636 and `w14s1_cli.rs` L1952) -> ST-C-07;``.
Fix (spec §19, :1580-1581): old ``(`g_successor_rehearsal_head`, which `fj3_kits.rs` and
  `w14s1_cli.rs` L1407 use) -> ST-C-07`` new ``(`g_successor_rehearsal_head`, which `fj3_kits.rs` uses) and `crates/mr-cli/tests/w14s1_cli.rs` L1407 (`k_rehearsal`, its own literal, which `fj2_t21.rs` uses) -> ST-C-07``.
Run: `grep -rn "passphrase from memory (none if it has none): " crates/mr-cli/tests/*.rs` at 4e927cc7 →
exactly `fj1_guard.rs:206` and `w14s1_cli.rs:1407` (the two K77 literals).

### I-11 [spec] §4.1 gives no text for a line out of grammar order inside a block

Location: spec §4.1 `:211-218` ("Inside a block, lines come in the order of the grammar; an unknown
key ST-FILE-04, a repeated one ST-FILE-05 …, a missing required one ST-FILE-06 …, blocks out of
order ST-FILE-08 …").

Phase 0's parser implements "every rule of §4.1" (§14.2), and `ms_rr_handback_strict` tests each
ST-FILE code, but the in-block order rule maps to none: a key block with `fingerprint` before `role`
is not unknown, not repeated, not missing, and ST-FILE-08's text names blocks. The implementer must
pick a text (and `create` prints it through ST-RR-02). Fails closed either way; it is an
undecided printed text, so per the brief Important. Needs a choice (architect).
Fix (spec §4.1, recommended): after "Inside a block, lines come in the order of the grammar" insert
`(a line before one the grammar puts ahead of it reads as that line missing: ST-FILE-06 naming the first grammar key not yet given, line = the block's first line)`;
and the plan row `ms_rr_handback_strict` gains `key B's `role` and `fingerprint` swapped: ST-FILE-06 naming `role`, at key B's `key` line.`

## Minor (one line each)

- M-1 [plan] gate `--full` (`plan-w1-phase0-gate.sh:262-268`) only prints nextest's Summary; nothing fails on a count other than 4752 run / 34 skipped (§8 :396); add `grep -q ' 4752 tests run: 4752 passed, 34 skipped' "$L/nextest.log" || { echo "MISS: nextest count"; rc=1; }`. (Baseline seen: `4712 tests run: 4712 passed, 34 skipped`, 109.7 s.)
- M-2 [plan] gate `--full` omits CI's `trace` job's `python3 scripts/trace-runs-check.py` (and both self-tests), though §5/§7 change tests of `TRACE_mr_v0_1` rows (fj2_root, fi3_root_child); add `run trace-runs python3 scripts/trace-runs-check.py` (exit 0 at head, 0 new misses).
- M-3 [plan] C0 does not pin the baseline's `CARGO_TARGET_DIR`; with a shared target (the gate's default `/scratch/cache/target-w1p0`) the build overwrites `debug/mr`, and literals recorded after C6 would come from the new binary (needs a shared target and late recording); say `CARGO_TARGET_DIR=/scratch/cache/wt-mr-w1p0-baseline/target cargo build --locked --bin mr`.
- M-4 [fold] `ms_child_pass_two_seats_one_differs` second case says "the same, ST-C-04 naming `@<a>`", contradicting case 1's "no line is ST-C-04 with `@<a>`" and its `@<b>` line; write "D's letter line as in case 1, then ST-C-04 with `@<a>` as the next stdout line; no ST-C-04 with `@<b>`". Its card needs no STOP: `B,D,D` with `--same-seed` plus a local `with_fps` (w14s3_cli.rs:911-929) makes it.
- M-5 [plan] §4 leg 5 (`ms_rr_hot_search_refused`) does not say whether the row's B words in `--seeds` stay; say "the row's command, B's child words in `--seeds` kept, with `--keys` @1 wrong".
- M-6 [plan] TSV line 32 maps "the `hot` block … Parsed and not read" to `ms_rr_hot_record_route`, whose flags are filled from the block, so a reader of the block passes it; add J4's hot block to `ms_rr_reads_only_its_fields`'s J1 hand-back (stdout still byte-equal).
- M-7 [fold] the §5 value-rule line the fold added (spec :369, `<index>`/`<i>`/`made-by`/`<word 1>`) has no coverage-map row, and only the leading-zero index is tested; add a TSV row (quote "no leading zero. `made-by`: `mr-sitting`", owner `ms_rr_handback_strict`) and a strict case `made-by mr-sitting 0.1.0 (0000000G)`: ST-FILE-09 at line 5.
- M-8 [spec] §18.1 J1's hand-back (:1385-1386) gives key B "its `fingerprint`" but key D none, though `fingerprint` is a required key-block line (§5); add "its `fingerprint`," after `role heir`.
- M-9 [spec] §21 item 16's folded text (:1659) files every ST-RR text "under the bold name of the shipped text it replaces", but ST-RR-01 … ST-RR-06 and ST-RR-19 replace none (architect Q3 says so); say where those go (e.g. "ST-RR-01 … ST-RR-06 and ST-RR-19 under the bold name `create --root-record` refusals").
- M-10 [spec] advice lens: `--root-label-set-id`'s help ("T24; only with `--root -`", create --help L32) and K29's refusal ("give it with `--root -`") become incomplete once E81 accepts the flag with `--root-record`, and §19 freezes every non-record text; fails closed (a user just does not use the flag); decide whether the help reads "only with `--root -` or `--root-record`" (a choice).
- M-11 [plan] (secret handling, never C/I) ST-RR-17, ST-RR-18, ST-C-15 and the re-mint row put a seed's own passphrase on argv (`--passphrase <n>=…`, `--passphrase 2=own-pass-D`); shell history and `ps` see it; file a follow-up for a prompt form.
- M-12 [plan] C10 (b) (manual rows of `--root-first-card`/`--accept-grown-cosigner` "say they need one of …") is manual wording neither the spec nor `--help` fixes (clap's help of both flags is unchanged), so the manual and `--help` then differ; either drop (b) or name the exact words.

## Nit

- N-1 [plan] §0 :3 "at spec head 6fd59467b": the spec moved at 392df9a2c; name the head the plan was last gated at (be679e247).
- N-2 [plan] C1 has no "every failure must be a row of the printed set" rule (it is stated for C3, C5, C7 only, :125-126); add C1.

## Checks run (what I ran, not what a tool already certified)

- Baseline `mr` built from `git archive 4e927cc7` under `/scratch/cache/review-w1p0-r1` (own `CARGO_TARGET_DIR`); `cargo nextest list --locked --workspace` → 4712 tests; `mr create --help` / `-h` read (help identical; `--root <->` at L29).
- Usage checks on baseline: `--passphrase root=x` → "a root's passphrase is typed at the prompt, never on the command line", exit 2; `--no-fingerprints` → T2, exit 1; no `--seat-map` → T16's text, exit 2; `--root-first-card` alone → `required arguments were not provided:\n  --root <->`, exit 2. Match the plan rows' expectations.
- `plan-w1-phase0-gate.sh --built --full` with `TOOLKIT_DIR` on the unbuilt head (own target): RESULT FAIL, 46 misses, every one expected on an unbuilt tree (FILTERs 0, rows 0, `sitting/` empty) except the manual-lint miss of I-3; fmt, clippy, nextest (4712/34), doctest, rustdoc, vendor all ok. The `TOOLKIT_DIR` and `--full` modes had never run; both work apart from I-3 and M-1.
- Gate check 9 against a simulated correct C8: the eleven ST-C-09 … ST-C-19 spans applied to `root_procedures.in` and re-wrapped greedily from the first line touched to the line holding the sentence end (script `/scratch/cache/review-w1p0-r1/tools/wrap_sim.py`) → each old span found once, 11 hunks, 0 misses. The rule is consistent with the check.
- Every test literal of each changing old span grepped (`crates/mr-cli/tests`): matches the CHANGE list except I-10; no `.snap` or `runs.json` holds a changing text.
- `python3 scripts/trace-runs-check.py` at head: exit 0, 0 new misses.

## Design concern (ungraded)

ST-RR-07 and ST-RR-08 send the holder to `mr-sitting verify`, which no phase-0 release ships (only reachable with a hand-back that `mr-sitting` writes); and a record run maps a co-signer's or executor's seat to its root by fingerprint alone (§14.4 K33 row), with no record check for those excluded seats (§14.5), so the kit calls such a seat "child of root n" without any xpub check (needs a hand-written fingerprint to matter).

## Provenance

Round 1: no previous fix commit; 0 of these findings come from a prior round's fix. Tags: [plan] =
Claude Sonnet 5.5 medium, a0af2d05f; [fold] = Claude Haiku 5.5, 392df9a2c (transcribing the
architect, Claude Opus 5.5): I-2, M-4, M-7; [spec] = I-10 (with plan), I-11, M-8, M-9, M-10.

C / I / M / N: 0 / 11 / 12 / 2
