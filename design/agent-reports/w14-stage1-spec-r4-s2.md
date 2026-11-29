r4-S2: 0C/1I/5M/5N

# W-14 stage 1 spec, review r4, slice S2: every Build impact item executable as written

Reviewer: Opus 5.5, xhigh. Brief: coordinator `briefs/w14-stage1-spec-r4-slices.md`, slice S2.
Read at `spec/w14-stage1` `9aa1940c` (worktree `mr-spec-w14-stage1`). Scratch clones under
`/scratch/cache/w14s1-r4-s2/` (head, copies, probes); targets `/scratch/cache/w14s1-r4-s2-target*`.
Nothing tracked was edited or committed.

Scope covered: spec §11.1 *Build impact* (1)-(11) and the build instructions of its *Vectors and tests
that change* and *TRACE* paragraphs; E59 (it holds no build instruction: each item names text, ruling
and reason only); FOLLOWUPs `w14-stage1-build-impact` (11 items), `w14s1-runs-owed` (32 items and the
closing check), `w14s1-runs-changed-allowlisted-rows` (a filed plan must-decide: settled, read only for
its count); CLAUDE.md's runs-lint rule text.

Grading note. Where a point is left to the stage 1 plan and any reasonable choice gives the same
output, with a gate that fails closed on a wrong one, I grade it Minor. I is kept for a step that
cannot be done as the spec says, or whose likely execution weakens a gate.

## Important

### I1 [spec] §11.1 and Build impact (2): "re-captured under walk 2b at the build's RED step" cannot be done with the tree's capture tests, and the spec names no other way

**Where.** §11.1 *Vectors and tests that change*, the bullet at L33833: "The recorded root-mode runs,
re-captured under walk 2b at the build's RED step (final review Part 2 M2, wire W6):
`fj1_base/runs.json` and `fj1_base/cards.json`, `fj2_base/runs.json` and `fj3_base/kits.json` …".
Build impact (2), L33896: "The recorded runs … re-captured or rewritten to the new values (no expected
value of them is kept)." FOLLOWUP `w14-stage1-build-impact` (2) repeats it.

**What the files are.** Each one is a *pre-fold* base. It was captured once, by an ignored capture
test, at that fold's RED commit, and each guard compares today's output with it, minus that fold's
lines:
- `fj1_capture_base`: `fj1_guard.rs:577`, "run once, at step 1 of the J1 plan"; captured at `4fc748a6`.
- `fj2_capture_base`: `fj2_guard.rs:18`, "… and never again"; captured at `77f65997`.
- `fj3_capture_kit_base`: `fj3_kits.rs:317`, "… and never again"; captured at `9f1fdba0`.

