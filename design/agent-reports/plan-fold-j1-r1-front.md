r1-front: 0C/3I/11M/10N

# J1 build plan review r1, slice `front`

Reviewer: Opus, independent. Plan `design/PLAN_build_fold-j1.md` at
`9b9763c3` (the branch later gained only other slices' reports; the plan is
byte-identical). Slice: lines 1-1181 (§1-§4, Step 0), 8710-8846 (§6, §7),
15477-15512 (§8.5). This slice also owns the row and edit counts and every
count site, the PR's TRACE and FOLLOWUPS diff, the deferred-minors re-grade
(check 5), and the grading of the 11 non-J1 failures.

This is round r1, so no finding comes from a previous round's fix commit.
Origin tags: [author] = a3897a77 / e35a06a9; [fold-Q1-15] = eba86fb9;
[fold-Q16-17] = ef86f8ab; [pre-existing] = on master 53113fef. All of
these were authored on Opus at high effort.

## What I ran (scratch worktree `/scratch/code/shibboleth/scratch-j1-r1-front` off `9b9763c3`, removed)

- Step 0, every grep: the FOLLOWUPS grep and the 31 `grep -cF` lines each printed `1` (32 in all). The spec grep printed `3` and the ANSWERED count `17`. `mk --version` gave `mk 0.13.0`, and `plan-edits --step L --check` gave `all 1 edit(s) of step L apply`. All match the expected output.
- Step 1 in order: L (1), the Header script (`total 20`, the exact list), D 31, R 43, E 8, U 1, and the identity script (6 cards). Then the 1.6 script: old Total `3054`, new `3247`. The kinds of the FJ1 rows count O 73, P 65, A 25, F 12, D 11, W 5, V 2, which equals the script's `add`. Both TRACE greps (1.6's and the phase-close one) printed `193`. trace-quote-check gave `0 new, 194 allowlisted; 0 stale`. The five "Rows J1 changes" allowlist entries were dropped.
- The row table against TRACE after the step-1 edits: 193 = 193, with the same names, no duplicates and nothing missing on either side. The table order differs from TRACE's, which is fine: 1.4 writes rows in TRACE order.
- The §4.2 filter, per step: W 17, C 3, A 20, S 40, H 22, V 31, X 42, K 8, P 10 (193). This matches §7.
- §2's item check printed `37 True`.
- The 1.7 count: D and E write 30 row fns plus `fj1_capture_base`, matching the table's rows for `fj1_wire`, `fj1_chain`, `fj1_guard` and `fj1_proc`. With the 163 implementer rows the count is 194. No `#[test]` is added to or removed from any non-fj1 file, so phase-close `N = N0 + 193` holds.
- Edit counts per letter (headings): L1 D31 R43 E8 U1 Y1 Z1 W31 C10 A18 S1 H9 V16 K4 P15 B43 M2 T13. Every step's "applied N edit(s)" line matches, except step X's (I-1).
- Every edit block from W to P applied in order, then the pages generator (`pages exit 0`) and `cargo build --all-targets` (exit 0, with no prose snippets).
- `MR_REQUIRE_TOOLS=1 cargo nextest run --no-fail-fast -E 'not test(/fj1_/)'`:
  - With every block through H applied: `3736 tests run: 3736 passed, 64 skipped`.
  - With every block through P applied: `3736 tests run: 3726 passed, 10 failed` (the grading is below).

## Important

### I-1 [author e35a06a9] Step 8's printed command fails as printed

- **Location:** PLAN:6121-6125.
- **Failure:** the step prints `python3 scripts/plan-edits.py design/PLAN_build_fold-j1.md --step X` and expects `plan-edits: applied 0 edit(s) of step X …`. Step X has no edit block. The script prints `plan-edits: no edit of step X` and exits 2 (I ran it, with and without `--check`). Under §6 item 1 the implementer stops and asks at GREEN X, a full round trip for nothing.
- **Fix:** replace lines 6121-6125 with: "Step X has no edit block (`plan-edits.py --step X` would exit 2, `no edit of step X`; do not run it). Write this step's code (and run its commands) as its "What to build" says."

### I-2 [author e35a06a9] §6 item 4 contradicts the re-pins of steps V and X