**Measured: the spec's step fails as written.** I ran the three capture tests (`FJ1_CAPTURE=1
FJ2_CAPTURE=1 FJ3_CAPTURE=1 cargo nextest run --locked -p mr-cli --run-ignored all`) on `0e99b034`
patched with `stage1probe.py a` (walk 2b alone, as the build's tree would be):
- `fj2_capture_base` FAILS. It asserts its base run exits 0, and today's T25 refuses the
  `--root-first-card`-less run: "j1: the base run exits 0: mr: `--root` makes the first card …",
  left 2.
- `fj3_capture_kit_base` FAILS: "run/n: the base prints no J3 kit line".
- `fj1_capture_base` passes but records a post-J3 base. Its own guard then fails:
  `fj1_first_card_outputs_gain_only_j1_lines` gives "addwait/address: stderr differs from the base by
  more than J1's lines".

Run at the RED step on the unchanged code, the capture would also record fold I's chain, not walk 2b.

**Failure scenario.** A Sonnet implementer told to "re-capture" has no working command. Following the
RULES, it stops and asks, or it invents a mechanism. The easy invention is to capture at GREEN and
loosen the guards to match. That turns the three guards into self-comparisons: each would then check
the build against itself, a gate that cannot fail. Those guards exist to prove that J1, J2 and J3
changed only their own lines.

**Measured working mechanism.** Re-capture each base at the commit that captured it, with walk 2b's
loop patched in. `stage1probe.py a`'s anchor occurs exactly once in `bip85.rs` at `4fc748a6`,
`77f65997` and `9f1fdba0`, so the patch applies at all three. Each capture test there passes. With the
four files copied into `0e99b034`+probe a, three guards pass:
`fj1_first_card_bytes_unchanged`, `fj2_root_outputs_gain_only_j2_lines` and
`fj3_kit_outputs_gain_only_j3_lines`. `fj1_first_card_outputs_gain_only_j1_lines` stops at its first
assertion, "j3/export: head line absent: member (0, 0) [card 51b62c5e] … shape 1 (id f73e2a07)". That
is the literal table `J3_CARD_SEAT_HASHED_LINES` (`fj1_guard.rs:152`), whose card and shape ids derive
from j3's roots. It is a literal that §11.1's "every snapshot or literal a failing test below holds"
already gives the build to rewrite.

**Fix (exact text).** Replace the L33833 bullet's head through the file list with:
"The recorded root-mode runs, re-captured under walk 2b at the build's RED step, never by running
their capture tests on this tree (there `fj2_capture_base` and `fj3_capture_kit_base` refuse and
`fj1_capture_base` records a base its own guard rejects). For each base: a scratch worktree (not
under `/tmp`) at the commit that captured it (`crates/mr-cli/tests/fj1_base/runs.json` and
`cards.json`: `4fc748a6`; `fj2_base/runs.json`: `77f65997`; `fj3_base/kits.json`: `9f1fdba0`) is
patched with `python3 -I <this repo>/design/w14-tools/stage1probe.py a` (walk 2b's loop). Then it
runs `FJ1_CAPTURE=1 cargo nextest run --locked -p mr-cli --run-ignored all -E
'test(/(^|::)fj1_capture_base$/)'` (and `FJ2_CAPTURE=1 … fj2_capture_base`, `FJ3_CAPTURE=1 …
fj3_capture_kit_base`), and the file or files it writes are copied into this tree unchanged.
`fj1_guard.rs`, `fj2_guard.rs` and `fj3_kits.rs` keep comparing against these bases, and their
literal tables (`fj1_guard.rs` `J3_CARD_SEAT_HASHED_LINES` among them) take walk 2b's values from a
live run; …"
In Build impact (2), replace "re-captured or rewritten to the new values" with "the recorded runs
re-captured as §11.1 says; the 21 tests rewritten to the new values".

## Minor

- **M1 [runs] Owed line (30) cannot close if its run types `root` as ITEM.**
  `w14s1_page_first_steps_root_letters` is class R: its line must be dropped. FOLLOWUPS L5329 says
  "the page's `mr lost-or-stolen MR1_CARD ITEM …` (spec L24180), filled for RN", and leaves ITEM open.
  The page lists `root` first among the items that need `--root-letters` (AT34).
  - Measured: a test that takes the printed stem and fills ITEM with `root` is judged "runs nothing
    printed" (NEW miss). This is definition 2's known limit, "a typed word that spells a verb
    retypes"; `root` is in `VERBS`. The same test with ITEM `@0` is judged a run.
  - With `root`, the R row has no lawful line: dropping it leaves a new miss, and swapping it is (P)
    only. The failure is closed (the lint fails, naming the row), and the plan picks ITEM.
  - Fix: in (30), after "filled for RN", add "with ITEM `@0` (not `root`: a typed word that spells a
    verb retypes the command, the runs lint's definition 2)".
  - Likelihood conditions: the plan picks `root`, and no one reads the lint's NEW line as this limit.
- **M2 [runs] The lint cannot tell R rows from P rows, and the closing check is by eye.**
  - Measured in a scratch copy, test written with an empty body in each case:
    - S1, owed line kept: exit 1 (stale entry plus NEW "runs nothing printed").
    - S2, owed line dropped: exit 1 (NEW).
    - S3, an R row's line swapped to "runs nothing printed": exit 0.
    - S4, a P row's line swapped: exit 0.
  - So the answer to check 5 is: yes, a built row with no run fails the lint, unless its line is
    swapped. For R rows only the closing check stands between a swap and a pass, and its second half
    ("is a (P) row's `runs nothing printed` line", L5332) is a comparison done by eye.
  - For P rows, a test that runs nothing at all passes every mechanical gate. This is the documented
    residual of definition 2 (FOLLOWUP `trace-runs-lint-partial-advice-exact`), the same state as
    master's 601 "runs nothing printed" rows; the guard there is the plan's per-row run in the Rule
    cell, plus review.
  - Fix (makes the R half a command; measured on S3+S4, where it prints only the R line):
    "`git diff <base> -- scripts/trace-runs-allowlist.txt | grep '^+\[' | grep -vxE
    '\+\["w14s1_(proc_restoring_later_cards|later_card_line_root_run|gone_seat_why_root_letters|at26b_values|g31_printed_back|at34_text|at87_text|at87c_text|root_letters_needed_text|page_replacing_a_seat_flags|later_card_line_later_card)",
    "runs nothing printed"\]'` prints nothing (`<base>` the build branch's merge base with master)".
- **M3 [spec] Build impact (10) names neither the pin file nor the merge order.**
  - Item (10), L34016, was written before master's `manual-mr` job merged. It names neither
    `ci/toolkit-manual.rev` nor the order "toolkit manual PR merged first, then the pin set to toolkit
    master".
  - The build adds `--grown` to `create` and `lost-or-stolen`, so the job lints the pinned
    (`1291015a`) chapter against the new `mr` and fails until both are done. `.github/workflows/ci.yml`
    L283-L380 does this, and CLAUDE.md ("A PR that changes `mr` flags …") decides both steps, so the
    failure is closed and the procedure is decided, but not by the item.
  - "its mutation test run as CI does" is the toolkit's `ci/doc-flag-lint.test.sh` (toolkit
    `manual.yml` step "Mutation-test the flag lint"); the mr lines are linted only by mr's
    `manual-mr` job.
  - Fix: append to (10): "; then, as CLAUDE.md's lockstep rule says, the toolkit PR merges first and
    this PR sets `ci/toolkit-manual.rev` to toolkit master, so CI's `manual-mr` job lints that chapter
    against this `mr`".
- **M4 [spec] Item (11): retiring the two filter rows while dropping their quote entries is
  undecided.**
  - `trace-quote-check.py` checks every Quote cell, retired rows included. Precedent: the retired row
    `m11_member_forspend_network_warn`, TRACE L1065, keeps its stranded quote and its allowlist entry.
  - So item (11)'s "their 25 entries dropped" holds for `fi_chain_letters_filter_d_at_b_successor_index`
    and `fi_mr_child_letters_filter_d_at_b_successor_index` only if their Quote cells change. Nothing
    says how to "re-quote" a retired row: no spec text states its rule any more.
  - This fails closed: the quote check names the miss.
  - Fix, in (11): "the two filter rows retired: each one's Rule cell opens "**RETIRED by W-14 stage
    1**" and its Quote cell becomes "—" (it cites no spec text), so their two entries are stale and
    are dropped with the other 23".
- **M5 [spec, fold r1] New identifiers left unnamed.** Each is a new or changed identifier that
  affects no printed text, wire bit or pin. The stage 1 plan names them, and no gate depends on the
  choice:
  - the new `KitCard` field (7);
  - G31's `chain_text` function (8);
  - the parser's `none` reason constant (6);
  - the text constants of refusals 1 to 4 and of the `--grown` repeat (6, 9);
  - the new type of `ChainCmdHead::root_letters` (`chain_text.rs:1477`, today `Option<Vec<u8>>`);
  - the new return types of `t21_letters` and `rehearsal_letters` (`chainrun.rs:2246`, `:2281`);
  - `later_card_line`'s parameters (`error.rs:824`).

## Nits

- **N1 [fold r1]** Item (6): "passes `Option<RootLetters>` to `lost.rs` (`Run::root_letters`; …)".
  `Run` is mr-cli's (`lost_or_stolen.rs:78`, field `:94`); only `lost::Input` is in `lost.rs:168`.
- **N2 [spec]** Item (10): "the 36 lines `rootletters.py --list` prints for the chapter" is in fact 36
  line numbers (`l.split(':', 3)[2]`, the `git grep -n` line number). Run: rc 0, "toolkit manual
  45-mr.md, mnemonic-toolkit origin/master: 36 lines" at `1291015a`.