- **Location:** PLAN:8723-8727 against PLAN:5556 (V), PLAN:6127 (X) and P.6 (PLAN:6770-6771).
- **Failure:** §6.4 says to stop when a GREEN change alters "any existing test other than those the plan names (… the re-pins of steps 9 and 10 …)". P.6 and the runs of steps 7 and 8 say to re-pin at V and X as well: AT1 on `decode`/`verify` goldens and AT11 on `verify_oh_seeds.snap` (P.6: "Steps V and X will add others").
  - At GREEN V, the decode snapshots change.
  - One instruction says re-pin, the other says stop and ask, so the implementer must choose.
- **Fix:** in §6 item 4 replace "the re-pins of steps 9 and 10" with "the re-pins of steps 7 to 10 (procedure P.6)".

### I-3 [pre-existing text, in a sentence fold-Q1-15 eba86fb9 rewrote (Q14)] AT84's `--room` remedy fails as printed

This is deferred minor r1 M-9 / r2 M-9, re-graded because the PR touched this text.

- **Location:**
  - SPEC:20923-20930 (AT84).
  - `chain_text::at84` (PLAN:13962-13966).
  - TRACE row `fj1_hot_at84_then_each_remedy` (edit R51, PLAN:13049ff, "each remedy run: exit 0").
  - Step H's row table (PLAN:4634, leg (c)).
- **Failure:** AT84 prints "or `--room` for a room successor, which derives the same child at a new round". Followed literally:
  1. Adding `--room` is a clap error: `room: Option<u16>`, `value_name = "n"` (create.rs:79-80).
  2. With a value, `--supersedes … --room 16` without `--shapes` is refused with `ROOM_WITHOUT_SHAPES` (PLAN:4017).
  3. The remedy also needs the keys at the new round's paths. Step H's own leg (c) runs `--room 16 --shapes <HN.shapes>` with `@0=B0r1`, `@1=K1r1` and `@2=` dropped. So the row does not run what AT84 prints ("run what you print"); it runs a hand-adapted command.
- **Why not Minor:** the likelihood test's condition (2) fails: a printed remedy fails as printed. The path also needs only one unusual state, `--hot-child` on a carry-over without `--replace @<h>`, a plausible slip. Choosing `--room` among three remedies is not an unusual choice.
- **Fix (spec AT84, `chain_text::at84` and R51's quoted text):** replace "or `--room` for a room successor, which derives the same child at a new round" with "or `--room 16 --shapes <file>` for a room successor (<file> with every shape of this set's chain you keep, in card seats, and each seat's key at the new round's path), which derives the same child at a new round".
  - Leg (c) of step H's table then runs that text as printed.
  - If the owner prefers not to touch frozen text again: file it as a spec must-decide (as AT81 was), and change R51's "each remedy run: exit 0" to name leg (c) as the adapted run.

## Minor

- **M-1 [author]** §2's "Closing GREEN" column disagrees with the B edits. Item (35): table K, B34 writes `<GX>`. Item (36): table X, B35 writes `<GK>`. Item (37): table P, B36 writes `<GX>`. B36 marks (37) resolved at a commit that holds neither the kit gloss (K) nor the page (P). Fix: B34 `<GK>`, B36 `<GP>`, table (36) `K`. (A record defect only, with no wrong output.)
- **M-2 [fold-Q1-15, fold-Q16-17]** §7 says "the same 11 failures" without naming them. Measured with every edit block (no prose snippets): 10 fail. They are `gs_items::gs_create_height31_output_unchanged`, `pe_items::pe_create_height_table_output_unchanged` and eight `m13a_fold_r5::*` (block_table_not_masked, decaying_units, golden_create, nums, older12, role_beside_phrase_word, stress, word1_block_line_kept). Through H, 0 fail. **Grade: expected.** The plan says so: P.6 lists exactly these ten as "fail before re-pinning", and edits P11/P12 fix the other two it names. The 11th is presumably from the fold's stand-in snippets, which are not plan content. Also, §7 still records `H 8` (now 9) and has no gate paragraph for the Q16/Q17 fold. Fix: name the failures in §7, update H to 9, and add the Q16/Q17 fold's run.
- **M-3 [author, fold-Q1-15]** §3.3's re-grade table leaves out touched minors: r1 M-9/r2 M-9 (AT84, now I-3), design-r4 M-9 (AT85), r5 N-2 and r6 N-1/N-2 (page copy), and r5 M-1. FOLLOWUPS also never marks r1 M-5, r1 M-6, r2 M-1 or r6 M-1 as closed, though §3.3 says they are; no B or M edit does it. Fix: add the lines, and a B edit annotating the four as closed.
- **M-4 [author]** Stale front matter:
  - §1 (PLAN:44-46) still says Q1 is "Left open", though it is answered A.
  - The Status paragraph names only the r6 spec change, not Q3/Q14/Q15/Q16's.
  - Q2 says "188 TRACE rows"; the base has 187.