- **N3 [fold r1]** Item (6): "`fold_j_pages.in` regenerated from §5e and §5f" names no command. The
  file's header names it: `python3 -I scripts/fold-i-clean-procedures.py --fold-j
  design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in`. Run: rc 0, 6 hunks (the stage-1
  texts of "Adding a person", "Replacing a seat", first steps, root stolen, kept as lost, journal
  first pages).
- **N4 [runs]** The owed lines go stale when the build writes the tests, because the lint is static
  (S1). The RED commit's `trace` job is therefore red until the GREEN, which the rule and L5332 name
  as the commit that drops them. Harmless, since RED is red, but "the commit that writes the row's
  test" is what the lint measures.
- **N5 [spec, runs]** TRACE *Rows stage 1 changes* says "Of these, the 24 rows …". Three of the 24 are
  in none of lists (a) to (c): `fi_chain_two_miss_rules_count_toward_window`,
  `fj3_destroyed_root_letters_rerun` and `m4_hdr_horizon_field`. FOLLOWUP
  `w14s1-runs-changed-allowlisted-rows`'s "changes the tests of 29" counts
  `fj3_destroyed_root_letters_rerun`, whose row is re-quoted while its test fails under no probe. The
  count of 29 reproduces (names in that section holding "runs nothing printed": 29), and CLAUDE.md
  binds "a row or its test", so the plan input is unchanged.

## Per item: named things (exist at head), commands run, order, FOLLOWUP line

Every item has its `owed-to-build` line in `w14-stage1-build-impact`, (1) to (11), one to one.

| Item | Named things checked (file:line at head) | Run / result | Finding |
|---|---|---|---|
| (1) | `bip85.rs` `ROOT_CHAIN_BASE`:131, `ROOT_WINDOW`:133, `ChainLink`:136, `chain`:160, `chain_probe`:180; `error.rs` `RootChainExhausted`:4648, `for_root`:4748; `root.rs` `base`:268; callers `child.rs`:150, `rootrun.rs`:434; helpers `fi2_root.rs`:16, `fi7_kits.rs`:246, `fi10_pointer.rs`:1191, `fj2_common/mod.rs`:127, 1534, `root_fixtures/mod.rs`:393, `m9_guard.rs`:5718 (the error, not `chain`). Every caller in `crates`, `scripts` and the GUI (`refugium-wallet` origin/main: none) listed but `fi3_root_child.rs`:20 (deferred r2 N1). | probe a (21) reproduced | none new |
| (2), §11.1 runs bullet | the four base files and three guards exist; capture tests at `fj1_guard.rs`:577, `fj2_guard.rs`:18, `fj3_kits.rs`:317 | capture on this tree fails or rejects; at origin commits works (above) | **I1** |
| (3) | `header.rs` `RESERVED_FLAG_REFUSAL`:112, `HORIZON_BITS`:118, write :745-753, read :1256-1262; `error.rs` `ReservedFlag`:3332, `HorizonTooSmall` text :3427 ("11 to 31"); `app/create.rs` >31 refusal :2268-2271; help `mr-cli/src/create.rs`:237, `upgrade.rs`:182, `app/request.rs`:149; floor-flag doc comments `header.rs`:5, 74, 413, 1067, `identity.rs`:22, `error.rs`:3326 | probe b (7) reproduced | deferred r1 M3 (its "horizon high bit" label gives HeaderTruncated "… inside its horizon high bit field", where §3 says "horizon field"); r3 N1; text unchanged since, not re-graded |
| (4) | `corpus_m4.rs` floor vector :270-275, :497-501, horizon10 :276-281, :503-507; `tests/vectors/m4_hdr_vec_floor_flag_refused.json`, `manifest.json`; `m4_header.rs`:754, 1703; the files are `mr vectors --out` output (`m1_cli.rs`:73 drift gate) | names exist | deferred r3 M1 |
| (5) | `error.rs` `has_no_key_root_tail`:409, `t8_line`:679, `root_rehearsal_line`:776; callers `rootrun.rs`:934, `kits.rs`:3177, 3180 (and `app/create.rs`:2167 for the tail); RPI header L6 exact; `fi10_pointer.rs` `section`:92, `fh_items.rs` `fh_1` | copy done by script exactly as written: 8 body places (the eight named) plus the header, no body ≠ §5c after; with `fold_j_pages.in` regenerated both tests PASS on the copy and FAIL on head's RPI; `--rust` output: 15 places ≠ §5c (as claimed) | none (fold r3 holds) |
| (6) | `create.rs`:109-110, `lost_or_stolen.rs`:47-48, :94, step 5 :564, step 7 :577; `request.rs`:58, :217; `upgrade.rs`:272; `chain_text.rs` `parse_root_letters`:2138, `ROOT_LETTERS_HELP`:2127, `_NEEDED`:2132, `_VALUE`:2155, `ChainCmdHead`:1459, `at87c`:2002, `at26b`:2013, `at28`:2039, `successor_rehearsal_line`:2051, `at47_root_line`:2246; `lost_text.rs` `AT34`:101, `at87`:183, `gone_why_root_letters`:600, `AT47_ROOT_LETTERS_HINT`:771; `chainrun.rs` `ChainRun`:55, `prelude`:471, `root_made` read :611, `t21_letters`:2246, `rehearsal_letters`:2281; `rootrun::step1`:120 (early return for non-first runs precedes T16; the item's order is decidable); `app/create.rs` `run`:1505-1506; `lost.rs` `Input::root_letters`:168; `scripts/api-stub/cli_stub.rs`:20, 36, `lib_stub.rs`:291, 450; part 1b callers `chainrun.rs`:1905, `succ.rs`:215. Order matches §5e step 1 (L23145-23160) and §5f step 1 (L23490-23497). | `fold_j_pages.in` regenerated (N3) | M5, N1, N3 |
| (7) | `KitCard`:672; block table `kits.rs`:3123, then successor rehearsal :3126 (the insertion point exists); `later_card_line` call :3257 | — | M5 |
| (8) | AT26b print `chainrun.rs`:608-620 (step 6, in `prelude`) | — | M5 |
| (9) | `parse_grown` and `GrownValue` new; `requires = "later_card"` pattern exists (`create.rs`:109) | — | deferred r3 N2 |
| (10) | `45-mr.md` at toolkit `origin/master` `1291015a`: `--horizon` rows L2826 (create), L4249 (upgrade); 28 `mr child --check` lines; later-card line L7177; no `--grown` | `rootletters.py --list` rc 0, 36 (N2) | M3; deferred r1 M5 |
| (11) | 70 W14S1 rows (counted); quote allowlist +25 entries, 24 distinct rows, equal to TRACE's list of 24; the two filter rows hold quote entries (L8, L14) and no runs-list lines | — | M4, N5 |
| runs-owed | 32 items numbered 1-32, equal to the 32 owed lines and the 32 "printed" W14S1 rows; 11 (P), equal to the decision's 3+8; all name TRACE rows | S1-S6 above; closing check 1 counts (30 left after two swaps), closing check 2 lists added lines | M1, M2, N4 |

## Measurements (each run once, logs under `/scratch/cache/w14s1-r4-s2/`)

- The probes on three clones of `0e99b034` (`stage1probe.py a|b|c`, whole suite, 4,229 tests each):
  21, 7 and 74 fail; 98 distinct. Each list equals §11.1's and TRACE's, name for name, with nothing
  missing either way.
- Item (5): `scripts/rpi_copy.py`, which implements the item's words; diff hunks 9 (the header plus 8
  places). Then `nextest -E fi_help…|fh_1…`: copy 2 passed; head 0 passed, 2 failed.
- The runs lint at head: rc 0, "762 … 33 name a test not found; 634 misses: 0 new". The 33rd is the
  pre-existing `jf2_m3r1_m3_ordinal_ranked_over_printed_plates`.

## Outside slice (ungraded)

- GUI `refugium-wallet` origin/main `crates/refugium-view/tests/create_round.rs`:4871 destructures
  `CreateRequest`'s `root_letters`; its next mr-codec bump meets the new types (stage 1 is mr only).