- **M-5 [fold-Q1-15]** Q15's `chain::set_key` groups a kept addendum whose parent a successor retired with that retired parent, not with the live base. The ruling ("main card plus all addenda") and the new §7 *Recovery* text ("each addendum whose `parent_set_id` is that card's set id") do not say which grouping is meant after a successor. The guardrails and the heir's scan use the same grouping, so there is no wrong output.
- **M-6 [fold-Q1-15]** Q5's text `chain_text::addendum_key_unused` says "drop `@{i}=` from `--keys`". Read literally (drop only the prefix), the key is left unbound and `create` refuses "create takes every key as `@j=KEY`" (create.rs:1218-1233). That refusal names the form, so the path fails closed. Conditions: a key given at an unused parent seat, plus the prefix-only reading. Fix: "drop the `@{i}=…` value from `--keys`".
- **M-7 [fold-Q16-17]** Q17's remedy drops `--hot-parent-passphrase` but does not say how a passphrase-protected seed <P> gets its passphrase on the seed route. For a seated <P> that is `--passphrase <P>=…`; a seatless <P> gets the stdin question, as on HSP. Slice H should confirm that `create` cannot derive the new child from <P>'s passphrase-less wallet without a word on a predecessor without fingerprints.
- **M-8 [author]** No Build impact item and no `owed-to-build` FOLLOWUPS line cover the rules this PR's spec commit adds: the Q3/Q16 horizon exemption, Q15's set-wide e_hi, and Q14's AT84/AT85 endings. Nor does any spec status note record these spec changes. They are tracked only by the plan's rows.
- **M-9 [author]** The 1.6 count script is not idempotent. A re-run inserts a second FJ1 row and paragraph, and its asserts still pass. The expected "old Total 3054" would catch it.
- **M-10 [author]** §5's preamble and §6 send the implementer to "the status file `status/mr-fold-j1-build.md` of the coordinator worktree" without that worktree's path. The file does not exist yet (the same class as `mr-plan-fir-r1-m3`).
- **M-11 [pre-existing]** batch-1 r1 M-3 (the manual's horizon-line sentence) stays Minor. Under B3, more cards (room successors without any epoch axis) print shape 0's horizon line, so the manual sentence is wrong in more cases. Doc only.

## Nits

- **N-1** §4.1 says "no other `#[test]` in the fj1_* files", but `fj1_capture_base` is an `#[ignore]`d `#[test]` in `fj1_guard.rs`.
- **N-2** §4.2 says "step N's block stores them as `$OWN` and `$UPTO`", but no step uses them.
- **N-3** The RED message says "R1-R<n>, E101-E112", but the IDs are R1-11, R21-25 and R31-57, and E101-106, E111 and E112. §4.1's "edit R-fixtures" names no edit ID.
- **N-4** §6 item 7 says "a question of §3.2"; the questions span §3.2 to §3.6.
- **N-5** D12 says the new usage sites are in steps A, S and V; step P adds one too (P12 covers it).
- **N-6** §4.2 says "the guard rows … pass at RED"; only `fj1_first_card_bytes_unchanged` does.
- **N-7** The FOLLOWUPS `mr-fold-j1-plan-decided-gaps` Q6 line says "the list is every letter A to P", which is unclear.
- **N-8** The first paragraph of §7 (R 24, A 12, H 4) is historical and not marked as superseded.
- **N-9** §4.1's verbs do not define "no line beginning "T"" (Q1's row). Both readings give the same result there.
- **N-10** Step 0's "every `grep -n` prints exactly the number of lines its comment says" is stale: the block has no `grep -n` and no comments.

## Create-input table (commands this slice prints)

| Command | Flags vs real tool | Result |
|---|---|---|
| Step 0 `git worktree add -b build/fold-j1 ../mr-fold-j1-build origin/master` | valid; the path does not exist yet | OK |
| Step 0 greps and `mk --version`, `plan-edits --step L --check` | run | as expected |
| Step 0 baseline `cargo nextest run --locked` | `MR_REQUIRE_TOOLS` set; `tool_bin` asserts on it (jf8_pr64.rs:1230-1242) | OK |
| §2 item check, §4.2 filter | run | `37 True`; counts match |
| Q1 row `mr verify <AH> --card <HN> --network testnet --seeds … --keys …` | `--card` is new (V); the rest exist | OK |
| Q8 remedy (`--replace @<h>` with `--room`) | `replace` requires only `supersedes` | OK |
| Q17 remedy (drop `--hot-record`, `--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp`) | each of the three `requires = "hot_record"` (create.rs:253-261); `--hot-record` `requires_all` `hot_child` (kept) | OK (see M-7) |
| AT84 "`--room`" (re-graded) | `room: Option<u16>` needs a value; `ROOM_WITHOUT_SHAPES` | **fails** (I-3) |
| Step 8 `plan-edits --step X` (a count site) | exit 2 | **fails** (I-1) |

## Case tables (the rules in this slice)

- **Q1 = A** (an addendum's parent hot seat):
  - Nothing given there: the "needs no key" line, with no fill (the U1 first run).
  - The hot child's ms1, with HN given: filled by letter and confirmed by HN's declared fp (the U1 second run, consistent with X1/X5 and the spec's L20425-20445).
  - The hot child's ms1, without HN: filled by letter and unconfirmed. Decided by the spec ("no card given has such a seat").
  - The hot parent's words: no fill on the addendum (no bundle there; X5's `fills` is by letter).
  - A record at its path: fills by path.
  - The parent's own record at the hot path: refused with today's fp-mistyped text (see the design notes).
  - AT4 never prints HOT_RECORD there.
  - All cells are decided.
- **D1 (the AT53 record clause):**
  - A kit holding every seed (the hot seat through its parent): records incl. the hot device's; passes (the HN1 legs).
  - A sheet that gives values: the clause does not apply.
  - A helper: no seats, nothing to give (r6 N-1).
  - A kit holding the hot parent but not the hot device, on a card without fingerprints: it cannot give the hot record, and the run then refuses "not confirmed". Fails closed; needs 2+ unusual conditions; Minor class (`mr-jf8-run-what-you-print-r1-m5`).
- **Q15 (set-wide e_hi):**
  - No addendum given: each shape's own e_hi.
  - Addendum and base given: the maximum, capped per shape.
  - A shape with no axis: 0.
  - A kept addendum after a successor: grouped with its retired parent (M-5).
- **Q16 (a successor's horizon):** first card refuses; addendum takes the parent's; carry-over takes the predecessor's; room successor without `--horizon` takes the predecessor's; room successor with `--horizon` uses today's range checks and is not refused when it has no axis (S-3 item 8's arms). All cells are decided.
- **Q5:** a typed key at an unused parent seat is refused (exit 1); an untyped key is refused by today's `@j=` rule. Decided.

## Run what you print

- The §8.5 Q1 row runs its `verify` commands, homed at X. They are not runnable before `--addendum-to` exists, and AH's values come from the row's fixture.
- No row in this slice pins text only, apart from the absence checks ("no HOT_RECORD").

## Deferred minors whose text this PR changed (check 5, full list)

| Minor | Touched text | Grade now |
|---|---|---|
| J1 r6 M-1 | AT53 record clause | closed by D1's pointer; FOLLOWUPS not marked (M-3) |
| J1 r6 N-1 | the same | Nit |
| J1 r6 N-2 | the same (now also the hot device's record) | Nit |
| J1 r5 M-1 | the AT53 gloss | Minor; the X2R O-4 row closes its row half at K |
| J1 r5 N-2 | the page copy | Nit |
| J1 r4 M-9 | the AT53 gloss | Minor |
| J1 r1 M-2 | AT80 seatless (decided Q6 = B) | Minor, decided |
| J1 r1 M-16 | `@<p>` (decided Q7 = C) | Minor, decided |
| J1 r2 M-7 | AT85, AT84 | Important, fixed by Q14 (spec text and `at84`/`at85_*` verified) |
| **J1 r1 M-9 / r2 M-9** | AT84 (rewritten by Q14) | **Important: I-3** |
| design-r4 M-9 | AT85 trigger (only the ending changed) | Minor |
| batch-1 r1 M-3 | §3 *Horizon* (B3) | Minor (M-11) |

## Design notes (ungraded)

- [pre-existing, outside the slice] `fp_mistyped_text` (error.rs:4680-4700) answers a hot parent's record given at the hot seat with "the fingerprint was mistyped; … re-mint the card and plates" (D1's own measurement). The card is right, so this advice is wrong. Someone should check whether following it can mint a wrong card, and file a FOLLOWUPS entry.

0 / 3 / 11 / 10
