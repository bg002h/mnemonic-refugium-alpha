# Build addendum: fold J, slice J2 (changes after the first card)

**What this is.** The plan for building spec "Fold J, slice J2"
(`design/SPEC_refugium_mr1.md`, status entry **Fold J, slice J2** and its
**Build impact** (1) to (19); §5e, and the texts it rewords in place in
§5c *Root mode*, §7 `create`, §7 `mr child` and §9 Q30).
`design/IMPLEMENTATION_PLAN_mr_v0_1.md` is frozen at M15; by Brian's
ruling of 2026-10-11 every later build gets its own addendum, authored and
reviewed on Opus, which the implementer (Sonnet, high effort) follows with
no independent judgement. The spec is normative: where this plan and the
spec disagree, this plan is wrong, and the implementer stops and asks.

**Status.** Draft for an Opus review. Every `J2-PLAN-OPEN` question is
answered (§3.2: Q1 by Brian, Q2 to Q12 by the Opus architect on his
word, 2026-10-16) and recorded by this PR's answers' fold (§3.4); a Fable
architect's later reading of Q2 to Q12 goes to Brian where it differs.
The build starts only after this PR has passed its review at 0 Critical
/ 0 Important and has merged. Every citation below is by file and function, with
the line at `d7447993`; step 0 re-resolves the main ones against the
build's base before anything is edited.

**How to read it.** §1 scope, base and inputs; §2 the items and where
each is built; §3 the decisions this plan made, the questions it leaves
open and the deferred minors it re-grades; §4 how tests are written
(every row, its file, its home step); §5 the steps, each with its
commands, expected output and edit blocks; §6 "Stop and ask"; §7 gate
coverage; §8 step 1's edit blocks (the GREEN steps' blocks sit in their
steps). Every file change the plan can state exactly is an edit block,
applied by `scripts/plan-edits.py` (its grammar is in its docstring) with
the step's letter; the few changes stated in prose are marked so in their
step (§3.1 D2) and pinned by that step's rows.

## 1. Scope, base and inputs

- **Items:** Build impact (1) to (19) of spec "Fold J, slice J2"
  (FOLLOWUPS `mr-fold-j2-build`, one `owed-to-build` line each), and that
  entry's further lines: **(1) AT26b**, **(11) N1**, **(2) r1**, **(3)
  r1**, **(4) r1**, **(10) r1**, **(3) r1-open**, **(10) r1-open**,
  **(10) r1-open `@<h>`**, **(13) r1**, **(15) r1**, **(16) r1**, **(18)
  r1**, **(2), (8) r3**, **(3) r3** and the row-text must-fix **r3 I3**
  (applied in the RED commit, §8 edit E1). §2 maps each to its step.
- **Plan must-decide:** FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`
  (AT21 has no 8-shapes form). Its fix text **cannot be adopted as
  written**: its fixture RB8 is refused by today's `create` (measured,
  §3.1 D1), so it is question **Q1** (§3.2), answered A (Brian,
  2026-10-16) and built. The answers also add **Q2 = B** (a plan-owned
  spec erratum: the heir plate check's `--keys`, one quoted value per
  plate, re-graded r1 M13; FOLLOWUPS `mr-fold-j2-plan-q2-heir-bag-plates`,
  build line (13) Q2) and **Q3 = A** (the `@<h>`-only row and its
  fixture).
- **Base:** `origin/master` after this PR (with its answers' plan fold)
  merges (written against `d7447993`, which holds the merged J1 build and
  the export epoch-scan fix; its full suite: `3938 tests run: 3938
  passed, 34 skipped`, measured). This build plans no J3 item (§3.1 D8).
- **Branch:** `build/fold-j2`. **Worktree:**
  `/scratch/code/shibboleth/mr-fold-j2-build` (never under `/tmp`;
  `target/` stays in it).
- **Toolkit branch:** `build/mr-fold-j2-manual` in bg002h/mnemonic-toolkit,
  worktree `/scratch/code/shibboleth/mt-mr-fold-j2-manual`, from that
  repo's `origin/master` (step 9).
- **New files:** mr-cli `tests/fj2_common/mod.rs`, `tests/fj2_root.rs`,
  `tests/fj2_t21.rs`, `tests/fj2_room.rs`, `tests/fj2_seats.rs`,
  `tests/fj2_pages.rs`, `tests/fj2_guard.rs` and the guard row's base
  capture (step 1, P's design); each test file is listed in
  `tests/all.rs` by `#[path]` (CLAUDE.md; `every_test_file_is_listed`).
  Other new files are named in their steps.
- **Wire change: no.** No dependency change (no `cargo vendor`). No
  `.github/` or CI change.
- **Flag changes:** `create --root-first-card`, `create --root-letters`;
  `create --root` and `--seat-map` taken with `--addendum-to` and
  `--supersedes`; `mr procedure`'s three new pages; `mr --help`'s pages
  and root procedures. The toolkit manual's `mr` chapter changes in
  lockstep (Build impact (18); step 9).
- **Toolchain (papercut, `/scratch/code/papercuts.md` 2026-10-01,
  2026-10-08):** on 13764k `/usr/bin/cargo` (Arch) precedes rustup and
  ignores `rust-toolchain.toml` (1.85.0). Every cargo command runs in a
  shell that first ran

  ```sh
  export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
  ```

  and `cargo clippy --version` must print `clippy 0.1.85 (4d91de4e48
  2025-02-17)`; any other version: stop and ask (`cargo +1.85.0` alone
  runs `/usr/bin`'s clippy 1.98 and gives 9 false errors).
- **`MR_REQUIRE_TOOLS=1`** on every local gate run, as J1's, so a missing
  `mk`/`ms`/`md` tool fails instead of skipping.

## 2. The items and where each is built

The GREEN steps (§5) are, in order: **C** the codec, every §5e text and
the successor command (step 2), **F** flags, usage, roots on a first
card, root letters and `--seat-map` (step 3), **A** `create
--addendum-to` on a root set: AT21 and AT18 whole (step 4), **N**
`create --supersedes` with a new root, AT22 and AT29 (step 5), **K** the
move check T21 on a later card, the heir plate check, AT32 and `mr
child` (step 6), **P** `mr procedure`'s pages, the root procedures and
the guard row (step 7); then **B** bookkeeping and the phase-close gate
(step 8), **T** the toolkit (step 9), the draft PRs and the hand-off
(step 10). Each FOLLOWUPS line is closed by the GREEN commit after which
every row it names passes (the latest §4.3 home of its rows, or the step
that builds the last part it names when that is later); step 8's edits
write that commit's hash into it.

| Item | What | Built in | Closing GREEN |
|---|---|---|---|
| **(1)** | `create` flags: `--root`, `--seat-map` with a later card; `--root-first-card` (T25 = AT23, AT24); `--root-letters` (values, conflict, help, the usage refusal on `--supersedes --root -`, AT87c) | F (texts AT87c: C) | K |
| **(1) AT26b** | AT26b on a `--supersedes --root -` run, step 6, before any prompt | C (text), F | N |
| **(2)** | AT21 in all its forms; no usage check of *Root mode: order of the run* on an `--addendum-to --root -` run | C (texts), F (usage order), A | K |
| **(2) r1** | AT21 after the `--shapes` file; *No seat for a new root*; option (1)'s " …" | C, A | K |
| **(2), (8) r3** | AT21 option (2)'s and AT18 line 4's consent-flag clause and run-again sentence | C, A | N |
| **(2) r4** | AT21's 8-shapes form (§3.2 Q1 = A) | C (text), A | N |
| **(2) r1-front** | AT21's *No room* form (option (1) not printed); AT18 in place of AT21 when option (2) would not print either (review r1 `front` I1, owner (a)) | C (text), A | N |
| **(3)** | `--supersedes --root -`: root-made seats, AT22, the new-root successor as its root's first card, T5 over the chain cards | C (texts), F (root-made seats), N | K |
| **(3) r1** | AT22 in step 8, a privacy replacement kept; AT80 deferred; `verify` lines with <chain cards> | N | N |
| **(3) r1-open** | AT22's <replaced seats> and its empty form | C, N | K |
| **(3) r3** | AT80 deferred only for a seed-replaced `@<p>` | N | N |
| **(4)** | `chain::` successor command: part 1b, part 3's new-root form, H-S's new-root source line, part 4a, one backtick pair | C | A |
| **(4) r1** | part 1b's <list> in capitals, each once, ascending | C, F | A |
| **(5)** | T10 (AT25) in *Root mode: order of the run* | F | F |
| **(6)** | AT26 after each root's "has now made letters" line | F | N |
| **(7)** | `--seat-map` on a later card, the kept-seat refusal | F | F |
| **(8)** | AT18 whole (both forms, AT76 and hot lines, the command) | C, A | A |
| **(9)** | AT17's way out on every form | C | C |
| **(10)** | AT28, AT29, the successor's root rehearsal line | C (texts), A (AT29 in AT18), N (AT29), K | K |
| **(10) r1** | AT28 and the rehearsal line once per root plate; every kit line named | C, F, K | K |
| **(10) r1-open** | AT28's, the rehearsal line's and AT29's kept seats; <kept root letters> | F, N, K | K |
| **(10) r1-open `@<h>`** | the `@<h>`-only successor: the build's check (it exists), then the row `fj2_t21_hot_seat_only_kept` on fixture RHB/RHBR (§3.2 Q3 = A) | K | K |
| **(11)** | `mr child`: AT27 on a successor, AT20's way out | C (texts), K | K |
| **(11) N1** | AT27 on an addendum | K | K |
| **(12)** | the later-card line with `--root-letters <list>`, AT31 | C | N |
| **(13)** | the heir plate check on a later card | C (text), K | K |
| **(13) r1** | a room successor's added seats; a new-root successor's day-0 line with <chain cards> | K, N | K |
| **(13) Q2** | the heir plate check's `--keys`, one quoted value per plate, and its `--seeds "<NAME>_PLATES"`, every ms1 plate of the bag (the S1 fold), in J2's line and fold I's (§3.2 Q2 = B, Q12) | C (texts), K | K |
| **(14)** | AT32, `create --addendum-to`'s last stdout line | K | K |
| **(15)** | `mr procedure` and `mr --help`: J2's three pages | P | P |
| **(15) r1** | the pages' `@I`, `@J`; "Adding a person"'s `--no-other-addenda` | P | P |
| **(16)** | RPI's root plate and "Later cards" paragraphs | P | P |
| **(16) r1** | RPI's "The first sitting", step 5, and its worked example | P | P |
| **(17)** | `--root-first-card` in every existing `--root -` test; the golden re-pins; the guard row | F, C, P | P |
| **(18)** | the toolkit manual's `mr` chapter in lockstep | T (step 9) | (toolkit PR) |
| **(18) r1** | the manual's first-sitting texts and the r1-reworded texts | T | (toolkit PR) |
| **(19)** | the J1 and fold I rows J2 changes | C, F, A, K, P | P |
| **r3 I3** | `fj2_heir_check_addendum`'s privacy half (TRACE row text) | R (TRACE, edit E1) | K |

The command check that every numbered item maps to a step (run by the
author; step 0 runs it again):

```sh
python3 - <<'PY'
import re
plan = open("design/PLAN_build_fold-j2.md").read()
table = plan[plan.index("| Item | What |"):]
table = table[: table.index("\n\n")]
items = re.findall(r"^\| \*\*\((\d+)\)\*\* \|", table, re.M)
print(len(items), sorted(set(map(int, items))) == list(range(1, 20)))
PY
```

Expected: `19 True`.

## 3. Decisions and open questions

### 3.1 Decisions this plan made

1. **D1: `mr-fold-j2-r4-at21-eight-shapes` is not adopted as written; it
   is question Q1** (FOLLOWUPS, review r4 I1; the brief's default was the
   reviewer's fix text, "measured on real code"). **Measured at
   `d7447993`**: the fix text's fixture RB8 (RB's command with
   `--shapes RB8.shapes`, block k `wsh(or_d(multi(2,@0,@1,@2),
   and_v(v:pk(@1),older(<52560+k>))))`) exits 2: "mr: placeholder @1
   occurs 2 times: no BIP 388 signer can register this set's members;
   give each occurrence its own seat …" (the fix text: "The fixture
   asserts exit 0; if it does not, stop and ask"). With block k
   `wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(<52560+k>))))` instead
   (each placeholder once), RB8 exits 0, RB8A without `--root -` meets
   AT18's 8-shapes sentence as the fix text expects AT21 to pre-empt, and
   the run-what-you-print leg's non-root analogue (a room successor of
   RB8 with RB8's blocks 0 … 6 then RBA's block, @0 an ordinary E, @3 an
   ordinary F, `--keys @1=C1r1 @2=D2r1`) exits 0 with AT9's dropped form
   for RB8's shape 7. The plan builds Q1's option A (that block, the rest
   of the fix text verbatim): step C's AT21 text has the *Eight shapes*
   form, step A's row `fj2_at21_eight_shapes`, `fj2_common::rb8_blocks`.
   This PR's first commit records the measurement in FOLLOWUPS (the entry
   stays `open`); the spec bullet, Build impact (2)'s line, the TRACE row
   and the FOLLOWUPS disposition land with the plan fold that records
   Brian's answer (§3.4, edits Q1 to Q5; answered A and applied).
2. **D2: granularity.** Every change is an edit block, applied and run by
   this plan's authors: every row, every text, every flag, every function
   body (steps C, F, A, N, K and P are complete edit blocks; their "What
   to build" prose explains the blocks and is not an instruction to write
   code). The implementer writes no test and no function body; it applies
   blocks, runs commands and compares output. (J1's D2 left five steps'
   bodies and six test files to the implementer; its whole-diff r1's
   twelve Importants traced to those gaps.)
3. **D3: one RED commit, then six GREEN commits** in the order C, F, A,
   N, K, P (texts and the command first; then the flags and step 1 that
   every root row needs; then the addendum and successor runs, which
   section authors wrote in parallel against C + F; then the move check,
   the heir check and `mr child`, which read both; then the pages and the
   guard), each with its home rows (§4.3), then the close commit.
4. **D4: test files**: TRACE's five (`fj2_root.rs`, `fj2_t21.rs`,
   `fj2_room.rs`, `fj2_seats.rs`, `fj2_pages.rs`) and `fj2_guard.rs` for
   the guard row and its capture; fixtures in `fj2_common/mod.rs`,
   declared once in `tests/all.rs`. Two rows files hold a private helper
   their rows share (`fj2_t21.rs`, step C's; `fj2_root.rs`, step N's), as
   TRACE's file comment allows nothing against; no other `#[test]`.
5. **D5: TRACE's count row FJ2** and its paragraph (closes deferred minor
   r1 N1), written by step 1.6's script from TRACE's own Kind column.
6. **D6: fixture conventions** (TRACE leaves them open): a root run's
   stdin is the root, an empty line, two empty passphrases, then J1's
   `DEVICE` line (RH and RHK ask for the hot device's label after the
   root; measured); `first_card` adds `--root-first-card` to a journey's
   arguments only when absent (before and after Build impact (17));
   `root_with_letters` builds letter A, the mask and FX4's tail, and
   checks itself with `mr child` (`root_with_letters("EF")` equals FX4's
   words: measured).
7. **D7: every printed text is the spec's**, in
   `mr_codec::chain_text` (sections "fold J slice J2" and "fold J slice
   J2: flags"); no row builds an expected text with it (§4.1).
8. **D8: no J3 item is planned.** The J3-owed `#[ignore]`d help test
   `fi_help_prints_the_thirteen_procedures_word_for_word` is extended to
   the three pages and stays ignored with its J3 reason (step P);
   `fj2_proc_list_and_help` checks the pages now.
9. **D9: every new `Failure::usage` site** (steps F and K) is added to
   `m12_fold_usage_error_closed_list` in the same commit.
10. **D10: every `fj2_*` expectation was measured against the J1 build**
    where today's code can run it (deferred minors r1 M15, r2 M8,
    closed): every fixture with its J2-only flags dropped (§4.1's list:
    each exits 0, AN0/AHN0/AN8 meet AT18's first sentence), and each
    section author ran every leg their code reaches, with mutations
    (each section's "Machine checks"). The row-text defects found are
    TRACE edits in step 1 (§8, letter E: E1 the r3 I3 fix; E100, E200,
    E201, E300 to E302, E400, each with its measurement), under the
    owner's J2 last-round rule (row-text defects go to the build's RED
    commit).
11. **D11: the J1 guard** `fj1_first_card_outputs_gain_only_j1_lines`
    learns each J2 line in the step that prints it (C's edits C14, C15:
    the later-card line and AT31; F's F40: AT26), so it passes at every
    step.
12. **D12: steps' own decisions within the spec** are listed under each
    step's "Author choices" and "Deferred minors"; each is forced by the
    spec's text or a placement the spec leaves free, and none changes what
    a row pins. Where a section author found the spec silent, the point is
    a §3.2 question, built for its recommendation.

### 3.2 Open questions for Brian (`J2-PLAN-OPEN`)

**All twelve are answered** (2026-10-16: Q1 by Brian; Q2 to Q12 by the
Opus architect on Brian's word; `design/agent-reports/plan-fold-j2-open-opus.md`).
The build does not start until every question below is answered; the
plan fold that records the answers writes, after each question, a line
`<!-- J2-PLAN-OPEN Qn ANSWERED: <option> -->` (step 0 counts them). Each
question names its spot, its options, the recommendation and what it
means in plain words. **The plan is built for each recommended option**;
an answer other than the recommendation needs a plan fold before the
build (the edits it changes are named).

**⚠ Q2 is a re-graded deferred minor, now Important** (r1 M13: a printed
command that fails as filled in a typical case); answered B and built (a
spec erratum in this PR).

#### J2-PLAN-OPEN Q1: AT21's 8-shapes form, with a fixture that `create` takes (FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`)

- **Spot:** the fix text's TRACE row `fj2_at21_eight_shapes`, fixture
  RB8: block k `wsh(or_d(multi(2,@0,@1,@2),and_v(v:pk(@1),older(<52560+k>))))`
  names @1 twice; `create` refuses RB8, exit 2, "placeholder @1 occurs 2
  times" (measured at `d7447993`; §3.1 D1).
- **A** (recommended): adopt the fix text with block k
  `wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(<52560+k>))))` (each
  placeholder once; measured: RB8 exits 0, RB8A's non-root analogue meets
  AT18's 8-shapes sentence, the successor leg's non-root analogue exits
  0 with shape 7 dropped). Everything else verbatim: §3.4's edits Q1 to
  Q5. **B**: another block the owner names (a plan fold re-measures it).
  **C**: leave AT21 without its 8-shapes form (the Important stays: the
  printed command, filled as written, is refused for 9 shapes).
- **In plain words:** the reviewer's text is right; only its test card
  cannot be made. A swaps one key in the test card's extra shapes.
- **Rows:** `fj2_at21_eight_shapes` (step A writes it; home N).
- **Answered: A** (Brian, 2026-10-16). Built: §3.4 edits Q1 to Q5 applied by the answers' fold.

<!-- J2-PLAN-OPEN Q1 ANSWERED: A -->

#### J2-PLAN-OPEN Q2 ⚠: the heir plate check's `"<NAME>_BAG_MK1_PLATES"` holds several plates on a later card (re-graded deferred minor r1 M13)

- **Spot:** §5e *The heir plate check on a later card*: `--keys
  \"<NAME>_BAG_MK1_PLATES\"`, glossed "that bag's mk1 plates" (fold I's
  heir line has the same form). On a later card an heir's bag usually
  holds several mk1 plates (dan's sheet in `fj2_heir_check_addendum`
  lists three; the room successor's six). Filled as printed, all of them
  inside the one pair of quotes, `mr verify` refuses: exit 1, "mr:
  `--keys` value 1: key 1: its strings belong to 3 plates: give each
  plate as its own quoted value" (measured by step K's author). It fails
  closed and names the fix, but the printed command fails as filled in
  the typical case, so the likelihood test does not make it Minor.
- **A**: keep the frozen text; the build prints it as written (step K
  builds A), the rows fill one quoted value per plate (fold I's
  convention), and the gloss is filed for the next spec PR. **B**
  (recommended): a spec erratum, the owner's ruling: print `--keys
  \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\" …`, one quoted
  value per plate of the bag, as T20's line prints `\"KEY_1\"
  \"KEY_2\"`, in J2's line and fold I's together. B needs a plan fold:
  step C's `heir_plate_check_chain` and fold I's `heir_plate_check`, and
  the expected literals of `fj2_heir_check_*` and the fold I heir rows.
- **In plain words:** an heir following the line literally gets a
  refusal (that tells them what to do); B makes the line right as printed.
- **Rows:** `fj2_heir_check_successor`, `fj2_heir_check_addendum`,
  `fj2_heir_check_room_successor_added_seat`, `fj2_heir_check_new_root_successor`.
- **Answered: B** (the Opus architect, 2026-10-16, on Brian's word "let Opus review and decide now"; `design/agent-reports/plan-fold-j2-open-opus.md` Q2): A ships a printed command that fails as filled with any bag of two or more plates (measured on later cards and on first cards: j3's heir bags hold six), so B. The spec erratum (§3.4 edits Q6 to Q9) prints `--keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\"` and then ", <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each", in J2's line and fold I's. Built: step C's edit C5 (both functions), C14 (the J1 guard maps the base's heir lines with `fj2_common::heir_line_q2`), RED edits R112 to R114 (`heir_line_q2`; fold I's two heir tests rewritten, home C), K's R500 and R502 and N's R403 (the rows' text and fills: plate 1 in `_PLATE_1`, the rest after `_PLATE_2`), P's R602 (the J2 guard maps the base's heir lines), E2 to E5 (the four rows' TRACE text), T17's heir line; FOLLOWUPS `mr-fold-j2-build` (13) Q2 (closed by step 8's B36).

<!-- J2-PLAN-OPEN Q2 ANSWERED: B -->

- **The S1 fold** (Brian, 2026-10-16, on the Fable architect's S1,
  `design/agent-reports/plan-fold-j2-open-fable-s1.md`): Q2 stays B. The
  Q12 side case below, graded Important, is folded into this erratum,
  fold I's line included: both lines print `--seeds \"<NAME>_PLATES\"`
  and gloss ", <NAME>_PLATES that bag's ms1 plates, comma-separated
  inside the one pair of quotes, or one pair of quotes each, and
  <NAME>_BAG_MK1_PLATE_1, …". Built: C5, R112 to R115, R403, R500, R502,
  E2 to E5, T17, T18 and §3.4's Q6 to Q11, Q13, Q14 and Q20 (row
  `fj2_heir_check_two_seats`, home C). The S1 Minor (spec §7's
  numbered-form list lacks the heir line) is deferred,
  `mr-fold-j2-plan-s1-deferred-minor`.

#### J2-PLAN-OPEN Q3: the fixture for a successor whose only kept root-made seat is `@<h>` (FOLLOWUPS `mr-fold-j2-build` (10) r1-open `@<h>`)

- **Spot:** that line: "The build first checks whether `create` accepts
  a hot seat numbered below its parent's; if it does, it adds a row … and
  stops to ask for the fixture". Measured (step K's author): it does, on
  an ordinary and on a `--root` first card, and a room successor dropping
  `@<p>` exits 0; step K's code prints neither AT28 nor the rehearsal
  line there.
- **A** (recommended): fixture **RHB** (`mr create --network testnet
  --shapes RHB.shapes --root - --root-first-card --seat-map hot,C,B
  --hot-child B:24 --hot @0 --first-hot-child B --keys @1=C1r0
  @2=FX5.B2r0 --role alice=creator:B,C --no-other-cards-on-these-paths`,
  stdin FX5, one block `template
  wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`, `slots
  none`) and its room successor **RHBR** (`mr create --network testnet
  --supersedes RHB --no-other-addenda --room 16 --shapes RHBR.shapes
  --keys @1=C1r1 --role alice=creator:B,C --hot-child B:24 --seeds
  "<FX5.B words>" --root-letters B --no-other-cards-on-these-paths`, one
  block `template wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))`,
  `slots none`), and the row `fj2_t21_hot_seat_only_kept` (`fj2_t21.rs`,
  home K): "RHBR: exit 0; no line beginning "before you engrave this
  card"; no kit notes line beginning "rehearse yearly, on the offline
  computer: `mr child --check --network testnet MR1_CARD`, typing in
  turn"". A plan fold adds the TRACE row, the fixture and the test. **B**:
  another fixture the owner names. **C**: no row (code review only).
- **In plain words:** the case exists; A pins that nothing is printed
  for it.
- **Rows:** the new row only.
- **Answered: A** (the Opus architect, 2026-10-16; report Q3). Measured: RHB exits 0; RHBR exits 0 and prints neither line. Built: RED edits R504 (`fj2_common::{rhb_args, rhb, rhbr_args}`) and R505 (the row, `fj2_t21.rs`, home K), §3.4 edit Q12 (the TRACE row), the row table. The row pins the outcome, not `t21_letters`' `@<h>` exclusion: with that exclusion removed RHBR still prints neither line, since the hot seat's letter (I) is no root letter (measured).

<!-- J2-PLAN-OPEN Q3 ANSWERED: A -->

#### J2-PLAN-OPEN Q4: J2's "Later cards" paragraph keeps "Loss and theft are a later version of `mr`'s."

- **Spot:** §5c's "Later cards" paragraph at `d7447993` already carries
  J3's text (J3's spec removed its last sentence), while §5e *Texts J2
  retires* says J2's rewording has "Loss and theft are a later version
  of `mr`'s." and J3 removes it, and `fj2_proc_later_cards_text` asks
  for the paragraph "word for word as §5c".
- **A** (recommended; built, step P): RPI prints J2's rewording, §5c's
  paragraph with that sentence, as §5c read at `d0a6d47f` (the J2 spec's
  last commit); J3's build removes it (its Build impact (8)). **B**: §5c
  as it reads now, without the sentence.
- **In plain words:** J2's help says loss and theft come in a later
  `mr`, which is true until J3.
- **Rows:** `fj2_proc_later_cards_text`; step T's T9.
- **Answered: A** (the Opus architect, 2026-10-16; report Q4). No change: built so.

<!-- J2-PLAN-OPEN Q4 ANSWERED: A -->

#### J2-PLAN-OPEN Q5: the rehearsal line's "letter <L>: replaced on this card"

- **Spot:** §5e *The successor's root rehearsal line*: `a letter this card
  replaced prints \"letter <L>: replaced on this card\"`.
- **A** (recommended; built, step C): printed as written, `<L>` and all:
  it quotes the form `mr child --check` prints for any replaced letter,
  in kit notes where no single letter fits. **B**: one clause per
  replaced letter of `--root-letters`, filled; none when no letter was
  replaced.
- **In plain words:** A leaves a `<L>` placeholder in a kit note.
- **Rows:** none pins the clause.
- **Answered: A** (the Opus architect, 2026-10-16; report Q5). No change: built so.

<!-- J2-PLAN-OPEN Q5 ANSWERED: A -->

#### J2-PLAN-OPEN Q6: AT21 *Letters short*'s "<what> … joined by "and""

- **A** (recommended; built, step C): " and " between every two items
  ("seat @0 and seat @1 and the new person's seat @3"), the spec's
  words. **B**: joined as a list ("seat @0, seat @1 and …").
- **In plain words:** an unusual but literal list. **Rows:** none.
- **Answered: A** (the Opus architect, 2026-10-16; report Q6). No change: built so.

<!-- J2-PLAN-OPEN Q6 ANSWERED: A -->

#### J2-PLAN-OPEN Q7: `--root-letters`' whitespace and empty items

- **Spot:** §5e *Root-made seats*: "letters B … P, comma-separated,
  either case; a letter given twice counts once; the argument parser
  refuses any other value" does not say whether `" b , d"` or `B,,D`/`B,`
  are such values.
- **A** (recommended; built, step F): trim each item, refuse an empty
  item. **B**: as `--seat-map` reads (trimmed, empty items skipped).
  **C**: no trimming.
- **In plain words:** A refuses `--root-letters B, D` (two shell words)
  at the parser, naming the flag; B would read `B` and take `D` as a
  template. **Rows:** none.
- **Answered: A** (the Opus architect, 2026-10-16; report Q7). No change: built so.

<!-- J2-PLAN-OPEN Q7 ANSWERED: A -->

#### J2-PLAN-OPEN Q8: AT21's and AT18's added-seat letter from `--seeds` at step 7 (deferred minor r3 M2)

- **Spot:** §5e *AT21* *Letters* and *No room* line 2 read an added
  seat's letter "from its `--seat-map`, `--seeds` or `--word1`" at step
  7, but `--keys` and `--seeds` are read at step 8.
- **A**: `--seat-map` and `--word1` only (a seat only `--seeds` names is
  "named nowhere"). **B** (recommended; built, step A): step 7 also reads
  `--keys` and `--seeds` from the command line into a report that is
  dropped (nothing printed, no stdin read; their refusals stay step
  8's, which this run never reaches).
- **In plain words:** with B an heir added with `--seeds` alone is filled
  by the new root, as the spec's list says. **Rows:** none.
- **Answered: B** (the Opus architect, 2026-10-16; report Q8). No change: built so.

<!-- J2-PLAN-OPEN Q8 ANSWERED: B -->

#### J2-PLAN-OPEN Q9: an addendum given `--root -` that adds no seat (deferred minor r3 M3)

- **A** (recommended; built, step A): AT21 prints as for any run (option
  (1) speaks of "the new seat"; with no fresh letter as well, "at a free
  letter ()" and, with `--root-letters`, *Letters short* for <R>).
  **B**: with no added seat and no fresh letter, AT17 for the first seat
  of <R> in place of AT21.
- **In plain words:** a refusal with an empty "()" in a case no typical
  run reaches; nothing is made either way. **Rows:** none.
- **Answered: A** (the Opus architect, 2026-10-16; report Q9). No change: built so.

<!-- J2-PLAN-OPEN Q9 ANSWERED: A -->

#### J2-PLAN-OPEN Q10: a `--role` value that does not parse, read at step 7 or 8

- **Spot:** AT21's *Letters* and AT18/AT29 (step 7), AT22's <replaced
  seats> and AT29 (step 8) read roles; `create` parses `--role` at step
  10.
- **A** (recommended; built, steps A and N): those steps read every value
  that parses and leave the rest to step 10's refusal, unmoved. **B**:
  refuse a value that does not parse at step 7 or 8.
- **In plain words:** with a malformed role a refusal may take another
  form; the run is refused either way. **Rows:** none.
- **Answered: A** (the Opus architect, 2026-10-16; report Q10). No change: built so.

<!-- J2-PLAN-OPEN Q10 ANSWERED: A -->

#### J2-PLAN-OPEN Q11: which card AT22's hot clause reads

- **Spot:** AT22's ", the hot seat included when your old root made its
  parent" "prints only on a card with a hot seat".
- **A** (recommended; built, step N): the predecessor (the live base
  card whose hot entry the chain has), as AT21 reads the same clause.
  **B**: the new card.
- **In plain words:** a room successor dropping `@<h>` still names the
  old root's seats with A. **Rows:** none.
- **Answered: A** (the Opus architect, 2026-10-16; report Q11). No change: built so.

<!-- J2-PLAN-OPEN Q11 ANSWERED: A -->

#### J2-PLAN-OPEN Q12: the heir plate check for one heir with several new seats, or a letter two heirs list

- **A** (recommended; built, step K): one line per new seat and per heir
  role listing its letter, each distinct line once (seats ascending, then
  `--role` order). **B**: one line per seat, the first heir role. **C**:
  one line per seat, duplicates kept.
- **In plain words:** each heir gets the line once per bag. **Rows:**
  none for the rule (every later-card row has one new heir seat).
- **Answered: A** (the Opus architect, 2026-10-16; report Q12). No change: built so.
- **Side case** (Fable S1, graded Important; Brian 2026-10-16: folded into
  Q2's erratum): one heir on two or more seats holds an ms1 plate per
  seed, and `--seeds \"<NAME>_PLATE\"` filled with one exits 1, "seat
  @<i>, letter <L>: no seed and no plate given". Measured at `d7447993`
  with the new line's fills (`mr verify` as installed): `3of5-2heirs`,
  `dan=heir:I,C`, testnet: comma-separated 0, one value each 0, one plate
  1; `root_fixtures::j3()` with `bob=heir:D,G`: 0, 0, 1 (seat @6, letter
  G); J1's one-seat Bob: 0; a plate matching no seat added: 0 (no seat
  bound to it). Fixed by `--seeds \"<NAME>_PLATES\"` (Q2's S1 fold
  above); row `fj2_heir_check_two_seats` (first card; the later-card
  line's `--seeds` is the same `mr verify` reading).

<!-- J2-PLAN-OPEN Q12 ANSWERED: A -->

### 3.3 Deferred minors: decided, re-graded, re-owned

Every open `deferred-minor` line of the J2 entries
(`mr-fold-j2-open-deferred-minors`, `mr-fold-j2-spec-r1-deferred-minors`,
`mr-fold-j2-r1-open-deferred-minors`, `mr-fold-j2-spec-r2-deferred-minors`,
`mr-fold-j2-spec-r3-deferred-minors`, `mr-fold-j2-spec-r4-deferred-minors`)
whose owning phase is "the J2 plan" or "the J2 build" is listed here. The
spec is frozen: a Minor whose fix is a spec text change stays Minor and is
re-owned; a Minor the build can settle within the spec is decided in the
step named (its "Deferred minors" subsection gives the spec sentence that
decides it and the row that pins it). The plan changes spec text only
through the answers' fold (§3.4: Q1's AT21 bullet, Q2's heir plate check
in §5e and §7 and Build impact (13), (17)); the texts the build adds are
the spec's. **One deferred minor is re-graded by measurement: r1 M13 is
Important (Q2, ⚠), answered B and closed by the answers' fold.** No other
open deferred minor's text is changed by those edits (r1 M9, the heir
plate check's place, is untouched: Q6 rewords only its command and
gloss), so none other is re-graded.

#### Lines owned by "the J2 build"

| Entry, item | Disposition |
|---|---|
| open-deferred F4 (AT21 with <seats> empty and no added seat the new root fills) | decided, step A: §5e's *No seat for a new root* form (rows `fj2_at21_no_seat_for_new_root`); closed |
| open-deferred F5 (`SeatMapDisagreesSeed`'s "seed 0") | stays Minor (fails closed); step F's `fj2_t10_own_key_seat_letter_check` pins around it |
| r1 M5 ("argument parser conflict" where clap reports a missing requirement) | decided, step F: `--root-first-card` `requires = "root"`, clap's missing-requirement text, pinned by `fj2_flag_root_first_card_needs_root` (TRACE edit E200) |
| r1 M7 (AT27's "replaced on this card" for a letter a room successor dropped) | decided, step K (§5e AT27's rule reads it so); stays Minor for the text |
| r1 M8 (AT21's *Letters short* when only A is free) | stays Minor (step C) |
| r1 M9 (the heir plate check's place) | decided, step K: right after the order (after AT14 on a successor), as the rows pin |
| r1 M13 (`--keys "<NAME>_BAG_MK1_PLATES"` as one value) | **re-graded Important: Q2 ⚠** (step K's measurement); answered B: spec erratum (§3.4 Q6 to Q9), closed by FOLLOWUPS `mr-fold-j2-plan-q2-heir-bag-plates`, built as `mr-fold-j2-build` (13) Q2 |
| r1 M14 (a carry-over privacy-replacing a root-made heir seat prints AT76 but no AT29) | stays Minor, within the spec (step N) |
| r2 M1 (`fj2_newroot_carry_over_runs` runs the T20 line with records) | decided: TRACE edit E400 (the row fills RB's mk1 plates) |
| r2 M5 / r3 M10 (`--seat-map` at `@<h>` on a successor) | decided, step F (today's rule; see its subsection) |
| r2 M9 (a successor whose only kept root-made seat is `@<h>`) | Q3, answered A: row `fj2_t21_hot_seat_only_kept` (R504, R505; §3.4 Q12, Q16) |
| r3 M1 ("T14" is not a `create` usage check; `rootrun::usage`'s other checks on an `--addendum-to --root -` run) | decided, step F |
| r3 M2 (an added seat's letter from `--seeds` at step 7) | Q8, answered B: built so (step A; §3.4 Q17) |
| r3 M3 (an addendum given `--root -` that adds no seat) | Q9, answered A: built so (step A; §3.4 Q18) |
| r3 M5 (AT22's <kept seats> for `@<h>`) | decided, step F (`kept_root_seats`) |
| r3 M7 (the "Adding a person" page, step 2, lacks "with everything else the command takes") | stays Minor (spec text; step P prints the spec's page); owning phase → the wording review |
| r3 M8, M9; r4 M2 (row fills left to inference; `@3` given twice) | decided: TRACE edits E300 to E302 (step A) and E400 (step N) |
| r3 M11 (`hot` at a kept non-hot seat: usage or the kept-seat refusal) | decided, step F |
| r3 N1 (`fj2_flag_root_with_later_card` restates its first clause) | Nit, unchanged |
| r3 N2 (PROCEDURES' superseded line cites head's line numbers) | decided, step P (edit P20 drops the numbers, as J3's line does) |
| r4 M1 (item 9's twelve consent flags against the kit notes' seventeen) | stays Minor (`mr` prints no consent flag; step C) |
| r4 M3 (AT21 option (1)'s "…" carries the run's `--seat-map`) | stays Minor (fails closed, names the letters; step F) |
| r4 N2 (AT18's not-linked line 4, unreachable) | decided, step C: unreachable (step 3 refuses first); no code path |

#### Lines owned by "the J2 plan"

| Entry, item | Disposition |
|---|---|
| open-deferred, ratify nit 2 (`fj2_child_at27_addendum`'s Status column "O") | Nit, unchanged (TRACE's Kind column is the build's only reader; "O" is right for an output row); owning phase → the ownerless residue (end of fold J) |
| r1 M1 (stale `fj2_*` Line columns) | Minor, unchanged: TRACE's Line column is not checked (its header); owning phase → the ownerless residue |
| r1 M2 (Build impact (4) cites `fj2_cmd_*`; (1) omits `fj2_t25_*`, `fj2_at24_help_text`) | decided for the build by §2: (4)'s rows are `fj2_at21_text`, `fj2_at18_slots_text`, `fj2_flag_root_letters_values`; (1)'s include `fj2_t25_*` and `fj2_at24_help_text`. The spec text stays (frozen): Minor, owning phase → the ownerless residue |
| r1 M4 (AT23's parenthesis omits `--root-letters`; fails closed) | Minor, unchanged (spec text; the `--root-letters` usage refusal names it at the next run); owning phase → the wording review (`design/WORDING_REVIEW.md`) |
| r1 M6 (§7 `mr child`'s "(T17; on a successor, AT27)" omits the addendum case) | the build follows §5e (*What J2 changes in §5d* item 6; step K builds AT27 on an addendum, row `fj2_child_at27_addendum`); the §7 text stays: Minor, owning phase → the wording review |
| r1 M10 (AT26b's "every other seat is an ordinary seed to this run" beside a new root's added seats) | Minor, unchanged (spec text; fails safe: AT26b only prints); owning phase → the wording review |
| r1 M11 (§7 `create` "Later cards, slice J2" missing from the status block's list) | Minor, unchanged (status-block text); owning phase → the ownerless residue |
| r1 M12 (AT29's `@<p>` branch has no row) | Minor, unchanged: step N builds the branch as §5e gives it; no row is added (a new row is a TRACE change beyond the fix texts); owning phase → the J2 whole-diff review, which reads that branch |
| r1 M15 / r2 M8 (re-run every `fj2_*` expectation against the J1 build before RED) | **closed by this plan** (§3.1 D10: every leg today's code can run was measured at `d7447993`) |
| r1 N1 (TRACE "Counts per phase" has no FJ2 row) | **closed by step 1.6** (the FJ2 count row and paragraph) |
| r1-open m1, m2, m3 (AT22's forms; AT28's failure branch with an unnamed plate) | Minor, unchanged (spec texts; each fails closed and prints no command that fails); owning phase → the wording review |
| r2 M2 (AT29's "take the root plate out" names no root) | Minor, unchanged (fails closed: the wrong plate gives AT20); owning phase → the wording review |
| r2 M3 (T10's "whenever a card it made a seat of is given" overstates) | Minor, unchanged (spec text; step F builds T10 as §5e lists its inputs); owning phase → the wording review |
| r2 M4 (AT21's *Hot seat not in <seats>* and *Letters short* have no row) | Minor, unchanged: step A builds both forms; no row added; owning phase → the J2 whole-diff review |
| r2 M11 (the status block names only `fi_kits_later_card_line` as rewritten) | Minor, unchanged; this plan treats both rewritten rows (`fi_kits_later_card_line`, `fi_create_root_order_of_the_run`) as rewritten (steps C, F); owning phase → the ownerless residue |
| r2 N1, N3 (AT21's "Either (1), …"; AT22's "your old root's words") | Nit, unchanged; owning phase → the wording review |
| r2 N2 (`fj2_child_at27_successor` names "the check-now line") | decided by step K (its row reads the line it names as K's section states) |
| r2 M6, M7 (AT26b/AT26 on stdout; `--root-letters` on a set made without a root) — J3 disposition moved them to the J2 plan | Minor, unchanged (both fail closed or only print); owning phase → the owner, after the fold J specs |
| r2 design concern (AT28's looping failure remedy) — J3 disposition moved it to the J2 plan | ungraded, unchanged; owning phase → the owner, after the fold J specs |
| r3 M4 (AT22's non-empty form's first remedy), r3 M6 (AT87c's "or leave <L> out" against AT26b) — J3 disposition | Minor, unchanged (fail closed, print no command); owning phase → the wording review (M6 is also WI-39) |
| r3 design concern (AT18 composes part 1b only when given) — J3 disposition | ungraded, unchanged; owning phase → the owner, after the fold J specs |
| r4 N1 (item 9's "A card of this set" includes other sets' `--sibling` cards) | Nit, unchanged: it changes no byte `mr` prints (`mr` prints no consent flag); owning phase → the wording review |
| r4 M4 (AT80 and AT83 print H-S's §5d source line in a new-root run) — J3 disposition | Minor, unchanged (fails closed); owning phase → the owner, after the fold J specs |

### 3.4 The answers' edits (applied by the answers' plan fold, not by the build)

The answers' plan fold (Q1 = A, the owner's; Q2 = B and Q3 = A, the Opus architect's) applied these with `python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step Q` (expected: `plan-edits: applied 20 edit(s) of step Q to 3 file(s)`; Q19 and the changed texts of Q1 to Q4 are the J2 plan review r1 fold's, `front` I1; Q20 and the changed texts of Q6 to Q11, Q13 and Q14 are the S1 fold's), then ran `python3 scripts/trace-quote-check.py` (expected `0 new`, `0 stale allowlist entries`). Step 0 checks that they landed. Measured on a copy of `d7447993`'s three files: they apply and the quote check passes (4058 rows).

#### Edit Q1: `design/SPEC_refugium_mr1.md` (insert-after)

````
  @<s>" for each added seat it could not.
````

````
- **Eight shapes.** When this set's chain holds 8 shapes, or its
  shapes and the shapes this addendum was to add number more than 8
  (AT18's 8-shapes case, *No room*), the <file> clause reads ", <file>
  holding at most 8 shapes, in card seats: the shapes of this set's chain
  you keep (the predecessor's and each addendum's) and the shapes this
  addendum was to add, with the new person's seat added as seat @<s>,
  filled by the new root's child at <L+>; a room successor takes every
  shape from <file>, and one left out is dropped" and then the
  consent-flag clause, unchanged. Its added-seat words vary as *Letters*
  gives them ("filled by an ordinary seed at <L+>"; "with the new
  people's seats added as seats <list>, each filled as part 4a gives
  it"; left out with no added seat). <map>, <R>, part 4 and part 4a are
  unchanged. Option (1) is not printed (no addendum can add a shape to
  this chain): the line reads "a root makes seeds at its first card
  only, so root <n> cannot back a new seat here, and this set's chain
  has no room for this addendum. A new root for the whole set: "
  followed by option (2)'s text from "a room successor (a full move)"
  on, unchanged (*No room*, below).
- **No room** (J2 plan review r1 `front` I1; owner 2026-10-16). When
  AT18 would refuse the addendum (*No room*, either form: its shapes
  need more slots than this set has left, or the 8-shapes case),
  option (1) is not printed: the line opens "a root makes seeds at its
  first card only, so root <n> cannot back a new seat here, and this
  set's chain has no room for this addendum. A new root for the whole
  set: " and goes on with option (2)'s text from "a room successor (a
  full move)" on, its <file> clause as given above or, in the 8-shapes
  case, as *Eight shapes* gives it. When option (2) does not print
  either (*No seat for a new root*), AT18 prints in place of AT21: a new
  root would make no seed here, and AT18's room successor needs none.
````

#### Edit Q2: `design/SPEC_refugium_mr1.md` (replace)

````
> `fj2_at21_*`, `fj2_flag_root_with_later_card`;
````

````
> `fj2_at21_*`, `fj2_flag_root_with_later_card`; AT21's 8-shapes form
> (r4 I1), row `fj2_at21_eight_shapes`; AT21's *No room* form and AT18
> in place of AT21 (J2 plan review r1 `front` I1), rows
> `fj2_at21_no_room_slots` and `fj2_at21_no_room_no_seat`;
````

#### Edit Q3: `design/TRACE_mr_v0_1.md` (insert-after)

````
| §5e | L21929 | "the hot seat @<h> included when root <n> made its parent" | (produced by §5e *AT21*, <seats>, H-S, the new-root source line) RH = `root_fixtures::j4()` on testnet with `--root-first-card`; an addendum of RH adding heir seat @3 (`--word1 @3=G1 --keys @0=FX1.B0r0 @3=G3r0 --role gina=heir:G`, `--shapes` one block `template wsh(multi(2,@0,@3))`) with `--root - --root-letters B,D`: exit 1; AT21's <seats> "@0, @1 and @2", its parenthesis ", the hot seat @2 included when root 1 made its parent", its command's part 3 `--seat-map <map>` with `hot` at @2, part 5 "--replace @2 --hot-child <P'>:24 --first-hot-child <P'>" (inside the command's one backtick pair) with <P'> @0's new letter; the line ends "…, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again); seed <P'> is the new root's child: `create` derives it; give no seed and no records for it"; that command, run with `root_with_letters` of the letters AT21 names and the keys it asks for, and "…" as §5d and §5e item 9 list it (no consent flag: the addendum run was given none and RH was made with none), and neither seed <P'> nor the new child's records: exit 1, stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the refusal the clause foretells: the added shape puts @0, which spends alone in J1_TEMPLATE, in a quorum on one card), stdout holds no "card digest:"; then (the clause's run-again) the same command with `--hot-cold-seed` added: exit 0 (produced by §5e *The new-root form*, AT80 deferred: step 9 gives no AT80) | P | FJ2 | fj2_at21_hot_parent_root_made | |
````

````
| §5e | L22426 | "When this set's chain holds 8 shapes, or its shapes and the shapes this addendum was to add number more than 8" | (produced by §5e *AT21*, *Eight shapes*; FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`, review r4 I1, J2-PLAN-OPEN Q1 = A) **RB8**: RB's command with `--shapes RB8.shapes`. Its eight blocks are block 0, RB's block, and block k (1 … 7), `template wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(<52560+k>))))`, each `slots none`. The fixture asserts exit 0; if it does not, stop and ask. **RB8A**: RBA with `--addendum-to RB8`. Expected: exit 1, AT21 as `fj2_at21_text` in its *No room* form (J2 plan review r1 `front` I1: option (1) not printed, the line opening "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here, and this set's chain has no room for this addendum. A new root for the whole set: " and going on from "a room successor (a full move)"; no "Either (1)", no "funds stay where they are"), with RB8's strings for RB's, and its `<file>` clause exactly ", <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add, with the new person's seat added as seat @3, filled by the new root's child at F; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, …, and run the command again)". Nothing is read from stdin. (Run what you print, the old option (1)) RBA without `--root -` on RB8: exit 1, stderr holds "mr: no room for this addendum: this set's chain has 8 shapes, the most one chain holds.". (Run what you print) the same command, with `<file>` set to RB8's blocks 0 … 6 then RBA's block, filled as in `fj2_at21_option2_runs`, stdin FX4: exit 0. AT9 prints RB8's shape 7 in its dropped form. | P | FJ2 | fj2_at21_eight_shapes | |
| §5e | L22453 | "When AT18 would refuse the addendum (*No room*, either form" | (produced by §5e *AT21*, *No room*, the slots form; J2 plan review r1 `front` I1, owner 2026-10-16) **RB0**: RB's command with `--room 0`. **RB0A**: RBA with `--addendum-to RB0`. Expected: exit 1, stderr one line, AT21's *No room* form: "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here, and this set's chain has no room for this addendum. A new root for the whole set: " then `fj2_at21_text`'s line from "a room successor (a full move)" on, with RB0's strings for RB's; no "Either (1)", no "funds stay where they are"; nothing read from stdin. (Run what you print, the old option (1)) RB0A without `--root -`: exit 1, stderr holds "mr: no room for this addendum: its shapes need 1 slots and this set has 0 left.". (Run what you print, option (2)) the command filled as in `fj2_at21_option2_runs` (RBR.shapes for <file>), stdin FX4: exit 0. | P | FJ2 | fj2_at21_no_room_slots | |
| §5e | L22462 | "When option (2) does not print either (*No seat for a new root*), AT18 prints in place of AT21" | (produced by §5e *AT21*, *No room*; J2 plan review r1 `front` I1, owner answer (a) 2026-10-16) **RS2A8c**: RS2A with `--role gina=cosigner:G` and `--shapes` eight blocks, block k (1 … 8) `template wsh(or_d(multi(2,@0,@2),and_v(v:pk(@1),older(<52560+k>))))`, each `slots none` (RS2's one shape and eight more pass 8; <seats> is empty and the added seat is a co-signer's: *No seat for a new root*). Expected: exit 1, stderr exactly what the same command without `--root -` prints (AT18 whole), its first line beginning "mr: no room for this addendum: this set's chain has 8 shapes, the most one chain holds."; no "a root makes seeds at its first card only"; nothing read from stdin. (Run what you print) line 4's command, `@2=KEY`, `@2=WORD1` and <file> filled (G2r0, G1, RS2's shape then blocks 1 … 7), "…" the tip, the roles, the sibling answer and `--keys @0=C0r2 @1=H1r2`: exit 1, stderr's last line "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the consent-flag clause's refusal); then (its run-again) with `--hot-cold-seed` added: exit 0. | P | FJ2 | fj2_at21_no_room_no_seat | |
````

#### Edit Q4: `design/FOLLOWUPS.md` (insert-before)

````
  - **r3 I3** (row-text defect; review r3, `design/agent-reports/fold-j2-spec-r3.md`, persisted in `a2904108`, § I3; must-fix in the J2 build's RED commit under the J2 last-round rule (owner: from r3, row-text Importants go to the build, not folded into TRACE)) `fj2_heir_check_addendum`'s privacy half, "J1's S command with `--replace @2 --word1 @2=F1 --keys @2=F2r1` in place of `--word1 @2=H1 --keys @2=H2r1`", gives `--replace @2` twice if applied as written (S already holds `--replace @2`, and its `@2=H2r1` sits inside one `--keys` with @0 and @1), so the literal command is refused, usage, exit 2, "`--replace @2` is given twice", not the pinned exit 0. The build applies the report's exact replacement (its **Fix text**, verbatim): replace the clause with: "J1's S command with `--word1 @2=F1` in place of `--word1 @2=H1`, `@2=F2r1` in place of `@2=H2r1` inside its `--keys`, and `--role carol=heir:F` in place of `--role carol=cosigner:H` (S's own `--replace @2` kept, now a privacy replacement of @2): exit 0, …" (the rest unchanged). Owed to the build as a must-fix FOLLOWUPS line (row-text).: `owed-to-build`.
````

````
  - **(2) r4** (added by the J2 plan fold, J2-PLAN-OPEN Q1 = A; FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`): mr-cli `create --addendum-to` with `--root -`, AT21's 8-shapes form (§5e *AT21*, *Eight shapes*); row `fj2_at21_eight_shapes`: `owed-to-build`.
  - **(2) r1-front** (added by the J2 plan review r1 fold, `front` I1, owner 2026-10-16: option (1) not printed whenever AT18 would refuse, and answer (a)): mr-cli `create --addendum-to` with `--root -`, AT21's *No room* form, and AT18 in place of AT21 when option (2) would not print either (§5e *AT21*, *No room*); rows `fj2_at21_no_room_slots`, `fj2_at21_no_room_no_seat`, `fj2_at21_eight_shapes`: `owed-to-build`.
````

#### Edit Q5: `design/FOLLOWUPS.md` (replace)

````
- **Owning phase:** fold J J2 plan (decided before the J2 build's RED commit).
- **Status:** `open`
````

````
- **Disposition** (J2 plan, `design/PLAN_build_fold-j2.md` §3.1 D1 and §3.2 Q1; owner answer A): the fix text adopted with RB8's block k `template wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(<52560+k>))))` in place of the fix text's, which names @1 twice and is refused by `create` (measured at `d7447993`); the spec bullet and Build impact (2)'s line verbatim; TRACE row `fj2_at21_eight_shapes`; build line `mr-fold-j2-build` (2) r4.
- **Owning phase:** fold J J2 plan (decided before the J2 build's RED commit).
- **Status:** `resolved` (the J2-PLAN-OPEN fold, branch `plan/fold-j2`)
````

The answers' fold for Q2 = B and Q3 = A (J2-PLAN-OPEN Opus architect,
`design/agent-reports/plan-fold-j2-open-opus.md`) adds edits Q6 to Q18:
Q2's spec erratum (Q6 to Q9), its TRACE quote and *Rows J2 changes*
(Q10, Q11), Q3's TRACE row (Q12), and FOLLOWUPS: the build line (13) Q2
(Q13), the entry closing r1 M13 (Q14, Q15) and the dispositions of the
deferred minors that went to questions (Q16 to Q18). The four
`fj2_heir_check_*` rows' texts are row-text changes and go to the RED
commit (edits E2 to E5, §8.8).

#### Edit Q6: `design/SPEC_refugium_mr1.md` (replace)

````
  verify MR1_CARD --network <net> --set-id <id> --seeds \"<NAME>_PLATE\"
  --keys \"<NAME>_BAG_MK1_PLATES\" <chain cards>`", <name> the heir's
  role name, <NAME> it in capitals, <id> the new card's set id, <chain
  cards> AT4's, MR1_CARD, <NAME>_PLATE and <NAME>_BAG_MK1_PLATES glossed
  as §7 `create` *Root mode: day-0 checks* glosses today's heir plate
  check (the new card's strings; the heir's ms1 plate; that bag's mk1
  plates). It is today's heir plate check with <chain cards> added, so
````

````
  verify MR1_CARD --network <net> --set-id <id> --seeds \"<NAME>_PLATES\"
  --keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\" <chain
  cards>`, <NAME>_PLATES that bag's ms1 plates, comma-separated inside the
  one pair of quotes, or one pair of quotes each, and
  <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1
  plates, one quoted value each", <name> the heir's role name, <NAME> it
  in capitals, <id> the new card's set id, <chain cards> AT4's, MR1_CARD
  glossed as §7 `create` *Root mode: day-0 checks* glosses today's heir
  plate check (the new card's strings); one quoted value per mk1 plate,
  as T20's line gives `\"KEY_1\" \"KEY_2\"` (J2 plan Q2, r1 M13: one
  value holding several plates is refused); every ms1 plate of the bag in
  `--seeds` (J2 plan S1: an heir with two or more seeds holds a plate for
  each, and the line filled with one of them is refused). It is today's
  heir plate check with <chain cards> added, so
````

#### Edit Q7: `design/SPEC_refugium_mr1.md` (replace)

````
  --seeds <NAME>_PLATE --keys <that bag's mk1 plates>`" (run by the
````

````
  --seeds \"<NAME>_PLATES\" --keys \"<NAME>_BAG_MK1_PLATE_1\"
  \"<NAME>_BAG_MK1_PLATE_2\"`, <NAME>_PLATES that bag's ms1 plates,
  comma-separated inside the one pair of quotes, or one pair of quotes
  each, and <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that
  bag's mk1 plates, one quoted value each" (J2 plan Q2, r1 M13: one quoted
  value per mk1 plate; J2 plan S1: every ms1 plate of the bag, an heir
  with two or more seeds holding one for each; run by the
````

#### Edit Q8: `design/SPEC_refugium_mr1.md` (replace)

````
> <chain cards>; rows `fj2_heir_check_*`;
````

````
> <chain cards>; rows `fj2_heir_check_*`; and (J2 plan Q2, r1 M13) the
> heir plate check's `--keys`, one quoted placeholder per mk1 plate, and
> (J2 plan S1) its `--seeds \"<NAME>_PLATES\"`, every ms1 plate of the
> bag, in fold I's line as well (`error::heir_plate_check`); rows
> `fi_checklist_heir_plate_check_and_rerun_branch` and
> `fi_checklist_j1_heir_plate_check_passes` (their texts and fills
> rewritten here);
````

#### Edit Q9: `design/SPEC_refugium_mr1.md` (replace)

````
> existing golden output of a `--root` run that AT26, AT31 or the
> reworded later-card line changes is re-pinned by name in the build's
````

````
> existing golden output of a `--root` run that AT26, AT31, the
> reworded later-card line or the heir plate check's `--seeds` and
> `--keys` (J2 plan Q2, S1) changes is re-pinned by name in the build's
````

#### Edit Q10: `design/TRACE_mr_v0_1.md` (replace)

````
| §7 `create` *Root mode: day-0 checks* | L20932-20942 | "before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id <id> --seeds <NAME>_PLATE --keys <that bag's mk1 plates>`" | J1 (Bob), J3 (Bob and Carol): the check after the words prefix and, right after it, the re-run branch with its pointer; a creator-only card prints none | O | FI-8 | fi_checklist_heir_plate_check_and_rerun_branch | |
````

````
| §7 `create` *Root mode: day-0 checks* | L20932-20942 | "before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id <id> --seeds \"<NAME>_PLATES\" --keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\"`, <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each" | J1 (Bob), J3 (Bob and Carol): the check after the words prefix and, right after it, the re-run branch with its pointer; a creator-only card prints none (quote rewritten by the J2 plan fold, J2-PLAN-OPEN Q2 = B and the S1 fold) | O | FI-8 | fi_checklist_heir_plate_check_and_rerun_branch | |
````

#### Edit Q11: `design/TRACE_mr_v0_1.md` (replace)

````
(their quotes rewritten by this PR, above), and every golden output
Build impact (17) lists.
````

````
(their quotes rewritten by this PR, above),
`fi_checklist_heir_plate_check_and_rerun_branch` and
`fi_checklist_j1_heir_plate_check_passes` (the heir plate check's
`--keys`, one quoted value per plate: J2-PLAN-OPEN Q2 = B; its
`--seeds \"<NAME>_PLATES\"`: the J2 plan's S1 fold; the first's quote
rewritten by the J2 plan fold), and every golden output Build impact
(17) lists.
````

#### Edit Q12: `design/TRACE_mr_v0_1.md` (insert-after)

````
| §5e | L22163 | "the new card keeps a root-made seat other than `@<h>`" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*, every root-made seat privacy-replaced; owner 2026-10-14, r1 open Q1's sibling) RSp: exit 0; stdout holds "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)" and "seat @1: letter D kept, round 1: a new key from the same seed (privacy replacement)" (AT77) and, right before "1. Engrave this successor …", AT28 exactly as `fj2_t21_at28_addendum`'s text with `<RSp's strings> --card <RN's strings>` in place of `<RA's strings> --card <RN's strings>` ("any of letters B and D"); (run what you print) that command, stdin FX1: exit 0, "letter B: matched" and "letter D: matched"; Alice's kit notes (creator:B,D) end with the rehearsal line in `fj2_t21_rehearsal_line_successor`'s form holding "typing in turn each root plate of this set that made any of letters B and D ("; Bob's kit (heir:D) has no such line; run with MR1_CARD = RSp's strings, stdin FX1: exit 0 | O | FJ2 | fj2_t21_at28_privacy_only | |
````

````
| §5e | L22509 | "When the only root-made seat the new card keeps is `@<h>`" | (produced by §5e *The move check T21 on a later card* and *The successor's root rehearsal line*; FOLLOWUPS `mr-fold-j2-build` (10) r1-open `@<h>`, J2-PLAN-OPEN Q3 = A) **RHB**: `mr create --network testnet --shapes RHB.shapes --root - --root-first-card --seat-map hot,C,B --hot-child B:24 --hot @0 --first-hot-child B --keys @1=C1r0 @2=FX5.B2r0 --role alice=creator:B,C --no-other-cards-on-these-paths`, stdin FX5, `RHB.shapes` one block `template wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`, `slots none`: exit 0. **RHBR**, its room successor that drops @2 (B, `@<p>`): `mr create --network testnet --supersedes RHB --no-other-addenda --room 16 --shapes RHBR.shapes --keys @1=C1r1 --role alice=creator:B,C --hot-child B:24 --seeds "<FX5.B words>" --root-letters B --no-other-cards-on-these-paths`, `RHBR.shapes` one block `template wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))`, `slots none`: exit 0; its output holds "seat @2 (letter B): dropped by this card"; stdout holds no line beginning "before you engrave this card" and no line beginning "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn" | O | FJ2 | fj2_t21_hot_seat_only_kept | |
````

#### Edit Q13: `design/FOLLOWUPS.md` (insert-before)

````
  - **r3 I3** (row-text defect; review r3, `design/agent-reports/fold-j2-spec-r3.md`, persisted in `a2904108`, § I3; must-fix in the J2 build's RED commit under the J2 last-round rule (owner: from r3, row-text Importants go to the build, not folded into TRACE)) `fj2_heir_check_addendum`'s privacy half, "J1's S command with `--replace @2 --word1 @2=F1 --keys @2=F2r1` in place of `--word1 @2=H1 --keys @2=H2r1`", gives `--replace @2` twice if applied as written (S already holds `--replace @2`, and its `@2=H2r1` sits inside one `--keys` with @0 and @1), so the literal command is refused, usage, exit 2, "`--replace @2` is given twice", not the pinned exit 0. The build applies the report's exact replacement (its **Fix text**, verbatim): replace the clause with: "J1's S command with `--word1 @2=F1` in place of `--word1 @2=H1`, `@2=F2r1` in place of `@2=H2r1` inside its `--keys`, and `--role carol=heir:F` in place of `--role carol=cosigner:H` (S's own `--replace @2` kept, now a privacy replacement of @2): exit 0, …" (the rest unchanged). Owed to the build as a must-fix FOLLOWUPS line (row-text).: `owed-to-build`.
````

````
  - **(13) Q2** (added by the J2 plan fold, J2-PLAN-OPEN Q2 = B; FOLLOWUPS `mr-fold-j2-plan-q2-heir-bag-plates`): mr-codec `error::heir_plate_check` (fold I's line) and `error::heir_plate_check_chain` (J2's) print `--seeds \"<NAME>_PLATES\" --keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\"`, then ", <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each" (§5e *The heir plate check on a later card*, §7 `create` *Root mode: day-0 checks*; `--seeds`: the J2 plan's S1 fold, one heir on two or more seats); rows `fj2_heir_check_*` (`fj2_heir_check_two_seats` among them), `fi_checklist_heir_plate_check_and_rerun_branch`, `fi_checklist_j1_heir_plate_check_passes`: `owed-to-build`.
````

#### Edit Q14: `design/FOLLOWUPS.md` (insert-before)

````
### `mr-fold-j2-spec-r4-deferred-minors` — fold J J2 spec review r4: the Minors and Nits, deferred
````

````
### `mr-fold-j2-plan-q2-heir-bag-plates` — fold J J2 plan: the heir plate check's `--keys` gives a bag of several plates one value (r1 M13, re-graded Important)

- **Surfaced:** 2026-10-14, the J2 spec review r1 (`design/agent-reports/fold-j2-spec-r1.md`, M13 [pre-existing]), deferred as a Minor to the J2 build (`mr-fold-j2-spec-r1-deferred-minors` M13); re-graded Important by the J2 plan (`design/PLAN_build_fold-j2.md` §3.2 Q2, step K's measurement M7).
- **Where:** `design/SPEC_refugium_mr1.md` §5e *The heir plate check on a later card* and §7 `create` *Root mode: day-0 checks* (the heir plate check); mr-codec `error::heir_plate_check`.
- **What:** the line printed `--keys \"<NAME>_BAG_MK1_PLATES\"`, one quoted value for "that bag's mk1 plates". Filled as printed with a bag of several plates (usual on a later card, and on any first card whose heir bag holds two or more), `mr verify` refuses: exit 1, "mr: `--keys` value 1: key 1: its strings belong to 3 plates: give each plate as its own quoted value" (measured: `design/agent-reports/plan-fold-j2-open-opus.md` M-Q2a, M-Q2d). It fails closed, but a printed command fails as filled in the typical case.
- **Disposition:** J2-PLAN-OPEN Q2 = B (Opus architect, 2026-10-16, on the owner's word "let Opus review and decide now"; `design/agent-reports/plan-fold-j2-open-opus.md`): a plan-owned spec erratum in the J2 plan PR, in J2's line and fold I's together: `--keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\"`, the line then glossing ", <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each" (T20's `\"KEY_1\" \"KEY_2\"` convention); Build impact (13) and (17) amended. Build line `mr-fold-j2-build` (13) Q2. Closes `mr-fold-j2-spec-r1-deferred-minors` M13. **S1 fold** (the J2 plan's Fable architect S1, `design/agent-reports/plan-fold-j2-open-fable-s1.md`, Q12's side case, graded Important; owner 2026-10-16: folded into this erratum, fold I's line included): one heir on two or more seats holds an ms1 plate per seed, and `--seeds \"<NAME>_PLATE\"` filled with one plate exits 1, "seat @<i>, letter <L>: no seed and no plate given" (measured at `d7447993`: `3of5-2heirs` with `dan=heir:I,C`, and `root_fixtures::j3()` with `bob=heir:D,G`); both lines print `--seeds \"<NAME>_PLATES\"`, glossed ", <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and …" (both fills exit 0, measured); row `fj2_heir_check_two_seats`.
- **Owning phase:** fold J J2 plan (decided before the J2 build's RED commit).
- **Status:** `resolved` (the J2-PLAN-OPEN fold, branch `plan/fold-j2`)
- **Tier:** `v0.1-blocker`

### `mr-fold-j2-spec-r4-deferred-minors` — fold J J2 spec review r4: the Minors and Nits, deferred
````

#### Edit Q15: `design/FOLLOWUPS.md` (replace)

````
  - M13 (pre-existing: `--keys "<NAME>_BAG_MK1_PLATES"` is one value; a bag of several plates fails as glossed): the J2 build (with fold I's `error::heir_plate_check`).
````

````
  - M13 (pre-existing: `--keys "<NAME>_BAG_MK1_PLATES"` is one value; a bag of several plates fails as glossed): the J2 build (with fold I's `error::heir_plate_check`). **Closed:** re-graded Important by the J2 plan and decided J2-PLAN-OPEN Q2 = B (`mr-fold-j2-plan-q2-heir-bag-plates`); built by `mr-fold-j2-build` (13) Q2.
````

#### Edit Q16: `design/FOLLOWUPS.md` (replace)

````
  - M9 (a successor whose only kept root-made seat is `@<h>` has no row; filed `(10) r1-open @<h>`; the build's check decides whether the case exists): the J2 build.
````

````
  - M9 (a successor whose only kept root-made seat is `@<h>` has no row; filed `(10) r1-open @<h>`; the build's check decides whether the case exists): the J2 build. **Decided** J2-PLAN-OPEN Q3 = A (Opus architect, 2026-10-16): the case exists (measured); fixture RHB/RHBR, row `fj2_t21_hot_seat_only_kept`.
````

#### Edit Q17: `design/FOLLOWUPS.md` (replace)

````
  - M2 [design] (SPEC:22101-22103 AT21's Letters, SPEC:22304-22306 AT18 line 2: an added seat's letter read "from `--seeds`" at step 7, but seeds and keys are read at steps 8 and 10; changes only which AT21 (2) form prints; fails closed): the J2 build.
````

````
  - M2 [design] (SPEC:22101-22103 AT21's Letters, SPEC:22304-22306 AT18 line 2: an added seat's letter read "from `--seeds`" at step 7, but seeds and keys are read at steps 8 and 10; changes only which AT21 (2) form prints; fails closed): the J2 build. **Decided** J2-PLAN-OPEN Q8 = B (Opus architect, 2026-10-16): step 7 also reads `--keys` and `--seeds` into a report that is dropped.
````

#### Edit Q18: `design/FOLLOWUPS.md` (replace)

````
  - M3 [design] (SPEC:22139-22141: an addendum given `--root -` that adds no seat; "AT17 for the first seat the addendum run adds" with no such seat, and option (1)'s "give the new seat an ordinary seed" with none; fails closed): the J2 build.
````

````
  - M3 [design] (SPEC:22139-22141: an addendum given `--root -` that adds no seat; "AT17 for the first seat the addendum run adds" with no such seat, and option (1)'s "give the new seat an ordinary seed" with none; fails closed): the J2 build. **Decided** J2-PLAN-OPEN Q9 = A (Opus architect, 2026-10-16): AT21 prints as for any run.
````

#### Edit Q19: `design/SPEC_refugium_mr1.md` (replace)

The J2 plan review r1 fold (`front` I1, owner 2026-10-16, answer (a)):
step 7 names AT18's place in AT21's stead.

````
  σ_base computed; then AT21 when `--root -` is given (or AT17, when no
  letter is fresh); then no room (AT18 in full).
````

````
  σ_base computed; then AT21 when `--root -` is given (or AT17, when no
  letter is fresh, or AT18, when AT21 would print neither option:
  *AT21*, *No room*); then no room (AT18 in full).
````

The J2 plan's S1 fold (Fable S1's Q12 side case, graded Important; owner
2026-10-16: folded into Q2's erratum, fold I's line included) rewrites
the new text of Q6 to Q11, Q13 and Q14 (`--seeds \"<NAME>_PLATES\"`,
every ms1 plate of the bag) and adds Q20, the row for one heir on two
seats.

#### Edit Q20: `design/TRACE_mr_v0_1.md` (insert-after)

````
| §5e | L22327 | "today's line with <chain cards> added, in today's place, in place of this line" | (produced by §5e *The heir plate check on a later card*, its new-root sentence, and §7 `create` *Root mode: day-0 checks*; review r1 I6 (b)) RBR (gina=heir:F at @3, a new root's child whose words RBR prints): exit 0; its closing checklist holds, after the words prefix and followed by the heir-plate re-run branch, exactly "before sealing gina's bag: `mr verify MR1_CARD --network testnet --set-id <idRBR> --seeds \"GINA_PLATE\" --keys \"GINA_BAG_MK1_PLATES\" --card <RB's strings>`", and stdout holds that line once (none after AT14); (run what you print) with MR1_CARD RBR's strings, GINA_PLATE FX4.F's ms1 plate and GINA_BAG_MK1_PLATES the plates RBR's kit sheet lists for gina's kit: exit 0 | O | FJ2 | fj2_heir_check_new_root_successor | |
````

````
| §7 `create` *Root mode: day-0 checks* | L26902 | "<NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each" | (produced by §7 `create` *Root mode: day-0 checks* and §5e *The heir plate check on a later card*; the J2 plan's S1 fold, Fable S1's Q12 side case, owner 2026-10-16) **RJ3H**: `root_fixtures::j3()` on testnet (its journey arguments) with `--role bob=heir:D,G` in place of `--role bob=heir:D --role carol=heir:G` (Bob's seeds D at @3 and G at @6, root children whose words RJ3H prints): exit 0; kit bob's sheet holds "  ms1 plates: seed D, seed G" and "  mk1 plates: seats @0, @1, @2, @4, @5"; its closing checklist holds, once and right after the words prefix, exactly "before sealing bob's bag: `mr verify MR1_CARD --network testnet --set-id <idRJ3H> --seeds \"BOB_PLATES\" --keys \"BOB_BAG_MK1_PLATE_1\" \"BOB_BAG_MK1_PLATE_2\"`, BOB_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and BOB_BAG_MK1_PLATE_1, BOB_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each"; (run what you print) with MR1_CARD RJ3H's strings, BOB_BAG_MK1_PLATE_1 seat @0's mk1 plate and BOB_BAG_MK1_PLATE_2 and so on those of seats @1, @2, @4 and @5 ("kit mk1 plate for seat @<i>:"), one quoted value each, and BOB_PLATES the ms1 plates of D and G that stderr prints for kit bob: comma-separated in one value, exit 0, stdout holding a line beginning "seed 1 → seat @3" and one beginning "seed 2 → seat @6"; one value each, exit 0, the same two lines; (the old line's fill) D's plate alone: exit 1, stderr holding "mr: seat @6, letter G: no seed and no plate given" | O | FJ2 | fj2_heir_check_two_seats | |
````

## 4. Tests: how each row is written, and where

### 4.1 One row, one test

Every row of TRACE section "Fold J, slice J2" (69 rows, Q1's row
`fj2_at21_eight_shapes` and Q3's row `fj2_t21_hot_seat_only_kept`, both
answered A: §3.2, and the review r1 fold's rows `fj2_at21_no_room_slots`
and `fj2_at21_no_room_no_seat`, `front` I1, owner (a)) is one `#[test] fn
<row name>()` in the file §4.3 gives it, in `crates/mr-cli/tests/`, and
**no other** `#[test]` in the `fj2_*` files but the guard's capture test
(`#[ignore]`d, step P): so `cargo nextest run --locked -E
'test(/(^|::)fj2_/)'` runs exactly the J2 rows and the capture test, and
the count is checked against TRACE. Unlike J1 (its plan's D2), **every
row is written by this plan as a complete edit block** (§8, letter R):
the implementer writes no test. A row's test does what the row's Rule
column says, in the order it says, and nothing the row does not say:

- **Fixtures.** Cards come from `crate::fj2_common` (edit D2) and J1's
  `crate::fj1_common`: `rn()`, `ra(&rn)`, `rs(&rn)`, `rrm(&rn)`,
  `rsa(&rs, &rn)`, `rs2(&rn)`, `rsp(&rn)`, `rnr(&rn)`, `rb()`, `rbr(&rb)`,
  `rb8()`, `rj()`, `rjs(&rj)`, `rjs2(&rj)`, `rh()`, `rhk()`, `rhb()`, `n0()`,
  `hn0()`, `n8()`, J1's `n()`, `a(&n)`, `s_(&n)`, `hn()`, `full_chain()`
  (TRACE's LX); a refused run's arguments come from the `*_args`
  builders (`rs2a_args`, `rba_args`, `rbac_args`, `rban_args`, `rhbr_args`,
  `an0_args`, `ahn0_args`, `an8_args`), exactly as the row writes its
  command. Records: TRACE's `FXn.L<i>r<r>` is `fxrec(&FXn, 'L', i, r)`,
  an ordinary seed's `L<i>r<r>` is `rec('L', i, r)` (seed `own_seed(L, i,
  "")` of the seat it fills), `FXn.L1` `fxword1(&FXn, 'L')`, `L1`
  `word1('L', i)`; `root_with_letters(<letters>)` the test root, its
  children `child_of_words`, their records `wrec`.
- **Stdin.** A `--root -` run's stdin is `root_stdin(<words>)` (the root,
  an empty line, the empty passphrase twice, then `fj1_common::DEVICE`,
  the hot device's label J1's D9 gives every `create`); several roots
  `roots_stdin`. "Nothing read from stdin" is pinned by giving the root
  on stdin and asserting that stderr holds no root prompt ("root 1: type
  its 24 words").
- **A card given to a flag** (`--card`, `--addendum-to`, `--supersedes`,
  `--sibling`) is one argument, `<card>.value()`; a card given
  positionally is its strings, one argument each. `<dX>` is
  `x.digest`, `<idX>` `x.set_id`, "<X's strings>" `x.strings`.
- **The tip** is `root_fixtures::tip_args("testnet")`; `run_create` adds
  it, `--network testnet` and `--no-other-cards-on-these-paths` when the
  arguments lack them, as TRACE's "every `create` also passes the tip".
- **Reading TRACE's verbs**, as J1 plan §4.1: "exit N" `exit(&o, N)`;
  "exactly "T"" for a line `has_line`; "stderr exactly" `stderr_is`;
  "holds"/"contains" `holds`; "no" `lacks`; "a line beginning"; "in this
  order" `in_order`; clap's texts: a conflict "cannot be used with", a
  missing requirement "the following required arguments were not
  provided", an invalid value "invalid value"; "mr: " opens every refusal
  line on stderr.
- **Every expected text is a literal** copied from the row, its `<x>`
  filled from the fixtures in the test. No row builds an expected text by
  calling the code under test (`mr_codec::chain_text`, `mr_codec::error`,
  `kits`): the J1 build's whole-diff r1 found texts "checked only against
  the formatter that prints them" (its d I-4); this plan's rows close
  that class.
- **Run what you print.** Where a row runs a command a run printed, the
  test takes it from that run's output (the text inside its one backtick
  pair, §5e item 8), splits it with `fj1_common::shell_words`, fills its
  CAPITALS and "…" as the row says, and runs that, never a hand-written
  copy.
- **A row that cannot be written as its text says**: stop and ask; never
  adapt the row. (This plan's authors measured every leg today's code can
  run, §3.1 D10; the row-text defects found are fixed in step 1's TRACE
  edits, §8, letter E, under the owner's J2 last-round rule.)

### 4.2 Where a row first passes

Each row has a **home step**: the GREEN step after which it first passes.
After step N's GREEN commit, every row homed at N or earlier passes; a row
homed later may already pass (that is not a failure). At RED (step 1)
every row fails except the rows step 1.7 lists as passing at RED. A row
homed at or before the current step that fails only because something a
later step builds is missing: stop and ask (this plan homed it wrongly).

The filter of a step's rows, and of every row homed at or before it, is
printed by this command (it reads §4.3's table from the plan; `S` the step
letter):

```sh
python3 - "$S" <<'PY'
import re, sys
order = "CFANKP"
s = sys.argv[1]
t = open("design/PLAN_build_fold-j2.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
rows = re.findall(r"^\| `(fj2_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M)
own = [r for r, h in rows if h == s]
upto = [r for r, h in rows if order.index(h) <= order.index(s)]
f = lambda rs: "test(/(^|::)(" + "|".join(rs) + ")$/)"
print(len(own), len(upto))
print(f(own))
print(f(upto))
PY
```

It prints the two counts, then the step's filter, then the cumulative
filter.

### 4.3 The row table

The 74 J2 rows, then the ten existing tests step 1 rewrites to pin
J2's text (each fails at RED and passes from its home step; the step
checker counts them as rows). Each row's test is written by the plan
section whose R range in §8 holds it (C R100-R199, F R200-R299, A
R300-R399, N R400-R499, K R500-R599, P R600-R699).

| Row | File | Home |
|---|---|---|
| `fj2_t25_root_without_first_card` | `fj2_root.rs` | F |
| `fj2_t25_two_roots_text` | `fj2_root.rs` | F |
| `fj2_flag_root_first_card_needs_root` | `fj2_root.rs` | F |
| `fj2_at24_help_text` | `fj2_root.rs` | F |
| `fj2_at26_report_line` | `fj2_root.rs` | N |
| `fj2_flag_root_letters_values` | `fj2_root.rs` | A |
| `fj2_root_letters_no_seat` | `fj2_root.rs` | K |
| `fj2_root_letters_printed_back` | `fj2_root.rs` | N |
| `fj2_root_letters_every_kit_line` | `fj2_root.rs` | N |
| `fj2_flag_root_letters_help` | `fj2_root.rs` | F |
| `fj2_flag_root_letters_required_with_new_root` | `fj2_root.rs` | F |
| `fj2_flag_root_with_later_card` | `fj2_root.rs` | A |
| `fj2_at21_text` | `fj2_root.rs` | A |
| `fj2_at21_option1_runs` | `fj2_root.rs` | K |
| `fj2_at21_option2_runs` | `fj2_root.rs` | N |
| `fj2_at21_cosigner_seat_ordinary` | `fj2_root.rs` | N |
| `fj2_at21_without_root_letters` | `fj2_root.rs` | A |
| `fj2_at21_no_live_root_seat` | `fj2_root.rs` | N |
| `fj2_at21_no_seat_for_new_root` | `fj2_root.rs` | A |
| `fj2_at21_no_fresh_letter` | `fj2_root.rs` | A |
| `fj2_at21_hot_parent_root_made` | `fj2_root.rs` | N |
| `fj2_at21_eight_shapes` | `fj2_root.rs` | N |
| `fj2_at21_no_room_slots` | `fj2_root.rs` | N |
| `fj2_at21_no_room_no_seat` | `fj2_root.rs` | A |
| `fj2_at80_new_root_lacks_hot_parent` | `fj2_root.rs` | N |
| `fj2_at80_kept_parent_not_deferred` | `fj2_root.rs` | N |
| `fj2_at22_kept_root_seat` | `fj2_root.rs` | N |
| `fj2_at22_privacy_replacement` | `fj2_root.rs` | N |
| `fj2_at22_new_root_added_seats_only` | `fj2_root.rs` | N |
| `fj2_at22_privacy_replacement_runs` | `fj2_root.rs` | K |
| `fj2_at22_privacy_beside_seed` | `fj2_root.rs` | N |
| `fj2_at22_cosigner_seed_replacement` | `fj2_root.rs` | N |
| `fj2_newroot_carry_over_runs` | `fj2_root.rs` | N |
| `fj2_t10_old_root_on_sibling` | `fj2_root.rs` | F |
| `fj2_t10_own_keys_not_compared` | `fj2_root.rs` | F |
| `fj2_t10_own_key_seat_letter_check` | `fj2_root.rs` | F |
| `fj2_seat_map_later_card_accepted` | `fj2_seats.rs` | F |
| `fj2_seat_map_kept_seat_refused` | `fj2_seats.rs` | F |
| `fj2_seat_map_hot_on_addendum` | `fj2_seats.rs` | F |
| `fj2_t21_at28_addendum` | `fj2_t21.rs` | K |
| `fj2_t21_at28_addendum_runs` | `fj2_t21.rs` | K |
| `fj2_t21_at28_successor_runs` | `fj2_t21.rs` | K |
| `fj2_t21_at28_privacy_only` | `fj2_t21.rs` | K |
| `fj2_child_at27_successor` | `fj2_t21.rs` | K |
| `fj2_child_at27_addendum` | `fj2_t21.rs` | K |
| `fj2_child_at20_text` | `fj2_t21.rs` | K |
| `fj2_t21_at29_text` | `fj2_t21.rs` | N |
| `fj2_t21_at29_runs` | `fj2_t21.rs` | N |
| `fj2_t21_at29_privacy_replacement` | `fj2_t21.rs` | N |
| `fj2_t21_rehearsal_line_successor` | `fj2_t21.rs` | K |
| `fj2_t21_two_roots` | `fj2_t21.rs` | K |
| `fj2_t21_unused_root_plate` | `fj2_t21.rs` | K |
| `fj2_t21_hot_seat_only_kept` | `fj2_t21.rs` | K |
| `fj2_kit_later_card_line_and_at31` | `fj2_t21.rs` | N |
| `fj2_at18_slots_text` | `fj2_room.rs` | A |
| `fj2_at18_slots_runs` | `fj2_room.rs` | A |
| `fj2_at18_eight_shapes` | `fj2_room.rs` | A |
| `fj2_at18_hot_line` | `fj2_room.rs` | A |
| `fj2_at17_text` | `fj2_room.rs` | C |
| `fj2_proc_page_new_set` | `fj2_pages.rs` | P |
| `fj2_proc_page_new_set_command_runs` | `fj2_pages.rs` | P |
| `fj2_proc_page_adding_a_person` | `fj2_pages.rs` | P |
| `fj2_proc_page_replacing_a_seat` | `fj2_pages.rs` | P |
| `fj2_proc_list_and_help` | `fj2_pages.rs` | P |
| `fj2_at32_last_line` | `fj2_seats.rs` | K |
| `fj2_heir_check_successor` | `fj2_seats.rs` | K |
| `fj2_heir_check_addendum` | `fj2_seats.rs` | K |
| `fj2_heir_check_room_successor_added_seat` | `fj2_seats.rs` | K |
| `fj2_heir_check_new_root_successor` | `fj2_seats.rs` | N |
| `fj2_heir_check_two_seats` | `fj2_seats.rs` | C |
| `fj2_proc_root_plate_text` | `fj2_pages.rs` | P |
| `fj2_proc_later_cards_text` | `fj2_pages.rs` | P |
| `fj2_proc_first_sitting_text` | `fj2_pages.rs` | P |
| `fj2_root_outputs_gain_only_j2_lines` | `fj2_guard.rs` | P |
| `fj1_add_no_free_letter_refused` | `fj1_add.rs` | C |
| `fj1_hot_no_free_letter_for_new_parent` | `fj1_hot.rs` | C |
| `fj1_hot_at80_seatless_no_free_letter` | `fj1_hot.rs` | C |
| `fj1_hot_at17_new_child_seated_parent` | `fj1_hot.rs` | C |
| `fi_kits_later_card_line` | `fi7_kits.rs` | C |
| `fj1_add_no_room_refused` | `fj1_add.rs` | A |
| `fj1_add_eight_shapes_refused` | `fj1_add.rs` | A |
| `fi_mr_child_letter_outside_mask_usage` | `fi3_root_child.rs` | K |
| `fi_checklist_heir_plate_check_and_rerun_branch` | `fi8_checklist.rs` | C |
| `fi_checklist_j1_heir_plate_check_passes` | `fi8_checklist.rs` | C |

## 5. Steps

Every command runs in the build worktree unless it says otherwise, in a
POSIX shell (bash or zsh; not fish, where `$?` is `$status`) with the
toolchain `PATH` of §1 and `export MR_REQUIRE_TOOLS=1`. Capture each gate
run once to a file under `target/gate/` and grep that file; never run a
suite twice for its counts. "Stop and ask" is §6. Commit messages end with
the attribution lines of your session's system reminder.

### Step 0: worktree, base, re-check before build

```sh
cd /scratch/code/shibboleth/mnemonic-refugium && git fetch origin
git worktree add -b build/fold-j2 ../mr-fold-j2-build origin/master
cd ../mr-fold-j2-build
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export MR_REQUIRE_TOOLS=1
cargo clippy --version
mkdir -p target/gate
test -f design/PLAN_build_fold-j2.md && test -f scripts/plan-edits.py && echo inputs-present
grep -c 'J2-PLAN-OPEN Q[0-9]* ANSWERED' design/PLAN_build_fold-j2.md
grep -c '^- \*\*Eight shapes\.\*\* When this set' design/SPEC_refugium_mr1.md
grep -c '| fj2_at21_eight_shapes |' design/TRACE_mr_v0_1.md
grep -c 'BAG_MK1_PLATES' design/SPEC_refugium_mr1.md
grep -c 'BAG_MK1_PLATE_1' design/SPEC_refugium_mr1.md
grep -c '| fj2_t21_hot_seat_only_kept |' design/TRACE_mr_v0_1.md
grep -c '^### `mr-fold-j2-plan-q2-heir-bag-plates`' design/FOLLOWUPS.md
grep -c 'When option (2) does not print$' design/SPEC_refugium_mr1.md
grep -c '| fj2_at21_no_room_no_seat |' design/TRACE_mr_v0_1.md
grep -c '_PLATES that bag' design/SPEC_refugium_mr1.md
grep -c '| fj2_heir_check_two_seats |' design/TRACE_mr_v0_1.md
/scratch/cache/ci-tools/bin/mk --version
```

Expected: `clippy 0.1.85 (4d91de4e48 2025-02-17)`; `inputs-present`;
`12` (each answered question's marker line, §3.2; fewer: stop and ask);
`1` and `1` (Q1's edits landed with the answers' fold); `0`, `4`, `1`
and `1` (Q2's and Q3's: the spec erratum, the TRACE row, the FOLLOWUPS
entry); `1` and `1` (the review r1 fold's front I1: the *No room*
bullet's sentence and its corner row); `2` and `1` (the S1 fold: the
`--seeds \"<NAME>_PLATES\"` gloss in both heir lines, and its row);
`mk 0.13.0`.

Then the §2 check (its `19 True`) and the re-check of the main
citations (each `grep -cF` prints `1`):

```sh
grep -cF 'pub(crate) fn prelude(' crates/mr-cli/src/create/chainrun.rs
grep -cF 'fn addendum(' crates/mr-cli/src/create/chainrun.rs
grep -cF 'fn successor(' crates/mr-cli/src/create/chainrun.rs
grep -cF 'pub fn usage(a: &CreateArgs, upgrade: bool)' crates/mr-cli/src/create/rootrun.rs
grep -cF 'pub fn report_lines(' crates/mr-cli/src/create/rootrun.rs
grep -cF 'pub fn checklist_lines(' crates/mr-cli/src/create/rootrun.rs
grep -cF 'pub fn run(a: &CreateArgs, network: Network, r: &mut Report)' crates/mr-cli/src/create.rs
grep -cF 'fn run_numbered(' crates/mr-cli/src/create.rs
grep -cF 'pub fn at17_first(' crates/mr-codec/src/chain_text.rs
grep -cF 'pub fn heir_plate_check(' crates/mr-codec/src/error.rs
grep -cF 'pub fn later_card_line(' crates/mr-codec/src/error.rs
grep -cF 'pub const FOLD_J_PAGES: [(&str, &str); 3]' crates/mr-codec/src/error.rs
grep -cF 'this root'"'"'s mask does not list' crates/mr-cli/src/child.rs
grep -cF 'pub fn create_args(&self, network: &str, root_mode: bool)' crates/mr-cli/tests/root_fixtures/mod.rs
grep -cF 'fn m12_fold_usage_error_closed_list' crates/mr-cli/tests/m12_fold_e45.rs
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step E --check | tail -1
```

Expected: fifteen lines of `1`; then `plan-edits: all 12 edit(s) of step
E apply (--check: nothing written)` (step 1's TRACE edits; every other
edit is checked by applying it at its step, which stops on any failure).
Then the baseline, **before**
step 1 touches any file:

```sh
cargo nextest run --locked > target/gate/base.log 2>&1; echo "base exit $?"
grep -E '^ +Summary' target/gate/base.log
python3 scripts/trace-quote-check.py
```

Expected: `base exit 0`; write down its `N tests run: N passed, S
skipped` as **N0** and **S0** (at `d7447993`: 3938 and 34); the quote
check exits 0 with `0 new` and `0 stale allowlist entries`. Any other
output: stop and ask.

### Step 1: RED (the fixtures, every row, the base capture, TRACE)

One commit. It adds the fixtures, every J2 row's test (and the ten
existing tests J2 rewrites, §4.3), the guard row's base capture, the
TRACE row-text fixes and the FJ2 count row; it changes no behaviour of
`mr`. Its edit blocks are in §8 (letters **D**, **R**, **E**); apply them
only with the commands below, in this order.

**1.1 New files.**

```sh
mkdir -p crates/mr-cli/tests/fj2_common crates/mr-cli/tests/fj2_base
touch crates/mr-cli/tests/fj2_common/mod.rs crates/mr-cli/tests/fj2_root.rs crates/mr-cli/tests/fj2_t21.rs crates/mr-cli/tests/fj2_room.rs crates/mr-cli/tests/fj2_seats.rs crates/mr-cli/tests/fj2_pages.rs crates/mr-cli/tests/fj2_guard.rs
```

**1.2 The edits.**

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step D
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step R
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step E
```

Expected: `plan-edits: applied 9 edit(s) of step D …`, `… applied 38
edit(s) of step R …`, `… applied 12 edit(s) of step E …` (§8's
counts).

**1.3 The base capture** (Build impact (17); step 7 explains the guard
row): it runs on today's `mr`, before any GREEN step, once.

```sh
FJ2_CAPTURE=1 cargo nextest run --locked --run-ignored only -E 'test(/fj2_capture_base$/)' > target/gate/capture-fj2.log 2>&1; echo "capture exit $?"
ls -l crates/mr-cli/tests/fj2_base/
sha256sum crates/mr-cli/tests/fj2_base/runs.json
```

Expected: `capture exit 0`; one file, `runs.json`, `519934` bytes,
sha256 `24db0033bc03e2b274d2db13727189b4395b7771635e81f3f64f0f3cf440bfee`. Never re-capture after this commit.

**1.4 TRACE's count row and paragraph** (decision D5; it counts the FJ2
rows of TRACE's own table by Kind):

```sh
python3 - <<'PY'
import pathlib, re
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text(); lines = s.split("\n")
st = [i for i, l in enumerate(lines) if l.startswith("## Fold J, slice J2")]
en = [i for i, l in enumerate(lines) if l.startswith("## Fold J, slice J3")]
assert len(st) == 1 and len(en) == 1
names = ["D", "P", "W", "O", "F", "V", "A"]
add = [0] * 7
for l in lines[st[0]:en[0]]:
    m = re.match(r"^\|.*\| ([A-Z]) \| FJ2 \| (fj2_[a-z0-9_]+) \|", l)
    if m:
        add[names.index(m.group(1))] += 1
tot = [i for i, l in enumerate(lines) if l.startswith("| **Total** |")]
assert len(tot) == 1, tot
c = lines[tot[0]].split("|")
num = lambda x: int(x.strip().strip("*"))
rows, cols = num(c[3]), [num(c[k]) for k in range(4, 11)]
assert rows == sum(cols), (rows, cols)
new_rows, new_cols = rows + sum(add), [a + b for a, b in zip(cols, add)]
old = lines[tot[0]]
c[3] = f" **{new_rows}** "
for k, v in zip(range(4, 11), new_cols): c[k] = f" {v} "
lines[tot[0]] = "|".join(c)
row = f"| **FJ2** | fold J slice J2 build: roots on a later card (AT21, AT22, `--root-first-card`, `--root-letters`, T10), `--seat-map` on a later card, the successor command's J2 parts, AT18 whole, AT17's way out, the move check T21 (AT28, AT29, the rehearsal line), `mr child` on later cards, the heir check, AT32, the J2 pages | **{sum(add)}** | " + " | ".join(str(a) for a in add) + " | — | 0 |"
lines.insert(tot[0], row)
last = [i for i, l in enumerate(lines) if l.startswith("**Fold J, slice J1 build**")]
assert len(last) == 1, "no single FJ1 count paragraph: stop and ask"
delta = ", ".join(f"{n} +{a}" for n, a in zip(names, add) if a)
para = (f"**Fold J, slice J2 build** (spec \"Fold J, slice J2\"; plan `design/PLAN_build_fold-j2.md`; RED `<FJ2-RED>`, last GREEN `<FJ2-GREEN>`) adds {sum(add)} rows ({delta}) in a new phase row FJ2: the rows of section \"Fold J, slice J2\", Q1's `fj2_at21_eight_shapes` and Q3's `fj2_t21_hot_seat_only_kept` among them: the Total {rows:,} to **{new_rows:,}**. It retires no row; it rewrites the text of the rows step 1's TRACE edits name (E1 to E5, E100, E200, E201, E300 to E302, E400). The columns sum to the Total: {new_rows:,} = " + " + ".join(f"{n} {v:,}" for n, v in zip(names, new_cols)) + ".")
end = next(i for i in range(last[0], len(lines)) if lines[i] == "")
lines.insert(end, "")
lines.insert(end + 1, para)
assert new_rows == sum(new_cols)
p.write_text("\n".join(lines))
print("old:", old); print("new:", lines[tot[0] + 1]); print("FJ2:", sum(add), add)
PY
grep -cE '\| FJ2 \| fj2_[a-z0-9_]+ \| \|$' design/TRACE_mr_v0_1.md
```

Expected: `old: | **Total** |  | **3254** | 123 | 1315 | 141 | 719 | 238 | 227 | 491 | — | 14 |`,
`new: | **Total** |  | **3328** | 123 | 1351 | 141 | 753 | 241 | 228 | 491 | — | 14 |`,
`FJ2: 74 [0, 36, 0, 34, 3, 1, 0]` (measured on `d7447993` with the
answers' fold, the review r1 fold and the S1 fold; on a later base the old Total is whatever the earlier
builds left, and the script adds the same deltas); then `74` (the FJ2
rows: TRACE's 69, Q1's, Q3's, the review r1 fold's two and the S1
fold's one).

**1.5 Checks, then the RED run.**

```sh
cargo build --locked --all-targets > target/gate/red-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/red-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/red-rustdoc.log 2>&1; echo "rustdoc exit $?"
python3 scripts/trace-quote-check.py
cat crates/mr-cli/tests/fj2_*.rs | grep -oE '^fn fj2_[a-z0-9_]+\(\)' | sort | uniq -d
cat crates/mr-cli/tests/fj2_*.rs | grep -cE '^fn fj2_[a-z0-9_]+\(\)'
cargo nextest run --locked --no-fail-fast > target/gate/red.log 2>&1; echo "red exit $?"
grep -E '^ +Summary' target/gate/red.log
grep -E '^ +FAIL \[' target/gate/red.log | sed -E 's/.*\) //' | sort -u > target/gate/red-fail.txt
grep -vE ' fj2_[a-z0-9_]+::fj2_' target/gate/red-fail.txt
grep -E '^ +PASS \[' target/gate/red.log | sed -E 's/.*\) //' | grep -E ' fj2_[a-z0-9_]+::fj2_' | sort -u
```

Expected: `build exit 0`; `fmt exit 0`; `clippy exit 0`; `rustdoc exit
0`; the quote check exits 0 with `0 new` and `0 stale allowlist
entries`; the `uniq -d` line prints nothing; the count `75` (the
74 rows and the `#[ignore]`d capture); `red exit 100`; `N0+74 tests run: N0-10 passed, 84 failed, S0+1 skipped` (measured: `4012 tests run: 3928 passed, 84 failed, 35 skipped`).
The first `grep` after the summary prints exactly the ten existing
tests §4.3 lists with a non-`fj2_` name (each rewritten by step 1 to pin
J2's text; each passes at its home step). The last `grep` prints
nothing: no J2 row passes at RED (measured; each runs a J2 flag or pins
a J2 text). Any passing row: stop and ask (its test does not check its
rule).

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/red-msg.txt
```

`git status --short` lists only added and modified paths under `crates/`,
`scripts/` and `design/` (`unexpected: 1`). `target/gate/red-msg.txt`
(written with your file-editing tool):

```text
RED: fold J slice J2 (spec "Fold J, slice J2")

Plan design/PLAN_build_fold-j2.md, step 1: edits D1-D9, R100-R606 (the
sections' ranges), E1-E5, E100, E200, E201, E300-E302, E400; the base
capture (fj2_base/runs.json); the FJ2 rows (TRACE section "Fold J, slice
J2", Q1's and Q3's), the ten existing tests J2 rewrites, the TRACE
row-text fixes (r3 I3, J2-PLAN-OPEN Q2 and the plan's), the Counts row
FJ2.

<Summary line of red.log>
J2 rows passing at RED: none
trace-quote-check: <its one line>
```

### Step 2: GREEN C, the codec, every §5e text and the successor command (letter C)

#### Items

- Build impact **(4)**, **(4) r1** (FOLLOWUPS `mr-fold-j2-build` (4), (4) r1):
  mr-codec's successor command composed whole (§5d *The successor
  command*, Inputs, Letters, parts 1 to 7, "What "…" stands for", source
  lines; §5e part 1b with its <list> in capitals, each once, ascending;
  part 3's new-root form; H-S's new-root source line; part 4a; item 8,
  one backtick pair): `chain_text::successor_command`, re-exported from
  `chain.rs`; AT21's option (1) command `chain_text::addendum_command`.
  The composer takes every input decided; the run logic that decides
  them is steps A and N's.
- **(12)**: the later-card line reworded (`error::later_card_line`, with
  `--root-letters <list>`) and AT31 on the next line, in every `--root`
  run's creator kit notes (`kits.rs` `root_tail_notes`); rows
  `fi_kits_later_card_line` (home C) and `fj2_kit_later_card_line_and_at31`
  (home N: its RBR leg needs step N's new-root successor, its RN leg
  step F's `--root-first-card`).
- **(9)**: AT17's way out on every form (`chain_text::at17`, printed by
  every `create` refusal that printed `at17_first`: `chainrun.rs`
  `addendum` and `successor`, `hotrun.rs` `successor_hot`); row
  `fj2_at17_text` (home C); the J1 rows it changes,
  `fj1_add_no_free_letter_refused`, `fj1_hot_no_free_letter_for_new_parent`,
  `fj1_hot_at80_seatless_no_free_letter` and
  `fj1_hot_at17_new_child_seated_parent` (rewritten at RED to literals,
  edits R103-R109; TRACE *Rows J2 changes* names the last two, edit E100).
- The texts of **(2)**, **(3)**, **(8)**, **(10)**, **(11)**, **(13)**, **(14)**
  as pure functions for steps A, N and K to call (*The interface*,
  below): AT18 whole, AT21 in every form (with J2-PLAN-OPEN Q1 = A's
  *Eight shapes* `<file>` clause), AT22 both forms, AT87c, AT26b, the
  `--seat-map` kept-seat refusal, AT28, AT29, the successor's root
  rehearsal line, AT27's line, AT20, the heir plate check and T20's
  `verify` line with <chain cards>, AT32, H-S's new-root source line.
  Their FOLLOWUPS lines close with the step that prints them (A, N, K),
  not here.
- **(19)**, the share that AT17 and the later-card line change: the five
  rows above; and the J1 guard `fj1_first_card_outputs_gain_only_j1_lines`
  (`crates/mr-cli/tests/fj1_guard.rs`), whose base stdout of `j1/create`,
  `j3/create` and `j4/create` holds the old later-card line: edits C14
  and C15 map that line to the two J2 lines.

#### What exists (at `d7447993`; `c0716e04` changes no file below)

- `crates/mr-codec/src/chain_text.rs`: `card_value` :161, `chain_cards` :171,
  `NoLetterFor` :384, `at17_first` :397 (AT17's first sentence alone),
  `at18_slots` :411, `AT18_EIGHT_SHAPES` :416, `at76` :433, `HotClause`
  :729, `HotClauseIn` :744, `hot_flags` :771, `source_line` :789; the
  file ends with `remint_letter_seats` :1334. `use crate::header::letter_char`
  :156, `use crate::Network` :1252 (both in scope for an appended section).
- `crates/mr-codec/src/chain.rs:1118`: `pub use crate::chain_text::{HotClause,
  HotClauseIn, hot_flags, source_line};` (J1's re-export, last line).
- `crates/mr-codec/src/error.rs`: `procedure_pointer` :188, `WIPE_LINE`
  :320, `t20_line` :692, `heir_plate_check(name, net, set_id)` :702 (its
  closing backtick right after `--keys "<NAME>_BAG_MK1_PLATES"`: it cannot
  take <chain cards> without changing every caller, so a sibling
  `heir_plate_check_chain` is added and today's callers are untouched;
  J2-PLAN-OPEN Q2 = B rewords both, `heir_plate_check` becoming
  `heir_plate_check_chain` with no cards),
  `root_rehearsal_line` :728, `later_card_line()` :774.
- `crates/mr-codec/src/kits.rs`: `KitRoot { n, letters: Vec<(u8, u32)> }`
  :593 (`letters` are the root's mask letters), `root_tail_notes` :3173
  (called :2901 for the creator's kit), its `out.push(error::later_card_line())`
  :3212.
- `crates/mr-codec/src/seeds.rs:1378` `and_list` ("1", "1 and 2", "1, 2
  and 3"); `crates/mr-codec/src/header.rs:1768` `letter_char`.
- `crates/mr-cli/src/create/chainrun.rs`: `chain_text::at17_first(` at
  :614 (fn `addendum` :552) and :988 (fn `successor` :757).
- `crates/mr-cli/src/create/hotrun.rs`: the `chain_text` import :1438 and
  `at17_first(` at :1510 and :1519 (fn `successor_hot` :1433).
- `crates/mr-cli/tests/fj1_guard.rs`: `SEAT_CHECK_LINES` :100,
  `fj1_first_card_outputs_gain_only_j1_lines` :563, its `let mut was`
  :586; `tests/fj1_base/runs.json` holds the old later-card line in the
  stdout of `j1/create`, `j3/create` and `j4/create` (one each,
  four-space indent; masks B,D; B,C,D,E,F,G,H; B,D).

#### What to build

Apply edits C1 to C15 (below); nothing else. In order:

1. **C1, C2** (`chain_text.rs`): `at17_first` keeps its signature and
   text; its sentence moves into a private `at17_sentence(what: &str,
   used: &[u8])`. C2 appends the section "// ---- fold J slice J2 ----"
   (every function of *The interface*).
2. **C3** (`chain.rs`): re-exports the composer.
3. **C4 to C6** (`error.rs`): `later_card_line(letters: &str)` reworded
   (§7 `create` *Root mode: kits*), `AT31`, `t20_line` now calls
   `t20_line_chain(net, set_id, &[])` (byte-identical output), and
   `heir_plate_check_chain`, with fold I's `heir_plate_check` now
   calling it with no cards: both print the heir plate check as
   J2-PLAN-OPEN Q2 = B rewords it (`--keys \"<NAME>_BAG_MK1_PLATE_1\"
   \"<NAME>_BAG_MK1_PLATE_2\"`, then ", <NAME>_BAG_MK1_PLATE_1,
   <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted
   value each"), so fold I's first-card line changes at this step.
4. **C7, C8** (`kits.rs`): `root_tail_notes` pushes
   `later_card_line(&letters_csv(<every mask letter of every root>))` and
   then `AT31` in the place of today's line.
5. **C9 to C13**: the four `create` refusals print `at17(..)` (AT17 whole)
   in place of `at17_first(..)`.
6. **C14, C15** (`fj1_guard.rs`): the guard maps the base's later-card
   line, in the stdout of the three runs of `LATER_CARD_LINES`, to the
   reworded line and AT31, each a literal copied from the spec; and its
   `was` maps each base heir plate check to Q2 = B's form
   (`fj2_common::heir_line_q2`, edit R112: `j1/create`, `j3/create`,
   `j4/create` print one or two).

Every text is a literal of spec §5e (or §7 `create` for the later-card
line), filled only by its inputs. Edge cases decided here: lists are
"joined as a list" (`seeds::and_list`), letters ascending and once, seats
in the order the caller gives (each caller passes them ascending, as the
spec's fills say); `letters_csv` sorts and dedups (part 1b: "in capitals,
each once, ascending"); AT21's *Letters short* <what> joins its items by
" and " (the spec: "joined by "and""; C-Q2); AT18 is one `String` of
lines joined by "\n", without "mr: " (the CLI prints "mr: " before its
first line, as today's multi-line refusals, e.g. `at80_seatless`); line
4 of AT18 is always the command (r4 N2: unreachable not-linked case).

#### The interface (for steps A, N and K)

All in `mr_codec::chain_text` (the composer also as `mr_codec::chain::*`)
unless marked `error::`. No function prints "mr: " or "warning: ".
Letters are `u8` 0 … 15 (A … P), seats `u8` card seats.

| Item | Signature | Output (spec) | Inputs decided by |
|---|---|---|---|
| `letters_csv` | `fn(letters: &[u8]) -> String` | "B,D": capitals, once, ascending, comma-separated (§5e part 1b; AT26b's and the later-card line's <list>) | caller (any order) |
| `AT17_WAY_OUT` | `&str` | " The way out is … this set's keys" (§5e *Letters run out*), leading space | – |
| `at17` | `fn(what: NoLetterFor, used: &[u8]) -> String` | AT17 whole: `at17_first` + `AT17_WAY_OUT` (§5d *Fresh letters* with §5e item 2) | A (step 8), today's callers |
| `at17_for` | `fn(what: &str, used: &[u8]) -> String` | AT17 whole, "for <what>" (§5e *AT21*, *Letters short*) | A |
| `at21_short_what` | `fn(seats: &[u8], added: &[u8]) -> String` | "seat @0 and the new person's seat @3" | A |
| `ChainCmdHead` | `struct { card_strings: Vec<String>, other_cards: Vec<Vec<String>>, no_other_addenda: bool, network: Network, root_letters: Option<Vec<u8>> }` | <card strings>, <chain flags>, part 1's `--network`, part 1b (§5d Inputs; §5e) | A (AT18, AT21) |
| `addendum_command` | `fn(&ChainCmdHead) -> String` | "`mr create --addendum-to <card strings> <chain flags>[ --network <net>][ --root-letters <list>] …`" (AT21 option (1); item 8) | A |
| `SuccessorCmd` | `struct { head: ChainCmdHead, room: bool, new_root_map: Option<Vec<Option<u8>>>, replaced: Vec<u8>, added: Vec<u8>, hot: Option<(u8, HotClauseIn)> }` | parts 2, 3 (`None` item = `hot`), 4 (<R> but `@<h>`), 4a, 5 | A, N, J3 |
| `successor_command` | `fn(&SuccessorCmd) -> String` | parts 1, 1b, 2, 3, 4, 4a, 5, 6, 7 joined by one space, in one backtick pair (§5d; §5e item 8); part 5 is "--replace @<h> " + `hot_flags` for H-K/H-S/H-N, `hot_flags` alone for H-R; no source line (the row prints it) | – |
| `hs_new_root_source_line` | `fn(p_prime: &str) -> String` | "seed <P'> is the new root's child: `create` derives it; give no seed and no records for it" (§5e) | A |
| `CONSENT_CLAUSE` | `&str` | " (… also takes every consent flag, … and run the command again)" (§5e item 9), leading space | – |
| `at18_hot_line` | `fn(h: u8, j: u32, c: &HotClauseIn) -> String` | AT18 line 3 (`c` is H-R's) | A |
| `at29` | `fn(seat: u8, letter: u8, path: &str, network: Network) -> String` | AT29 (§5e *AT29*); the caller prints it right after that seat's AT76 line | A (AT18), N (room successor) |
| `ExportLine` | `struct { seat: u8, letter: Option<u8>, path: String, at29: bool }` | one seat of AT18 line 2 | A |
| `At18First` | `enum { Slots { need: u16, left: u16 }, EightShapes }` | AT18's first sentence | A |
| `At18In` | `struct { first: At18First, exports: Vec<ExportLine>, hot: Option<(u8, u32, HotClauseIn)>, head: ChainCmdHead, added: Vec<u8> }` | AT18's inputs; `exports` in line 2's order (live chain seats but `@<h>` ascending, then added seats ascending) | A |
| `AT18_ROOM_TEXT`, `AT18_LINE5` | `&str` | line 1's text after the first sentence (leading space); line 5 | – |
| `at18` | `fn(&At18In) -> String` | AT18 lines 1 to 5 joined by "\n"; line 4 = "Then run " + a room successor (<R> empty, H-R exactly when `hot` is `Some`, part 1b from `head`, part 4a from `added`) + the slots or 8-shapes `<file>` clause + `CONSENT_CLAUSE` + "." | – |
| `At21Added` | `struct { seat: u8, letter: u8, root_fills: bool }` | an added seat, its letter from the letters step, filled by the new root's child | A |
| `At21Hot` | `enum { InSeats { h: u8, clause: HotClauseIn /*H-S*/ }, NotInSeats { h: u8, j: u32, clause: HotClauseIn /*H-R*/ } }` | *The hot source line* / *Hot seat not in <seats>* | A |
| `At21Option2` | `enum { WithoutRootLetters, NoSeatForNewRoot, LettersShort { seats, short_seats, short_added, used }, Room { seats, map: Vec<Option<u8>>, added: Vec<At21Added>, hot: Option<At21Hot>, eight_shapes: bool } }` | option (2)'s forms. Precedence for the caller: no `--root-letters` → `WithoutRootLetters`; else <seats> empty and no added seat `root_fills` → `NoSeatForNewRoot` (option (2) does not print, so the letters step does not run); else the letters step short → `LettersShort`; else `Room` | A |
| `At21In` | `struct { head: ChainCmdHead, free: Vec<u8>, hot_seat: Option<u8>, option2: At21Option2 }` | `free` <free letters> (every fresh letter); `hot_seat` `Some(h)` on a card with a hot seat | A |
| `at21` | `fn(&At21In) -> String` | AT21, one line (§5e *AT21*, every form; root 1). In `Room`, "<letters> and <L+>" is derived: `map` at each seat of `seats` but `InSeats`' `h`, in seat order, then each `root_fills` added seat's letter | – |
| `at22` | `fn(kept: &[u8], replaced: &[u8], all: &[u8], hot_card: bool) -> String` | AT22; `replaced` empty gives its empty form | N |
| `at87c` | `fn(letter: u8, card_letters: &[u8]) -> String` | AT87c | F |
| `at26b` | `fn(root_letters: &[u8], seats: &[u8]) -> String` | AT26b ("none" when `seats` empty) | F |
| `seat_map_kept_seat` | `fn(k: usize, seat: u8, m: u8, l: u8) -> String` | the `--seat-map` kept-seat refusal (`k` from 1) | F |
| `at28` | `fn(kept: &[u8], network: Network, new_card: &[String], chain: &[Vec<String>]) -> String` | AT28 ("letter <L>" for one); `new_card` bare, `chain` as `chain_cards` | K |
| `successor_rehearsal_line` | `fn(network: Network, kept: &[u8]) -> String` | the successor's root rehearsal line ("letter <L>" for one) | K |
| `at27` | `fn(letter: u8) -> String` | "letter <L>: replaced on this card" | K |
| `at20` | `fn(letter: u8, mask: &[u8]) -> String` | AT20, usage | K |
| `AT32` | `&str` | AT32 | K |
| `error::later_card_line` | `fn(letters: &str) -> String` | the reworded later-card line (`letters` = `letters_csv(..)`) | this step (`kits.rs`) |
| `error::AT31` | `&str` | AT31 | this step |
| `error::heir_plate_check_chain` | `fn(name: &str, net: &str, set_id: &str, chain: &[Vec<String>]) -> String` | the heir plate check (J2-PLAN-OPEN Q2 = B's form) with " " + `chain_cards(chain)` before its closing backtick (`chain` empty: `heir_plate_check`'s line exactly) | K (later card), N (new-root successor) |
| `error::t20_line_chain` | `fn(net: &str, set_id: &str, chain: &[Vec<String>]) -> String` | T20's `verify` line with <chain cards> before its closing backtick (`chain` empty: `t20_line`) | N |

`at18` and `at21` carry `debug_assert!`s on their inputs (an AT29 export
with no letter; a `Room` with no letter for the new root): a caller that
trips one has passed the wrong form.

#### Rows homed here

| Row | Home | What makes it pass |
|---|---|---|
| `fj2_at17_text` | C | C1, C2 (`at17`), C9 to C13 (the refusals print it) |
| `fj1_add_no_free_letter_refused` | C | C2, C9 (its RED literal R104) |
| `fj1_hot_no_free_letter_for_new_parent` | C | C2, C12 (R106, R107) |
| `fj1_hot_at80_seatless_no_free_letter` | C | C2, C13 (R108; TRACE E100) |
| `fj1_hot_at17_new_child_seated_parent` | C | C2, C13 (R109; TRACE E100) |
| `fi_kits_later_card_line` | C | C4, C7, C8 (R110, R111) |
| `fi_checklist_heir_plate_check_and_rerun_branch` | C | C5 (its RED text R113; J2-PLAN-OPEN Q2) |
| `fi_checklist_j1_heir_plate_check_passes` | C | C5 (its RED fill R114; J2-PLAN-OPEN Q2) |
| `fj2_heir_check_two_seats` | C | C5 (its RED row R115, TRACE Q20; the S1 fold: one heir on two seats, `--seeds \"BOB_PLATES\"`) |
| `fj2_kit_later_card_line_and_at31` | N | C4, C7, C8; its RN leg also needs step F (`--root-first-card`), its RBR leg step N |

The lead's §4.3 row table must hold the seven non-`fj2_` rows above
(home C), or the RED run's checker counts them as other failing tests.
`fj1_first_card_outputs_gain_only_j1_lines` passes at RED and after C
(C14, C15; its `was` maps the base's heir lines, R112).

#### The edits of step 2 (letter C)

#### Edit C1: `crates/mr-codec/src/chain_text.rs` (replace)

````rust
        NoLetterFor::HotChild => "the hot seat's new child".to_owned(),
    };
    let letters: Vec<char> = used.iter().map(|&l| letter_char(l)).collect();
    format!(
````
````rust
        NoLetterFor::HotChild => "the hot seat's new child".to_owned(),
    };
    at17_sentence(&what, used)
}

/// AT17's first sentence for \<what\> as printed (spec §5d *Fresh
/// letters*; §5e *AT21*, *Letters short*'s "for \<what\>" form).
fn at17_sentence(what: &str, used: &[u8]) -> String {
    let letters: Vec<char> = used.iter().map(|&l| letter_char(l)).collect();
    format!(
````

#### Edit C2: `crates/mr-codec/src/chain_text.rs` (append)

````rust

// ---- fold J slice J2 ----
// Spec §5e (`design/SPEC_refugium_mr1.md`, lines at `d7447993`). Every
// function returns the text as printed, without "mr: " or "warning: " (the
// CLI adds them); a refusal of several lines is one `String`, its lines
// joined by "\n" (the CLI prints "mr: " before the first line only).
// `<x>` is filled by the caller's inputs; CAPITALS (`KEY`, `WORD1`,
// `MR1_CARD`), `<file>`, `<L>`, `<fp>` and "…" print as written.

/// Letters as `--root-letters` takes them back (spec §5e *The new-root
/// form*, part 1b): capitals, each once, ascending, comma-separated
/// ("B,D"). `letters` in any order, repeats allowed.
pub fn letters_csv(letters: &[u8]) -> String {
    let mut v: Vec<u8> = letters.to_vec();
    v.sort_unstable();
    v.dedup();
    v.iter()
        .map(|&l| letter_char(l).to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Letters joined as a list ("B", "B and D", "B, C and D"), each once,
/// ascending.
fn letters_list(letters: &[u8]) -> String {
    let mut v: Vec<u8> = letters.to_vec();
    v.sort_unstable();
    v.dedup();
    let cs: Vec<char> = v.iter().map(|&l| letter_char(l)).collect();
    crate::seeds::and_list(&cs)
}

/// Seats joined as a list ("@0", "@0 and @1", "@0, @1 and @2"), in the
/// order given.
fn seats_list(seats: &[u8]) -> String {
    let at: Vec<String> = seats.iter().map(|i| format!("@{i}")).collect();
    crate::seeds::and_list(&at)
}

/// "letter \<L\>" for one letter, else "any of letters \<list\>" (spec §5e
/// *The move check T21 on a later card*: "with one letter, "any of letters
/// \<L\>" reads "letter \<L\>"").
fn any_of_letters(letters: &[u8]) -> String {
    let mut v: Vec<u8> = letters.to_vec();
    v.sort_unstable();
    v.dedup();
    if v.len() == 1 {
        format!("letter {}", letter_char(v[0]))
    } else {
        format!("any of letters {}", letters_list(&v))
    }
}

/// AT17's way out (spec §5e *Letters run out*, L22639-22645): it
/// continues AT17's first sentence on the same line, in every form.
pub const AT17_WAY_OUT: &str = " The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys";

/// **AT17** whole (spec §5e *Letters run out*; §5d *Fresh letters*, "When
/// no letter is fresh", amended by §5e item 2): its first sentence for
/// `what`, then its way out. `used` ascending. Every `create` refusal that
/// printed [`at17_first`] in J1 prints this.
pub fn at17(what: NoLetterFor, used: &[u8]) -> String {
    format!("{}{AT17_WAY_OUT}", at17_first(what, used))
}

/// AT17 whole in its "for \<what\>" form (spec §5e *AT21*, *Letters
/// short*): `what` as [`at21_short_what`] prints it.
pub fn at17_for(what: &str, used: &[u8]) -> String {
    format!("{}{AT17_WAY_OUT}", at17_sentence(what, used))
}

/// AT21's *Letters short* \<what\> (spec §5e *AT21*, L22420-22425): "seat
/// @\<i\>" for each seat of \<R\> the letters step could not give a letter,
/// in seat order, then "the new person's seat @\<s\>" for each added seat
/// it could not, joined by "and" (" and " between every two items).
pub fn at21_short_what(seats: &[u8], added: &[u8]) -> String {
    seats
        .iter()
        .map(|i| format!("seat @{i}"))
        .chain(added.iter().map(|s| format!("the new person's seat @{s}")))
        .collect::<Vec<_>>()
        .join(" and ")
}

/// The head of a composed `create` command (spec §5d *The successor
/// command*, Inputs and part 1; §5e part 1b): what AT21's option (1)
/// command and every composed successor command share.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainCmdHead {
    /// \<card strings\>: the strings of the live base card among the cards
    /// the run was given (printed as a flag's value, [`card_value`]).
    pub card_strings: Vec<String>,
    /// \<chain flags\>' cards: each other card the run was given, retired
    /// cards included, in run order (each printed `--card <value>`).
    pub other_cards: Vec<Vec<String>>,
    /// \<chain flags\>' `--no-other-addenda`: true when none of
    /// `other_cards` is an addendum of the live base card.
    pub no_other_addenda: bool,
    /// The run's network: `--network <net>` prints when it is not main.
    pub network: Network,
    /// Part 1b: the run's `--root-letters`, when given (any order; printed
    /// by [`letters_csv`]).
    pub root_letters: Option<Vec<u8>>,
}

impl ChainCmdHead {
    /// "\<card strings\> \<chain flags\>[ --network \<net\>][ --root-letters
    /// \<list\>]", after the verb's flag.
    fn tail(&self) -> String {
        let mut v = vec![card_value(&self.card_strings)];
        v.extend(
            self.other_cards
                .iter()
                .map(|c| format!("--card {}", card_value(c))),
        );
        if self.no_other_addenda {
            v.push("--no-other-addenda".to_owned());
        }
        if self.network != Network::Main {
            v.push(format!("--network {}", self.network));
        }
        if let Some(ls) = &self.root_letters {
            v.push(format!("--root-letters {}", letters_csv(ls)));
        }
        v.join(" ")
    }
}

/// AT21's option (1) command (spec §5e *AT21*, its first bullet; §5e item
/// 8): "`mr create --addendum-to <card strings> <chain flags>[ --network
/// <net>][ --root-letters <list>] …`", in one backtick pair.
pub fn addendum_command(head: &ChainCmdHead) -> String {
    format!("`mr create --addendum-to {} …`", head.tail())
}

/// A composed successor command's inputs (spec §5d *The successor
/// command*, parts 1 to 7, with §5e's part 1b, part 3's new-root form and
/// part 4a). The row that prints it decides each input (sections A and N
/// of the J2 plan); the composer decides nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuccessorCmd {
    /// Parts 1 and 1b.
    pub head: ChainCmdHead,
    /// The kind: true for a room successor (parts 2 and 6).
    pub room: bool,
    /// Part 3's new-root form: \<map\>, one item per card seat of the
    /// successor in card seat order, `Some(letter)` or `None` for `hot`
    /// (spec §5e *The new-root form*, part 3). `None`: part 3 does not
    /// print.
    pub new_root_map: Option<Vec<Option<u8>>>,
    /// Part 4: each seat of \<R\> but `@<h>`; printed ascending.
    pub replaced: Vec<u8>,
    /// Part 4a: each seat the addendum run adds; printed ascending.
    pub added: Vec<u8>,
    /// Part 5: `(h, clause)`. H-K, H-S and H-N print "--replace @\<h\>"
    /// then the clause's hot flags ([`hot_flags`]); H-R its hot flags
    /// alone. `None`: no hot clause.
    pub hot: Option<(u8, HotClauseIn)>,
}

/// The successor command (spec §5d *The successor command*; §5e part 1b,
/// part 3, part 4a and item 8): its parts in order 1, 1b, 2, 3, 4, 4a, 5,
/// 6, 7, one space between parts, the whole inside one backtick pair that
/// opens before `mr` and closes after part 7's "…".
pub fn successor_command(c: &SuccessorCmd) -> String {
    let mut v = vec![format!("mr create --supersedes {}", c.head.tail())];
    if c.room {
        v.push("--room 16".to_owned());
    }
    if let Some(map) = &c.new_root_map {
        let items: Vec<String> = map
            .iter()
            .map(|x| x.map_or_else(|| "hot".to_owned(), |l| letter_char(l).to_string()))
            .collect();
        v.push(format!(
            "--root - --root-first-card --seat-map {}",
            items.join(",")
        ));
    }
    let mut r = c.replaced.clone();
    r.sort_unstable();
    r.dedup();
    for i in r {
        v.push(format!("--replace @{i} --keys @{i}=KEY --word1 @{i}=WORD1"));
    }
    let mut add = c.added.clone();
    add.sort_unstable();
    add.dedup();
    for s in add {
        v.push(format!("--keys @{s}=KEY --word1 @{s}=WORD1"));
    }
    if let Some((h, hc)) = &c.hot {
        match hc.clause {
            HotClause::Room => v.push(hot_flags(hc)),
            _ => v.push(format!("--replace @{h} {}", hot_flags(hc))),
        }
    }
    if c.room {
        v.push("--shapes <file>".to_owned());
    }
    v.push("…".to_owned());
    format!("`{}`", v.join(" "))
}

/// H-S's new-root source line (spec §5e *The new-root form*): `p_prime`
/// is \<P'\>, the letter `@<p>` took.
pub fn hs_new_root_source_line(p_prime: &str) -> String {
    format!(
        "seed {p_prime} is the new root's child: `create` derives it; give no seed and no records for it"
    )
}

/// The consent-flag clause of AT18's line 4 and AT21's `<file>` clause
/// (spec §5e item 9; AT18 line 4; AT21), with its leading space.
pub const CONSENT_CLAUSE: &str = " (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)";

/// AT18's hot line, line 3 (spec §5e *No room*): `h` the hot seat, `j`
/// the hot entry's index, `c` H-R's input. AT21's *Hot seat not in
/// \<seats\>* prints it too.
pub fn at18_hot_line(h: u8, j: u32, c: &HotClauseIn) -> String {
    format!(
        "seat @{h} is the hot seat: the successor derives its key at the new round from the same child, {}/{}/{j}: give `{}`, {}",
        c.parent,
        c.len,
        hot_flags(c),
        source_line(c)
    )
}

/// **AT29** (spec §5e *AT29*): seat `seat` (letter `letter`) is root-made
/// and on no signer of the creator's; `path` as in AT76, `network` printed
/// even when it is main.
pub fn at29(seat: u8, letter: u8, path: &str, network: Network) -> String {
    let l = letter_char(letter);
    format!(
        "seat @{seat} (letter {l}) is root-made and on no signer of yours: get its key at {path} in one of two ways: take the root plate out, run `mr child --network {network} --letters {l}`, load the words on a signer at this sitting with no passphrase, export the key, and wipe that signer; or ask its holder to export it from their own plate"
    )
}

/// One seat of AT18's line 2 (spec §5e *No room*, line 2): its AT76 line,
/// and its AT29 line after it when `at29` (the caller decides AT29's
/// condition, spec §5e *AT29*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportLine {
    /// The card seat.
    pub seat: u8,
    /// Its letter, or `None` for AT76's no-letter form.
    pub letter: Option<u8>,
    /// Its path at the successor's round, filled.
    pub path: String,
    /// Whether AT29 follows (needs `letter`).
    pub at29: bool,
}

/// AT18's first sentence's two forms (spec §5d; §5e *No room*, line 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum At18First {
    /// "its shapes need \<n\> slots and this set has \<r\> left."
    Slots {
        /// \<n\>.
        need: u16,
        /// \<r\>.
        left: u16,
    },
    /// "this set's chain has 8 shapes, the most one chain holds."
    EightShapes,
}

/// AT18's inputs (spec §5e *No room*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct At18In {
    /// Line 1's first sentence.
    pub first: At18First,
    /// Line 2: each card seat of the live chain but `@<h>`, ascending, then
    /// each seat the addendum run adds, ascending, in this order.
    pub exports: Vec<ExportLine>,
    /// Line 3, on a card with a hot seat: `(h, j, H-R's input)`. The
    /// command then carries H-R.
    pub hot: Option<(u8, u32, HotClauseIn)>,
    /// Line 4's command, parts 1 and 1b.
    pub head: ChainCmdHead,
    /// Line 4's command, part 4a: the seats the addendum run adds.
    pub added: Vec<u8>,
}

/// AT18's line 1 after its first sentence (spec §5e *No room*, line 1),
/// with its leading space.
pub const AT18_ROOM_TEXT: &str = " Room is the spare slots kept at the first card so that a later shape's addresses never collide with an earlier one's. You do not need a new wallet: a room successor keeps your seeds, ms1 plates, root plate and letters, and gives every seat a new round, so new keys, new addresses and new mk1 plates, with fresh room; the funds are swept into it and each signer registers the new card. First each holder exports their seat's key at its new path:";

/// AT18's line 5 (spec §5e *No room*).
pub const AT18_LINE5: &str = "Or start a new seed set with new seeds, giving every card of this set as `--sibling`. Never make a new first card from these seeds at round 0: it repeats this set's keys";

/// **AT18** whole (spec §5e *No room*, lines 1 to 5), its lines joined by
/// "\n": line 1 (its first sentence and the room text), line 2 (AT76, and
/// AT29 where it applies, per seat), line 3 (the hot line, on a card with
/// a hot seat), line 4 ("Then run " and a room successor's command, \<R\>
/// empty, then the slots or 8-shapes `<file>` clause, the consent-flag
/// clause and "."), line 5. Line 4 is always the command: step 3 refuses
/// an addendum run whose cards name no one live base card before step 7
/// (FOLLOWUPS `mr-fold-j2-spec-r4-deferred-minors` N2).
pub fn at18(x: &At18In) -> String {
    let first = match x.first {
        At18First::Slots { need, left } => at18_slots(need, left),
        At18First::EightShapes => AT18_EIGHT_SHAPES.to_owned(),
    };
    let mut lines = vec![format!("{first}{AT18_ROOM_TEXT}")];
    for e in &x.exports {
        debug_assert!(
            !e.at29 || e.letter.is_some(),
            "AT29 needs the seat's letter"
        );
        lines.push(at76(e.seat, e.letter, &e.path));
        if let (true, Some(l)) = (e.at29, e.letter) {
            lines.push(at29(e.seat, l, &e.path, x.head.network));
        }
    }
    if let Some((h, j, c)) = &x.hot {
        lines.push(at18_hot_line(*h, *j, c));
    }
    let cmd = successor_command(&SuccessorCmd {
        head: x.head.clone(),
        room: true,
        new_root_map: None,
        replaced: Vec::new(),
        added: x.added.clone(),
        hot: x.hot.as_ref().map(|(h, _, c)| (*h, c.clone())),
    });
    let file = match x.first {
        At18First::Slots { .. } => {
            ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped"
        }
        At18First::EightShapes => {
            ", <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped"
        }
    };
    lines.push(format!("Then run {cmd}{file}{CONSENT_CLAUSE}."));
    lines.push(AT18_LINE5.to_owned());
    lines.join("\n")
}

/// A seat AT21's option (2) adds (spec §5e *AT21*, *Letters*): the seat
/// the addendum run adds, its new letter from the letters step, and
/// whether the new root fills it (its letter in the addendum run is listed
/// by a `creator` or `heir` role).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct At21Added {
    /// `@<s>`.
    pub seat: u8,
    /// Its new letter, \<L+\> for the first.
    pub letter: u8,
    /// Filled by the new root's child (else an ordinary seed).
    pub root_fills: bool,
}

/// AT21 (2)'s hot seat (spec §5e *AT21*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum At21Hot {
    /// `@<h>` in \<seats\>: part 5 is H-S (`clause`, its `new_parent` \<P'\>
    /// the letter `@<p>` took), and the line ends "; " and H-S's new-root
    /// source line (*The hot source line*).
    InSeats {
        /// `@<h>`.
        h: u8,
        /// H-S's input.
        clause: HotClauseIn,
    },
    /// `@<h>` not in \<seats\> (*Hot seat not in \<seats\>*): AT18's hot line
    /// and ". " print before "make the new root", and part 5 is H-R.
    NotInSeats {
        /// `@<h>`.
        h: u8,
        /// The hot entry's index \<j\>.
        j: u32,
        /// H-R's input.
        clause: HotClauseIn,
    },
}

/// AT21's option (2) (spec §5e *AT21*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum At21Option2 {
    /// *Without `--root-letters`*: the run was not given `--root-letters`.
    WithoutRootLetters,
    /// *No seat for a new root*: given `--root-letters`, \<seats\> empty and
    /// no added seat the new root fills; option (2) is not printed.
    NoSeatForNewRoot,
    /// *Letters short*: the letters step gives fewer letters than it needs.
    LettersShort {
        /// \<seats\> (as [`At21Option2::Room`]'s).
        seats: Vec<u8>,
        /// The seats of \<R\> the step could not give a letter, in seat
        /// order.
        short_seats: Vec<u8>,
        /// The added seats it could not give a letter, ascending.
        short_added: Vec<u8>,
        /// The used letters, ascending (AT17's \<list\>).
        used: Vec<u8>,
    },
    /// The room successor with a new root, its command printed.
    Room {
        /// \<seats\>: every root-made seat, ascending (empty: "(none is left
        /// on this set's live cards)"). \<R\> = \<seats\>.
        seats: Vec<u8>,
        /// Part 3's \<map\>, one item per card seat of the successor
        /// (`None` = `hot` at `@<h>`).
        map: Vec<Option<u8>>,
        /// Each seat the addendum run adds, ascending.
        added: Vec<At21Added>,
        /// The hot seat, on a card with one whose shapes use it.
        hot: Option<At21Hot>,
        /// The `<file>` clause's 8-shapes form (J2-PLAN-OPEN Q1 = A: the
        /// chain holds 8 shapes, or its shapes and the addendum's number
        /// more than 8).
        eight_shapes: bool,
    },
}

/// AT21's inputs (spec §5e *AT21*).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct At21In {
    /// \<card strings\>, \<chain flags\>, the network and part 1b, shared
    /// by option (1)'s command and option (2)'s.
    pub head: ChainCmdHead,
    /// \<free letters\>: every fresh letter, ascending.
    pub free: Vec<u8>,
    /// `Some(h)` on a card with a hot seat (the parenthesis's ", the hot
    /// seat @\<h\> included when root 1 made its parent").
    pub hot_seat: Option<u8>,
    /// Option (2)'s form.
    pub option2: At21Option2,
    /// AT18 would refuse this addendum (spec §5e *AT21*, *No room*, either
    /// form; review r1 `front` I1, owner a): option (1) is not printed, and
    /// the line opens "…, and this set's chain has no room for this
    /// addendum. A new root for the whole set: ". Never with
    /// [`At21Option2::NoSeatForNewRoot`] (AT18 prints in place of AT21).
    pub no_room: bool,
}

/// The `<file>` clause of AT21's option (2) (spec §5e *AT21*, *Letters*
/// and J2-PLAN-OPEN Q1 = A's *Eight shapes*), without the consent-flag
/// clause.
fn at21_file(added: &[At21Added], eight_shapes: bool) -> String {
    let who = match added {
        [] => String::new(),
        [one] => format!(
            "with the new person's seat added as seat @{}, filled by {} at {}",
            one.seat,
            if one.root_fills {
                "the new root's child"
            } else {
                "an ordinary seed"
            },
            letter_char(one.letter)
        ),
        several => format!(
            "with the new people's seats added as seats {}, each filled as part 4a gives it",
            seats_list(&several.iter().map(|a| a.seat).collect::<Vec<_>>())
        ),
    };
    let tail = "; a room successor takes every shape from <file>, and one left out is dropped";
    if eight_shapes {
        let who = if who.is_empty() {
            who
        } else {
            format!(", {who}")
        };
        format!(
            ", <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add{who}{tail}"
        )
    } else {
        let who = if who.is_empty() {
            who
        } else {
            format!(" {who}")
        };
        format!(
            ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats){who}{tail}"
        )
    }
}

/// **AT21** (spec §5e *AT21*, every form): one line. Option (1) prints
/// unless `no_room` (*No room*); option (2) as [`At21Option2`] gives it.
/// The root is root 1 (spec: "\<n\> is 1 (the first `--root -`)").
pub fn at21(x: &At21In) -> String {
    let opt1 = format!(
        "a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter ({}), keep its ms1 plate, write it in the journal, and run {}",
        letters_list(&x.free),
        addendum_command(&x.head)
    );
    let paren = |seats: &[u8]| -> String {
        if seats.is_empty() {
            "(none is left on this set's live cards)".to_owned()
        } else {
            match x.hot_seat {
                Some(h) => format!(
                    "({}, the hot seat @{h} included when root 1 made its parent)",
                    seats_list(seats)
                ),
                None => format!("({})", seats_list(seats)),
            }
        }
    };
    // Spec §5e *AT21*, *No room* (review r1 `front` I1, owner a): when AT18
    // would refuse the addendum, option (1) is not printed and option (2)'s
    // text follows this opener from "a room successor (a full move)" on.
    let open = if x.no_room {
        "a root makes seeds at its first card only, so root 1 cannot back a new seat here, and this set's chain has no room for this addendum. A new root for the whole set: ".to_owned()
    } else {
        format!("{opt1} without `--root`; or (2) a new root for the whole set: ")
    };
    let lead = |seats: &[u8]| -> String {
        format!(
            "{open}a room successor (a full move) that replaces every seat root 1 made {} with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: ",
            paren(seats)
        )
    };
    match &x.option2 {
        At21Option2::WithoutRootLetters => format!(
            "{open}a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
        ),
        At21Option2::NoSeatForNewRoot => {
            // Spec §5e *AT21*, *No room*: with no room the caller prints AT18
            // in place of AT21.
            debug_assert!(!x.no_room, "AT21 without either option");
            format!(
                "{opt1}. A new root would make no seed here: a root makes only the creator's and the heirs' seeds"
            )
        }
        At21Option2::LettersShort {
            seats,
            short_seats,
            short_added,
            used,
        } => format!(
            "{}{}",
            lead(seats),
            at17_for(&at21_short_what(short_seats, short_added), used)
        ),
        At21Option2::Room {
            seats,
            map,
            added,
            hot,
            eight_shapes,
        } => {
            let h = match hot {
                Some(At21Hot::InSeats { h, .. }) => Some(*h),
                _ => None,
            };
            let replaced: Vec<u8> = seats.iter().copied().filter(|&i| Some(i) != h).collect();
            let mut letters: Vec<u8> = replaced
                .iter()
                .filter_map(|&i| map.get(usize::from(i)).copied().flatten())
                .collect();
            letters.extend(added.iter().filter(|a| a.root_fills).map(|a| a.letter));
            // Spec §5e *AT21*, *No seat for a new root*: with no letter for
            // the new root the caller passes `NoSeatForNewRoot` instead.
            debug_assert!(
                !letters.is_empty(),
                "AT21 (2) with no letter for the new root"
            );
            let cs: Vec<char> = letters.iter().map(|&l| letter_char(l)).collect();
            let hot_line = match hot {
                Some(At21Hot::NotInSeats { h, j, clause }) => {
                    format!("{}. ", at18_hot_line(*h, *j, clause))
                }
                _ => String::new(),
            };
            let cmd = successor_command(&SuccessorCmd {
                head: x.head.clone(),
                room: true,
                new_root_map: Some(map.clone()),
                replaced,
                added: added.iter().map(|a| a.seat).collect(),
                hot: match hot {
                    Some(At21Hot::InSeats { h, clause }) => Some((*h, clause.clone())),
                    Some(At21Hot::NotInSeats { h, clause, .. }) => Some((*h, clause.clone())),
                    None => None,
                },
            });
            let source = match hot {
                Some(At21Hot::InSeats { clause, .. }) => {
                    format!("; {}", hs_new_root_source_line(&clause.new_parent))
                }
                _ => String::new(),
            };
            format!(
                "{}{hot_line}make the new root with letters {}, then run {cmd}{}{CONSENT_CLAUSE}{source}",
                lead(seats),
                crate::seeds::and_list(&cs),
                at21_file(added, *eight_shapes)
            )
        }
    }
}

/// **AT22** (spec §5e *AT22*): `kept` \<kept seats\>, `replaced` \<replaced
/// seats\> (empty: its empty form), `all` \<all root seats\>, each
/// ascending; `hot_card` a card with a hot seat (", the hot seat included
/// when your old root made its parent").
pub fn at22(kept: &[u8], replaced: &[u8], all: &[u8], hot_card: bool) -> String {
    let hot = if hot_card {
        ", the hot seat included when your old root made its parent"
    } else {
        ""
    };
    let k = seats_list(kept);
    let a = seats_list(all);
    if replaced.is_empty() {
        format!(
            "A new root cannot back seats {k}: they come from your old root's words, and this run gives the new root no seat (a seat replaced at its old letter keeps its seed; a co-signer's seat takes no root child). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made ({a}{hot}) at a new letter each to have one new root back them all"
        )
    } else {
        let r = seats_list(replaced);
        format!(
            "A new root cannot back seats {k}: they come from your old root's words. Giving {r} a new root would leave you two root plates to guard, each backing part of the set. Give {r} an ordinary seed with its own plate, or replace every seat your old root made ({a}{hot}) to have one new root back them all"
        )
    }
}

/// **AT87c** (spec §5e *Root-made seats*): `letter` the lowest letter of
/// `--root-letters` that no seat of the chain cards given has; `card_letters`
/// every letter a seat of those cards has.
pub fn at87c(letter: u8, card_letters: &[u8]) -> String {
    let l = letter_char(letter);
    format!(
        "`--root-letters`: letter {l} fills no seat of the cards given (their letters: {}). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if {l} is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out",
        letters_list(card_letters)
    )
}

/// **AT26b** (spec §5e *Root-made seats*, "Printed back"): `root_letters`
/// the run's `--root-letters` (printed as part 1b prints it), `seats` every
/// root-made seat, ascending ("none" when empty).
pub fn at26b(root_letters: &[u8], seats: &[u8]) -> String {
    let list = letters_csv(root_letters);
    let s = if seats.is_empty() {
        "none".to_owned()
    } else {
        seats_list(seats)
    };
    format!(
        "`--root-letters {list}`: root-made seats {s}; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in {list}, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card"
    )
}

/// The `--seat-map` kept-seat refusal (spec §5e *`--seat-map` on a later
/// card*): item `k` (from 1) gives seat `seat` letter `m`, the cards give
/// it `l`.
pub fn seat_map_kept_seat(k: usize, seat: u8, m: u8, l: u8) -> String {
    let (m, l) = (letter_char(m), letter_char(l));
    format!(
        "`--seat-map`: item {k} gives seat @{seat} letter {m}, but this set's cards give it {l} and this run does not replace it: give {l} there (only a `--replace` seat takes a new letter)"
    )
}

/// **AT28** (spec §5e *The move check T21 on a later card*): `kept` \<kept
/// root letters\> (non-empty), `new_card` the new card's strings (printed
/// bare), `chain` \<chain cards\>' cards ([`chain_cards`]), `network`
/// printed even when it is main.
pub fn at28(kept: &[u8], network: Network, new_card: &[String], chain: &[Vec<String>]) -> String {
    format!(
        "before you engrave this card or deposit anything: with each root plate of this set that made {} out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network {network} {} {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        any_of_letters(kept),
        new_card.join(" "),
        chain_cards(chain)
    )
}

/// The successor's root rehearsal line (spec §5e): `kept` \<kept root
/// letters\> (non-empty), `network` printed even when it is main. Its
/// quoted "letter \<L\>: replaced on this card" prints as written (C-Q2).
pub fn successor_rehearsal_line(network: Network, kept: &[u8]) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {network} MR1_CARD`, typing in turn each root plate of this set that made {} (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {}",
        any_of_letters(kept),
        crate::error::procedure_pointer(crate::error::Procedure::RehearsingTheRoot),
        crate::error::WIPE_LINE
    )
}

/// **AT27**'s line (spec §5e *`mr child --check` on a successor*), in
/// place of T17's.
pub fn at27(letter: u8) -> String {
    format!("letter {}: replaced on this card", letter_char(letter))
}

/// **AT20** (spec §5e *`mr child --letters` outside the mask*), usage:
/// `letter` the letter asked for, `mask` the root's mask letters.
pub fn at20(letter: u8, mask: &[u8]) -> String {
    format!(
        "this root's mask does not list {}: this root makes only letters {}, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`",
        letter_char(letter),
        letters_list(mask)
    )
}

/// **AT32** (spec §5e *New seats and replaced seats*): `create
/// --addendum-to`'s last line on stdout.
pub const AT32: &str =
    "next: put this card in every kit; see `mr procedure adding-a-person-addendum`";
````

#### Edit C3: `crates/mr-codec/src/chain.rs` (append)

````rust

/// The successor command composed whole (spec §5d *The successor command*,
/// with fold J slice J2's part 1b, part 3's new-root form, part 4a and §5e
/// item 8; Build impact (4) of J2), and AT21's option (1) command.
pub use crate::chain_text::{
    ChainCmdHead, SuccessorCmd, addendum_command, hs_new_root_source_line, successor_command,
};
````

#### Edit C4: `crates/mr-codec/src/error.rs` (replace)

````rust
/// pointer "When a day-0 check fails">.
pub fn t20_line(net: &str, set_id: &str) -> String {
    format!(
        "after `create`, export each seat's key again now from its loaded signer (a co-signer exports again from theirs; not the file given to `create`, which T20c already checked; a seat whose signer is not at this sitting: its mk1 plate) and run `mr verify MR1_CARD --network {net} --set-id {set_id} --seeds \"SEEDS_YOU_HOLD\" --keys \"KEY_1\" \"KEY_2\"`, MR1_CARD being this card's strings, SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, and KEY_1, KEY_2 and so on those fresh records and plates, one quoted value each (a seed with its own passphrase is given by its seat's record in `--keys`): it passes when it exits 0 and prints, for your seat, a line beginning `record <k> → seat @<i>` (a `, sc:…` suffix follows; it is the seat check, not a failure). If your signer's export has no fingerprint (you wrote `00000000` for `create`), write in its place the fingerprint `create` printed for that seat, as `[<fp>/<path>]XPUB`: a record left at `00000000` always fails this line. Deposit nothing until it passes. Never leave a seed out of `--seeds` to make this line pass. If it fails, never wipe a signer that holds someone else's seed (an heir's, a co-signer's, or yours from before); for a word set `mr child` printed (`mr child`, on the offline computer, and its prompt are where the root's passphrase is typed, never this line or a signer): {T23}; {}",
        procedure_pointer(Procedure::WhenADay0CheckFails)
    )
````
````rust
/// pointer "When a day-0 check fails">.
pub fn t20_line(net: &str, set_id: &str) -> String {
    t20_line_chain(net, set_id, &[])
}

/// T20's `verify` line on a new-root successor (spec §5e *It is that
/// root's first card*: each `mr verify` line it prints ends with \<chain
/// cards\>, AT4's): [`t20_line`] with `chain_text::chain_cards` of `chain`
/// before the command's closing backtick; `chain` empty gives [`t20_line`].
pub fn t20_line_chain(net: &str, set_id: &str, chain: &[Vec<String>]) -> String {
    let cards = if chain.is_empty() {
        String::new()
    } else {
        format!(" {}", crate::chain_text::chain_cards(chain))
    };
    format!(
        "after `create`, export each seat's key again now from its loaded signer (a co-signer exports again from theirs; not the file given to `create`, which T20c already checked; a seat whose signer is not at this sitting: its mk1 plate) and run `mr verify MR1_CARD --network {net} --set-id {set_id} --seeds \"SEEDS_YOU_HOLD\" --keys \"KEY_1\" \"KEY_2\"{cards}`, MR1_CARD being this card's strings, SEEDS_YOU_HOLD every word set `mr child` printed for this card, and every other seed your role lists that has no passphrase of its own: its ms1 plate or its words, and KEY_1, KEY_2 and so on those fresh records and plates, one quoted value each (a seed with its own passphrase is given by its seat's record in `--keys`): it passes when it exits 0 and prints, for your seat, a line beginning `record <k> → seat @<i>` (a `, sc:…` suffix follows; it is the seat check, not a failure). If your signer's export has no fingerprint (you wrote `00000000` for `create`), write in its place the fingerprint `create` printed for that seat, as `[<fp>/<path>]XPUB`: a record left at `00000000` always fails this line. Deposit nothing until it passes. Never leave a seed out of `--seeds` to make this line pass. If it fails, never wipe a signer that holds someone else's seed (an heir's, a co-signer's, or yours from before); for a word set `mr child` printed (`mr child`, on the offline computer, and its prompt are where the root's passphrase is typed, never this line or a signer): {T23}; {}",
        procedure_pointer(Procedure::WhenADay0CheckFails)
    )
````

#### Edit C5: `crates/mr-codec/src/error.rs` (replace)

````rust
/// The heir plate check of heir `name` (spec §7 `create` *Root mode: day-0
/// checks*): the placeholders are `<NAME>_PLATE`, the heir's plate string,
/// and `<NAME>_BAG_MK1_PLATES`, that bag's mk1 plates.
pub fn heir_plate_check(name: &str, net: &str, set_id: &str) -> String {
    let up = name.to_uppercase();
    format!(
        "before sealing {name}'s bag: `mr verify MR1_CARD --network {net} --set-id {set_id} --seeds \"{up}_PLATE\" --keys \"{up}_BAG_MK1_PLATES\"`"
    )
}
````
````rust
/// The heir plate check of heir `name` (spec §7 `create` *Root mode: day-0
/// checks*, as J2-PLAN-OPEN Q2 = B and the J2 plan's S1 fold reword it):
/// the placeholders are `<NAME>_PLATES`, that bag's ms1 plates, and
/// `<NAME>_BAG_MK1_PLATE_1`, `<NAME>_BAG_MK1_PLATE_2` and so on, that bag's
/// mk1 plates, one quoted value each; [`heir_plate_check_chain`] with no
/// \<chain cards\>.
pub fn heir_plate_check(name: &str, net: &str, set_id: &str) -> String {
    heir_plate_check_chain(name, net, set_id, &[])
}

/// The heir plate check on a later card (spec §5e *New seats and replaced
/// seats*, "The heir plate check on a later card"; a new-root successor's
/// day-0 heir line, §5e *It is that root's first card*): today's
/// [`heir_plate_check`] with \<chain cards\> (`chain_text::chain_cards`
/// of `chain`) before its closing backtick; `chain` empty gives today's
/// line exactly. The command's `--keys` is one quoted placeholder per mk1
/// plate of the bag (J2-PLAN-OPEN Q2 = B; one value holding several plates
/// is refused by `mr verify`) and its `--seeds` every ms1 plate of the bag
/// (the S1 fold: an heir on two or more seats holds one per seed, and one
/// plate alone is refused), both glossed after the closing backtick.
pub fn heir_plate_check_chain(
    name: &str,
    net: &str,
    set_id: &str,
    chain: &[Vec<String>],
) -> String {
    let up = name.to_uppercase();
    let cards = if chain.is_empty() {
        String::new()
    } else {
        format!(" {}", crate::chain_text::chain_cards(chain))
    };
    format!(
        "before sealing {name}'s bag: `mr verify MR1_CARD --network {net} --set-id {set_id} --seeds \"{up}_PLATES\" --keys \"{up}_BAG_MK1_PLATE_1\" \"{up}_BAG_MK1_PLATE_2\"{cards}`, {up}_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and {up}_BAG_MK1_PLATE_1, {up}_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each"
    )
}
````

#### Edit C6: `crates/mr-codec/src/error.rs` (replace)

````rust
}

/// The later-card line (spec §7 `create` *Root mode: kits*).
pub fn later_card_line() -> String {
    format!(
        "later cards follow today's rules; root-made seeds are ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys",
        procedure_pointer(Procedure::RestoringFromTheRootPlate)
    )
}

/// The key-source gloss for letter `l` (spec §7 `create` *Root mode:
````
````rust
}

/// The later-card line (spec §7 `create` *Root mode: kits*, as fold J
/// slice J2 rewords it, §5e *T12*): `letters` every mask letter of every
/// root of the run, as `chain_text::letters_csv` prints them ("B,D").
pub fn later_card_line(letters: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys; give `create` `--root-letters {letters}` on every later card of this set",
        procedure_pointer(Procedure::RestoringFromTheRootPlate)
    )
}

/// **AT31** (spec §5e *T12, later cards keep fingerprints*): the line right
/// after the later-card line in every `--root` run's creator kit notes.
pub const AT31: &str = "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass";

/// The key-source gloss for letter `l` (spec §7 `create` *Root mode:
````

#### Edit C7: `crates/mr-codec/src/kits.rs` (replace)

````rust
/// restore note (spec §7 `create` *Root mode: kits*): the layout note and
/// the offline-guessing note of each root, the wipe line and the destroy
/// line, the J11 line, the later-card line and the second card copy's line
/// (where the run mints extras). The no-`mr` sheet comes first of them (the
/// root-plate note, the restore note and the seed rehearsal line precede it).
````
````rust
/// restore note (spec §7 `create` *Root mode: kits*): the layout note and
/// the offline-guessing note of each root, the wipe line and the destroy
/// line, the J11 line, the later-card line, AT31 and the second card copy's line
/// (where the run mints extras). The no-`mr` sheet comes first of them (the
/// root-plate note, the restore note and the seed rehearsal line precede it).
````

#### Edit C8: `crates/mr-codec/src/kits.rs` (replace)

````rust
        out.push(error::j11_line(&net, &letters.join(",")));
    }
    out.push(error::later_card_line());
    if !extras.is_empty() {
        out.push(error::SECOND_CARD_COPY.to_owned());
````
````rust
        out.push(error::j11_line(&net, &letters.join(",")));
    }
    // The later-card line (spec §7 `create` *Root mode: kits*, fold J
    // slice J2): every mask letter of every root of the run, ascending,
    // comma-separated; then AT31 (spec §5e *T12*).
    let masks: Vec<u8> = card
        .roots
        .iter()
        .flat_map(|x| x.letters.iter().map(|(l, _)| *l))
        .collect();
    out.push(error::later_card_line(&crate::chain_text::letters_csv(
        &masks,
    )));
    out.push(error::AT31.to_owned());
    if !extras.is_empty() {
        out.push(error::SECOND_CARD_COPY.to_owned());
````

#### Edit C9: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    let fresh_all: Vec<u8> = (0..16).filter(|l| !used_letters.contains(l)).collect();
    if !new_seats.is_empty() && fresh_all.is_empty() {
        return Err(Failure::fail(chain_text::at17_first(
            NoLetterFor::Seat(new_seats[0]),
            &used_letters.iter().copied().collect::<Vec<u8>>(),
````
````rust
    let fresh_all: Vec<u8> = (0..16).filter(|l| !used_letters.contains(l)).collect();
    if !new_seats.is_empty() && fresh_all.is_empty() {
        return Err(Failure::fail(chain_text::at17(
            NoLetterFor::Seat(new_seats[0]),
            &used_letters.iter().copied().collect::<Vec<u8>>(),
````

#### Edit C10: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    if let Some(&first) = needs.first() {
        if fresh_all.is_empty() {
            return Err(Failure::fail(chain_text::at17_first(
                NoLetterFor::Seat(first),
                &used_letters.iter().copied().collect::<Vec<u8>>(),
````
````rust
    if let Some(&first) = needs.first() {
        if fresh_all.is_empty() {
            return Err(Failure::fail(chain_text::at17(
                NoLetterFor::Seat(first),
                &used_letters.iter().copied().collect::<Vec<u8>>(),
````

#### Edit C11: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
) -> Result<SuccessorHot, Failure> {
    use mr_codec::chain_text::{
        At82Reason, At85Input, HotClause, HotClauseIn, NoLetterFor, at15_hot_parent, at17_first,
        at80_parent_kept, at80_parent_replaced, at80_seatless, at80_seatless_fresh, at81, at82,
        at83, at84, at85_below, at85_own, kept_hot_child_warning,
````
````rust
) -> Result<SuccessorHot, Failure> {
    use mr_codec::chain_text::{
        At82Reason, At85Input, HotClause, HotClauseIn, NoLetterFor, at15_hot_parent, at17,
        at80_parent_kept, at80_parent_replaced, at80_seatless, at80_seatless_fresh, at81, at82,
        at83, at84, at85_below, at85_own, kept_hot_child_warning,
````

#### Edit C12: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
            if let Some((_, d)) = i.named.iter().find(|(l, _)| *l == x) {
                return Err(Failure::fail(if i.free.is_empty() {
                    at17_first(NoLetterFor::HotParent, &used)
                } else {
                    at15_hot_parent(x, d, i.free)
````
````rust
            if let Some((_, d)) = i.named.iter().find(|(l, _)| *l == x) {
                return Err(Failure::fail(if i.free.is_empty() {
                    at17(NoLetterFor::HotParent, &used)
                } else {
                    at15_hot_parent(x, d, i.free)
````

#### Edit C13: `crates/mr-cli/src/create/hotrun.rs` (replace)

````rust
    // 4b. AT17 for the new child.
    if in_r && i.free.is_empty() {
        return Err(Failure::fail(at17_first(NoLetterFor::HotChild, &used)));
    }
    // 5. AT80.
````
````rust
    // 4b. AT17 for the new child.
    if in_r && i.free.is_empty() {
        return Err(Failure::fail(at17(NoLetterFor::HotChild, &used)));
    }
    // 5. AT80.
````

#### Edit C14: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````rust
fn was(line: &str) -> String {
    line.replace(OLD_SLOT_LINE, NEW_SLOT_LINE)
}

````
````rust
/// A base line as the head prints it: the slot-table line §5a rewords, and
/// (J2-PLAN-OPEN Q2 = B, the S1 fold) the heir plate check's `--seeds` and
/// `--keys` (`fj2_common::heir_line_q2`).
fn was(line: &str) -> String {
    crate::fj2_common::heir_line_q2(&line.replace(OLD_SLOT_LINE, NEW_SLOT_LINE))
}

/// The later-card line of a `--root` run's creator kit notes before fold J
/// slice J2 (spec §7 `create` *Root mode: kits* at the J1 build), as the
/// base's stdout prints it (a kit note, four spaces in).
const OLD_LATER_CARD_LINE: &str = "    later cards follow today's rules; root-made seeds are ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys";

/// Fold J slice J2's two kit lines in its place (J2 plan step C; spec §7
/// `create` *Root mode: kits*'s reworded later-card line, \<list\> the
/// run's mask letters, then §5e *T12*'s AT31), copied from the spec: the
/// `(run, list)` of each guard run whose base stdout holds the old line.
const LATER_CARD_LINES: [(&str, &str); 3] = [
    ("j1/create", "B,D"),
    ("j3/create", "B,C,D,E,F,G,H"),
    ("j4/create", "B,D"),
];

/// The reworded later-card line for \<list\> `list` and AT31, as a kit note
/// prints them.
fn new_later_card_lines(list: &str) -> [String; 2] {
    [
        format!(
            "    later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys; give `create` `--root-letters {list}` on every later card of this set"
        ),
        "    later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass".to_owned(),
    ]
}

````

#### Edit C15: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````rust
                Some(bs) => {
                    let mut was: Vec<String> = bs.lines().map(was).collect();
                    if what == "stderr" {
                        for (run, base_line, head_line) in SEAT_CHECK_LINES {
````
````rust
                Some(bs) => {
                    let mut was: Vec<String> = bs.lines().map(was).collect();
                    if what == "stdout" {
                        for (run, list) in LATER_CARD_LINES {
                            if run != name {
                                continue;
                            }
                            let at: Vec<usize> = was
                                .iter()
                                .enumerate()
                                .filter(|(_, l)| l.as_str() == OLD_LATER_CARD_LINE)
                                .map(|(i, _)| i)
                                .collect();
                            assert_eq!(at.len(), 1, "{name}: the base's later-card line");
                            let [line, at31] = new_later_card_lines(list);
                            was[at[0]] = line;
                            was.insert(at[0] + 1, at31);
                        }
                    }
                    if what == "stderr" {
                        for (run, base_line, head_line) in SEAT_CHECK_LINES {
````


#### Step 2's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step C
```

Expected: `plan-edits: applied 15 edit(s) of step C to 7 file(s)` (C
alone; the assembled plan's count is the lead's). Then run:

```sh
cargo build --locked --all-targets > target/gate/C-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/C-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/C-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/C-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/C.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/C.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
S=C; python3 - "$S" target/gate/C.log <<'PY'
import re, sys
order = "CFANKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j2.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(f[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed after C fail),
`trace-quote exit 0`, and the script's last line `step-ok`. Measured by
this section's author with C alone on `c0716e04` + C's RED: `3940 tests
run: 3939 passed, 1 failed, 34 skipped`, the one failure
`fj2_kit_later_card_line_and_at31` (home N). Any `step-FAIL`: fix this
step's code; a failure this step's text does not explain: stop and ask.
Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN C: fold J slice J2, the codec texts and the successor command" -m "Plan design/PLAN_build_fold-j2.md step 2. $(grep -E '^ +Summary' target/gate/C.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- A C block does not apply (its FIND is not found once): an earlier
  step's block changed the same lines; stop and ask (never edit the FIND).
- `fj1_first_card_outputs_gain_only_j1_lines` fails after C: if its
  message is "`<run>`: the base's later-card line", the base capture
  changed; otherwise a line other than the later-card line and AT31
  differs: stop and ask.
- A test other than a row homed after C fails: stop and ask.

#### Author choices

(Placements and names only; no behaviour.)
- The J2 texts sit in one appended section of `chain_text.rs`; the
  composer is re-exported from `chain.rs` beside J1's part-5 re-export.
- AT17 whole is a new `at17` (J1's `at17_first` kept, used by it); every
  J1 caller moves to `at17`.
- The heir plate check and T20's line with <chain cards> are siblings
  (`*_chain`), so fold I's callers are unchanged (the `chain`-empty form
  equals the card-less function byte for byte); T20's text is unchanged,
  the heir plate check's is J2-PLAN-OPEN Q2 = B's on every card.
- `later_card_line` takes the formatted <list>; `AT31` lives beside it
  in `error.rs`.
- AT18 is one `String` of five or more lines (the CLI prefixes "mr: "
  once); AT21's precedence of forms is stated in *The interface* as the
  spec's logic gives it (option (2) that does not print has no letters
  step).
- The J1 guard maps the old later-card line per run (`LATER_CARD_LINES`)
  rather than skipping it, so the guard still fails on any other change
  to those lines.

#### Candidate J2-PLAN-OPEN questions

- **C-Q1** (spec §5e *The successor's root rehearsal line*, L22542-22543:
  `a letter this card replaced prints \"letter <L>: replaced on this
  card\"`). Is `<L>` printed as written, or filled? **A** (built): as
  written, `"letter <L>: replaced on this card"`: the clause quotes the
  form `mr child --check` prints for any replaced letter (as §5d's order
  of an addition prints `@<i>` in a quoted form), and the line is in kit
  notes where no single letter fits (none on RSp, several possible). **B**:
  one clause per letter of `--root-letters` this card replaced, filled,
  and the clause left out when none. Consequence of A: a user reads a
  `<L>` placeholder in a kit note. Rows: none pins the clause
  (`fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`,
  `fj2_t21_unused_root_plate`, `fj2_t21_at28_privacy_only` pin its
  prefix only).
- **C-Q2** (spec §5e *AT21*, *Letters short*, L22422-22425: "<what>
  listing, joined by "and""). With three or more items, **A** (built):
  " and " between every two items ("seat @0 and seat @1 and the new
  person's seat @3"), the spec's words; **B**: joined as a list ("seat
  @0, seat @1 and the new person's seat @3"), as AT17's <list> is.
  Consequence of A: an unusual but literal list. Rows: none (no row
  covers *Letters short*: `mr-fold-j2-spec-r2-deferred-minors` M4).

(Settled and built, not reopened: J2-PLAN-OPEN Q1 = A, AT21's *Eight
shapes* `<file>` clause, input `At21Option2::Room { eight_shapes: true }`,
text as `mr-fold-j2-r4-at21-eight-shapes`' fix text.)

#### Deferred minors

| Item | In C's texts | Disposition |
|---|---|---|
| r1 M8 (AT21 *Letters short* when only A is free) | `at21`, `at17_for` | Stays Minor: a spec wording; built as written. |
| r2 N1 (*No seat for a new root*: "Either (1), …" with no "(2)") | `at21` | Stays Minor: built as written (TRACE pins it). |
| r2 N3 (AT22 "your old root's words" on a two-root set) | `at22` | Stays Minor: spec wording. |
| r1-open m1 (AT22's non-empty remedy lacks "with a new letter") | `at22` | Stays Minor: spec wording. |
| r1-open m3 (AT22's empty-form parenthesis omits a no-role seed replacement) | `at22` | Stays Minor: spec wording; the caller's <replaced seats> rule (N) is unchanged. |
| r4 N1 (item 9's "A card of this set" reads as including siblings) | `CONSENT_CLAUSE` | Stays Minor: the clause is the spec's; which flags "…" holds is the user's. |
| r4 N2 (AT18's unreachable not-linked line 4) | `at18` | Decided within the spec: unreachable (step 3 refuses first), so `at18` has no input for it and always prints the command; stays Minor. |
| r2 M2 (AT29 "take the root plate out" names no root) | `at29` | Stays Minor: spec wording. |
| r1 M10 (AT26b's "every other seat is an ordinary seed to this run") | `at26b` | Stays Minor: spec wording. |
| r1 M13 (`--keys "<NAME>_BAG_MK1_PLATES"` one value) | `heir_plate_check_chain`, `heir_plate_check` | Re-graded Important (§3.2 Q2); answered B: both print one quoted placeholder per plate (edit C5). |
| r1-open m2 (AT28 with an unnamed plate meets AT27 exit 1) | `at28` | Stays Minor: spec wording. |
| open F4 (AT21 "make the new root with letters" empty) | `at21` | Closed by the spec's *No seat for a new root* (`NoSeatForNewRoot`); `at21` `debug_assert!`s against the empty list. |

No deferred minor's text is changed by this step; none is re-graded.

#### Not covered

- The §5e texts other than AT17 and the later-card line are checked only
  by this author's scratch comparison (below) against the TRACE rows'
  literals, with stand-in card strings and fixture values; no CLI row
  runs them until steps F, A, N and K print them.
- `fj2_kit_later_card_line_and_at31`'s RBR leg (needs step N); its RN
  leg was run with `--root-first-card` dropped (passes after C).
- AT21's *Letters short* and *Hot seat not in <seats>* forms, and AT29 in
  AT18's line 2, have no TRACE row (r2 M4, r1 M12): checked only by the
  scratch comparison against the spec text.
- The J1 guard (C14, C15) allows only C's lines; step F's AT26 line and
  `--root-first-card` also change the guard's `j1/j3/j4` runs and need
  the same treatment there (F's or the lead's).

#### Machine checks (run by this section's author)

Worktree `/scratch/code/shibboleth/mr-j2-sec-C` from `c0716e04`, toolchain
`clippy 0.1.85 (4d91de4e48 2025-02-17)`, `CARGO_BUILD_JOBS=8`,
`MR_REQUIRE_TOOLS=1`.

- RED (`C-red.md`): `plan-edits.py … --step R` "applied 12 edit(s) of
  step R to 6 file(s)", `--step E` "applied 1 edit(s) of step E to 1
  file(s)"; `cargo fmt --check` 0; `cargo clippy --locked --all-targets
  -- -D warnings` 0; `trace-quote-check.py` "… 0 new, 194 allowlisted; 0
  stale allowlist entries; 0 unparsed", exit 0. C's seven rows at RED:
  `7 tests run: 0 passed, 7 failed`, each for the expected reason (the
  five AT17 and later-card rows show the old text; the kit row's `rn()`
  is refused "unexpected argument" for `--root-first-card`).
- GREEN (`C-green.md` C1-C15 applied to that RED commit reproduces this
  author's GREEN files byte for byte): build 0, fmt 0, clippy 0, rustdoc
  0, doctest 0; `cargo nextest run --locked --no-fail-fast`: `Summary
  [ 180.241s] 3940 tests run: 3939 passed, 1 failed, 34 skipped`, the
  failure `fj2_t21::fj2_kit_later_card_line_and_at31` (home N); C's six
  home-C rows and `fj1_first_card_outputs_gain_only_j1_lines` pass;
  trace-quote exit 0.
- Measured leg: `fj2_kit_later_card_line_and_at31`'s RN leg (RN with
  `--root-first-card` dropped) and its J1 N leg, as a scratch test after
  C: pass.
- Mutations (each reverted): AT31 not pushed and `at17` without its way
  out: `fi_kits_later_card_line`, `fj2_at17_text`,
  `fj1_hot_at17_new_child_seated_parent` and
  `fj1_first_card_outputs_gain_only_j1_lines` each FAIL (4 of 4).
- Text table (scratch `examples/zz_c_scratch.rs`, not in the plan): each
  §5e function called with each pinning row's inputs and compared with
  the row's literal (or, for "(no row)", the spec's text): 67 checks, 0
  mismatches.

| Row | Function | Equal |
|---|---|---|
| `fj2_at21_text` | `at21` | yes |
| `fj2_flag_root_letters_values` | `at21` | yes |
| `fj2_at21_cosigner_seat_ordinary` | `at21` | yes |
| `fj2_at21_without_root_letters` | `at21` | yes |
| `fj2_at21_without_root_letters` | `at21 (line ends)` | yes |
| `fj2_at21_without_root_letters` | `at21 (opt1 no root-letters)` | yes |
| `fj2_at21_no_live_root_seat` | `at21` | yes |
| `fj2_at21_no_live_root_seat` | `at21` | yes |
| `fj2_at21_no_live_root_seat` | `at21` | yes |
| `fj2_at21_no_live_root_seat` | `at21 (no --replace)` | yes |
| `fj2_at21_no_live_root_seat` | `at21 (ends)` | yes |
| `fj2_at21_no_seat_for_new_root` | `at21` | yes |
| `fj2_at21_hot_parent_root_made` | `at21` | yes |
| `fj2_at21_hot_parent_root_made` | `at21` | yes |
| `fj2_at21_hot_parent_root_made` | `at21` | yes |
| `fj2_at21_hot_parent_root_made` | `at21 (ends)` | yes |
| `fj2_at21_hot_parent_root_made` | `at21 (letters)` | yes |
| `fj2_at21_eight_shapes` | `at21` | yes |
| `(no row) letters short` | `at21` | yes |
| `(no row) hot not in seats` | `at21` | yes |
| `(no row) hot not in seats` | `at21` | yes |
| `(no row) hot not in seats` | `at21` | yes |
| `(no row) hot not in seats` | `at21 (@0 seats paren)` | yes |
| `fj2_at22_kept_root_seat` | `at22` | yes |
| `fj2_at22_privacy_replacement` | `at22` | yes |
| `fj2_at22_cosigner_seed_replacement` | `at22` | yes |
| `fj2_at22_new_root_added_seats_only` | `at22` | yes |
| `fj2_at22_privacy_beside_seed` | `at22` | yes |
| `fj2_root_letters_every_kit_line` | `at22` | yes |
| `fj2_root_letters_no_seat` | `at87c` | yes |
| `fj2_root_letters_no_seat` | `at87c (F)` | yes |
| `fj2_root_letters_no_seat` | `at87c (D, B and H)` | yes |
| `fj2_at21_no_live_root_seat` | `at87c (B, C and H)` | yes |
| `fj2_root_letters_printed_back` | `at26b` | yes |
| `fj2_root_letters_every_kit_line` | `at26b` | yes |
| `fj2_at21_no_live_root_seat` | `at26b` | yes |
| `fj2_seat_map_kept_seat_refused` | `seat_map_kept_seat` | yes |
| `fj2_seat_map_kept_seat_refused` | `seat_map_kept_seat (A)` | yes |
| `fj2_t21_at28_addendum` | `at28` | yes |
| `fj2_t21_at28_successor_runs` | `at28 (RS)` | yes |
| `fj2_root_letters_no_seat` | `at28 (RSA)` | yes |
| `fj2_t21_two_roots` | `at28 (RJS)` | yes |
| `fj2_t21_unused_root_plate` | `at28 (RJS2)` | yes |
| `fj2_t21_at29_text` | `at29` | yes |
| `fj2_t21_rehearsal_line_successor` | `successor_rehearsal_line` | yes |
| `fj2_t21_two_roots` | `successor_rehearsal_line` | yes |
| `fj2_t21_at28_privacy_only` | `successor_rehearsal_line` | yes |
| `fj2_child_at27_successor` | `at27` | yes |
| `fj2_child_at20_text` | `at20` | yes |
| `fj2_at18_slots_text` | `at18` | yes |
| `fj2_at18_eight_shapes` | `at18` | yes |
| `fj2_at18_hot_line` | `at18` | yes |
| `fj2_at18_hot_line` | `at18` | yes |
| `fj2_at18_hot_line` | `at18 (consent)` | yes |
| `(no row) AT18 line 2 AT29` | `at18` | yes |
| `fj2_at17_text` | `at17` | yes |
| `fj2_at17_text` | `at17 (hot parent)` | yes |
| `fj2_at32_last_line` | `AT32` | yes |
| `fj2_heir_check_successor` | `heir_plate_check_chain` | yes |
| `fj2_heir_check_addendum` | `heir_plate_check_chain` | yes |
| `fj2_heir_check_new_root_successor` | `heir_plate_check_chain` | yes |
| `(guard) heir_plate_check_chain empty` | `heir_plate_check_chain` | yes |
| `fj2_newroot_carry_over_runs` | `t20_line_chain` | yes |
| `(guard) t20_line_chain empty` | `t20_line_chain` | yes |
| `fj2_kit_later_card_line_and_at31` | `later_card_line` | yes |
| `fj2_kit_later_card_line_and_at31` | `AT31` | yes |
| `fj2_at21_hot_parent_root_made` | `hs_new_root_source_line` | yes |

### Step 3: GREEN F, flags, usage, roots on a first card, root letters and `--seat-map` (letter F)

The second GREEN step (order C, F, A, N, K, P). It builds the `create`
flags J2 adds or frees, step 1's root checks, T10, AT26, the root-made
seats (with AT87c and AT26b at step 6) and `--seat-map` on a later card,
and hands sections A, N and K the interface below. It is written whole
as edit blocks F1 to F43: apply them, run the step's commands, commit.
Nothing in it is prose-only.

#### Items

- Build impact **(1)** (FOLLOWUPS `mr-fold-j2-build` (1)): `--root` and
  `--seat-map` no longer conflict with `--addendum-to` or `--supersedes`
  (F2, F3); `--root-first-card` (F4: `requires = "root"`, help AT24);
  T25 = AT23 (F10); `--root-letters <L,…>` (F4: its value parser, its
  `requires = "later_card"`, its help); the usage refusal of
  `--supersedes --root -` without it (F12); AT87c (F21, F22).
- **(1) AT26b**: printed at step 6 of a `--supersedes` run given `--root
  -` and `--root-letters` (F22).
- **(4) r1**, F's share: part 1b's <list> is the parsed set
  `ChainRun.root_made.letters` (each letter once; section C's composer
  prints it in capitals, ascending).
- **(5)** T10 (AT25) in *Root mode: order of the run*, right after the
  chain, before the "has no key" refusal (F7, F12, F15 to F20).
- **(6)** AT26 after each root's "has now made letters" line (F8, F13,
  F14).
- **(7)** `--seat-map` on a later card: taken (F2, F3), a letter source
  beside `--seeds` and `--word1` (F23 to F25), its kept-seat refusal at
  step 8 before any letter is read (F21, F28 to F30, F34, F35), `hot` on
  an addendum today's refusal (F29), the hot seat on a successor today's
  rule (F35, F36).
- **(10) r1**, F's share: the `--root-letters` help and usage texts name
  every kit line "root … made letters …" of this set's cards (F1).
- §5e *What `create` checks: the J2 steps*, step 1 (F5, F6, F10 to F12)
  and step 6 (F22); *Root-made seats* and the helpers A, N and K call
  (F21; carried by F26, F27, F31 to F33, F37).
- **(17)**, F's share: `root_fixtures::Journey::create_args` adds
  `--root-first-card` (F38); `fi_create_root_order_of_the_run` gains its
  T25 leg (F39, TRACE: "T25 first"); the golden output AT26 changes,
  re-pinned by name: `fj1_first_card_outputs_gain_only_j1_lines`
  (F40: its `j1_line` also allows AT26's line, "root <n>: you attested
  this is its first card on <network>"; no other line). The suite
  measured at this step has no other test that runs `create --root -`
  outside `Journey::create_args` and `fj2_common::first_card`: no other
  argument list changes. (The guard row `fj2_root_outputs_gain_only_j2_lines`
  is section P's.)
- **(19)**, F's share: `fj1_later_card_root_and_seat_map_usage`
  (`fj1_succ.rs:118`) is **deleted** (F41): TRACE *Rows J2 changes*
  replaces it with `fj2_flag_root_with_later_card` (section A) and the
  `fj2_seat_map_*` rows; both of its legs fail once the conflicts are
  lifted.
- The closed list `m12_fold_usage_error_closed_list`
  (`m12_fold_e45.rs:120`) gains the two new `Failure::usage` sites, T25
  and the `--root-letters` refusal (F42, F43; J1 plan D12).
- `tests/synopses.txt` and `tests/flag_coverage.rs`: **unchanged**
  (decided). `synopses.txt:17` is the M-phase copy of `create`'s
  synopsis and lists none of `--root`, `--root-label-set-id`,
  `--shapes`, `--addendum-to`, `--supersedes`, `--card` (fold I and J1
  plan D8 left it so); the new flags follow the flags they belong to.

#### What exists (at `d7447993`; the files are the same at `c0716e04`)

- `crates/mr-cli/src/create.rs`: `pub struct CreateArgs` :64;
  `addendum_to`'s `conflicts_with_all` (with `"root"`, `"seat_map"`)
  :85; `supersedes`'s :89; `root` :117; `root_label_set_id` :121;
  `seat_map` :186; `const HOT_LETTER` :739; `fn seat_map(text, n,
  hot_seat)` :744 (one item per stored seat; `hot` only at `hot_seat`,
  else usage "`--seat-map`: item <k> is `hot`, but that seat is not this
  run's hot seat"); `pub fn run` :1853, `chainrun::prelude` :1857;
  `run_numbered` :1948, its `rootrun::usage(a, up.is_some())?` and the
  root-mode first line :2006-2012; a chain run's seat map from
  `kept_letters` and `new_letters` :2420; root mode: `read_roots`,
  `t5`, `rootrun::mask_checks` :2483 (the chain is computed inside it),
  `deferred.no_keys` (the "has no key" refusal) :2491;
  `r.lines(rootrun::report_lines(` :4607.
- `crates/mr-cli/src/upgrade.rs`: `fn split` :256 builds `CreateArgs`
  as a full struct literal (`root_label_set_id: false` :268).
- `crates/mr-cli/src/create/rootrun.rs`: `pub fn usage` :111 (the
  `--root` value, `--root-label-set-id` without `--root`, the root
  passphrase on argv, T16, T2); `pub fn t5` :202; `pub fn mask_checks`
  :248 (disjoint masks, T11m, T6, the chain, then the `--seeds` letter
  check); `pub fn report_lines` :628, its "root <n> has now made
  letters …" line :748.
- `crates/mr-cli/src/create/chainrun.rs`: `pub(crate) struct ChainRun`
  :55; `pub(crate) fn chain_givens` :250; `pub(crate) fn prelude` :302,
  step 6 :396; `struct RunLetters` :420 (`--word1`, then the seeds);
  `fn addendum` :552, its step 8 :588 (keys and seeds read first);
  `fn successor` :757, its step 8 :915; `new_letters.insert(h,
  super::HOT_LETTER)` (a new hot child) :1136; `fn hot_of` :1216.
- `crates/mr-cli/src/create/sibling.rs`: `pub struct Given` :20
  (`fps` the declared fingerprints, `key_fps` :57 the identified
  `--sibling-keys` keys' fingerprints); `struct Seated` :112; `fn
  seat_keys` :176; `pub(crate) fn read_one` :481.
- `crates/mr-codec/src/chain_text.rs` (1,345 lines): `ROOM_HELP` :1306,
  the `help =` constant precedent (AT19); its last item
  `remint_letter_seats` :1334.
- Tests: `root_fixtures::Journey::create_args` :273;
  `fi6_create_root.rs` `fi_create_root_order_of_the_run` :1859;
  `fj1_guard.rs` `j1_line` :452 and the guard row :563;
  `fj1_succ.rs:118`; `m12_fold_e45.rs:120`.

#### What to build

Every change is an edit block below; this list says what each does and
decides every edge case. Texts are the spec's, literally, in
`chain_text.rs`'s new section "// ---- fold J slice J2: flags (plan step
F) ----" (F1), appended after section C's section.

**F-1. Texts (F1).** `at23(roots: usize, network: &str)` (AT23; "root
1", or "roots" and every number joined as a list, in both places);
`ROOT_FIRST_CARD_HELP` (AT24); `at25(root: usize, seat: u8, what:
&str)` (AT25; `what` as T5 fills it: `Given::name`, "set <id>" or "md1
<prefix>", or "key record"); `at26(root: usize, network: &str)` (AT26);
`ROOT_LETTERS_HELP`; `ROOT_LETTERS_NEEDED`; `parse_root_letters(&str)
-> Result<BTreeSet<u8>, String>` (each comma-separated item trimmed of
whitespace must be one letter B … P in either case, stored 1 … 15; a
letter twice counts once; an empty item or any other item is the
parser's refusal); `ROOT_LETTERS_VALUE` (the refusal's reason, a new
wording). `<network>` is `Network`'s `Display` ("main", "testnet",
"signet", "regtest").

**F-2. Flags (F2 to F4, F9).** `"root"` and `"seat_map"` leave both
`conflicts_with_all` lists. `root_first_card: bool` (`#[arg(long,
requires = "root", help = ROOT_FIRST_CARD_HELP)]`) and `root_letters:
Option<BTreeSet<u8>>` (`#[arg(long, value_name = "L,…", requires =
"later_card", value_parser = parse_root_letters, help =
ROOT_LETTERS_HELP)]`) follow `root_label_set_id`. Without their
partner each is clap's missing-requirement refusal, exit 2 (deferred
minor r1 M5, decided: TRACE's "conflict" is clap's own text for a
missing requirement; E200 fixes the one row that says "conflict text").
A bad value prints `mr`'s existing parser form "invalid value for
'--root-letters <L,…>' at position <k> (not echoed): give root letters
B to P, comma-separated", exit 2. `upgrade`'s literal gains
`root_first_card: false, root_letters: None` (F9).

**F-3. Step 1 (F5, F6, F10 to F12).** `rootrun::usage` becomes
`rootrun::step1(a, network, r)`, called by `create::run` before
`chainrun::prelude` (so before any card is read or any prompt), and
`run_numbered` no longer calls it or prints the root-mode first line
(F6). Its order, each a refusal that returns: (1) without
`--addendum-to`, `--root` given and no `--root-first-card`: T25,
`Failure::usage(at23(a.root.len(), network))`; (2) today's `--root`
value, `--root-label-set-id` without `--root` and root-passphrase
checks, on every run (an `--addendum-to` run too); (3) without
`--addendum-to` and with `--root`: T16; then (4) `--supersedes` and no
`--root-letters`: `Failure::usage(ROOT_LETTERS_NEEDED)`; then (5) T2
(`--no-fingerprints`, exit 1); then (6) `r.line(ROOT_MODE_FIRST_LINE)`,
so the report of a `--root` run still starts with it and AT26b (step 6)
follows it. An `--addendum-to` run given `--root` fires none of T25,
T16, T2 and gets no first line: AT21 (section A, step 7) refuses it
(spec §5e *Roots on a later card*). Deferred minor r3 M1, decided
within the spec: "T14" names no `create` check (it is `member`'s and
`address`'s `--shape` refusal), so nothing is built for it; the other
checks of today's `usage` are not "the usage checks of *Root mode*"
the spec lists (T25, T14, T16), and nothing says they are skipped, so
(2) runs on every run and T2, an exit-1 check, keeps its place after
T16 for every run but an addendum's. Measured: an addendum given
`--root - --no-fingerprints` meets J1's AT30 at step 7.

**F-4. T10 (F7, F12, F15 to F20).** `rootrun::t10(roots, chain:
&[&Given], given: &[Given])` is called in `run_numbered` right after
`rootrun::mask_checks` (the children are known) and before
`deferred.no_keys`, with `chainrun::chain_givens(&chain)` (the
`--addendum-to` or `--supersedes` card, then each `--card`) and the
run's `given` (`--sibling` and `--bundle-card`). A child's master
fingerprint is `Seed::master_fingerprint` of each `RootRun` child (the
chain at the run's network, the root's passphrase as typed). Order of
the first match (spec §5e *T10*): the chain cards, then every
`--sibling` card, then every `--bundle-card` card (each in the order
given), seats ascending, by `Given::fps` (`sibling::real`: none and
`00000000` compare nothing): AT25 with `Given::name`; then each
`--sibling-keys` key in the order given, by `Given::key_fps` at its
identified seat: AT25 with "key record". `Given` gains `key_order:
Vec<Option<usize>>` (each seat's identified key's position among its
card's values, from 0; F15 to F20), so a card's keys are compared in
the order given; a key bound to a later card comes later because it is
given after that card. A key seating leaves undecided has no seat and
is compared by nothing. The run's own `--keys`, `--seeds` and hot
inputs are never compared (rows `fj2_t10_own_keys_not_compared`,
`fj2_t10_own_key_seat_letter_check`).

**F-5. AT26 (F8, F13, F14).** `report_lines` gains `network: Network`
(last) and pushes `at26(r.n, network)` right after each root's "has now
made letters" line.

**F-6. Root-made seats, AT87c, AT26b (F21, F22, F26, F27, F31 to F33,
F37).** In `prelude`, right
after step 6's chain-wide checks: `root_made(a.root_letters.as_ref(),
&all, &chain)`: without `--root-letters`, `RootMade::default()`; else
AT87c for the lowest letter that no seat of any chain card given has
(`all`, retired cards included; `given` is never read), its list every
seat letter of those cards ascending; then `seats` = each seat `i` of a
live card (`!chain.is_retired(c) && chain.dup_of(c).is_none()`) whose
letter there is in the set, plus the live base card's hot seat `@<h>`
(`hot_of(&all[0])`) when its parent letter is in the set and fills a
live seat other than `@<h>`. Then, on a `--supersedes` run given
`--root`, `r.line(chain_text::at26b(letters, &seats))`. `addendum()`
and `successor()` take `root_made` last and store it in
`ChainRun.root_made`.

**F-7. `--seat-map` on a later card (F21, F23 to F25, F28 to F31, F34
to F36).** `later_seat_map(a,
m, hot, kept)` runs first in step 8 of both kinds, before the keys and
seeds are read: today's `seat_map(text, m, hot)` (length, letters,
`hot` only at `hot`), then for each letter item at a seat whose
`kept_letters` entry is `Some(L)` with `L` other than the item:
`Failure::fail(chain_text::seat_map_kept_seat(k + 1, i, item, L))`; it
returns the letter items at every other seat. `hot` is `None` on an
addendum (so `hot` is today's usage refusal, exit 2, before the
kept-seat test: deferred minor r3 M11, decided as row
`fj2_seat_map_hot_on_addendum` pins it, the same order on a successor)
and, on a successor, `@<h>` when the predecessor has a hot entry, `@<h>
< m`, and the kind is a carry-over or a room successor whose shapes use
`@<h>`. To run it first, `addendum()` computes its mappings, `m`, the
new seats and `kept_letters` before the keys (F28 to F30; `block_mapping`
parses the templates `block_slots` already parsed at step 7, so no
refusal moves), and `successor()` computes `kept_letters`, `pred_hot`
and `hot_h` before them (F34, F35). `RunLetters` gains `by_map` (F23 to
F25) and `of_seat` reads it first, then `--word1`, then the seeds;
`RunLetters::all` (AT16's "letters the run's `--seeds` or `--word1`
gives") does not gain the map's letters. The addendum's
`new_letters` becomes the map's letters at its new seats (F29, F31;
empty without `--seat-map`, as before), so step 10's letter checks hold
`--word1` and the seeds to the map's letter as on a first card
(measured: "seat 1: `--word1 @1` gives letter H, but `--seat-map` gives
letter K; …"); a successor's `new_letters` already takes
`seat_letter`. At a replaced `@<h>` with a new hot child, a letter item
stands in the seat map in place of the `hot` token (F36), so step 10
holds it to the child's letter as on a first card (deferred minors r2
M5 / r3 M10, decided: spec "The item at the hot seat follows today's
rule"; measured on J1's HN1 with `--seat-map B,D,K`: "seat 2:
`--seat-map` says letter K, but child 24/1 of seed 1, which derives its
key, has letter F; …", and `B,D,F` and `B,D,hot` make HN1's card); at
a kept `@<h>` (carry-over, or a room successor that keeps it) a letter
item meets the kept-seat refusal unless it is the hot child's letter.

**F-8. Tests (F38 to F43)**, as listed under Items.

#### The interface (for sections A, N and K)

All in `crates/mr-cli/src`, `pub(crate)` unless marked:

| Item | Where | What it is |
|---|---|---|
| `CreateArgs::root_first_card: bool` | `create.rs` | `--root-first-card` |
| `CreateArgs::root_letters: Option<BTreeSet<u8>>` | `create.rs` | `--root-letters`, letters 1 … 15 (B … P), each once; `None` when not given |
| `pub fn rootrun::step1(a: &CreateArgs, network: Network, r: &mut Report) -> Result<(), Failure>` | `create/rootrun.rs` | step 1's root checks (F-3); `rootrun::usage` is gone |
| `pub fn rootrun::t10(roots: &[RootRun], chain: &[&Given], given: &[Given]) -> Result<(), Failure>` | `create/rootrun.rs` | T10 (F-4) |
| `pub fn rootrun::report_lines(roots, map, hot_seat, roles, shapes, network: Network)` | `create/rootrun.rs` | gains `network` last |
| `struct RootMade { pub letters: Option<BTreeSet<u8>>, pub seats: BTreeSet<u8> }` (`Debug, Clone, Default, PartialEq, Eq`) | `create/chainrun.rs` | the run's `--root-letters`; the root-made seats (F-6) |
| `ChainRun::root_made: RootMade` | `create/chainrun.rs` | set at step 6 for both kinds |
| `fn kept_root_seats(root_made: &BTreeSet<u8>, m: u8, used: &BTreeSet<u8>, seed_replaced: &BTreeSet<u8>, replace: &BTreeSet<u8>, hot: Option<(u8, Option<u8>)>) -> BTreeSet<u8>` | `create/chainrun.rs` | AT22's <kept seats> (AT28, AT29 and the rehearsal line count by it, `@<h>` aside: the callers drop `@<h>`). A root-made seat `i` is kept when it is on the new card (`i < m` and in `used` or below `used`'s highest) and, for `i` other than `@<h>`, not in `seed_replaced`; `@<h>` (`hot = Some((h, p))`, `p` its parent's seat) is kept unless it is in `replace` and `p` is in `seed_replaced`. `seed_replaced`: the `--replace` seats but `@<h>` whose letter on the new card is not their old one; `replace`: every `--replace` seat on the new card. Deferred minor r3 M5, decided: spec §5e *A new root at a successor* defines replacing `@<h>` as "in `--replace` with `@<p>` a seed replacement", so `@<h>` not in `--replace` beside a seed-replaced `@<p>` is kept and AT22 (step 8) refuses before AT83 (step 9) |
| `fn kept_root_letters(root_letters: &BTreeSet<u8>, card_letters: &[u8]) -> BTreeSet<u8>` | `create/chainrun.rs` | AT28's <kept root letters>: the `--root-letters` that a seat of the new card has (`card_letters` the new card's seat letters) |
| `fn addendum(…, given, root_made: RootMade)`, `fn successor(…, given, root_made: RootMade)` | `create/chainrun.rs` | `root_made` last |
| `RunLetters::by_map`, `RunLetters::read(a, seed_set, by_map)` | `create/chainrun.rs` | the map's letters at changed seats; `of_seat` reads it first |
| `sibling::Given::key_order: Vec<Option<usize>>` (`pub`) | `create/sibling.rs` | each seat's identified `--sibling-keys` key's position among its card's values |
| `pub fn at23`, `pub const ROOT_FIRST_CARD_HELP`, `pub fn at25`, `pub fn at26`, `pub const ROOT_LETTERS_HELP`, `pub const ROOT_LETTERS_NEEDED`, `pub fn parse_root_letters`, `pub const ROOT_LETTERS_VALUE` | `mr_codec::chain_text` | F-1 |

`kept_root_seats` and `kept_root_letters` are dead code at step F
(`#[allow(dead_code)]`, each naming its caller); sections N (AT22) and K
(AT28, AT29, the rehearsal line) call them and their rows pin them: N's
`fj2_at22_*`, K's `fj2_t21_*`. Step F cannot run those rows.

**Section C's texts F calls** (C writes them in parallel; F's worktree
held stubs of exactly these signatures, each text the spec's, not part
of the plan; the lead reconciles the names with C's "The interface"):
`chain_text::at87c(letter: u8, letters: &[u8]) -> String` (AT87c: `<L>`
`letter`, <list> `letters` ascending, joined as a list);
`chain_text::at26b(root_letters: &[u8], seats: &[u8]) -> String`
(AT26b: <list> as part 1b prints it, <seats> joined as a list, "none"
when empty); `chain_text::seat_map_kept_seat(k: usize, seat: u8, m:
u8, l: u8) -> String` (the kept-seat refusal: <k> `item`, @<i>
`seat`, <M> `given`, <L> `card`). Call sites: F21's `root_made`
(`at87c`), F22 (`at26b`), F21's `later_seat_map` (`seat_map_kept_seat`).

**What A, N and K meet at step F** (measured): an `--addendum-to` run
given `--root -` passes step 1 and the prelude and reads the root at
step 10, where T10 refuses RA with `--root -` ("mr: root 1 made seat @0
of set d2598dfe59bb59b9: …"): A's AT21 at step 7 must come first. RNR
and RBR (the new-root successors) already exit 0 at step F.

#### Rows homed here

| Row | Home | What makes it pass |
|---|---|---|
| `fj2_t25_root_without_first_card` | F | F5, F10 (T25 at step 1) |
| `fj2_t25_two_roots_text` | F | F1 (`at23`'s "roots 1 and 2"), F10 |
| `fj2_flag_root_first_card_needs_root` | F | F4 (`requires = "root"`) |
| `fj2_at24_help_text` | F | F1, F4 |
| `fj2_flag_root_letters_help` | F | F1, F4 |
| `fj2_flag_root_letters_required_with_new_root` | F | F5, F12 |
| `fj2_t10_old_root_on_sibling` | F | F7, F12 (T10) |
| `fj2_t10_own_keys_not_compared` | F | T20c as today (T10 compares no own key) |
| `fj2_t10_own_key_seat_letter_check` | F | `SeatMapDisagreesSeed` as today |
| `fj2_seat_map_later_card_accepted` | F | F2, F3, F21, F23 to F25, F28 to F31, F34, F35 |
| `fj2_seat_map_kept_seat_refused` | F | F21's `later_seat_map`, F29, F35 (C's `seat_map_kept_seat`) |
| `fj2_seat_map_hot_on_addendum` | F | F29 (`hot = None` on an addendum) |
| `fj2_at26_report_line` | N | F13, F14; its RBR leg is a new-root successor (measured: passes at step F already) |
| `fj2_root_letters_printed_back` | N | F22 (C's `at26b`); RBR (measured: passes at step F already) |
| `fj2_flag_root_letters_values` | A | F1, F4; its RBA leg is A's AT21 (measured: at F the run reads the root) |
| `fj2_root_letters_no_seat` | K | F21, F22 (AT87c: every AT87c leg passes at F, measured with the AT28 legs left out); its two AT28 legs are K's |

The lead may rehome `fj2_at26_report_line` and
`fj2_root_letters_printed_back` to F: both passed in this step's run.

#### The edits of step 3 (letter F)

#### Edit F1: `crates/mr-codec/src/chain_text.rs` (append)

````rust

// ---- fold J slice J2: flags (plan step F) ----------------------------------

/// "root 1" for one root, "roots 1 and 2" for several (spec §5e
/// *`--root-first-card`*: "with several roots, \"root `<n>`\" prints, in
/// both places, as \"roots\" followed by every root's number joined as a
/// list").
fn roots_named(roots: usize) -> String {
    if roots <= 1 {
        "root 1".to_owned()
    } else {
        let ns: Vec<usize> = (1..=roots).collect();
        format!("roots {}", crate::seeds::and_list(&ns))
    }
}

/// **AT23** (T25), usage, exit 2 (spec §5e *`--root-first-card`*): a `--root
/// -` run without `--root-first-card`; `roots` the number of `--root -`
/// given, `network` the run's network as `mr` prints it.
pub fn at23(roots: usize, network: &str) -> String {
    let r = roots_named(roots);
    format!(
        "`--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from {r} on {network} (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed {r} made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)"
    )
}

/// **AT24**, `--root-first-card`'s help, both forms (spec §5e
/// *`--root-first-card`*).
pub const ROOT_FIRST_CARD_HELP: &str = "Confirm that this `--root` run is the root's first card on this network, or a re-run at that card's sitting. A statement, not a check. Confirming it falsely gives every seed the root made before to the new set again: a departed or stolen holder's letter is then a key to the new set";

/// **AT25** (T10; spec §5e *T10*): root `root`'s child is the key of seat
/// `@seat` of `what` ("set `<set id>`", "md1 `<policy id prefix>`" or "key
/// record", as T5 fills it).
pub fn at25(root: usize, seat: u8, what: &str) -> String {
    format!(
        "root {root} made seat @{seat} of {what}: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root"
    )
}

/// **AT26** (spec §5e *`--root-first-card`*, "Printed back"): on stdout right
/// after root `root`'s line "root `<n>` has now made letters …".
pub fn at26(root: usize, network: &str) -> String {
    format!("root {root}: you attested this is its first card on {network}")
}

/// `--root-letters`' help, both forms (spec §5e *Root-made seats:
/// `--root-letters`*), its `\"` read as `"`.
pub const ROOT_LETTERS_HELP: &str = "The letters your set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill";

/// The usage refusal of `--supersedes` with `--root -` and no
/// `--root-letters`, exit 2 (spec §5e *Root-made seats: `--root-letters`*,
/// "Required with `--supersedes` and `--root -`").
pub const ROOT_LETTERS_NEEDED: &str = "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill";

/// `--root-letters`' value: letters B … P, comma-separated, either case, a
/// letter given twice counted once (spec §5e *Root-made seats:
/// `--root-letters`*); each letter 1 … 15 (B … P). Any other value is the
/// parser's refusal (usage, exit 2), its reason [`ROOT_LETTERS_VALUE`].
pub fn parse_root_letters(text: &str) -> Result<std::collections::BTreeSet<u8>, String> {
    let mut out = std::collections::BTreeSet::new();
    for item in text.split(',') {
        let mut cs = item.trim().chars();
        match (cs.next(), cs.next()) {
            (Some(c), None) if ('B'..='P').contains(&c.to_ascii_uppercase()) => {
                out.insert(c.to_ascii_uppercase() as u8 - b'A');
            }
            _ => return Err(ROOT_LETTERS_VALUE.to_owned()),
        }
    }
    Ok(out)
}

/// The reason `mr` prints after "invalid value for '--root-letters `<L,…>`'
/// at position `<k>` (not echoed): " (a new wording, plan step F "New
/// wordings").
pub const ROOT_LETTERS_VALUE: &str = "give root letters B to P, comma-separated";
````

#### Edit F2: `crates/mr-cli/src/create.rs` (replace)

````rust
    /// Make an addendum of the live base card given, its shapes from
    /// `--shapes` (required; spec §5d).
    #[arg(long = "addendum-to", value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false }, requires = "shapes", conflicts_with_all = ["supersedes", "round", "template", "template_preset", "root", "seat_map", "hot_child", "hot", "hot_on", "hot_record", "hot_key", "hot_parent_passphrase", "hot_parent_fp", "retire_child", "first_hot_child", "compromised", "bundle_card", "bundle_account", "horizon", "room"])]
    pub addendum_to: Option<String>,
    /// Make a successor of the live base card given: a carry-over
````

````rust
    /// Make an addendum of the live base card given, its shapes from
    /// `--shapes` (required; spec §5d).
    #[arg(long = "addendum-to", value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false }, requires = "shapes", conflicts_with_all = ["supersedes", "round", "template", "template_preset", "hot_child", "hot", "hot_on", "hot_record", "hot_key", "hot_parent_passphrase", "hot_parent_fp", "retire_child", "first_hot_child", "compromised", "bundle_card", "bundle_account", "horizon", "room"])]
    pub addendum_to: Option<String>,
    /// Make a successor of the live base card given: a carry-over
````

#### Edit F3: `crates/mr-cli/src/create.rs` (replace)

````rust
    /// Make a successor of the live base card given: a carry-over
    /// successor without `--room`, a room successor with it (spec §5d).
    #[arg(long, value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false }, conflicts_with_all = ["round", "hot", "hot_on", "root", "seat_map", "bundle_card", "bundle_account"])]
    pub supersedes: Option<String>,
    /// A seat the successor replaces, in card seats (repeatable; only with
````

````rust
    /// Make a successor of the live base card given: a carry-over
    /// successor without `--room`, a room successor with it (spec §5d).
    #[arg(long, value_name = "mr1", value_parser = crate::common::CardString { mr1_only: true, md1: false }, conflicts_with_all = ["round", "hot", "hot_on", "bundle_card", "bundle_account"])]
    pub supersedes: Option<String>,
    /// A seat the successor replaces, in card seats (repeatable; only with
````

#### Edit F4: `crates/mr-cli/src/create.rs` (replace)

````rust
    #[arg(long)]
    pub root_label_set_id: bool,
    /// Admit a delta that no slot uses (anchor-only epochs).
    #[arg(long)]
````

````rust
    #[arg(long)]
    pub root_label_set_id: bool,
    // AT24 (spec §5e *`--root-first-card`*), in both forms of help; without
    // `--root` the parser's missing-requirement text (deferred minor r1 M5).
    #[arg(long, requires = "root", help = mr_codec::chain_text::ROOT_FIRST_CARD_HELP)]
    pub root_first_card: bool,
    // Spec §5e *Root-made seats: `--root-letters`*: letters B … P, each once
    // (the parser's refusal for any other value); only on a later card (the
    // parser's missing-requirement text, deferred minor r1 M5).
    #[arg(long, value_name = "L,…", requires = "later_card", value_parser = mr_codec::chain_text::parse_root_letters, help = mr_codec::chain_text::ROOT_LETTERS_HELP)]
    pub root_letters: Option<std::collections::BTreeSet<u8>>,
    /// Admit a delta that no slot uses (anchor-only epochs).
    #[arg(long)]
````

#### Edit F5: `crates/mr-cli/src/create.rs` (replace)

````rust
    // (`--addendum-to` or `--supersedes`) checks the chain before today's
    // checks run on the new card (step 10).
    let chain = chainrun::prelude(a, network, r)?;
    run_mapped(a, None, chain, network, r)
````

````rust
    // (`--addendum-to` or `--supersedes`) checks the chain before today's
    // checks run on the new card (step 10).
    // Step 1's root checks (spec §5e *What `create` checks: the J2 steps*):
    // after the parser, before any card is read or any prompt.
    rootrun::step1(a, network, r)?;
    let chain = chainrun::prelude(a, network, r)?;
    run_mapped(a, None, chain, network, r)
````

#### Edit F6: `crates/mr-cli/src/create.rs` (replace)

````rust
        _ => Vec::new(),
    };
    // `--root` (spec §7 `create` *Root mode: order of the run*): the usage
    // checks (T16 and the flags), T2, then the report's first line.
    rootrun::usage(a, up.is_some())?;
    let root_mode = !a.root.is_empty();
    if root_mode {
        r.line(mr_codec::error::ROOT_MODE_FIRST_LINE);
    }
    let spec0 = specs.first();
    // The run's shape for the printed `mr current` lines (plan D9 (a)).
````

````rust
        _ => Vec::new(),
    };
    // `--root` (spec §7 `create` *Root mode: order of the run*): its usage
    // checks, T2 and the report's first line ran at step 1
    // (`rootrun::step1`, called by `run`).
    let root_mode = !a.root.is_empty();
    let spec0 = specs.first();
    // The run's shape for the printed `mr current` lines (plan D9 (a)).
````

#### Edit F7: `crates/mr-cli/src/create.rs` (replace)

````rust
            network,
        )?;
        if let Some(text) = deferred.no_keys.take() {
            return Err(Failure::fail(text));
````

````rust
            network,
        )?;
        // T10, right after the chain (spec §5e *T10*; §7 `create` *Root
        // mode: order of the run*), before the "has no key" refusal.
        rootrun::t10(&roots, &chainrun::chain_givens(&chain), &given)?;
        if let Some(text) = deferred.no_keys.take() {
            return Err(Failure::fail(text));
````

#### Edit F8: `crates/mr-cli/src/create.rs` (replace)

````rust
            &roles,
            &views,
        )?);
    }
````

````rust
            &roles,
            &views,
            network,
        )?);
    }
````

#### Edit F9: `crates/mr-cli/src/upgrade.rs` (replace)

````rust
            root: Vec::new(),
            root_label_set_id: false,
            epochs: self.epochs,
            delta_blocks: self.delta_blocks,
````

````rust
            root: Vec::new(),
            root_label_set_id: false,
            root_first_card: false,
            root_letters: None,
            epochs: self.epochs,
            delta_blocks: self.delta_blocks,
````

#### Edit F10: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
}

/// The usage checks of a `--root` run (spec §7 `create`; §5c *Root mode*,
/// T16), and T2: before any key or root is read. `upgrade` has no `--root`.
pub fn usage(a: &CreateArgs, upgrade: bool) -> Result<(), Failure> {
    if upgrade {
        return Ok(());
    }
    for (k, v) in a.root.iter().enumerate() {
````

````rust
}

/// Step 1 of *What `create` checks* for the root flags (spec §5e *What
/// `create` checks: the J2 steps*, step 1), after the parser and before any
/// card is read or any prompt: without `--addendum-to`, T25 (AT23) when
/// `--root` is given without `--root-first-card`; the `--root` value, the
/// root passphrase on the command line and `--root-label-set-id` without
/// `--root` (every run); without `--addendum-to`, T16; the `--root-letters`
/// refusal (`--supersedes` and `--root` without `--root-letters`); without
/// `--addendum-to`, T2; then, in a `--root` run without `--addendum-to`, the
/// report's first line. An `--addendum-to` run given `--root` fires none of
/// T25, T16 and T2 (spec §5e *Roots on a later card*: AT21 refuses it at
/// step 7). `upgrade` has no `--root` and does not call this.
pub fn step1(
    a: &CreateArgs,
    network: Network,
    r: &mut crate::common::Report,
) -> Result<(), Failure> {
    let first = a.addendum_to.is_none() && !a.root.is_empty();
    if first && !a.root_first_card {
        return Err(Failure::usage(mr_codec::chain_text::at23(
            a.root.len(),
            &network.to_string(),
        )));
    }
    for (k, v) in a.root.iter().enumerate() {
````

#### Edit F11: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
        ));
    }
    if a.root.is_empty() {
        return Ok(());
    }
````

````rust
        ));
    }
    if !first {
        return Ok(());
    }
````

#### Edit F12: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
        ));
    }
    if a.no_fingerprints {
        return Err(Failure::fail(text::T2_NO_FINGERPRINTS));
    }
    Ok(())
````

````rust
        ));
    }
    if a.supersedes.is_some() && a.root_letters.is_none() {
        return Err(Failure::usage(mr_codec::chain_text::ROOT_LETTERS_NEEDED));
    }
    if a.no_fingerprints {
        return Err(Failure::fail(text::T2_NO_FINGERPRINTS));
    }
    r.line(text::ROOT_MODE_FIRST_LINE);
    Ok(())
}

/// T10 (spec §5e *T10, a root's children on the cards given*; AT25): a root
/// any of whose children's master fingerprints is one a card given declares
/// for a seat (its Fingerprints TLV's entry; none and `00000000` compare
/// nothing), or one a `--sibling-keys` key identified with a seat carries.
/// `cards` in the order of the run: the `--addendum-to` or `--supersedes`
/// card, each `--card`, then `given`'s `--sibling` cards, then its
/// `--bundle-card` cards, seats ascending; then each `--sibling-keys` key, in
/// the order given. The run's own `--keys`, `--seeds` and hot inputs are never
/// compared. Run right after the chain (the children are known).
pub fn t10(roots: &[RootRun], chain: &[&Given], given: &[Given]) -> Result<(), Failure> {
    use super::sibling::real;
    let cards: Vec<&Given> = chain
        .iter()
        .copied()
        .chain(given.iter().filter(|g| g.flag == "--sibling"))
        .chain(given.iter().filter(|g| g.flag == "--bundle-card"))
        .collect();
    let made_by = |f: Fingerprint| {
        roots
            .iter()
            .find(|r| r.children.iter().any(|c| c.seed.master_fingerprint() == f))
    };
    for g in &cards {
        for (i, f) in g.fps.iter().enumerate() {
            if let Some(r) = real(*f).and_then(made_by) {
                return Err(Failure::fail(mr_codec::chain_text::at25(
                    r.n,
                    u8::try_from(i).unwrap_or(u8::MAX),
                    &g.name,
                )));
            }
        }
    }
    // The `--sibling-keys` keys, in the order given: a key binds to the card
    // before it (`given` is in command-line order), and within one card
    // `key_order` is the key's position among that card's values.
    for g in given {
        let mut keyed: Vec<(usize, usize, Fingerprint)> = g
            .key_fps
            .iter()
            .enumerate()
            .filter_map(|(i, f)| Some((g.key_order.get(i).copied().flatten()?, i, real(*f)?)))
            .collect();
        keyed.sort_unstable();
        for (_, i, f) in keyed {
            if let Some(r) = made_by(f) {
                return Err(Failure::fail(mr_codec::chain_text::at25(
                    r.n,
                    u8::try_from(i).unwrap_or(u8::MAX),
                    "key record",
                )));
            }
        }
    }
    Ok(())
````

#### Edit F13: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
    roles: &[RoleDecl],
    shapes: &[ShapeView],
) -> Result<Vec<String>, Failure> {
    // The seats lines: one block, immediately before the first "on no
````

````rust
    roles: &[RoleDecl],
    shapes: &[ShapeView],
    network: Network,
) -> Result<Vec<String>, Failure> {
    // The seats lines: one block, immediately before the first "on no
````

#### Edit F14: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
            and_list(&ls.iter().map(|l| letter_char(*l)).collect::<Vec<_>>())
        ));
    }
    Ok(out)
````

````rust
            and_list(&ls.iter().map(|l| letter_char(*l)).collect::<Vec<_>>())
        ));
        // AT26 (spec §5e *`--root-first-card`*, "Printed back").
        out.push(mr_codec::chain_text::at26(r.n, &network.to_string()));
    }
    Ok(out)
````

#### Edit F15: `crates/mr-cli/src/create/sibling.rs` (replace)

````rust
    /// key, when it carries one (`00000000` is none).
    pub key_fps: Vec<Option<Fingerprint>>,
    /// Its bundle entry (kind 0 or 1).
    pub entry: BundleEntry,
````

````rust
    /// key, when it carries one (`00000000` is none).
    pub key_fps: Vec<Option<Fingerprint>>,
    /// Each seat's identified `--sibling-keys` key's position among this
    /// card's values, from 0 (T10's order, spec §5e *T10*).
    pub key_order: Vec<Option<usize>>,
    /// Its bundle entry (kind 0 or 1).
    pub entry: BundleEntry,
````

#### Edit F16: `crates/mr-cli/src/create/sibling.rs` (replace)

````rust
    /// `--sibling-keys` record once seating has bound it to a seat").
    fps: Vec<Option<Fingerprint>>,
}

````

````rust
    /// `--sibling-keys` record once seating has bound it to a seat").
    fps: Vec<Option<Fingerprint>>,
    /// The position of the key identified with seat j among the card's
    /// values, from 0.
    order: Vec<Option<usize>>,
}

````

#### Edit F17: `crates/mr-cli/src/create/sibling.rs` (replace)

````rust
        })
        .collect();
    Ok(Seated {
        placed: out,
````

````rust
        })
        .collect();
    let order = (0..n)
        .map(|j| {
            let x = out[j].filter(|_| identified[j])?;
            ks.inputs.iter().position(|k| same_key(&k.xpub, &x))
        })
        .collect();
    Ok(Seated {
        placed: out,
````

#### Edit F18: `crates/mr-cli/src/create/sibling.rs` (replace)

````rust
        identified,
        fps,
    })
}
````

````rust
        identified,
        fps,
        order,
    })
}
````

#### Edit F19: `crates/mr-cli/src/create/sibling.rs` (replace)

````rust
            identified: vec![false; n],
            fps: vec![None; n],
        }
    } else {
````

````rust
            identified: vec![false; n],
            fps: vec![None; n],
            order: vec![None; n],
        }
    } else {
````

#### Edit F20: `crates/mr-cli/src/create/sibling.rs` (replace)

````rust
        tlv,
        key_fps: seated.fps,
        entry,
        md1,
````

````rust
        tlv,
        key_fps: seated.fps,
        key_order: seated.order,
        entry,
        md1,
````

#### Edit F21: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    /// predecessor has no hot entry).
    pub hot: Option<ChainHot>,
}

````

````rust
    /// predecessor has no hot entry).
    pub hot: Option<ChainHot>,
    /// The run's `--root-letters` and the root-made seats (spec §5e
    /// *Root-made seats*), decided at step 6.
    pub root_made: RootMade,
}

/// The run's `--root-letters` and the root-made card seats of the live chain
/// (spec §5e *Root-made seats: `--root-letters`*), decided at step 6 of
/// *What `create` checks* (after AT87c).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct RootMade {
    /// `--root-letters`, each letter once (1 … 15, B … P); `None` when the
    /// run was not given it.
    pub letters: Option<BTreeSet<u8>>,
    /// The root-made card seats: each card seat of the live chain (the live
    /// base card and each live addendum given) whose letter there is in
    /// `letters`, and the hot seat `@<h>` of the live base card when its
    /// parent's letter `<P>` is in `letters` and fills a live seat other than
    /// `@<h>`. Empty without `--root-letters`.
    pub seats: BTreeSet<u8>,
}

/// Step 6's root-made seats (spec §5e *Root-made seats*): AT87c for the
/// lowest letter of `letters` that no seat of any chain card given has
/// (`all`, retired cards included; never a `--sibling`, never the new
/// card's seats), its list every letter a seat of those cards has; then the
/// root-made seats of the live chain.
fn root_made(
    letters: Option<&BTreeSet<u8>>,
    all: &[Card],
    chain: &Chain,
) -> Result<RootMade, Failure> {
    let Some(letters) = letters else {
        return Ok(RootMade::default());
    };
    let on_cards: BTreeSet<u8> = all
        .iter()
        .flat_map(|c| c.seat_letters.iter().copied())
        .collect();
    if let Some(&l) = letters.iter().find(|l| !on_cards.contains(l)) {
        return Err(Failure::fail(chain_text::at87c(
            l,
            &on_cards.iter().copied().collect::<Vec<u8>>(),
        )));
    }
    let live: Vec<usize> = (0..all.len())
        .filter(|&i| !chain.is_retired(i) && chain.dup_of(i).is_none())
        .collect();
    let mut seats: BTreeSet<u8> = BTreeSet::new();
    for &c in &live {
        for (i, l) in all[c].seat_letters.iter().enumerate() {
            if letters.contains(l) {
                seats.insert(u8::try_from(i).unwrap_or(u8::MAX));
            }
        }
    }
    if let Some((h, parent, _, _)) = hot_of(&all[0]) {
        let p_fills = live.iter().any(|&c| {
            all[c]
                .seat_letters
                .iter()
                .enumerate()
                .any(|(i, l)| usize::from(h) != i && *l == parent)
        });
        if letters.contains(&parent) && p_fills {
            seats.insert(h);
        }
    }
    Ok(RootMade {
        letters: Some(letters.clone()),
        seats,
    })
}

/// AT22's `<kept seats>` (spec §5e *AT22*: "those of them the successor keeps
/// (on its shapes or below its highest card seat, and not in `--replace`, or
/// in `--replace` as a privacy replacement, or, for `@<h>`, whose `@<p>` keeps
/// its seed)"), which AT28, AT29 and the successor's rehearsal line count too
/// (`@<h>` aside, their callers' rule). `root_made` the root-made seats; `m`
/// the new card's seat count and `used` the seats its shapes use;
/// `seed_replaced` the `--replace` seats but `@<h>` whose letter on the new
/// card is not their old one; `replace` every `--replace` seat on the new
/// card; `hot` the successor's hot seat `@<h>` and its parent's seat `@<p>`.
/// A seat on the new card is kept unless it is seed-replaced; `@<h>` is kept
/// unless it is in `--replace` with `@<p>` seed-replaced (spec §5e *A new
/// root at a successor*: "for `@<h>`, in `--replace` with `@<p>` a seed
/// replacement"). Ascending.
#[allow(dead_code)] // AT22 (N), AT28, AT29 and the rehearsal line (K) call it
pub(crate) fn kept_root_seats(
    root_made: &BTreeSet<u8>,
    m: u8,
    used: &BTreeSet<u8>,
    seed_replaced: &BTreeSet<u8>,
    replace: &BTreeSet<u8>,
    hot: Option<(u8, Option<u8>)>,
) -> BTreeSet<u8> {
    let top = used.iter().copied().max();
    root_made
        .iter()
        .copied()
        .filter(|&i| i < m && (used.contains(&i) || top.is_some_and(|t| i < t)))
        .filter(|&i| match hot {
            Some((h, p)) if h == i => {
                !replace.contains(&h) || !p.is_some_and(|p| seed_replaced.contains(&p))
            }
            _ => !seed_replaced.contains(&i),
        })
        .collect()
}

/// AT28's `<kept root letters>` (spec §5e *The move check T21 on a later
/// card*): every letter of `--root-letters` that a seat of the new card has
/// (`card_letters`, the new card's seat letters), each once, ascending.
#[allow(dead_code)] // AT28 and the rehearsal line (K) call it
pub(crate) fn kept_root_letters(root_letters: &BTreeSet<u8>, card_letters: &[u8]) -> BTreeSet<u8> {
    card_letters
        .iter()
        .copied()
        .filter(|l| root_letters.contains(l))
        .collect()
}

/// `--seat-map` on a later card (spec §5e *`--seat-map` on a later card*),
/// at step 8 before any letter is read from `--seeds` or `--word1`: today's
/// reading of the map (one item per card seat of the new card, `m` of them;
/// `hot` only at `hot`, the successor's hot seat when its shapes use it, an
/// addendum having none: usage), then the kept-seat refusal: an item at a seat
/// `kept` gives a letter (a seat the cards given give a letter on the live
/// chain and this run does not replace) must be that letter. The letter items
/// at every other seat, by seat: a letter source beside `--seeds` and
/// `--word1`.
fn later_seat_map(
    a: &CreateArgs,
    m: u8,
    hot: Option<u8>,
    kept: &[Option<u8>],
) -> Result<BTreeMap<u8, u8>, Failure> {
    let Some(text) = a.seat_map.as_deref() else {
        return Ok(BTreeMap::new());
    };
    let map = super::seat_map(text, usize::from(m), hot)?;
    let mut out = BTreeMap::new();
    for (k, &item) in map.iter().enumerate() {
        let i = u8::try_from(k).unwrap_or(u8::MAX);
        if item == super::HOT_LETTER {
            continue;
        }
        match kept.get(k).copied().flatten() {
            Some(l) if l != item => {
                return Err(Failure::fail(chain_text::seat_map_kept_seat(
                    k + 1,
                    i,
                    item,
                    l,
                )));
            }
            Some(_) => {}
            None => {
                out.insert(i, item);
            }
        }
    }
    Ok(out)
}

````

#### Edit F22: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
        ));
    }
    if flag == "--supersedes" {
        return successor(a, network, r, cards, all, chain, given);
    }
    addendum(a, network, r, cards, all, chain, given)
}

/// What a run's `--word1` values and `--seeds` give (spec §5d step 8).
struct RunLetters {
    /// `--word1 @i=WORD`: the card seat's letter.
    by_word1: BTreeMap<u8, u8>,
````

````rust
        ));
    }
    // Step 6, after the chain-wide checks (spec §5e *What `create` checks:
    // the J2 steps*): AT87c, then AT26b on a `--supersedes` run given
    // `--root -`, before any prompt.
    let root_made = root_made(a.root_letters.as_ref(), &all, &chain)?;
    if let (Some(ls), true) = (
        &root_made.letters,
        flag == "--supersedes" && !a.root.is_empty(),
    ) {
        r.line(chain_text::at26b(
            &ls.iter().copied().collect::<Vec<u8>>(),
            &root_made.seats.iter().copied().collect::<Vec<u8>>(),
        ));
    }
    if flag == "--supersedes" {
        return successor(a, network, r, cards, all, chain, given, root_made);
    }
    addendum(a, network, r, cards, all, chain, given, root_made)
}

/// What a run's `--seat-map`, `--word1` values and `--seeds` give (spec §5d
/// step 8; §5e *`--seat-map` on a later card*).
struct RunLetters {
    /// `--seat-map`'s letter items at the seats the run changes
    /// ([`later_seat_map`]).
    by_map: BTreeMap<u8, u8>,
    /// `--word1 @i=WORD`: the card seat's letter.
    by_word1: BTreeMap<u8, u8>,
````

#### Edit F23: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust

impl RunLetters {
    fn read(a: &CreateArgs, seed_set: &Option<SeedSet>) -> Result<RunLetters, Failure> {
        let mut by_word1: BTreeMap<u8, u8> = BTreeMap::new();
        let mut all: BTreeSet<u8> = BTreeSet::new();
````

````rust

impl RunLetters {
    fn read(
        a: &CreateArgs,
        seed_set: &Option<SeedSet>,
        by_map: BTreeMap<u8, u8>,
    ) -> Result<RunLetters, Failure> {
        let mut by_word1: BTreeMap<u8, u8> = BTreeMap::new();
        let mut all: BTreeSet<u8> = BTreeSet::new();
````

#### Edit F24: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
            }
        }
        Ok(RunLetters { by_word1, all })
    }

    /// Card seat `i`'s letter as the run gives it: its `--word1`, else the
    /// seed in `--seeds` that derives the seat's key.
    fn of_seat(
        &self,
````

````rust
            }
        }
        Ok(RunLetters {
            by_map,
            by_word1,
            all,
        })
    }

    /// Card seat `i`'s letter as the run gives it: its `--seat-map` item,
    /// else its `--word1`, else the seed in `--seeds` that derives the seat's
    /// key (step 10 holds the others to the map's letter, as today).
    fn of_seat(
        &self,
````

#### Edit F25: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
        network: Network,
    ) -> Option<u8> {
        if let Some(l) = self.by_word1.get(&i) {
            return Some(*l);
````

````rust
        network: Network,
    ) -> Option<u8> {
        if let Some(l) = self.by_map.get(&i) {
            return Some(*l);
        }
        if let Some(l) = self.by_word1.get(&i) {
            return Some(*l);
````

#### Edit F26: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust

/// Steps 7 to 9 of an addendum run (spec §5d).
fn addendum(
    a: &CreateArgs,
````

````rust

/// Steps 7 to 9 of an addendum run (spec §5d).
#[allow(clippy::too_many_arguments)]
fn addendum(
    a: &CreateArgs,
````

#### Edit F27: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    chain: Chain,
    given: Vec<Given>,
) -> Result<Option<ChainRun>, Failure> {
    let base = &all[0];
````

````rust
    chain: Chain,
    given: Vec<Given>,
    root_made: RootMade,
) -> Result<Option<ChainRun>, Failure> {
    let base = &all[0];
````

#### Edit F28: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
        return Err(Failure::fail(chain_text::at18_slots(need, chain.room())));
    }
    // Step 8: the keys and seeds, once; the new seats; fresh letters.
    let keys = if fingerprints {
        a.keys.read_typed(r)?
    } else {
        a.keys.read_no_fingerprints(true, r)?
    };
    let seed_set = seedrun::read(a, r)?;
    let mappings: Vec<Vec<u8>> = specs
        .iter()
````

````rust
        return Err(Failure::fail(chain_text::at18_slots(need, chain.room())));
    }
    // Step 8: the new seats and the kept letters; the `--seat-map` kept-seat
    // refusal (spec §5e); the keys and seeds, once; fresh letters.
    let mappings: Vec<Vec<u8>> = specs
        .iter()
````

#### Edit F29: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    let n_new = m.saturating_sub(next_seat);
    let new_seats: Vec<u8> = (next_seat..m).collect();
    // The letters the run gives: `--word1` and the seeds.
    let letters = RunLetters::read(a, &seed_set)?;
    let run_letters = &letters.all;
    let seat_letter = |i: u8| letters.of_seat(i, &keys, &seed_set, network);
````

````rust
    let n_new = m.saturating_sub(next_seat);
    let new_seats: Vec<u8> = (next_seat..m).collect();
    let kept_letters: Vec<Option<u8>> = (0..m)
        .map(|i| {
            if i < next_seat {
                live.iter()
                    .find_map(|&c| all[c].seat_letters.get(usize::from(i)).copied())
            } else {
                None
            }
        })
        .collect();
    // An addendum has no hot seat of its own: `hot` is today's refusal.
    let by_map = later_seat_map(a, m, None, &kept_letters)?;
    let keys = if fingerprints {
        a.keys.read_typed(r)?
    } else {
        a.keys.read_no_fingerprints(true, r)?
    };
    let seed_set = seedrun::read(a, r)?;
    // The new seats' `--seat-map` letters stand in the seat map step 10
    // reads, so `--word1` and the seeds are held to them as today.
    let new_letters: BTreeMap<u8, u8> = by_map.clone();
    // The letters the run gives: `--seat-map`, `--word1` and the seeds.
    let letters = RunLetters::read(a, &seed_set, by_map)?;
    let run_letters = &letters.all;
    let seat_letter = |i: u8| letters.of_seat(i, &keys, &seed_set, network);
````

#### Edit F30: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    // Step 9 (hot): none on an addendum.
    // Fill `ChainRun` (A-3).
    let kept_letters: Vec<Option<u8>> = (0..m)
        .map(|i| {
            if i < next_seat {
                live.iter()
                    .find_map(|&c| all[c].seat_letters.get(usize::from(i)).copied())
            } else {
                None
            }
        })
        .collect();
    let rounds: BTreeMap<u8, u32> = (0..m)
        .map(|i| {
````

````rust
    // Step 9 (hot): none on an addendum.
    // Fill `ChainRun` (A-3).
    let rounds: BTreeMap<u8, u32> = (0..m)
        .map(|i| {
````

#### Edit F31: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
        pubkeys,
        seat_lines: Vec::new(),
        new_letters: BTreeMap::new(),
        privacy: BTreeMap::new(),
        hot: None,
    }))
}
````

````rust
        pubkeys,
        seat_lines: Vec::new(),
        new_letters,
        privacy: BTreeMap::new(),
        hot: None,
        root_made,
    }))
}
````

#### Edit F32: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust

/// Steps 7 to 9 of a successor run (spec §5d; plan step S).
fn successor(
    a: &CreateArgs,
````

````rust

/// Steps 7 to 9 of a successor run (spec §5d; plan step S).
#[allow(clippy::too_many_arguments)]
fn successor(
    a: &CreateArgs,
````

#### Edit F33: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    chain: Chain,
    given: Vec<Given>,
) -> Result<Option<ChainRun>, Failure> {
    let kind = if a.room.is_some() {
````

````rust
    chain: Chain,
    given: Vec<Given>,
    root_made: RootMade,
) -> Result<Option<ChainRun>, Failure> {
    let kind = if a.room.is_some() {
````

#### Edit F34: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
        })
        .collect();
    // Step 8: the keys and seeds, once; AT76, AT88; fresh letters.
    let keys = if fingerprints {
        a.keys.read_typed(r)?
    } else {
        a.keys.read_no_fingerprints(true, r)?
    };
    let seed_set = seedrun::read(a, r)?;
    let letters = RunLetters::read(a, &seed_set)?;
    let seat_letter = |i: u8| letters.of_seat(i, &keys, &seed_set, network);
    let kept_letters: Vec<Option<u8>> = (0..m)
        .map(|i| {
````

````rust
        })
        .collect();
    // Step 8: the kept letters; the `--seat-map` kept-seat refusal (spec
    // §5e); the keys and seeds, once; AT76, AT88; fresh letters.
    let kept_letters: Vec<Option<u8>> = (0..m)
        .map(|i| {
````

#### Edit F35: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    let pred_hot = hot_of(base);
    let hot_h = pred_hot.map(|x| x.0);
    let mut at76_lines: Vec<String> = Vec::new();
    for &i in changed.iter().filter(|&&i| Some(i) != hot_h) {
````

````rust
    let pred_hot = hot_of(base);
    let hot_h = pred_hot.map(|x| x.0);
    // `hot` is taken at `@<h>` when the successor's shapes use it (spec §5e
    // *`--seat-map` on a later card*).
    let map_hot = hot_h.filter(|h| *h < m && (kind != Kind::Room || used.contains(h)));
    let by_map = later_seat_map(a, m, map_hot, &kept_letters)?;
    let keys = if fingerprints {
        a.keys.read_typed(r)?
    } else {
        a.keys.read_no_fingerprints(true, r)?
    };
    let seed_set = seedrun::read(a, r)?;
    let letters = RunLetters::read(a, &seed_set, by_map)?;
    let seat_letter = |i: u8| letters.of_seat(i, &keys, &seed_set, network);
    let mut at76_lines: Vec<String> = Vec::new();
    for &i in changed.iter().filter(|&&i| Some(i) != hot_h) {
````

#### Edit F36: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    ) = (hot_h, &hot)
    {
        new_letters.insert(h, super::HOT_LETTER);
    }
    let keyed = keyed_seats(&all, &live, &rounds, chain_m.min(m), network)?;
````

````rust
    ) = (hot_h, &hot)
    {
        new_letters.insert(
            h,
            letters.by_map.get(&h).copied().unwrap_or(super::HOT_LETTER),
        );
    }
    let keyed = keyed_seats(&all, &live, &rounds, chain_m.min(m), network)?;
````

#### Edit F37: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
        privacy,
        hot,
    }))
}
````

````rust
        privacy,
        hot,
        root_made,
    }))
}
````

#### Edit F38: `crates/mr-cli/tests/root_fixtures/mod.rs` (replace)

````rust
            for _ in &self.roots {
                a.extend(["--root".to_owned(), "-".to_owned()]);
            }
        }
````

````rust
            for _ in &self.roots {
                a.extend(["--root".to_owned(), "-".to_owned()]);
            }
            // T25 (spec §5e *`--root-first-card`*; Build impact (17)): every
            // journey is its roots' first card.
            if !self.roots.is_empty() {
                a.push("--root-first-card".to_owned());
            }
        }
````

#### Edit F39: `crates/mr-cli/tests/fi6_create_root.rs` (replace)

````rust
#[test]
fn fi_create_root_order_of_the_run() {
    // Spec §7 `create` *Root mode: order of the run*: usage checks (T14,
    // T16); keys read; seeds; per root its lines, the root-form refusal, T4,
    // T4m, the published tail, its passphrase prompts (T7); T5; the mask
    // checks (disjoint masks, T11m, T6, a `--seeds` letter in a mask); the
    // chain; the "has no key" refusal; T20r per root, else T20c; the letter
    // checks; the hot search and the rest.
    let net = "main";
    // T16 (usage) before the keys: no map, no keys.
    let j = root_fixtures::j1();
````

````rust
#[test]
fn fi_create_root_order_of_the_run() {
    // Spec §7 `create` *Root mode: order of the run* (fold J slice J2's
    // wording): usage checks (T25, §5e; then T14, T16); keys read; seeds; per
    // root its lines, the root-form refusal, T4, T4m, the published tail, its
    // passphrase prompts (T7); T5; the mask checks (disjoint masks, T11m, T6,
    // a `--seeds` letter in a mask); the chain; T10; the "has no key"
    // refusal; T20r per root, else T20c; the letter checks; the hot search
    // and the rest.
    let net = "main";
    // T25 (AT23, usage) before T16: no `--root-first-card` and no map.
    let j = root_fixtures::j1();
    let a: Vec<String> = without(&j.create_args(net, true), "--seat-map")
        .into_iter()
        .filter(|x| x != "--root-first-card")
        .collect();
    let o = run_with_stdin(&a, &j.stdin(&[""]));
    code(&o, 2);
    contains(
        &o,
        "err",
        "mr: `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root 1 on main (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root 1 made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)",
    );
    lacks(&o, "err", T16);
    // T16 (usage) before the keys: no map, no keys.
    let j = root_fixtures::j1();
````

#### Edit F40: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````rust
        return true;
    }
    // AT11: "seat @<i> (letter <L>): sits in shape <k>", "… sits in shapes
    // <list>", "… sits in no shape of this card".
````

````rust
        return true;
    }
    // Fold J slice J2 (plan step F, Build impact (17)): AT26, "root <n>: you
    // attested this is its first card on <network>", after each root's
    // "has now made letters" line.
    if let Some((n, net)) = t
        .strip_prefix("root ")
        .and_then(|r| r.split_once(": you attested this is its first card on "))
    {
        return !n.is_empty()
            && n.bytes().all(|b| b.is_ascii_digit())
            && ["main", "testnet", "signet", "regtest"].contains(&net);
    }
    // AT11: "seat @<i> (letter <L>): sits in shape <k>", "… sits in shapes
    // <list>", "… sits in no shape of this card".
````

#### Edit F41: `crates/mr-cli/tests/fj1_succ.rs` (replace)

````rust
    let r = create(&r_args(&np, &["--no-fingerprints"]));
    assert!(!has_fingerprints(&r));
}

#[test]
fn fj1_later_card_root_and_seat_map_usage() {
    let n = n();
    for extra in [&["--root", "-"][..], &["--seat-map", "B,C,F,G"]] {
        clap_conflict(&create_output(&a_args(&n, extra)));
        clap_conflict(&create_output(&s_cmd(&n, extra)));
    }
}

````

````rust
    let r = create(&r_args(&np, &["--no-fingerprints"]));
    assert!(!has_fingerprints(&r));
}

````

#### Edit F42: `crates/mr-cli/tests/m12_fold_e45.rs` (replace)

````rust
        // parser checked it, so never reached on a parsed line.
        ("create/hotrun.rs", "{}: {why}"),
        // Fold I FI-6 (spec §7 `create` *Shapes and root mode*; §5c *Root
        // mode*): `--root`'s value, `--root-label-set-id` without `--root -`,
````

````rust
        // parser checked it, so never reached on a parsed line.
        ("create/hotrun.rs", "{}: {why}"),
        // Fold J slice J2 (spec §5e *What `create` checks: the J2 steps*,
        // step 1): T25 (AT23, `mr_codec::chain_text::at23`), found by the
        // first literal after it (the `--root` value test's "-").
        ("create/rootrun.rs", "-"),
        // Fold I FI-6 (spec §7 `create` *Shapes and root mode*; §5c *Root
        // mode*): `--root`'s value, `--root-label-set-id` without `--root -`,
````

#### Edit F43: `crates/mr-cli/tests/m12_fold_e45.rs` (replace)

````rust
            "a `--root` run takes `--seat-map` with every cold seat's letter (`hot` for the hot seat: `create` prints the letter the search took)",
        ),
        ("keys.rs", "{what}: a binding is `@i=KEY`"),
        ("keys.rs", "{what}: `@i` takes a seat number"),
````

````rust
            "a `--root` run takes `--seat-map` with every cold seat's letter (`hot` for the hot seat: `create` prints the letter the search took)",
        ),
        // Fold J slice J2 (spec §5e *Root-made seats: `--root-letters`*):
        // `--supersedes` with `--root -` and no `--root-letters`
        // (`mr_codec::chain_text::ROOT_LETTERS_NEEDED`), found by the first
        // literal after it (T10's "--sibling").
        ("create/rootrun.rs", "--sibling"),
        ("keys.rs", "{what}: a binding is `@i=KEY`"),
        ("keys.rs", "{what}: `@i` takes a seat number"),
````

#### Step 3's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step F
```

Expected: `plan-edits: applied 43 edit(s) of step F to 11 file(s)`.
Then run:

```sh
cargo build --locked --all-targets > target/gate/F-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/F-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/F-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/F-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/F.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/F.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
S=F; python3 - "$S" target/gate/F.log <<'PY'
import re, sys
order = "CFANKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j2.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(f[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit
0`, `doctest exit 0`, `nextest exit 100` (rows homed at A, N and K
fail), `trace-quote exit 0`, and the script's last line `step-ok`:
every row homed at C or F passes, every other test passes, and only
rows homed later fail. Measured by this
section's author on `c0716e04` with only this section's blocks and
section C's three texts as stubs (C's other edits absent): `3953 tests
run: 3951 passed, 2 failed, 34 skipped`, the two failures
`fj2_flag_root_letters_values` (home A) and `fj2_root_letters_no_seat`
(home K). Any `step-FAIL`: fix this step's code; a failure this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates design
git status --short | grep -vE '^(A|M|D)  (crates|design)/'; echo "unexpected: $?"
git commit -m "GREEN F: fold J slice J2, flags, step 1, T10, AT26, root-made seats, --seat-map on later cards" -m "Plan design/PLAN_build_fold-j2.md step 3. $(grep -E '^ +Summary' target/gate/F.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of
your system reminder with `-m`).

#### Stop questions

- An F block that does not apply after step C's edits (`plan-edits`
  names the block): stop and ask; never re-anchor it.
- `chain_text` after step C has no function of the name or signature F
  calls (`at87c`, `at26b`, `seat_map_kept_seat`, *The interface*): stop and
  ask (the lead reconciles the names; never write a second copy of a
  text).
- A test that runs `create --root -` fails at this step with T25 (AT23)
  and is not `Journey::create_args`'s or `fj2_common::first_card`'s:
  stop and ask (the author's measured suite has none).
- `fj1_first_card_outputs_gain_only_j1_lines` fails on a line other
  than AT26's: stop and ask (section C's kit-line change (12) is the
  likely cause; see *Not covered*).
- `m12_fold_usage_error_closed_list` reports another literal after a
  new site than `"-"` (T25) or `"--sibling"` (the `--root-letters`
  refusal): a later edit moved the next literal; stop and ask.

#### Author choices

- T25 (AT23), the `--root-letters` refusal and T2 live in
  `rootrun::step1`, called from `create::run` (a placement).
- The texts' section and names in `chain_text.rs` (F-1), the value name
  `<L,…>` of `--root-letters`.
- `RootMade`'s computation is a private `chainrun::root_made`; the
  seat-map reading a private `chainrun::later_seat_map`.
- The J1 guard is re-pinned by allowing exactly AT26's line in its
  `j1_line` (F40), rather than by a second base capture.
- The deleted J1 row (F41) is deleted, not rewritten: its two legs are
  TRACE's `fj2_flag_root_with_later_card` and `fj2_seat_map_*` rows.

#### Candidate J2-PLAN-OPEN questions

- **Q-F1. `--root-letters`' items: whitespace and empty items** (spec
  §5e *Root-made seats: `--root-letters`*, L22153-22156: "letters B … P,
  comma-separated, either case; a letter given twice counts once; the
  argument parser refuses any other value"). The sentence does not say
  whether ` b , d` (spaces inside one quoted value) or `B,,D` / `B,` (an
  empty item) are such values. Options: **(A)** trim each item's
  whitespace, refuse an empty item (`B,` typed as `--root-letters B, D`
  splits into two arguments and is refused, never read as `B` with `D`
  becoming the template); **(B)** read items as `--seat-map` does today
  (trimmed, empty items skipped: `B,` is `B`); **(C)** no trimming, no
  empty items. Recommendation **A**: B silently takes `--root-letters
  B, D` as letters `B` and then refuses `D` as an unexpected template
  argument, or, with a template, as one; A refuses it at the parser with
  the flag named. Consequence: under A, `"b, d"` is B and D, and any
  empty item is exit 2. Rows: none pins it (`fj2_flag_root_letters_values`
  uses `A`, `B,Q`, `b,d,d`, `b,b`). **Built as A** (F1's
  `parse_root_letters`).

No other point of this step needed a choice beyond the spec and the
owner's rulings; the decided deferred minors are below, each with the
spec sentence that decides it.

#### Deferred minors

Lines owned by "the J2 build" or "the J2 plan" that fall in section F:

| Item | Disposition |
|---|---|
| r1 M4 (AT23's parenthesis omits `--root-letters`) | Stays Minor (a spec text). Measured: the parenthesis's flags pass the parser (no conflict among `--supersedes`, `--root`, `--root-first-card`, `--replace`); on RN, `--supersedes RN --no-other-addenda --root - --root-first-card --replace @0` stops at T16 (exit 2), and with `--seat-map E,D` at the `--root-letters` refusal (exit 2, naming the flag): fails closed. |
| r1 M5 ("argument parser conflict" where clap reports a missing requirement) | **Decided** (F4): `requires`; clap's missing-requirement text pinned by `fj2_flag_root_first_card_needs_root` and `fj2_flag_root_letters_values` (E200). |
| r1 M10 (AT26b's "every other seat is an ordinary seed" beside a new root's added seats) | Stays Minor (spec text; RBR prints it beside @3, the new root's child F). |
| r2 M3 (T10's reachable case) | **Decided** within the spec: T10 runs over every card the spec lists, chain cards included; its reachable case is a first card given the old set as `--sibling` (`fj2_t10_old_root_on_sibling`); measured: at step F an addendum given `--root -` also reaches it (until step A's AT21). |
| r2 M5 / r3 M10 (`--seat-map` at `@<h>` on a successor) | **Decided** within the spec (L22298: "The item at the hot seat follows today's rule"): a letter at a kept `@<h>` meets the kept-seat refusal unless it is the hot child's letter; at a replaced `@<h>` it stands in the seat map and step 10 holds it to the new child's letter, as on a first card (F36; measured on HN1). No TRACE row pins it (*Not covered*). |
| r2 M6 (AT26b and AT26 on stdout) | Stays Minor; built on stdout as the spec says. |
| r2 M7 (`--root-letters` on a set made without a root) | Stays Minor; AT87c passes a letter some seat has, as the spec says. |
| r3 M1 (T14; the other `rootrun::usage` checks on an addendum run) | **Decided** within the spec (F-3): no `create` check is T14; the `--root` value, root passphrase and `--root-label-set-id` checks run on every run at step 1; T25, T16 and T2 skip an `--addendum-to` run. |
| r3 M5 (AT22's <kept seats> for `@<h>`) | **Decided** in `kept_root_seats` (*The interface*): `@<h>` is kept unless in `--replace` with `@<p>` seed-replaced, by §5e *A new root at a successor* (L22119); N's rows pin it. |
| r3 M6 (AT87c's "or leave <L> out" against AT26b) | Stays Minor (spec texts). |
| r3 M11 (`hot` at a kept non-hot seat: usage or kept-seat refusal) | **Decided**: today's parse first (usage, exit 2), as `fj2_seat_map_hot_on_addendum` pins for an addendum, the same order on a successor. |
| r4 M3 (AT21 option (1)'s "…" carries `--seat-map`) | Stays Minor. F's side measured: a `--seat-map` item is a letter source, so a different free letter given by `--word1` is refused with today's text ("seat 1: `--word1 @1` gives letter H, but `--seat-map` gives letter K; …"), exit 1, nothing made. |
| open-deferred F5 (`SeatMapDisagreesSeed`'s "seed 0") | Stays Minor; `fj2_t10_own_key_seat_letter_check` pins around "seed <n>". |

No deferred minor's text is changed by this step; none re-grades to
Critical or Important.

#### New wordings (for `design/WORDING_REVIEW.md`)

- `chain_text::ROOT_LETTERS_VALUE`, the reason `mr` prints after
  "invalid value for '--root-letters <L,…>' at position <k> (not
  echoed): ": "give root letters B to P, comma-separated".
- The value name `<L,…>` of `--root-letters` in `create --help`.

#### Not covered

- T10's `--sibling-keys` branch (and `key_order`): no TRACE row; a
  mutation that skips it passes every row (measured). T10 on an md1
  card, and its order between `--sibling` and `--bundle-card` cards: no
  row.
- `--seat-map` as the only letter source of a replaced seat (AT88 counts
  it), its disagreement with `--word1`, and the replaced `@<h>` rule: no
  TRACE row; measured by scratch runs only (RS with `--seat-map B,H` and
  no `--word1` makes RS's card; `--seat-map B,K` with `--word1 @1=H1` is
  refused; HN1 with `B,D,K` refused, `B,D,F` and `B,D,hot` make HN1's
  card).
- `kept_root_seats`, `kept_root_letters` and `ChainRun.root_made`'s use:
  only A, N and K's rows pin them; not run here.
- Section C's `at87c`, `at26b`, `seat_map_kept_seat`: F's rows passed against
  stubs written to the spec's text in F's worktree, not C's code.
- Section C's Build impact (12) (the reworded later-card line and AT31
  in a `--root` run's kits) changes the outputs
  `fj1_first_card_outputs_gain_only_j1_lines` compares at step C, before
  F; F40 allows only AT26's line. Step C needs a like re-pin of
  `j1_line` (and F40's FIND, the lines around `STARTS`' test, may then
  need re-anchoring).
- The toolkit manual's lockstep for the two new flags and `--seat-map`
  on later cards: section P's step T.

#### Machine checks (run by this section's author)

All in `/scratch/code/shibboleth/mr-j2-sec-F`, toolchain 1.85.0
(`clippy 0.1.85 (4d91de4e48 2025-02-17)`), `CARGO_BUILD_JOBS=8
MR_REQUIRE_TOOLS=1`.

1. From a clean `c0716e04`: `plan-edits.py F-red.md --step R` (3
   edits), `--step E` (2), `F-green.md --step F` (43 edits, 11 files),
   then section C's three texts appended as stubs: the tree equals the
   author's tested state but for TRACE's E200 and E201 (`git diff
   --stat`: only `design/TRACE_mr_v0_1.md`).
2. On that tree: `build exit 0`, `fmt exit 0`, `clippy exit 0`,
   `rustdoc exit 0`; `cargo nextest run --locked --no-fail-fast`:
   `3953 tests run: 3951 passed, 2 failed, 34 skipped` (base 3938, less
   the deleted J1 row, plus 16 rows); the checker over `rows.md` (order
   C F A N K P): "rows homed at or before F that fail: none", "rows
   homed later that fail: ['fj2_flag_root_letters_values',
   'fj2_root_letters_no_seat']", "other failing tests: none",
   `step-ok`; `cargo test --locked --doc` exit 0;
   `python3 scripts/trace-quote-check.py` exit 0 ("0 new, 194
   allowlisted; 0 stale allowlist entries; 0 unparsed");
   `bash ci/repro/vendor-freshness.sh` exit 0.
3. RED alone (R200 to R202, E200, E201 on `c0716e04`): clippy and fmt
   exit 0; the 16 rows `16 tests run: 0 passed, 16 failed`.
4. Mutations (each one change, then the named rows; every one fails
   but the last): T10's call removed → `fj2_t10_old_root_on_sibling`
   fails; AT26's push removed → `fj2_at26_report_line` fails; the
   kept-seat test disabled → `fj2_seat_map_kept_seat_refused` fails;
   T25 disabled → both `fj2_t25_*` rows and
   `fi_create_root_order_of_the_run` fail; the `--root-letters` refusal
   disabled → `fj2_flag_root_letters_required_with_new_root` fails;
   AT26b disabled → `fj2_root_letters_printed_back` fails; the
   addendum's map given a hot seat → `fj2_seat_map_hot_on_addendum`
   fails; T10's card fingerprints skipped → `fj2_t10_old_root_on_sibling`
   fails; T10's `--sibling-keys` keys skipped → the two own-key rows
   still pass (*Not covered*).
5. Printed remedies run: AT23's "Type `--root-first-card`" is RN's
   command (exit 0); the `--root-letters` refusal's remedy is RBR with
   `--root-letters B` (exit 0 at step F); AT87c's "give the retired card
   that has it with `--card`" is RSA with `--card RN` (passes AT87c; its
   AT28 leg is K's); the kept-seat refusal's "give <L> there" is S with
   `--seat-map B,C,H` (S's card). The parser checks of the flags the
   T25 text names: see r1 M4 above.
6. Before the AT28 legs: a copy of `fj2_root_letters_no_seat` without
   its two AT28 assertions passes (every AT87c leg, the RSA runs exit 0).

### Step 4: GREEN A, `create --addendum-to` on a root set: AT21, and AT18 whole (letter A)

#### Items

- Build impact **(2)**, **(2) r1**, **(2), (8) r3** (FOLLOWUPS `mr-fold-j2-build`): AT21 in all its forms (§5e *AT21*, spec L22343-22443; *Roots on a later card*, first bullet, L22107-22114), exit 1, on stderr after "mr: ", at step 7 right after the `--shapes` file is read and σ_base computed and before no room; nothing read from stdin; AT17 (its "for seat @<i>" form with C's way out) in its place when no letter is fresh; the letters step (*Letters*, *Letters short*, *Hot seat not in <seats>*, *The hot source line*) feeding C's composer for options (1) and (2); J2-PLAN-OPEN Q1 = A's *Eight shapes* `<file>` clause (FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`). The FOLLOWUPS line (2) closes with its last row (`fj2_at21_option1_runs`, home K), (2) r1 with `fj2_at21_option1_runs` (K), (2), (8) r3 with `fj2_at21_hot_parent_root_made` (N): this step's GREEN commit closes none of them alone; it makes the rows homed A pass.
- **(8)**, **(2), (8) r3**: no room, AT18 whole (§5e *No room*, L22583-22637, lines 1 to 5, both forms; line 2's AT76 lines at the room successor's round, §5d *Changed seats and rounds*, and the letter the cards give, then each added seat at round 0, each followed by AT29 where it applies; line 3 on a card with a hot seat; line 4's room successor, part 1b, part 4a, H-R exactly when line 3 printed, its `<file>` clause). Rows `fj2_at18_*`, all homed here: the FOLLOWUPS line (8) closes with this step's GREEN commit.
- **(19)**, this section's share: `fj1_add_no_room_refused` and `fj1_add_eight_shapes_refused` pin AT18 whole (rewritten at RED, edits R303 to R305); they pass here.
- Deferred minors decided or asked here: r3 M2, r3 M3 (candidate questions A-Q1, A-Q2), open F4 (closed by the spec), r1 M8, r4 N2, r3 M9 and r4 M2 (E300 to E302); see *Deferred minors*.

#### What exists (at `aec6b2a7`; resolved by grep)

- `crates/mr-cli/src/create/chainrun.rs`: `prelude` :464 (step 6 builds `root_made`, F's `RootMade` :124, and calls `addendum(…, given, root_made)`); `fn addendum` :744, its step 7: AT30, `shapes::read`, `let sigma_base = chain.next_free_slot();` :766, the `need` loop over `block_slots` :439, `live`, `chain_shapes`, then J1's AT18 first sentences alone, `chain_text::AT18_EIGHT_SHAPES` :776 and `chain_text::at18_slots(need, chain.room())` :779; step 8 begins with the mappings and `later_seat_map(a, m, None, &kept_letters)` :803 (F's kept-seat refusal), then `a.keys.read_typed` / `read_no_fingerprints`, `seedrun::read`. Helpers this step reuses unchanged: `block_mapping` :422, `struct RunLetters` :596 and `RunLetters::of_seat` :646 (`--seat-map`, then `--word1`, then the seed in `--seeds` deriving the seat's key), `named_letters` :671, `round_on` :898, `hot_of` :1427. `fn successor` :958 is not touched.
- `crates/mr-cli/src/create.rs`: `rootrun::step1(a, network, r)?` :1868 then `chainrun::prelude` :1869 (step 1 fires none of T25, T16, T2 on an `--addendum-to` run, F-3); `const HOT_LETTER: u8 = 16` :748; `fn seat_map(text, n, hot_seat)` :753; `CreateArgs::root: Vec<String>` :117. `--hot-child` and `--room` conflict with `--addendum-to` (clap, :85), so an addendum run has no `--hot-child`.
- `crates/mr-codec/src/chain_text.rs` (step C's section): `at17` :1413, `ChainCmdHead` :1440, `addendum_command` :1483, `successor_command` :1516, `At18In` :1622, `at18` :1652, `At21Option2` :1732, `At21In` :1771, `at21` :1830; `HotClauseIn` :750.
- `crates/mr-codec/src/kits.rs`: `parse_role` :225, `RoleDecl::lists_letter` :183. `crates/mr-cli/src/create/seedrun.rs`: `read` :129 (argv only, no stdin). `crates/mr-cli/src/seat.rs`: `read_no_fingerprints` :261, `read_typed` :275 (argv only). `crates/mr-cli/src/common.rs`: `Report` :814 (`Default`; dropping it prints nothing).
- Measured at `aec6b2a7` (the lead): an `--addendum-to … --root -` run passes step 1 and the prelude and reaches the root prompt at step 10, where T10 refuses it; AN0 and AHN0 exit 1 with AT18's slots sentence alone, AN8 with its 8-shapes sentence.

#### What to build

Two edit blocks, both in `chainrun.rs`; no other file. Every text is step C's (`chain_text::at21`, `at18`, `at17`); this step only decides their inputs.

**A-1. Step 7 of an addendum run (A1).** In `addendum()`, J1's two AT18 returns are replaced, in place (after `chain_shapes`, so after the `--shapes` file is read, σ_base computed and every block's slot count taken as today), by: `eight_shapes = chain_shapes + specs.len() > 8`; `no_room` = `Some(At18First::EightShapes)` when `eight_shapes`, else `Some(At18First::Slots { need, left: chain.room() })` when `need > chain.room()`, else `None` (J1's order of the two tests is kept). Then, when `--root` is given (`!a.root.is_empty()`) or `no_room` is `Some`: `Step7::read(…)`; with `--root`, `Failure::fail(s7.at21(&root_made, no_room))` (AT21 comes before no room, whatever the room; with `no_room` AT21 prints its *No room* form, and when option (2) would not print either, `Step7::at21` returns AT18 in its place: review r1 `front` I1, owner (a)); else `Failure::fail(s7.at18(first, &root_made))`. Both return before step 8 (`later_seat_map`, the keys, the seeds), so before any prompt: AT21 and AT18 read nothing from stdin. A run with neither goes on to step 8 unchanged.

**A-2. `Step7::read` (A2).** The live chain's seats are `0 … chain.next_seat() − 1`; the added seats are `next_seat … m − 1`, `m` one more than the highest card seat `block_mapping` gives any block (each block already passed `block_slots` on the same text, so no new refusal can fire). `old[i]`: the letter of live seat `i` on the first live card that has it (as `kept_letters` at step 8). `used`: every letter `named_letters` gives (the chain cards, `--sibling`, `--bundle-card`), ascending; `fresh` = A … P minus `used` (§5d *Fresh letters*; the run's own `--word1`, `--seeds` and `--seat-map` letters are not removed: TRACE `fj2_at21_text` lists G). `hot`: `hot_of(&all[0])` (`@<h>`, `<P>`, the child's length in words, `<j>`); `p_seat`: the lowest live seat but `@<h>` whose letter is `<P>` (J1's H0, `successor()` `p_seats.first()`). Paths: each live seat and `@<h>` at `1 + its highest round_on` over every card given (retired included), else 0 (§5d *Changed seats and rounds*, as `successor()` computes a changed seat's round), each added seat at round 0; printed `show_path(derivation_path(convention_path(i, r)))`, as AT76 prints them. `roles`: each `--role` value that `kits::parse_role` reads (A-Q3). The head: <card strings> the `--addendum-to` card's strings (`cards[0]`: step 3 refused any other live base), <chain flags> `--card` with each other card given in run order and `--no-other-addenda` when none of them is an addendum of `cards[0]` (§5d Inputs; step 4 already made the run's answer agree), the run's network; part 1b (`root_letters`) is `root_made.letters` (F's `RootMade`), added per text by `Step7::head`.

**A-3. `step7_letters` (A2):** each added seat's letter in the run, where its `--seat-map` item (read by `seat_map(text, m, None)`; a map that does not read gives none), else its `--word1` (`@j=WORD`, `seeds::word1_letter`; a value that does not read gives none), else the seed in `--seeds` that derives its key in `--keys` (`RunLetters::of_seat`) names it (A-Q1, built B). The keys and seeds are read, as step 8 reads them (`read_typed` when the card carries fingerprints, else `read_no_fingerprints(true, …)`; `seedrun::read`), into a scratch `Report::default()` that is dropped: nothing they print reaches stdout or stderr, a value that does not read names nothing, and no refusal of theirs fires (step 8, which refuses them, never runs on this path).

**A-4. `Step7::at21` (A2), in this order:**
1. *No fresh letter at all*: `fresh` empty and an added seat → `chain_text::at17(NoLetterFor::Seat(<first added seat>), &used)` (AT17 whole, C's way out), in place of AT21.
2. Without `--root-letters` (`root_made.letters` `None`) → `At21Option2::WithoutRootLetters`.
3. <seats> = `root_made.seats` (F: every root-made seat of the live chain, `@<h>` included when its parent is root-made), ascending. <seats> empty and no added seat the new root fills → `NoSeatForNewRoot`. An added seat is filled by the new root when its letter (A-3) is listed by a `creator` or `heir` role (`lists_letter`); a seat whose letter the run names nowhere, or only a `cosigner` role lists, is not.
4. The letters step: a pool of `fresh` without A, ascending; each seat of <seats> but `@<h>`, ascending, takes the next pool letter, then each added seat, ascending (filled by the new root or not). A seat the pool cannot serve is short: any short seat → `LettersShort { seats, short_seats, short_added, used }`.
5. Else `Room { seats, map, added, hot, eight_shapes }`: `map` one item per seat `0 … max(next_seat, m) − 1` (the successor holds every chain shape and the added ones): `None` (`hot`) at `@<h>`, the letter a seat of <seats> or an added seat took, else `old[i]`; `added` each added seat with its new letter and whether the new root fills it; `hot` on a card with a hot seat: `@<h>` in <seats> → `At21Hot::InSeats` with H-S (`HotClause::SeatReplaced`, `new_parent` the letter `@<p>` took), else `At21Hot::NotInSeats` with `<j>` and H-R (`HotClause::Room`); `eight_shapes` as A-1.
   `hot_seat` is `@<h>` on a card with a hot seat (the parenthesis's hot words), `free` is `fresh`.
   Each clause's input: `parent` `<P>`, `len` the predecessor's child length (an addendum has no `--hot-child`), `path` `@<h>`'s path (A-2), `parent_fills_seat` true exactly for H-R with `p_seat` `Some` (H-R's `--hot-parent-fp <fp>` ending; H-S's source line never reads it), `retire_index` `None`.

**A-5. `Step7::at18` (A2):** `exports`: each live seat but `@<h>`, ascending, with `old[i]` and its path, `at29` when the seat is in `root_made.seats` and either its letter is listed by a `heir` role of the run or it is `@<p>` (§5e *AT29*: the room successor AT18 proposes keeps every live seat; `root_made.seats` is empty without `--root-letters`; `@<h>` never gets AT29); then each added seat at round 0 with its A-3 letter, or `None` (AT76's no-letter form), never AT29. `hot`: on a card with a hot seat, `(@<h>, <j>, H-R)`. `head` with part 1b; `added` the added seats (part 4a). C's `at18` prints line 4 as the command always (r4 N2).

Edge cases decided here: a run given `--root -` meets AT21 whether or not it has room (AT21 is before AT18); AT21's no-fresh-letter AT17 needs an added seat (A-Q2 for none); AT18 for a run without `--root -` is unchanged in its first sentence and order, and only gains lines. No new printed wording (every text is step C's): nothing for `design/WORDING_REVIEW.md`.

#### The interface (for steps N and K)

Nothing new is `pub(crate)`: `Step7` and `step7_letters` are private to `chainrun.rs`, and `addendum()`'s signature is unchanged. After A, an `--addendum-to` run given `--root -` never reaches step 8, so N's and K's addendum-side texts (AT28, AT32, the heir plate check) are never printed on such a run.

#### Rows homed here

| Row | Home | What makes it pass |
|---|---|---|
| `fj2_flag_root_with_later_card` | A | A1 (AT21 at step 7, before any prompt; F's step 1 fires no T25/T16 on an addendum), A2 (`WithoutRootLetters`) |
| `fj2_at21_text` | A | A1, A2 (letters step, `Room`, part 1b), C's `at21` |
| `fj2_at21_without_root_letters` | A | A2 (`WithoutRootLetters`) |
| `fj2_at21_no_seat_for_new_root` | A | A2 (`NoSeatForNewRoot`: <seats> empty, gina a co-signer) |
| `fj2_at21_no_fresh_letter` | A | A2 (AT17 in place of AT21); passes at RED too (J1's step-8 AT17 comes before any prompt): measured to fail when AT21 is printed in its place (*Machine checks*) |
| `fj2_flag_root_letters_values` (F's) | A | A1, A2 (its RBA leg: AT21 with `--root-letters b,b` printed back as `B`) |
| `fj2_at18_slots_text` | A | A1, A2 (`at18`, slots form, part 4a) |
| `fj2_at18_slots_runs` | A | A1, A2; the printed command runs (today's room successor) |
| `fj2_at18_eight_shapes` | A | A1, A2 (8-shapes form, no part 4a) |
| `fj2_at18_hot_line` | A | A1, A2 (line 3, H-R in the command) |
| `fj1_add_no_room_refused` | A | A1, A2 (R304's literal) |
| `fj1_add_eight_shapes_refused` | A | A1, A2 (R305's literal: six `--card`, no `--no-other-addenda`) |
| `fj2_at21_option1_runs` | K | AT21 legs pass at A; the run exits 0 at A and lacks AT28 (K) |
| `fj2_at21_hot_parent_root_made` | N | AT21 legs pass at A (exact); the run meets AT80's parent-replaced form at step 9 until N defers it |
| `fj2_at21_option2_runs` | N | **passes at A** (measured): the new-root room successor already runs at F |
| `fj2_at21_cosigner_seat_ordinary` | N | **passes at A** (measured) |
| `fj2_at21_no_live_root_seat` | N | **passes at A** (measured) |
| `fj2_at21_eight_shapes` | N | **passes at A** (measured) |
| `fj2_at21_no_room_slots` | N | **passes at A** (measured, review r1 fold): A1, A2, C's `at21` (*No room*: `no_room`); its option (2) run is the new-root room successor, as `fj2_at21_option2_runs` |
| `fj2_at21_no_room_no_seat` | A | A2 (`Step7::at21`: *No seat for a new root* with `no_room`, AT18 in place of AT21); fails at RED, C and F, passes at A (measured, review r1 fold) |

The lead may rehome the four rows marked "passes at A" to A (as F proposed for two of its rows); N must keep them passing.

#### The edits of step 4 (letter A)

#### Edit A1: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    if chain_shapes + specs.len() > 8 {
        return Err(Failure::fail(chain_text::AT18_EIGHT_SHAPES));
    }
    if need > chain.room() {
        return Err(Failure::fail(chain_text::at18_slots(need, chain.room())));
    }
````

````rust
    // Spec §5e *What `create` checks: the J2 steps*, step 7: AT21 (or AT17,
    // or AT18 when AT21 would offer neither option) when `--root -` is
    // given, then no room (AT18 in full), each before any key, seed or root
    // is read.
    let eight_shapes = chain_shapes + specs.len() > 8;
    let no_room = if eight_shapes {
        Some(chain_text::At18First::EightShapes)
    } else if need > chain.room() {
        Some(chain_text::At18First::Slots {
            need,
            left: chain.room(),
        })
    } else {
        None
    };
    if !a.root.is_empty() || no_room.is_some() {
        let s7 = Step7::read(
            a,
            network,
            &cards,
            &all,
            &chain,
            &given,
            &live,
            &specs,
            fingerprints,
        )?;
        if !a.root.is_empty() {
            return Err(Failure::fail(s7.at21(&root_made, no_room)));
        }
        if let Some(first) = no_room {
            return Err(Failure::fail(s7.at18(first, &root_made)));
        }
    }
````

#### Edit A2: `crates/mr-cli/src/create/chainrun.rs` (append)

````rust

// ---- fold J slice J2: AT21 and AT18 whole (plan step A) -------------------

/// What step 7 of an addendum run knows when it refuses with AT21 (spec §5e
/// *AT21*) or AT18 (spec §5e *No room*): both texts' inputs, read before
/// step 8. No key, seed or root of the run is read for the run here: a
/// `--keys` or `--seeds` value is read only to name an added seat's letter
/// ([`step7_letters`]), into a report that is never printed, and a value
/// that does not read names nothing (step 8, which would refuse it, never
/// runs: this step refuses).
struct Step7 {
    /// Parts 1 and the command head (spec §5d *The successor command*,
    /// Inputs), without part 1b, which [`Step7::head`] adds.
    head: chain_text::ChainCmdHead,
    /// The live chain's card seats are `0 … next_seat − 1`.
    next_seat: u8,
    /// Each live chain seat's letter as the cards give it (the live base
    /// card's, or, for a seat an addendum added, that addendum's).
    old: Vec<Option<u8>>,
    /// The seats the addendum run adds (`next_seat … m − 1`), ascending.
    added: Vec<u8>,
    /// Each added seat's letter in the run, where its `--seat-map`,
    /// `--word1` or `--seeds` names it.
    run_letter: BTreeMap<u8, u8>,
    /// The run's `--role` values that parse (a value that does not lists
    /// nothing: step 10, which refuses it, never runs).
    roles: Vec<mr_codec::kits::RoleDecl>,
    /// Every letter a card given names, ascending (AT17's \<list\>).
    used: Vec<u8>,
    /// Every fresh letter, ascending (spec §5d *Fresh letters*: no card
    /// given names it).
    fresh: Vec<u8>,
    /// The live base card's hot entry: `@<h>`, `<P>`, `<len>` and `<j>`.
    hot: Option<(u8, u8, u32, u32)>,
    /// `@<p>`: the lowest live seat but `@<h>` whose letter is `<P>`.
    p_seat: Option<u8>,
    /// The printed path of each live seat (and `@<h>`) at the round a room
    /// successor computes (spec §5d *Changed seats and rounds*: 1 + its
    /// highest round on a card given, else 0), and of each added seat at
    /// round 0.
    paths: BTreeMap<u8, String>,
}

impl Step7 {
    /// Reads step 7's inputs (the `--shapes` blocks already passed
    /// `block_slots`, so `block_mapping` parses each again without a new
    /// refusal).
    #[allow(clippy::too_many_arguments)]
    fn read(
        a: &CreateArgs,
        network: Network,
        cards: &[ChainCard],
        all: &[Card],
        chain: &Chain,
        given: &[Given],
        live: &[usize],
        specs: &[ShapeSpec],
        fingerprints: bool,
    ) -> Result<Step7, Failure> {
        let mut seats: BTreeSet<u8> = BTreeSet::new();
        for s in specs {
            seats.extend(block_mapping(s, network)?);
        }
        let next_seat = chain.next_seat();
        let m = seats.iter().copied().max().map_or(0, |x| x + 1);
        let added: Vec<u8> = (next_seat..m).collect();
        let old: Vec<Option<u8>> = (0..next_seat)
            .map(|i| {
                live.iter()
                    .find_map(|&c| all[c].seat_letters.get(usize::from(i)).copied())
            })
            .collect();
        let run_letter = step7_letters(a, m, &added, fingerprints, network);
        let roles: Vec<mr_codec::kits::RoleDecl> = a
            .role
            .iter()
            .filter_map(|s| mr_codec::kits::parse_role(s).ok())
            .collect();
        let used: BTreeSet<u8> = named_letters(all, given).iter().map(|(l, _)| *l).collect();
        let fresh: Vec<u8> = (0..16).filter(|l| !used.contains(l)).collect();
        let hot = hot_of(&all[0]).map(|(h, p, len, j)| (h, p, len.words(), j));
        let p_seat = hot.and_then(|(h, p, _, _)| {
            (0..next_seat).find(|&i| i != h && old[usize::from(i)] == Some(p))
        });
        let show = |i: u8, round: u32| -> Result<String, Failure> {
            Ok(mr_codec::plates::show_path(
                &mr_codec::hot::derivation_path(&card::convention_path(i, round, network)?),
            ))
        };
        let round = |i: u8| {
            all.iter()
                .filter_map(|c| round_on(c, i, network))
                .max()
                .map_or(0, |x| x + 1)
        };
        let mut paths: BTreeMap<u8, String> = BTreeMap::new();
        for i in 0..next_seat {
            paths.insert(i, show(i, round(i))?);
        }
        if let Some((h, _, _, _)) = hot {
            paths.insert(h, show(h, round(h))?);
        }
        for &s in &added {
            paths.insert(s, show(s, 0)?);
        }
        let base_set = *all[0].set_id().as_bytes();
        let head = chain_text::ChainCmdHead {
            card_strings: cards[0].strings.clone(),
            other_cards: cards[1..].iter().map(|c| c.strings.clone()).collect(),
            no_other_addenda: !cards[1..].iter().any(|c| {
                matches!(c.card.header.link, Some(CardLink::Addendum { parent_set_id, .. }) if parent_set_id == base_set)
            }),
            network,
            root_letters: None,
        };
        Ok(Step7 {
            head,
            next_seat,
            old,
            added,
            run_letter,
            roles,
            used: used.into_iter().collect(),
            fresh,
            hot,
            p_seat,
            paths,
        })
    }

    /// The command head with part 1b: the run's `--root-letters`, when
    /// given (spec §5e *The new-root form*, part 1b).
    fn head(&self, root_made: &RootMade) -> chain_text::ChainCmdHead {
        let mut head = self.head.clone();
        head.root_letters = root_made
            .letters
            .as_ref()
            .map(|l| l.iter().copied().collect());
        head
    }

    /// Whether the new root fills added seat `s` (spec §5e *AT21*, Letters:
    /// its letter in the run is listed by a `creator` or `heir` role).
    fn root_fills(&self, s: u8) -> bool {
        self.run_letter.get(&s).is_some_and(|&l| {
            self.roles.iter().any(|r| {
                matches!(
                    r.role,
                    mr_codec::kits::Role::Creator | mr_codec::kits::Role::Heir
                ) && r.lists_letter(l)
            })
        })
    }

    /// A hot clause's input from the live base card's hot entry (spec §5d
    /// *The successor command*, part 5): H-S (`SeatReplaced`, `new_parent`
    /// \<P'\>) or H-R (`Room`), at `@<h>`'s path at the successor's round.
    fn clause(&self, clause: chain_text::HotClause, new_parent: String) -> chain_text::HotClauseIn {
        let (h, p, len, _) = self.hot.expect("a hot clause on a card with a hot seat");
        chain_text::HotClauseIn {
            parent_fills_seat: clause == chain_text::HotClause::Room && self.p_seat.is_some(),
            clause,
            parent: letter_char(p),
            new_parent,
            len,
            path: self.paths[&h].clone(),
            retire_index: None,
        }
    }

    /// AT21, or AT17 when no letter is fresh (spec §5e *AT21*, every form;
    /// J2-PLAN-OPEN Q1 = A's *Eight shapes* `<file>` clause when `no_room`
    /// is the 8-shapes form). The forms of option (2), in this order:
    /// without `--root-letters`; *No seat for a new root* (\<seats\> empty
    /// and no added seat the new root fills); *Letters short*; the room
    /// successor. With `no_room` (AT18 would refuse, *No room*) option (1)
    /// is not printed, and in the *No seat for a new root* case AT18 prints
    /// in place of AT21 (review r1 `front` I1, owner a).
    fn at21(&self, root_made: &RootMade, no_room: Option<chain_text::At18First>) -> String {
        use chain_text::{At18First, At21Added, At21Hot, At21Option2, HotClause};
        let eight_shapes = matches!(no_room, Some(At18First::EightShapes));
        if let (true, Some(&s)) = (self.fresh.is_empty(), self.added.first()) {
            return chain_text::at17(NoLetterFor::Seat(s), &self.used);
        }
        let h = self.hot.map(|x| x.0);
        let seats: Vec<u8> = root_made.seats.iter().copied().collect();
        let option2 = if root_made.letters.is_none() {
            At21Option2::WithoutRootLetters
        } else if seats.is_empty() && !self.added.iter().any(|&s| self.root_fills(s)) {
            if let Some(first) = no_room {
                return self.at18(first, root_made);
            }
            At21Option2::NoSeatForNewRoot
        } else {
            // Letters: each seat of <R> but `@<h>`, ascending, then each
            // added seat, ascending, takes the lowest fresh letter, skipping
            // A, that no earlier seat took.
            let mut pool = self.fresh.iter().copied().filter(|&l| l != 0);
            let mut took: BTreeMap<u8, u8> = BTreeMap::new();
            let mut short_seats: Vec<u8> = Vec::new();
            let mut short_added: Vec<u8> = Vec::new();
            for &i in seats.iter().filter(|&&i| Some(i) != h) {
                match pool.next() {
                    Some(l) => {
                        took.insert(i, l);
                    }
                    None => short_seats.push(i),
                }
            }
            for &s in &self.added {
                match pool.next() {
                    Some(l) => {
                        took.insert(s, l);
                    }
                    None => short_added.push(s),
                }
            }
            if !short_seats.is_empty() || !short_added.is_empty() {
                At21Option2::LettersShort {
                    seats,
                    short_seats,
                    short_added,
                    used: self.used.clone(),
                }
            } else {
                // <map>: one item per card seat of the successor (the live
                // chain's seats, then the added seats): `hot` at `@<h>`, a
                // seat of <R>'s or an added seat's letter from the letters
                // step, a kept seat's letter as the cards give it.
                let top = self.next_seat.max(self.added.last().map_or(0, |s| s + 1));
                let map: Vec<Option<u8>> = (0..top)
                    .map(|i| {
                        if Some(i) == h {
                            None
                        } else {
                            Some(took.get(&i).copied().unwrap_or_else(|| {
                                self.old[usize::from(i)].expect("a live seat has a letter")
                            }))
                        }
                    })
                    .collect();
                let added: Vec<At21Added> = self
                    .added
                    .iter()
                    .map(|&s| At21Added {
                        seat: s,
                        letter: took[&s],
                        root_fills: self.root_fills(s),
                    })
                    .collect();
                // `@<h>` is in <seats> only when `@<p>` is (spec §5e
                // *Root-made seats*), so `@<p>` took a letter: <P'>.
                let hot = self.hot.map(|(h, _, _, j)| {
                    match (seats.contains(&h), self.p_seat.and_then(|p| took.get(&p))) {
                        (true, Some(&q)) => At21Hot::InSeats {
                            h,
                            clause: self
                                .clause(HotClause::SeatReplaced, letter_char(q).to_string()),
                        },
                        _ => At21Hot::NotInSeats {
                            h,
                            j,
                            clause: self.clause(HotClause::Room, String::new()),
                        },
                    }
                });
                At21Option2::Room {
                    seats,
                    map,
                    added,
                    hot,
                    eight_shapes,
                }
            }
        };
        chain_text::at21(&chain_text::At21In {
            head: self.head(root_made),
            free: self.fresh.clone(),
            hot_seat: h,
            option2,
            no_room: no_room.is_some(),
        })
    }

    /// AT18 whole (spec §5e *No room*, lines 1 to 5): line 2's AT76 lines
    /// for each live chain seat but `@<h>` at the room successor's round and
    /// the letter the cards give it, each followed by AT29 when the run was
    /// given `--root-letters` and the seat is root-made and either its
    /// letter is listed by a `heir` role of the run or it is `@<p>`; then
    /// each added seat at round 0, its letter where the run names it; line
    /// 3 on a card with a hot seat (H-R); line 4's room successor.
    fn at18(&self, first: chain_text::At18First, root_made: &RootMade) -> String {
        let h = self.hot.map(|x| x.0);
        let heir = |l: u8| {
            self.roles
                .iter()
                .any(|r| r.role == mr_codec::kits::Role::Heir && r.lists_letter(l))
        };
        let mut exports: Vec<chain_text::ExportLine> = Vec::new();
        for i in (0..self.next_seat).filter(|&i| Some(i) != h) {
            let letter = self.old[usize::from(i)];
            exports.push(chain_text::ExportLine {
                seat: i,
                letter,
                path: self.paths[&i].clone(),
                at29: root_made.seats.contains(&i)
                    && letter.is_some_and(|l| heir(l) || Some(i) == self.p_seat),
            });
        }
        for &s in &self.added {
            exports.push(chain_text::ExportLine {
                seat: s,
                letter: self.run_letter.get(&s).copied(),
                path: self.paths[&s].clone(),
                at29: false,
            });
        }
        chain_text::at18(&chain_text::At18In {
            first,
            exports,
            hot: self.hot.map(|(h, _, _, j)| {
                (
                    h,
                    j,
                    self.clause(chain_text::HotClause::Room, String::new()),
                )
            }),
            head: self.head(root_made),
            added: self.added.clone(),
        })
    }
}

/// Each added seat's letter in an addendum run at step 7 (spec §5e *AT21*,
/// Letters; *No room*, line 2): its `--seat-map` item, else its `--word1`,
/// else the seed in `--seeds` that derives its key in `--keys` (the order
/// of [`RunLetters::of_seat`]). Each source is read without refusing: a
/// value that does not read names no letter, and nothing read here prints
/// (the keys and seeds go into a report that is dropped).
fn step7_letters(
    a: &CreateArgs,
    m: u8,
    added: &[u8],
    fingerprints: bool,
    network: Network,
) -> BTreeMap<u8, u8> {
    let by_map: BTreeMap<u8, u8> = a
        .seat_map
        .as_deref()
        .and_then(|t| super::seat_map(t, usize::from(m), None).ok())
        .map(|v| {
            v.iter()
                .enumerate()
                .filter(|(_, l)| **l != super::HOT_LETTER)
                .filter_map(|(k, l)| u8::try_from(k).ok().map(|k| (k, *l)))
                .collect()
        })
        .unwrap_or_default();
    let mut by_word1: BTreeMap<u8, u8> = BTreeMap::new();
    for w in &a.word1 {
        let Some((j, word)) = w.trim().split_once('=') else {
            continue;
        };
        let Ok(j) = j.trim().trim_start_matches('@').parse::<u32>() else {
            continue;
        };
        if let (Ok(l), Ok(i)) = (
            mr_codec::seeds::word1_letter(j, word.trim()),
            u8::try_from(j),
        ) {
            by_word1.insert(i, l);
        }
    }
    let mut scratch = Report::default();
    let keys = if fingerprints {
        a.keys.read_typed(&mut scratch)
    } else {
        a.keys.read_no_fingerprints(true, &mut scratch)
    }
    .ok();
    let seed_set = seedrun::read(a, &mut scratch).ok().flatten();
    let letters = RunLetters {
        by_map,
        by_word1,
        all: BTreeSet::new(),
    };
    added
        .iter()
        .filter_map(|&s| {
            let l = match &keys {
                Some(k) => letters.of_seat(s, k, &seed_set, network),
                None => letters
                    .by_map
                    .get(&s)
                    .or_else(|| letters.by_word1.get(&s))
                    .copied(),
            };
            l.map(|l| (s, l))
        })
        .collect()
}
````

#### Step 4's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step A
```

Expected: `plan-edits: applied 2 edit(s) of step A to 1 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/A-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/A-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/A-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/A-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/A.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/A.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
S=A; python3 - "$S" target/gate/A.log <<'PY'
import re, sys
order = "CFANKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j2.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(f[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed after A fail),
`trace-quote exit 0`, and the script's last line `step-ok`. Measured by
this section's author on `aec6b2a7` + A's RED + A (the checker reading
the lead's `rows.md` in place of the plan's §4.3): `Summary [  92.959s] 3970 tests run: 3967 passed, 3 failed, 34 skipped`; the failures
`fj2_at21_option1_runs` (K), `fj2_at21_hot_parent_root_made` (N) and F's `fj2_root_letters_no_seat` (K). Any `step-FAIL`: fix this step's code; a failure this step's
text does not explain: stop and ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN A: fold J slice J2, AT21 and AT18 whole" -m "Plan design/PLAN_build_fold-j2.md step 4. $(grep -E '^ +Summary' target/gate/A.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- A1's FIND (J1's two AT18 returns in `addendum()`) or A2's append does
  not apply: an earlier step's block changed `addendum()`'s step 7; stop
  and ask (never edit the FIND).
- `chain_text::At18First`, `At21Option2`, `At21In`, `ChainCmdHead`,
  `HotClauseIn` or `at17` is not as C's *The interface* gives it (a
  compile error naming one): stop and ask.
- A row homed at A fails with a text other than its literal: the
  difference is in C's text or in an input this step decides; do not edit
  a row's literal or C's text; stop and ask.
- `fj2_at21_no_fresh_letter` passes at RED: expected (J1's step-8 AT17 comes
  before any prompt); it is not a stop.
- A row homed later (N, K) passes at A: expected for the four rows listed
  under *Rows homed here*; any other: report it, do not stop.

#### Author choices

(Placements and names only; no behaviour.)
- AT21 and AT18 share one reader, `Step7` (private, appended to
  `chainrun.rs` in a section "fold J slice J2: AT21 and AT18 whole (plan
  step A)"), so `addendum()` changes only at its two J1 AT18 returns
  (A1) and N's `successor()` and K's code are not touched.
- The step-7 letter sources are one function, `step7_letters`, beside
  `Step7`, reusing `RunLetters::of_seat` for the `--seeds` source.
- Every `chain_text` item is named by its path (`chain_text::At21In`, …)
  rather than added to the file's `use` line, so no other section's edit
  of that line collides.

#### Candidate J2-PLAN-OPEN questions

- **A-Q1** (deferred minor r3 M2; spec §5e *AT21*, *Letters*, L22397-22399
  "a seat whose letter in the addendum run (from its `--seat-map`,
  `--seeds` or `--word1`)", and *No room* line 2, L22601-22603, against
  *What `create` checks: the J2 steps*, step 7 (L22807-22809), which comes
  before step 8, where `--keys` and `--seeds` are read). How does step 7
  know an added seat's letter that only `--seeds` gives (a seed names a
  seat only through the key it derives)? **A**: from `--seat-map` and
  `--word1` only; a seat only `--seeds` names counts as "named nowhere" (AT21
  (2) fills it with "an ordinary seed", and AT18 line 2 prints AT76's
  no-letter form). **B** (built): step 7 also reads `--keys` and `--seeds`,
  from the command line as step 8 does, into a report that is dropped:
  nothing is printed, no stdin is read, a value that does not read names no
  letter, and their refusals stay step 8's (which never runs on this path,
  since step 7 refuses). Recommendation **B**: it is the spec's list of
  sources, and the run refuses at step 7 either way. Consequence: an heir
  added with `--seeds` alone is filled by the new root, as the spec says
  (measured: RH's addendum with @3's seed only in `--seeds` prints "filled
  by the new root's child at F"). Rows: none (every row names the added
  seat by `--word1`).
- **A-Q2** (deferred minor r3 M3; spec §5e *Roots on a later card*,
  L22107-22112, "`create --addendum-to` given `--root -` is refused … with
  AT21", and *AT21*, *No fresh letter at all*, L22435-22437, "AT17 for the
  first seat the addendum run adds"). An addendum given `--root -` that
  adds no seat (its shapes use only live seats): **A** (built): AT21 prints
  as for any run: option (1) says "the new seat" though none is added,
  option (2) takes its forms with no added seat (the `<file>` clause without
  the new person's words); when, too, no letter is fresh, *No fresh letter
  at all* has no seat to name, so AT21 prints, with "at a free letter ()"
  and, given `--root-letters`, option (2)'s *Letters short* naming the
  seats of <R>. **B**: with no added seat and no fresh letter, AT17 for the
  first seat of <R> (AT17's first sentence "for seat @<i>", its way out) in
  place of AT21. Recommendation **A**: the spec's words, and the run fails
  closed (nothing read, nothing made); B adds a form the spec does not
  give. Consequence of A: an empty "()" and a sentence about a new seat the
  run does not add, in a refusal. Measured, both cases (RB's addendum over
  @0 and @1 with `--root - --root-letters B`; X's addendum with LX's three
  addenda over @0 and @1, `--root-letters K`). Rows: none.
- **A-Q3** (spec §5e *AT21*, *Letters*, L22399-22401, "a `creator` or `heir`
  role lists"; *No room* line 2 through *AT29*, "a role `heir:` of the run
  lists"; the `--role` values are read and refused at step 10, §7 `create`
  *Order of the run*). A `--role` value that does not parse at step 7:
  **A** (built): it lists no letter (its refusal is step 10's, which never
  runs on this path). **B**: refuse it first, with step 10's role text, at
  step 7. Recommendation **A**: B moves a step-10 refusal before step 7,
  which the step order does not give. Consequence of A: with a malformed
  heir role, AT21 (2) may print "filled by an ordinary seed" or *No seat for
  a new root*, and AT18 may omit an AT29 line; the run is refused either
  way and, once the role is fixed, prints the right form. Rows: none.

#### Deferred minors

| Item (owning phase) | In step A | Disposition |
|---|---|---|
| r3 M2 (J2 build): an added seat's letter "from `--seeds`" at step 7 | `step7_letters` | Asked: A-Q1; built B. |
| r3 M3 (J2 build): `--root -` on an addendum that adds no seat | `Step7::at21` | Asked: A-Q2; built A. |
| open F4 (J2 build): AT21 with <seats> empty and no added seat the new root fills | `Step7::at21` step 3 | Decided by the spec's *No seat for a new root* (`NoSeatForNewRoot`); row `fj2_at21_no_seat_for_new_root` pins it. Closed. |
| r1 M8 (J2 build): *Letters short* when only A is free | `Step7::at21` step 4 | Stays Minor: built as written (the pool skips A; AT17's <list> is the used letters, without A). No row. |
| r4 N2 (J2 build): AT18 line 4's not-linked text unreachable | `Step7::at18` | Decided within the spec: step 3 (`Chain::read`, AT7/AT12) refuses before step 7, so line 4 is always the command (C's `at18` has no input for it). Stays Minor. |
| r3 M9 (J2 build): run fills leave roles and kept keys to inference | rows | Resolved as E300, E301, E302 (each measured). |
| r4 M2 (J2 build): `fj2_at18_hot_line` gives @3's key twice | row | Resolved as E302. |
| r3 N1 (J2 build): `fj2_flag_root_with_later_card`'s third clause restates the first | row | Decided by the row's own text: J1's A has no `--seat-map`; the row asserts it and asserts "not T16" on that leg. |
| r4 M3 (J2 build): option (1)'s "…" carries the run's `--seat-map` | `at21` via C | Stays Minor: option (1) is printed as the spec gives it; fails closed (the map/`--word1` disagreement names the letters). |
| r4 M1 (J2 build): item 9's twelve consent flags against the kit notes' list | C's `CONSENT_CLAUSE` | Stays Minor: the clause is the spec's; this step prints it unchanged. |
| r2 M4 (J2 plan): *Hot seat not in <seats>* and *Letters short* have no row | `Step7::at21` | Stays Minor: both built; *Hot seat not in <seats>* measured by a scratch run (RH's addendum with `--root-letters D`: H-R in the command, AT18's hot line then ". " before "make the new root"); *Letters short* measured only in A-Q2's case. |
| r1 M12 (J2 plan; the lead: the J2 whole-diff review reads it): AT29's `@<p>` branch has no row | `Step7::at18` | Stays Minor: built; AT29 in AT18 measured by a scratch run (RN with `--room 0`, RA's addendum: AT29 for @1 right after its AT76 line), its `@<p>` branch not run; no row catches its loss (mutation, *Machine checks*). |
| r3 design concern (J2 plan): AT18's part 1b only when given | `Step7::head` | Stays as the spec gives it: a root set's addendum run without `--root-letters` gets AT18 with no part 1b and no AT29. |

No deferred minor's text is changed by this step; none is re-graded to C
or I.

#### Not covered

- No row covers AT29 inside AT18 (r1 M12), AT21's *Letters short* or
  *Hot seat not in <seats>* (r2 M4), the `--seeds` letter source (A-Q1), or
  an addendum given `--root -` that adds no seat (A-Q2): each was run once
  by a scratch test (removed; *Machine checks*) and its output read against
  the spec, not pinned.
- The order of AT21 against step 8's `--seat-map` kept-seat refusal has no
  row: it holds by construction (A1 returns before `later_seat_map`).
- The runs of `fj2_at21_option1_runs` (needs K's AT28) and
  `fj2_at21_hot_parent_root_made` (needs N's deferred AT80) were run only
  as far as step A allows: the first exits 0 without AT28; the second's
  first run meets AT80's parent-replaced form at step 9.
- `fj2_at21_eight_shapes` has no TRACE row yet (the lead's Q1 adds it from
  the FOLLOWUPS fix text); `trace-quote-check.py` does not see it.

#### Closing J1's classes in step A

- **Printed commands run.** AT21's option (1) (`fj2_at21_option1_runs`):
  exit 0 at A, an addendum (AT28 is K's). AT21's option (2), new-root
  form: RBR (`fj2_at21_option2_runs`), RBAc's, RS2A's (then with
  `--hot-cold-seed`) and RB8A's each exit as their rows say **at A**
  already (the new-root room successor runs since step F); RH's addendum's
  waits for N (AT80's deferral). The brief's non-root analogue of option
  (2) (RBR's printed command with `--root -`, `--root-first-card`,
  `--root-letters B` and `--seat-map E,C,D,F` dropped, `--word1` giving
  the letters): exit 0. AT18's line 4 (AN0, AN8, AHN0 then with
  `--hot-cold-seed`): each exits as its row says.
- **Flags against clap and the early checks.** Option (1): `--addendum-to`
  with `--card`/`--no-other-addenda`, `--network`, `--root-letters`
  (`requires = "later_card"`: met). Option (2): `--supersedes`, `--room 16`
  (conflicts only with `--addendum-to`), `--root -` with `--root-first-card`
  (`requires = "root"`: met), `--seat-map` (no longer a conflict, F2/F3),
  `--replace`, `--keys`, `--word1`, `--hot-child`/`--first-hot-child`
  (`--first-hot-child` `requires` `--hot-child`: both printed), `--shapes`;
  F's step 1 on a `--supersedes` run given `--root -`: T25 met by
  `--root-first-card`, T16 by `--seat-map`, the `--root-letters` refusal by
  part 1b (option (2) prints only when the run was given `--root-letters`).
  AT18's command has no `--root`, so none of these fires.
- **Order.** AT21 after step 6's AT87c (`fj2_at21_no_live_root_seat`'s leg
  without `--card RN` meets AT87c, not AT21), before no room
  (`fj2_at21_eight_shapes`: a chain of 8 shapes gets AT21, not AT18's
  8-shapes form), before step 8 and every prompt (`no_root_prompt` on each
  AT21 leg); AT17 in AT21's place (`fj2_at21_no_fresh_letter`); no T25 or
  T16 on an addendum (`fj2_flag_root_with_later_card`).
- **Siblings and seat binding on the composed forms.** <chain flags> are
  `--card` with each other card given and `--no-other-addenda` only when
  none is an addendum of the live card: pinned with one retired `--card`
  (RS2A: `--card <RN> --no-other-addenda`) and with six addenda
  (`fj1_add_eight_shapes_refused`: six `--card`, no `--no-other-addenda`).

#### Machine checks (run by this section's author)

Worktree `/scratch/code/shibboleth/mr-j2-sec-A` from `aec6b2a7`, toolchain
`clippy 0.1.85 (4d91de4e48 2025-02-17)`, `CARGO_BUILD_JOBS=8`,
`MR_REQUIRE_TOOLS=1`.

- **RED** (`A-red.md` on a clean `aec6b2a7`): `plan-edits.py … --step R`
  "applied 6 edit(s) of step R to 4 file(s)", `--step E` "applied 3
  edit(s) of step E to 1 file(s)"; `cargo fmt --check` 0; `cargo clippy
  --locked --all-targets -- -D warnings` 0; `trace-quote-check.py` "… 0 new,
  194 allowlisted; 0 stale allowlist entries; 0 unparsed", exit 0. The 17
  rows of this section and `fj2_flag_root_letters_values`: `18 tests run: 1
  passed, 17 failed`. Each failure for the expected reason: every AT21 leg
  reads the root and meets T10 ("mr: root 1 made seat @0 of set …", F's) in
  place of AT21; every AT18 leg shows AT18's first sentence alone; the runs
  find no printed command. The one pass is `fj2_at21_no_fresh_letter` (J1's
  step-8 AT17, with C's way out, already comes before any prompt).
- **GREEN** (`A-green.md`'s A1, A2 applied to that RED commit by the
  script: "applied 2 edit(s) of step A to 1 file(s)"; the resulting
  `crates/` equals this author's scratch tree byte for byte): build 0, fmt
  0, clippy 0, rustdoc 0, doctest 0; `cargo nextest run --locked
  --no-fail-fast`: `Summary [  92.959s] 3970 tests run: 3967 passed, 3
  failed, 34 skipped`; the failures `fj2_at21_option1_runs` (K),
  `fj2_at21_hot_parent_root_made` (N) and F's `fj2_root_letters_no_seat` (K);
  trace-quote exit 0; the checker (reading `rows.md`): "rows homed at or
  before A that fail: none", "other failing tests: none", `step-ok`. The
  lead's base count at `aec6b2a7` was `3955 tests run: 3953 passed, 2
  failed`; this section adds 15 tests (`fj2_flag_root_letters_values` and
  `fj2_root_letters_no_seat` were its two failures; the first passes now).
- **Mutations** of step A's code (each reverted; the 18 rows above run each
  time):

| Mutation | Rows that fail |
|---|---|
| AT21 never returned (`--root` not tested) | 11: every `fj2_at21_*` but `no_fresh_letter`, `fj2_flag_root_with_later_card`, `fj2_flag_root_letters_values` |
| the letters step does not skip A | 8 (`fj2_at21_text`, `…_cosigner_…`, `…_eight_shapes`, `…_option2_runs`, `…_no_live_root_seat`, `…_hot_parent_…`, `…_option1_runs`, `fj2_flag_root_letters_values`) |
| AT18 line 2 at round 0 | 5 (`fj2_at18_slots_text`, `fj2_at18_eight_shapes`, `fj2_at18_hot_line`, the two J1 rows; `fj2_at18_slots_runs` fills its keys itself) + the two later-homed |
| `--no-other-addenda` always printed | `fj1_add_eight_shapes_refused` (+ the two later-homed rows) |
| `--word1` not read at step 7 | 9 (`fj2_at18_slots_text`, `…_hot_line`, `fj1_add_no_room_refused`, `fj2_at21_text`, `…_eight_shapes`, `…_no_live_root_seat`, `fj2_flag_root_letters_values`, + the two later-homed) |
| AT18's hot line not printed | `fj2_at18_hot_line` (+ the two later-homed) |
| AT21 printed when no letter is fresh | `fj2_at21_no_fresh_letter` (+ the two later-homed) |
| AT29 in AT18 never printed | none of this section's rows (no TRACE row: r1 M12; *Not covered*) |

- **Scratch measurements** (a temporary `#[test]`, removed; outputs read
  against spec §5e): AT18 on RN with `--room 0` and RA's addendum prints
  AT29 for @1 (bob=heir:D) right after its AT76 line and none for @0, with
  `--root-letters B,D` as part 1b; AT21 on RH's addendum with
  `--root-letters D` (*Hot seat not in <seats>*): <seats> "@1, the hot seat
  @2 included when root 1 made its parent", AT18's hot line and ". " before
  "make the new root with letters C and E", the command carrying H-R
  (`--hot-child B:24`); RH's addendum with @3's seed only in `--seeds`
  (A-Q1): "filled by the new root's child at F"; A-Q2's two runs as
  described there; option (2)'s non-root analogue: exit 0.

### Step 5: GREEN N, `create --supersedes` with a new root, AT22, AT29 (letter N)

Step N runs after steps C, F and A (order C, F, A, N, K, P). It adds §5e's
rules for a new root on a successor to today's root mode, which already
makes RNR and RBR at step F: AT22 at the end of step 8, AT80's deferral to
step 10, T5 over the chain cards, the new-root successor's `mr verify`
lines with <chain cards>, and AT29 on a room successor. Every text it
prints is section C's (`chain_text::at22`, `chain_text::at29`,
`error::t20_line_chain`, `error::heir_plate_check_chain`) or J1's
(`at80_parent_replaced`); it adds no wording.

#### Items

- Build impact **(3)**, **(3) r1**, **(3) r1-open**, **(3) r3**
  (FOLLOWUPS `mr-fold-j2-build`): AT22 in step 8, right after the letters
  are read, before any prompt, both forms, a privacy replacement and
  `@<h>` beside a kept `@<p>` counted as kept (F's `kept_root_seats`),
  <replaced seats> as J2-OPEN-R1 Q1 A rules it (N1, N3, N4); AT80
  deferred to step 10 only for `--hot-child <P'>:<len>` with `@<p>`
  seed-replaced at the letter `--seat-map` gives it, else at step 9 as
  today (N2, N5 to N7, N14); T5 over every card given, the chain cards
  included (N8, N9, N13); the new-root successor's T20 line and day-0 heir
  plate checks ending with <chain cards> (N10 to N12, N15 to N18). Every
  other §5c/§7 root rule of a `--supersedes --root -` run is today's root
  mode, unchanged (measured: RNR, RBR and the new-root carry-over of RB
  exit 0 at step F already).
- **(10)**, N's share: AT29 on a room successor (§5e *AT29*, owner Q9 A),
  the line right after AT76's line of each kept root-made seat but `@<h>`
  (AT22's <kept seats>, a privacy replacement included) whose letter a role
  `heir:` lists or that is `@<p>` (N3). AT29 in AT18's line 2 is A's.
- **(13) r1**, the new-root half: a new-root successor prints, for each
  heir seat whose words it printed, today's day-0 heir line with <chain
  cards> in today's place (`rootrun::checklist_lines`, N10, N18); section
  K skips those seats through `rootrun::prints_words` (N10; *The
  interface*).
- Closed by this step's commit (status `owed-to-build` → closed): the
  FOLLOWUPS `mr-fold-j2-build` lines (3), (3) r1, (3) r1-open, (3) r3;
  (10)'s AT29-on-a-room-successor share (its AT28 and rehearsal-line
  shares are K's); (13) r1's new-root half.

#### What exists (at `aec6b2a7`)

- `crates/mr-cli/src/create/chainrun.rs`: `successor()` (`:958`, steps 7
  to 9 of a successor run): the letters and AT76 lines at `:1146`
  (`let seat_letter = …`) to `:1167`; fresh letters, AT17, AT15 to
  `:1207`; step 9 from `:1208` (H0 `p_seat`/`p_new` computed there; the
  call `super::hotrun::successor_hot(&inp, r)` at `:1298`). F's
  `kept_root_seats` (`:202`) and `RootMade` (`ChainRun.root_made`);
  `ChainHot` (`:282`, built only in `successor()`); `chain_givens`
  (`:412`); `at4_lines` (`:1593`, AT4's <chain cards> from
  `ChainRun.cards[..].strings`).
- `crates/mr-cli/src/create/hotrun.rs`: `SuccessorHotIn` (`:1375`),
  `successor_hot` (`:1433`), its step 5 AT80 (`:1521`): fires when
  `@<h>` is in `--replace` and `--hot-child` or its source (`has_source`:
  a seed of its letter in `--seeds`, or `--hot-record`) is missing; the
  parent-replaced form when `@<p>` is seed-replaced.
- `crates/mr-cli/src/create/rootrun.rs`: `t5` (`:280`, the run's keys
  then `given`: `--sibling` and `--bundle-card` only, so the chain cards
  of a `--supersedes` run are never compared); `mask_checks` (`:326`, the
  mask checks, the chain, then the `--seeds` letter check);
  `checklist_lines` (`:890`, the day-0 heir plate check
  `error::heir_plate_check` at `:904`, no <chain cards>).
- `crates/mr-cli/src/create.rs` `run_numbered`: `chain_hot` (`:2296`);
  the root-mode block (`:2476`), `rootrun::t5` (`:2491`),
  `rootrun::t10` (`:2502`), `let root_made = rootrun::root_made(&roots);`
  (`:2535`); the closing checklist: `guard::unengraved_lines` (`:4860`,
  T20's line), `rootrun::checklist_lines` (`:4887`).
- `crates/mr-codec/src/guard.rs`: `unengraved_lines` (`:2980`), T20 by
  `error::t20_line` (`:2994`).
- Section C's texts: `chain_text::at22` (`:1934`), `chain_text::at29`
  (`:1584`), `error::t20_line_chain` (`:700`),
  `error::heir_plate_check_chain` (`:728`).

#### What to build

Every change is an edit block below (N1 to N18), applied in order; nothing
is prose-only. What each decides:

1. **The run's roles at step 8** (N3): `successor()` parses each `--role`
   with `mr_codec::kits::parse_role` and keeps those that parse
   (`run_roles`); a value that does not parse is left out here and refused
   at step 10 with today's text (candidate question N-Q2).
2. **H0 once** (N3, N4): `@<p>` and `<P'>` are computed right after the
   letters are read (`h0`), by step 9's own rule (the seed-replaced seat
   of the hot entry's parent first, else its first seat); step 9 reads
   `h0` (`h0.expect("a hot entry has H0")`) instead of computing them.
3. **<kept seats>** (N3): `seed_replaced` = the `--replace` seats but
   `@<h>` whose letter on this card (`seat_letter`) differs from their
   old one; `kept_root = kept_root_seats(&root_made.seats, m, &used,
   &seed_replaced, &replace, hot_h.map(|h| (h, h0's p_seat)))`.
4. **AT29** (N3): in the AT76 loop, right after a seat's AT76 line, when
   the kind is `Room`, the run was given `--root-letters`, the seat is not
   `@<h>`, it is in `kept_root`, and its letter (AT76's: the kept letter,
   else the run's) is listed by a role `heir:` or the seat is `@<p>`:
   `chain_text::at29(i, l, &path, network)`, `path` AT76's. Not on a
   carry-over (spec: "On a room successor"; deferred minor r1 M14).
5. **AT22** (N1, N4): after the AT15 loop (the last check of step 8),
   when `--root -` is given and `kept_root` is not empty:
   `Failure::fail(at22_text(…))`, exit 1. <kept seats> `kept_root`; <all
   root seats> `root_made.seats`; <replaced seats> each seat of
   `seed_replaced` and, on a room successor, each added seat
   (`chain_m..m`) whose letter on this card a `creator` or `heir` role of
   `run_roles` lists, ascending (empty: the empty form); the hot clause
   when the predecessor has a hot entry (`hot_h.is_some()`, candidate
   question N-Q1).
6. **AT80's deferral** (N2, N5 to N7): `defer_at80` = `--root -` given,
   no source (`!has_source`), `@<h>` in `--replace`, `p_seat = Some(ps)`,
   `p_new = Some(q)`, `--hot-child` names `q`, and `--seat-map` gives
   `ps` the letter `q` (`letters.by_map`). Then `successor_hot` runs with
   `has_source: true` (so its step 5 does not fire; AT84, AT83, AT82,
   AT15/AT17 run as today), and `ChainHot.at80_deferred` holds
   `hotrun::at80_parent_replaced_of(&inp)` (the text step 5 would have
   printed). In every other case `at80_deferred` is `None` and step 9 is
   unchanged (row `fj2_at80_kept_parent_not_deferred`).
7. **Step 10** (N13, N14): `rootrun::t5` gains the chain cards
   (`&chainrun::chain_givens(&chain)`), compared after the run's keys and
   before `given`; right after `rootrun::mask_checks` returns and before
   T10: when `chain_hot.at80_deferred` is `Some(text)` and no root's mask
   lists `chain_hot.p_new`, `Failure::fail(text)`, exit 1 (the root was
   read). When a root lists `<P'>`, the run goes on: the root's child joins
   the seed set (`join_seed_set`, today) and the hot run derives the new
   child from it (measured: `fj2_at21_hot_parent_root_made`'s command
   exits 0 with `--hot-cold-seed`).
8. **<chain cards> on the `verify` lines** (N10 to N12, N15 to N18):
   `let chain_strings = chainrun::chain_strings(&chain);` right after the
   root-mode block (empty on a first card); T20 through
   `guard::Unengraved::lines_on_chain(&chain_strings)` (byte-identical to
   `unengraved_lines` when empty); the day-0 heir plate check through
   `checklist_lines(…, &chain_strings)` with
   `error::heir_plate_check_chain`. On a first card both are today's lines
   exactly (the suite's first-card goldens pass unchanged).

#### The interface (for section K and the lead)

| Item | Where | What it is |
|---|---|---|
| `pub fn rootrun::prints_words(roots: &[RootRun], letter: u8) -> bool` | `create/rootrun.rs` | true when this `--root` run prints the words of the seed of `letter` (a root's child). **K's skip**: on a later card, K's §5e heir plate check line for an heir seat of letter `L` prints only when `!rootrun::prints_words(&roots, L)` (`roots` is `run_numbered`'s local; empty on a run without `--root`, so K skips nothing there). `checklist_lines` uses the same predicate, so the two lines never both print for one heir and never both miss (row `fj2_heir_check_new_root_successor`: "stdout holds that line once (none after AT14)"). |
| `pub fn rootrun::checklist_lines(roots, kits, network, set_id, chain: &[Vec<String>])` | `create/rootrun.rs` | gains `chain` last |
| `pub fn rootrun::t5(roots, keys, chain: &[&Given], given, network)` | `create/rootrun.rs` | gains `chain` (third) |
| `pub(crate) fn chainrun::chain_strings(chain: &Option<ChainRun>) -> Vec<Vec<String>>` | `create/chainrun.rs` | each chain card's strings, in the run's order (AT4's <chain cards>) |
| local `chain_strings` | `create.rs` `run_numbered`, right after `let root_made = rootrun::root_made(&roots);` | in scope for every closing line (K may use it for its heir line's <chain cards>) |
| `ChainHot::at80_deferred: Option<String>` | `create/chainrun.rs` | step 9's held-back AT80 |
| `pub(crate) fn hotrun::at80_parent_replaced_of(&SuccessorHotIn) -> Option<String>` | `create/hotrun.rs` | AT80's parent-replaced text |
| `pub fn guard::Unengraved::lines_on_chain(&self, chain)`, `pub fn guard::unengraved_lines_chain(chain, u)` | `mr-codec/src/guard.rs` | `unengraved_lines` with T20's <chain cards> |

**Lines of K's region this step edits** (the lead orders N before K; K's
blocks must not FIND these lines as they stood at `aec6b2a7`): N16 `    let
mut close = guard::unengraved_lines(&guard::Unengraved {` (becomes `    let
mut close = guard::Unengraved {`), N17 `        root: root_mode,\n    });`
(becomes `        root: root_mode,\n    }\n    .lines_on_chain(&chain_strings);`),
N18 `        close.extend(rootrun::checklist_lines(&roots, &kits, network,
&set_id));` (becomes the five-line call ending `&chain_strings,\n        ));`).
**What K can rely on**: AT22 refuses every `--supersedes --root -` run that
keeps a root-made seat, so on a new-root successor `kept_root_seats` is
empty and AT28 never prints there; K's successor rehearsal line must test
"`--supersedes` without `--root -`" itself (a new-root successor prints the
first-card line, which kits.rs already prints on a `--root` run: measured
on RB's new-root carry-over).

#### Rows homed here

| Row | Home | What makes it pass |
|---|---|---|
| `fj2_root_letters_every_kit_line` | N | N1, N3, N4 (AT22 with `--root-letters B,D,E,F`); its AT26b legs pass at F |
| `fj2_at80_new_root_lacks_hot_parent` | N | N2, N5 to N7, N14; needs step A's AT21 (its command); measured with the command built by hand per §5e (below) |
| `fj2_at80_kept_parent_not_deferred` | N | passes at RED and at F (J1's AT80 at step 9); N5's `defer_at80` is false for a kept `@<p>`, so it keeps passing |
| `fj2_at22_kept_root_seat` | N | N1, N3, N4 |
| `fj2_at22_privacy_replacement` | N | N1, N3, N4 (empty form) |
| `fj2_at22_new_root_added_seats_only` | N | N1, N3, N4 (an added seat in <replaced seats>) |
| `fj2_at22_privacy_beside_seed` | N | N1, N3, N4 |
| `fj2_at22_cosigner_seed_replacement` | N | N1, N3, N4 (co-signer's letter not in <replaced seats>) |
| `fj2_newroot_carry_over_runs` | N | N11, N12, N15 to N17 (T20 with <chain cards>); the rest passes at F |
| `fj2_t21_at29_text` | N | N3 |
| `fj2_t21_at29_runs` | N | N3 (the AT29 line it runs) |
| `fj2_t21_at29_privacy_replacement` | N | N3 (a privacy replacement kept) |
| `fj2_heir_check_new_root_successor` | N | N10, N15, N18 |
| `fj2_at22_privacy_replacement_runs` | K | K's AT28 (its AT77 legs pass at N) |
| `fj2_at26_report_line`, `fj2_root_letters_printed_back` (F's) | N | pass at F already (measured again here) |
| `fj2_kit_later_card_line_and_at31` (C's) | N | passes at N (measured) |
| `fj2_at21_option2_runs`, `fj2_at21_cosigner_seat_ordinary`, `fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made`, `fj2_at21_eight_shapes` (A's) | N | A's AT21 prints the command; N runs it. Measured with each command built by hand from §5e's composition (C's `successor_command` form) and the row's fills: see *Machine checks* |


#### The edits of step 5 (letter N)

#### Edit N1: `crates/mr-cli/src/create/chainrun.rs` (insert-before)

````rust
/// Steps 7 to 9 of a successor run (spec §5d; plan step S).
#[allow(clippy::too_many_arguments)]
fn successor(
````

````rust
/// AT22's text (spec §5e *AT22*): `kept` its \<kept seats\>, `all` its
/// \<all root seats\>; \<replaced seats\> each seat of `seed_replaced` (the
/// `--replace` seats but `@<h>` whose letter on this card is not their old
/// one) and of `added` (a room successor's added seats) whose letter on this
/// card (`letter`) a `creator` or `heir` role of `roles` lists, ascending
/// (empty: AT22's empty form). `hot_card`: the predecessor has a hot seat.
fn at22_text(
    kept: &BTreeSet<u8>,
    seed_replaced: &BTreeSet<u8>,
    added: std::ops::Range<u8>,
    all: &BTreeSet<u8>,
    hot_card: bool,
    letter: impl Fn(u8) -> Option<u8>,
    roles: &[mr_codec::kits::RoleDecl],
) -> String {
    use mr_codec::kits::Role;
    let replaced: BTreeSet<u8> = seed_replaced
        .iter()
        .copied()
        .chain(added)
        .filter(|&i| {
            letter(i).is_some_and(|l| {
                roles
                    .iter()
                    .any(|x| matches!(x.role, Role::Creator | Role::Heir) && x.lists_letter(l))
            })
        })
        .collect();
    let v = |s: &BTreeSet<u8>| s.iter().copied().collect::<Vec<u8>>();
    chain_text::at22(&v(kept), &v(&replaced), &v(all), hot_card)
}

/// The strings of each card a chain run was given (the `--addendum-to` or
/// `--supersedes` card, then each `--card`, in that order): AT4's \<chain
/// cards\> (spec §5d), which a new-root successor's `mr verify` lines end
/// with (spec §5e *It is that root's first card*); empty for a first card.
pub(crate) fn chain_strings(chain: &Option<ChainRun>) -> Vec<Vec<String>> {
    chain
        .iter()
        .flat_map(|c| c.cards.iter().map(|x| x.strings.clone()))
        .collect()
}

````

#### Edit N2: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    /// with the first such card's digest; empty otherwise.
    pub chain_taken: Vec<(u8, mr_codec::identity::CardDigest)>,
````

````rust
    /// with the first such card's digest; empty otherwise.
    pub chain_taken: Vec<(u8, mr_codec::identity::CardDigest)>,
    /// AT80's parent-replaced text that step 9 did not print (spec §5e *The
    /// new-root form*): a `--supersedes` run given `--root -` whose `@<p>`
    /// is seed-replaced at the `--seat-map` letter `<P'>` that `--hot-child`
    /// names, with no source for it. Step 10 prints it right after the mask
    /// checks when no root's mask lists `p_new`; `None` otherwise.
    pub at80_deferred: Option<String>,
````

#### Edit N3: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
    let seat_letter = |i: u8| letters.of_seat(i, &keys, &seed_set, network);
    let mut at76_lines: Vec<String> = Vec::new();
    for &i in changed.iter().filter(|&&i| Some(i) != hot_h) {
        let want = mr_codec::hot::derivation_path(&card::convention_path(i, rounds[&i], network)?);
        let at_path = keys
            .bindings
            .get(&i)
            .is_some_and(|pos| keys.inputs[*pos - 1].path == want);
        if !at_path {
            at76_lines.push(chain_text::at76(
                i,
                kept_letters[usize::from(i)].or_else(|| seat_letter(i)),
                &mr_codec::plates::show_path(&want),
            ));
        }
    }
````

````rust
    let seat_letter = |i: u8| letters.of_seat(i, &keys, &seed_set, network);
    // The run's roles as far as they parse (step 10 refuses one that does not,
    // with today's text): AT22's <replaced seats> and AT29 read them.
    let run_roles: Vec<mr_codec::kits::RoleDecl> = a
        .role
        .iter()
        .filter_map(|x| mr_codec::kits::parse_role(x).ok())
        .collect();
    // H0 (step 9 decides the hot seat on it): `@<p>`, the seat the hot
    // entry's parent fills, its seed-replaced seat first, and `<P'>`.
    let h0: Option<(Option<u8>, Option<u8>)> = pred_hot.map(|(h, parent, _, _)| {
        let p_seats: Vec<u8> = (0..chain_m)
            .filter(|&i| i != h && old_letter(i) == Some(parent))
            .collect();
        let seed_replaced = p_seats
            .iter()
            .copied()
            .filter(|i| replace.contains(i))
            .find_map(|i| seat_letter(i).filter(|&l| l != parent).map(|l| (i, l)));
        match seed_replaced {
            Some((i, l)) => (Some(i), Some(l)),
            None => (p_seats.first().copied(), None),
        }
    });
    // AT22's <kept seats> (spec §5e *AT22*; F's `kept_root_seats`): the
    // `--replace` seats but `@<h>` whose letter on this card is not their old
    // one are seed replacements.
    let seed_replaced: BTreeSet<u8> = replace
        .iter()
        .copied()
        .filter(|&i| Some(i) != hot_h && seat_letter(i) != old_letter(i))
        .collect();
    let kept_root = kept_root_seats(
        &root_made.seats,
        m,
        &used,
        &seed_replaced,
        &replace,
        hot_h.map(|h| (h, h0.and_then(|x| x.0))),
    );
    // AT29 (spec §5e *AT29*): on a room successor given `--root-letters`, a
    // kept root-made seat but `@<h>` whose letter a role `heir:` lists, or
    // that is `@<p>`, gets AT29 right after its AT76 line.
    let at29_seat = |i: u8, l: u8| {
        kind == Kind::Room
            && root_made.letters.is_some()
            && Some(i) != hot_h
            && kept_root.contains(&i)
            && (Some(i) == h0.and_then(|x| x.0)
                || run_roles
                    .iter()
                    .any(|x| x.role == mr_codec::kits::Role::Heir && x.lists_letter(l)))
    };
    let mut at76_lines: Vec<String> = Vec::new();
    for &i in changed.iter().filter(|&&i| Some(i) != hot_h) {
        let want = mr_codec::hot::derivation_path(&card::convention_path(i, rounds[&i], network)?);
        let at_path = keys
            .bindings
            .get(&i)
            .is_some_and(|pos| keys.inputs[*pos - 1].path == want);
        if !at_path {
            let l = kept_letters[usize::from(i)].or_else(|| seat_letter(i));
            let path = mr_codec::plates::show_path(&want);
            at76_lines.push(chain_text::at76(i, l, &path));
            if let Some(l) = l.filter(|&l| at29_seat(i, l)) {
                at76_lines.push(chain_text::at29(i, l, &path, network));
            }
        }
    }
````

#### Edit N4: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
                return Err(Failure::fail(chain_text::at15_seat(l, i, d, &free)));
            }
        }
    }
    // Step 9: the hot seat on a successor whose predecessor has a hot entry.
    let mut hot: Option<ChainHot> = None;
    if let Some((h, parent, length, index)) = pred_hot {
        let entry = mr_codec::history::ChildRef {
            parent,
            length,
            index,
        };
        // H0: `p_seat` and `p_new`.
        let p_seats: Vec<u8> = (0..chain_m)
            .filter(|&i| i != h && old_letter(i) == Some(parent))
            .collect();
        let seed_replaced = p_seats
            .iter()
            .copied()
            .filter(|i| replace.contains(i))
            .find_map(|i| seat_letter(i).filter(|&l| l != parent).map(|l| (i, l)));
        let (p_seat, p_new) = match seed_replaced {
            Some((i, l)) => (Some(i), Some(l)),
            None => (p_seats.first().copied(), None),
        };
````

````rust
                return Err(Failure::fail(chain_text::at15_seat(l, i, d, &free)));
            }
        }
    }
    // Step 8, last (spec §5e *AT22*; *What `create` checks: the J2 steps*):
    // a `--supersedes` run given `--root -` that keeps a root-made seat.
    if !a.root.is_empty() && !kept_root.is_empty() {
        return Err(Failure::fail(at22_text(
            &kept_root,
            &seed_replaced,
            if kind == Kind::Room { chain_m..m } else { 0..0 },
            &root_made.seats,
            hot_h.is_some(),
            seat_letter,
            &run_roles,
        )));
    }
    // Step 9: the hot seat on a successor whose predecessor has a hot entry.
    let mut hot: Option<ChainHot> = None;
    if let Some((h, parent, length, index)) = pred_hot {
        let entry = mr_codec::history::ChildRef {
            parent,
            length,
            index,
        };
        // H0: `p_seat` and `p_new` (computed above, for AT22 and AT29).
        let (p_seat, p_new) = h0.expect("a hot entry has H0");
````

#### Edit N5: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
        let pred_set_id = base.set_id().to_hex();
        let inp = super::hotrun::SuccessorHotIn {
            h,
            entry,
            p_seat,
            p_new,
            room: kind == Kind::Room,
            replaced: &replace,
            shapes_use_h: kind != Kind::Room || used.contains(&h),
            round,
            path,
            pred_digest: &d0,
            pred_set_id: &pred_set_id,
            hot_child,
            has_source,
            named: &named_l,
            free_list: &free_list,
            free: &free,
            retire: &history.retire,
            compromised: &compromised,
        };
        let outcome = super::hotrun::successor_hot(&inp, r)?;
````

````rust
        let pred_set_id = base.set_id().to_hex();
        // Spec §5e *The new-root form*, H-S's new-root source line: in a
        // `--supersedes` run given `--root -`, AT80 does not fire at step 9
        // for `--hot-child <P'>:<len>` when `@<p>` is a seed replacement and
        // `<P'>` is the letter `--seat-map` gives `@<p>`; step 10 fires it,
        // in its parent-replaced form, when no root's mask lists `<P'>`.
        let defer_at80 = !a.root.is_empty()
            && !has_source
            && replace.contains(&h)
            && matches!(
                (p_seat, p_new, hot_child),
                (Some(ps), Some(q), Some((x, _)))
                    if x == q && letters.by_map.get(&ps) == Some(&q)
            );
        let inp = super::hotrun::SuccessorHotIn {
            h,
            entry,
            p_seat,
            p_new,
            room: kind == Kind::Room,
            replaced: &replace,
            shapes_use_h: kind != Kind::Room || used.contains(&h),
            round,
            path,
            pred_digest: &d0,
            pred_set_id: &pred_set_id,
            hot_child,
            has_source: has_source || defer_at80,
            named: &named_l,
            free_list: &free_list,
            free: &free,
            retire: &history.retire,
            compromised: &compromised,
        };
        let at80_deferred = if defer_at80 {
            super::hotrun::at80_parent_replaced_of(&inp)
        } else {
            None
        };
        let outcome = super::hotrun::successor_hot(&inp, r)?;
````

#### Edit N6: `crates/mr-cli/src/create/chainrun.rs` (replace)

````rust
            outcome,
            chain_taken,
        });
````

````rust
            outcome,
            chain_taken,
            at80_deferred,
        });
````

#### Edit N7: `crates/mr-cli/src/create/hotrun.rs` (append)

````rust

/// AT80's parent-replaced form for `i` (spec §5d *The hot seat on a
/// successor*, step 9's AT80 with `@<p>` seed-replaced by `<P'>`), as
/// [`successor_hot`] prints it, H-S's §5d source line included; `None` when
/// `@<p>` is not seed-replaced. A `--supersedes` run given `--root -` holds
/// it back to step 10 (spec §5e *The new-root form*, H-S's new-root source
/// line).
pub(crate) fn at80_parent_replaced_of(i: &SuccessorHotIn) -> Option<String> {
    use mr_codec::chain_text::{HotClause, HotClauseIn, at80_parent_replaced};
    let (Some(p_seat), Some(q)) = (i.p_seat, i.p_new) else {
        return None;
    };
    let hs = HotClauseIn {
        clause: HotClause::SeatReplaced,
        parent: letter_char(i.entry.parent),
        new_parent: letter_char(q).to_string(),
        len: i
            .hot_child
            .map_or(i.entry.length.words(), |(_, l)| l.words()),
        parent_fills_seat: false,
        path: i.path.clone(),
        retire_index: None,
    };
    Some(at80_parent_replaced(i.h, p_seat, &hs))
}
````

#### Edit N8: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
/// T5 (spec §5c *Root mode*): a root whose master fingerprint, with its
/// passphrase or bare, is a seat's on any key or card given to the run.
pub fn t5(
    roots: &[RootRun],
    keys: &[(u8, &KeyInput)],
    given: &[Given],
    network: Network,
) -> Result<(), Failure> {
````

````rust
/// T5 (spec §5c *Root mode*): a root whose master fingerprint, with its
/// passphrase or bare, is a seat's on any key or card given to the run: the
/// run's keys, then the chain cards (`chain`: a `--supersedes` run's
/// `--supersedes` card and each `--card`, spec §5e *It is that root's first
/// card*; empty on a first card), then `given` (`--sibling`,
/// `--bundle-card`).
pub fn t5(
    roots: &[RootRun],
    keys: &[(u8, &KeyInput)],
    chain: &[&Given],
    given: &[Given],
    network: Network,
) -> Result<(), Failure> {
````

#### Edit N9: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
        for g in given {
            for (i, f) in g.fps.iter().enumerate() {
````

````rust
        for g in chain.iter().copied().chain(given) {
            for (i, f) in g.fps.iter().enumerate() {
````

#### Edit N10: `crates/mr-cli/src/create/rootrun.rs` (replace)

````rust
/// The root-mode lines of the closing checklist that follow §6's lines
/// (spec §7 `create` *Root mode: day-0 checks*): for every heir seat whose
/// words this run printed, the words prefix, the heir plate check and its
/// re-run branch; then T8 once per root, in command-line order.
pub fn checklist_lines(
    roots: &[RootRun],
    kits: &Kits,
    network: Network,
    set_id: &str,
) -> Vec<String> {
    let net = network.to_string();
    let mut out = Vec::new();
    for kit in kits.kits.iter().filter(|k| k.role == Role::Heir) {
        let words_printed = kit.ms1.iter().any(
            |p| matches!(p, Ms1Plate::Seed(s) if roots.iter().any(|r| r.child(s.letter).is_some())),
        );
        if words_printed {
            out.push(mr_codec::error::WORDS_PREFIX.to_owned());
            out.push(mr_codec::error::heir_plate_check(&kit.name, &net, set_id));
````

````rust
/// Whether this `--root` run prints the words of the seed of letter
/// `letter` (a root's child: spec §5c *Root mode*), so that an heir seat of
/// that letter gets the day-0 heir plate check of [`checklist_lines`].
/// Section K's later-card heir plate check (spec §5e *The heir plate check
/// on a later card*) skips exactly these seats on a new-root successor: "A
/// new-root successor prints, for each heir seat whose words it printed,
/// today's line with \<chain cards\> added, in today's place, in place of
/// this line".
pub fn prints_words(roots: &[RootRun], letter: u8) -> bool {
    roots.iter().any(|r| r.child(letter).is_some())
}

/// The root-mode lines of the closing checklist that follow §6's lines
/// (spec §7 `create` *Root mode: day-0 checks*): for every heir seat whose
/// words this run printed, the words prefix, the heir plate check and its
/// re-run branch; then T8 once per root, in command-line order. `chain` is
/// [`super::chainrun::chain_strings`]: on a new-root successor the heir
/// plate check ends with \<chain cards\> (spec §5e *It is that root's first
/// card*); empty on a first card, today's line exactly.
pub fn checklist_lines(
    roots: &[RootRun],
    kits: &Kits,
    network: Network,
    set_id: &str,
    chain: &[Vec<String>],
) -> Vec<String> {
    let net = network.to_string();
    let mut out = Vec::new();
    for kit in kits.kits.iter().filter(|k| k.role == Role::Heir) {
        let words_printed = kit
            .ms1
            .iter()
            .any(|p| matches!(p, Ms1Plate::Seed(s) if prints_words(roots, s.letter)));
        if words_printed {
            out.push(mr_codec::error::WORDS_PREFIX.to_owned());
            out.push(mr_codec::error::heir_plate_check_chain(
                &kit.name, &net, set_id, chain,
            ));
````

#### Edit N11: `crates/mr-codec/src/guard.rs` (replace)

````rust
pub fn unengraved_lines(u: &Unengraved) -> Vec<String> {
    let id = &u.set_id;
````

````rust
pub fn unengraved_lines(u: &Unengraved) -> Vec<String> {
    unengraved_lines_chain(&[], u)
}

impl Unengraved {
    /// [`unengraved_lines`] of `self` with T20's `verify` line ending with
    /// \<chain cards\> of `chain` (spec §5e *It is that root's first card*:
    /// a new-root successor's `--supersedes` card and each `--card`, AT4's);
    /// `chain` empty gives [`unengraved_lines`] exactly.
    pub fn lines_on_chain(&self, chain: &[Vec<String>]) -> Vec<String> {
        unengraved_lines_chain(chain, self)
    }
}

/// [`unengraved_lines`] of a `--root` run on a successor (spec §5e *It is
/// that root's first card*): T20's `verify` line ends with \<chain cards\>
/// of `chain` (AT4's: the `--supersedes` card and each `--card`), through
/// [`crate::error::t20_line_chain`]; `chain` empty gives
/// [`unengraved_lines`] exactly.
pub fn unengraved_lines_chain(chain: &[Vec<String>], u: &Unengraved) -> Vec<String> {
    let id = &u.set_id;
````

#### Edit N12: `crates/mr-codec/src/guard.rs` (replace)

````rust
        out.push(crate::error::t20_line(&u.network.to_string(), id));
````

````rust
        out.push(crate::error::t20_line_chain(
            &u.network.to_string(),
            id,
            chain,
        ));
````

#### Edit N13: `crates/mr-cli/src/create.rs` (replace)

````rust
        rootrun::t5(&roots, &key_list, &given, network)?;
````

````rust
        // T5 over every card given, the chain cards included (spec §5e *It
        // is that root's first card*).
        rootrun::t5(
            &roots,
            &key_list,
            &chainrun::chain_givens(&chain),
            &given,
            network,
        )?;
````

#### Edit N14: `crates/mr-cli/src/create.rs` (insert-before)

````rust
        // T10, right after the chain (spec §5e *T10*; §7 `create` *Root
        // mode: order of the run*), before the "has no key" refusal.
````

````rust
        // AT80's deferred form, right after the mask checks (spec §5e *The
        // new-root form*): a new root's hot parent `<P'>` that no root's mask
        // lists, with neither source given.
        if let Some(h) = chain_hot.as_ref() {
            if let (Some(text), Some(q)) = (&h.at80_deferred, h.p_new) {
                if !roots.iter().any(|r| r.lists(q)) {
                    return Err(Failure::fail(text.clone()));
                }
            }
        }
````

#### Edit N15: `crates/mr-cli/src/create.rs` (insert-after)

````rust
    let root_made = rootrun::root_made(&roots);
````

````rust
    // AT4's <chain cards> (empty on a first card): a new-root successor's
    // `mr verify` lines end with them (spec §5e *It is that root's first
    // card*), T20's and the heir plate checks.
    let chain_strings = chainrun::chain_strings(&chain);
````

#### Edit N16: `crates/mr-cli/src/create.rs` (replace)

````rust
    let mut close = guard::unengraved_lines(&guard::Unengraved {
````

````rust
    let mut close = guard::Unengraved {
````

#### Edit N17: `crates/mr-cli/src/create.rs` (replace)

````rust
        root: root_mode,
    });
````

````rust
        root: root_mode,
    }
    .lines_on_chain(&chain_strings);
````

#### Edit N18: `crates/mr-cli/src/create.rs` (replace)

````rust
        close.extend(rootrun::checklist_lines(&roots, &kits, network, &set_id));
````

````rust
        close.extend(rootrun::checklist_lines(
            &roots,
            &kits,
            network,
            &set_id,
            &chain_strings,
        ));
````

#### Step 5's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step N
```

Expected: `plan-edits: applied 18 edit(s) of step N to 5 file(s)`.
Then run:

```sh
cargo build --locked --all-targets > target/gate/N-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/N-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/N-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/N-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/N.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/N.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
S=N; python3 - "$S" target/gate/N.log <<'PY'
import re, sys
order = "CFANKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j2.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(f[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed at K and P fail, among
them `fj2_at22_privacy_replacement_runs`, `fj2_root_letters_no_seat` and
`fj2_at21_option1_runs`), `trace-quote exit 0`, and the script's last
line `step-ok`. Measured
by this section's author on `aec6b2a7` with only section N's blocks (RED
R400 to R403, E400, GREEN N1 to N18; step A absent): `3969 tests run:
3965 passed, 4 failed, 34 skipped`, the failures
`fj2_at22_privacy_replacement_runs` and `fj2_root_letters_no_seat` (home
K), `fj2_flag_root_letters_values` (home A) and
`fj2_at80_new_root_lacks_hot_parent` (home N: it runs AT21's command,
which only step A prints); with A applied both of the last two must pass
(the second measured with the hand-built command, below). Any `step-FAIL`:
fix this step's code; a failure this step's text does not explain: stop
and ask. Then:

```sh
git add -A crates design
git status --short | grep -vE '^(A|M|D)  (crates|design)/'; echo "unexpected: $?"
git commit -m "GREEN N: fold J slice J2, a new root on a successor: AT22, AT80 deferred, T5 over the chain, verify lines with chain cards, AT29" -m "Plan design/PLAN_build_fold-j2.md step 5. $(grep -E '^ +Summary' target/gate/N.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- `fj2_at80_new_root_lacks_hot_parent` fails because the AT21 line of
  RH's addendum has no "make the new root with letters …, then run "
  text, no backticked `mr create --supersedes` command, or a `--seat-map`
  whose first item is not `@0`'s new letter, or because the run exits 0:
  stop and ask (the row parses AT21 as section C's composer and §5e
  write it).
- Any J1 or fold I row fails (in particular `fj1_hot_*`, the first-card
  goldens of `fj1_guard.rs` and `fi8_checklist.rs`): stop and ask (on a
  first card every change of this step must print today's bytes).
- An A-homed row that runs a new-root successor (`fj2_at21_option2_runs`,
  `fj2_at21_cosigner_seat_ordinary`, `fj2_at21_no_live_root_seat`,
  `fj2_at21_hot_parent_root_made`, `fj2_at21_eight_shapes`) fails at this
  step with a refusal this step adds (AT22, AT80, T5): stop and ask.

#### Author choices

Each a placement or a name the spec leaves free; none changes what a run
accepts or refuses.
- AT22's place: after the AT15 loop, the last check of step 8 ("right
  after the letters are read … still before any prompt"), so a
  `--seat-map` kept-seat refusal, AT76's lines, AT88, AT17 and AT15 come
  first; on a room successor AT76 and AT29 print before AT22 refuses
  (§5e: AT76 and AT29 are step 8's lines, AT22 its last refusal).
- AT80's deferred form sits right after `rootrun::mask_checks` returns,
  before T10. `mask_checks` runs the chain inside it, and the spec's own
  list of "the mask checks" ends with the `--seeds` letter check, which
  needs the children and so already runs after the chain (today's code);
  "right after the mask checks" is therefore after that check. Observable
  only when the chain itself fails (T3), which no row reaches.
- T5's order: the run's keys (today), then the chain cards in the run's
  order (the `--supersedes` card, each `--card`), then `--sibling` and
  `--bundle-card` (today), as T10's order of the cards (§5e *T10*).
- The deferred text lives in `ChainHot::at80_deferred` (built only by
  `successor()`), not in `ChainRun`, so section A's `addendum()`
  constructor of `ChainRun` is untouched.
- H0 is computed once, before AT76, by step 9's rule (it was computed in
  step 9); AT22's and AT29's `@<p>` is that one.
- T20's <chain cards> go through a method `Unengraved::lines_on_chain`
  rather than a field of `Unengraved` (five test files build an
  `Unengraved` literal) and rather than a two-argument call (which would
  re-indent the struct literal in K's region).
- `prints_words` is K's skip interface (the predicate `checklist_lines`
  already used, `r.child(letter).is_some()`).
- Rows: a row that names no stdin but pins "nothing read from stdin" is
  given a root whose letters the row's command names (`fj2_at22_kept_root_seat`:
  FX4, whose child E1 the command uses). `fj2_at80_kept_parent_not_deferred`
  reads `mr decode` through its "seat map (written):", "@2 is the hot seat
  (…)" and "seat origin paths:" lines (rounds 1, 0, 1 as the paths
  m/270028'/1'/32', m/270028'/1'/1', m/270028'/1'/34').
  `fj2_at80_new_root_lacks_hot_parent` takes "@0's key unchanged" as the
  full root's child `<P'>` at @0, round 1 (the key the AT21 row's run
  gives), and runs the AT21 row's first run (no consent flag), whose
  first refusal with R′ is AT80.

New wordings: none (every printed text is section C's or J1's).

#### Candidate J2-PLAN-OPEN questions

- **N-Q1. AT22's hot clause** (SPEC L22465-22466, ", the hot seat
  included when your old root made its parent" "prints only on a card
  with a hot seat"): which card? (A) the predecessor, the live base card
  whose hot entry `@<h>` the chain has (as AT21 reads the same clause of
  the live chain); (B) the new card (a room successor that drops `@<h>`
  would not print it). Recommend A: the clause speaks of the seats the
  old root made, which are the chain's; a room successor that drops
  `@<h>` still names them. Consequence: with A, AT22 on any successor of a
  card with a hot seat carries the clause. No row reaches it (RB and RN
  have no hot seat; RHK's successor keeps no root-made seat). Built for A
  (`hot_h.is_some()`).
- **N-Q2. When the roles are read for AT22 and AT29** (SPEC L22458-22464,
  <replaced seats> by "a `creator` or `heir` role of the run"; AT29 by "a
  role `heir:` of the run"; both in step 8, while today's `create` parses
  `--role` only in step 10): (A) step 8 reads every `--role` value that
  parses and leaves the rest to step 10's refusal, today's text and
  place; (B) step 8 refuses a `--role` that does not parse, before AT22
  (today's refusal moved earlier on a `--supersedes` run). Recommend A:
  no refusal moves; a malformed role can only change AT22's form (both
  refuse, exit 1, nothing made) or leave out an AT29 line before step 10
  refuses the role. No row depends on it. Built for A.
- **N-Q3. `fj2_at80_new_root_lacks_hot_parent`'s fills** (TRACE: it runs
  "`fj2_at21_hot_parent_root_made`'s run of AT21's command", whose "…"
  leaves the roles to inference: section A's deferred minor r3 M8):
  this row fills "…" with the tip, `--role alice=creator:<P'>,<L1>
  --role bob=heir:<L1> --role gina=heir:<L3>` (RH's roles carried to the
  new letters: <L1> @1's and <L3> @3's from the command's `--seat-map`)
  and `--no-other-cards-on-these-paths`, and builds RH's addendum with
  RH's roles plus `gina=heir:G` (`fj2_common::rh_addendum_args`).
  (A) the lead aligns both rows on section A's resolution of r3 M8 (one
  helper; this row then calls A's); (B) both rows use this section's
  fills. Recommend A. Rows: `fj2_at80_new_root_lacks_hot_parent`,
  `fj2_at21_hot_parent_root_made`.

#### Deferred minors

- **r3 M5** (AT22's <kept seats> for `@<h>`): decided by step F's
  `kept_root_seats` (`@<h>` not in `--replace` beside a seed-replaced
  `@<p>` is kept), which AT22 uses: AT22 at step 8 refuses before AT83 at
  step 9. Fails closed; no row (no fixture has a root-made hot parent on a
  carry-over). Stays Minor.
- **r1 M14** (a carry-over successor privacy-replacing a root-made heir
  seat prints AT76 but no AT29): the spec limits AT29 to "a room
  successor" (L22516-22517); built so. Leaves Minor; not changed.
- **r1 M13** (`--keys "<NAME>_BAG_MK1_PLATES"` as one value), re-graded
  because this step changes the line (it adds <chain cards> on a
  new-root successor): measured on RBR, gina's bag's six plates in the
  one quoted value: exit 1, "mr: `--keys` value 1: key 1: its strings
  belong to 6 plates: give each plate as its own quoted value"; each as
  its own value: exit 0. Fails closed and names the fix; the gloss is
  fold I's, unchanged on every first card; this step does not change its
  grade. Stays Minor (the row fills each plate as its own value, as fold
  I's row fills its one).
- **r4 M4** (AT80 and AT83 print H-S's §5d source line in a new-root run
  without `--hot-child` or without `--replace @<h>`; J3 left it to the J2
  plan): decided within the spec: §5e defers only "AT80 … for
  `--hot-child <P'>:<len>`"; every other AT80 and AT83 is step 9's, §5d's
  text. Fails closed; following it passes. Stays Minor, unchanged.
- **r2 M1** and **r3 M8** (`fj2_newroot_carry_over_runs`'s fills and its
  command's network and sibling answer): fixed by E400 (step 1, section
  N's part).

#### Not covered

- T5 over the chain cards (N8, N9, N13) has no row and was not run: a
  test needs a chain card whose seat's declared fingerprint is a root's
  own master fingerprint while the run's keys do not derive from it
  (today's key comparison would refuse first). Compiled, and the order
  reviewed only.
- AT29 for `@<p>` (a kept `@<p>` on a room successor), AT22's hot clause
  (N-Q1) and AT22 for a kept `@<h>` (r3 M5): no row reaches them.
- <chain cards> are not shown needed by an exit code: measured, the
  filled T20 line of RB's new-root carry-over and RBR's filled heir plate
  check both exit 0 with RB's mk1 plates also when the line's `--card`
  part is removed (`mr verify` reports the kept seats "filled" either
  way); the rows' exact-text pins are the legs that fail if the lines
  lose them.
- The A-homed rows were measured with commands built by hand (A's AT21
  text is absent from this tree), not with A's code: the lead's assembled
  run is the check.

#### Machine checks (run by this section's author)

In `/scratch/code/shibboleth/mr-j2-sec-N` (detached at `aec6b2a7`;
toolchain clippy 0.1.85 (4d91de4e48 2025-02-17), `CARGO_BUILD_JOBS=8`,
`MR_REQUIRE_TOOLS=1`):
- From the base: `git checkout aec6b2a7 -- crates design`, then
  `plan-edits.py N-red.md --step R` (4 applied), `--step E` (1 applied),
  `plan-edits.py N-green.md --step N`: "applied 18 edit(s) of step N to 5
  file(s)"; `git diff` against the author's working tree: empty (the
  blocks are the measured code).
- At RED (R400 to R403, E400 on `aec6b2a7`): the 14 rows `14 tests run:
  1 passed, 13 failed` (`fj2_at80_kept_parent_not_deferred` passes).
- After N1 to N18: `cargo nextest run --locked --no-fail-fast`: `3969
  tests run: 3965 passed, 4 failed, 34 skipped` (failures as in *Step 5's
  run*); the checker over `rows.md`: rows homed at or before N that fail
  `fj2_at80_new_root_lacks_hot_parent`, `fj2_flag_root_letters_values`
  (both need step A), later `fj2_at22_privacy_replacement_runs`,
  `fj2_root_letters_no_seat`, other none. `cargo test --locked --doc`:
  ok; `cargo fmt --check`: exit 0; `cargo clippy --locked --all-targets
  -- -D warnings`: exit 0; `RUSTDOCFLAGS="-D warnings" cargo doc --locked
  --workspace --no-deps --document-private-items --all-features`: exit 0;
  `bash ci/repro/vendor-freshness.sh`: "vendor-freshness: OK"; `python3
  scripts/trace-quote-check.py`: "0 new, 194 allowlisted; 0 stale
  allowlist entries; 0 unparsed".
- The rows homed at N that others wrote, run at this tree:
  `fj2_at26_report_line`, `fj2_root_letters_printed_back`,
  `fj2_kit_later_card_line_and_at31`: pass. A's rows, each command built
  by hand per §5e (C's composer's parts, "…" filled with the tip, the
  row's roles, the sibling answer and the kept seats' keys): RBAc's
  (`fj2_at21_cosigner_seat_ordinary`, root `root_with_letters("E")`,
  ordinary F at @3): exit 0; RS2A's (`fj2_at21_no_live_root_seat`): exit
  1, last stderr line the `--hot-cold-seed` refusal, then with
  `--hot-cold-seed` exit 0 and AT26b "root-made seats none"; RH's
  addendum's (`fj2_at21_hot_parent_root_made`: fresh letters by §5e's
  rule give P' = C, @1 E, @3 F, the root {C, E, F}, `--replace @2
  --hot-child C:24 --first-hot-child C`, no seed C): exit 1 with the
  `--hot-cold-seed` refusal, then exit 0 (AT80 deferred, a root lists C);
  the same with R′ = {E, F} and @0's key unchanged
  (`fj2_at80_new_root_lacks_hot_parent`): exit 1, the root's prompt read,
  then exactly "mr: `--replace @2`: seat @2 is the hot seat, and its
  parent B (seat @0) is replaced on this card by C, so the successor takes
  a first hot child of C: give `--hot-child C:24 --first-hot-child C`,
  with seed C in `--seeds`, or with the new child's `--hot-record`,
  `--hot-key` (its records at the four account paths and at the new
  round's hot-seat path m/270028'/1'/34'), `--hot-parent-passphrase
  yes|no` and `--hot-parent-fp FP`, FP seed C's master fingerprint";
  RB8A's (`fj2_at21_eight_shapes`, RB8's blocks 0 … 6 then RBA's): exit
  0, AT9 "shape 7 (id 91224c62) of card 4fb85c9496e4759e: dropped by this
  card: …"; RBR (`fj2_at21_option2_runs`): exit 0, AT77 "seat @0: letter
  E replaces B, round 1: a new seed (seed replacement)", AT9's three lines
  in the row's order.
- Before this step's code (at `aec6b2a7`): RH's addendum's command (full
  root) is refused at step 9 by AT80's parent-replaced form (the
  deferral is what lets it pass); RHK's successor is refused at step 9 by
  AT80's parent-kept form (unchanged after N); the AT22 rows' commands
  read the root and are refused after its prompt by T11m (its no-seat and
  its general form), or exit 0 (`fj2_at22_new_root_added_seats_only`).

### Step 6: GREEN K, the move check T21 on a later card, the heir plate check, AT32, `mr child` (letter K)

#### Items

Spec status entry "Fold J, slice J2", **Build impact**; FOLLOWUPS
`mr-fold-j2-build` lines closed by this step's GREEN commit:

- **(10)**, **(10) r1**, **(10) r1-open**: AT28 (§5e *The move check T21
  on a later card*) and the successor's root rehearsal line (§5e *The
  successor's root rehearsal line*), their trigger (AT22's <kept seats>,
  a privacy replacement kept, `@<h>` aside) and <kept root letters> (only
  the root plates that made a kept letter). AT29 is step N's.
- **(10) r1-open `@<h>`**: the check is run (*Machine checks* M6): `create`
  accepts a hot seat numbered below its parent's, so the row is asked for
  (*Candidate J2-PLAN-OPEN questions*, K-Q2); this step prints no AT28 and
  no rehearsal line there (measured). The line stays open until the
  owner gives the fixture.
- **(11)**, **(11) N1**: `mr child`: AT27 on a successor or an addendum,
  AT20's way out.
- **(13)**, **(13) r1** (all but the new-root half, step N's): the heir
  plate check on a later card, a room successor's added seats included.
- **(14)**: AT32 as `create --addendum-to`'s last stdout line.
- **(19)**, K's share: `fi_mr_child_letter_outside_mask_usage` (R503).
  Every J1 test asserting `create --addendum-to`'s stdout whole or its
  last line: **none exists** (measured: with AT32 and every K line
  printed, the whole suite at `aec6b2a7` + K fails no J1 test; the one
  J1-era test K's code breaks is `m12_fold_usage_error_closed_list`,
  whose `child.rs` usage site AT20 moves; K13 updates it).

#### What exists (at `aec6b2a7`, the starting commit; grep-resolved)

- `crates/mr-cli/src/create.rs`: `run_numbered` (L1960); `root_mode`
  (L2021); `kc.own_wallet = c.header.own_wallet.clone();` (L4031), right
  after the `kc.later = Some(chainrun::later_kits(…))` block; the later
  card's closing lines `if let Some(ch) = chain.as_ref() {` (L4656):
  `order_of_an_addition` (L4659), or `order_of_a_successor` then `at14`
  (L4669), then AT4 and AT5; the root day-0 checks
  `rootrun::checklist_lines(&roots, …)` (L4887); `r.line("closing
  checklist:")` (L4926); the run's end `Ok(crate::exit_codes::SUCCESS)`
  (L4935); `typed_j` (L703).
- `crates/mr-cli/src/create/chainrun.rs`: `ChainRun` (L55: `kind`,
  `cards`, `chain`, `m`, `used`, `changed`, `hot`, `root_made`);
  `RootMade` (L124: `letters`, `seats`); `kept_root_seats` (L202) and
  `kept_root_letters` (L228), step F's, dead code until this step;
  `ChainHot` (L282: `h`, `p_seat`); `hot_seat_of` (L1586); `successor`'s
  `--replace` seats kept below `m` (L1095) and a room successor's changed
  seats `(0..m)` (L1099).
- `crates/mr-codec/src/chain_text.rs` (step C): `at28` (L1994),
  `successor_rehearsal_line` (L2006), `at27` (L2017), `at20` (L2023),
  `AT32` (L2033), `chain_cards` (L171); `crates/mr-codec/src/error.rs`:
  `heir_plate_check_chain` (L728).
- `crates/mr-codec/src/kits.rs`: `KitCard::at5_lines` (L831), the
  struct's last field; `KitCard::new` (L1093); `kit_notes` (L2725) ends
  with `notes.extend(seeds::block_table());` (L3113); `RoleDecl::lists_letter`
  (L183); `check_roles` refuses a role listing the hot child's letter
  (L2318), so no role lists `@<h>`'s letter.
- `crates/mr-cli/src/child.rs`: `run_checks` (L86): the mask refusal
  "this root's mask does not list {}" (L118), the fingerprints read from
  the positional card alone (L165), T17's "letter {lc} is on no seat of
  this card" (L218) under "Then each letter." (L211).
- `crates/mr-cli/src/common.rs`: `chain_seating_card` (L714), §5d *Its
  unused parent seats* for a chain run (an addendum's unused parent seat
  takes the fingerprint the first other card of its group declares).
- `crates/mr-cli/src/create/rootrun.rs`: `RootRun::kit_root` (L68, its
  `letters`: each root child's letter); `checklist_lines` (L890).
- `crates/mr-cli/tests/m12_fold_e45.rs`: the closed list's entry
  `("child.rs", "this root's mask does not list {}")` (L142).

#### What to build

Apply K1 to K13 (below); nothing else. Every printed text is step C's
function (the spec's literal); this step only decides when and where it
prints. In order:

1. **K1** (`chainrun.rs`, appended): `live_letter`, `replace_on_card`,
   `seed_replaced` (private), and `pub(crate)`:
   - `t21_letters(a: &CreateArgs, run: &ChainRun, card: &Card) -> Vec<u8>`:
     AT28's <kept root letters>, empty when AT28 does not print. Empty
     without `--root-letters`. The kept root-made seats: on an addendum,
     `run.root_made.seats` below `run.m`; on a successor,
     `kept_root_seats(&root_made.seats, m, &used, &seed_replaced,
     &replace_on_card, hot)` with `hot` = `run.hot`'s `(h, p_seat)`.
     `@<h>` is `hot_seat_of(&run.cards[0].card)` (the `--addendum-to` or
     `--supersedes` card's hot seat). When every kept seat is `@<h>` (or
     none is kept): empty. Else `kept_root_letters(letters,
     &card.seat_letters)`, ascending. A seed replacement is a `--replace`
     seat on the new card, but `@<h>`, whose letter on the new card is not
     its live letter (the first live card given that has the seat).
   - `rehearsal_letters(a, run, card, root_mode: bool) -> Vec<u8>`:
     `t21_letters` on a successor without `--root -`; empty on an
     addendum and in a `--root` run (a new-root successor prints today's
     first-card line instead).
   - `heir_check_lines(a, run, card, roles, network, words_printed:
     &BTreeSet<u8>) -> Vec<String>`: the seats whose seed is new on the
     card: an addendum's `run.changed`; a room successor's seats with no
     live letter (the seats it adds) and its seed replacements; a
     carry-over's seed replacements; never `@<h>`, never a privacy
     replacement. For each such seat ascending whose letter is not in
     `words_printed`, and each `heir` role listing its letter in `--role`
     order: `error::heir_plate_check_chain(name, net, set_id, chain)`
     (`set_id` the new card's, `chain` every chain card's strings in run
     order, AT4's <chain cards>); a line equal to one already listed is
     left out (K-Q1).
2. **K2, K3, K4** (`kits.rs`): field `KitCard::successor_rehearsal:
   Vec<u8>` (empty by default, in `KitCard::new`); `kit_notes` pushes
   `chain_text::successor_rehearsal_line(card.network,
   &card.successor_rehearsal)` after the block table, the notes' last
   line, in each kit whose role is `creator`, when the field is not empty
   (spec: "as the last line of the kit notes of each kit whose role is
   `creator`"; §7's placement rule orders nothing after the block table,
   so the last line is after it).
3. **K5** (`create.rs`, before `kc.own_wallet = …`): on a chain run,
   `kc.successor_rehearsal = chainrun::rehearsal_letters(a, ch, &c,
   root_mode)`.
4. **K6** (`create.rs`): right before the order of an addition or of a
   successor, when `chainrun::t21_letters(a, ch, &c)` is not empty, one
   stdout line `chain_text::at28(&kept, network, &strings, &chain)`
   (`strings` the new card's strings, bare; `chain` each chain card's
   strings in run order).
5. **K7** (`create.rs`): right after the order of an addition, or after
   AT14 on a successor, `chainrun::heir_check_lines(…)` on stdout, one
   line each, `words_printed` every letter of every root's `kit_root()`
   (empty without `--root`).
6. **K8** (`create.rs`, before the run's `Ok(crate::exit_codes::SUCCESS)`):
   on an addendum, the stdout line `chain_text::AT32`, after the closing
   checklist and every other stdout line (an `--addendum-to` run is never
   a `--root` run past step 7: AT21, step A).
7. **K9, K11** (`child.rs`): with `--card`, after the chain checks, the
   fingerprints the per-seat lines read are
   `common::chain_seating_card(&cards, 0, network).seats.fingerprints`
   (cards: the positional card, then each `--card`), so an addendum's
   unused parent seat takes the fingerprint a card given declares there
   (§5d *Its unused parent seats*, "in every verb"; TRACE
   `fj2_t21_at28_addendum_runs`: "seat @1, unused by RA's shape, takes
   RN's fingerprint"). Without `--card`: the positional card's, as today.
8. **K10** (`child.rs`): a `--letters` letter outside the mask: usage,
   `chain_text::at20(n, &mask_letters)`, at today's place (before the
   passphrase prompt).
9. **K12** (`child.rs`): when the positional card's link is set (a
   successor or an addendum), a selected letter on no seat prints
   `chain_text::at27(l)` in place of T17's line and sets neither `failed`
   nor `checked`; a first card keeps T17. The exit rule is unchanged.
10. **K13** (`m12_fold_e45.rs`): AT20's usage site is now found by the
    first literal after it, the passphrase prompt "the root's passphrase
    (empty for none; not shown):".

**New wordings:** none (every printed text is the spec's, through step C's
functions; the code comments are not printed).

#### The interface (assumptions about steps A and N)

- **N's skip.** K leaves out of the later-card heir plate check every new
  seed seat whose letter a root of the run made (`RootRun::kit_root()`'s
  letters), which on a new-root successor are exactly the heir seats
  whose words it printed (spec §5e: "A new-root successor prints, for
  each heir seat whose words it printed, today's line with <chain cards>
  added, in today's place, in place of this line; any other heir seat
  whose seed is new gets this line"); N prints their day-0 line in
  `rootrun::checklist_lines`. If N's "The interface" names another
  field or function, the lead swaps `words_printed` in K7 for it; the
  rule stays.
- **A's AT18 line 4** (row `fj2_heir_check_room_successor_added_seat`):
  K's row takes AN0's printed command from the stderr line beginning
  "Then run `mr create --supersedes" (AT18 is a refusal) and fills
  `@3=KEY`, `@3=WORD1`, `<file>` and "…" as `fj2_at18_slots_runs` does
  (TRACE). It assumes A prints line 4 with C's `successor_command`
  (tokens `@3=KEY`, `@3=WORD1`, `<file>`, `…`).
- K calls no code of A or N; its FIND blocks in `create.rs` are the
  later card's closing lines, which A and N leave alone (their briefs).

#### Rows homed here

| Row | Home | What makes it pass |
|---|---|---|
| `fj2_t21_at28_addendum` | K | K1 (`t21_letters`), K6 |
| `fj2_t21_at28_addendum_runs` | K | K6; K9, K11 (RN's fingerprint at RA's unused @1) |
| `fj2_t21_at28_successor_runs` | K | K1, K6; K12 (AT27 for D on RS) |
| `fj2_t21_at28_privacy_only` | K | K1 (privacy replacements kept), K6, K2 to K5 |
| `fj2_child_at27_successor` | K | K12 |
| `fj2_child_at27_addendum` | K | K12; K9, K11 (RA's leg) |
| `fj2_child_at20_text` | K | K10 |
| `fj2_t21_rehearsal_line_successor` | K | K1 (`rehearsal_letters`), K2 to K5 |
| `fj2_t21_two_roots` | K | K1, K6, K2 to K5, K12 |
| `fj2_t21_unused_root_plate` | K | K1, K6, K2 to K5, K12 |
| `fj2_t21_hot_seat_only_kept` | K | K1 (`t21_letters`: no root letter on RHBR), K2 to K5 (J2-PLAN-OPEN Q3 = A; R504, R505) |
| `fj2_at32_last_line` | K | K8 |
| `fj2_heir_check_successor` | K | K1 (`heir_check_lines`), K7 |
| `fj2_heir_check_addendum` | K | K1, K7 |
| `fj2_heir_check_room_successor_added_seat` | K | K1 (a room successor's added seat), K7; needs step A's AT18 line 4 |
| `fi_mr_child_letter_outside_mask_usage` | K | K10 (R503) |
| `fj2_root_letters_no_seat` (F) | K | K6 (its AT28 legs; measured: passes after K) |
| `fj2_at21_option1_runs` (A) | K | K6 on the addendum AT21 (1) composes (measured with a hand-built command: AT28 "letter B", `--card <RB's strings>`, exit 0 run) |
| `fj2_at22_privacy_replacement_runs` (N) | K | K1, K6 (measured with the row's command: AT77, AT28 "letter B", `--card <RB's strings>`, `letter B: matched`) |

#### The edits of step 6 (letter K)

#### Edit K1: `crates/mr-cli/src/create/chainrun.rs` (append)

````rust

// ---- fold J slice J2: the move check T21, the heir plate check (plan step K)

/// The live chain's letter at card seat `i`: the letter of the first live
/// card given (not retired, not a duplicate) that has the seat; `None` for
/// a seat no live card has (one this run's addendum or room successor adds).
fn live_letter(run: &ChainRun, i: u8) -> Option<u8> {
    (0..run.cards.len())
        .filter(|&k| !run.chain.is_retired(k) && run.chain.dup_of(k).is_none())
        .find_map(|k| run.cards[k].card.seat_letters.get(usize::from(i)).copied())
}

/// The `--replace` seats on the new card (`m` of them), as `successor`
/// reads them (a seat a room successor drops is left out).
fn replace_on_card(a: &CreateArgs, run: &ChainRun) -> BTreeSet<u8> {
    a.replace
        .iter()
        .filter_map(|v| super::typed_j(v))
        .filter_map(|i| u8::try_from(i).ok())
        .filter(|&i| i < run.m)
        .collect()
}

/// The seats of a successor that are seed replacements (spec §5d *Which
/// replacement `create` read*): each `--replace` seat on the new card but
/// `@<h>` whose letter on `card` (the new card) is not its live letter.
fn seed_replaced(a: &CreateArgs, run: &ChainRun, card: &Card, h: Option<u8>) -> BTreeSet<u8> {
    replace_on_card(a, run)
        .into_iter()
        .filter(|&i| Some(i) != h)
        .filter(|&i| card.seat_letters.get(usize::from(i)).copied() != live_letter(run, i))
        .collect()
}

/// AT28's `<kept root letters>` (spec §5e *The move check T21 on a later
/// card*), or empty when AT28 does not print: the run was given
/// `--root-letters` and the new card `card` keeps a root-made seat other
/// than `@<h>` (on an addendum every root-made seat on the card; on a
/// successor each that AT22's `<kept seats>` counts, [`kept_root_seats`]).
/// The letters are every letter of `--root-letters` that a seat of `card`
/// has ([`kept_root_letters`]), ascending. `@<h>` is the hot seat of the
/// `--addendum-to` or `--supersedes` card.
pub(crate) fn t21_letters(a: &CreateArgs, run: &ChainRun, card: &Card) -> Vec<u8> {
    let Some(letters) = run.root_made.letters.as_ref() else {
        return Vec::new();
    };
    let h = hot_seat_of(&run.cards[0].card);
    let kept: BTreeSet<u8> = match run.kind {
        Kind::Addendum => run
            .root_made
            .seats
            .iter()
            .copied()
            .filter(|&i| i < run.m)
            .collect(),
        Kind::CarryOver | Kind::Room => kept_root_seats(
            &run.root_made.seats,
            run.m,
            &run.used,
            &seed_replaced(a, run, card, h),
            &replace_on_card(a, run),
            run.hot.as_ref().map(|x| (x.h, x.p_seat)),
        ),
    };
    if kept.iter().all(|&i| Some(i) == h) {
        return Vec::new();
    }
    kept_root_letters(letters, &card.seat_letters)
        .into_iter()
        .collect()
}

/// The successor's root rehearsal line's `<kept root letters>` (spec §5e
/// *The successor's root rehearsal line*): [`t21_letters`] on a
/// `--supersedes` run without `--root -` (`root_mode` false); empty on an
/// addendum, on a new-root successor (which prints today's first-card line
/// for its new root instead) and when AT28 does not print.
pub(crate) fn rehearsal_letters(
    a: &CreateArgs,
    run: &ChainRun,
    card: &Card,
    root_mode: bool,
) -> Vec<u8> {
    if run.kind == Kind::Addendum || root_mode {
        return Vec::new();
    }
    t21_letters(a, run, card)
}

/// The heir plate checks on a later card (spec §5e *New seats and replaced
/// seats*, "The heir plate check on a later card"), in print order: for
/// each seat of `card` whose seed is new on it (an addendum's new seat, a
/// seat a room successor adds, a seed replacement; never a privacy
/// replacement, never `@<h>`), ascending, and each `heir` role of `roles`
/// that lists its letter, in `--role` order, the line
/// `error::heir_plate_check_chain` (\<chain cards\> AT4's), each distinct
/// line once. A seat whose letter is in `words_printed` (a new-root
/// successor's heir seat whose words it printed: its day-0 heir line stands
/// in for this one, plan step N) is left out.
pub(crate) fn heir_check_lines(
    a: &CreateArgs,
    run: &ChainRun,
    card: &Card,
    roles: &[mr_codec::kits::RoleDecl],
    network: Network,
    words_printed: &BTreeSet<u8>,
) -> Vec<String> {
    let h = hot_seat_of(&run.cards[0].card);
    let new_seeds: BTreeSet<u8> = match run.kind {
        Kind::Addendum => run.changed.clone(),
        Kind::Room => (0..run.m)
            .filter(|&i| Some(i) != h && live_letter(run, i).is_none())
            .chain(seed_replaced(a, run, card, h))
            .collect(),
        Kind::CarryOver => seed_replaced(a, run, card, h),
    };
    let chain: Vec<Vec<String>> = run.cards.iter().map(|c| c.strings.clone()).collect();
    let net = network.to_string();
    let set_id = card.set_id().to_hex();
    let mut out: Vec<String> = Vec::new();
    for i in new_seeds {
        let Some(&l) = card.seat_letters.get(usize::from(i)) else {
            continue;
        };
        if words_printed.contains(&l) {
            continue;
        }
        for role in roles
            .iter()
            .filter(|x| x.role == mr_codec::kits::Role::Heir && x.lists_letter(l))
        {
            let line = mr_codec::error::heir_plate_check_chain(&role.name, &net, &set_id, &chain);
            if !out.contains(&line) {
                out.push(line);
            }
        }
    }
    out
}
````

#### Edit K2: `crates/mr-codec/src/kits.rs` (replace)

````rust
    pub at5_lines: Vec<(u8, String)>,
}
````

````rust
    pub at5_lines: Vec<(u8, String)>,
    /// The successor's root rehearsal line's `<kept root letters>` (spec
    /// §5e *The successor's root rehearsal line*; fold J slice J2): when not
    /// empty, the line is the last of the notes of each kit whose role is
    /// `creator`. `create` fills it on a `--supersedes` run without `--root
    /// -` given `--root-letters` whose card keeps a root-made seat other than
    /// `@<h>`; empty by default: no line.
    pub successor_rehearsal: Vec<u8>,
}
````

#### Edit K3: `crates/mr-codec/src/kits.rs` (replace)

````rust
            at5_lines: Vec::new(),
        }
````

````rust
            at5_lines: Vec::new(),
            successor_rehearsal: Vec::new(),
        }
````

#### Edit K4: `crates/mr-codec/src/kits.rs` (replace)

````rust
    notes.extend(seeds::block_table());
    Ok(notes)
````

````rust
    notes.extend(seeds::block_table());
    // Spec §5e *The successor's root rehearsal line* (fold J slice J2): the
    // last line of each creator kit's notes.
    if r.role == Role::Creator && !card.successor_rehearsal.is_empty() {
        notes.push(crate::chain_text::successor_rehearsal_line(
            card.network,
            &card.successor_rehearsal,
        ));
    }
    Ok(notes)
````

#### Edit K5: `crates/mr-cli/src/create.rs` (insert-before)

````rust
    kc.own_wallet = c.header.own_wallet.clone();
````

````rust
    // Spec §5e *The successor's root rehearsal line* (fold J slice J2): the
    // creator kits' last note line on a `--supersedes` run without `--root -`.
    if let Some(ch) = &chain {
        kc.successor_rehearsal = chainrun::rehearsal_letters(a, ch, &c, root_mode);
    }
````

#### Edit K6: `crates/mr-cli/src/create.rs` (replace)

````rust
    if let Some(ch) = chain.as_ref() {
        let d = c.digest().to_hex();
````

````rust
    if let Some(ch) = chain.as_ref() {
        let d = c.digest().to_hex();
        // AT28, right before the order (spec §5e *The move check T21 on a
        // later card*; fold J slice J2).
        let kept_root = chainrun::t21_letters(a, ch, &c);
        if !kept_root.is_empty() {
            let given: Vec<Vec<String>> = ch.cards.iter().map(|x| x.strings.clone()).collect();
            r.line(mr_codec::chain_text::at28(
                &kept_root, network, &strings, &given,
            ));
        }
````

#### Edit K7: `crates/mr-cli/src/create.rs` (replace)

````rust
            r.line(mr_codec::chain_text::at14(&old_set_id, &d));
        }
````

````rust
            r.line(mr_codec::chain_text::at14(&old_set_id, &d));
        }
        // The heir plate checks, right after the order (after AT14 on a
        // successor; spec §5e *New seats and replaced seats*; fold J slice
        // J2). A new-root successor's heir seats whose words it printed get
        // their day-0 line instead (plan step N).
        let words_printed: BTreeSet<u8> = roots
            .iter()
            .flat_map(|x| x.kit_root().letters.into_iter().map(|(l, _)| l))
            .collect();
        r.lines(chainrun::heir_check_lines(
            a,
            ch,
            &c,
            &roles,
            network,
            &words_printed,
        ));
````

#### Edit K8: `crates/mr-cli/src/create.rs` (insert-before)

````rust
    Ok(crate::exit_codes::SUCCESS)
}
````

````rust
    // AT32, `create --addendum-to`'s last line on stdout (spec §5e *New
    // seats and replaced seats*; fold J slice J2).
    if chain
        .as_ref()
        .is_some_and(|ch| ch.kind == chainrun::Kind::Addendum)
    {
        r.line(mr_codec::chain_text::AT32);
    }
````

#### Edit K9: `crates/mr-cli/src/child.rs` (replace)

````rust
    // Spec §5d: with `--card`, the chain's checks run before the root prompt.
    if !a.chain.is_empty() {
        let cards = crate::common::read_chain_cards(&a.card, &a.chain, network)?;
        crate::common::chain_checks(&cards, crate::common::ChainUse::Refuse, r)?;
    }
````

````rust
    // Spec §5d: with `--card`, the chain's checks run before the root prompt.
    // An addendum's unused parent seats then take the fingerprint a card
    // given declares there (spec §5d *Its unused parent seats*, "in every
    // verb"; fold J slice J2, AT28 on an addendum).
    let mut chain_fps: Option<Vec<Option<bitcoin::bip32::Fingerprint>>> = None;
    if !a.chain.is_empty() {
        let cards = crate::common::read_chain_cards(&a.card, &a.chain, network)?;
        crate::common::chain_checks(&cards, crate::common::ChainUse::Refuse, r)?;
        chain_fps = Some(
            crate::common::chain_seating_card(&cards, 0, network)
                .seats
                .fingerprints,
        );
    }
````

#### Edit K10: `crates/mr-cli/src/child.rs` (replace)

````rust
                return Err(Failure::usage(format!(
                    "this root's mask does not list {}",
                    letter_char(n)
                )));
````

````rust
                // AT20 (spec §5e *`mr child --letters` outside the mask*).
                let listed: Vec<u8> = (1..=15u8).filter(|l| mask & (1 << (15 - l)) != 0).collect();
                return Err(Failure::usage(mr_codec::chain_text::at20(n, &listed)));
````

#### Edit K11: `crates/mr-cli/src/child.rs` (replace)

````rust
    let fps = &card.card_seats().fingerprints;
````

````rust
    let fps = &chain_fps.unwrap_or_else(|| card.card_seats().fingerprints.clone());
````

#### Edit K12: `crates/mr-cli/src/child.rs` (replace)

````rust
    // Then each letter.
    let mut failed = false;
    let mut checked = false;
    for l in &selected {
        let lc = letter_char(*l);
        let of: Vec<&(usize, u8, Seat)> = seats.iter().filter(|s| s.1 == *l).collect();
        if of.is_empty() {
````

````rust
    // Then each letter. On a successor or an addendum (its link set), a
    // letter on no seat was replaced: AT27, neither failed nor checked (spec
    // §5e *`mr child --check` on a successor*).
    let later_card = card.header.link.is_some();
    let mut failed = false;
    let mut checked = false;
    for l in &selected {
        let lc = letter_char(*l);
        let of: Vec<&(usize, u8, Seat)> = seats.iter().filter(|s| s.1 == *l).collect();
        if of.is_empty() && later_card {
            r.line(mr_codec::chain_text::at27(*l));
        } else if of.is_empty() {
````

#### Edit K13: `crates/mr-cli/tests/m12_fold_e45.rs` (replace)

````rust
        ("child.rs", "this root's mask does not list {}"),
````

````rust
        // Fold J slice J2 (spec §5e *`mr child --letters` outside the
        // mask*): AT20 (`mr_codec::chain_text::at20`), found by the first
        // literal after it (the passphrase prompt).
        (
            "child.rs",
            "the root's passphrase (empty for none; not shown):",
        ),
````

#### Step 6's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step K
```

Expected: `plan-edits: applied 13 edit(s) of step K to 5 file(s)`. Then run:

```sh
cargo build --locked --all-targets > target/gate/K-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/K-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/K-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/K-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/K.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/K.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
R='fj2_t21_at28_addendum|fj2_t21_at28_addendum_runs|fj2_t21_at28_successor_runs|fj2_t21_at28_privacy_only|fj2_child_at27_successor|fj2_child_at27_addendum|fj2_child_at20_text|fj2_t21_rehearsal_line_successor|fj2_t21_two_roots|fj2_t21_unused_root_plate|fj2_at32_last_line|fj2_heir_check_successor|fj2_heir_check_addendum|fj2_heir_check_room_successor_added_seat|fi_mr_child_letter_outside_mask_usage|fj2_root_letters_no_seat|fj2_at21_option1_runs|fj2_at22_privacy_replacement_runs'
cargo nextest run --locked -p mr-cli --no-fail-fast -E "test(/(^|::)($R)\$/)" > target/gate/K-rows.log 2>&1; echo "rows exit $?"
grep -E '^ +Summary' target/gate/K-rows.log
S=K; python3 - "$S" target/gate/K.log <<'PY'
import re, sys
order = "CFANKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j2.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(f[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 100` (rows homed at P fail),
`trace-quote exit 0`, `rows exit 0` with `18 tests run: 18 passed` (the
18 rows homed at K, matched by exact name; a short count is a FAIL), and
the script's last line `step-ok`. Measured by this section's author with
K alone on `aec6b2a7` + K's RED (no step A or N): `3969 tests run: 3967
passed, 2 failed, 34 skipped`, the two failures
`fj2_flag_root_letters_values` (home A: A's AT21) and
`fj2_heir_check_room_successor_added_seat` (needs A's AT18 line 4; its
successor command composed by hand as A's would print it, *Machine
checks* M4, passes every leg); the exact-name run there: `16 tests run:
15 passed, 1 failed` (the two A and N rows absent). Any `step-FAIL`: fix
this step's code; a failure this step's text does not explain: stop and
ask. Then:

```sh
git add -A crates
git status --short | grep -vE '^(A|M|D)  crates/'; echo "unexpected: $?"
git commit -m "GREEN K: fold J slice J2, the move check T21, the heir plate check, AT32, mr child" -m "Plan design/PLAN_build_fold-j2.md step 6. $(grep -E '^ +Summary' target/gate/K.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- A K block does not apply (its FIND or ANCHOR is not found once): an
  earlier step's block changed the same lines; stop and ask (never edit
  the FIND).
- `fj2_heir_check_room_successor_added_seat` fails at "AT18's line 4" (no
  stderr line beginning "Then run `mr create --supersedes"), or its fill
  leaves a token `KEY`, `WORD1`, `<file>` or `…`: A prints line 4 in
  another form; stop and ask.
- `fj2_heir_check_new_root_successor` (home N) passes at N but fails
  after K with a second "before sealing" line for an heir seat whose
  words N printed: N's skip is not `RootRun::kit_root()`'s letters (*The
  interface*); stop and ask.
- A test other than a row homed after K fails: stop and ask.

#### Author choices

- The heir plate check prints right after the order of an addition (after
  AT14 on a successor), on its own stdout line, not as a bullet of the
  "closing checklist:" list (deferred minor r1 M9, below).
- `mr child`'s chain fingerprints come from `common::chain_seating_card`
  (J1's reading of §5d *Its unused parent seats* for every other verb),
  not a new reading.
- Placement: K's new functions are appended to `chainrun.rs` (no new
  module line in `create.rs`), the rehearsal letters reach `kits.rs`
  through a new `KitCard` field, set right before `kc.own_wallet`.
- Row reading, `fj2_child_at27_successor` ("no other line after it but
  the procedure-end wipe clause and the check-now line"): `mr child`
  prints AT27 on stdout and the two clauses on stderr, so the row pins
  that stdout ends with AT27, that stderr ends with the two clauses (§5c
  literals) and that stderr holds no "mr: " line.
- Row reading, `fj2_heir_check_addendum` and
  `fj2_heir_check_room_successor_added_seat` ("the plates the kit sheet
  lists for dan's kit"): every mk1 plate dan's sheet lists, its main list
  and its "if this kit is new to this set" list (dan is new), each minted
  from the line the run prints, a placeholder `XPUB` filled with the
  fixture record's xpub, one `--keys` value each (as fold I's
  `fi_checklist_j1_heir_plate_check_passes` fills it). The rows pin the
  sheet lines they read.
- Row reading, `fj2_heir_check_successor` ("FX1.B's @0 plate of RN"):
  RN's "kit mk1 plate for seat @0:" plate (`Made::plate(0)`).
- `<i>` in "child of this root at index <i>" is filled from the BIP-85
  chain of the fixture root (`fj2_common::fx_index`), as
  `root_fixtures::child_seed` derives the fixtures' children.

#### Candidate J2-PLAN-OPEN questions

- **K-Q1, the heir plate check for one heir with several new seats, or one
  letter several heirs list** (spec §5e *New seats and replaced seats*,
  "for each seat of the new card whose seed is new on this card … and
  whose letter a role `heir:` lists, one line"; L22657-22668 at
  `aec6b2a7`). The line names the heir, not the seat: an heir role
  listing two new seats gives two identical lines, and a letter two heir
  roles list gives one line naming which heir? (A) one line per seat and
  per heir role listing its letter, each distinct line once (seats
  ascending, then `--role` order); (B) one line per seat, the first heir
  role in `--role` order; (C) one line per seat, duplicates kept.
  Recommendation: A: each heir seals one bag and needs the line once,
  and every heir whose bag holds a new seed gets it; nothing changes for
  one heir with one new seat, the only case the rows reach. Built as A.
  Rows: none depend on it (every row has one new heir seat).
  **Answered A** (§3.2 Q12).
- **K-Q2, the `@<h>`-only row** (FOLLOWUPS `mr-fold-j2-build` (10)
  r1-open `@<h>`; spec §5e *The move check T21 on a later card*, "When
  the only root-made seat the new card keeps is `@<h>` … AT28 does not
  print"). Measured (*Machine checks* M6): `create` accepts a hot seat
  numbered below its parent's, in both an ordinary and a `--root` first
  card, and a room successor dropping `@<p>` exits 0. The line says the
  build "adds a row … and stops to ask for the fixture". Proposed fixture
  **RHB**: `mr create --network testnet --shapes RHB.shapes --root -
  --root-first-card --seat-map hot,C,B --hot-child B:24 --hot @0
  --first-hot-child B --keys @1=C1r0 @2=FX5.B2r0 --role alice=creator:B,C
  --no-other-cards-on-these-paths`, stdin FX5, `RHB.shapes` one block
  `template wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`,
  `slots none`; and its room successor **RHBR**: `mr create --network
  testnet --supersedes RHB --no-other-addenda --room 16 --shapes
  RHBR.shapes --keys @1=C1r1 --role alice=creator:B,C --hot-child B:24
  --seeds "<FX5.B words>" --root-letters B --no-other-cards-on-these-paths`,
  `RHBR.shapes` one block `template
  wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))`, `slots none` (it
  drops @2, B; prints "seat @0 (hot): child 24/0 of B (letter I) kept,
  round 1: …" and "seat @2 (letter B): dropped by this card"). Proposed
  row `fj2_t21_hot_seat_only_kept` (file `fj2_t21.rs`, home K): "RHBR:
  exit 0; no line beginning \"before you engrave this card\"; no kit
  notes line beginning \"rehearse yearly, on the offline computer: `mr
  child --check --network testnet MR1_CARD`, typing in turn\"". (A) this
  fixture and row; (B) another fixture the owner names; (C) no row (the
  case is pinned by code review only). Recommendation: A (measured: K's
  code prints neither line on RHBR). Rows: the new row only.
  **Answered A** (§3.2 Q3): the fixture and row are RED edits R504 and
  R505, homed here.
- **K-Q3 ⚠ (possible Important), the bag's plates in one quoted value on a
  later card** (spec §5e *The heir plate check on a later card*:
  `--keys \"<NAME>_BAG_MK1_PLATES\"`, glossed "that bag's mk1 plates";
  deferred minor r1 M13, step N's, which K's line now prints on every
  later card). On a later card an heir's bag usually holds several mk1
  plates (dan's sheet in `fj2_heir_check_addendum` lists three, in the
  room successor six). Filled as printed, inside its one pair of quotes,
  the command is refused: measured, `mr verify` exits 1 with "mr:
  `--keys` value 1: key 1: its strings belong to 3 plates: give each
  plate as its own quoted value" (fails closed, names the fix). By the
  likelihood test this is a printed command that fails as filled in a
  typical case, so not Minor. (A) keep the frozen text; the rows fill one
  value per plate (fold I's convention) and the refusal guides the user;
  file the gloss for the next spec PR; (B) the owner rules a spec
  erratum: print `--keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\"`
  (as T20's line prints `\"KEY_1\" \"KEY_2\"`), in C's
  `heir_plate_check_chain` and fold I's `heir_plate_check` together.
  Recommendation: ask the owner; K builds A (no text change), and B
  changes only step C's function and the rows' expected literals. Rows:
  `fj2_heir_check_*`, `fj2_heir_check_new_root_successor` (N).
  **Answered B** (§3.2 Q2): built by step C's C5 and the rows' RED
  edits; K's code calls `heir_plate_check_chain` unchanged.

#### Deferred minors

| Item (FOLLOWUPS) | Owner phase | This step |
|---|---|---|
| r1 M6 (§7 `mr child`'s "(T17; on a successor, AT27, §5e)" omits the addendum case) | J2 plan | Left Minor: K follows §5e, which names the addendum (K12; row `fj2_child_at27_addendum`); §7's sentence is spec text. |
| r1 M7 (AT27's "replaced on this card" for a letter a room successor dropped) | J2 build | Decided within the spec: §5e's rule is "a letter … that no seat of the card has", with no exception, so a dropped letter prints AT27 too (K12); its wording stays Minor. |
| r1 M9 (the heir plate check's place: "in the closing checklist" and "right after the order") | J2 plan | Decided: right after the order of an addition, after AT14 on a successor, on its own stdout line before AT4 (K7). The rows pin that place ("right after AT14, exactly"); "in the closing checklist" is read as among the run's closing instructions (the order's lines), which the line follows; no text both readings require is lost. |
| r1-open m2 (a plate AT28 does not name gives exit 1 and the passphrase remedy) | J2 plan | Left Minor: fails closed; AT28 names only the plates that made a kept letter (K1; row `fj2_t21_unused_root_plate` pins the exit 1 and AT27 lines). |
| r2 M9 (no row for a successor whose only kept root-made seat is `@<h>`) | J2 build | Measured: the case exists; K-Q2 asks for the fixture; K prints no AT28 and no rehearsal line there. |
| r2 N2 (`fj2_child_at27_successor` names "the check-now line") | J2 plan | Decided: §5c's "what a `--check` run adds to the clause", pinned literally (`fj2_common::CHECK_NOW`). |
| r2 design concern (AT28's failure remedy loops on a later card) | J2 plan | Left: frozen text; no behaviour of K's depends on it. |
| ratify nit 2 (`fj2_child_at27_addendum`'s Status column) | J2 plan | TRACE's column, the lead's; no effect on the row. |
| r1 M13 (N's; `--keys "<NAME>_BAG_MK1_PLATES"` one value) | J2 build | Re-graded Important (K-Q3, §3.2 Q2); answered B: closed by FOLLOWUPS `mr-fold-j2-plan-q2-heir-bag-plates`. |

#### Not covered

- `fj2_heir_check_room_successor_added_seat` did not run end to end: A's
  AT18 line 4 is not in K's worktree. Its successor command, composed by
  hand as C's `successor_command` prints it and filled as the row says,
  was run (M4): exit 0, the heir line exact, `mr verify` exit 0.
- `fj2_at21_option1_runs` (A) and `fj2_at22_privacy_replacement_runs` (N)
  were not run (A's and N's code); their AT28 legs were measured with
  hand-built commands (M5).
- N's skip (*The interface*) is an assumption until the lead reconciles
  it with N's interface.
- Whether K's FIND blocks still occur once after A's and N's blocks: each
  occurs once at `aec6b2a7`; the lead's assembled run decides.
- The `#[ignore]`d regtest rows were not run.

#### Machine checks (run by this section's author)

In `/scratch/code/shibboleth/mr-j2-sec-K` (rustc 1.85.0, `clippy 0.1.85
(4d91de4e48 2025-02-17)`, `CARGO_BUILD_JOBS=8 MR_REQUIRE_TOOLS=1`):

- M1 `python3 scripts/plan-edits.py K-red.md --step R` then `--step K` on
  `aec6b2a7`: `applied 4 edit(s) of step R to 4 file(s)`, `applied 13
  edit(s) of step K to 5 file(s)`; the tree equals the author's final
  commit (`git diff` 0 lines).
- M2 RED (`aec6b2a7` + R): fmt exit 0, clippy exit 0, `3969 tests run:
  3952 passed, 17 failed, 34 skipped` (the 15 K rows, each at its first
  J2 leg, and the starting commit's two).
- M3 GREEN (+ K): build exit 0, fmt exit 0, clippy exit 0, rustdoc exit 0,
  doctest exit 0, trace-quote exit 0, `3969 tests run: 3967 passed, 2
  failed, 34 skipped` (`fj2_flag_root_letters_values`, home A;
  `fj2_heir_check_room_successor_added_seat`, needs A); exact-name rows
  `16 tests run: 15 passed, 1 failed`.
- M4 AN0's room successor composed by hand (`--supersedes <N0>
  --no-other-addenda --network testnet --room 16 --keys @3=G3r0 --word1
  @3=G1 --shapes <N.shapes' blocks, A.shapes' block>`, A's roles with
  `dan=heir:G`, `--keys @0=B0r1 @1=C1r1 @2=F2r1 --hot-cold-seed`): exit
  0; the line after AT14 is the heir plate check with `--card <N0's
  strings>`; dan's sheet "  mk1 plates: seats @0, @1, @2" and "  if this
  kit is new to this set: mk1 plates: seat @0 (letter B, round 0), seat
  @1 (letter C, round 0), seat @2 (letter F, round 0)"; `mr verify` with
  those six plates: exit 0.
- M5 RBA without `--root -` (AT21 (1)'s addendum): AT28 "letter B" with
  `--card <RB's strings>` right before "1. Engrave this addendum", its
  run with FX5 exit 0, "letter B: matched"; `fj2_at22_privacy_replacement`'s
  command without `--root -` and `--root-first-card`: exit 0, AT77's
  privacy line for @0, AT28 "letter B" with `--card <RB's strings>`, run
  with FX5 exit 0, "letter B: matched".
- M6 the `@<h>` check: RHB (ordinary seeds and `--root -`) exit 0; RHBR
  exit 0 with K's code: 0 lines beginning "before you engrave this card",
  0 successor rehearsal lines.
- M7 the bag's plates in one quoted value (K-Q3): `mr verify` exit 1,
  "mr: `--keys` value 1: key 1: its strings belong to 3 plates: give each
  plate as its own quoted value"; one value per plate: exit 0.
- M8 before K9/K11, RA's AT28 command printed "seat @1: no fingerprint on
  the card (or `00000000`): not checked" and no "letter D: matched": J1's
  `mr child` did not apply §5d *Its unused parent seats* with `--card`.

<!-- Section P's GREEN region (letter P). Written and run by section P's
     author in /scratch/code/shibboleth/mr-j2-sec-P from c0716e04 (base
     d7447993); the lead numbers the step (the sixth GREEN step, after C, F,
     A, N, K). -->

### Step 7: GREEN P, `mr procedure`'s J2 pages, the root procedures and the guard (letter P)

#### Items

- Build impact **(15)** and **(15) r1**: `mr procedure` and `mr --help`
  print J2's three pages, "Adding a person (addendum)", "Replacing a
  seat" and "A new set when letters run out", after "The journal", in
  that order (`adding-a-person-addendum`, `replacing-a-seat`,
  `a-new-set-when-letters-run-out`); `mr_codec::error::FOLD_J_PAGES`
  extended to six, generated from §5e by `scripts/fold-i-clean-procedures.py
  --fold-j`, which now reads §5e too; `fi_help_prints_the_thirteen_procedures_word_for_word`
  extended (it stays `#[ignore]`d, "owed-to-build: mr-fold-j3-build (J3
  §5c help text)": the spec's §5c already carries J3's texts). The pages'
  `@I`, `@J` and the "Adding a person" page's `--no-other-addenda`
  sentence (r1 I12, I15) are §5e's text, printed as it gives them.
- Build impact **(16)** and **(16) r1**: `crates/mr-codec/src/root_procedures.in`
  (RPI) gets J2's four rewordings of §5c: the root plate paragraph and the
  "Later cards" paragraph (§5e *Texts J2 retires*), and `--root-first-card`
  in "The first sitting", step 5, and in its worked example (§5e *Texts J2
  amends*).
- Build impact **(17)**, the guard: row `fj2_root_outputs_gain_only_j2_lines`
  (its blocks and the base capture are RED's, R600 to R602; it is homed
  here, the last step, when AT26 (N), AT31 and the later-card line (C, N)
  and `--root-first-card` (F) all print; it also maps each base heir
  plate check to J2-PLAN-OPEN Q2 = B's form, `fj2_common::heir_line_q2`,
  edit R112, printed from step C).
- Build impact **(19)**, this step's share: `fj1_proc_list` (20 lines) and
  `fj1_proc_help_appends_pages` (`mr --help` ends with J1's three fold J
  pages, then J2's three), rewritten here to pin the new output; J1's
  guard row `fj1_first_card_outputs_gain_only_j1_lines` is made to
  tolerate J2's root lines at RED (R603 to R606, in `P-red.md`).
- FOLLOWUPS `mr-fold-j2-build` (15), (15) r1, (16), (16) r1, (17) (the
  guard row; the `--root-first-card` arguments and re-pins are step F's),
  (19) (the two `fj1_proc_*` rows): each `owed-to-build` line closed by
  this step's GREEN commit. (18) is step T's.
- FOLLOWUPS `mr-fold-j2-spec-r3-deferred-minors` N2 (the PROCEDURES doc's
  superseded line cites line numbers that are not the frozen body's):
  decided here, edit P20.

#### What exists (at `d7447993`)

- `crates/mr-codec/src/error.rs:197` `pub const ROOT_PROCEDURES: [(&str, &str); 13] = include!("root_procedures.in");`;
  `:204` `pub const FOLD_J_PAGES: [(&str, &str); 3] = include!("fold_j_pages.in");`;
  `:210` `pub fn procedure_pages()` (fold H's page, the thirteen, then
  `FOLD_J_PAGES`); `:245` `pub fn help_procedures()` (`mr --help`'s
  after-help, `crates/mr-cli/src/main.rs:50`). `mr procedure`
  (`crates/mr-cli/src/procedure.rs:23` `run`) lists and prints
  `procedure_pages()` by `page_name`, so a page added to `FOLD_J_PAGES`
  is listed, printed and in `mr --help` with no code change.
- `scripts/fold-i-clean-procedures.py:73` `FOLD_J_PAGES = ["For a
  co-signer", "For an heir", "The journal"]`; `:76` `def fold_j(spec,
  out)` reads §5d only, and only a page heading on one line ending
  "body:" (two of J2's three headings run over two lines). Its `--rust`
  mode (RPI) reads `design/PROCEDURES_refugium_root_mode.md`, frozen at P6:
  it holds neither J2's rewordings nor J3's.
- `crates/mr-codec/src/root_procedures.in`: line 1 `// Generated by
  scripts/fold-i-clean-procedures.py --rust; do not edit.`; line 142
  "The first sitting", step 5 (`   --root - --keys @0=… --role …`);
  line 211 its worked example (`--root - --keys`); line 504 "Where each
  item is stored", the root plate paragraph (`same first card; anything
  later is a later version of `mr`'s), …`); lines 618-620 "Restoring from
  the root plate", "Later cards". The spec's §5c copy at `d7447993`
  (`design/SPEC_refugium_mr1.md` L19236-20222, the thirteen sections)
  carries these four J2 rewordings and also J3's ("Restoring from the root
  plate"'s **When** line, "Later cards"' last sentence removed, "A
  forgotten passphrase"): measured, section by section, below.
- `crates/mr-cli/tests/fj1_proc.rs:14` `const LIST: [&str; 17]`; `:119`
  `fj1_proc_list` (17 lines); `:167` `fj1_proc_help_appends_pages` (the
  three fold J pages end the help).
- `crates/mr-cli/tests/fi10_pointer.rs:322-323` and
  `crates/mr-cli/tests/fh_items.rs:516` (`fh_1_help_prints_the_procedure_word_for_word`,
  `FOLD_J_PAGES` at `:549`): both `#[ignore = "owed-to-build:
  mr-fold-j3-build (J3 §5c help text)"]`. `fh_1`'s tail check reads
  `FOLD_J_PAGES`, so it follows the extension unchanged; it is not edited.
- `design/PROCEDURES_refugium_root_mode.md` line 3, J2's dated superseded
  line, cites "line 649" and "line 771"; the body's lines are 651 and 773
  today and were 646 and 768 at `7c095d08`; J3's line 5 cites none.

#### What to build

Apply edits P1 to P20 (below), then regenerate the pages file. In order:

1. **The generator** (P1 to P6, `scripts/fold-i-clean-procedures.py`):
   `FOLD_J_PAGES` becomes six `(section, title)` pairs, `("5d", "For a
   co-signer")`, `("5d", "For an heir")`, `("5d", "The journal")`,
   `("5e", "Adding a person (addendum)")`, `("5e", "Replacing a seat")`,
   `("5e", "A new set when letters run out")`; `SECTION_END = {"5d":
   "### 5e. ", "5e": "### 5f. "}`; `fold_j` reads each page from its
   section (from the line "### <part>. " to the line before
   `SECTION_END[part]`), finds the one line that begins "- **<title>** (",
   takes the heading as ending at the first line from there that ends
   "body:" (at most three lines on; else the error `fold-j: page
   <title>: no "body:" ending its heading`, exit 1), and reads the quoted
   paragraphs after it exactly as before. Docstring as P1 to P2. The three
   J1 entries of the output stay byte for byte (measured).
2. **Regenerate** `crates/mr-codec/src/fold_j_pages.in` (never by hand):
   `python3 scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > target/gate/P-pages.txt`.
3. **`error.rs`** (P7, P8): `FOLD_J_PAGES: [(&str, &str); 6]`, its doc
   naming §5e's three pages; `help_procedures`' doc "six".
4. **RPI** (P9 to P13): the header line says the file is the `--rust`
   output with J2's four rewordings applied in place, and the four
   rewordings, each the spec's §5c text as the J2 spec gives it (§5c read
   at `d0a6d47f`, the J2 spec's last commit: the same four paragraphs as at
   `d7447993` but for "Later cards"' last sentence, "Loss and theft are a
   later version of `mr`'s.", which J3 removes: candidate question P-Q1).
   Not regenerated by the script: its `--rust` input is the frozen doc
   (author choice P-A1).
5. **The two J1 rows** (P14 to P18, `fj1_proc.rs`): `LIST` gains J2's
   three lines (20); `fj1_proc_list` counts 20; `fj1_proc_help_appends_pages`'s
   tail is the six fold J pages, each `mr procedure <name>`'s output.
6. **`fi_help_prints_the_thirteen_procedures_word_for_word`** (P19,
   `fi10_pointer.rs`): after its fold J tail check, J2's three pages, read
   from §5e by `fj2_common::spec_page_of`, follow §5d's "The journal" (read
   the same way) and end the help. Its `#[ignore]` stays (J3).
7. **The PROCEDURES doc** (P20): J2's superseded line drops its two line
   numbers, as J3's line cites none (r3 N2; author choice P-A9).

Nothing else changes: `mr procedure`, `mr --help` and `procedure_pages`
need no code (they read `FOLD_J_PAGES`). Every text is the spec's: no new
printed wording.

#### Rows homed here

| Row | Home | What makes it pass |
|---|---|---|
| `fj2_proc_page_new_set` | P | the page in `FOLD_J_PAGES` (P1-P6, the regeneration) |
| `fj2_proc_page_new_set_command_runs` | P | the page; its command runs on today's `create` (measured) |
| `fj2_proc_page_adding_a_person` | P | the page; RSA's command needs F's `--root-letters` and A, N, K's later-card root code (exit 0, TRACE `fj2_root_letters_no_seat`) |
| `fj2_proc_page_replacing_a_seat` | P | the page; its dry run is J1's (measured) |
| `fj2_proc_list_and_help` | P | the three pages after "The journal" in `procedure_pages` and `help_procedures` |
| `fj2_proc_root_plate_text` | P | RPI P12 |
| `fj2_proc_later_cards_text` | P | RPI P13 |
| `fj2_proc_first_sitting_text` | P | RPI P10, P11; its run needs F's `--root-first-card` and T25 (AT23) |
| `fj2_root_outputs_gain_only_j2_lines` | P | F's flag, N's AT26, C's (N's) later-card line and AT31; the base `tests/fj2_base/runs.json` captured at RED |
| `fj1_proc_list` (rewritten) | P | P14 to P16 |
| `fj1_proc_help_appends_pages` (rewritten) | P | P17, P18 |

#### The edits of step 7 (letter P)

Edits P1 to P20 follow (generated from this section's worktree diff and
re-applied to a clean copy of `c0716e04` plus R600 to R606: every file
byte for byte). Then the regeneration command of "What to build", item 2.

#### Edit P1: `scripts/fold-i-clean-procedures.py` (replace)

````
`design/PLAN_build_fold-j1.md` step P):
````

````
`design/PLAN_build_fold-j1.md` step P; spec §5e *`mr procedure`: J2's
pages*, plan `design/PLAN_build_fold-j2.md` step P):
````

#### Edit P2: `scripts/fold-i-clean-procedures.py` (replace)

````
SPEC's §5d (from the line "### 5d." to the line before "### 5e."): each
page is the bullet "- **<title>** (…), body:" and its quoted paragraphs,
````

````
SPEC's §5d (from the line "### 5d." to the line before "### 5e."), then
"Adding a person (addendum)", "Replacing a seat" and "A new set when
letters run out" from SPEC's §5e (from the line "### 5e." to the line
before "### 5f."): each page is the bullet "- **<title>** (…), body:"
(its heading may run over several lines, from the line that begins
"- **<title>** (" to the first line that ends "body:") and its quoted paragraphs,
````

#### Edit P3: `scripts/fold-i-clean-procedures.py` (replace)

````
double-quoted). It writes the three (title, body) pairs to FILE as a Rust array
````

````
double-quoted). It writes the six (title, body) pairs to FILE as a Rust array
````

#### Edit P4: `scripts/fold-i-clean-procedures.py` (replace)

````
FOLD_J_PAGES = ["For a co-signer", "For an heir", "The journal"]
````

````
FOLD_J_PAGES = [
    ("5d", "For a co-signer"), ("5d", "For an heir"), ("5d", "The journal"),
    ("5e", "Adding a person (addendum)"), ("5e", "Replacing a seat"),
    ("5e", "A new set when letters run out"),
]
# Each section's lines run from its heading to the line before the next's.
SECTION_END = {"5d": "### 5e. ", "5e": "### 5f. "}
````

#### Edit P5: `scripts/fold-i-clean-procedures.py` (replace)

````
    """The fold J pages of SPEC's §5d, written to OUT (see the module doc)."""
    lines = open(spec, encoding="utf-8").read().split("\n")
    s = next(i for i, l in enumerate(lines) if l.startswith("### 5d. "))
    e = next(i for i, l in enumerate(lines) if l.startswith("### 5e. "))
    sec = lines[s:e]
    pairs, shown = [], []
    for title in FOLD_J_PAGES:
        head = f"- **{title}** ("
        at = [i for i, l in enumerate(sec) if l.startswith(head) and l.endswith("body:")]
````

````
    """The fold J pages of SPEC's §5d and §5e, written to OUT (see the
    module doc)."""
    lines = open(spec, encoding="utf-8").read().split("\n")
    pairs, shown = [], []
    for part, title in FOLD_J_PAGES:
        s = next(i for i, l in enumerate(lines) if l.startswith(f"### {part}. "))
        e = next(i for i, l in enumerate(lines) if l.startswith(SECTION_END[part]))
        sec = lines[s:e]
        head = f"- **{title}** ("
        at = [i for i, l in enumerate(sec) if l.startswith(head)]
````

#### Edit P6: `scripts/fold-i-clean-procedures.py` (replace)

````
        paras, cur, i = [], None, at[0] + 1
````

````
        j = at[0]
        while j < len(sec) and not sec[j].endswith("body:"):
            j += 1
        if j == len(sec) or j - at[0] > 3:
            sys.stderr.write(f"fold-j: page {title!r}: no \"body:\" ending its heading\n")
            return 1
        paras, cur, i = [], None, j + 1
````

#### Edit P7: `crates/mr-codec/src/error.rs` (replace)

````
/// The fold J pages (spec §5d *Kit notes and pages*): "For a co-signer",
/// "For an heir" and "The journal", `(title, body)`. Generated from the
/// spec's §5d by `scripts/fold-i-clean-procedures.py --fold-j`; `mr --help`
/// prints them after the thirteen sections ([`help_procedures`]) and
/// `mr procedure` lists them last ([`procedure_pages`]).
pub const FOLD_J_PAGES: [(&str, &str); 3] = include!("fold_j_pages.in");
````

````
/// The fold J pages, `(title, body)`: "For a co-signer", "For an heir" and
/// "The journal" (spec §5d *Kit notes and pages*), then "Adding a person
/// (addendum)", "Replacing a seat" and "A new set when letters run out"
/// (spec §5e *`mr procedure`: J2's pages*). Generated from the spec's §5d
/// and §5e by `scripts/fold-i-clean-procedures.py --fold-j`; `mr --help`
/// prints them after the thirteen sections ([`help_procedures`]) and
/// `mr procedure` lists them last ([`procedure_pages`]).
pub const FOLD_J_PAGES: [(&str, &str); 6] = include!("fold_j_pages.in");
````

#### Edit P8: `crates/mr-codec/src/error.rs` (replace)

````
/// three [`FOLD_J_PAGES`], each its name, a blank line, its body, the
````

````
/// six [`FOLD_J_PAGES`], each its name, a blank line, its body, the
````

#### Edit P9: `crates/mr-codec/src/root_procedures.in` (replace)

````
// Generated by scripts/fold-i-clean-procedures.py --rust; do not edit.
````

````
// Generated by scripts/fold-i-clean-procedures.py --rust, then fold J slice J2's four
// rewordings applied in place (spec §5c as §5e *Texts J2 retires* and *Texts J2
// amends* give them; plan design/PLAN_build_fold-j2.md step P): do not edit.
````

#### Edit P10: `crates/mr-codec/src/root_procedures.in` (replace)

````
   --root - --keys @0=… --role … --seat-map … > report.txt`, NET the
````

````
   --root - --root-first-card --keys @0=… --role … --seat-map … > report.txt`, NET the
````

#### Edit P11: `crates/mr-codec/src/root_procedures.in` (replace)

````
--root - --keys
````

````
--root - --root-first-card --keys
````

#### Edit P12: `crates/mr-codec/src/root_procedures.in` (replace)

````
same first card; anything later is a later version of `mr`'s), that `mr child` on the
````

````
same first card, which `create` asks you to confirm with
`--root-first-card`; a later card takes no root but a new one, on a
successor that replaces every seat the old root made), that `mr child` on the
````

#### Edit P13: `crates/mr-codec/src/root_procedures.in` (replace)

````
**Later cards** follow today's rules. Root-made seeds are then ordinary
seeds, given by their words (steps 1 to 2) or by their keys; wipe as step
5 once the words are used. Rotation, replacement and loss are a later version of `mr`'s."####),
````

````
**Later cards** are addenda or successors, with ordinary seeds (`mr
procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`);
give `create` `--root-letters` with your root letters on each.
Root-made seeds are then ordinary seeds, given by their words (steps 1
to 2) or by their keys; wipe as step 5 once the words are used. Loss
and theft are a later version of `mr`'s."####),
````

#### Edit P14: `crates/mr-cli/tests/fj1_proc.rs` (replace)

````
/// `mr procedure`'s 17 lines (spec §5d: "If a seat's key is in doubt", the
/// thirteen §5c sections in their order, then the three fold J pages; each
/// name the title in lower case, every run of other characters one "-").
const LIST: [&str; 17] = [
````

````
/// `mr procedure`'s 20 lines (spec §5d: "If a seat's key is in doubt", the
/// thirteen §5c sections in their order, then the three fold J pages; spec
/// §5e: then J2's three pages; each name the title in lower case, every run
/// of other characters one "-").
const LIST: [&str; 20] = [
````

#### Edit P15: `crates/mr-cli/tests/fj1_proc.rs` (insert-after)

````
    "the-journal: The journal",
````

````
    "adding-a-person-addendum: Adding a person (addendum)",
    "replacing-a-seat: Replacing a seat",
    "a-new-set-when-letters-run-out: A new set when letters run out",
````

#### Edit P16: `crates/mr-cli/tests/fj1_proc.rs` (replace)

````
    assert_eq!(out(&o).lines().count(), 17);
````

````
    assert_eq!(out(&o).lines().count(), 20);
````

#### Edit P17: `crates/mr-cli/tests/fj1_proc.rs` (replace)

````
    // same order, after its list of verbs, and ends with the three fold J
    // pages.
````

````
    // same order, after its list of verbs; spec §5e: it ends with the three
    // fold J pages J1 adds, then J2's three pages.
````

#### Edit P18: `crates/mr-cli/tests/fj1_proc.rs` (replace)

````
    let tail: Vec<String> = ["for-a-co-signer", "for-an-heir", "the-journal"]
        .iter()
        .map(|n| page(n).trim_end().to_owned())
        .collect();
    assert!(
        help.trim_end().ends_with(&tail.join("\n\n")),
        "the three fold J pages end the help"
````

````
    let tail: Vec<String> = [
        "for-a-co-signer",
        "for-an-heir",
        "the-journal",
        "adding-a-person-addendum",
        "replacing-a-seat",
        "a-new-set-when-letters-run-out",
    ]
    .iter()
    .map(|n| page(n).trim_end().to_owned())
    .collect();
    assert!(
        help.trim_end().ends_with(&tail.join("\n\n")),
        "J1's three fold J pages, then J2's three, end the help"
````

#### Edit P19: `crates/mr-cli/tests/fi10_pointer.rs` (replace)

````
        "the thirteenth section, then the three fold J pages, end the help:\n{help}"
````

````
        "the thirteenth section, then the fold J pages, end the help:\n{help}"
    );
    // Fold J, slice J2 (spec §5e *`mr procedure`: J2's pages*): J2's three
    // pages, word for word as §5e gives them (read from the spec), follow
    // "The journal" and end the help.
    let j2: Vec<String> = [
        "Adding a person (addendum)",
        "Replacing a seat",
        "A new set when letters run out",
    ]
    .iter()
    .map(|t| {
        format!(
            "{t}\n\n{}",
            crate::fj2_common::spec_page_of("5e", t).join("\n\n")
        )
    })
    .collect();
    assert!(
        help.trim_end().ends_with(&format!(
            "{}\n\n{}",
            crate::fj2_common::spec_page_of("5d", "The journal").join("\n\n"),
            j2.join("\n\n")
        )),
        "\"The journal\", then J2's three pages, end the help:\n{help}"
````

#### Edit P20: `design/PROCEDURES_refugium_root_mode.md` (replace)

````
> **Superseded by fold J J2 (2026-10-13), in part:** §6's root plate paragraph ("anything later is fold J's", line 649) and §7's "Later cards" paragraph ("Rotation, replacement and loss are fold J's", line 771) are superseded by the spec's reworded §5c procedure text (`design/SPEC_refugium_mr1.md` §5e, "Texts J2 retires"), which `mr --help` prints. This body stays frozen as written.
````

````
> **Superseded by fold J J2 (2026-10-13), in part:** §6's root plate paragraph ("anything later is fold J's") and §7's "Later cards" paragraph ("Rotation, replacement and loss are fold J's") are superseded by the spec's reworded §5c procedure text (`design/SPEC_refugium_mr1.md` §5e, "Texts J2 retires"), which `mr --help` prints. This body stays frozen as written.
````

#### Step 7's run

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step P
python3 scripts/fold-i-clean-procedures.py --fold-j design/SPEC_refugium_mr1.md crates/mr-codec/src/fold_j_pages.in > target/gate/P-pages.txt; echo "fold-j exit $?"
sha256sum crates/mr-codec/src/fold_j_pages.in target/gate/P-pages.txt
```

Expected: `plan-edits: applied 20 edit(s) of step P to 6 file(s)`;
`fold-j exit 0`; the hashes
`7005271a8c774e1a15a5ef8f97308902a561eaa35166dc0818b59035dcc525d6`
(`fold_j_pages.in`, 176 lines, six pages) and
`ba73c0020c05921215d55b26e6f6974dd4431e639a09e0daea02dcd8462f0a48`
(`P-pages.txt`, 190 lines). Any other hash: stop and ask (the spec's
§5d or §5e moved). Then run:

```sh
cargo build --locked --all-targets > target/gate/P-build.log 2>&1; echo "build exit $?"
cargo fmt --check; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/P-clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/P-rustdoc.log 2>&1; echo "rustdoc exit $?"
cargo test --locked --doc > target/gate/P-doctest.log 2>&1; echo "doctest exit $?"
cargo nextest run --locked --no-fail-fast > target/gate/P.log 2>&1; echo "nextest exit $?"
grep -E '^ +Summary' target/gate/P.log
python3 scripts/trace-quote-check.py; echo "trace-quote exit $?"
S=P; python3 - "$S" target/gate/P.log <<'PY'
import re, sys
order = "CFANKP"
s, log = sys.argv[1], sys.argv[2]
t = open("design/PLAN_build_fold-j2.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
home = dict(re.findall(r"^\| `(f[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M))
fails = set(re.sub(r".*\) ", "", l).strip() for l in open(log) if re.match(r"^ +FAIL \[", l))
fails = {f.split("::")[-1] for f in fails}
bad_old = sorted(f for f in fails if f in home and order.index(home[f]) <= order.index(s))
other = sorted(f for f in fails if f not in home)
print("rows homed at or before", s, "that fail:", bad_old or "none")
print("other failing tests:", other or "none")
print("step-ok" if not bad_old and not other else "step-FAIL")
PY
```

Expected: `build exit 0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`,
`doctest exit 0`, `nextest exit 0` (P is the last GREEN step: every row
is homed at or before it) with `4011 tests run: 4011 passed, 35 skipped`, `trace-quote exit 0`, and
the script's last line `step-ok`. Any `step-FAIL`, or a row of this step
failing on a text: stop and ask (the pages and procedures are the spec's
words, never reworded to pass). Then:

```sh
git add -A crates scripts design
git status --short | grep -vE '^(A|M|D)  (crates|scripts|design)/'; echo "unexpected: $?"
git commit -m "GREEN P: fold J slice J2, the pages, the procedures and the guard" -m "Plan design/PLAN_build_fold-j2.md step 7. $(grep -E '^ +Summary' target/gate/P.log | sed 's/^ *//')"
```

Expected: `unexpected: 1`; one commit (add the attribution lines of your
system reminder with `-m`).

#### Stop questions

- `plan-edits` reports a FIND block of `error.rs` absent: an earlier
  step (C) changed the lines P7 or P8 replace; stop and ask (P7 and P8
  touch only `FOLD_J_PAGES`' doc and declaration and `help_procedures`'
  doc, at `error.rs:199-204` and `:243` at `d7447993`).
- `fold-j exit 1`, or a hash other than the two above: stop and ask.
- `fj2_root_outputs_gain_only_j2_lines` fails on a line that is none of
  AT26, AT31, the later-card line or an heir plate check (Q2 = B's
  `--keys`): a J2 step changed a first card's
  output; stop and ask (do not add the line to the guard).
- `fj2_root_outputs_gain_only_j2_lines` fails "the same runs" or cannot
  read `tests/fj2_base/runs.json`: the RED capture was skipped or redone;
  stop and ask (never re-capture after RED).
- `fj2_proc_page_adding_a_person` fails at RSA's run: AT87c, AT28 or the
  addendum code of steps F, A, N or K refuses RSA's command; stop and ask
  (TRACE `fj2_root_letters_no_seat` has RSA exit 0).

#### Author choices

- **P-A1** RPI's four rewordings are edit blocks in place, not a
  regeneration: the script's `--rust` input is the frozen PROCEDURES doc
  (no J2 text), and the spec's §5c at `d7447993` also carries J3's
  rewordings (a regeneration from the spec would print J3's pointers, e.g.
  `mr procedure a-seed-plate-or-signer-is-stolen`, a page J2 does not
  have). RPI's header line says so. Machine-checked: RPI after P9 to P13
  equals the spec's §5c copy at `d0a6d47f` section by section.
- **P-A2** J2's pages come from the same `--fold-j` mode, its page list
  extended and its heading read over several lines; the J1 entries of
  `fold_j_pages.in` are unchanged byte for byte (measured).
- **P-A3** The base capture is `fj2_capture_base` in `fj2_guard.rs`,
  `#[ignore]`d, run by `FJ2_CAPTURE=1` at RED (as J1's `fj1_capture_base`):
  `test(/(^|::)fj2_/)` counts it as one skipped test.
- **P-A4** The guard's closed list (`root_guard_runs`): fold I's root
  first-card journeys that exit 0 on testnet (J1, J1c, J1d, J2 with Dan at
  C, J3, J3b, J4, J4d) and RB; J8, J2 with Dan at A and RHK left out, for
  the measured reasons in `P-red.md`. The guard runs `create` only (the
  read verbs print no AT26, AT31 or later-card line).
- **P-A5** The guard reads AT26 by position (the line right after its
  root's "has now made letters" line), AT31 by position (right after the
  reworded later-card line, at its indent), and the later-card line by
  replacing the base's one line; stderr and the exit code must equal the
  base's.
- **P-A6** "holds" a phrase the printed page or `mr --help` wraps over two
  lines is read on the text with each run of whitespace one space
  (`squeezed`): `fj2_proc_page_new_set`'s "--round @J=R --keys @J=KEY",
  the adding-a-person and replacing-a-seat phrases, the root plate and
  "Later cards" paragraphs, the worked example. The script keeps the
  spec's line breaks, so the literal phrase spans a line end.
- **P-A7** `fj2_proc_page_new_set_command_runs` fills the page's command
  as the page says, one `--keys` per seat (`--keys @0=K0r1 --keys
  @1=A1r0`; TRACE lists the two values), one `--role` per holder and one
  `--sibling` per LX card, and pins the page's command word for word
  first. "today's `letter_reuse` warning for A" is pinned as A1's line
  (A's seat @3 on A1, "which is another seed": measured, three warnings,
  A1's first); "the order of a move" as its heading line for each LX
  card; the collision refusal as the line beginning "mr: this card's seat
  @0 collides with set <idX>'s seat @0 (" holding "one key on two cards"
  (measured: `mr: this card's seat @0 collides with set 53f6162c19aeeb90's
  seat @0 (the same master fingerprint at the same origin path): one key on
  two cards; …`).
- **P-A8** `backticked_command` takes the one text a page prints in
  backticks with a given start, repeats allowed when identical: the
  "Adding a person" page prints `mr verify MR1_CARD --network NET --digest
  DIGEST` twice (paragraphs 1 and 3).
- **P-A9** r3 N2: J2's superseded line drops its line numbers (P20), as
  J3's dated line cites none; the quotes locate the paragraphs, and any
  number drifts with each dated line added above the body.
- **P-A10** `fi_help_prints_the_thirteen_procedures_word_for_word`'s new
  check reads the J2 pages and "The journal" from the spec
  (`spec_page_of`), not from `FOLD_J_PAGES`.

#### Candidate J2-PLAN-OPEN questions

- **P-Q1** (spec L19985-19989 at `d7447993`, §5c "Restoring from the root
  plate", the "Later cards" paragraph; §5e *Texts J2 retires* L22833-22836;
  §5f *Texts J3 retires*; TRACE `fj2_proc_later_cards_text`). The frozen
  spec's §5c carries J3's text of this paragraph (its last sentence, "Loss
  and theft are a later version of `mr`'s.", removed by J3), while §5e says
  J2's rewording has that sentence and J3 removes it, and the row quotes
  it and asks for the paragraph "word for word as §5c". Which text does
  J2's `mr --help` print? (A) J2's rewording: §5c's paragraph plus "Loss
  and theft are a later version of `mr`'s.", as §5c read at `d0a6d47f`
  (the J2 spec's last commit) gives it; (B) §5c as it reads at
  `d7447993`, without that sentence. Recommended: A. Consequence: J2's
  help says loss and theft come in a later `mr` (true of J2: `mr
  lost-or-stolen` is J3's), and J3's build removes the sentence as its
  own Build impact (8) says; with B, J2 prints J3's paragraph early and
  J3's rewording has nothing to remove. Rows: `fj2_proc_later_cards_text`;
  step T's T9. Built for A.

#### Deferred minors

- r3 **M7** (the "Adding a person" page, step 2, lacks "with everything
  else the command takes"): left Minor. The page prints §5e's text word
  for word and the spec is frozen; following step 2 as printed fails
  closed (`create --addendum-to` refuses its first missing input). Its
  text is unchanged here, so no re-grade.
- r3 **N2** (the PROCEDURES doc's superseded line cites head's line
  numbers): decided by P20 (P-A9).
- J2-OPEN ratify **nit 2** (the N1 row `fj2_child_at27_addendum`'s Status
  column): measured, TRACE's Kind column is "O" for both
  `fj2_child_at27_successor` and `fj2_child_at27_addendum`; the nit
  records that they agree, so nothing changes. Left as filed.

#### Not covered

- The lint of the toolkit manual with J2's `mr` (step T; the lead's, on
  the assembled build).
- Three rows' legs that need steps F, C, N and K were run only against
  scratch stubs in this section's worktree (F's flag and T25, N's AT26,
  C's later-card line and AT31, F's `create_args` change), never part of
  the plan: `fj2_root_outputs_gain_only_j2_lines`,
  `fj2_proc_first_sitting_text` (its run legs) and
  `fj2_proc_page_adding_a_person` (RSA's run, with `--root-letters`
  accepted and unread).
- The capture's hash assumes the RED edits of sections C, F, A, N and K
  change no `create` output (their skeletons keep today's behaviour);
  measured only on `c0716e04` plus this section's RED blocks.
- `fh_1_help_prints_the_procedure_word_for_word` and
  `fi_help_prints_the_thirteen_procedures_word_for_word` stay `#[ignore]`d
  until J3, so the new check in P19 compiles but does not run in CI
  (run by hand with `--run-ignored all`, both fail on J3's §5c texts, as
  before this step).
- Between steps C and P, AT17's way out and AT32 name pages
  (`mr procedure a-new-set-when-letters-run-out`, `mr procedure
  adding-a-person-addendum`) that `mr procedure` refuses as unknown until
  step P; no row runs them before P.

#### Machine checks (run by this section's author)

All in `/scratch/code/shibboleth/mr-j2-sec-P` (clippy 0.1.85), each test
run captured once to `target/gate/` and grepped.

- `plan-edits.py P-red.md --step R` then `green blocks --step P` on a
  clean copy of `c0716e04`'s files: `applied 7 edit(s) of step R to 4
  file(s)`, `applied 20 edit(s) of step P to 6 file(s)`; every file equal
  to this section's worktree (`cmp`), and the regeneration reproduces
  `fold_j_pages.in` byte for byte.
- RPI against the spec's §5c copy at `d0a6d47f` (a script comparing each
  of the thirteen sections): no difference after P9 to P13; at
  `d7447993` the differences are J3's alone ("Restoring from the root
  plate" **When** line and last sentence of "Later cards", "A forgotten
  passphrase").
- Base capture: `capture exit 0`, `runs.json` 519934 bytes, 9 runs,
  sha256 `24db0033…bfee`; captured twice, the same bytes;
  `fi_root_scan_*`: `2 tests run: 2 passed`.
- RED (`c0716e04` + R600 to R606 + capture), whole suite: `3947 tests
  run`, the nine section P rows failing and every other test passing
  (`fmt exit 0`, `clippy exit 0`); measured before J2-with-Dan-at-A and
  RHK left the guard list, when the scan row also failed, then the scan
  rows re-run alone after: `2 passed`.
- GREEN P alone (no other section's code), whole suite: `3947 tests run:
  3944 passed, 3 failed, 35 skipped`, the three failing on `error:
  unexpected argument … --root-first-card` (no step F yet):
  `fj2_root_outputs_gain_only_j2_lines`, `fj2_proc_first_sitting_text`,
  `fj2_proc_page_adding_a_person`; `fmt`, `clippy`, `rustdoc`
  (`-D warnings`), `cargo test --doc`, `trace-quote-check` (0 new, 0
  stale) and `vendor-freshness` each exit 0.
- GREEN P with the scratch stubs: the nine rows, the two rewritten
  `fj1_proc_*` rows, both `fj1_first_card_*` rows and
  `fi_help_prints_each_section_name_as_a_heading`: `18 tests run: 18
  passed`; the guard's three mutations each fail it (`P-red.md`).

#### New wordings

None. The three pages and the four RPI paragraphs are the spec's text;
RPI's new header line is a source comment, never printed.

### Step 8: bookkeeping and the phase-close gate

```sh
RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: fold J slice J2')")
for L in C F A N K P; do eval "G_$L=\$(git rev-parse --short=8 \"\$(git log -1 --format=%H --grep='^GREEN $L: fold J slice J2')\")"; done
echo "$RED $G_C $G_F $G_A $G_N $G_K $G_P"
python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step B --subst RED=$RED --subst GC=$G_C --subst GF=$G_F --subst GA=$G_A --subst GN=$G_N --subst GK=$G_K --subst GP=$G_P
sed -i "s/<FJ2-RED>/$RED/; s/<FJ2-GREEN>/$G_P/" design/TRACE_mr_v0_1.md
grep -c "RED \`$RED\`, last GREEN \`$G_P\`" design/TRACE_mr_v0_1.md
```

Expected: seven 8-digit hashes on one line (a missing commit prints an
empty field: stop and ask); `plan-edits: applied 37 edit(s) of step B to
1 file(s)` (FOLLOWUPS `mr-fold-j2-build`: each line but (18) and (18) r1
gets its closing GREEN commit, §2, and the entry's status line; (18) and
(18) r1 are closed by step 10's edits M1 to M3); the `grep -c` prints
`1`. Then write the re-pins of Build impact (17) under TRACE's FJ2 count
paragraph: one item per existing test a GREEN step rewrote for a J2 line
(each step's "What to build" names them; collect them from the six GREEN
commits' diffs):

```sh
git diff --stat "$RED"^ HEAD -- crates/mr-cli/tests crates/mr-codec/tests | grep -vE 'fj2_' | sed -E 's/^ +//; s/ +\|.*//' | grep -E '\.rs$' > target/gate/repins.txt
cat target/gate/repins.txt
python3 - <<'PY'
import pathlib
p = pathlib.Path("design/TRACE_mr_v0_1.md"); s = p.read_text()
files = [l.strip() for l in pathlib.Path("target/gate/repins.txt").read_text().splitlines() if l.strip()]
para = "**FJ2 re-pins** (Build impact (17), (19)): the existing test files the J2 build changes, each for a J2 line or flag its tests now pin: " + "; ".join(f"`{f}`" for f in files) + "."
at = s.index("**Fold J, slice J2 build**")
end = s.index("\n", at)
p.write_text(s[: end + 1] + "\n" + para + "\n" + s[end + 1 :])
print(para)
PY
```

Expected: the list of changed test files outside the `fj2_*` files (each
named by a step's "What to build" or RED edit), then the paragraph.

The phase-close gate (the repo `CLAUDE.md` "Process gates"), each run once,
captured:

```sh
export MR_REQUIRE_TOOLS=1
cargo nextest run --locked > target/gate/nextest.log 2>&1; echo "nextest exit $?"
cargo test --locked --doc > target/gate/doc.log 2>&1; echo "doc exit $?"
cargo fmt --check > target/gate/fmt.log 2>&1; echo "fmt exit $?"
cargo clippy --locked --all-targets -- -D warnings > target/gate/clippy.log 2>&1; echo "clippy exit $?"
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --document-private-items --all-features > target/gate/rustdoc.log 2>&1; echo "rustdoc exit $?"
bash ci/repro/vendor-freshness.sh > target/gate/vendor.log 2>&1; echo "vendor exit $?"
python3 scripts/trace-quote-check.py > target/gate/trace.log 2>&1; echo "trace exit $?"
python3 scripts/test_trace_quote_check.py > target/gate/trace-tests.log 2>&1; echo "trace-tests exit $?"
python3 scripts/test_plan_edits.py > target/gate/plan-edits-tests.log 2>&1; echo "plan-edits-tests exit $?"
python3 scripts/fold-j1-identity.py --check > target/gate/identity.log 2>&1; echo "identity exit $?"
python3 scripts/fold-i-identity.py --check > target/gate/identity-i.log 2>&1; echo "identity-i exit $?"
S=P; python3 - "$S" > target/gate/filters.txt <<'PY'
import re, sys
order = "CFANKP"
s = sys.argv[1]
t = open("design/PLAN_build_fold-j2.md").read()
t = t[t.index("\n| Row | File | Home |\n|---") + 1:]
t = t[: t.index("\n\n")]
rows = re.findall(r"^\| `(fj2_[a-z0-9_]+)` \| `[a-z0-9_]+\.rs` \| ([A-Z]) \|", t, re.M)
own = [r for r, h in rows if h == s]
upto = [r for r, h in rows if order.index(h) <= order.index(s)]
f = lambda rs: "test(/(^|::)(" + "|".join(rs) + ")$/)"
print(len(own), len(upto))
print(f(own))
print(f(upto))
PY
head -1 target/gate/filters.txt
cargo nextest run --locked -E "$(sed -n 3p target/gate/filters.txt)" > target/gate/rows.log 2>&1; echo "rows exit $?"
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/regtest.log 2>&1; echo "regtest exit $?"
grep -E '^ +Summary' target/gate/nextest.log target/gate/rows.log target/gate/regtest.log
grep -E '^test result' target/gate/doc.log
tail -1 target/gate/vendor.log; cat target/gate/trace.log target/gate/identity.log target/gate/identity-i.log; tail -1 target/gate/trace-tests.log; tail -1 target/gate/plan-edits-tests.log
grep -cE '\| FJ2 \| fj2_[a-z0-9_]+ \| \|$' design/TRACE_mr_v0_1.md
```

| Run | Expected |
|---|---|
| nextest | exit 0, `N tests run: N passed, S skipped` with N = N0 + 73 (the 74 J2 rows, less `fj1_later_card_root_and_seat_map_usage`, which step F deletes; measured: `4011 tests run: 4011 passed, 35 skipped`) and S = S0 + 1 (the `#[ignore]`d capture `fj2_capture_base`) |
| doc | exit 0, every `test result: ok` |
| fmt, clippy | exit 0 |
| rustdoc | exit 0 |
| vendor-freshness | exit 0, `vendor-freshness: OK -- vendor/ satisfies Cargo.lock and both git sources are grounded.` |
| trace quote check | exit 0, `0 new`, `0 stale allowlist entries` |
| its tests; `plan-edits`' tests | exit 0, `OK` |
| identity scripts | exit 0, both `matches` |
| the J2 rows | `head -1` prints `9 74`; exit 0, `74 tests run: 74 passed, <n> skipped`; TRACE holds 74 FJ2 rows (`74`), a match |
| regtest (Core rows) | exit 0, every row passed |

The regtest step needs Core v26 or later; `/usr/local/bin/bitcoind` on
13764k is Core 25 (papercut 2026-10-07): use the nix path above; if it
is gone, do not claim the step, say so in the PR, and stop and ask. Any
other count or exit: stop and ask.

Write `target/gate/close-msg.txt` (below, its placeholders filled from
the logs, your attribution lines last) with your file-editing tool, then:

```sh
test -s target/gate/close-msg.txt && echo close-msg-written
git add design/FOLLOWUPS.md design/TRACE_mr_v0_1.md
git status --short
git commit -F target/gate/close-msg.txt && git push -u origin build/fold-j2 && echo close-pushed
```

Expected: `close-msg-written`; exactly those two files staged; the commit
and `close-pushed`.

```text
fold J slice J2: bookkeeping and phase-close gate

Plan design/PLAN_build_fold-j2.md, edits B1-B37: FOLLOWUPS
mr-fold-j2-build (1)-(19) but (18), and every added line but (18) r1,
resolved by their GREEN commits (RED <RED>); TRACE count paragraph
hashes and the FJ2 re-pins paragraph.

Phase-close gate (toolchain 1.85.0, clippy 0.1.85, MR_REQUIRE_TOOLS=1):
nextest: <Summary line>
doc: <test result lines>
fmt: clean; clippy -D warnings: clean; rustdoc -D warnings: clean
vendor-freshness: <its last line>
trace-quote-check: <its line>; its tests: OK; plan-edits tests: OK
J2 rows: <rows.log Summary line>
regtest: <its Summary line>
```

#### The edits of step 8 (letter B)

#### Edit B1: `design/FOLLOWUPS.md` (replace)

````text
  - **(1)** mr-cli `create` flags: `--root` and `--seat-map` no longer conflicts with a later card; `--root-first-card` (T25 = AT23, AT24); `--root-letters` (its values, conflict, help, the usage refusal without it on `--supersedes --root -`, AT87c for a letter no chain card given has); rows `fj2_flag_*`, `fj2_root_letters_*`, `fj2_t25_*`, `fj2_at24_help_text`: `owed-to-build`.
````

````text
  - **(1)** mr-cli `create` flags: `--root` and `--seat-map` no longer conflicts with a later card; `--root-first-card` (T25 = AT23, AT24); `--root-letters` (its values, conflict, help, the usage refusal without it on `--supersedes --root -`, AT87c for a letter no chain card given has); rows `fj2_flag_*`, `fj2_root_letters_*`, `fj2_t25_*`, `fj2_at24_help_text`: `resolved <GK>` (RED <RED>).
````

#### Edit B2: `design/FOLLOWUPS.md` (replace)

````text
  - **(1) AT26b** (added `3d90cf06`, ratify item 5, owner 2026-10-14): mr-cli `create`, a `--supersedes` run given `--root -` and `--root-letters` prints AT26b on stdout in step 6, right after AT87c passes and before any prompt; row `fj2_root_letters_printed_back`, and its negative clause (RS and RA print no such line) pinned by the build if a kit line reaches stdout: `owed-to-build`.
````

````text
  - **(1) AT26b** (added `3d90cf06`, ratify item 5, owner 2026-10-14): mr-cli `create`, a `--supersedes` run given `--root -` and `--root-letters` prints AT26b on stdout in step 6, right after AT87c passes and before any prompt; row `fj2_root_letters_printed_back`, and its negative clause (RS and RA print no such line) pinned by the build if a kit line reaches stdout: `resolved <GN>` (RED <RED>).
````

#### Edit B3: `design/FOLLOWUPS.md` (replace)

````text
  - **(2)** mr-cli `create --addendum-to` with `--root -`: AT21 in all its forms, before any prompt, and no usage check of *Root mode: order of the run* (T25, T14, T16) on such a run, with or without `--seat-map` (r2 I1, `e278e217`); rows `fj2_at21_*`, `fj2_flag_root_with_later_card`: `owed-to-build`.
````

````text
  - **(2)** mr-cli `create --addendum-to` with `--root -`: AT21 in all its forms, before any prompt, and no usage check of *Root mode: order of the run* (T25, T14, T16) on such a run, with or without `--seat-map` (r2 I1, `e278e217`); rows `fj2_at21_*`, `fj2_flag_root_with_later_card`: `resolved <GK>` (RED <RED>).
````

#### Edit B4: `design/FOLLOWUPS.md` (replace)

````text
  - **(3)** mr-cli `create --supersedes --root -`: root-made seats, AT22, the new-root successor as its root's first card, T5 over the chain cards; rows `fj2_newroot_*`, `fj2_at22_*`: `owed-to-build`.
````

````text
  - **(3)** mr-cli `create --supersedes --root -`: root-made seats, AT22, the new-root successor as its root's first card, T5 over the chain cards; rows `fj2_newroot_*`, `fj2_at22_*`: `resolved <GK>` (RED <RED>).
````

#### Edit B5: `design/FOLLOWUPS.md` (replace)

````text
  - **(4)** mr-codec `chain::` successor command: part 1b, part 3's new-root form, H-S's new-root source line, part 4a, and a whole command in one backtick pair (§5e item 8); rows `fj2_cmd_*`, `fj2_at21_*`, `fj2_at18_*`: `owed-to-build`.
````

````text
  - **(4)** mr-codec `chain::` successor command: part 1b, part 3's new-root form, H-S's new-root source line, part 4a, and a whole command in one backtick pair (§5e item 8); rows `fj2_cmd_*`, `fj2_at21_*`, `fj2_at18_*`: `resolved <GA>` (RED <RED>).
````

#### Edit B6: `design/FOLLOWUPS.md` (replace)

````text
  - **(5)** mr-cli `create`, T10 (AT25) in *Root mode: order of the run*; rows `fj2_t10_*`: `owed-to-build`.
````

````text
  - **(5)** mr-cli `create`, T10 (AT25) in *Root mode: order of the run*; rows `fj2_t10_*`: `resolved <GF>` (RED <RED>).
````

#### Edit B7: `design/FOLLOWUPS.md` (replace)

````text
  - **(6)** mr-cli `create`, AT26 after each root's "has now made letters" line; row `fj2_at26_report_line`: `owed-to-build`.
````

````text
  - **(6)** mr-cli `create`, AT26 after each root's "has now made letters" line; row `fj2_at26_report_line`: `resolved <GN>` (RED <RED>).
````

#### Edit B8: `design/FOLLOWUPS.md` (replace)

````text
  - **(7)** mr-cli `create`, `--seat-map` on a later card and its kept-seat refusal; rows `fj2_seat_map_*`: `owed-to-build`.
````

````text
  - **(7)** mr-cli `create`, `--seat-map` on a later card and its kept-seat refusal; rows `fj2_seat_map_*`: `resolved <GF>` (RED <RED>).
````

#### Edit B9: `design/FOLLOWUPS.md` (replace)

````text
  - **(8)** mr-cli `create --addendum-to`, AT18 whole (both forms, its AT76 and hot lines, its command); rows `fj2_at18_*`: `owed-to-build`.
````

````text
  - **(8)** mr-cli `create --addendum-to`, AT18 whole (both forms, its AT76 and hot lines, its command); rows `fj2_at18_*`: `resolved <GA>` (RED <RED>).
````

#### Edit B10: `design/FOLLOWUPS.md` (replace)

````text
  - **(9)** mr-cli `create`, AT17's way out on every form; row `fj2_at17_text`: `owed-to-build`.
````

````text
  - **(9)** mr-cli `create`, AT17's way out on every form; row `fj2_at17_text`: `resolved <GC>` (RED <RED>).
````

#### Edit B11: `design/FOLLOWUPS.md` (replace)

````text
  - **(10)** mr-cli `create`, AT28, AT29 and the successor's root rehearsal line (`create/chainrun.rs`, mr-codec `kits.rs`); rows `fj2_t21_*`: `owed-to-build`.
````

````text
  - **(10)** mr-cli `create`, AT28, AT29 and the successor's root rehearsal line (`create/chainrun.rs`, mr-codec `kits.rs`); rows `fj2_t21_*`: `resolved <GK>` (RED <RED>).
````

#### Edit B12: `design/FOLLOWUPS.md` (replace)

````text
  - **(11)** mr-cli `mr child`: AT27 on a successor or an addendum, AT20's way out; rows `fj2_child_*`: `owed-to-build`.
````

````text
  - **(11)** mr-cli `mr child`: AT27 on a successor or an addendum, AT20's way out; rows `fj2_child_*`: `resolved <GK>` (RED <RED>).
````

#### Edit B13: `design/FOLLOWUPS.md` (replace)

````text
  - **(11) N1** (added `3d90cf06`, consensus N1): mr-cli `mr child`, AT27 when the positional card is an addendum (a mask letter on none of its seats prints "letter <L>: replaced on this card"; on a first card T17 is unchanged); row `fj2_child_at27_addendum`: `owed-to-build`.
````

````text
  - **(11) N1** (added `3d90cf06`, consensus N1): mr-cli `mr child`, AT27 when the positional card is an addendum (a mask letter on none of its seats prints "letter <L>: replaced on this card"; on a first card T17 is unchanged); row `fj2_child_at27_addendum`: `resolved <GK>` (RED <RED>).
````

#### Edit B14: `design/FOLLOWUPS.md` (replace)

````text
  - **(12)** mr-codec `kits.rs`, `error.rs`: the later-card line reworded with `--root-letters <list>`, AT31 after it; rows `fj2_kit_later_card_line_and_at31`, `fi_kits_later_card_line`: `owed-to-build`.
````

````text
  - **(12)** mr-codec `kits.rs`, `error.rs`: the later-card line reworded with `--root-letters <list>`, AT31 after it; rows `fj2_kit_later_card_line_and_at31`, `fi_kits_later_card_line`: `resolved <GN>` (RED <RED>).
````

#### Edit B15: `design/FOLLOWUPS.md` (replace)

````text
  - **(13)** mr-cli `create`, the heir plate check on a later card (with <chain cards>); rows `fj2_heir_check_*`: `owed-to-build`.
````

````text
  - **(13)** mr-cli `create`, the heir plate check on a later card (with <chain cards>); rows `fj2_heir_check_*`: `resolved <GK>` (RED <RED>).
````

#### Edit B16: `design/FOLLOWUPS.md` (replace)

````text
  - **(14)** mr-cli `create --addendum-to`, AT32 as its last stdout line; row `fj2_at32_last_line`: `owed-to-build`.
````

````text
  - **(14)** mr-cli `create --addendum-to`, AT32 as its last stdout line; row `fj2_at32_last_line`: `resolved <GK>` (RED <RED>).
````

#### Edit B17: `design/FOLLOWUPS.md` (replace)

````text
  - **(15)** mr-cli `mr procedure` and `mr --help`: the three J2 pages (`FOLD_J_PAGES` extended, `scripts/fold-i-clean-procedures.py` reading §5e), `fi_help_prints_the_thirteen_procedures_word_for_word` extended; rows `fj2_proc_*`: `owed-to-build`.
````

````text
  - **(15)** mr-cli `mr procedure` and `mr --help`: the three J2 pages (`FOLD_J_PAGES` extended, `scripts/fold-i-clean-procedures.py` reading §5e), `fi_help_prints_the_thirteen_procedures_word_for_word` extended; rows `fj2_proc_*`: `resolved <GP>` (RED <RED>).
````

#### Edit B18: `design/FOLLOWUPS.md` (replace)

````text
  - **(16)** mr-codec `root_procedures.in` (RPI) regenerated from §5c's reworded root plate and "Later cards" paragraphs; rows `fj2_proc_root_plate_text`, `fj2_proc_later_cards_text`: `owed-to-build`.
````

````text
  - **(16)** mr-codec `root_procedures.in` (RPI) regenerated from §5c's reworded root plate and "Later cards" paragraphs; rows `fj2_proc_root_plate_text`, `fj2_proc_later_cards_text`: `resolved <GP>` (RED <RED>).
````

#### Edit B19: `design/FOLLOWUPS.md` (replace)

````text
  - **(17)** every existing test that runs `create --root -` gains `--root-first-card` (`root_fixtures::Journey::create_args` and each own argument list); every golden output of a `--root` run that AT26, AT31 or the later-card line changes re-pinned by name in the build's TRACE notes; guard row `fj2_root_outputs_gain_only_j2_lines`; `fi_create_root_order_of_the_run` (T25 first): `owed-to-build`.
````

````text
  - **(17)** every existing test that runs `create --root -` gains `--root-first-card` (`root_fixtures::Journey::create_args` and each own argument list); every golden output of a `--root` run that AT26, AT31 or the later-card line changes re-pinned by name in the build's TRACE notes; guard row `fj2_root_outputs_gain_only_j2_lines`; `fi_create_root_order_of_the_run` (T25 first): `resolved <GP>` (RED <RED>).
````

#### Edit B20: `design/FOLLOWUPS.md` (replace)

````text
  - **(19)** the J1 rows J2 changes (TRACE *Rows J2 changes*: `fj1_later_card_root_and_seat_map_usage`, `fj1_add_no_room_refused`, `fj1_add_eight_shapes_refused`, `fj1_add_no_free_letter_refused`, `fj1_hot_no_free_letter_for_new_parent`, `fj1_proc_list`, `fj1_proc_help_appends_pages`, every J1 test asserting `create --addendum-to`'s stdout whole or its last line, `fi_mr_child_letter_outside_mask_usage`; review r1 I11 added four and renamed `fj1_hot_no_free_letter_for_parent`, which does not exist): their tests change with the J2 build: `owed-to-build`.
````

````text
  - **(19)** the J1 rows J2 changes (TRACE *Rows J2 changes*: `fj1_later_card_root_and_seat_map_usage`, `fj1_add_no_room_refused`, `fj1_add_eight_shapes_refused`, `fj1_add_no_free_letter_refused`, `fj1_hot_no_free_letter_for_new_parent`, `fj1_proc_list`, `fj1_proc_help_appends_pages`, every J1 test asserting `create --addendum-to`'s stdout whole or its last line, `fi_mr_child_letter_outside_mask_usage`; review r1 I11 added four and renamed `fj1_hot_no_free_letter_for_parent`, which does not exist): their tests change with the J2 build: `resolved <GP>` (RED <RED>).
````

#### Edit B21: `design/FOLLOWUPS.md` (replace)

````text
  - **(2) r1** (added `e86d6771`, review r1 I1, I5, I9): AT21 runs right after the `--shapes` file is read and σ_base computed, before AT18; its "No seat for a new root" form; option (1)'s command ends with " …"; rows `fj2_at21_text`, `fj2_at21_option1_runs`, `fj2_at21_no_seat_for_new_root`, `fj2_at21_no_live_root_seat` (now run): `owed-to-build`.
````

````text
  - **(2) r1** (added `e86d6771`, review r1 I1, I5, I9): AT21 runs right after the `--shapes` file is read and σ_base computed, before AT18; its "No seat for a new root" form; option (1)'s command ends with " …"; rows `fj2_at21_text`, `fj2_at21_option1_runs`, `fj2_at21_no_seat_for_new_root`, `fj2_at21_no_live_root_seat` (now run): `resolved <GK>` (RED <RED>).
````

#### Edit B22: `design/FOLLOWUPS.md` (replace)

````text
  - **(3) r1** (added `e86d6771`, review r1 C1, I2, I7, I13): AT22 in step 8, a privacy-replaced root-made seat (and `@<h>` whose `@<p>` keeps its seed) counted as kept; AT22's <replaced seats> (its final form: line (3) r1-open); AT80 deferred to step 10 for a new root's hot parent; a new-root successor's `mr verify` lines (T20's and the heir plate checks) end with <chain cards>; rows `fj2_at22_privacy_replacement`, `fj2_at22_new_root_added_seats_only`, `fj2_at80_new_root_lacks_hot_parent`, `fj2_at21_hot_parent_root_made`, `fj2_newroot_carry_over_runs`: `owed-to-build`.
````

````text
  - **(3) r1** (added `e86d6771`, review r1 C1, I2, I7, I13): AT22 in step 8, a privacy-replaced root-made seat (and `@<h>` whose `@<p>` keeps its seed) counted as kept; AT22's <replaced seats> (its final form: line (3) r1-open); AT80 deferred to step 10 for a new root's hot parent; a new-root successor's `mr verify` lines (T20's and the heir plate checks) end with <chain cards>; rows `fj2_at22_privacy_replacement`, `fj2_at22_new_root_added_seats_only`, `fj2_at80_new_root_lacks_hot_parent`, `fj2_at21_hot_parent_root_made`, `fj2_newroot_carry_over_runs`: `resolved <GN>` (RED <RED>).
````

#### Edit B23: `design/FOLLOWUPS.md` (replace)

````text
  - **(4) r1** (added `e86d6771`, review r1 I13 (a)): part 1b's <list> in capitals, each once, ascending; row `fj2_flag_root_letters_values`: `owed-to-build`.
````

````text
  - **(4) r1** (added `e86d6771`, review r1 I13 (a)): part 1b's <list> in capitals, each once, ascending; row `fj2_flag_root_letters_values`: `resolved <GA>` (RED <RED>).
````

#### Edit B24: `design/FOLLOWUPS.md` (replace)

````text
  - **(10) r1** (added `e86d6771`, review r1 I3, I4): AT28 and the successor's rehearsal line once per root plate (a root plate the card no longer uses: line (10) r1-open); AT87c's, AT26b's, AT21's and the `--root-letters` help and usage texts name every kit line "root … made letters …" of this set's cards; rows `fj2_t21_at28_addendum`, `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`, `fj2_root_letters_*`: `owed-to-build`.
````

````text
  - **(10) r1** (added `e86d6771`, review r1 I3, I4): AT28 and the successor's rehearsal line once per root plate (a root plate the card no longer uses: line (10) r1-open); AT87c's, AT26b's, AT21's and the `--root-letters` help and usage texts name every kit line "root … made letters …" of this set's cards; rows `fj2_t21_at28_addendum`, `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`, `fj2_root_letters_*`: `resolved <GK>` (RED <RED>).
````

#### Edit B25: `design/FOLLOWUPS.md` (replace)

````text
  - **(3) r1-open** (added `92025f32`, J2-OPEN-R1 Q1 A, owner 2026-10-14): AT22's <replaced seats> is each `--replace` seat but `@<h>` that is a seed replacement and each added seat, each whose letter a `creator` or `heir` role of the run lists (never a privacy replacement, `@<h>`, or a co-signer's or no-role letter); AT22's empty form ("… and this run gives the new root no seat (…). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (…) at a new letter each …"); rows `fj2_at22_privacy_replacement`, `fj2_at22_privacy_replacement_runs`, `fj2_at22_privacy_beside_seed`, `fj2_at22_cosigner_seed_replacement`, `fj2_at22_new_root_added_seats_only`: `owed-to-build`.
````

````text
  - **(3) r1-open** (added `92025f32`, J2-OPEN-R1 Q1 A, owner 2026-10-14): AT22's <replaced seats> is each `--replace` seat but `@<h>` that is a seed replacement and each added seat, each whose letter a `creator` or `heir` role of the run lists (never a privacy replacement, `@<h>`, or a co-signer's or no-role letter); AT22's empty form ("… and this run gives the new root no seat (…). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (…) at a new letter each …"); rows `fj2_at22_privacy_replacement`, `fj2_at22_privacy_replacement_runs`, `fj2_at22_privacy_beside_seed`, `fj2_at22_cosigner_seed_replacement`, `fj2_at22_new_root_added_seats_only`: `resolved <GK>` (RED <RED>).
````

#### Edit B26: `design/FOLLOWUPS.md` (replace)

````text
  - **(10) r1-open** (added `92025f32`, J2-OPEN-R1 Q1's sibling and Q2 A, owner 2026-10-14): AT28's trigger, the successor's rehearsal line's and AT29's count a kept seat as AT22's <kept seats> (a privacy replacement kept), `@<h>` aside; AT28 and the rehearsal line name only the root plates that made one of <kept root letters> (`--root-letters` ∩ the new card's seat letters; "letter <L>" for one); rows `fj2_t21_at28_addendum`, `fj2_t21_at28_successor_runs`, `fj2_t21_at28_privacy_only`, `fj2_t21_at29_privacy_replacement`, `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`, `fj2_t21_unused_root_plate`, `fj2_at21_option1_runs`: `owed-to-build`.
````

````text
  - **(10) r1-open** (added `92025f32`, J2-OPEN-R1 Q1's sibling and Q2 A, owner 2026-10-14): AT28's trigger, the successor's rehearsal line's and AT29's count a kept seat as AT22's <kept seats> (a privacy replacement kept), `@<h>` aside; AT28 and the rehearsal line name only the root plates that made one of <kept root letters> (`--root-letters` ∩ the new card's seat letters; "letter <L>" for one); rows `fj2_t21_at28_addendum`, `fj2_t21_at28_successor_runs`, `fj2_t21_at28_privacy_only`, `fj2_t21_at29_privacy_replacement`, `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`, `fj2_t21_unused_root_plate`, `fj2_at21_option1_runs`: `resolved <GK>` (RED <RED>).
````

#### Edit B27: `design/FOLLOWUPS.md` (replace)

````text
  - **(10) r1-open `@<h>`** (added `92025f32`, an architect's note on J2-OPEN-R1 Q1's sibling): no TRACE row covers a successor whose only kept root-made seat is `@<h>` (a room successor dropping `@<p>`; §5e: no AT28 and no rehearsal line). The build first checks whether `create` accepts a hot seat numbered below its parent's; if it does, it adds a row (no line beginning "before you engrave this card", no rehearsal line) and stops to ask for the fixture: `owed-to-build`.
````

````text
  - **(10) r1-open `@<h>`** (added `92025f32`, an architect's note on J2-OPEN-R1 Q1's sibling): no TRACE row covers a successor whose only kept root-made seat is `@<h>` (a room successor dropping `@<p>`; §5e: no AT28 and no rehearsal line). The build first checks whether `create` accepts a hot seat numbered below its parent's; if it does, it adds a row (no line beginning "before you engrave this card", no rehearsal line) and stops to ask for the fixture: `resolved <GK>` (RED <RED>).
````

#### Edit B28: `design/FOLLOWUPS.md` (replace)

````text
  - **(13) r1** (added `e86d6771`, review r1 I6): the heir plate check for a seat a room successor adds; a new-root successor prints today's day-0 heir line with <chain cards> in place of §5e's; rows `fj2_heir_check_room_successor_added_seat`, `fj2_heir_check_new_root_successor`: `owed-to-build`.
````

````text
  - **(13) r1** (added `e86d6771`, review r1 I6): the heir plate check for a seat a room successor adds; a new-root successor prints today's day-0 heir line with <chain cards> in place of §5e's; rows `fj2_heir_check_room_successor_added_seat`, `fj2_heir_check_new_root_successor`: `resolved <GK>` (RED <RED>).
````

#### Edit B29: `design/FOLLOWUPS.md` (replace)

````text
  - **(15) r1** (added `e86d6771`, review r1 I12, I15): the J2 pages' `@I` and `@J`, and the "Adding a person" page's `--no-other-addenda` sentence; rows `fj2_proc_page_*`: `owed-to-build`.
````

````text
  - **(15) r1** (added `e86d6771`, review r1 I12, I15): the J2 pages' `@I` and `@J`, and the "Adding a person" page's `--no-other-addenda` sentence; rows `fj2_proc_page_*`: `resolved <GP>` (RED <RED>).
````

#### Edit B30: `design/FOLLOWUPS.md` (replace)

````text
  - **(16) r1** (added `e86d6771`, review r1 I8): RPI regenerated also from *Texts J2 amends* (`--root-first-card` in "The first sitting", step 5, RPI:142, and its worked example, RPI:211, at `b3950a26`); row `fj2_proc_first_sitting_text`: `owed-to-build`.
````

````text
  - **(16) r1** (added `e86d6771`, review r1 I8): RPI regenerated also from *Texts J2 amends* (`--root-first-card` in "The first sitting", step 5, RPI:142, and its worked example, RPI:211, at `b3950a26`); row `fj2_proc_first_sitting_text`: `resolved <GP>` (RED <RED>).
````

#### Edit B31: `design/FOLLOWUPS.md` (replace)

````text
  - **(2), (8) r3** (added `4b4cd032`, review r3 I1; J2-OPEN-R3 Q1 ruled option D, owner 2026-10-14, folded in `d0a6d47f`): AT21's line, when option (2) prints its command, and AT18's line 4, in both forms, end "and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)" (§5e item 9; the hot source line follows the clause); `fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made` and `fj2_at18_hot_line` run the filled command first without a consent flag (exit 1, refused naming `--hot-cold-seed`, no card) and then with `--hot-cold-seed` (exit 0); rows `fj2_at21_text`, `fj2_at21_cosigner_seat_ordinary`, `fj2_flag_root_letters_values`, `fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made`, `fj2_at21_option2_runs`, `fj2_at18_slots_text`, `fj2_at18_slots_runs`, `fj2_at18_eight_shapes`, `fj2_at18_hot_line`: `owed-to-build`.
````

````text
  - **(2), (8) r3** (added `4b4cd032`, review r3 I1; J2-OPEN-R3 Q1 ruled option D, owner 2026-10-14, folded in `d0a6d47f`): AT21's line, when option (2) prints its command, and AT18's line 4, in both forms, end "and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)" (§5e item 9; the hot source line follows the clause); `fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made` and `fj2_at18_hot_line` run the filled command first without a consent flag (exit 1, refused naming `--hot-cold-seed`, no card) and then with `--hot-cold-seed` (exit 0); rows `fj2_at21_text`, `fj2_at21_cosigner_seat_ordinary`, `fj2_flag_root_letters_values`, `fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made`, `fj2_at21_option2_runs`, `fj2_at18_slots_text`, `fj2_at18_slots_runs`, `fj2_at18_eight_shapes`, `fj2_at18_hot_line`: `resolved <GN>` (RED <RED>).
````

#### Edit B32: `design/FOLLOWUPS.md` (replace)

````text
  - **(3) r3** (added `4b4cd032`, review r3 I2): in a `--supersedes` run given `--root -`, AT80 is deferred to step 10 only when `--replace @<p>` is a seed replacement and `<P'>` is the letter `--seat-map` gives `@<p>`; with `@<p>` kept or privacy-replaced it fires at step 9 in its parent-kept form; row `fj2_at80_kept_parent_not_deferred`: `owed-to-build`.
````

````text
  - **(3) r3** (added `4b4cd032`, review r3 I2): in a `--supersedes` run given `--root -`, AT80 is deferred to step 10 only when `--replace @<p>` is a seed replacement and `<P'>` is the letter `--seat-map` gives `@<p>`; with `@<p>` kept or privacy-replaced it fires at step 9 in its parent-kept form; row `fj2_at80_kept_parent_not_deferred`: `resolved <GN>` (RED <RED>).
````

#### Edit B33: `design/FOLLOWUPS.md` (replace)

````text
  - **r3 I3** (row-text defect; review r3, `design/agent-reports/fold-j2-spec-r3.md`, persisted in `a2904108`, § I3; must-fix in the J2 build's RED commit under the J2 last-round rule (owner: from r3, row-text Importants go to the build, not folded into TRACE)) `fj2_heir_check_addendum`'s privacy half, "J1's S command with `--replace @2 --word1 @2=F1 --keys @2=F2r1` in place of `--word1 @2=H1 --keys @2=H2r1`", gives `--replace @2` twice if applied as written (S already holds `--replace @2`, and its `@2=H2r1` sits inside one `--keys` with @0 and @1), so the literal command is refused, usage, exit 2, "`--replace @2` is given twice", not the pinned exit 0. The build applies the report's exact replacement (its **Fix text**, verbatim): replace the clause with: "J1's S command with `--word1 @2=F1` in place of `--word1 @2=H1`, `@2=F2r1` in place of `@2=H2r1` inside its `--keys`, and `--role carol=heir:F` in place of `--role carol=cosigner:H` (S's own `--replace @2` kept, now a privacy replacement of @2): exit 0, …" (the rest unchanged). Owed to the build as a must-fix FOLLOWUPS line (row-text).: `owed-to-build`.
````

````text
  - **r3 I3** (row-text defect; review r3, `design/agent-reports/fold-j2-spec-r3.md`, persisted in `a2904108`, § I3; must-fix in the J2 build's RED commit under the J2 last-round rule (owner: from r3, row-text Importants go to the build, not folded into TRACE)) `fj2_heir_check_addendum`'s privacy half, "J1's S command with `--replace @2 --word1 @2=F1 --keys @2=F2r1` in place of `--word1 @2=H1 --keys @2=H2r1`", gives `--replace @2` twice if applied as written (S already holds `--replace @2`, and its `@2=H2r1` sits inside one `--keys` with @0 and @1), so the literal command is refused, usage, exit 2, "`--replace @2` is given twice", not the pinned exit 0. The build applies the report's exact replacement (its **Fix text**, verbatim): replace the clause with: "J1's S command with `--word1 @2=F1` in place of `--word1 @2=H1`, `@2=F2r1` in place of `@2=H2r1` inside its `--keys`, and `--role carol=heir:F` in place of `--role carol=cosigner:H` (S's own `--replace @2` kept, now a privacy replacement of @2): exit 0, …" (the rest unchanged). Owed to the build as a must-fix FOLLOWUPS line (row-text).: `resolved <GK>` (RED <RED>).
````

#### Edit B34: `design/FOLLOWUPS.md` (replace)

````text
- **Owning phase:** the fold J J2 build.
- **Status:** `owed-to-build`
````

````text
- **Owning phase:** the fold J J2 build.
- **Status:** `owed-to-build` for (18) and (18) r1 only (the toolkit manual, closed by step 10's edits M1 to M3); every other line `resolved` by its GREEN commit (RED <RED>, last GREEN <GP>)
````

#### Edit B35: `design/FOLLOWUPS.md` (replace)

````text
  - **(2) r4** (added by the J2 plan fold, J2-PLAN-OPEN Q1 = A; FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`): mr-cli `create --addendum-to` with `--root -`, AT21's 8-shapes form (§5e *AT21*, *Eight shapes*); row `fj2_at21_eight_shapes`: `owed-to-build`.
````

````text
  - **(2) r4** (added by the J2 plan fold, J2-PLAN-OPEN Q1 = A; FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`): mr-cli `create --addendum-to` with `--root -`, AT21's 8-shapes form (§5e *AT21*, *Eight shapes*); row `fj2_at21_eight_shapes`: `resolved <GN>` (RED <RED>).
````

#### Edit B36: `design/FOLLOWUPS.md` (replace)

````text
  - **(13) Q2** (added by the J2 plan fold, J2-PLAN-OPEN Q2 = B; FOLLOWUPS `mr-fold-j2-plan-q2-heir-bag-plates`): mr-codec `error::heir_plate_check` (fold I's line) and `error::heir_plate_check_chain` (J2's) print `--seeds \"<NAME>_PLATES\" --keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\"`, then ", <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each" (§5e *The heir plate check on a later card*, §7 `create` *Root mode: day-0 checks*; `--seeds`: the J2 plan's S1 fold, one heir on two or more seats); rows `fj2_heir_check_*` (`fj2_heir_check_two_seats` among them), `fi_checklist_heir_plate_check_and_rerun_branch`, `fi_checklist_j1_heir_plate_check_passes`: `owed-to-build`.
````

````text
  - **(13) Q2** (added by the J2 plan fold, J2-PLAN-OPEN Q2 = B; FOLLOWUPS `mr-fold-j2-plan-q2-heir-bag-plates`): mr-codec `error::heir_plate_check` (fold I's line) and `error::heir_plate_check_chain` (J2's) print `--seeds \"<NAME>_PLATES\" --keys \"<NAME>_BAG_MK1_PLATE_1\" \"<NAME>_BAG_MK1_PLATE_2\"`, then ", <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each" (§5e *The heir plate check on a later card*, §7 `create` *Root mode: day-0 checks*; `--seeds`: the J2 plan's S1 fold, one heir on two or more seats); rows `fj2_heir_check_*` (`fj2_heir_check_two_seats` among them), `fi_checklist_heir_plate_check_and_rerun_branch`, `fi_checklist_j1_heir_plate_check_passes`: `resolved <GK>` (RED <RED>).
````

#### Edit B37: `design/FOLLOWUPS.md` (replace)

````text
  - **(2) r1-front** (added by the J2 plan review r1 fold, `front` I1, owner 2026-10-16: option (1) not printed whenever AT18 would refuse, and answer (a)): mr-cli `create --addendum-to` with `--root -`, AT21's *No room* form, and AT18 in place of AT21 when option (2) would not print either (§5e *AT21*, *No room*); rows `fj2_at21_no_room_slots`, `fj2_at21_no_room_no_seat`, `fj2_at21_eight_shapes`: `owed-to-build`.
````

````text
  - **(2) r1-front** (added by the J2 plan review r1 fold, `front` I1, owner 2026-10-16: option (1) not printed whenever AT18 would refuse, and answer (a)): mr-cli `create --addendum-to` with `--root -`, AT21's *No room* form, and AT18 in place of AT21 when option (2) would not print either (§5e *AT21*, *No room*); rows `fj2_at21_no_room_slots`, `fj2_at21_no_room_no_seat`, `fj2_at21_eight_shapes`: `resolved <GN>` (RED <RED>).
````

<!-- Section P's toolkit region (letter T). Written by section P's author;
     the blocks were applied with --step T in a scratch worktree of the
     toolkit at origin/master fc420d11 (/scratch/code/shibboleth/mt-j2-sec-P);
     the lead numbers the step (after the last GREEN step). -->

### Step 9: the toolkit PR (Build impact (18), letter T)

#### Items

- Build impact **(18)** and **(18) r1**: the `mr` chapter of
  bg002h/mnemonic-toolkit (`docs/manual/src/40-cli-reference/45-mr.md`)
  in lockstep: `--root-first-card` and `--root-letters` in `create`'s
  flag table, with their help (AT24; §5e *Root-made seats*); T25 (AT23),
  AT26, AT20, AT27, AT31 and the reworded later-card line in the chapter's
  "Root-mode texts"; the root-mode section's later-card sentence (its
  "Rotation, replacement and loss" sentence kept until J3, as (18) says);
  the four RPI copies (the root plate paragraph, "Later cards", "The
  first sitting", step 5, and its worked example), as step P's RPI; `mr
  procedure`'s list (20 lines) and its three new pages; and a new section,
  "Later cards and roots (fold J, slice J2)", with `--seat-map` on later
  cards, AT17, AT18, AT21 (its forms), AT22 (both forms), AT25, AT26b,
  AT28, AT29, AT32, AT87c, the successor's rehearsal line, H-S's new-root
  source line, the heir plate check on a later card, and §5e item 8 (a
  whole command in one backtick pair); and fold I's heir plate check
  in "Root-mode texts" (J2 plan Q2, edit T18). FOLLOWUPS
  `mr-fold-j2-build` (18) and (18) r1, closed by the toolkit PR's merge.
- Every text is copied from the spec by script (`spec_text` extraction of
  §5e's quoted texts, the spec's lines joined, `\"` read as `"`; the three
  pages are `mr procedure`'s output after step P, `target/gate/P-pages.txt`
  of step 7). Not edited: `tests/cli-subcommands.list` (J2 adds no verb).

#### The MAN lines, re-resolved at `origin/master` `fc420d11`

| Text | At `1b788d7b` (Build impact (18)) | At `fc420d11` | Edit |
|---|---|---|---|
| "The first sitting", step 5 | MAN:691 | MAN:693 | T6 |
| its worked example | MAN:760 | MAN:762 | T7 |
| the root plate paragraph | MAN:1073 | MAN:1076 | T8 |
| "Later cards" | MAN:1196 | MAN:1197-1199 | T9 |
| the root-mode section's later-card sentences | MAN:3512-3516 | MAN:3553-3557 | T4, T5 |
| the kit notes' later-card line | (not cited) | MAN:5642-5644 | T16 |
| `create`'s `--root-label-set-id` row (anchor) | | MAN:2734 | T1 |

#### The run

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit fetch origin
git -C /scratch/code/shibboleth/mnemonic-toolkit rev-parse --short=8 origin/master
```

Expected: `fc420d11` (any other: run `--step T --check` first; a FAIL:
stop and ask, the chapter moved). Then, as J1's step 12 (its commands,
with J2's paths):

```sh
git -C /scratch/code/shibboleth/mnemonic-toolkit worktree add -b build/mr-fold-j2-manual ../mt-mr-fold-j2-manual origin/master
cd /scratch/code/shibboleth/mt-mr-fold-j2-manual
P=/scratch/code/shibboleth/mr-fold-j2-build
M=/scratch/code/shibboleth/mt-mr-fold-j2-manual/target/debug/mnemonic
python3 $P/scripts/plan-edits.py $P/design/PLAN_build_fold-j2.md --step T --root .
for v in create upgrade verify decode member address current child export procedure; do diff <($P/target/debug/mr $v --help | grep -oE -- '^ +(-[a-zA-Z], )?--[a-z][a-z0-9-]+' | sed 's/^ *//' | grep -v -- '--help' | sort -u) <(awk -v v="$v" 'BEGIN{h="## `mr " v "`"} index($0,h)==1{f=1;next} /^## /{f=0} f' docs/manual/src/40-cli-reference/45-mr.md | grep -oE -- '--[a-z][a-z0-9-]+' | sort -u) | grep '^<'; done; echo flags-checked
DOC_GATE_TEST_TMP=$P/target/gate/doc-gate-test bash ci/doc-gate-guard.test.sh > $P/target/gate/manual-guard.log 2>&1; echo "guard-test exit $?"
cargo build --bin mnemonic > $P/target/gate/manual-mnemonic.log 2>&1; echo "mnemonic-build exit $?"
cd docs/manual && make audit MR_BIN=$P/target/debug/mr MNEMONIC_BIN=$M MK_BIN=/scratch/cache/ci-tools/bin/mk MS_BIN=/scratch/cache/ci-tools/bin/ms MD_BIN=/scratch/cache/ci-tools/bin/md > $P/target/gate/manual-audit.log 2>&1; echo "audit exit $?"; cd ../..
tail -3 $P/target/gate/manual-audit.log
MNEMONIC_BIN=$M MD_BIN=/scratch/cache/ci-tools/bin/md MS_BIN=/scratch/cache/ci-tools/bin/ms MK_BIN=/scratch/cache/ci-tools/bin/mk bash ci/doc-flag-lint.test.sh > $P/target/gate/manual-flaglint.log 2>&1; echo "flag-lint-test exit $?"
tail -2 $P/target/gate/manual-flaglint.log
make -C docs/manual pdf MERMAID_FILTER=skip > $P/target/gate/manual-pdf.log 2>&1; echo "pdf exit $?"
git status --short
```

Expected: `plan-edits: applied 18 edit(s) of step T to 1 file(s)`; no line
beginning `<`, then `flags-checked`; `guard-test exit 0`; `mnemonic-build
exit 0`; `audit exit 0`; `flag-lint-test exit 0`; `pdf exit 0`; `git
status --short` lists ` M docs/manual/src/40-cli-reference/45-mr.md` and
nothing else. **Not run by this section** (it needs step P's `mr`, built
with every J2 step): the lead runs them on the assembled build. Any other
result: stop and ask, and commit nothing. Then write
`$P/target/gate/manual-msg.txt` (below, the attribution lines last) and:

```sh
cd /scratch/code/shibboleth/mt-mr-fold-j2-manual && test -s $P/target/gate/manual-msg.txt && git add docs/manual/src/40-cli-reference/45-mr.md && git status --short && git commit -F $P/target/gate/manual-msg.txt && git push -u origin build/mr-fold-j2-manual && echo manual-pushed
```

Expected: the file as `M `, the commit, then `manual-pushed`.
`$P/target/gate/manual-msg.txt`:

```text
manual: mr chapter, refugium fold J slice J2

In lockstep with bg002h/mnemonic-refugium's fold J slice J2 build (spec
"Fold J, slice J2", Build impact (18)): create's --root-first-card and
--root-letters with their help; T25 (AT23), AT26, AT20, AT27, AT31 and
the reworded later-card line in "Root-mode texts"; the root-mode
section's later-card sentences; the four procedure copies (the root
plate paragraph, "Later cards", "The first sitting", step 5, and its
worked example); mr procedure's list and its three new pages ("Adding a
person (addendum)", "Replacing a seat", "A new set when letters run
out"); a section "Later cards and roots (fold J, slice J2)" with
--seat-map on later cards, AT17, AT18, AT21, AT22, AT25, AT26b, AT28,
AT29, AT32, AT87c, the successor's rehearsal line and the heir plate
check on a later card; fold I's heir plate check with one quoted --keys
value per mk1 plate (J2 plan Q2). make audit MR_BIN=<the build's mr>: OK;
ci/doc-flag-lint.test.sh: OK; ci/doc-gate-guard.test.sh: OK; make pdf: OK.
```

#### Dependencies on other sections

- T1's cells: `--root-first-card`'s is AT24 and `--root-letters`' the
  spec's help, word for word; steps F's rows `fj2_at24_help_text` and
  `fj2_flag_root_letters_help` pin the build's help to the same words.
  T1 writes the flag `--root-letters <letters>` (as `--seat-map
  <letters>`); if step F gives `--root-letters` another `value_name`, T1's
  cell takes F's (the flag lint reads flag names only).
- T6 to T9 are step P's P10 to P13, applied to the manual's copy of the
  procedures (the same text).
- T11's three pages are `mr procedure`'s output after step P
  (`P-pages.txt`, sha256 `ba73c002…0a48`), title, empty line, body.

#### Author choices

- **T-A1** J2's texts sit in one new section, "Later cards and roots
  (fold J, slice J2)", after J1's "Later cards (fold J, slice J1)" and
  before "Root-mode texts", in J1's form (a bold lead, then each text in
  a `text` block, `<x>` raw inside the block, written `\<x\>` outside
  code as the chapter does); the texts that amend a root-mode text already
  in "Root-mode texts" (T25, AT26, AT20, AT27, the later-card line, AT31)
  are placed there instead, in its `> ` form.
- **T-A2** AT21 is shown as its two fixed parts around `` `<command>` ``,
  with a lead saying what the command is (the spec composes it from §5d's
  *The successor command*); AT18 as its lines' fixed parts, in order.

#### Candidate J2-PLAN-OPEN questions

- T9 follows step P's P-Q1 (built for A: "Later cards" ends "Loss and
  theft are a later version of `mr`'s.").

#### Not covered

- The manual's lint, flag-lint test, guard test and PDF build with J2's
  `mr` (above: the lead's). In this section's scratch toolkit worktree,
  with `mr` built from step P plus scratch stubs of F's two flags (help
  text "STUB"), a Python form of the flag loop found no flag of any verb
  missing from its section; `make audit` was not run.
- cspell, markdownlint and the anchor and index checks on the new
  headings ("### Adding a person (addendum)", "### Replacing a seat", "###
  A new set when letters run out", "## Later cards and roots (fold J,
  slice J2)"): not run.

#### New wordings (manual prose, not printed by `mr`)

The manual's own sentences around the spec texts (not `mr` output, so
not `design/WORDING_REVIEW.md` items; listed for the reviewer): T2's
"and needs `--root-first-card`, your statement that this is each root's
first card on this network (…)"; T3's AT26 clause; T5's later-card
sentences ("Later cards are addenda or successors, with ordinary seeds:
… (\"Later cards and roots (fold J, slice J2)\" below). Rotation,
replacement and loss are fold J's."); T10's "The six pages fold J adds
(slices J1 and J2)"; T12's AT27 gloss; T17's section lead and the bold
lead of each text.

#### Machine checks (run by this section's author)

- `python3 scripts/plan-edits.py <these blocks> --step T --root
  /scratch/code/shibboleth/mt-j2-sec-P` (a detached worktree of the
  toolkit at `fc420d11`): `plan-edits: applied 18 edit(s) of step T to 1
  file(s)`; `git diff --stat`: `1 file changed, 365 insertions(+), 17
  deletions(-)` (with T18, the r1 fold's measurement); each new page
  heading occurs once.
- Every quoted text in T1 and T13 to T17 is extracted from
  `design/SPEC_refugium_mr1.md` at `d7447993` by script (each text found
  by its first and last words in §5e's joined lines), never retyped.
- No `<x>` outside a code span or block in the new prose (checked by
  script: each is `\<x\>`).

#### Edit T1: `docs/manual/src/40-cli-reference/45-mr.md` (insert-after)

````text
| `--root-label-set-id` | Put the card's set id on every root plate's label (T24; only with `--root -`) |
````

````text
| `--root-first-card` | Confirm that this `--root` run is the root's first card on this network, or a re-run at that card's sitting. A statement, not a check. Confirming it falsely gives every seed the root made before to the new set again: a departed or stolen holder's letter is then a key to the new set |
| `--root-letters <letters>` | The letters your set's roots made, as every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill |
````

#### Edit T2: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
**Giving the roots.** `--root -` is repeatable, one root per occurrence in command-line order.
````

````text
**Giving the roots.** `--root -` is repeatable, one root per occurrence in command-line order,
and needs `--root-first-card`, your statement that this is each root's first card on this
network (T25, AT23: usage, exit 2, before any prompt; "Later cards and roots (fold J, slice
J2)" below).
````

#### Edit T3: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
letters B and D; it makes no other card``; the plate lines of the heirs' children (and the hot
````

````text
letters B and D; it makes no other card``, then ``root 1: you attested this is its first card
on main`` (AT26, the run's network); the plate lines of the heirs' children (and the hot
````

#### Edit T4: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
lines, the J11 line, the re-mint sheet and the later-card line; "Recovery without mr" is
````

````text
lines, the J11 line, the re-mint sheet, the later-card line and AT31; "Recovery without mr" is
````

#### Edit T5: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
heir; co-signers' kits are unchanged. Later cards follow today's rules: root-made seeds are
ordinary seeds given by their words or keys. Rotation, replacement and loss are fold J's.
````

````text
heir; co-signers' kits are unchanged. Later cards are addenda or successors, with ordinary
seeds: root-made seeds stay ordinary seeds given by their words or keys, every later card of
the set takes `--root-letters`, and a new root joins the set only on a successor that
replaces every seat the old root made ("Later cards and roots (fold J, slice J2)" below).
Rotation, replacement and loss are fold J's.
````

#### Edit T6: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
   --root - --keys @0=… --role … --seat-map … > report.txt`, NET the
````

````text
   --root - --root-first-card --keys @0=… --role … --seat-map … > report.txt`, NET the
````

#### Edit T7: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
--root - --keys
````

````text
--root - --root-first-card --keys
````

#### Edit T8: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
same first card; anything later is a later version of `mr`'s), that `mr child` on the
````

````text
same first card, which `create` asks you to confirm with
`--root-first-card`; a later card takes no root but a new one, on a
successor that replaces every seat the old root made), that `mr child` on the
````

#### Edit T9: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
**Later cards** follow today's rules. Root-made seeds are then ordinary
seeds, given by their words (steps 1 to 2) or by their keys; wipe as step
5 once the words are used. Rotation, replacement and loss are a later version of `mr`'s.
````

````text
**Later cards** are addenda or successors, with ordinary seeds (`mr
procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`);
give `create` `--root-letters` with your root letters on each.
Root-made seeds are then ordinary seeds, given by their words (steps 1
to 2) or by their keys; wipe as step 5 once the words are used. Loss
and theft are a later version of `mr`'s.
````

#### Edit T10: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
the-journal: The journal
```

The three pages fold J adds, word for word as `mr procedure <name>` prints them (the
````

````text
the-journal: The journal
adding-a-person-addendum: Adding a person (addendum)
replacing-a-seat: Replacing a seat
a-new-set-when-letters-run-out: A new set when letters run out
```

The six pages fold J adds (slices J1 and J2), word for word as `mr procedure <name>` prints them (the
````

#### Edit T11: `docs/manual/src/40-cli-reference/45-mr.md` (insert-before)

````text
### Synopsis

```sh
mr procedure [OPTIONS] [name]
```
````

````text
### Adding a person (addendum)

```text
Adding a person (addendum)

Adding a person: the new person gets an ordinary seed at a free
letter and its own ms1 plate, and the addendum card goes into every
kit: one per holder of a letter on the card, and a new kit for the new
person. For each kit: mail or hand over the card and plates, have the
holder run `mr verify MR1_CARD --network NET --digest DIGEST` and tell
you it passed, and write both in the journal. Give `--kits-updated`
only after every holder has confirmed.

1. Make the new person's seed at a free letter: choose word 1 from a
free letter's words, and dice or pills for the rest (`mr create
--addendum-to` lists the free letters when it refuses a used one), and
engrave its ms1 plate. 2. Export the new seed's key at the seat's
path: run `mr create --addendum-to` without it, and it prints the
path. 3. Run `mr create --addendum-to` with every other card of this
set as `--card`, and `--no-other-addenda` when none of them is an
addendum of the live card, the new
person in a role and, if a root made any seed of this set,
`--root-letters` with the letters from every line "root … made
letters …" in the kit notes of this set's cards (the first card's,
and each successor's made with `--root -`): `create` then prints the root's
move check, which runs before the card is engraved. 4. Follow the order of an addition that `create`
prints; if the new person is an heir, run the heir plate check it
prints before sealing the bag.

Call each holder. They read the first 8 characters of the digest on
the first "card digest: " line that `mr verify MR1_CARD --network
NET --digest DIGEST` prints, and you compare them with the journal; a
holder without `mr` reads instead the last 8 characters of the card's
first string, and you compare them with the same characters of your
own copy of the card. Then write "confirmed".

MR1_CARD is the addendum's strings, NET the network your kit notes
name, and DIGEST the addendum's card digest, which `create` printed.
In the journal write: the new seed made (its letter, never its words);
its ms1 plate and each mk1 plate engraved; "mailed DIGEST_8 to
HOLDER, DATE" for each card you send; "confirmed DIGEST_8 by HOLDER,
DATE" for each holder whose check passed; and the day every kit holds
the card.
```

### Replacing a seat

```text
Replacing a seat

Replacing a seat: the seat keeps its number and
gets a new round; a new seed also gets a fresh letter (choose word 1
from a free letter's words; `mr create` lists them when it refuses a
used one). Each changed seat's key must be exported at its new path
before the card is made: run `mr create --supersedes` once without
those keys, with everything else the command takes, and it prints for
each one "seat @<i> (letter <L>): export its key at <path>". Export
each key there, from a clean signer holding its seed (never one that
was at a theft's scene), and run the command again with each as
`--keys @I=KEY`, I the seat's number; `mr` never derives a cold seat's
key from words. Name each replaced seat's seed: a new seed by the seed
in `--seeds` or its word 1 as `--word1 @I=WORD1`, the same seed
(privacy only) by `--word1 @I=` its own word 1; `create` says whether it read a
privacy or a seed replacement.

A signer that makes its own words: check word 1 against the free
letters `create` lists, and generate again if it falls in a used
letter's words (about U times in 16, with U letters used). A signer
you type words into: choose word 1 from a free letter's words. If you
skip this, nothing is lost: `create` refuses a used letter.

Give `--replace @I` for each seat to replace, I the seat's number;
several at once are allowed. If a root made any seed of this set, give
`--root-letters` with the letters from every line "root … made
letters …" in the kit notes of this set's cards (the first card's,
and each successor's made with `--root -`): `create` then prints the root's move check, which
runs before the card is engraved. A new root may back the new seeds
only when every seat your old root made is replaced. Follow the order
of a successor that `create` prints; for each replaced heir seat, run
the heir plate check it prints before sealing the bag.

In the journal write: each new seed made (its letter, never its
words); each ms1 and mk1 plate engraved; the successor made; each kit
updated; each sweep done.
```

### A new set when letters run out

```text
A new set when letters run out

A set has 16 letters, A to P, and a letter stays used while its
plates are kept, retired seats included. When none is free, `create`
refuses a new or replaced seat's seed, and the way out is a new seed
set: a new first card, not a successor.

Which seeds carry: a seed never compromised may fill a seat of the
new set, keeping its letter, on a round above every round its letter
has on any card of this set (`mr decode` prints each card's seats and
rounds): give that seat `--round @J=R`, J that seat's number and R
that round, and its key
exported at the path `create` prints for it. A compromised seed never
carries: its seat gets a new seed. New seeds take any letter free in
the new set; a letter a retired seed of this set used may come back,
and `create` warns of it. A seed a root made carries only as an
ordinary seed, given by its key: never give the old root to `create`.

Run `mr create --network NET --shapes FILE --seat-map MAP --round
@J=R --keys @J=KEY --role NAME=ROLE:LETTERS --sibling OLD_CARD
--height H --time T`, MAP each seat's letter in seat order, J a seat's
number, with one `--round` for each carried seed's seat, one `--keys`
for each seat,
one `--role` for each holder and one `--sibling` for every card of
this set, retired cards included: the collision test then refuses any
key this set used. Never answer
`--no-other-cards-on-these-paths` here, and never make the new set at
round 0 from this set's seeds: that repeats this set's keys.

Then follow the order of a move that `create` prints: sweep every
shape of this set into the new set, and keep this set's cards and
plates, labelled as the order says, until `mr export` with every card
of this set finds nothing. In the journal write: the new set made, each
new seed made (its letter, never its words), each kit updated, each
sweep done.
```

````

#### Edit T12: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
> letter \<L\> is on no seat of this card  
````

````text
> letter \<L\> is on no seat of this card  
> letter \<L\>: replaced on this card   (AT27: on a successor or an addendum, in place of the line above; neither failed nor checked)  
````

#### Edit T13: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
> this root's mask does not list \<L\>  
````

````text
> this root's mask does not list \<L\>: this root makes only letters \<list\>, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`  
````

#### Edit T14: `docs/manual/src/40-cli-reference/45-mr.md` (insert-before)

````text
**T16, the seat map is required** (usage, exit 2):
````

````text
**T25, `--root-first-card` is required** (usage, exit 2, before any prompt; AT23; with several roots "root \<n\>" prints, in both places, as "roots" followed by every root's number joined as a list, "roots 1 and 2"):

> `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root \<n\> on \<network\> (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root \<n\> made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)

````

#### Edit T15: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
> root \<n\> has now made letters \<list\>; it makes no other card
````

````text
> root \<n\> has now made letters \<list\>; it makes no other card

**AT26** (the report, right after each root's line above; \<network\> the run's network as `mr` prints it):

> root \<n\>: you attested this is its first card on \<network\>
````

#### Edit T16: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````text
**The later-card line** (the creator's kit notes):

> later cards follow today's rules; root-made seeds are ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see "Restoring from the root plate" in `mr --help`) or their keys
````

````text
**The later-card line** (the creator's kit notes; \<list\> every mask letter of every root of the run, ascending, comma-separated):

> later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see "Restoring from the root plate" in `mr --help`) or their keys; give `create` `--root-letters \<list\>` on every later card of this set

**AT31** (the creator's kit notes of every `--root` run, right after the later-card line):

> later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass
````

#### Edit T17: `docs/manual/src/40-cli-reference/45-mr.md` (insert-before)

````text
## Root-mode texts
````

````text
## Later cards and roots (fold J, slice J2)

A root makes seeds at its first card only. An addendum takes no root (AT21); a successor
takes a new root only when it replaces every seat the old root made (AT22), and then
`--root -` is that root's first card. Every later card of a set made with `--root` takes
`--root-letters` with the letters from every line "root … made letters …" in the kit notes
of the set's cards: `create` then prints the root's move check (AT28). `--seat-map` is taken
on a later card as on a first card. A whole command these texts print is inside one
backtick pair, its parts joined by one space. The texts below are printed word for word,
`<x>` filled by `mr`, CAPITALS by you; the three pages are under `mr procedure` above.

**`--root-first-card`** (T25, AT23: usage, exit 2, before any prompt, when `--root -` is given
without it; "root \<n\>" prints as "roots 1 and 2" with several roots; with `--addendum-to`,
AT21 fires instead), then, in the report, AT26 right after each root's "has now made
letters" line:

```text
`--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root <n> on <network> (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root <n> made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)
```

```text
root <n>: you attested this is its first card on <network>
```

**`--root-letters`**: without it, a `--supersedes` run given `--root -` is refused (usage,
exit 2); a letter that fills no seat of the cards given is refused (AT87c, exit 1); a
`--supersedes` run given `--root -` prints the letters back (AT26b, stdout, before any
prompt):

```text
`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill
```

```text
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>). Copy the letters again from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if <L> is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out
```

```text
`--root-letters <list>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If any line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in <list>, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card
```

**T10, the old root given again** (AT25, exit 1; \<card id or key record\> "set \<set id\>",
"md1 \<policy id prefix\>" or "key record"):

```text
root <n> made seat @<i> of <card id or key record>: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root
```

**`--seat-map` on a later card**: an item at a seat this run keeps must be the letter the
cards give it (exit 1):

```text
`--seat-map`: item <k> gives seat @<i> letter <M>, but this set's cards give it <L> and this run does not replace it: give <L> there (only a `--replace` seat takes a new letter)
```

**AT21** (`--addendum-to` with `--root -`, exit 1, one line; nothing is read from stdin).
\<command\> is a room successor's command in its new-root form (`--root - --root-first-card
--seat-map <map>`), with `--root-letters <list>` after `--network <net>` when the run was
given `--root-letters`:

```text
a root makes seeds at its first card only, so root <n> cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (<free letters>), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to <card strings> <chain flags> …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made (<seats>, the hot seat @<h> included when root <n> made its parent) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters <letters> and <L+>, then run `<command>`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @<s>, filled by the new root's child at <L+>; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)
```

Without `--root-letters`, option (2) reads, and the line ends there:

```text
(2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command
```

When no seat is root-made and no added seat is one the new root fills, the text after option
(1)'s command reads (and option (2) is not printed):

```text
. A new root would make no seed here: a root makes only the creator's and the heirs' seeds
```

When every root-made seat is on retired cards only, the parenthesis "(\<seats\>, the hot seat
…)" reads:

```text
(none is left on this set's live cards)
```

When the new root fills the hot seat's parent, the hot source line is:

```text
seed <P'> is the new root's child: `create` derives it; give no seed and no records for it
```

**AT22** (`--supersedes` with `--root -` when a root-made seat is kept, exit 1, before any
prompt), then its form when the run gives the new root no seat:

```text
A new root cannot back seats <kept seats>: they come from your old root's words. Giving <replaced seats> a new root would leave you two root plates to guard, each backing part of the set. Give <replaced seats> an ordinary seed with its own plate, or replace every seat your old root made (<all root seats>, the hot seat included when your old root made its parent) to have one new root back them all
```

```text
A new root cannot back seats <kept seats>: they come from your old root's words, and this run gives the new root no seat (a seat replaced at its old letter keeps its seed; a co-signer's seat takes no root child). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (<all root seats>, the hot seat included when your old root made its parent) at a new letter each to have one new root back them all
```

**The move check** (AT28, stdout, right before the order of an addition or of a successor,
when `--root-letters` is given and the card keeps a root-made seat; with one letter, "any of
letters \<L\>" reads "letter \<L\>"):

```text
before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn (the lines "root … made letters …" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network <net> <new card strings> <chain cards>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back
```

**AT29** (after AT76's line for a kept root-made seat of an heir or of the hot parent, on a
room successor and in AT18's line 2):

```text
seat @<i> (letter <L>) is root-made and on no signer of yours: get its key at <path> in one of two ways: take the root plate out, run `mr child --network <net> --letters <L>`, load the words on a signer at this sitting with no passphrase, export the key, and wipe that signer; or ask its holder to export it from their own plate
```

**The successor's root rehearsal line** (the last line of the creator's kit notes on a
successor without `--root -` given `--root-letters`):

```text
rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing in turn each root plate of this set that made any of letters <kept root letters> (the lines "root … made letters …" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints "letter <L>: replaced on this card". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; <the procedure pointer "Rehearsing the root">. Then wipe the offline computer: <the wipe line>
```

**`mr child --check` on a successor or an addendum** (AT27, in place of "letter \<L\> is on no
seat of this card"), and **`mr child --letters` outside the mask** (AT20, usage, exit 2):

```text
letter <L>: replaced on this card
```

```text
this root's mask does not list <L>: this root makes only letters <list>, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`
```

**AT31** (the creator's kit notes of every `--root` run, right after the later-card line):

```text
later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass
```

**No room** (AT18, `--addendum-to`, exit 1, on stderr, in these lines: (1) "mr: ", the first
sentence, then the rest of line 1; (2) AT76 for each seat, each followed by AT29 where it
applies; (3) on a card with a hot seat, the hot line, then H-R's source line; (4) "Then run ",
the room successor's command, then the slots form or the 8-shapes form; (5) the new-set line):

```text
no room for this addendum: its shapes need <n> slots and this set has <r> left.
```

```text
no room for this addendum: this set's chain has 8 shapes, the most one chain holds.
```

```text
Room is the spare slots kept at the first card so that a later shape's addresses never collide with an earlier one's. You do not need a new wallet: a room successor keeps your seeds, ms1 plates, root plate and letters, and gives every seat a new round, so new keys, new addresses and new mk1 plates, with fresh room; the funds are swept into it and each signer registers the new card. First each holder exports their seat's key at its new path:
```

```text
seat @<h> is the hot seat: the successor derives its key at the new round from the same child, <P>/<len>/<j>: give `--hot-child <P>:<len>`,
```

```text
, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again).
```

```text
, <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again).
```

```text
Or start a new seed set with new seeds, giving every card of this set as `--sibling`. Never make a new first card from these seeds at round 0: it repeats this set's keys
```

**Letters run out** (AT17: its first sentence, then, on the same line, its way out):

```text
no letter is free for <what>: a set has 16 letters (A to P), and the cards of this set's chain have used <list>, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys
```

**The heir plate check on a later card** (stdout, in the closing checklist, for each heir
seat whose seed is new on the card), and **AT32**, `create --addendum-to`'s last line:

```text
before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id <id> --seeds "<NAME>_PLATES" --keys "<NAME>_BAG_MK1_PLATE_1" "<NAME>_BAG_MK1_PLATE_2" <chain cards>`, <NAME>_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and <NAME>_BAG_MK1_PLATE_1, <NAME>_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each
```

```text
next: put this card in every kit; see `mr procedure adding-a-person-addendum`
```

---

````

#### Edit T18: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

Fold I's heir plate check in "Root-mode texts", in J2-PLAN-OPEN Q2 = B's
form (`--keys` one quoted value per mk1 plate; review r1 `tail` I1) with
the S1 fold's `--seeds "<NAME>_PLATES"` (every ms1 plate of the bag), as
`error::heir_plate_check` prints it after step C.

````text
**The heir plate check** (the closing checklist, one per heir; the placeholders are \<NAME\>\_PLATE (the heir's plate string) and \<NAME\>\_BAG\_MK1\_PLATES (that bag's mk1 plates)):

> before sealing \<name\>'s bag: `mr verify MR1_CARD --network <net> --set-id <set id> --seeds "<NAME>_PLATE" --keys "<NAME>_BAG_MK1_PLATES"`
````

````text
**The heir plate check** (the closing checklist, one per heir; the placeholders are \<NAME\>\_PLATES (that bag's ms1 plates) and \<NAME\>\_BAG\_MK1\_PLATE\_1, \<NAME\>\_BAG\_MK1\_PLATE\_2 and so on (that bag's mk1 plates, one quoted value each)):

> before sealing \<name\>'s bag: `mr verify MR1_CARD --network <net> --set-id <set id> --seeds "<NAME>_PLATES" --keys "<NAME>_BAG_MK1_PLATE_1" "<NAME>_BAG_MK1_PLATE_2"`, \<NAME\>\_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and \<NAME\>\_BAG\_MK1\_PLATE\_1, \<NAME\>\_BAG\_MK1\_PLATE\_2 and so on that bag's mk1 plates, one quoted value each
````

### Step 10: the draft PRs and the hand-off

Each block is one Bash call: one `&&` chain that starts with an explicit
`cd`, so a failure stops it; a block whose last expected line does not
print has failed: stop and ask. Hashes and URLs are read from git or from
files under `target/gate/`, never copied by hand. The two PR bodies'
fixed texts sit between marker lines at the end of this step.

1. **The mr PR.**

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j2-build && RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: fold J slice J2')") && LAST=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^GREEN P: fold J slice J2')") && CLOSE=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^fold J slice J2: bookkeeping and phase-close gate')") && test ${#RED} -eq 8 && test ${#LAST} -eq 8 && test ${#CLOSE} -eq 8 && { awk '/^<!-- mr-pr-body -->$/{f=!f;next} f' design/PLAN_build_fold-j2.md && printf '\n**How:** RED `%s`, six GREEN commits C to P (last `%s`), close `%s` (plan `design/PLAN_build_fold-j2.md`). The phase-close gate, from the close commit:\n\n' "$RED" "$LAST" "$CLOSE" && git log -1 --format=%B "$CLOSE" | sed -n '/^Phase-close gate/,/^regtest/p' | sed 's/^/    /' && printf '\n%s\n' 'Toolkit manual PR: (added in step 10.2)'; } > target/gate/pr-body.md && cat target/gate/pr-body.md
   ```

   Expected: the fixed text, the **How** line with three 8-digit hashes,
   the gate lines from `Phase-close gate` to `regtest`, then the
   placeholder line. Append to `target/gate/pr-body.md`, with your
   file-editing tool, a blank line and the PR attribution lines your
   system reminder gives ("End pull request descriptions with:"). Then:

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j2-build && grep -q '^Toolkit manual PR: (added in step 10.2)$' target/gate/pr-body.md && gh pr create --repo bg002h/mnemonic-refugium --draft --base master --head build/fold-j2 --assignee bg002h --title "build: fold J slice J2 (changes after the first card)" --body-file target/gate/pr-body.md > target/gate/mr-pr-url.txt && cat target/gate/mr-pr-url.txt
   ```

   Expected: one line, the new PR's URL.

2. **The toolkit PR, then its link in the mr PR.**

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j2-build && test -s target/gate/mr-pr-url.txt && { awk '/^<!-- manual-pr-body -->$/{f=!f;next} f' design/PLAN_build_fold-j2.md && printf '\nmr PR: %s\n' "$(cat target/gate/mr-pr-url.txt)"; } > target/gate/manual-pr-body.md && cat target/gate/manual-pr-body.md
   ```

   Append the attribution lines to `target/gate/manual-pr-body.md` as in
   13.1. Then:

   ```sh
   cd /scratch/code/shibboleth/mt-mr-fold-j2-manual && W=/scratch/code/shibboleth/mr-fold-j2-build && grep -q '^mr PR: https://' $W/target/gate/manual-pr-body.md && gh pr create --repo bg002h/mnemonic-toolkit --draft --base master --head build/mr-fold-j2-manual --assignee bg002h --title "manual: mr chapter, refugium fold J slice J2" --body-file $W/target/gate/manual-pr-body.md > $W/target/gate/manual-pr-url.txt && cd $W && sed -i "s|^Toolkit manual PR: (added in step 10.2)\$|Toolkit manual PR: $(cat target/gate/manual-pr-url.txt)|" target/gate/pr-body.md && grep -q '^Toolkit manual PR: https://' target/gate/pr-body.md && gh pr edit "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --body-file target/gate/pr-body.md
   ```

   Expected: the last line is the mr PR's URL. Then close FOLLOWUPS (18) and (18) r1
   with the toolkit commit (edits M1 to M3):

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j2-build && TKPR=$(sed -E 's|.*/pull/([0-9]+).*|\1|' target/gate/manual-pr-url.txt) && TKSHA=$(git -C /scratch/code/shibboleth/mt-mr-fold-j2-manual rev-parse --short=8 HEAD) && RED=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^RED: fold J slice J2')") && GP=$(git rev-parse --short=8 "$(git log -1 --format=%H --grep='^GREEN P: fold J slice J2')") && python3 scripts/plan-edits.py design/PLAN_build_fold-j2.md --step M --subst TKPR=$TKPR --subst TKSHA=$TKSHA --subst RED=$RED --subst GP=$GP && python3 scripts/trace-quote-check.py && git add design/FOLLOWUPS.md && git commit -m "fold J slice J2: FOLLOWUPS (18) closed by toolkit PR $TKPR" && git push && echo m-pushed
   ```

   Expected: `plan-edits: applied 3 edit(s) of step M to 1 file(s)`, the
   quote check's line, `m-pushed`. (Add your attribution lines to the
   commit message with a second `-m`.)

#### Edit M1: `design/FOLLOWUPS.md` (replace)

````text
  - **(18)** the toolkit manual's `mr` chapter in lockstep (bg002h/mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md`): `--root-first-card`, `--root-letters`, `--seat-map` on later cards, AT17, AT18, AT20 to AT29, AT26b, AT31, AT32, AT87c, the three pages, the one-backtick-pair whole commands (§5e item 8), the later-card line (MAN:3512-3516 at `1b788d7b`), the root plate (MAN:1073) and "Later cards" (MAN:1196) texts: `owed-to-build`.
````

````text
  - **(18)** the toolkit manual's `mr` chapter in lockstep (bg002h/mnemonic-toolkit `docs/manual/src/40-cli-reference/45-mr.md`): `--root-first-card`, `--root-letters`, `--seat-map` on later cards, AT17, AT18, AT20 to AT29, AT26b, AT31, AT32, AT87c, the three pages, the one-backtick-pair whole commands (§5e item 8), the later-card line (MAN:3512-3516 at `1b788d7b`), the root plate (MAN:1073) and "Later cards" (MAN:1196) texts: `resolved <TKSHA>` (bg002h/mnemonic-toolkit PR <TKPR>).
````

#### Edit M2: `design/FOLLOWUPS.md` (replace)

````text
  - **(18) r1** (added `e86d6771`, review r1 I8): the manual's "The first sitting", step 5 (MAN:691) and worked example (MAN:760) at `1b788d7b` gain `--root-first-card`; the manual's texts of AT21, AT22, AT26b, AT28, AT87c, the rehearsal line and the J2 pages as r1's fold rewords them: `owed-to-build`.
````

````text
  - **(18) r1** (added `e86d6771`, review r1 I8): the manual's "The first sitting", step 5 (MAN:691) and worked example (MAN:760) at `1b788d7b` gain `--root-first-card`; the manual's texts of AT21, AT22, AT26b, AT28, AT87c, the rehearsal line and the J2 pages as r1's fold rewords them: `resolved <TKSHA>` (bg002h/mnemonic-toolkit PR <TKPR>).
````

#### Edit M3: `design/FOLLOWUPS.md` (replace)

````text
- **Owning phase:** the fold J J2 build.
- **Status:** `owed-to-build` for (18) and (18) r1 only (the toolkit manual, closed by step 10's edits M1 to M3); every other line `resolved` by its GREEN commit (RED <RED>, last GREEN <GP>)
````

````text
- **Owning phase:** the fold J J2 build.
- **Status:** `resolved` (RED <RED>, last GREEN <GP>; (18) and (18) r1 by bg002h/mnemonic-toolkit PR <TKPR>, <TKSHA>)
````

2b. **CI on both heads** (RULES "Build gate = full CI": the macOS and
   regtest jobs cannot run here; plan review r1 s11-13 I-3).

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j2-build && gh pr checks "$(cat target/gate/mr-pr-url.txt)" --watch --fail-fast > target/gate/mr-ci.log 2>&1; echo "mr-ci exit $?"; gh pr checks "$(cat target/gate/manual-pr-url.txt)" --watch --fail-fast > target/gate/manual-ci.log 2>&1; echo "manual-ci exit $?"
   ```

   Expected: `mr-ci exit 0` and `manual-ci exit 0` (every check of each PR
   passed). Any other result: stop and ask; the PRs stay draft.

3. **Final check: both branches clean, pushed and in draft PRs.**

   ```sh
   cd /scratch/code/shibboleth/mr-fold-j2-build && T=/scratch/code/shibboleth/mt-mr-fold-j2-manual && git fetch -q origin && git -C $T fetch -q origin && test -z "$(git status --porcelain)" && test -z "$(git -C $T status --porcelain)" && test "$(git rev-parse HEAD)" = "$(git rev-parse origin/build/fold-j2)" && test "$(git -C $T rev-parse HEAD)" = "$(git -C $T rev-parse origin/build/mr-fold-j2-manual)" && test "$(gh pr view "$(cat target/gate/mr-pr-url.txt)" --repo bg002h/mnemonic-refugium --json isDraft,headRefOid --jq '"\(.isDraft) \(.headRefOid)"')" = "true $(git rev-parse HEAD)" && test "$(gh pr view "$(cat target/gate/manual-pr-url.txt)" --repo bg002h/mnemonic-toolkit --json isDraft,headRefOid --jq '"\(.isDraft) \(.headRefOid)"')" = "true $(git -C $T rev-parse HEAD)" && echo branches-clean-and-pushed && cat target/gate/mr-pr-url.txt target/gate/manual-pr-url.txt
   ```

   Expected: `branches-clean-and-pushed`, then the two URLs.

4. **Hand-off.** Write the status file (create it, or replace its seven
   lines) and push it:

   ```sh
   cd /scratch/code/shibboleth/refugium-coordinator/coordinator && git pull -q && W=/scratch/code/shibboleth/mr-fold-j2-build && F=status/mr-fold-j2-build.md && printf '%s\n' "# mr-fold-j2-build" "Repo / branch / head: mnemonic-refugium / build/fold-j2 / $(git -C $W rev-parse --short=8 HEAD)" "PR: $(cat $W/target/gate/mr-pr-url.txt) (draft); toolkit manual: $(cat $W/target/gate/manual-pr-url.txt) (draft)" "State: ready for review" "Next step: the coordinator runs the whole-diff review (Opus), the folds and the offer" "Waiting on: the coordinator" "Updated: $(date -u '+%Y-%m-%d %H:%M UTC')" > $F && grep -q '^State: ready for review$' $F && git add $F && git commit -m "status: mr-fold-j2-build ready for review" -- $F && git push origin coordinator && echo status-pushed
   ```

   Expected last line: `status-pushed`.

The coordinator runs the whole-diff review on Opus, the folds and the
offer; the implementer stops after step 10.4 and waits.

#### The fixed texts of step 10

<!-- mr-pr-body -->
**Before:** a later card of an `mr1` set could take no root and no `--seat-map`; `create` refused `--root` and `--seat-map` with `--addendum-to` and `--supersedes`, AT17 and AT18 stopped at their first sentence, and nothing named a root's letters on a later card.

**After:** fold J slice J2 (spec §5e and the texts it rewords): `create --root-first-card` (T25, AT23, AT24, AT26), `--root-letters` (root-made seats, AT87c, AT26b), T10, `--seat-map` on later cards with its kept-seat refusal; `create --addendum-to --root -` refused with AT21 in all its forms; a new root only on a successor that replaces every root-made seat (AT22; the new-root successor as its root's first card, AT80's deferral, `verify` lines with the chain cards); AT18 whole and AT17's way out; the move check T21 on a later card (AT28, AT29, the rehearsal line); `mr child --check` on later cards (AT27) and AT20; the heir plate check on later cards; AT32; the later-card kit line and AT31; `mr procedure`'s three J2 pages and the reworded root procedures. No wire change.
<!-- mr-pr-body -->

<!-- manual-pr-body -->
**Before:** the `mr` chapter had no `--root-first-card`, `--root-letters` or later-card `--seat-map`, and printed AT17, AT18 and the later-card line in their J1 forms.

**After:** the chapter carries J2's flags and texts (AT17, AT18, AT20 to AT29, AT26b, AT31, AT32, AT87c), the three pages and the reworded root procedures, and fold I's heir plate check with one quoted `--keys` value per mk1 plate (J2 plan Q2), as `mr` builds them (refugium fold J slice J2).

**How:** the step T edits of bg002h/mnemonic-refugium `design/PLAN_build_fold-j2.md`, applied by its `scripts/plan-edits.py`; `make lint MR_BIN=<the build's mr>` passes, and `ci/doc-flag-lint.test.sh` passes.
<!-- manual-pr-body -->

## 6. Stop and ask

"Stop and ask" means: stop, write what you saw in the status file
`status/mr-fold-j2-build.md` of the coordinator worktree
(`/scratch/code/shibboleth/refugium-coordinator`; its format:
`status/README.md` there), and ask Brian; do not choose. Stop when:

1. Step 0's checks print anything but their expected lines (a citation
   moved, a `J2-PLAN-OPEN` question unanswered, the toolchain not 1.85.0,
   the baseline not green).
2. An edit block does not apply (`plan-edits` exits 1): never edit the
   block or the file by hand to make it apply.
3. A step's run prints `step-FAIL`, and the failure is not explained by
   that step's own text (its "What to build" names every test it
   changes).
4. A row passes at RED that step 1.7 does not list (its test does not
   check its rule), or a row homed at or before the current step fails
   only because a later step's code is missing (§4.2).
5. A row cannot be run as its text says (a fixture command refused for a
   reason the row does not name; a value no output prints; two
   readings): never adapt the row (§4.1).
6. A printed command (a remedy, AT18's or AT21's command, AT22's,
   AT28's, AT29's, the heir check's, the pages') fails when run as the
   row fills it.
7. Any count differs from the expected one (tests run, rows matched,
   TRACE rows, edits applied), or a gate run exits non-zero.
8. Any choice the plan does not make: a name, a text, an order, an edge
   case. The plan's texts are the spec's; a spec text that reads two ways
   is a question, never a choice.

## 7. Gate coverage

**What the plan's own gate ran** (the S1 fold's replay, on a
scratch worktree of `d7447993`, toolchain 1.85.0, clippy 0.1.85,
`MR_REQUIRE_TOOLS=1`; each step's `sh` blocks were extracted from this
file and run verbatim, in order, so every checker, count and commit is
the block printed here, not a helper's): the branch's design files (the
twenty step Q edits applied) committed on `d7447993`, step 0's blocks (but
its worktree lines), then every step in order exactly as §5 gives it:
step 1's D (9), R (38) and E (12) edits, the base capture
(`runs.json` 519,934 bytes, the sha256 above, equal to the section
author's), the count row (Total 3,254 → 3,328; FJ2 74), the RED checks
(build, fmt, clippy, rustdoc 0; quote check 0 new, 0 stale; 75 `fn
fj2_`; `4012 tests run: 3928 passed, 84 failed, 35 skipped`, the 84 the 74 rows and the 10 rewritten tests); then
each GREEN step's edits and run block, each printing `step-ok` from its
own printed checker, with build, fmt, clippy, rustdoc, doc tests and the
quote check at exit 0, and its commit block printing `unexpected: 1`
(step 6's exact-name run: `18 tests run: 18 passed`):

| Step | Edits | nextest |
|---|---|---|
| C | 15 | `4012 tests run: 3937 passed, 75 failed, 35 skipped` |
| F | 43 | `4011 tests run: 3955 passed, 56 failed, 35 skipped` (F deletes one J1 test) |
| A | 2 | `4011 tests run: 3972 passed, 39 failed, 35 skipped` |
| N | 18 | `4011 tests run: 3985 passed, 26 failed, 35 skipped` |
| K | 13 | `4011 tests run: 4003 passed, 8 failed, 35 skipped` |
| P | 20 (and the pages regeneration, hashes as step 7 gives them) | `4011 tests run: 4011 passed, 35 skipped` |

After P: `vendor-freshness: OK …`; the quote check `0 new`, `0 stale
allowlist entries`, and its tests `OK`; `plan-edits`' tests `OK`; both
identity scripts `matches`; step 8's 37 B edits apply (with stand-in
hashes) and step 10's 3 M edits after them; step 8's phase-close block
as printed (nextest `4011 tests run: 4011 passed, 35 skipped`; the J2
rows `9 74`, `74 tests run: 74 passed`; regtest with Core v31.1.0 `31
tests run: 31 passed, 0 skipped`; TRACE's FJ2 rows `74`); step 9's
block at the toolkit's `fc420d11` (worktree path and base substituted):
18 T edits apply, no flag missing (`flags-checked`), guard test,
`make audit`, `ci/doc-flag-lint.test.sh` (`12 passed, 0 failed`) and the
PDF exit 0, and only `45-mr.md` modified; the §2 check prints `19 True`.

**What the gate does not cover** (reviewer budget belongs here):

- **Whether each row checks its rule.** Every row ran and passed at its
  home and failed at RED; the section authors mutated the code for most
  legs (each section's "Machine checks"), but a row can still pass for a
  reason other than its rule. Known gaps: AT29 inside AT18's line 2 has
  no row (deferred minor r1 M12; a mutation removing it passes), T10's
  `--sibling-keys` branch has no row, AT21's *Hot seat not in <seats>*
  and *Letters short* forms have no row (r2 M4), AT22's hot clause and
  Q5's and Q6's texts are pinned by no row, and Q3's row
  `fj2_t21_hot_seat_only_kept` pins the outcome on RHBR but not
  `t21_letters`' `@<h>` exclusion (removing it, RHBR still prints
  neither line: the hot seat's letter I is no root letter; measured).
- **The prose of each step** ("What to build", "Author choices"): it
  explains the blocks, which the gate applied; where prose and block
  differ, the block is what ran.
- **The open questions' other options**: the plan is built and measured
  for each answer only (§3.2); another answer (for example the Fable
  architect's, where Brian adopts it) needs a plan fold.
- **CI's macOS job** and anything CI runs that this machine cannot.
- **A base later than `d7447993`**: every FIND block was applied against
  `d7447993` plus the earlier steps; step 0 re-resolves the main
  citations, and a block that no longer applies is a stop.
- **The toolkit at a later `origin/master`** than `fc420d11`.

## 8. The edits of step 1

Applied by step 1.2, in this order: letter D (§8.1), letter R (§8.2 to §8.7, in plan order: sections C, F, A, N, K, P), letter E (§8.8 and the E blocks of §8.2 to §8.6). Edits R603 to R606 do not exist (§3.1 D11).

### 8.1 Step 1's edits D (the fixtures, the test files, `tests/all.rs`)

Edit D1 writes `fj2_common` (the binding fixture API, §4.1; every item
measured at `d7447993` with the J2-only flags dropped, §3.1 D10); edits D2
to D7 write the six row files' headers (the rows are §8's R edits); D8 and
D9 list the new module and files in `tests/all.rs`.

#### Edit D1: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

````rust
//! Fold J slice J2's CLI fixtures: TRACE section "Fold J, slice J2",
//! **Fixtures** (plan `design/PLAN_build_fold-j2.md`, step 1, edit D2).
//! Every card is made by `mr create` exactly as TRACE writes its command;
//! J1's fixtures (N, A, S, X, HN and their notations) are `fj1_common`'s,
//! the roots and journeys `root_fixtures`'.
//!
//! Notation (TRACE): `FXn.L<i>r<r>` is [`fxrec`]`(&FXn, 'L', i, r)`,
//! `FXn.L1` [`fxword1`]`(&FXn, 'L')`, `<FXn.L words>` [`fxwords`]`(&FXn,
//! 'L')`; an ordinary seed's `L<i>r<r>` and `L1` are `fj1_common::rec(L,
//! i, r)` and `fj1_common::word1(L, i)`, the seed `own_seed(L, i, "")` of
//! the seat it fills.

#![allow(dead_code)]

pub use crate::fj1_common::Made;
use crate::fj1_common::{A_ROLES, HN_ROLES, N_ROLES};
use crate::fj1_common::{
    a_args, all, create, hn_args, key, made_from, n_args, roles, s, shapes, word1, words,
};
use crate::m13a_common::run_with_stdin;
use crate::root_fixtures::{
    self, FX1, FX3, FX4, FX5, FixtureRoot, J1_TEMPLATE, child_seed, j1, j3b, j4, tip_args,
};
use mr_codec::seeds::{Seed, SeedLanguage};
use std::process::Output;

use crate::fj1_common::NET;

// ---- seeds, records and words of the fixture roots ------------------------

/// Root `r`'s child of letter `l` on testnet, no passphrase
/// (`root_fixtures::child_seed(FXn, L, testnet, "", "")`).
pub fn fx(r: &FixtureRoot, l: char) -> Seed {
    child_seed(r, l, NET, "", "")
}

/// TRACE's `FXn.L<i>r<r>`: root `r`'s child `l`'s record at seat `seat`,
/// round `round` (`fj1_common::record_at`).
pub fn fxrec(r: &FixtureRoot, l: char, seat: u8, round: u32) -> String {
    crate::fj1_common::record_at(&fx(r, l), seat, round)
}

/// `--keys` value `@<seat>=<fxrec(r, l, seat, round)>`.
pub fn fxkey(r: &FixtureRoot, l: char, seat: u8, round: u32) -> String {
    format!("@{seat}={}", fxrec(r, l, seat, round))
}

/// TRACE's `FXn.L1`: root `r`'s child `l`'s first word.
pub fn fxword1(r: &FixtureRoot, l: char) -> String {
    fx(r, l).word1().to_owned()
}

/// TRACE's `<FXn.L words>`: root `r`'s child `l`'s words, one string.
pub fn fxwords(r: &FixtureRoot, l: char) -> String {
    fx(r, l).words_text().to_string()
}

/// The stdin of a `--root -` run with one root of `words` and no
/// passphrase (`root_fixtures::Journey::stdin` with no passphrase: its
/// words, an empty line, then the empty passphrase twice), then the hot
/// device's label `fj1_common::DEVICE` (J1 plan D9; a run that asks
/// nothing more ignores it).
pub fn root_stdin(words: &str) -> String {
    roots_stdin(&[words])
}

/// [`root_stdin`] for several roots, in `--root -` order, then
/// `fj1_common::DEVICE` once.
pub fn roots_stdin(words: &[&str]) -> String {
    let mut t = String::new();
    for w in words {
        t.push_str(&format!("{w}\n\n\n\n"));
    }
    t.push_str(crate::fj1_common::DEVICE);
    t
}

/// TRACE's "stdin FXn".
pub fn fx_stdin(r: &FixtureRoot) -> String {
    root_stdin(r.words)
}

/// `fj2_common::root_with_letters(<letters>)` (TRACE): the 24 words of a
/// test root whose entropy is letter A, the mask of `letters` (each a
/// capital B … P) and FX4's tail (spec §5c's entropy rule). Asserts that
/// `mr child --network testnet` with it prints "this root makes letters
/// <letters>" (each letter, joined as a list).
pub fn root_with_letters(letters: &str) -> String {
    let mut mask: u16 = 0;
    for c in letters.chars() {
        assert!(('B'..='P').contains(&c), "a mask letter: {c}");
        mask |= 1 << (15 - (c as u16 - 'A' as u16));
    }
    let mut e = [0u8; 32];
    for (k, b) in e[2..].iter_mut().enumerate() {
        *b = u8::from_str_radix(&FX4.tail[2 * k..2 * k + 2], 16).expect("hex");
    }
    e[0] = (mask >> 11) as u8;
    e[1] = ((mask >> 3) & 0xff) as u8;
    e[2] |= ((mask & 7) as u8) << 5;
    let w = Seed::from_entropy(SeedLanguage::English, &e, "")
        .expect("root words")
        .words_text()
        .to_string();
    let o = run_with_stdin(
        &s(&["child", "--network", "testnet", "--letters", &letters[..1]]),
        &root_stdin(&w),
    );
    let want: Vec<String> = letters.chars().map(|c| c.to_string()).collect();
    let list = match want.len() {
        1 => want[0].clone(),
        n => format!("{} and {}", want[..n - 1].join(", "), want[n - 1]),
    };
    let text = all(&o);
    assert!(
        text.contains(&format!("this root makes letters {list}")),
        "root_with_letters({letters}): `mr child` prints:\n{text}"
    );
    w
}

/// A root's child `l` on testnet, from the root's `words`.
pub fn child_of_words(words: &str, l: char) -> Seed {
    let e = mr_codec::root::read_root(1, words).expect("a root");
    let x = mr_codec::root::root_master(&e, "").expect("root master");
    let mask = mr_codec::seeds::mask_of(&e[..]);
    let links = mr_codec::bip85::chain(&x, mr_codec::root::coin(NET), mask).expect("its chain");
    let link = links
        .iter()
        .find(|k| k.letter == l as u8 - b'A')
        .expect("a mask letter");
    let child = mr_codec::root::words_entropy(&link.words).expect("its words");
    Seed::from_entropy(SeedLanguage::English, &child, "").expect("the child")
}

/// The record at `seat`, `round` of the child `l` of the root of `words`
/// (TRACE: "<its E0r1>" of `root_with_letters("E")`).
pub fn wrec(words: &str, l: char, seat: u8, round: u32) -> String {
    crate::fj1_common::record_at(&child_of_words(words, l), seat, round)
}

// ---- running `create` -----------------------------------------------------

/// Runs `mr create <args>` with `stdin`: adds `--network testnet` unless
/// `--network` is given, `--no-other-cards-on-these-paths` unless it or a
/// `--sibling` is given, and the tip unless `--height` is given. The
/// output, unchecked.
pub fn run_create(args: &[String], stdin: &str) -> Output {
    let mut a = vec!["create".to_owned()];
    a.extend(args.iter().cloned());
    if !args.iter().any(|x| x == "--network") {
        a.extend(s(&["--network", "testnet"]));
    }
    if !args
        .iter()
        .any(|x| x == "--sibling" || x == "--no-other-cards-on-these-paths")
    {
        a.push("--no-other-cards-on-these-paths".to_owned());
    }
    if !args.iter().any(|x| x == "--height") {
        a.extend(tip_args("testnet"));
    }
    run_with_stdin(&a, stdin)
}

/// [`run_create`], asserted to exit 0, read as a `Made`.
pub fn create_in(args: &[String], stdin: &str) -> Made {
    let o = run_create(args, stdin);
    made_from(args, &o)
}

/// `args` with `--root-first-card` added after the last `--root -` when a
/// `--root -` is given and the flag is not (a journey's arguments before
/// and after Build impact (17)).
pub fn first_card(mut args: Vec<String>) -> Vec<String> {
    if args.iter().any(|x| x == "--root-first-card") {
        return args;
    }
    if let Some(at) = args
        .windows(2)
        .rposition(|w| w[0] == "--root" && w[1] == "-")
    {
        args.insert(at + 2, "--root-first-card".to_owned());
    }
    args
}

/// A journey's `create` arguments on testnet in root mode, keys from its
/// roots' children, `--root-first-card` added: the leading "create" left
/// out (for [`run_create`]).
pub fn journey_args(mut j: root_fixtures::Journey) -> Vec<String> {
    j.keys_from_children(NET, "");
    let a = j.create_args("testnet", true);
    first_card(a[1..].to_vec())
}

/// A card's value as `--card` gives it (its strings joined by a space).
pub fn v(m: &Made) -> String {
    m.value()
}

// ---- RN and its chain -----------------------------------------------------

/// RN's arguments: `root_fixtures::j1()` on testnet with
/// `--root-first-card` (`mr create J1_TEMPLATE --network testnet --preset
/// none --root - --root-first-card --keys @0=FX1.B0r0 @1=FX1.D1r0 --role
/// alice=creator:B,D --role bob=heir:D --seat-map B,D
/// --no-other-cards-on-these-paths` and the tip).
pub fn rn_args() -> Vec<String> {
    journey_args(j1())
}

/// Fixture RN (root first card, FX1 {B, D}; one shape, room 16). Asserts
/// `mr decode` prints AT1 with 16 slots.
pub fn rn() -> Made {
    let m = create_in(&rn_args(), &fx_stdin(&FX1));
    let o = crate::fj1_common::run(&{
        let mut a = s(&["decode", "--network", "testnet"]);
        a.extend(m.strings.iter().cloned());
        a
    });
    let t = all(&o);
    assert!(
        t.contains("this set may have addenda: 16 slots of room are free"),
        "RN's decode prints AT1 with 16 slots (if not: stop and ask):\n{t}"
    );
    m
}

/// `RA.shapes` (and `RS2A.shapes`): one block `template
/// wsh(multi(2,@0,@2))`, `slots none`.
pub fn ra_shapes() -> String {
    shapes(&["wsh(multi(2,@0,@2))"])
}

/// RA's arguments on `rn` (addendum of RN adding co-signer Gina at @2),
/// `extra` appended.
pub fn ra_args(rn: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &rn.value(),
        "--no-other-addenda",
        "--shapes",
        &ra_shapes(),
        "--word1",
        &format!("@2={}", word1('G', 2)),
        "--keys",
    ]);
    a.extend([fxkey(&FX1, 'B', 0, 0), key('G', 2, 0)]);
    a.extend(roles(&[
        "alice=creator:B,D",
        "bob=heir:D",
        "gina=cosigner:G",
    ]));
    a.extend(s(&[
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture RA.
pub fn ra(rn: &Made) -> Made {
    create_in(&ra_args(rn, &[]), "")
}

/// RS's arguments on `rn` (carry-over successor, Bob's @1 replaced by the
/// ordinary seed H), `extra` appended.
pub fn rs_args(rn: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rn.value(),
        "--no-other-addenda",
        "--replace",
        "@1",
        "--word1",
        &format!("@1={}", word1('H', 1)),
        "--keys",
    ]);
    a.extend([fxkey(&FX1, 'B', 0, 0), key('H', 1, 1)]);
    a.extend(roles(&["alice=creator:B", "bob=heir:H"]));
    a.extend(s(&[
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture RS.
pub fn rs(rn: &Made) -> Made {
    create_in(&rs_args(rn, &[]), "")
}

/// `RN.shapes`: one block `template` J1_TEMPLATE, `slots none`.
pub fn rn_shapes() -> String {
    shapes(&[J1_TEMPLATE])
}

/// RRm's arguments on `rn` (room successor, every seat kept), `extra`
/// appended.
pub fn rrm_args(rn: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rn.value(),
        "--no-other-addenda",
        "--room",
        "16",
        "--shapes",
        &rn_shapes(),
        "--keys",
    ]);
    a.extend([fxkey(&FX1, 'B', 0, 1), fxkey(&FX1, 'D', 1, 1)]);
    a.extend(roles(&["alice=creator:B,D", "bob=heir:D"]));
    a.extend(s(&[
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture RRm.
pub fn rrm(rn: &Made) -> Made {
    create_in(&rrm_args(rn, &[]), "")
}

/// RSA's arguments (addendum of RS adding co-signer Gina at @2, RN given as
/// a retired card), `extra` appended.
pub fn rsa_args(rs: &Made, rn: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &rs.value(),
        "--card",
        &rn.value(),
        "--no-other-addenda",
        "--shapes",
        &ra_shapes(),
        "--word1",
        &format!("@2={}", word1('G', 2)),
        "--keys",
    ]);
    a.extend([fxkey(&FX1, 'B', 0, 0), key('G', 2, 0)]);
    a.extend(roles(&["alice=creator:B", "bob=heir:H", "gina=cosigner:G"]));
    a.extend(s(&[
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture RSA.
pub fn rsa(rs: &Made, rn: &Made) -> Made {
    create_in(&rsa_args(rs, rn, &[]), "")
}

/// RS2's arguments on `rn` (carry-over successor replacing both root-made
/// seats with the ordinary seeds C and H), `extra` appended.
pub fn rs2_args(rn: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rn.value(),
        "--no-other-addenda",
        "--replace",
        "@0",
        "--replace",
        "@1",
        "--word1",
        &format!("@0={}", word1('C', 0)),
        "--word1",
        &format!("@1={}", word1('H', 1)),
        "--keys",
    ]);
    a.extend([key('C', 0, 1), key('H', 1, 1)]);
    a.extend(roles(&["alice=creator:C", "bob=heir:H"]));
    a.extend(s(&[
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture RS2.
pub fn rs2(rn: &Made) -> Made {
    create_in(&rs2_args(rn, &[]), "")
}

/// RS2A's arguments (an addendum of RS2 adding heir Gina at @2, RN given,
/// with `--root -`: refused by AT21), `extra` appended; stdin
/// [`fx_stdin`]`(&FX1)`, never read.
pub fn rs2a_args(rs2: &Made, rn: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &rs2.value(),
        "--card",
        &rn.value(),
        "--no-other-addenda",
        "--shapes",
        &ra_shapes(),
        "--word1",
        &format!("@2={}", word1('G', 2)),
        "--keys",
    ]);
    a.extend([key('C', 0, 1), key('G', 2, 0)]);
    a.extend(roles(&["alice=creator:C", "bob=heir:H", "gina=heir:G"]));
    a.extend(s(&[
        "--root",
        "-",
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// RSp's arguments on `rn` (carry-over successor privacy-replacing both
/// root-made seats), `extra` appended.
pub fn rsp_args(rn: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rn.value(),
        "--no-other-addenda",
        "--replace",
        "@0",
        "--replace",
        "@1",
        "--word1",
        &format!("@0={}", fxword1(&FX1, 'B')),
        "--word1",
        &format!("@1={}", fxword1(&FX1, 'D')),
        "--keys",
    ]);
    a.extend([fxkey(&FX1, 'B', 0, 1), fxkey(&FX1, 'D', 1, 1)]);
    a.extend(roles(&["alice=creator:B,D", "bob=heir:D"]));
    a.extend(s(&[
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture RSp.
pub fn rsp(rn: &Made) -> Made {
    create_in(&rsp_args(rn, &[]), "")
}

/// RNR's arguments on `rn` (a new-root carry-over successor, FX4 {E, F}),
/// `extra` appended; stdin [`fx_stdin`]`(&FX4)`.
pub fn rnr_args(rn: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rn.value(),
        "--no-other-addenda",
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "B,D",
        "--seat-map",
        "E,F",
        "--replace",
        "@0",
        "--replace",
        "@1",
        "--word1",
        &format!("@0={}", fxword1(&FX4, 'E')),
        "--word1",
        &format!("@1={}", fxword1(&FX4, 'F')),
        "--keys",
    ]);
    a.extend([fxkey(&FX4, 'E', 0, 1), fxkey(&FX4, 'F', 1, 1)]);
    a.extend(roles(&["alice=creator:E,F", "bob=heir:F"]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    a.extend(s(extra));
    a
}

/// Fixture RNR.
pub fn rnr(rn: &Made) -> Made {
    create_in(&rnr_args(rn, &[]), &fx_stdin(&FX4))
}

// ---- RB and its chain -----------------------------------------------------

/// `RB.shapes`: one block `template wsh(multi(2,@0,@1,@2))`, `slots none`.
pub const RB_BLOCK: &str = "wsh(multi(2,@0,@1,@2))";
/// `RBA.shapes`'s block: `template wsh(multi(2,@0,@3))`.
pub const RBA_BLOCK: &str = "wsh(multi(2,@0,@3))";
/// RB's roles.
pub const RB_ROLES: [&str; 3] = ["alice=creator:B", "carol=cosigner:C", "dan=cosigner:D"];

/// RB's arguments (root FX5 {B} at one seat), `shapes_file` its
/// `--shapes`, `extra` appended; stdin [`fx_stdin`]`(&FX5)`.
pub fn rb_args_with(shapes_file: &str, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--shapes",
        shapes_file,
        "--root",
        "-",
        "--root-first-card",
        "--seat-map",
        "B,C,D",
        "--keys",
    ]);
    a.extend([fxkey(&FX5, 'B', 0, 0), key('C', 1, 0), key('D', 2, 0)]);
    a.extend(roles(&RB_ROLES));
    a.push("--no-other-cards-on-these-paths".to_owned());
    a.extend(s(extra));
    a
}

/// RB's arguments, `extra` appended.
pub fn rb_args(extra: &[&str]) -> Vec<String> {
    rb_args_with(&shapes(&[RB_BLOCK]), extra)
}

/// Fixture RB.
pub fn rb() -> Made {
    create_in(&rb_args(&[]), &fx_stdin(&FX5))
}

/// RBA's arguments on `parent` (an addendum adding heir Gina at @3, with a
/// root: refused by AT21), the roles `rs`, `extra` appended; stdin
/// [`fx_stdin`]`(&FX5)`, never read. RBAc: `rs` with `gina=cosigner:G`;
/// RBAn: [`rban_args`].
pub fn rba_args_roles(parent: &Made, rs: &[&str], extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &parent.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&[RBA_BLOCK]),
        "--word1",
        &format!("@3={}", word1('G', 3)),
        "--keys",
    ]);
    a.extend([fxkey(&FX5, 'B', 0, 0), key('G', 3, 0)]);
    a.extend(roles(rs));
    a.extend(s(&[
        "--root",
        "-",
        "--root-letters",
        "B",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// RBA's roles.
pub const RBA_ROLES: [&str; 4] = [
    "alice=creator:B",
    "carol=cosigner:C",
    "dan=cosigner:D",
    "gina=heir:G",
];
/// RBAc's roles.
pub const RBAC_ROLES: [&str; 4] = [
    "alice=creator:B",
    "carol=cosigner:C",
    "dan=cosigner:D",
    "gina=cosigner:G",
];

/// RBA's arguments on `rb`, `extra` appended.
pub fn rba_args(rb: &Made, extra: &[&str]) -> Vec<String> {
    rba_args_roles(rb, &RBA_ROLES, extra)
}

/// RBAc's arguments on `rb`.
pub fn rbac_args(rb: &Made, extra: &[&str]) -> Vec<String> {
    rba_args_roles(rb, &RBAC_ROLES, extra)
}

/// RBAn's arguments on `rb`: RBA's without `--root-letters`.
pub fn rban_args(rb: &Made, extra: &[&str]) -> Vec<String> {
    let a = rba_args(rb, extra);
    crate::fj1_common::drop_flag(a, "--root-letters", 1)
}

/// `RBR.shapes`: RB's block then RBA's block.
pub fn rbr_shapes() -> String {
    shapes(&[RB_BLOCK, RBA_BLOCK])
}

/// RBR's arguments on `rb` (AT21 (2)'s command, run, as TRACE writes it),
/// `extra` appended; stdin [`fx_stdin`]`(&FX4)` ({E, F}).
pub fn rbr_args(rb: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--supersedes",
        &rb.value(),
        "--no-other-addenda",
        "--network",
        "testnet",
        "--root-letters",
        "B",
        "--room",
        "16",
        "--root",
        "-",
        "--root-first-card",
        "--seat-map",
        "E,C,D,F",
        "--replace",
        "@0",
        "--keys",
        &fxkey(&FX4, 'E', 0, 1),
        "--word1",
        &format!("@0={}", fxword1(&FX4, 'E')),
        "--keys",
        &fxkey(&FX4, 'F', 3, 0),
        "--word1",
        &format!("@3={}", fxword1(&FX4, 'F')),
        "--shapes",
        &rbr_shapes(),
    ]);
    a.extend(tip_args("testnet"));
    a.extend(roles(&[
        "alice=creator:E",
        "carol=cosigner:C",
        "dan=cosigner:D",
        "gina=heir:F",
    ]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    a.push("--keys".to_owned());
    a.extend([key('C', 1, 1), key('D', 2, 1)]);
    a.extend(s(extra));
    a
}

/// Fixture RBR.
pub fn rbr(rb: &Made) -> Made {
    create_in(&rbr_args(rb, &[]), &fx_stdin(&FX4))
}

/// RB8's blocks (FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`, plan
/// J2-PLAN-OPEN Q1 = A): block 0 RB's, block k (1 … 7) `template
/// wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(<52560+k>))))`, each
/// `slots none`. (The fix text's block k, `or_d(multi(2,@0,@1,@2),
/// and_v(v:pk(@1),…))`, names @1 twice, which `create` refuses: measured
/// at `d7447993`.)
pub fn rb8_blocks() -> Vec<String> {
    let mut b = vec![RB_BLOCK.to_owned()];
    for k in 1..=7u32 {
        b.push(format!(
            "wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older({}))))",
            52560 + k
        ));
    }
    b
}

/// Fixture RB8: RB's command with `--shapes RB8.shapes` (asserted to exit
/// 0: if it does not, stop and ask).
pub fn rb8() -> Made {
    let b = rb8_blocks();
    let refs: Vec<&str> = b.iter().map(String::as_str).collect();
    create_in(&rb_args_with(&shapes(&refs), &[]), &fx_stdin(&FX5))
}

// ---- two roots: RJ and its successors -------------------------------------

/// RJ's arguments: `root_fixtures::j3b()` on testnet with
/// `--root-first-card`, keys from its children on testnet (seats @0 … @6
/// letters B, C, E, D, F, H, G; FX3 {B, C, D, G, H}, FX4 {E, F}); stdin
/// [`rj_stdin`].
pub fn rj_args() -> Vec<String> {
    journey_args(j3b())
}

/// RJ's stdin: FX3 then FX4, no passphrase.
pub fn rj_stdin() -> String {
    roots_stdin(&[FX3.words, FX4.words])
}

/// Fixture RJ.
pub fn rj() -> Made {
    create_in(&rj_args(), &rj_stdin())
}

/// RJS's arguments on `rj` (carry-over successor, @0 given the ordinary
/// seed K), `extra` appended.
pub fn rjs_args(rj: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rj.value(),
        "--no-other-addenda",
        "--replace",
        "@0",
        "--word1",
        &format!("@0={}", word1('K', 0)),
        "--keys",
    ]);
    a.extend([
        key('K', 0, 1),
        fxkey(&FX3, 'C', 1, 0),
        fxkey(&FX4, 'E', 2, 0),
        fxkey(&FX3, 'D', 3, 0),
        fxkey(&FX4, 'F', 4, 0),
        fxkey(&FX3, 'H', 5, 0),
        fxkey(&FX3, 'G', 6, 0),
    ]);
    a.extend(roles(&[
        "alice=creator:K,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
    ]));
    a.extend(s(&[
        "--root-letters",
        "B,C,D,E,F,G,H",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture RJS.
pub fn rjs(rj: &Made) -> Made {
    create_in(&rjs_args(rj, &[]), "")
}

/// RJS2's arguments on `rj` (carry-over successor after root 2's plate is
/// stolen: @2 and @4 given the ordinary seeds K and M), `extra` appended.
pub fn rjs2_args(rj: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rj.value(),
        "--no-other-addenda",
        "--replace",
        "@2",
        "--replace",
        "@4",
        "--word1",
        &format!("@2={}", word1('K', 2)),
        "--word1",
        &format!("@4={}", word1('M', 4)),
        "--keys",
    ]);
    a.extend([
        fxkey(&FX3, 'B', 0, 0),
        fxkey(&FX3, 'C', 1, 0),
        key('K', 2, 1),
        fxkey(&FX3, 'D', 3, 0),
        key('M', 4, 1),
        fxkey(&FX3, 'H', 5, 0),
        fxkey(&FX3, 'G', 6, 0),
    ]);
    a.extend(roles(&[
        "alice=creator:B,C,D,G,H,K,M",
        "bob=heir:D",
        "carol=heir:G",
    ]));
    a.extend(s(&[
        "--root-letters",
        "B,C,D,E,F,G,H",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture RJS2.
pub fn rjs2(rj: &Made) -> Made {
    create_in(&rjs2_args(rj, &[]), "")
}

// ---- the hot root cards: RH, RHK ------------------------------------------

/// RH's arguments: `root_fixtures::j4()` on testnet with
/// `--root-first-card` (row `fj2_at21_hot_parent_root_made`); stdin
/// [`fx_stdin`]`(&FX1)`.
pub fn rh_args() -> Vec<String> {
    journey_args(j4())
}

/// Fixture RH.
pub fn rh() -> Made {
    create_in(&rh_args(), &fx_stdin(&FX1))
}

/// RHK's arguments (row `fj2_at80_kept_parent_not_deferred`: a root first
/// card whose hot parent is the ordinary seed C at @1); stdin
/// [`fx_stdin`]`(&FX5)`.
pub fn rhk_args() -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--shapes",
        &crate::fj1_common::hn_shapes(),
        "--root",
        "-",
        "--root-first-card",
        "--seat-map",
        "B,C,hot",
        "--hot-child",
        "C:24",
        "--hot",
        "@2",
        "--first-hot-child",
        "C",
        "--seeds",
        &words('C', 1),
        "--keys",
    ]);
    a.extend([fxkey(&FX5, 'B', 0, 0), key('C', 1, 0)]);
    a.extend(roles(&["alice=creator:B,C"]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    a
}

/// Fixture RHK.
pub fn rhk() -> Made {
    create_in(&rhk_args(), &fx_stdin(&FX5))
}

// ---- no room: N0, HN0, N8 and their addenda -------------------------------

/// Fixture N0: J1's N command with `--room 0`.
pub fn n0() -> Made {
    create(&n_args(&["--room", "0"]))
}

/// AN0's arguments: J1's A command with `--addendum-to N0`.
pub fn an0_args(n0: &Made, extra: &[&str]) -> Vec<String> {
    a_args(n0, extra)
}

/// Fixture HN0: J1's HN command with `--room 0`.
pub fn hn0() -> Made {
    create(&hn_args(&HN_ROLES, &["--room", "0"]))
}

/// AHN0's arguments on `hn0`, `extra` appended (`A.shapes` J1's).
pub fn ahn0_args(hn0: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &hn0.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@3))"]),
        "--word1",
        &format!("@3={}", word1('G', 3)),
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('G', 3, 0)]);
    a.extend(roles(&[
        "alice=creator:B,D",
        "bob=heir:D",
        "dan=cosigner:G",
    ]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    a.extend(s(extra));
    a
}

/// N8's blocks: block 0 `template wsh(multi(2,@0,@1))`, block k (1 … 7)
/// `template wsh(or_d(pk(@0),and_v(v:pk(@1),older(<52560+k>))))`.
pub fn n8_blocks() -> Vec<String> {
    let mut b = vec!["wsh(multi(2,@0,@1))".to_owned()];
    for k in 1..=7u32 {
        b.push(format!(
            "wsh(or_d(pk(@0),and_v(v:pk(@1),older({}))))",
            52560 + k
        ));
    }
    b
}

/// N8's roles.
pub const N8_ROLES: [&str; 2] = ["alice=creator:B", "carol=cosigner:C"];

/// Fixture N8 (eight shapes, room 16).
pub fn n8() -> Made {
    let b = n8_blocks();
    let refs: Vec<&str> = b.iter().map(String::as_str).collect();
    let mut a = s(&["--shapes", &shapes(&refs), "--seat-map", "B,C", "--keys"]);
    a.extend([key('B', 0, 0), key('C', 1, 0)]);
    a.extend(roles(&N8_ROLES));
    a.push("--hot-cold-seed".to_owned());
    create(&a)
}

/// AN8's arguments on `n8` (one block `template wsh(multi(1,@0,@1))`),
/// `extra` appended.
pub fn an8_args(n8: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--addendum-to",
        &n8.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&["wsh(multi(1,@0,@1))"]),
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0)]);
    a.extend(roles(&N8_ROLES));
    a.extend(s(extra));
    a
}

/// J1's roles N and A, re-exported for the rows.
pub const J1_N_ROLES: [&str; 3] = N_ROLES;
/// J1's A roles.
pub const J1_A_ROLES: [&str; 4] = A_ROLES;

/// The FX roots the rows name.
pub const FX_1: &FixtureRoot = &FX1;
/// FX3.
pub const FX_3: &FixtureRoot = &FX3;
/// FX4.
pub const FX_4: &FixtureRoot = &FX4;
/// FX5.
pub const FX_5: &FixtureRoot = &FX5;
````


#### Edit D2: `crates/mr-cli/tests/fj2_guard.rs` (append)

````rust
//! Fold J slice J2's rows (the guard row of Build impact (17)): TRACE section "Fold J, slice
//! J2" (plan `design/PLAN_build_fold-j2.md` §4.3). One `#[test]` per row,
//! named as the row; every expected text is a literal copied from TRACE,
//! never built by the code under test.

#![allow(unused_imports)]

use crate::fj1_common::*;
use crate::fj2_common::*;
````


#### Edit D3: `crates/mr-cli/tests/fj2_pages.rs` (append)

````rust
//! Fold J slice J2's rows (`mr procedure`, `mr --help`): TRACE section "Fold J, slice
//! J2" (plan `design/PLAN_build_fold-j2.md` §4.3). One `#[test]` per row,
//! named as the row; every expected text is a literal copied from TRACE,
//! never built by the code under test.

#![allow(unused_imports)]

use crate::fj1_common::*;
use crate::fj2_common::*;
````


#### Edit D4: `crates/mr-cli/tests/fj2_room.rs` (append)

````rust
//! Fold J slice J2's rows (AT18, AT17): TRACE section "Fold J, slice
//! J2" (plan `design/PLAN_build_fold-j2.md` §4.3). One `#[test]` per row,
//! named as the row; every expected text is a literal copied from TRACE,
//! never built by the code under test.

#![allow(unused_imports)]

use crate::fj1_common::*;
use crate::fj2_common::*;
````


#### Edit D5: `crates/mr-cli/tests/fj2_root.rs` (append)

````rust
//! Fold J slice J2's rows (flags, AT21, AT22, AT23 to AT26, AT26b, AT87c, T10, the new-root successor): TRACE section "Fold J, slice
//! J2" (plan `design/PLAN_build_fold-j2.md` §4.3). One `#[test]` per row,
//! named as the row; every expected text is a literal copied from TRACE,
//! never built by the code under test.

#![allow(unused_imports)]

use crate::fj1_common::*;
use crate::fj2_common::*;
````


#### Edit D6: `crates/mr-cli/tests/fj2_seats.rs` (append)

````rust
//! Fold J slice J2's rows (`--seat-map` on a later card, the heir plate check, AT32): TRACE section "Fold J, slice
//! J2" (plan `design/PLAN_build_fold-j2.md` §4.3). One `#[test]` per row,
//! named as the row; every expected text is a literal copied from TRACE,
//! never built by the code under test.

#![allow(unused_imports)]

use crate::fj1_common::*;
use crate::fj2_common::*;
````


#### Edit D7: `crates/mr-cli/tests/fj2_t21.rs` (append)

````rust
//! Fold J slice J2's rows (AT27 to AT29, the successor's root rehearsal line, AT31, the later-card line): TRACE section "Fold J, slice
//! J2" (plan `design/PLAN_build_fold-j2.md` §4.3). One `#[test]` per row,
//! named as the row; every expected text is a literal copied from TRACE,
//! never built by the code under test.

#![allow(unused_imports)]

use crate::fj1_common::*;
use crate::fj2_common::*;
````


#### Edit D8: `crates/mr-cli/tests/all.rs` (replace)

````rust
mod fj1_common;
mod m11_common;
````

````rust
mod fj1_common;
mod fj2_common;
mod m11_common;
````


#### Edit D9: `crates/mr-cli/tests/all.rs` (replace)

````rust
#[path = "fj1_succ.rs"]
mod fj1_succ;
````

````rust
#[path = "fj1_succ.rs"]
mod fj1_succ;
#[path = "fj2_guard.rs"]
mod fj2_guard;
#[path = "fj2_pages.rs"]
mod fj2_pages;
#[path = "fj2_room.rs"]
mod fj2_room;
#[path = "fj2_root.rs"]
mod fj2_root;
#[path = "fj2_seats.rs"]
mod fj2_seats;
#[path = "fj2_t21.rs"]
mod fj2_t21;
````

### 8.2 Step 1's edits from section C: the codec texts' rows

<!-- Section C, step 1 (RED) edit blocks: R100-R199, E100-E199. -->

Section C's RED blocks: the two rows it authors (`fj2_at17_text`, home C;
`fj2_kit_later_card_line_and_at31`, home N), their two `fj2_common`
helpers, the five existing rows whose expected text J2 changes, rewritten
to pin the full text literally (`fj1_add_no_free_letter_refused`,
`fj1_hot_no_free_letter_for_new_parent`, `fj1_hot_at80_seatless_no_free_letter`,
`fj1_hot_at17_new_child_seated_parent`, home C; `fi_kits_later_card_line`,
home C), and one TRACE row-text fix (E100). None of these blocks changes
code under test, so at RED each rewritten row fails (the old text still
prints) and every other existing test passes.

#### Edit R100: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

````rust

// ---- section C's helpers ---------------------------------------------------

/// Row `fj2_at17_text` (TRACE fixture LX, "J1's
/// `fj1_add_no_free_letter_refused` chain"): the arguments of that row's
/// run, an addendum of X given its three addenda (every letter A … P
/// named) adding a new seat @16 at letter A (`fj1_common::full_chain`,
/// `fj1_common::add_seats_args`, as the J1 row builds them).
pub fn lx_new_seat_args() -> Vec<String> {
    let (x, a1, a2, a3) = crate::fj1_common::full_chain();
    crate::fj1_common::add_seats_args(
        &x,
        &[&a1, &a2, &a3],
        ('K', 0),
        &[('A', 16)],
        &["alice=creator:K,A", "bob=heir:L", "carol=cosigner:M"],
    )
}

/// Row `fj2_at17_text` ("`fj1_hot_no_free_letter_for_new_parent`'s run"):
/// the arguments of that J1 row's first run, HS's carry-over successor
/// given HS's three addenda (every letter A … P named) with `--replace @2
/// --hot-child K:24`, built as the J1 row builds them.
pub fn hs16_new_parent_args() -> Vec<String> {
    use crate::fj1_common::{drop_flag, grow_chain, hot_children, hs, key, roles, s};
    let hs = hs();
    // HS names B, D, E and Y0's letter; the other twelve go to new seats
    // @3 … @14, four per addendum.
    let y0 = hot_children().2;
    let named = [1u8, 3, 4, y0.letter()];
    let free: Vec<char> = (0..16u8)
        .filter(|l| !named.contains(l))
        .map(mr_codec::header::letter_char)
        .collect();
    assert_eq!(free.len(), 12);
    let rs_text: Vec<String> = vec![
        format!(
            "alice=creator:B,D,E,{}",
            free.iter()
                .map(char::to_string)
                .collect::<Vec<_>>()
                .join(",")
        ),
        "bob=heir:D".to_owned(),
    ];
    let rs: Vec<&str> = rs_text.iter().map(String::as_str).collect();
    let groups: Vec<(usize, Vec<(char, u8)>)> = (0..3)
        .map(|g| {
            (
                4,
                (0..4)
                    .map(|k| (free[g * 4 + k], (3 + g * 4 + k) as u8))
                    .collect(),
            )
        })
        .collect();
    let added = grow_chain(&hs, &rs, &groups);
    let mut v = s(&["--supersedes", &hs.value(), "--no-other-addenda"]);
    v.extend(roles(&["alice=creator:B,D,E", "bob=heir:D"]));
    v = drop_flag(v, "--no-other-addenda", 0);
    for a in &added {
        v.extend(s(&["--card", &a.value()]));
    }
    v.extend(s(&["--replace", "@2", "--hot-child", "K:24", "--keys"]));
    v.extend([key('B', 0, 0), key('D', 1, 0)]);
    v
}
````

#### Edit R101: `crates/mr-cli/tests/fj2_room.rs` (append)

````rust

#[test]
fn fj2_at17_text() {
    // LX's run of `fj1_add_no_free_letter_refused`: AT17 with its way out,
    // the whole of stderr.
    let o = create_output(&lx_new_seat_args());
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: no letter is free for seat @16: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
    // `fj1_hot_no_free_letter_for_new_parent`'s run: the same, for the hot
    // seat's new parent seed.
    let o = create_output(&hs16_new_parent_args());
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: no letter is free for the hot seat's new parent seed: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
}
````

#### Edit R102: `crates/mr-cli/tests/fj2_t21.rs` (append)

````rust

/// The later-card line with \<list\> `list` (spec §7 `create` *Root mode:
/// kits*, as fold J slice J2 rewords it), and AT31 (spec §5e *T12*):
/// literals of the spec, the pointer as `mr` prints it.
fn later_card_and_at31(list: &str) -> [String; 2] {
    [
        format!(
            "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys; give `create` `--root-letters {list}` on every later card of this set"
        ),
        "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass".to_owned(),
    ]
}

/// Kit `kit` of `m` holds the later-card line for `list` once, and the
/// next line is AT31.
fn holds_later_card_and_at31(m: &Made, kit: &str, list: &str) {
    let [line, at31] = later_card_and_at31(list);
    let n = m.notes(kit);
    let at: Vec<usize> = n
        .iter()
        .enumerate()
        .filter(|(_, l)| **l == line)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(
        at.len(),
        1,
        "kit {kit}: the later-card line once:\n{}",
        n.join("\n")
    );
    assert_eq!(
        n.get(at[0] + 1),
        Some(&at31),
        "kit {kit}: AT31 right after it:\n{}",
        n.join("\n")
    );
}

#[test]
fn fj2_kit_later_card_line_and_at31() {
    // RN: Alice's kit notes (FX1 {B, D}).
    let rn = rn();
    holds_later_card_and_at31(&rn, "alice", "B,D");
    // RBR's creator kit (alice=creator:E; its new root FX4 {E, F}).
    let rb = rb();
    let rbr = rbr(&rb);
    holds_later_card_and_at31(&rbr, "alice", "E,F");
    // J1's N's kits: neither line.
    let n = n();
    let [_, at31] = later_card_and_at31("");
    for kit in ["alice", "bob", "carol"] {
        let notes = n.notes(kit);
        assert!(
            !notes
                .iter()
                .any(|l| l.starts_with("later cards are addenda or successors")),
            "kit {kit}: {}",
            notes.join("\n")
        );
        assert!(!notes.contains(&at31), "kit {kit}: {}", notes.join("\n"));
    }
}
````

#### Edit R103: `crates/mr-cli/tests/fj1_add.rs` (replace)

````rust
    AT18_EIGHT_SHAPES, ChainFlag, NoLetterFor, addenda_answer_needed, at6_create_addendum,
    at15_seat, at17_first, at18_slots, no_other_addenda_with_addendum,
````
````rust
    AT18_EIGHT_SHAPES, ChainFlag, addenda_answer_needed, at6_create_addendum, at15_seat,
    at18_slots, no_other_addenda_with_addendum,
````

#### Edit R104: `crates/mr-cli/tests/fj1_add.rs` (replace)

````rust
    exit(&o, 1);
    let used: Vec<u8> = (0..16).collect();
    stderr_is(
        &o,
        &[format!("mr: {}", at17_first(NoLetterFor::Seat(16), &used))],
    );
}
````
````rust
    exit(&o, 1);
    // AT17 with its J2 way out (spec §5e *Letters run out*; TRACE "Rows
    // J2 changes"), a literal.
    stderr_is(
        &o,
        &["mr: no letter is free for seat @16: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
}
````

#### Edit R105: `crates/mr-cli/tests/fj1_hot.rs` (replace)

````rust
    At82Reason, At85Input, HotClause, HotClauseIn, NoLetterFor, at15_hot_parent, at16_list,
    at17_first, at77_hot_kept, at77_hot_same_parent, at80_parent_kept, at80_parent_replaced,
    at80_seatless, at80_seatless_fresh, at81, at82, at83, at84, at85_below, at85_own,
    kept_child_record_unconfirmed, kept_child_unconfirmed, kept_hot_child_warning,
    no_key_hot_chain,
````
````rust
    At82Reason, At85Input, HotClause, HotClauseIn, at15_hot_parent, at16_list, at77_hot_kept,
    at77_hot_same_parent, at80_parent_kept, at80_parent_replaced, at80_seatless,
    at80_seatless_fresh, at81, at82, at83, at84, at85_below, at85_own,
    kept_child_record_unconfirmed, kept_child_unconfirmed, kept_hot_child_warning,
    no_key_hot_chain,
````

#### Edit R106: `crates/mr-cli/tests/fj1_hot.rs` (replace)

````rust
    let o = create_output(&v);
    exit(&o, 1);
    let all16: Vec<u8> = (0..16).collect();
    stderr_is(
        &o,
        &[format!(
            "mr: {}",
            at17_first(NoLetterFor::HotParent, &all16)
        )],
    );
    lacks(&err(&o), "already used by card");
````
````rust
    let o = create_output(&v);
    exit(&o, 1);
    // AT17 with its J2 way out (spec §5e *Letters run out*; TRACE "Rows
    // J2 changes"), a literal.
    stderr_is(
        &o,
        &["mr: no letter is free for the hot seat's new parent seed: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
    lacks(&err(&o), "already used by card");
````

#### Edit R107: `crates/mr-cli/tests/fj1_hot.rs` (replace)

````rust
    let o = create_output(&v);
    exit(&o, 1);
    let fifteen: Vec<u8> = (0..15).collect();
    stderr_is(
        &o,
        &[format!(
            "mr: {}",
            at17_first(NoLetterFor::HotParent, &fifteen)
        )],
    );
    lacks(&err(&o), "free letters: .");
````
````rust
    let o = create_output(&v);
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: no letter is free for the hot seat's new parent seed: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N and O, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
    lacks(&err(&o), "free letters: .");
````

#### Edit R108: `crates/mr-cli/tests/fj1_hot.rs` (replace)

````rust
    let all16: Vec<u8> = (0..16).collect();
    let want = format!("mr: {}", at17_first(NoLetterFor::HotChild, &all16));
````
````rust
    // AT17 with its J2 way out (spec §5e *Letters run out*: "Wherever
    // `create` prints AT17's first sentence"; TRACE "Rows J2 changes",
    // edit E100), a literal.
    let want = "mr: no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned();
````

#### Edit R109: `crates/mr-cli/tests/fj1_hot.rs` (replace)

````rust
    let fifteen: Vec<u8> = (0..15).collect();
    let want = format!("mr: {}", at17_first(NoLetterFor::HotChild, &fifteen));
````
````rust
    // AT17 with its J2 way out (spec §5e *Letters run out*; TRACE "Rows J2
    // changes", edit E100), a literal.
    let want = "mr: no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N and O, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned();
````

#### Edit R110: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````rust
/// Spec §7 `create` *Root mode: kits*: the later-card line.
fn later_card_line(p: &str) -> String {
    format!(
        "later cards follow today's rules; root-made seeds are ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys",
        p
    )
}
````
````rust
/// Spec §7 `create` *Root mode: kits*: the later-card line, as fold J slice
/// J2 rewords it, \<list\> `list`.
fn later_card_line(p: &str, list: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {p}) or their keys; give `create` `--root-letters {list}` on every later card of this set"
    )
}
````

#### Edit R111: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````rust
    // Spec §7 `create` *Root mode: kits*: the one later-card line.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    assert_text(&n.join("\n"), &later_card_line(&restore));
    assert_eq!(
        n.iter()
            .filter(|l| **l == later_card_line(&restore))
            .count(),
        1,
        "{}",
        n.join("\n")
    );
    lacks_note(&notes(&o, "bob"), "later cards follow today's rules");
}
````
````rust
    // Spec §7 `create` *Root mode: kits* (fold J slice J2): the one
    // later-card line, \<list\> the run's mask letters (J1's FX1 {B, D}:
    // "B,D"), then AT31 (spec §5e *T12*) on the next line.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    let want = later_card_line(&restore, "B,D");
    assert_text(&n.join("\n"), &want);
    let at: Vec<usize> = n
        .iter()
        .enumerate()
        .filter(|(_, l)| **l == want)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(at.len(), 1, "{}", n.join("\n"));
    assert_eq!(
        n.get(at[0] + 1).map(String::as_str),
        Some(
            "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass"
        ),
        "{}",
        n.join("\n")
    );
    lacks_note(&notes(&o, "bob"), "later cards are addenda or successors");
    lacks_note(
        &notes(&o, "bob"),
        "later cards of this set keep fingerprints",
    );
}
````

#### Edit R112: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

J2-PLAN-OPEN Q2 = B and the S1 fold (`--seeds \"<UP>_PLATES\"`): the
guards' map of a base heir plate check to the reworded line (C14's `was`
in `fj1_guard.rs`, P's R602 in `fj2_guard.rs`).

````rust

// ---- J2-PLAN-OPEN Q2 = B: the heir plate check's `--keys` -----------------

/// A base output line as the J2 build prints it (J2-PLAN-OPEN Q2 = B and
/// the J2 plan's S1 fold; spec §7 `create` *Root mode: day-0 checks*, §5e
/// *The heir plate check on a later card*): a line holding "before sealing
/// " and ending with fold I's `--seeds "<UP>_PLATE" --keys
/// "<UP>_BAG_MK1_PLATES"` and its closing backtick gets `--seeds
/// "<UP>_PLATES" --keys "<UP>_BAG_MK1_PLATE_1" "<UP>_BAG_MK1_PLATE_2"`, the
/// backtick and ", <UP>_PLATES that bag's ms1 plates, comma-separated
/// inside the one pair of quotes, or one pair of quotes each, and
/// <UP>_BAG_MK1_PLATE_1, <UP>_BAG_MK1_PLATE_2 and so on that bag's mk1
/// plates, one quoted value each"; any other line is returned unchanged.
/// The guards map their base's lines with it.
pub fn heir_line_q2(line: &str) -> String {
    const OLD_END: &str = "_BAG_MK1_PLATES\"`";
    const KEYS: &str = " --keys \"";
    let Some(stem) = line.strip_suffix(OLD_END) else {
        return line.to_owned();
    };
    let Some(at) = stem.rfind(KEYS) else {
        return line.to_owned();
    };
    if !line.contains("before sealing ") {
        return line.to_owned();
    }
    let up = &stem[at + KEYS.len()..];
    let old_seeds = format!(" --seeds \"{up}_PLATE\"");
    let Some(head) = stem[..at].strip_suffix(old_seeds.as_str()) else {
        return line.to_owned();
    };
    format!(
        "{head} --seeds \"{up}_PLATES\" --keys \"{up}_BAG_MK1_PLATE_1\" \"{up}_BAG_MK1_PLATE_2\"`, {up}_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and {up}_BAG_MK1_PLATE_1, {up}_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each"
    )
}
````

#### Edit R113: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

J2-PLAN-OPEN Q2 = B: fold I's heir plate check as the spec erratum gives
it (`fi_checklist_heir_plate_check_and_rerun_branch`, home C).

````rust
/// Spec §7 `create` *Root mode: day-0 checks*: the heir plate check.
fn heir_check(name: &str, net: &str, id: &str) -> String {
    let up = name.to_uppercase();
    format!(
        "before sealing {name}'s bag: `mr verify MR1_CARD --network {net} --set-id {id} --seeds \"{up}_PLATE\" --keys \"{up}_BAG_MK1_PLATES\"`"
    )
}
````
````rust
/// Spec §7 `create` *Root mode: day-0 checks*: the heir plate check, its
/// `--keys` one quoted placeholder per mk1 plate (J2-PLAN-OPEN Q2 = B) and
/// its `--seeds` every ms1 plate of the bag (the J2 plan's S1 fold).
fn heir_check(name: &str, net: &str, id: &str) -> String {
    let up = name.to_uppercase();
    format!(
        "before sealing {name}'s bag: `mr verify MR1_CARD --network {net} --set-id {id} --seeds \"{up}_PLATES\" --keys \"{up}_BAG_MK1_PLATE_1\" \"{up}_BAG_MK1_PLATE_2\"`, {up}_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and {up}_BAG_MK1_PLATE_1, {up}_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each"
    )
}
````

#### Edit R114: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

J2-PLAN-OPEN Q2 = B: J1's bag holds one mk1 plate, so the run fills
`BOB_BAG_MK1_PLATE_1` and leaves `BOB_BAG_MK1_PLATE_2` out; the S1 fold:
`BOB_PLATES` is the bag's one ms1 plate
(`fi_checklist_j1_heir_plate_check_passes`, home C).

````rust
            ("BOB_PLATE", vec![plate]),
            ("BOB_BAG_MK1_PLATES", vec![r.keys[0].clone()]),
````
````rust
            ("BOB_PLATES", vec![plate]),
            ("BOB_BAG_MK1_PLATE_1", vec![r.keys[0].clone()]),
            ("BOB_BAG_MK1_PLATE_2", Vec::new()),
````

#### Edit R115: `crates/mr-cli/tests/fj2_seats.rs` (append)

The J2 plan's S1 fold (Fable S1's Q12 side case, owner 2026-10-16): one
heir on two seats; fold I's line with `--seeds "BOB_PLATES"`
(`fj2_heir_check_two_seats`, home C: it passes once C5 prints the line).

````rust

#[test]
fn fj2_heir_check_two_seats() {
    // TRACE: RJ3H, `root_fixtures::j3()` on testnet with `--role
    // bob=heir:D,G` in place of `--role bob=heir:D --role carol=heir:G`
    // (Bob's seeds D at @3 and G at @6, root children whose words RJ3H
    // prints): exit 0; kit bob lists both ms1 plates and the mk1 plates of
    // seats @0, @1, @2, @4, @5; its closing checklist holds, once and right
    // after the words prefix, exactly the heir plate check with `--seeds
    // "BOB_PLATES"`; (run what you print) BOB_PLATES the ms1 plates of D and
    // G, comma-separated in one value: exit 0, seed 1 → seat @3 and seed 2
    // → seat @6; one value each: exit 0, the same; D's plate alone (the old
    // line's fill): exit 1, seat @6 named.
    let mut j = crate::root_fixtures::j3();
    j.roles = s(&["alice=creator:B,C,D,E,F,G,H", "bob=heir:D,G"]);
    j.keys_from_children(NET, "");
    let args = j.create_args("testnet", true);
    let o = crate::m13a_common::run_with_stdin(&args, &j.stdin(&[""]));
    let m = made_from(&args, &o);
    let kit = m.kit("bob");
    for want in [
        "  ms1 plates: seed D, seed G",
        "  mk1 plates: seats @0, @1, @2, @4, @5",
    ] {
        assert!(kit.contains(&want.to_owned()), "{}", kit.join("\n"));
    }
    let line = format!(
        "before sealing bob's bag: `mr verify MR1_CARD --network testnet --set-id {} --seeds \"BOB_PLATES\" --keys \"BOB_BAG_MK1_PLATE_1\" \"BOB_BAG_MK1_PLATE_2\"`, BOB_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and BOB_BAG_MK1_PLATE_1, BOB_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each",
        m.set_id
    );
    let close = checklist_of(&m.stdout);
    let at = close
        .iter()
        .position(|l| *l == line)
        .unwrap_or_else(|| panic!("no {line:?} in:\n{}", close.join("\n")));
    assert_eq!(
        close[at - 1],
        "on the offline computer, in the shell you started with history off (bash or zsh: `unset HISTFILE` first; fish: `fish --private`), never on your everyday computer: this line types seeds' words"
    );
    assert_eq!(
        m.stdout.matches("before sealing bob's bag:").count(),
        1,
        "{}",
        m.stdout
    );
    let ms1_plate = |l: char| {
        let head = format!("kit bob, ms1 plate of {l}: engrave this ms1 string:");
        m.stderr
            .lines()
            .find_map(|x| {
                x.split_once(head.as_str())
                    .map(|(_, p)| p.trim().to_owned())
            })
            .unwrap_or_else(|| panic!("no {head:?} in:\n{}", m.stderr))
    };
    let (d, g) = (ms1_plate('D'), ms1_plate('G'));
    let mk1: Vec<String> = [0u8, 1, 2, 4, 5].iter().map(|i| m.plate(*i)).collect();
    let fills = |seeds: Vec<String>| {
        heir_check_command(
            &line,
            &[
                ("MR1_CARD", m.strings.clone()),
                ("BOB_PLATES", seeds),
                ("BOB_BAG_MK1_PLATE_1", mk1[..1].to_vec()),
                ("BOB_BAG_MK1_PLATE_2", mk1[1..].to_vec()),
            ],
        )
    };
    for seeds in [vec![format!("{d},{g}")], vec![d.clone(), g.clone()]] {
        let o = run(&fills(seeds));
        exit(&o, 0);
        let so = out(&o);
        for want in ["seed 1 → seat @3", "seed 2 → seat @6"] {
            assert!(so.lines().any(|l| l.starts_with(want)), "{so}");
        }
    }
    let o = run(&fills(vec![d]));
    exit(&o, 1);
    assert!(
        err(&o).contains("mr: seat @6, letter G: no seed and no plate given"),
        "{}",
        err(&o)
    );
}
````

#### Edit E100: `design/TRACE_mr_v0_1.md` (replace)

(Row-text fix. Measured at `c0716e04`: `fj1_hot_at80_seatless_no_free_letter`
and `fj1_hot_at17_new_child_seated_parent` print AT17's "for the hot
seat's new child" form, and their TRACE rows pin stderr "exactly" ending
"while its plates are kept."; spec §5e item 2 and *Letters run out*
("Wherever `create` prints AT17's first sentence") give every form of
§5d's "When no letter is fresh" bullet, that one included, the way out,
so after J2 both rows are false as written unless *Rows J2 changes*
names them, as it names the other two AT17 rows.)

````markdown
the lines after it), `fj1_add_no_free_letter_refused` and
`fj1_hot_no_free_letter_for_new_parent` (AT17 continues with its way
out: `fj2_at17_text`), `fj1_proc_list` (J2's three pages make it 20
````
````markdown
the lines after it), `fj1_add_no_free_letter_refused`,
`fj1_hot_no_free_letter_for_new_parent`,
`fj1_hot_at80_seatless_no_free_letter` and
`fj1_hot_at17_new_child_seated_parent` (AT17 continues with its way
out: `fj2_at17_text`; the last two print its "for the hot seat's new
child" form, which gains the way out too), `fj1_proc_list` (J2's three pages make it 20
````

### 8.3 Step 1's edits from section F: flags, usage, roots, root letters, `--seat-map`

#### Step 1, section F's part: the rows of flags, usage, roots on a first card, root letters and `--seat-map` (edits R200 to R202, E200, E201)

**Rows written here** (16; the row table §4.3, author F):
`fj2_t25_root_without_first_card`, `fj2_t25_two_roots_text`,
`fj2_flag_root_first_card_needs_root`, `fj2_at24_help_text`,
`fj2_at26_report_line`, `fj2_flag_root_letters_values`,
`fj2_root_letters_no_seat`, `fj2_root_letters_printed_back`,
`fj2_flag_root_letters_help`, `fj2_flag_root_letters_required_with_new_root`,
`fj2_t10_old_root_on_sibling`, `fj2_t10_own_keys_not_compared`,
`fj2_t10_own_key_seat_letter_check` (file `fj2_root.rs`, edit R201);
`fj2_seat_map_later_card_accepted`, `fj2_seat_map_kept_seat_refused`,
`fj2_seat_map_hot_on_addendum` (file `fj2_seats.rs`, edit R202). Their
helpers (edit R200, appended to `fj2_common/mod.rs`, each with a `///`
line naming its rows): `printed_value`, `zero_fp`, `squeeze`,
`no_root_prompt`, `with_sibling`, `set_value`. No lead item is edited.

**How the rows read TRACE.** Every expected text is a literal copied
from the row (or, where the row says "AT21 exactly as `fj2_at21_text`'s"
or "AT28", from that row's spec text), with only `<x>` filled from the
fixtures: a set id from the `Made`, a card's strings by `printed_value`
(§5d's flag value: one string bare, several in one double-quoted value)
or joined bare for a positional. No row calls `mr_codec::chain_text`,
`mr_codec::error` or `kits`. "Nothing read from stdin" is pinned by
giving the root on stdin and asserting stderr holds no "root 1: type its
24 words" and stdout no "card digest:" (`no_root_prompt`). Help texts
are compared after `squeeze` (clap may wrap), each once and right after
its flag (`--root-first-card …`, `--root-letters <L,…> …`).

**Row-text fixes (E blocks), each measured at the step F tree:**
- **E200** `fj2_flag_root_letters_values`: "clap's own conflict text"
  for RN's command with `--root-letters B,D` is false: `--root-letters`
  without `--addendum-to` or `--supersedes` is a missing requirement to
  the parser (deferred minor r1 M5, decided in step F: `requires`), and
  `mr` prints "error: the following required arguments were not
  provided:\n  <--addendum-to <mr1>|--supersedes <mr1>>" (measured,
  exit 2), never "cannot be used with" (J1 plan §4.1's conflict verb).
- **E201** `fj2_t10_old_root_on_sibling`: "stderr exactly" one line is
  false for a `--root -` run refused after its root is read: stderr
  holds the root's prompts and its fingerprint line before the refusal
  (measured: the refusal is the only line beginning "mr: "). The row's
  refusal is unchanged; it is pinned as stderr's one "mr: " line.

**At RED** (measured: R200 to R202 and E200, E201 applied to `c0716e04`
alone): `cargo clippy --locked --all-targets -- -D warnings` exit 0,
`cargo fmt --check` exit 0, `python3 scripts/trace-quote-check.py` "0
new, 194 allowlisted; 0 stale allowlist entries; 0 unparsed", and the
16 rows `16 tests run: 0 passed, 16 failed` (every root command carries
`--root-first-card`, which the base's parser refuses; the later-card
rows' texts do not exist yet). None passes at RED.

#### The edits of step 1, section F (R200 to R202, E200, E201)

#### Edit R200: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

````rust

// ---- section F's helpers (plan step 1, edit R200) -------------------------

/// A card as §5d prints it in a flag's value (TRACE "<X's strings>" in a
/// flag value): its one string bare, or its strings joined by one space in
/// one double-quoted value. Rows `fj2_flag_root_letters_values`,
/// `fj2_root_letters_no_seat`.
pub fn printed_value(m: &Made) -> String {
    match &m.strings[..] {
        [one] => one.clone(),
        many => format!("\"{}\"", many.join(" ")),
    }
}

/// `record` (`[fingerprint/path]xpub`) with its fingerprint written
/// `00000000` (row `fj2_t10_own_key_seat_letter_check`).
pub fn zero_fp(record: &str) -> String {
    let rest = record.strip_prefix('[').expect("a record opens with [");
    let (_, tail) = rest.split_once('/').expect("[fingerprint/path]");
    format!("[00000000/{tail}")
}

/// `t` with every run of whitespace one space (a help text as clap wraps it;
/// rows `fj2_at24_help_text`, `fj2_flag_root_letters_help`).
pub fn squeeze(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Asserts no root was read: stderr holds no root prompt (rows that give a
/// root on stdin to a run refused before any prompt).
pub fn no_root_prompt(o: &Output) {
    crate::fj1_common::lacks(&crate::fj1_common::err(o), "root 1: type its 24 words");
    crate::fj1_common::lacks(&crate::fj1_common::out(o), "card digest:");
}

/// `args` with `--no-other-cards-on-these-paths` replaced by `--sibling
/// <card>` (rows `fj2_t10_old_root_on_sibling`, `fj2_root_letters_no_seat`).
pub fn with_sibling(args: Vec<String>, card: &Made) -> Vec<String> {
    let mut a = crate::fj1_common::drop_flag(args, "--no-other-cards-on-these-paths", 0);
    a.extend(["--sibling".to_owned(), card.value()]);
    a
}

/// `args` with the value after `flag` replaced by `value` (`flag` given
/// once).
pub fn set_value(args: Vec<String>, flag: &str, value: &str) -> Vec<String> {
    let mut a = args;
    let at = a
        .iter()
        .position(|x| x == flag)
        .unwrap_or_else(|| panic!("no {flag} in {a:?}"));
    a[at + 1] = value.to_owned();
    a
}
````

#### Edit R201: `crates/mr-cli/tests/fj2_root.rs` (append)

````rust

#[test]
fn fj2_t25_root_without_first_card() {
    // TRACE: RN's command without `--root-first-card`: exit 2; stderr holds
    // AT23 filled ("root 1", "testnet"); nothing read from stdin.
    let a = drop_flag(rn_args(), "--root-first-card", 0);
    let o = run_create(&a, &fx_stdin(FX_1));
    exit(&o, 2);
    has_line(
        &err(&o),
        "mr: `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root 1 on testnet (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root 1 made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)",
    );
    no_root_prompt(&o);
}

#[test]
fn fj2_t25_two_roots_text() {
    // TRACE: RN's command with a second `--root -` and without
    // `--root-first-card`: exit 2, AT23 with "from roots 1 and 2 on testnet"
    // and "every seed roots 1 and 2 made before".
    let mut a = drop_flag(rn_args(), "--root-first-card", 0);
    let at = a.iter().position(|x| x == "--root").expect("--root");
    a.splice(at..at, ["--root".to_owned(), "-".to_owned()]);
    let o = run_create(&a, &roots_stdin(&[FX_1.words, FX_4.words]));
    exit(&o, 2);
    has_line(
        &err(&o),
        "mr: `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from roots 1 and 2 on testnet (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed roots 1 and 2 made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)",
    );
    no_root_prompt(&o);
}

#[test]
fn fj2_flag_root_first_card_needs_root() {
    // TRACE: J1's N command with `--root-first-card`: exit 2, clap's own text
    // naming `--root` (its missing-requirement text: deferred minor r1 M5,
    // plan step F).
    let o = create_output(&n_args(&["--root-first-card"]));
    exit(&o, 2);
    holds(
        &err(&o),
        "the following required arguments were not provided:\n  --root <->",
    );
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj2_at24_help_text() {
    // TRACE: `mr create --help` and `mr create -h` each hold AT24 whole,
    // under `--root-first-card`.
    for flag in ["--help", "-h"] {
        let o = run(&s(&["create", flag]));
        exit(&o, 0);
        let t = squeeze(&out(&o));
        assert_eq!(
            t.matches("--root-first-card Confirm that this `--root` run is the root's first card on this network, or a re-run at that card's sitting. A statement, not a check. Confirming it falsely gives every seed the root made before to the new set again: a departed or stolen holder's letter is then a key to the new set").count(),
            1,
            "create {flag}: AT24 once, under `--root-first-card`, in:\n{}",
            out(&o)
        );
    }
}

#[test]
fn fj2_at26_report_line() {
    // TRACE: RN: exit 0; its stdout's line "root 1 has now made letters B and
    // D; it makes no other card" is followed at once by "root 1: you attested
    // this is its first card on testnet"; RBR's after "root 1 has now made
    // letters E and F; it makes no other card". (The RBR leg waits for step
    // N's new-root successor.)
    let rn = rn();
    assert_eq!(
        line_after(
            &rn.stdout,
            "root 1 has now made letters B and D; it makes no other card"
        ),
        "root 1: you attested this is its first card on testnet"
    );
    let rbr = rbr(&rb());
    assert_eq!(
        line_after(
            &rbr.stdout,
            "root 1 has now made letters E and F; it makes no other card"
        ),
        "root 1: you attested this is its first card on testnet"
    );
}

#[test]
fn fj2_flag_root_letters_values() {
    // TRACE: RN's command with `--root-letters B,D`: exit 2, clap's own text
    // (a missing requirement, edit E200); RA's with `--root-letters A` and
    // with `--root-letters B,Q`: exit 2, clap's invalid-value text; RA's with
    // `--root-letters b,d,d`: exit 0, RA's card; RBA's with `--root-letters
    // b,b`: exit 1, AT21 exactly as `fj2_at21_text`'s, each command holding
    // `--root-letters B` (waits for step A's AT21).
    let mut a = rn_args();
    a.extend(s(&["--root-letters", "B,D"]));
    let o = run_create(&a, &fx_stdin(FX_1));
    exit(&o, 2);
    holds(
        &err(&o),
        "the following required arguments were not provided:\n  <--addendum-to <mr1>|--supersedes <mr1>>",
    );
    no_root_prompt(&o);
    let rn = rn();
    let ra = ra(&rn);
    for bad in ["A", "B,Q"] {
        let o = run_create(&set_value(ra_args(&rn, &[]), "--root-letters", bad), "");
        exit(&o, 2);
        holds(&err(&o), "invalid value for '--root-letters <L,…>'");
        lacks(&out(&o), "card digest:");
    }
    let same = create_in(&set_value(ra_args(&rn, &[]), "--root-letters", "b,d,d"), "");
    assert_eq!(same.strings, ra.strings, "`b,d,d` makes RA's card");
    let rb = rb();
    let o = run_create(
        &set_value(rba_args(&rb, &[]), "--root-letters", "b,b"),
        &fx_stdin(FX_5),
    );
    exit(&o, 1);
    let v = printed_value(&rb);
    stderr_is(
        &o,
        &[format!(
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet --root-letters B …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (@0) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters E and F, then run `mr create --supersedes {v} --no-other-addenda --network testnet --root-letters B --room 16 --root - --root-first-card --seat-map E,C,D,F --replace @0 --keys @0=KEY --word1 @0=WORD1 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @3, filled by the new root's child at F; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)"
        )],
    );
    no_root_prompt(&o);
}

#[test]
fn fj2_root_letters_no_seat() {
    // TRACE: AT87c on RA with `--root-letters B,D,K` (stderr exactly) and with
    // `B,F` and `--sibling <N's strings>`; RSA: exit 0, AT28 with `--card
    // <RS's strings> --card <RN's strings>`; RSA without `--card RN`: AT87c
    // for D, "(their letters: B and H)"; that run with `--root-letters B`:
    // exit 0, AT28 with `--card <RS's strings>` alone. (The AT28 legs wait
    // for step K.)
    let at87c = |l: &str, list: &str| {
        format!(
            "mr: `--root-letters`: letter {l} fills no seat of the cards given (their letters: {list}). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if {l} is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out"
        )
    };
    let at28 = |new: &Made, chain: &str| {
        format!(
            "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} {chain}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
            new.strings.join(" ")
        )
    };
    let rn = rn();
    let o = run_create(&set_value(ra_args(&rn, &[]), "--root-letters", "B,D,K"), "");
    exit(&o, 1);
    stderr_is(&o, &[at87c("K", "B and D")]);
    lacks(&out(&o), "card digest:");
    let n = n();
    let a = with_sibling(set_value(ra_args(&rn, &[]), "--root-letters", "B,F"), &n);
    let o = run_create(&a, "");
    exit(&o, 1);
    stderr_is(&o, &[at87c("F", "B and D")]);
    let rs = rs(&rn);
    let rsa = rsa(&rs, &rn);
    has_line(
        &rsa.stdout,
        &at28(
            &rsa,
            &format!(
                "--card {} --card {}",
                printed_value(&rs),
                printed_value(&rn)
            ),
        ),
    );
    let without = drop_flag(rsa_args(&rs, &rn, &[]), "--card", 1);
    let o = run_create(&without, "");
    exit(&o, 1);
    stderr_is(&o, &[at87c("D", "B and H")]);
    let only_b = create_in(&set_value(without, "--root-letters", "B"), "");
    has_line(
        &only_b.stdout,
        &at28(&only_b, &format!("--card {}", printed_value(&rs))),
    );
}

#[test]
fn fj2_root_letters_printed_back() {
    // TRACE: RBR: exit 0, its stdout holds, before any prompt, AT26b; RS and
    // RA: no line of their stdout begins "`--root-letters". (The RBR legs
    // wait for step N's new-root successor.)
    let at26b = "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card";
    let rn = rn();
    for m in [rs(&rn), ra(&rn)] {
        assert!(
            !m.stdout.lines().any(|l| l.starts_with("`--root-letters")),
            "{}",
            m.stdout
        );
    }
    let rb = rb();
    let rbr = rbr(&rb);
    has_line(&rbr.stdout, at26b);
    // Before any prompt: with no root on stdin the run stops at the root's
    // prompt, and the line is already printed.
    let o = run_create(&rbr_args(&rb, &[]), "");
    holds(&err(&o), "root 1: type its 24 words");
    has_line(&out(&o), at26b);
}

#[test]
fn fj2_flag_root_letters_help() {
    // TRACE: `mr create --help` and `-h` each hold the `--root-letters` help
    // whole.
    for flag in ["--help", "-h"] {
        let o = run(&s(&["create", flag]));
        exit(&o, 0);
        let t = squeeze(&out(&o));
        assert_eq!(
            t.matches("--root-letters <L,…> The letters your set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill").count(),
            1,
            "create {flag}: the `--root-letters` help once, in:\n{}",
            out(&o)
        );
    }
}

#[test]
fn fj2_flag_root_letters_required_with_new_root() {
    // TRACE: RB, `--supersedes RB --no-other-addenda --root -
    // --root-first-card --seat-map E,C,D --replace @0 --word1 @0=FX4.E1
    // --keys @0=FX4.E0r1 @1=C1r0 @2=D2r0` (roles as RB with
    // `alice=creator:E`): exit 2, stderr holds exactly that text, nothing read
    // from stdin.
    let rb = rb();
    let mut a = s(&[
        "--supersedes",
        &rb.value(),
        "--no-other-addenda",
        "--root",
        "-",
        "--root-first-card",
        "--seat-map",
        "E,C,D",
        "--replace",
        "@0",
        "--word1",
        &format!("@0={}", fxword1(FX_4, 'E')),
        "--keys",
    ]);
    a.extend([fxkey(FX_4, 'E', 0, 1), key('C', 1, 0), key('D', 2, 0)]);
    a.extend(roles(&[
        "alice=creator:E",
        "carol=cosigner:C",
        "dan=cosigner:D",
    ]));
    let o = run_create(&a, &fx_stdin(FX_4));
    exit(&o, 2);
    has_line(
        &err(&o),
        "mr: `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill",
    );
    no_root_prompt(&o);
}

#[test]
fn fj2_t10_old_root_on_sibling() {
    // TRACE: RN's command with `--sibling <RN's strings>` in place of
    // `--no-other-cards-on-these-paths` (FX1 given again): exit 1, AT25 (T10
    // before the sibling collision test and the equal-set-id refusal). The
    // refusal is stderr's one "mr: " line (the root's prompts and
    // fingerprint line come first: edit E201).
    let rn = rn();
    let o = run_create(&with_sibling(rn_args(), &rn), &fx_stdin(FX_1));
    exit(&o, 1);
    let refusals: Vec<String> = stderr_lines(&o)
        .into_iter()
        .filter(|l| l.starts_with("mr: "))
        .collect();
    assert_eq!(
        refusals,
        [format!(
            "mr: root 1 made seat @0 of set {}: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root",
            rn.set_id
        )],
        "in:\n{}",
        all(&o)
    );
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj2_t10_own_keys_not_compared() {
    // TRACE: a first card with two roots, FX1 {B, D} and FX4 {E, F}, @2
    // given FX1.B2r0: T20c, not AT25.
    let mut a = s(&[
        "wsh(multi(2,@0,@1,@2,@3))",
        "--network",
        "testnet",
        "--preset",
        "none",
        "--root",
        "-",
        "--root",
        "-",
        "--root-first-card",
        "--keys",
    ]);
    a.extend([
        fxkey(FX_1, 'B', 0, 0),
        fxkey(FX_1, 'D', 1, 0),
        fxkey(FX_1, 'B', 2, 0),
        fxkey(FX_4, 'F', 3, 0),
    ]);
    a.extend(s(&[
        "--role",
        "alice=creator:B,D,E,F",
        "--seat-map",
        "B,D,E,F",
        "--no-other-cards-on-these-paths",
    ]));
    let o = run_create(&a, &roots_stdin(&[FX_1.words, FX_4.words]));
    exit(&o, 1);
    let first = stderr_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("mr: "))
        .unwrap_or_else(|| panic!("no refusal in:\n{}", all(&o)));
    assert!(
        first.starts_with("mr: seat @2 (letter E) is root 2's child E, but the key given is not its key at m/270028'/1'/2'. Seat @3 (letter F) matched with this root"),
        "{first}"
    );
    lacks(&err(&o), "a root makes seeds only at its first card");
}

#[test]
fn fj2_t10_own_key_seat_letter_check() {
    // TRACE: @2 given root FX1's child B at a co-signer's seat F: the letter
    // check over the seat map refuses (`SeatMapDisagreesSeed`), never AT25,
    // whether or not either record carries `00000000`; with @2 an ordinary
    // seed F's record and `--seeds "<FX1.B words>"`: exit 0.
    let cmd = |z: &str, at2: &str, extra: &[&str]| {
        let mut a = s(&[
            "wsh(multi(2,@0,@1,@2))",
            "--network",
            "testnet",
            "--preset",
            "none",
            "--root",
            "-",
            "--root-first-card",
            "--keys",
        ]);
        a.extend([
            format!("@0={z}"),
            fxkey(FX_1, 'D', 1, 0),
            format!("@2={at2}"),
        ]);
        a.extend(s(&[
            "--role",
            "alice=creator:B,D",
            "--role",
            "carol=cosigner:F",
            "--seat-map",
            "B,D,F",
            "--no-other-cards-on-these-paths",
        ]));
        a.extend(s(extra));
        run_create(&a, &fx_stdin(FX_1))
    };
    let b0 = fxrec(FX_1, 'B', 0, 0);
    let b2 = fxrec(FX_1, 'B', 2, 0);
    for z in [b0.clone(), zero_fp(&b0)] {
        for at2 in [b2.clone(), zero_fp(&b2)] {
            let o = cmd(&z, &at2, &[]);
            exit(&o, 1);
            holds(
                &err(&o),
                "mr: seat 2: `--seat-map` says letter F, but seed ",
            );
            holds(&err(&o), "which derives its key, has letter B");
            lacks(&err(&o), "a root makes seeds only at its first card");
        }
    }
    let o = cmd(&b0, &rec('F', 2, 0), &["--seeds", &fxwords(FX_1, 'B')]);
    exit(&o, 0);
}
````

#### Edit R202: `crates/mr-cli/tests/fj2_seats.rs` (append)

````rust

#[test]
fn fj2_seat_map_later_card_accepted() {
    // TRACE: J1's S command with `--seat-map B,C,H`, and J1's A command with
    // `--seat-map B,C,F,G`: each exit 0, the same card strings as S and A.
    let n = n();
    let s_card = s_(&n);
    let with_map = create(&s_args(
        &n,
        &s(&["--no-other-addenda"]),
        "bob=heir:C",
        &["--seat-map", "B,C,H"],
    ));
    assert_eq!(
        with_map.strings, s_card.strings,
        "S with `--seat-map B,C,H`"
    );
    let a_card = a(&n);
    let with_map = create(&a_args(&n, &["--seat-map", "B,C,F,G"]));
    assert_eq!(
        with_map.strings, a_card.strings,
        "A with `--seat-map B,C,F,G`"
    );
}

#[test]
fn fj2_seat_map_kept_seat_refused() {
    // TRACE: J1's S command with `--seat-map B,K,H`: exit 1, stderr exactly
    // the kept-seat refusal for item 2, seat @1, K and C; J1's A command with
    // `--seat-map B,C,K,G`: the same text for item 3, seat @2, K and F.
    let n = n();
    let o = create_output(&s_args(
        &n,
        &s(&["--no-other-addenda"]),
        "bob=heir:C",
        &["--seat-map", "B,K,H"],
    ));
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: `--seat-map`: item 2 gives seat @1 letter K, but this set's cards give it C and this run does not replace it: give C there (only a `--replace` seat takes a new letter)".to_owned()],
    );
    lacks(&out(&o), "card digest:");
    let o = create_output(&a_args(&n, &["--seat-map", "B,C,K,G"]));
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: `--seat-map`: item 3 gives seat @2 letter K, but this set's cards give it F and this run does not replace it: give F there (only a `--replace` seat takes a new letter)".to_owned()],
    );
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj2_seat_map_hot_on_addendum() {
    // TRACE: an addendum of J1's HN (`--addendum-to HN --no-other-addenda`,
    // J1's A.shapes, `--word1 @3=G1 --keys @0=B0r0 @3=G3r0`, roles as HN with
    // `dan=cosigner:G`) with `--seat-map B,D,hot,G`: exit 2, today's `hot`
    // refusal; with `--seat-map B,D,X0,G` (X0 the hot child's letter): exit 0.
    let hn = hn();
    let o = create_output(&ah_args(&hn, &["--seat-map", "B,D,hot,G"]));
    exit(&o, 2);
    has_line(
        &err(&o),
        "mr: `--seat-map`: item 3 is `hot`, but that seat is not this run's hot seat",
    );
    lacks(&out(&o), "card digest:");
    let (_, _, _, x0) = hot_entry(&hn).expect("HN's hot entry");
    let map = format!("B,D,{},G", mr_codec::header::letter_char(x0));
    let o = create_output(&ah_args(&hn, &["--seat-map", &map]));
    exit(&o, 0);
}
````

#### Edit E200: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L21780 | "It is taken only with `--addendum-to` or `--supersedes`" | RN's command with `--root-letters B,D`: exit 2, clap's own conflict text; RA's command with `--root-letters A` and with `--root-letters B,Q`: exit 2, clap's invalid-value text; RA's with `--root-letters b,d,d`: exit 0, the same card as RA (RA's with `--root-letters B,D,K` is `fj2_root_letters_no_seat`); (produced by §5e *The new-root form*, part 1b, its <list>) RBA's command with `--root-letters b,b`: exit 1, AT21 exactly as `fj2_at21_text`'s, each command holding `--root-letters B` | F | FJ2 | fj2_flag_root_letters_values | |
````

````
| §5e | L21780 | "It is taken only with `--addendum-to` or `--supersedes`" | RN's command with `--root-letters B,D`: exit 2, clap's own text naming `--addendum-to` and `--supersedes` (a missing requirement, "the following required arguments were not provided", not a conflict: deferred minor r1 M5); RA's command with `--root-letters A` and with `--root-letters B,Q`: exit 2, clap's invalid-value text; RA's with `--root-letters b,d,d`: exit 0, the same card as RA (RA's with `--root-letters B,D,K` is `fj2_root_letters_no_seat`); (produced by §5e *The new-root form*, part 1b, its <list>) RBA's command with `--root-letters b,b`: exit 1, AT21 exactly as `fj2_at21_text`'s, each command holding `--root-letters B` | F | FJ2 | fj2_flag_root_letters_values | |
````

#### Edit E201: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L21841 | "root <n> made seat @<i> of <card id or key record>: a root makes seeds only at its first card" | (produced by §5e *T10*) RN's command with `--sibling <RN's strings>` in place of `--no-other-cards-on-these-paths` (FX1 given again): exit 1, stderr exactly "mr: root 1 made seat @0 of set <idRN>: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root" (T10 before the sibling collision test and the equal-set-id refusal) | P | FJ2 | fj2_t10_old_root_on_sibling | |
````

````
| §5e | L21841 | "root <n> made seat @<i> of <card id or key record>: a root makes seeds only at its first card" | (produced by §5e *T10*) RN's command with `--sibling <RN's strings>` in place of `--no-other-cards-on-these-paths` (FX1 given again): exit 1, stderr's one line beginning "mr: " is exactly "mr: root 1 made seat @0 of set <idRN>: a root makes seeds only at its first card; give that seat's key from its signer, or use a new root" (the root's prompts and its fingerprint line come before it) (T10 before the sibling collision test and the equal-set-id refusal) | P | FJ2 | fj2_t10_old_root_on_sibling | |
````

### 8.4 Step 1's edits from section A: AT21 and AT18

#### Step 1, section A's part: the rows of AT21 and AT18 (edits R300 to R305, E300 to E302)

**Rows written here** (15; the row table §4.3, author A):
`fj2_flag_root_with_later_card`, `fj2_at21_text`, `fj2_at21_option1_runs`,
`fj2_at21_option2_runs`, `fj2_at21_cosigner_seat_ordinary`,
`fj2_at21_without_root_letters`, `fj2_at21_no_live_root_seat`,
`fj2_at21_no_seat_for_new_root`, `fj2_at21_no_fresh_letter`,
`fj2_at21_hot_parent_root_made`, `fj2_at21_eight_shapes` (file
`fj2_root.rs`, edit R301); `fj2_at18_slots_text`, `fj2_at18_slots_runs`,
`fj2_at18_eight_shapes`, `fj2_at18_hot_line` (file `fj2_room.rs`, edit
R302). Build impact (19), this section's share: the J1 rows
`fj1_add_no_room_refused` and `fj1_add_eight_shapes_refused`
(`crates/mr-cli/tests/fj1_add.rs`) are rewritten to pin AT18 whole,
literally (edits R304, R305; R303 drops the two `chain_text` imports they
no longer use). Helpers (edit R300, appended to `fj2_common/mod.rs`, each
with a `///` line naming its rows): `printed_create`, `fill_printed`,
`run_words`, `dots`, `line_at`, `AT18_ROOM_LIT`, `AT18_FILE_SLOTS_LIT`,
`AT18_FILE_EIGHT_LIT`, `AT18_LINE5_LIT`, `CONSENT_LIT`, `HOT_COLD_LIT`,
`at21_rba_line`, `letter_list`. No lead item is edited.

**How the rows read TRACE.** Every expected text is a literal copied from
the row, or, where the row says "AT21" or "AT18" without its words, from
the spec paragraph it names (§5e *AT21*, *No room*), with only `<x>`
filled from the fixtures: a card's strings by `printed_value` (a flag's
value), a digest from the `Made`, and, in `fj2_at21_hot_parent_root_made`,
the letters the fixture fixes (RH's hot child's letter read from
`rh.card()`, the fresh letters and the letters step computed in the test
from it). No row calls `mr_codec::chain_text`, `mr_codec::error` or
`kits`. Each AT21 and AT18 is pinned whole (`stderr_is`), which pins the
row's partial checks too. "Nothing read from stdin" is pinned by giving a
root on stdin and `no_root_prompt` (no "root 1: type its 24 words", no
"card digest:"). **Run what you print**: every run takes the command from
the run's own stderr (`printed_create`: the text inside the one backtick
pair opening `` `mr create --addendum-to `` or `` `mr create --supersedes ``,
split by `shell_words`), fills its `@<i>=KEY`, `@<i>=WORD1` and `<file>`
words and its "…" exactly as the row says (`fill_printed` asserts each
occurs once), and runs those words with nothing added (`run_words`).

**Row-text fixes (E blocks), each measured at the step-A tree:**
- **E300** `fj2_at21_cosigner_seat_ordinary` (deferred minor r3 M9): the
  run fill leaves @0's KEY and WORD1, the other roles and the kept seats'
  keys to inference; written as `fj2_at21_option2_runs`'s with gina's
  role and @3's seed swapped (measured: exit 0).
- **E301** `fj2_at21_hot_parent_root_made` (r3 M9): the addendum's and
  the run's `--role` values and which record each KEY takes are left to
  inference; written as RH's roles plus gina's, and, for the run, RH's
  roles with each replaced letter its new one (measured: AT21 exactly as
  pinned; the run waits for step N).
- **E302** `fj2_at18_hot_line` (r4 M2, r3 M9): taken literally the fill
  gives @3's key and word 1 a second time beside the command's unfilled
  `--keys @3=KEY --word1 @3=WORD1`, and the roles are left to inference;
  written as the command's KEY and WORD1 filled, "…" the rest and AHN0's
  roles (measured: exit 1 with the `--hot-cold-seed` refusal last, then
  exit 0 with AT77's hot line).

TRACE has no row `fj2_at21_eight_shapes` yet (it is the fix text of
FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes`, plan Q1 = A, the lead's to
add); the test follows the fix text, with RB8's blocks as
`fj2_common::rb8_blocks` and its run "filled as in
`fj2_at21_option2_runs`".

**At RED** (measured: R300 to R305 and E300 to E302 applied to
`aec6b2a7`): see *Machine checks* at the end of `A-green.md` (the RED
counts are measured there, on the same tree).

#### The edits of step 1, section A (R300 to R305, E300 to E302)

#### Edit R300: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

````rust

// ---- section A's helpers (plan step 1, edit R300) -------------------------

/// The words of the whole `mr create --<verb>` command a refusal printed on
/// `o`'s stderr: the text inside its one backtick pair (spec §5e item 8),
/// split by `fj1_common::shell_words`, without its leading "mr" (its first
/// word is "create"). Rows `fj2_at21_option1_runs`, `fj2_at21_option2_runs`,
/// `fj2_at21_cosigner_seat_ordinary`, `fj2_at21_no_live_root_seat`,
/// `fj2_at21_hot_parent_root_made`, `fj2_at21_eight_shapes`,
/// `fj2_at18_slots_runs`, `fj2_at18_eight_shapes`, `fj2_at18_hot_line`.
pub fn printed_create(o: &Output, verb: &str) -> Vec<String> {
    crate::fj1_common::span_args(&crate::fj1_common::err(o), &format!("mr create --{verb} "))
}

/// A printed command's words filled as a row says: each word equal to a
/// `from` of `swaps` (`@<i>=KEY`, `@<i>=WORD1`, `<file>`) replaced by its
/// value, and the closing "…" by `rest`. Asserts each `from` and "…" occur
/// once. Rows: as [`printed_create`].
pub fn fill_printed(words: &[String], swaps: &[(&str, String)], rest: &[String]) -> Vec<String> {
    for (from, _) in swaps {
        assert_eq!(
            words.iter().filter(|w| w == from).count(),
            1,
            "{from} once in {words:?}"
        );
    }
    assert_eq!(
        words.iter().filter(|w| *w == "…").count(),
        1,
        "one … in {words:?}"
    );
    let mut out_ = Vec::new();
    for w in words {
        if w == "…" {
            out_.extend(rest.iter().cloned());
        } else if let Some((_, to)) = swaps.iter().find(|(f, _)| f == w) {
            out_.push(to.clone());
        } else {
            out_.push(w.clone());
        }
    }
    out_
}

/// Runs `mr` with exactly `words` (a filled printed command whose first word
/// is "create": nothing is added) and `stdin`. Rows: as [`printed_create`].
pub fn run_words(words: &[String], stdin: &str) -> Output {
    run_with_stdin(words, stdin)
}

/// The tip, a `--role` for each of `rs` and `--no-other-cards-on-these-paths`:
/// the part of "…" (spec §5d *What "…" stands for*) every filled command of
/// section A's rows gives. Rows: as [`printed_create`].
pub fn dots(rs: &[&str]) -> Vec<String> {
    let mut v = tip_args("testnet");
    v.extend(roles(rs));
    v.push("--no-other-cards-on-these-paths".to_owned());
    v
}

/// The index of the one line of `t` that begins `prefix` and ends `suffix`
/// (a line holding a shape's display id); asserts there is exactly one.
/// Rows `fj2_at21_option2_runs`, `fj2_at21_eight_shapes`,
/// `fj2_at18_eight_shapes`.
pub fn line_at(t: &str, prefix: &str, suffix: &str) -> usize {
    let at: Vec<usize> = t
        .lines()
        .enumerate()
        .filter(|(_, l)| l.starts_with(prefix) && l.ends_with(suffix))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(at.len(), 1, "one line {prefix}…{suffix} in:\n{t}");
    at[0]
}

/// AT18's line 1 after its first sentence (spec §5e *No room*, line 1;
/// TRACE `fj2_at18_slots_text`), with its leading space. Rows `fj2_at18_*`,
/// `fj1_add_no_room_refused`, `fj1_add_eight_shapes_refused`.
pub const AT18_ROOM_LIT: &str = " Room is the spare slots kept at the first card so that a later shape's addresses never collide with an earlier one's. You do not need a new wallet: a room successor keeps your seeds, ms1 plates, root plate and letters, and gives every seat a new round, so new keys, new addresses and new mk1 plates, with fresh room; the funds are swept into it and each signer registers the new card. First each holder exports their seat's key at its new path:";

/// AT18's line 4's slots `<file>` clause (spec §5e *No room*, line 4;
/// TRACE `fj2_at18_slots_text`), without the consent-flag clause. Rows: as
/// [`AT18_ROOM_LIT`].
pub const AT18_FILE_SLOTS_LIT: &str = ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped";

/// AT18's line 4's 8-shapes `<file>` clause (spec §5e *No room*, line 4;
/// TRACE `fj2_at18_eight_shapes`), without the consent-flag clause. Rows:
/// as [`AT18_ROOM_LIT`].
pub const AT18_FILE_EIGHT_LIT: &str = ", <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add; a room successor takes every shape from <file>, and one left out is dropped";

/// AT18's line 5 (spec §5e *No room*; TRACE `fj2_at18_slots_text`). Rows:
/// as [`AT18_ROOM_LIT`].
pub const AT18_LINE5_LIT: &str = "Or start a new seed set with new seeds, giving every card of this set as `--sibling`. Never make a new first card from these seeds at round 0: it repeats this set's keys";

/// The consent-flag clause (spec §5e item 9; TRACE `fj2_at18_slots_text`,
/// `fj2_at21_text`), with its leading space. Rows `fj2_at18_*`,
/// `fj2_at21_*`, `fj1_add_no_room_refused`, `fj1_add_eight_shapes_refused`.
pub const CONSENT_LIT: &str = " (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)";

/// The `--hot-cold-seed` refusal a filled room successor meets when an added
/// shape puts @0, which spends alone in another shape, in a quorum (TRACE
/// `fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made`,
/// `fj2_at18_hot_line`).
pub const HOT_COLD_LIT: &str = "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept";

/// `fj2_at21_text`'s AT21 line, literal (TRACE), with `v` RB's strings as a
/// flag's value ([`printed_value`]). Rows `fj2_at21_text`,
/// `fj2_at21_cosigner_seat_ordinary`, `fj2_at21_eight_shapes`.
pub fn at21_rba_line(v: &str) -> String {
    format!(
        "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet --root-letters B …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (@0) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters E and F, then run `mr create --supersedes {v} --no-other-addenda --network testnet --root-letters B --room 16 --root - --root-first-card --seat-map E,C,D,F --replace @0 --keys @0=KEY --word1 @0=WORD1 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @3, filled by the new root's child at F; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again)"
    )
}

/// Letters (0 … 15) joined as a list in capitals ("A", "A and B", "A, B and
/// C"): a test-side join of a fixture's letters, for a row whose literal
/// lists letters the fixture fixes. Rows `fj2_at21_hot_parent_root_made`.
pub fn letter_list(ls: &[u8]) -> String {
    let cs: Vec<String> = ls
        .iter()
        .map(|&l| mr_codec::header::letter_char(l).to_string())
        .collect();
    match cs.len() {
        0 => String::new(),
        1 => cs[0].clone(),
        n => format!("{} and {}", cs[..n - 1].join(", "), cs[n - 1]),
    }
}

/// AT21's *No room* form (spec §5e *AT21*, *No room*; review r1 `front` I1,
/// owner a) of the AT21 line `full` (as [`at21_rba_line`] gives it): option
/// (1) left out, the opener "mr: …, and this set's chain has no room for
/// this addendum. A new root for the whole set: ", then `full` from "a room
/// successor (a full move)" on. Rows `fj2_at21_eight_shapes`,
/// `fj2_at21_no_room_slots`.
pub fn at21_no_room_line(full: &str) -> String {
    let at = full
        .find("a room successor (a full move)")
        .expect("option (2)'s text");
    format!(
        "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here, and this set's chain has no room for this addendum. A new root for the whole set: {}",
        &full[at..]
    )
}

/// RS2A8c's eight added blocks (block k, 1 … 8, `template
/// wsh(or_d(multi(2,@0,@2),and_v(v:pk(@1),older(<52560+k>))))`, each
/// `slots none`): with RS2's one shape, more than 8. Row
/// `fj2_at21_no_room_no_seat`.
pub fn rs2a8_blocks() -> Vec<String> {
    (1..=8u32)
        .map(|k| {
            format!(
                "wsh(or_d(multi(2,@0,@2),and_v(v:pk(@1),older({}))))",
                52560 + k
            )
        })
        .collect()
}
````

#### Edit R301: `crates/mr-cli/tests/fj2_root.rs` (append)

````rust

// ---- section A's rows (plan step 1, edit R301) ----------------------------

#[test]
fn fj2_flag_root_with_later_card() {
    // TRACE: J1's A command with `--root -`, and with `--root -
    // --root-first-card`: exit 1, AT21 in its form without `--root-letters`
    // (not T25, not clap's text), nothing read from stdin; J1's A command has
    // no `--seat-map`, so the first leg is also "with `--root -` and no
    // `--seat-map`" (AT21, not T16; deferred minor r3 N1); J1's S command
    // with `--root -`: exit 2, AT23 (T25), nothing read from stdin.
    let n = n();
    let v = printed_value(&n);
    let want = format!(
        "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, D, E, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
    );
    for extra in [
        &["--root", "-"][..],
        &["--root", "-", "--root-first-card"][..],
    ] {
        let args = a_args(&n, extra);
        assert!(
            !args.iter().any(|x| x == "--seat-map"),
            "J1's A has no `--seat-map`"
        );
        let o = run_create(&args, &fx_stdin(FX_1));
        exit(&o, 1);
        stderr_is(&o, &[want.clone()]);
        lacks(&err(&o), "`--root` makes the first card of a new seed set");
        lacks(&err(&o), "cannot be used with");
        lacks(&err(&o), "a `--root` run takes `--seat-map`");
        lacks(&err(&o), "A new root would make no seed here");
        no_root_prompt(&o);
    }
    let o = run_create(
        &s_args(
            &n,
            &s(&["--no-other-addenda"]),
            "bob=heir:C",
            &["--root", "-"],
        ),
        &fx_stdin(FX_1),
    );
    exit(&o, 2);
    holds(
        &err(&o),
        "mr: `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root 1 on testnet",
    );
    no_root_prompt(&o);
}

#[test]
fn fj2_at21_text() {
    // TRACE: RBA: exit 1, stderr exactly one line (AT21, literal); nothing
    // read from stdin.
    let rb = rb();
    let o = run_create(&rba_args(&rb, &[]), &fx_stdin(FX_5));
    exit(&o, 1);
    stderr_is(&o, &[at21_rba_line(&printed_value(&rb))]);
    no_root_prompt(&o);
}

#[test]
fn fj2_at21_option1_runs() {
    // TRACE (run what you print, option (1)): AT21's option (1) command, its
    // "…" filled from RBA (`--shapes RBA.shapes`, `--keys @0=FX5.B0r0
    // @3=G3r0`, `--word1 @3=G1`, RBA's roles, the tip,
    // `--no-other-cards-on-these-paths`) and nothing else: exit 0, an
    // addendum printing AT28 with "letter B" (waits for step K's AT28).
    let rb = rb();
    let o = run_create(&rba_args(&rb, &[]), &fx_stdin(FX_5));
    exit(&o, 1);
    let words = printed_create(&o, "addendum-to");
    let mut rest = s(&["--shapes", &shapes(&[RBA_BLOCK]), "--keys"]);
    rest.extend([fxkey(FX_5, 'B', 0, 0), key('G', 3, 0)]);
    rest.extend(s(&["--word1", &format!("@3={}", word1('G', 3))]));
    rest.extend(dots(&RBA_ROLES));
    let run = fill_printed(&words, &[], &rest);
    let o = run_words(&run, "");
    exit(&o, 0);
    let rba2 = made_from(&run, &o);
    assert!(
        matches!(
            rba2.card().header.link,
            Some(mr_codec::header::CardLink::Addendum { .. })
        ),
        "option (1) makes an addendum"
    );
    has_line(
        &rba2.stdout,
        &format!(
            "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} --card {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
            rba2.strings.join(" "),
            printed_value(&rb)
        ),
    );
}

#[test]
fn fj2_at21_option2_runs() {
    // TRACE (run what you print, option (2)): RBR is AT21 (2)'s command, the
    // text inside its one backtick pair, KEY, WORD1 and <file> filled
    // (FX4.E0r1, FX4.E1, FX4.F3r0, FX4.F1, RBR.shapes) and "…" as §5d and
    // §5e item 9 list it (no consent flag): the tip, the roles, the sibling
    // answer, the kept seats' keys at round 1 (`@1=C1r1 @2=D2r1`); stdin FX4:
    // exit 0; AT77 for @0; AT9's three lines in this order; `mr decode`
    // gives letters E, C, D, F and rounds 1, 1, 1, 0 (waits for step N).
    let rb = rb();
    let o = run_create(&rba_args(&rb, &[]), &fx_stdin(FX_5));
    exit(&o, 1);
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&[
        "alice=creator:E",
        "carol=cosigner:C",
        "dan=cosigner:D",
        "gina=heir:F",
    ]);
    rest.extend(s(&["--keys"]));
    rest.extend([key('C', 1, 1), key('D', 2, 1)]);
    let run = fill_printed(
        &words,
        &[
            ("@0=KEY", fxkey(FX_4, 'E', 0, 1)),
            ("@0=WORD1", format!("@0={}", fxword1(FX_4, 'E'))),
            ("@3=KEY", fxkey(FX_4, 'F', 3, 0)),
            ("@3=WORD1", format!("@3={}", fxword1(FX_4, 'F'))),
            ("<file>", rbr_shapes()),
        ],
        &rest,
    );
    let o = run_words(&run, &fx_stdin(FX_4));
    exit(&o, 0);
    let rbr = made_from(&run, &o);
    has_line(
        &rbr.stdout,
        "seat @0: letter E replaces B, round 1: a new seed (seed replacement)",
    );
    let t = &rbr.stdout;
    let k0 = line_at(t, "shape 0 (id ", "): new on this card");
    let k1 = line_at(t, "shape 1 (id ", "): new on this card");
    let k2 = line_at(
        t,
        "shape 0 (id ",
        &format!(
            ") of card {}: dropped by this card: sweep its funds into a shape of this card",
            rb.digest
        ),
    );
    assert!(k0 < k1 && k1 < k2, "AT9's three lines in this order:\n{t}");
    let c = rbr.card();
    assert_eq!(c.seat_letters, vec![4, 2, 3, 5], "letters E, C, D, F");
    let rounds: Vec<u32> = (0..4u8)
        .map(|i| {
            c.header
                .rounds
                .iter()
                .flatten()
                .find(|e| e.seat == i)
                .map_or(0, |e| e.round)
        })
        .collect();
    assert_eq!(rounds, vec![1, 1, 1, 0], "rounds 1, 1, 1, 0");
}

#[test]
fn fj2_at21_cosigner_seat_ordinary() {
    // TRACE: RBAc: AT21 as `fj2_at21_text` but "make the new root with
    // letters E, then run" and "filled by an ordinary seed at F", the same
    // command; run filled with an ordinary seed F at @3 (`--keys @3=F3r0
    // --word1 @3=F1`, `--role gina=cosigner:F`) and the root
    // `root_with_letters("E")` (@0's KEY and WORD1 its child E's at round 1;
    // the other roles and the kept keys `@1=C1r1 @2=D2r1` as RBR's: edit
    // E300): exit 0 (waits for step N).
    let rb = rb();
    let o = run_create(&rbac_args(&rb, &[]), &fx_stdin(FX_5));
    exit(&o, 1);
    let want = at21_rba_line(&printed_value(&rb))
        .replace(
            "make the new root with letters E and F, then run",
            "make the new root with letters E, then run",
        )
        .replace(
            "filled by the new root's child at F",
            "filled by an ordinary seed at F",
        );
    stderr_is(&o, &[want]);
    no_root_prompt(&o);
    let e = root_with_letters("E");
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&[
        "alice=creator:E",
        "carol=cosigner:C",
        "dan=cosigner:D",
        "gina=cosigner:F",
    ]);
    rest.extend(s(&["--keys"]));
    rest.extend([key('C', 1, 1), key('D', 2, 1)]);
    let run = fill_printed(
        &words,
        &[
            ("@0=KEY", format!("@0={}", wrec(&e, 'E', 0, 1))),
            (
                "@0=WORD1",
                format!("@0={}", child_of_words(&e, 'E').word1()),
            ),
            ("@3=KEY", key('F', 3, 0)),
            ("@3=WORD1", format!("@3={}", word1('F', 3))),
            ("<file>", rbr_shapes()),
        ],
        &rest,
    );
    let o = run_words(&run, &root_stdin(&e));
    exit(&o, 0);
}

#[test]
fn fj2_at21_without_root_letters() {
    // TRACE: RBAn: exit 1, AT21 whose option (2) is the *Without
    // `--root-letters`* form, the line ending there; option (1)'s command
    // without `--root-letters`.
    let rb = rb();
    let o = run_create(&rban_args(&rb, &[]), &fx_stdin(FX_5));
    exit(&o, 1);
    let v = printed_value(&rb);
    stderr_is(
        &o,
        &[format!(
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
        )],
    );
    no_root_prompt(&o);
}

#[test]
fn fj2_at21_no_live_root_seat() {
    // TRACE: RS2A: exit 1, AT21 with <seats> empty; RS2A without `--card RN`:
    // AT87c for B, "(their letters: C and H)"; (run what you print) that
    // command filled (`@2` the child E of `root_with_letters("E")` at round
    // 0, `--shapes` RS2's block then RS2A's, "…" the tip, RS2A's roles with
    // gina=heir:E, `--keys @0=C0r2 @1=H1r2`, the sibling answer), stdin that
    // root: exit 1, the `--hot-cold-seed` refusal last, no card; with
    // `--hot-cold-seed`: exit 0, AT26b "root-made seats none" (the runs wait
    // for step N).
    let rn = rn();
    let rs2 = rs2(&rn);
    let o = run_create(&rs2a_args(&rs2, &rn, &[]), &fx_stdin(FX_1));
    exit(&o, 1);
    let (v2, vn) = (printed_value(&rs2), printed_value(&rn));
    stderr_is(
        &o,
        &[format!(
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v2} --card {vn} --no-other-addenda --network testnet --root-letters B,D …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (none is left on this set's live cards) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters E, then run `mr create --supersedes {v2} --card {vn} --no-other-addenda --network testnet --root-letters B,D --room 16 --root - --root-first-card --seat-map C,H,E --keys @2=KEY --word1 @2=WORD1 --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @2, filled by the new root's child at E; a room successor takes every shape from <file>, and one left out is dropped{CONSENT_LIT}"
        )],
    );
    lacks(&err(&o), "--replace");
    no_root_prompt(&o);
    let without_rn = drop_flag(rs2a_args(&rs2, &rn, &[]), "--card", 1);
    let o2 = run_create(&without_rn, &fx_stdin(FX_1));
    exit(&o2, 1);
    stderr_is(
        &o2,
        &["mr: `--root-letters`: letter B fills no seat of the cards given (their letters: C and H). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if B is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave B out".to_owned()],
    );
    let e = root_with_letters("E");
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&["alice=creator:C", "bob=heir:H", "gina=heir:E"]);
    rest.extend(s(&["--keys"]));
    rest.extend([key('C', 0, 2), key('H', 1, 2)]);
    let run = fill_printed(
        &words,
        &[
            ("@2=KEY", format!("@2={}", wrec(&e, 'E', 2, 0))),
            (
                "@2=WORD1",
                format!("@2={}", child_of_words(&e, 'E').word1()),
            ),
            (
                "<file>",
                shapes(&[crate::root_fixtures::J1_TEMPLATE, "wsh(multi(2,@0,@2))"]),
            ),
        ],
        &rest,
    );
    let o = run_words(&run, &root_stdin(&e));
    exit(&o, 1);
    assert_eq!(
        stderr_lines(&o).last().map(String::as_str),
        Some(HOT_COLD_LIT),
        "stderr's last line, in:\n{}",
        all(&o)
    );
    lacks(&out(&o), "card digest:");
    let mut again = run.clone();
    again.push("--hot-cold-seed".to_owned());
    let o = run_words(&again, &root_stdin(&e));
    exit(&o, 0);
    holds(
        &out(&o),
        "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run.",
    );
}

#[test]
fn fj2_at21_no_seat_for_new_root() {
    // TRACE: RS2A with `--role gina=cosigner:G`: exit 1, one line: option (1)
    // with `--root-letters B,D …`, then at once ". A new root would make no
    // seed here: a root makes only the creator's and the heirs' seeds" and
    // nothing after; no "(2)", no "make the new root"; nothing read.
    let rn = rn();
    let rs2 = rs2(&rn);
    let args = swap(rs2a_args(&rs2, &rn, &[]), "gina=heir:G", "gina=cosigner:G");
    let o = run_create(&args, &fx_stdin(FX_1));
    exit(&o, 1);
    let (v2, vn) = (printed_value(&rs2), printed_value(&rn));
    stderr_is(
        &o,
        &[format!(
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v2} --card {vn} --no-other-addenda --network testnet --root-letters B,D …`. A new root would make no seed here: a root makes only the creator's and the heirs' seeds"
        )],
    );
    lacks(&err(&o), "(2)");
    lacks(&err(&o), "make the new root");
    no_root_prompt(&o);
}

#[test]
fn fj2_at21_no_fresh_letter() {
    // TRACE: LX's live base card, an addendum adding seat @16 with `--root -
    // --root-letters K`: exit 1, AT17 for seat @16 with its way out (as
    // `fj2_at17_text`), no AT21; nothing read from stdin.
    let mut args = lx_new_seat_args();
    args.extend(s(&["--root", "-", "--root-letters", "K"]));
    let o = run_create(&args, &fx_stdin(FX_1));
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: no letter is free for seat @16: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
    lacks(&err(&o), "a root makes seeds at its first card only");
    no_root_prompt(&o);
}

#[test]
fn fj2_at21_hot_parent_root_made() {
    // TRACE: RH (`root_fixtures::j4()`, FX1 {B, D}, hot seat @2 a child of
    // B); its addendum adding heir @3 (`--word1 @3=G1 --keys @0=FX1.B0r0
    // @3=G3r0`, RH's roles and `gina=heir:G`: edit E301) with `--root -
    // --root-letters B,D`: exit 1, AT21 with <seats> "@0, @1 and @2", the
    // hot parenthesis, `hot` at @2 in the map, part 5 H-S with <P'> @0's
    // new letter, ending with the new-root source line; (run what you print)
    // that command with `root_with_letters` of AT21's letters, the keys it
    // asks for, "…" (no consent flag), neither seed <P'> nor the child's
    // records: exit 1, the `--hot-cold-seed` refusal last, no card; with
    // `--hot-cold-seed`: exit 0 (the runs wait for step N).
    let rh = rh();
    let x = rh.card().seat_letters[2];
    let fresh: Vec<u8> = (0..16u8).filter(|l| ![1, 3, x].contains(l)).collect();
    let pool: Vec<u8> = fresh.iter().copied().filter(|&l| l != 0).collect();
    let (p, l1, l3) = (pool[0], pool[1], pool[2]);
    let c = |l: u8| mr_codec::header::letter_char(l);
    let v = printed_value(&rh);
    let mut args = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &rh.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@3))"]),
        "--word1",
        &format!("@3={}", word1('G', 3)),
        "--keys",
    ]);
    args.extend([fxkey(FX_1, 'B', 0, 0), key('G', 3, 0)]);
    args.extend(roles(&["alice=creator:B,D", "bob=heir:D", "gina=heir:G"]));
    args.extend(s(&[
        "--root",
        "-",
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    let o = run_create(&args, &fx_stdin(FX_1));
    exit(&o, 1);
    let (p, l1, l3) = (c(p), c(l1), c(l3));
    stderr_is(
        &o,
        &[format!(
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter ({}), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet --root-letters B,D …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made (@0, @1 and @2, the hot seat @2 included when root 1 made its parent) with a new root's children, gives every other seat a new round, and sweeps every shape: new seeds and plates for each holder of those seats, a new key export for every other holder: make the new root with letters {p}, {l1} and {l3}, then run `mr create --supersedes {v} --no-other-addenda --network testnet --root-letters B,D --room 16 --root - --root-first-card --seat-map {p},{l1},hot,{l3} --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @1 --keys @1=KEY --word1 @1=WORD1 --keys @3=KEY --word1 @3=WORD1 --replace @2 --hot-child {p}:24 --first-hot-child {p} --shapes <file> …`, <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @3, filled by the new root's child at {l3}; a room successor takes every shape from <file>, and one left out is dropped{CONSENT_LIT}; seed {p} is the new root's child: `create` derives it; give no seed and no records for it",
            letter_list(&fresh)
        )],
    );
    no_root_prompt(&o);
    let r = root_with_letters(&format!("{p}{l1}{l3}"));
    let words = printed_create(&o, "supersedes");
    let rest = dots(&[
        &format!("alice=creator:{p},{l1}"),
        &format!("bob=heir:{l1}"),
        &format!("gina=heir:{l3}"),
    ]);
    let run = fill_printed(
        &words,
        &[
            ("@0=KEY", format!("@0={}", wrec(&r, p, 0, 1))),
            ("@0=WORD1", format!("@0={}", child_of_words(&r, p).word1())),
            ("@1=KEY", format!("@1={}", wrec(&r, l1, 1, 1))),
            ("@1=WORD1", format!("@1={}", child_of_words(&r, l1).word1())),
            ("@3=KEY", format!("@3={}", wrec(&r, l3, 3, 0))),
            ("@3=WORD1", format!("@3={}", child_of_words(&r, l3).word1())),
            (
                "<file>",
                shapes(&[
                    crate::root_fixtures::J1_TEMPLATE,
                    crate::root_fixtures::J4_SHAPE_1,
                    "wsh(multi(2,@0,@3))",
                ]),
            ),
        ],
        &rest,
    );
    let o = run_words(&run, &root_stdin(&r));
    exit(&o, 1);
    assert_eq!(
        stderr_lines(&o).last().map(String::as_str),
        Some(HOT_COLD_LIT),
        "stderr's last line, in:\n{}",
        all(&o)
    );
    lacks(&out(&o), "card digest:");
    let mut again = run.clone();
    again.push("--hot-cold-seed".to_owned());
    let o = run_words(&again, &root_stdin(&r));
    exit(&o, 0);
}

#[test]
fn fj2_at21_eight_shapes() {
    // FOLLOWUPS `mr-fold-j2-r4-at21-eight-shapes` (J2-PLAN-OPEN Q1 = A):
    // RB8A (RBA with `--addendum-to RB8`): exit 1, AT21 as `fj2_at21_text`
    // with RB8's strings and the 8-shapes `<file>` clause, in its *No room*
    // form (review r1 `front` I1, owner a: option (1) not printed, no
    // "Either (1)", no "funds stay where they are"); nothing read; (run what
    // you print, the old option (1)) RBA without `--root -` on RB8: exit 1,
    // AT18's 8-shapes sentence; (run what you print) the command filled as
    // `fj2_at21_option2_runs`,
    // `<file>` RB8's blocks 0 … 6 then RBA's block, stdin FX4: exit 0, AT9
    // prints RB8's shape 7 in its dropped form (the run waits for step N).
    let rb8 = rb8();
    let o = run_create(&rba_args(&rb8, &[]), &fx_stdin(FX_5));
    exit(&o, 1);
    let full = at21_rba_line(&printed_value(&rb8)).replace(
        ", <file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @3",
        ", <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add, with the new person's seat added as seat @3",
    );
    stderr_is(&o, &[at21_no_room_line(&full)]);
    lacks(&err(&o), "Either (1)");
    lacks(&err(&o), "funds stay where they are");
    no_root_prompt(&o);
    let o1 = run_create(
        &drop_flag(rba_args(&rb8, &[]), "--root", 1),
        &fx_stdin(FX_5),
    );
    exit(&o1, 1);
    holds(
        &err(&o1),
        "mr: no room for this addendum: this set's chain has 8 shapes, the most one chain holds.",
    );
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&[
        "alice=creator:E",
        "carol=cosigner:C",
        "dan=cosigner:D",
        "gina=heir:F",
    ]);
    rest.extend(s(&["--keys"]));
    rest.extend([key('C', 1, 1), key('D', 2, 1)]);
    let mut blocks = rb8_blocks()[..7].to_vec();
    blocks.push(RBA_BLOCK.to_owned());
    let refs: Vec<&str> = blocks.iter().map(String::as_str).collect();
    let run = fill_printed(
        &words,
        &[
            ("@0=KEY", fxkey(FX_4, 'E', 0, 1)),
            ("@0=WORD1", format!("@0={}", fxword1(FX_4, 'E'))),
            ("@3=KEY", fxkey(FX_4, 'F', 3, 0)),
            ("@3=WORD1", format!("@3={}", fxword1(FX_4, 'F'))),
            ("<file>", shapes(&refs)),
        ],
        &rest,
    );
    let o = run_words(&run, &fx_stdin(FX_4));
    exit(&o, 0);
    line_at(
        &out(&o),
        "shape 7 (id ",
        &format!(
            ") of card {}: dropped by this card: sweep its funds into a shape of this card",
            rb8.digest
        ),
    );
}

#[test]
fn fj2_at21_no_room_slots() {
    // TRACE (review r1 `front` I1, owner a): RB0 (RB's command with `--room
    // 0`), RB0A (RBA with `--addendum-to RB0`): exit 1, AT21's *No room* form
    // (option (1) not printed, the opener "…, and this set's chain has no
    // room for this addendum. A new root for the whole set: ", then option
    // (2) as `fj2_at21_text` with RB0's strings); nothing read; (run what you
    // print, the old option (1)) RB0A without `--root -`: exit 1, AT18's
    // slots sentence; (run what you print, option (2)) the command filled as
    // `fj2_at21_option2_runs`, stdin FX4: exit 0.
    let rb0 = create_in(&rb_args(&["--room", "0"]), &fx_stdin(FX_5));
    let o = run_create(&rba_args(&rb0, &[]), &fx_stdin(FX_5));
    exit(&o, 1);
    stderr_is(
        &o,
        &[at21_no_room_line(&at21_rba_line(&printed_value(&rb0)))],
    );
    lacks(&err(&o), "Either (1)");
    lacks(&err(&o), "funds stay where they are");
    no_root_prompt(&o);
    let o1 = run_create(
        &drop_flag(rba_args(&rb0, &[]), "--root", 1),
        &fx_stdin(FX_5),
    );
    exit(&o1, 1);
    holds(
        &err(&o1),
        "mr: no room for this addendum: its shapes need 1 slots and this set has 0 left.",
    );
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&[
        "alice=creator:E",
        "carol=cosigner:C",
        "dan=cosigner:D",
        "gina=heir:F",
    ]);
    rest.extend(s(&["--keys"]));
    rest.extend([key('C', 1, 1), key('D', 2, 1)]);
    let run = fill_printed(
        &words,
        &[
            ("@0=KEY", fxkey(FX_4, 'E', 0, 1)),
            ("@0=WORD1", format!("@0={}", fxword1(FX_4, 'E'))),
            ("@3=KEY", fxkey(FX_4, 'F', 3, 0)),
            ("@3=WORD1", format!("@3={}", fxword1(FX_4, 'F'))),
            ("<file>", rbr_shapes()),
        ],
        &rest,
    );
    let o = run_words(&run, &fx_stdin(FX_4));
    exit(&o, 0);
}

#[test]
fn fj2_at21_no_room_no_seat() {
    // TRACE (review r1 `front` I1, owner a: AT18 in place of AT21): RS2A8c,
    // RS2A with `--role gina=cosigner:G` and `--shapes` RS2A8c's eight
    // blocks (RS2's one shape and eight more pass 8): exit 1, stderr exactly
    // as the same run without `--root -` (AT18 whole), its first line
    // beginning "mr: no room for this addendum: this set's chain has 8
    // shapes, the most one chain holds."; no AT21 text; nothing read; (run
    // what you print) line 4's command, `@2=KEY`, `@2=WORD1` and <file> filled
    // (G2r0, G1, RS2's shape then blocks 1 … 7), "…" the tip, the roles, the
    // sibling answer and `--keys @0=C0r2 @1=H1r2`: exit 1, stderr's last
    // line the `--hot-cold-seed` refusal; with `--hot-cold-seed`: exit 0.
    let rn = rn();
    let rs2 = rs2(&rn);
    let blocks = rs2a8_blocks();
    let refs: Vec<&str> = blocks.iter().map(String::as_str).collect();
    let mut args = swap(rs2a_args(&rs2, &rn, &[]), "gina=heir:G", "gina=cosigner:G");
    let at = args.iter().position(|x| x == "--shapes").expect("--shapes");
    args[at + 1] = shapes(&refs);
    let o = run_create(&args, &fx_stdin(FX_1));
    exit(&o, 1);
    let bare = run_create(&drop_flag(args.clone(), "--root", 1), &fx_stdin(FX_1));
    exit(&bare, 1);
    assert_eq!(err(&o), err(&bare), "AT18 in place of AT21");
    assert!(
        err(&o).starts_with(
            "mr: no room for this addendum: this set's chain has 8 shapes, the most one chain holds."
        ),
        "AT18's 8-shapes sentence first, in:\n{}",
        all(&o)
    );
    lacks(&err(&o), "a root makes seeds at its first card only");
    no_root_prompt(&o);
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&["alice=creator:C", "bob=heir:H", "gina=cosigner:G"]);
    rest.extend(s(&["--keys"]));
    rest.extend([key('C', 0, 2), key('H', 1, 2)]);
    let mut file: Vec<&str> = vec![crate::root_fixtures::J1_TEMPLATE];
    file.extend(refs[..7].iter().copied());
    let run = fill_printed(
        &words,
        &[
            ("@2=KEY", key('G', 2, 0)),
            ("@2=WORD1", format!("@2={}", word1('G', 2))),
            ("<file>", shapes(&file)),
        ],
        &rest,
    );
    let o = run_words(&run, "");
    exit(&o, 1);
    assert_eq!(
        err(&o).lines().last(),
        Some(HOT_COLD_LIT),
        "stderr's last line, in:\n{}",
        all(&o)
    );
    let mut again = run.clone();
    again.push("--hot-cold-seed".to_owned());
    let o = run_words(&again, "");
    exit(&o, 0);
}
````

#### Edit R302: `crates/mr-cli/tests/fj2_room.rs` (append)

````rust

// ---- section A's rows (plan step 1, edit R302) ----------------------------

#[test]
fn fj2_at18_slots_text() {
    // TRACE: AN0: exit 1, stderr exactly AT18's lines 1 to 5 (line 2: N0's
    // seats at round 1, then the added seat @3 at round 0 with its `--word1`
    // letter; no line 3: N0 has no hot seat).
    let n0 = n0();
    let o = create_output(&an0_args(&n0, &[]));
    exit(&o, 1);
    let v = printed_value(&n0);
    stderr_is(
        &o,
        &[
            format!(
                "mr: no room for this addendum: its shapes need 1 slots and this set has 0 left.{AT18_ROOM_LIT}"
            ),
            "seat @0 (letter B): export its key at m/270028'/1'/32'".to_owned(),
            "seat @1 (letter C): export its key at m/270028'/1'/33'".to_owned(),
            "seat @2 (letter F): export its key at m/270028'/1'/34'".to_owned(),
            "seat @3 (letter G): export its key at m/270028'/1'/3'".to_owned(),
            format!(
                "Then run `mr create --supersedes {v} --no-other-addenda --network testnet --room 16 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`{AT18_FILE_SLOTS_LIT}{CONSENT_LIT}."
            ),
            AT18_LINE5_LIT.to_owned(),
        ],
    );
}

#[test]
fn fj2_at18_slots_runs() {
    // TRACE (run what you print): AN0's AT18 command, KEY, WORD1 and <file>
    // filled (`--keys @3=G3r0 --word1 @3=G1`, N.shapes' two blocks then
    // A.shapes' block) and "…" the tip, N's roles with `dan=cosigner:G`,
    // `--no-other-cards-on-these-paths`, `--keys @0=B0r1 @1=C1r1 @2=F2r1` (as
    // line 2 asked) and `--hot-cold-seed` (N0's kit notes list it): exit 0;
    // AT9 "replaces shape 0 of card <dN0>", "replaces shape 1 of card <dN0>"
    // and "shape 2 (id <id>): new on this card".
    let n0 = n0();
    let o = create_output(&an0_args(&n0, &[]));
    exit(&o, 1);
    holds(&n0.stdout, "--hot-cold-seed");
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&J1_A_ROLES);
    rest.extend(s(&["--keys"]));
    rest.extend([key('B', 0, 1), key('C', 1, 1), key('F', 2, 1)]);
    rest.push("--hot-cold-seed".to_owned());
    let run = fill_printed(
        &words,
        &[
            ("@3=KEY", key('G', 3, 0)),
            ("@3=WORD1", format!("@3={}", word1('G', 3))),
            (
                "<file>",
                shapes(&[N_BLOCKS[0], N_BLOCKS[1], "wsh(multi(2,@0,@3))"]),
            ),
        ],
        &rest,
    );
    let o = run_words(&run, DEVICE);
    exit(&o, 0);
    let t = out(&o);
    line_at(
        &t,
        "shape 0 (id ",
        &format!("): replaces shape 0 of card {}: sweep its funds", n0.digest),
    );
    line_at(
        &t,
        "shape 1 (id ",
        &format!("): replaces shape 1 of card {}: sweep its funds", n0.digest),
    );
    line_at(&t, "shape 2 (id ", "): new on this card");
}

#[test]
fn fj2_at18_eight_shapes() {
    // TRACE: AN8: exit 1, line 1 the 8-shapes sentence and the room text; AT76
    // for @0 and @1 at round 1; no part 4a (AN8 adds no seat); line 4's
    // 8-shapes `<file>` clause; (run what you print) <file> N8's blocks 0 …
    // 6 then AN8's block, `--keys @0=B0r1 @1=C1r1`, "…" with
    // `--hot-cold-seed` (N8's kit notes list it): exit 0, AT9's dropped form
    // for N8's shape 7 and its new form for shape 7 of the successor.
    let n8 = n8();
    let o = create_output(&an8_args(&n8, &[]));
    exit(&o, 1);
    let v = printed_value(&n8);
    stderr_is(
        &o,
        &[
            format!(
                "mr: no room for this addendum: this set's chain has 8 shapes, the most one chain holds.{AT18_ROOM_LIT}"
            ),
            "seat @0 (letter B): export its key at m/270028'/1'/32'".to_owned(),
            "seat @1 (letter C): export its key at m/270028'/1'/33'".to_owned(),
            format!(
                "Then run `mr create --supersedes {v} --no-other-addenda --network testnet --room 16 --shapes <file> …`{AT18_FILE_EIGHT_LIT}{CONSENT_LIT}."
            ),
            AT18_LINE5_LIT.to_owned(),
        ],
    );
    holds(&n8.stdout, "--hot-cold-seed");
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&N8_ROLES);
    rest.extend(s(&["--keys"]));
    rest.extend([key('B', 0, 1), key('C', 1, 1)]);
    rest.push("--hot-cold-seed".to_owned());
    let mut blocks = n8_blocks()[..7].to_vec();
    blocks.push("wsh(multi(1,@0,@1))".to_owned());
    let refs: Vec<&str> = blocks.iter().map(String::as_str).collect();
    let run = fill_printed(&words, &[("<file>", shapes(&refs))], &rest);
    let o = run_words(&run, DEVICE);
    exit(&o, 0);
    let t = out(&o);
    line_at(
        &t,
        "shape 7 (id ",
        &format!(
            ") of card {}: dropped by this card: sweep its funds into a shape of this card",
            n8.digest
        ),
    );
    line_at(&t, "shape 7 (id ", "): new on this card");
}

#[test]
fn fj2_at18_hot_line() {
    // TRACE: AHN0: exit 1; AT76 for @0, @1 and @3, none for @2; then exactly
    // the hot line (H-R); the command holds "--keys @3=KEY --word1 @3=WORD1
    // --hot-child B:24" (parts 4a then 5); line 4 ends with the consent
    // clause; (run what you print) the command with KEY and WORD1 filled
    // (`@3=G3r0`, G1), `--seeds "<B words>"`, `--keys @0=B0r1 @1=D1r1`,
    // <file> HN's blocks then A.shapes' block, AHN0's roles, the tip and the
    // sibling answer (edit E302): exit 1, the `--hot-cold-seed` refusal
    // last, no card; with `--hot-cold-seed`: exit 0, AT77 for the hot seat.
    let hn0 = hn0();
    let o = run_create(&ahn0_args(&hn0, &[]), "");
    exit(&o, 1);
    let v = printed_value(&hn0);
    stderr_is(
        &o,
        &[
            format!("mr: no room for this addendum: its shapes need 1 slots and this set has 0 left.{AT18_ROOM_LIT}"),
            "seat @0 (letter B): export its key at m/270028'/1'/32'".to_owned(),
            "seat @1 (letter D): export its key at m/270028'/1'/33'".to_owned(),
            "seat @3 (letter G): export its key at m/270028'/1'/3'".to_owned(),
            "seat @2 is the hot seat: the successor derives its key at the new round from the same child, B/24/0: give `--hot-child B:24`, with seed B in `--seeds`, or with that child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`, and `--hot-parent-fp <fp>`, seed B's master fingerprint".to_owned(),
            format!("Then run `mr create --supersedes {v} --no-other-addenda --network testnet --room 16 --keys @3=KEY --word1 @3=WORD1 --hot-child B:24 --shapes <file> …`{AT18_FILE_SLOTS_LIT}{CONSENT_LIT}."),
            AT18_LINE5_LIT.to_owned(),
        ],
    );
    let words = printed_create(&o, "supersedes");
    let mut rest = dots(&["alice=creator:B,D", "bob=heir:D", "dan=cosigner:G"]);
    rest.extend(s(&["--seeds", &crate::fj1_common::words('B', 0), "--keys"]));
    rest.extend([key('B', 0, 1), key('D', 1, 1)]);
    let run = fill_printed(
        &words,
        &[
            ("@3=KEY", key('G', 3, 0)),
            ("@3=WORD1", format!("@3={}", word1('G', 3))),
            (
                "<file>",
                shapes(&[
                    crate::root_fixtures::J1_TEMPLATE,
                    crate::root_fixtures::J4_SHAPE_1,
                    "wsh(multi(2,@0,@3))",
                ]),
            ),
        ],
        &rest,
    );
    let o = run_words(&run, DEVICE);
    exit(&o, 1);
    assert_eq!(
        stderr_lines_but_seed_prints(&o).last().map(String::as_str),
        Some(HOT_COLD_LIT),
        "stderr's last line, in:\n{}",
        all(&o)
    );
    lacks(&out(&o), "card digest:");
    let mut again = run.clone();
    again.push("--hot-cold-seed".to_owned());
    let o = run_words(&again, DEVICE);
    exit(&o, 0);
    let x0 = mr_codec::header::letter_char(hot_children().0.letter());
    has_line(
        &out(&o),
        &format!(
            "seat @2 (hot): child 24/0 of B (letter {x0}) kept, round 1: a new key from the same child"
        ),
    );
}
````

#### Edit R303: `crates/mr-cli/tests/fj1_add.rs` (replace)

````rust
    AT18_EIGHT_SHAPES, ChainFlag, addenda_answer_needed, at6_create_addendum, at15_seat,
    at18_slots, no_other_addenda_with_addendum,
````

````rust
    ChainFlag, addenda_answer_needed, at6_create_addendum, at15_seat,
    no_other_addenda_with_addendum,
````

#### Edit R304: `crates/mr-cli/tests/fj1_add.rs` (replace)

````rust
    stderr_is(&o, &[format!("mr: {}", at18_slots(2, 1))]);
````

````rust
    // J2 (TRACE *Rows J2 changes*; spec §5e *No room*): AT18 whole, its
    // lines 1 to 5 as `fj2_at18_slots_text`'s, for N1 and two slots.
    use crate::fj2_common::{
        AT18_FILE_SLOTS_LIT, AT18_LINE5_LIT, AT18_ROOM_LIT, CONSENT_LIT, printed_value,
    };
    let v = printed_value(&n1);
    stderr_is(
        &o,
        &[
            format!(
                "mr: no room for this addendum: its shapes need 2 slots and this set has 1 left.{AT18_ROOM_LIT}"
            ),
            "seat @0 (letter B): export its key at m/270028'/1'/32'".to_owned(),
            "seat @1 (letter C): export its key at m/270028'/1'/33'".to_owned(),
            "seat @2 (letter F): export its key at m/270028'/1'/34'".to_owned(),
            "seat @3 (letter G): export its key at m/270028'/1'/3'".to_owned(),
            format!(
                "Then run `mr create --supersedes {v} --no-other-addenda --network testnet --room 16 --keys @3=KEY --word1 @3=WORD1 --shapes <file> …`{AT18_FILE_SLOTS_LIT}{CONSENT_LIT}."
            ),
            AT18_LINE5_LIT.to_owned(),
        ],
    );
````

#### Edit R305: `crates/mr-cli/tests/fj1_add.rs` (replace)

````rust
    stderr_is(&o, &[format!("mr: {AT18_EIGHT_SHAPES}")]);
````

````rust
    // J2 (TRACE *Rows J2 changes*; spec §5e *No room*): AT18 whole, its
    // 8-shapes form as `fj2_at18_eight_shapes`'s; <chain flags> are the six
    // addenda as `--card`, in run order (no `--no-other-addenda`).
    use crate::fj2_common::{
        AT18_FILE_EIGHT_LIT, AT18_LINE5_LIT, AT18_ROOM_LIT, CONSENT_LIT, printed_value,
    };
    let v = printed_value(&n);
    let cards: String = made
        .iter()
        .map(|m| [" --card ".to_owned(), printed_value(m)].concat())
        .collect();
    stderr_is(
        &o,
        &[
            format!(
                "mr: no room for this addendum: this set's chain has 8 shapes, the most one chain holds.{AT18_ROOM_LIT}"
            ),
            "seat @0 (letter B): export its key at m/270028'/1'/32'".to_owned(),
            "seat @1 (letter C): export its key at m/270028'/1'/33'".to_owned(),
            "seat @2 (letter F): export its key at m/270028'/1'/34'".to_owned(),
            format!(
                "Then run `mr create --supersedes {v}{cards} --network testnet --room 16 --shapes <file> …`{AT18_FILE_EIGHT_LIT}{CONSENT_LIT}."
            ),
            AT18_LINE5_LIT.to_owned(),
        ],
    );
````

#### Edit E300: `design/TRACE_mr_v0_1.md` (replace)

E300 (deferred minor r3 M9): the run fill leaves @0's KEY and WORD1, the other roles and the kept seats' keys to inference; measured at the step-A tree: with the fills written here (RBR's roles and kept keys, gina's role and @3's seed swapped) the run exits 0 (it passes already at step A).

````
| §5e | L21929 | "any other added seat (a co-signer's, or one whose letter the run names nowhere) gets an ordinary seed at its new letter" | (produced by §5e *AT21*, Letters) RBAc: AT21 as `fj2_at21_text` but "make the new root with letters E, then run", "with the new person's seat added as seat @3, filled by an ordinary seed at F" and the same command (part 4a's `--keys @3=KEY --word1 @3=WORD1`, `--seat-map E,C,D,F`); run filled with an ordinary seed F at @3 (`--keys @3=F3r0 --word1 @3=F1`, `--role gina=cosigner:F`) and the root `root_with_letters("E")`: exit 0 | P | FJ2 | fj2_at21_cosigner_seat_ordinary | |
````

````
| §5e | L21929 | "any other added seat (a co-signer's, or one whose letter the run names nowhere) gets an ordinary seed at its new letter" | (produced by §5e *AT21*, Letters) RBAc: AT21 as `fj2_at21_text` but "make the new root with letters E, then run", "with the new person's seat added as seat @3, filled by an ordinary seed at F" and the same command (part 4a's `--keys @3=KEY --word1 @3=WORD1`, `--seat-map E,C,D,F`); run filled with an ordinary seed F at @3 (`--keys @3=F3r0 --word1 @3=F1`, `--role gina=cosigner:F`) and the root `root_with_letters("E")` (@0's KEY and WORD1 its child E's record at round 1 and first word, <file> RBR.shapes, and "…" as `fj2_at21_option2_runs`'s: the tip, `--role alice=creator:E --role carol=cosigner:C --role dan=cosigner:D` beside gina's, the sibling answer and `--keys @1=C1r1 @2=D2r1`): exit 0 | P | FJ2 | fj2_at21_cosigner_seat_ordinary | |
````

#### Edit E301: `design/TRACE_mr_v0_1.md` (replace)

E301 (deferred minor r3 M9): the addendum's and the run's `--role` values, and which record each KEY takes, are left to inference; measured at the step-A tree: the addendum with RH's roles and gina's prints AT21 exactly as the row pins it (P' = C, letters C, E and F; RH's hot child is letter I); the run itself waits for step N (at step A it meets AT80's parent-replaced form at step 9).

````
| §5e | L21929 | "the hot seat @<h> included when root <n> made its parent" | (produced by §5e *AT21*, <seats>, H-S, the new-root source line) RH = `root_fixtures::j4()` on testnet with `--root-first-card`; an addendum of RH adding heir seat @3 (`--word1 @3=G1 --keys @0=FX1.B0r0 @3=G3r0 --role gina=heir:G`, `--shapes` one block `template wsh(multi(2,@0,@3))`) with `--root - --root-letters B,D`: exit 1; AT21's <seats> "@0, @1 and @2", its parenthesis ", the hot seat @2 included when root 1 made its parent", its command's part 3 `--seat-map <map>` with `hot` at @2, part 5 "--replace @2 --hot-child <P'>:24 --first-hot-child <P'>" (inside the command's one backtick pair) with <P'> @0's new letter; the line ends "…, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again); seed <P'> is the new root's child: `create` derives it; give no seed and no records for it"; that command, run with `root_with_letters` of the letters AT21 names and the keys it asks for, and "…" as §5d and §5e item 9 list it (no consent flag: the addendum run was given none and RH was made with none), and neither seed <P'> nor the new child's records: exit 1, stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the refusal the clause foretells: the added shape puts @0, which spends alone in J1_TEMPLATE, in a quorum on one card), stdout holds no "card digest:"; then (the clause's run-again) the same command with `--hot-cold-seed` added: exit 0 (produced by §5e *The new-root form*, AT80 deferred: step 9 gives no AT80) | P | FJ2 | fj2_at21_hot_parent_root_made | |
````

````
| §5e | L21929 | "the hot seat @<h> included when root <n> made its parent" | (produced by §5e *AT21*, <seats>, H-S, the new-root source line) RH = `root_fixtures::j4()` on testnet with `--root-first-card`; an addendum of RH adding heir seat @3 (`--word1 @3=G1 --keys @0=FX1.B0r0 @3=G3r0`, RH's roles `--role alice=creator:B,D --role bob=heir:D` and `--role gina=heir:G`, `--shapes` one block `template wsh(multi(2,@0,@3))`) with `--root - --root-letters B,D`: exit 1; AT21's <seats> "@0, @1 and @2", its parenthesis ", the hot seat @2 included when root 1 made its parent", its command's part 3 `--seat-map <map>` with `hot` at @2, part 5 "--replace @2 --hot-child <P'>:24 --first-hot-child <P'>" (inside the command's one backtick pair) with <P'> @0's new letter; the line ends "…, and one left out is dropped (… also takes every consent flag, such as `--hot-cold-seed`, that this run was given or that a card of this set was made with, as its kit notes list them; the successor holds every shape on one card and checks them together, so it may still refuse, naming a flag and why, before anything is made: add the flag if you accept it, and run the command again); seed <P'> is the new root's child: `create` derives it; give no seed and no records for it"; that command, run with R = `root_with_letters` of the letters AT21 names and the keys it asks for (each KEY the record of R's child at that seat's new letter, @0 and @1 at round 1 and @3 at round 0, each WORD1 that child's first word, <file> RH's two blocks then the added block), and "…" as §5d and §5e item 9 list it (the tip, RH's roles with each replaced letter its new one, `--role alice=creator:<P'>,<L1> --role bob=heir:<L1>`, <L1> @1's new letter, `--role gina=heir:<L+>` and the sibling answer; no consent flag: the addendum run was given none and RH was made with none), and neither seed <P'> nor the new child's records: exit 1, stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the refusal the clause foretells: the added shape puts @0, which spends alone in J1_TEMPLATE, in a quorum on one card), stdout holds no "card digest:"; then (the clause's run-again) the same command with `--hot-cold-seed` added: exit 0 (produced by §5e *The new-root form*, AT80 deferred: step 9 gives no AT80) | P | FJ2 | fj2_at21_hot_parent_root_made | |
````

#### Edit E302: `design/TRACE_mr_v0_1.md` (replace)

E302 (deferred minor r4 M2, r3 M9): taken literally, the fill gives @3's key and word 1 a second time beside the command's unfilled `--keys @3=KEY --word1 @3=WORD1`; the roles are left to inference; measured at the step-A tree with the fills written here: exit 1 with the `--hot-cold-seed` refusal last, then exit 0 with AT77's hot line.

````
| §5e | L22100 | "seat @<h> is the hot seat: the successor derives its key at the new round from the same child" | (produced by §5e *No room*, line 3) AHN0: exit 1; AT76 lines for @0, @1 and @3, none for @2; then exactly "seat @2 is the hot seat: the successor derives its key at the new round from the same child, B/24/0: give `--hot-child B:24`, with seed B in `--seeds`, or with that child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes\|no`, and `--hot-parent-fp <fp>`, seed B's master fingerprint"; the command holds "--keys @3=KEY --word1 @3=WORD1 --hot-child B:24" (parts 4a then 5, inside its one backtick pair), and line 4 ends with `fj2_at18_slots_text`'s consent-flag clause; run with `--seeds "<B words>"`, `--keys @0=B0r1 @1=D1r1 @3=G3r0 --word1 @3=G1`, <file> and "…" as §5d and §5e item 9 list it (no consent flag: AHN0's run was given none and HN0 was made with none): exit 1, stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the refusal the clause foretells: A.shapes puts @0, which spends alone in J1_TEMPLATE, in a quorum on one card), stdout holds no "card digest:"; then (the clause's run-again) the same command with `--hot-cold-seed` added: exit 0, AT77 "seat @2 (hot): child 24/0 of B (letter X0) kept, round 1: a new key from the same child" | P | FJ2 | fj2_at18_hot_line | |
````

````
| §5e | L22100 | "seat @<h> is the hot seat: the successor derives its key at the new round from the same child" | (produced by §5e *No room*, line 3) AHN0: exit 1; AT76 lines for @0, @1 and @3, none for @2; then exactly "seat @2 is the hot seat: the successor derives its key at the new round from the same child, B/24/0: give `--hot-child B:24`, with seed B in `--seeds`, or with that child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes\|no`, and `--hot-parent-fp <fp>`, seed B's master fingerprint"; the command holds "--keys @3=KEY --word1 @3=WORD1 --hot-child B:24" (parts 4a then 5, inside its one backtick pair), and line 4 ends with `fj2_at18_slots_text`'s consent-flag clause; run with the command's `@3=KEY` and `@3=WORD1` filled with G3r0 and G1, <file> HN.shapes' two blocks then A.shapes' block, and "…" as §5d and §5e item 9 list it: `--seeds "<B words>"`, `--keys @0=B0r1 @1=D1r1`, AHN0's roles (`--role alice=creator:B,D --role bob=heir:D --role dan=cosigner:G`), the tip and the sibling answer (no consent flag: AHN0's run was given none and HN0 was made with none): exit 1, stderr's last line exactly "mr: seat @0's seed alone spends now, and the same seed sits in a multi-key quorum at seat @0: whoever holds its device holds that quorum key too; pass `--hot-cold-seed` to accept" (the refusal the clause foretells: A.shapes puts @0, which spends alone in J1_TEMPLATE, in a quorum on one card), stdout holds no "card digest:"; then (the clause's run-again) the same command with `--hot-cold-seed` added: exit 0, AT77 "seat @2 (hot): child 24/0 of B (letter X0) kept, round 1: a new key from the same child" | P | FJ2 | fj2_at18_hot_line | |
````

### 8.5 Step 1's edits from section N: the new-root successor, AT22, AT29

#### Step 1, section N's part: the rows of the new-root successor, AT22, AT29 and the new-root heir check (edits R400 to R403, E400)

**Rows written here** (14; the row table §4.3, author N):
`fj2_root_letters_every_kit_line`, `fj2_at80_new_root_lacks_hot_parent`,
`fj2_at80_kept_parent_not_deferred`, `fj2_at22_kept_root_seat`,
`fj2_at22_privacy_replacement`, `fj2_at22_new_root_added_seats_only`,
`fj2_at22_privacy_replacement_runs` (home K), `fj2_at22_privacy_beside_seed`,
`fj2_at22_cosigner_seed_replacement`, `fj2_newroot_carry_over_runs` (file
`fj2_root.rs`, edit R401); `fj2_t21_at29_text`, `fj2_t21_at29_runs`,
`fj2_t21_at29_privacy_replacement` (file `fj2_t21.rs`, edit R402);
`fj2_heir_check_new_root_successor` (file `fj2_seats.rs`, edit R403). Their
helpers (edit R400, appended to `fj2_common/mod.rs`, each with a `///` line
naming its rows): `wword1`, `checklist_of`, `one_line_starting`,
`fill_composed`, `rh_addendum_args`. Two private items of `fj2_root.rs`
(`at22_privacy_args`, `AT22_EMPTY_AT0`) and one of `fj2_t21.rs` (`at29_d`)
are not tests: they hold a row's command and the spec's literal shared by
two rows. No lead item is edited.

**How the rows read TRACE.** Every expected text is a literal copied from
the row or from the spec paragraph the row names (AT22 both forms, AT29,
AT28, AT80's parent-kept and parent-replaced forms, the words prefix, the
heir-plate re-run branch, today's no-key refusal), with only `<x>` filled
from the fixtures (a set id from the `Made`, card strings by
`printed_value` in a flag value and joined bare for a positional, a path
from the AT76 line the row names, `<P'>` from the AT21 command's
`--seat-map`). No row calls `mr_codec::chain_text`, `mr_codec::error` or
`kits`. "Nothing read from stdin" gives a root on stdin and asserts no root
prompt and no "card digest:" (`no_root_prompt`); "before any prompt"
(AT26b) is pinned as F's row does: with empty stdin the run stops at the
root's prompt and the line is already on stdout. Every printed command a
row runs is taken from the run's own output (`span_args`, `fill`,
`fill_composed`): AT21 (2)'s command (`fj2_at80_new_root_lacks_hot_parent`),
AT28's `mr child --check`, AT29's `mr child --letters`, T8's `mr child
--check`, T20's and the heir plate check's `mr verify`.

**Row-text fix (E block), measured at the step N tree:**
- **E400** `fj2_newroot_carry_over_runs` (deferred minors r3 M8 and r2
  M1): the command gains `mr create --network testnet` and
  `--no-other-cards-on-these-paths` and the tip, as every other `fj2_*`
  command writes them (r3 M8: the row pinned exit 0 on a command without
  the network or the sibling answer, inferable only from J1's
  convention); and the T20 fill "carol's and dan's RB plates, C1r0 and
  D2r0" (two readings: plates or records, r2 M1) reads "carol's and dan's
  mk1 plates as RB's kit sheet mints them, its lines "kit mk1 plate for
  seat @1:" and "kit mk1 plate for seat @2:", the plates of C1r0 and
  D2r0". Measured: the filled line exits 0 with the plates; it also exits
  0 with the plates and the line's `--card` part removed (`mr verify`
  prints "seat @1: filled by plate 2 …" either way; with `--card` it adds
  "still live on card <d>" lines), so no exit code shows <chain cards>
  needed for these kept-seat plates; the row's text pin (`--card <RB's
  strings>` inside the backtick pair) is the leg that fails if the line
  loses them.

**At RED** (measured: R400 to R403 and E400 applied to `aec6b2a7`): the
14 rows `14 tests run: 1 passed, 13 failed`. The one passing at RED is
`fj2_at80_kept_parent_not_deferred`: AT80's parent-kept form at step 9 is
J1's, and the row pins that step N's deferral (r3 I2) leaves it at step 9;
the lead's §4.3 / step 1.7 list must name it as passing at RED.
`fj2_at22_new_root_added_seats_only` exits 0 at RED (today's root mode
makes that card); every other row fails on its missing J2 text.

#### The edits of step 1, section N (R400 to R403, E400)

#### Edit R400: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

````rust

// ---- section N's helpers (plan step 1, edit R400) -------------------------

/// TRACE's "<L1 of root_with_letters(..)>": the first word of child `l` of
/// the root of `words` (rows `fj2_root_letters_every_kit_line`,
/// `fj2_at80_kept_parent_not_deferred`, `fj2_at80_new_root_lacks_hot_parent`,
/// `fj2_at22_new_root_added_seats_only`, `fj2_newroot_carry_over_runs`).
pub fn wword1(words: &str, l: char) -> String {
    child_of_words(words, l).word1().to_owned()
}

/// The closing checklist of a `create` run's stdout: each line after
/// "closing checklist:" that begins "  - ", without it (rows
/// `fj2_newroot_carry_over_runs`, `fj2_heir_check_new_root_successor`).
pub fn checklist_of(stdout: &str) -> Vec<String> {
    stdout
        .lines()
        .skip_while(|l| *l != "closing checklist:")
        .skip(1)
        .take_while(|l| l.starts_with("  - "))
        .map(|l| l["  - ".len()..].to_owned())
        .collect()
}

/// The one line of `ls` that begins `prefix`, asserted to be one (rows
/// `fj2_newroot_carry_over_runs`, `fj2_heir_check_new_root_successor`,
/// `fj2_at80_new_root_lacks_hot_parent`).
pub fn one_line_starting(ls: &[String], prefix: &str) -> String {
    let v: Vec<&String> = ls.iter().filter(|l| l.starts_with(prefix)).collect();
    assert_eq!(
        v.len(),
        1,
        "one line beginning {prefix:?} in:\n{}",
        ls.join("\n")
    );
    v[0].clone()
}

/// A composed successor command's words (§5d *The successor command*, as
/// `fj1_common::span_args` splits it) filled as a row says: each
/// `@<i>=KEY` by `@<i>=` and `keys[i]`, each `@<i>=WORD1` by `@<i>=` and
/// `word1s[i]`, `<file>` by `file` and `…` by `rest` (row
/// `fj2_at80_new_root_lacks_hot_parent`). A placeholder left unfilled
/// panics.
pub fn fill_composed(
    words: &[String],
    keys: &std::collections::BTreeMap<u8, String>,
    word1s: &std::collections::BTreeMap<u8, String>,
    file: &str,
    rest: &[String],
) -> Vec<String> {
    let mut out = Vec::new();
    for w in words {
        if w == "<file>" {
            out.push(file.to_owned());
        } else if w == "…" {
            out.extend(rest.iter().cloned());
        } else if let Some(i) = w.strip_prefix('@').and_then(|x| x.strip_suffix("=KEY")) {
            let i: u8 = i.parse().expect("a seat");
            out.push(format!(
                "@{i}={}",
                keys.get(&i).expect("a key for the seat")
            ));
        } else if let Some(i) = w.strip_prefix('@').and_then(|x| x.strip_suffix("=WORD1")) {
            let i: u8 = i.parse().expect("a seat");
            out.push(format!(
                "@{i}={}",
                word1s.get(&i).expect("a first word for the seat")
            ));
        } else {
            out.push(w.clone());
        }
    }
    out
}

/// The arguments of the addendum of RH that `fj2_at21_hot_parent_root_made`
/// runs (TRACE: "an addendum of RH adding heir seat @3 (`--word1 @3=G1
/// --keys @0=FX1.B0r0 @3=G3r0 --role gina=heir:G`, `--shapes` one block
/// `template wsh(multi(2,@0,@3))`) with `--root - --root-letters B,D`",
/// RH's roles kept); stdin [`fx_stdin`]`(&FX1)`, never read (row
/// `fj2_at80_new_root_lacks_hot_parent`).
pub fn rh_addendum_args(rh: &Made) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &rh.value(),
        "--no-other-addenda",
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@3))"]),
        "--word1",
        &format!("@3={}", word1('G', 3)),
        "--keys",
    ]);
    a.extend([fxkey(&FX1, 'B', 0, 0), crate::fj1_common::key('G', 3, 0)]);
    a.extend(roles(&["alice=creator:B,D", "bob=heir:D", "gina=heir:G"]));
    a.extend(s(&[
        "--root",
        "-",
        "--root-letters",
        "B,D",
        "--no-other-cards-on-these-paths",
    ]));
    a
}
````

#### Edit R401: `crates/mr-cli/tests/fj2_root.rs` (append)

````rust

#[test]
fn fj2_root_letters_every_kit_line() {
    // TRACE: RNR: exit 0, its creator kit notes hold the index line beginning
    // "root 1 made letters E (" (RN's say B and D); RNR's successor with a
    // third root keeping F (`--root-letters B,D,E,F`), stdin
    // `root_with_letters("G")`: exit 1, AT22 exactly, nothing read from
    // stdin; the same with `--root-letters B,D`: its stdout holds, before any
    // prompt, AT26b with "root-made seats none".
    let rn = rn();
    // RN's index line names B, then D: "root 1 made letters B (…), D (…)".
    assert!(
        rn.notes("alice")
            .iter()
            .any(|x| x.starts_with("root 1 made letters B (") && x.contains("), D (")),
        "RN's creator kit:\n{}",
        rn.notes("alice").join("\n")
    );
    let rnr = rnr(&rn);
    assert!(
        rnr.notes("alice")
            .iter()
            .any(|x| x.starts_with("root 1 made letters E (")),
        "RNR's creator kit:\n{}",
        rnr.notes("alice").join("\n")
    );
    let g = root_with_letters("G");
    let third = |letters: &str| -> Vec<String> {
        let mut a = s(&[
            "--network",
            "testnet",
            "--supersedes",
            &rnr.value(),
            "--card",
            &rn.value(),
            "--no-other-addenda",
            "--root",
            "-",
            "--root-first-card",
            "--root-letters",
            letters,
            "--seat-map",
            "G,F",
            "--replace",
            "@0",
            "--word1",
            &format!("@0={}", wword1(&g, 'G')),
            "--keys",
            &format!("@0={}", wrec(&g, 'G', 0, 2)),
            &fxkey(FX_4, 'F', 1, 1),
        ]);
        a.extend(roles(&["alice=creator:G", "bob=heir:F"]));
        a.push("--no-other-cards-on-these-paths".to_owned());
        a
    };
    let o = run_create(&third("B,D,E,F"), &root_stdin(&g));
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all".to_owned()],
    );
    no_root_prompt(&o);
    let at26b = "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B,D, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card";
    let o = run_create(&third("B,D"), &root_stdin(&g));
    has_line(&out(&o), at26b);
    // Before any prompt: with no root on stdin the run stops at the root's
    // prompt, and the line is already printed.
    let o = run_create(&third("B,D"), "");
    holds(&err(&o), "root 1: type its 24 words");
    has_line(&out(&o), at26b);
}

#[test]
fn fj2_at80_new_root_lacks_hot_parent() {
    // TRACE: `fj2_at21_hot_parent_root_made`'s run of AT21's command, with
    // the root R′ = `root_with_letters` of AT21's letters but <P'>, each key
    // of a seat whose letter R′'s mask lists R′'s child's at that seat and
    // round, and @0's key unchanged: exit 1, stderr holds AT80's
    // parent-replaced form with H-S's §5d source line, not its new-root
    // form; the root was read (stdin consumed) before it.
    let rh = rh();
    let o = run_create(&rh_addendum_args(&rh), &fx_stdin(FX_1));
    exit(&o, 1);
    let line = one_line_starting(
        &stderr_lines(&o),
        "mr: a root makes seeds at its first card only",
    );
    let cmd = span_args(&line, "mr create --supersedes");
    // AT21's letters ("make the new root with letters …, then run") and the
    // successor's seat map (part 3).
    let named = line
        .split_once("make the new root with letters ")
        .and_then(|(_, t)| t.split_once(", then run "))
        .map(|(l, _)| l.to_owned())
        .expect("AT21's letters");
    let letters: Vec<char> = named
        .split([',', ' '])
        .filter(|x| x.len() == 1)
        .map(|x| x.chars().next().expect("a letter"))
        .collect();
    let map_at = cmd
        .iter()
        .position(|x| x == "--seat-map")
        .expect("part 3's --seat-map");
    let map: Vec<String> = cmd[map_at + 1].split(',').map(str::to_owned).collect();
    let p_new = map[0].chars().next().expect("@0's new letter");
    let full: String = letters.iter().collect();
    let r_full = root_with_letters(&full);
    let rest: String = letters.iter().filter(|l| **l != p_new).collect();
    let r_lacks = root_with_letters(&rest);
    // Each seat but the hot seat: @0, @1 replaced (round 1), @3 added
    // (round 0); @0's key the full root's, unchanged.
    let mut keys = std::collections::BTreeMap::new();
    let mut firsts = std::collections::BTreeMap::new();
    for (i, round) in [(0u8, 1u32), (1, 1), (3, 0)] {
        let l = map[usize::from(i)].chars().next().expect("a letter");
        let root = if i == 0 { &r_full } else { &r_lacks };
        keys.insert(i, wrec(root, l, i, round));
        firsts.insert(i, wword1(root, l));
    }
    let file = shapes(&[
        crate::root_fixtures::J1_TEMPLATE,
        crate::root_fixtures::J4_SHAPE_1,
        "wsh(multi(2,@0,@3))",
    ]);
    let (m0, m1, m3) = (&map[0], &map[1], &map[3]);
    let mut rest_args = crate::root_fixtures::tip_args("testnet");
    rest_args.extend(roles(&[
        &format!("alice=creator:{m0},{m1}"),
        &format!("bob=heir:{m1}"),
        &format!("gina=heir:{m3}"),
    ]));
    rest_args.push("--no-other-cards-on-these-paths".to_owned());
    let run = fill_composed(&cmd[1..], &keys, &firsts, &file, &rest_args);
    let o = run_create(&run, &root_stdin(&r_lacks));
    exit(&o, 1);
    holds(&err(&o), "root 1: type its 24 words");
    has_line(
        &err(&o),
        &format!(
            "mr: `--replace @2`: seat @2 is the hot seat, and its parent B (seat @0) is replaced on this card by {p_new}, so the successor takes a first hot child of {p_new}: give `--hot-child {p_new}:24 --first-hot-child {p_new}`, with seed {p_new} in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34'), `--hot-parent-passphrase yes|no` and `--hot-parent-fp FP`, FP seed {p_new}'s master fingerprint"
        ),
    );
    lacks(&err(&o), "is the new root's child");
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj2_at80_kept_parent_not_deferred() {
    // TRACE: RHK (a root first card whose hot parent is the ordinary seed C at
    // @1): exit 0, `mr decode RHK` gives @0 B, @1 C, @2 child 24/0 of C, not
    // E; its carry-over successor with a new root at @0 and `--replace @2
    // --hot-child C:24`, no `--seeds`, stdin `root_with_letters("E")`: exit 1,
    // stderr exactly AT80's parent-kept form; nothing read from stdin; no card
    // made; the same with `--seeds "<seed C's words>"`: exit 0, decode gives
    // @0 E, @1 C, @2 child 24/1 of C, rounds 1, 0 and 1.
    let rhk = rhk();
    let c0 = child(&seed('C', 1), 0).letter();
    let c0 = mr_codec::header::letter_char(c0);
    assert_ne!(c0, 'E', "RHK's hot child is not E (if it is: stop and ask)");
    let o = Cmd::new("decode").card(&rhk).net().go();
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!("seat map (written): `@0` = B, `@1` = C, `@2` = {c0}"),
    );
    has_line(
        &out(&o),
        &format!("@2 is the hot seat (child 24/0 of seed C, letter {c0})"),
    );
    let e = root_with_letters("E");
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rhk.value(),
        "--no-other-addenda",
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "B",
        "--seat-map",
        "E,C,hot",
        "--replace",
        "@0",
        "--word1",
        &format!("@0={}", wword1(&e, 'E')),
        "--keys",
        &format!("@0={}", wrec(&e, 'E', 0, 1)),
        &key('C', 1, 0),
        "--replace",
        "@2",
        "--hot-child",
        "C:24",
    ]);
    a.extend(roles(&["alice=creator:E,C"]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    let o = run_create(&a, &root_stdin(&e));
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: `--replace @2`: seat @2 is the hot seat, and the successor takes the next hot child of seed C: give `--hot-child C:24`, with seed C in `--seeds`, or with the new child's `--hot-record`, `--hot-key` (its records at the four account paths and at the new round's hot-seat path m/270028'/1'/34') and `--hot-parent-passphrase yes|no`, and `--hot-parent-fp <fp>`, seed C's master fingerprint; give every card of another set that holds a child of C as `--sibling`: the new child must sit above that set's children too".to_owned()],
    );
    no_root_prompt(&o);
    // Run what you print (AT80's advice): seed C in `--seeds`.
    a.extend(s(&["--seeds", &words('C', 1)]));
    let m = create_in(&a, &root_stdin(&e));
    let c1 = mr_codec::header::letter_char(child(&seed('C', 1), 1).letter());
    let o = Cmd::new("decode").card(&m).net().go();
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!("seat map (written): `@0` = E, `@1` = C, `@2` = {c1}"),
    );
    has_line(
        &out(&o),
        &format!("@2 is the hot seat (child 24/1 of seed C, letter {c1})"),
    );
    holds(
        &out(&o),
        "seat origin paths: @0 m/270028'/1'/32', @1 m/270028'/1'/1', @2 m/270028'/1'/34'",
    );
}

#[test]
fn fj2_at22_kept_root_seat() {
    // TRACE: RB, `--supersedes RB --no-other-addenda --root - --root-first-card
    // --root-letters B --seat-map B,E,D --replace @1 --word1 @1=FX4.E1 --keys
    // @0=FX5.B0r0 @1=FX4.E1r1 @2=D2r0 --role alice=creator:B,E --role
    // dan=cosigner:D`: exit 1, stderr exactly AT22 (kept @0, replaced @1, no
    // hot clause), nothing read from stdin.
    let rb = rb();
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rb.value(),
        "--no-other-addenda",
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "B",
        "--seat-map",
        "B,E,D",
        "--replace",
        "@1",
        "--word1",
        &format!("@1={}", fxword1(FX_4, 'E')),
        "--keys",
        &fxkey(FX_5, 'B', 0, 0),
        &fxkey(FX_4, 'E', 1, 1),
        &key('D', 2, 0),
    ]);
    a.extend(roles(&["alice=creator:B,E", "dan=cosigner:D"]));
    let o = run_create(&a, &fx_stdin(FX_4));
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: A new root cannot back seats @0: they come from your old root's words. Giving @1 a new root would leave you two root plates to guard, each backing part of the set. Give @1 an ordinary seed with its own plate, or replace every seat your old root made (@0) to have one new root back them all".to_owned()],
    );
    no_root_prompt(&o);
}

/// `fj2_at22_privacy_replacement`'s command on `rb` (TRACE: `--supersedes RB
/// --no-other-addenda --root - --root-first-card --root-letters B --seat-map
/// B,C,D --replace @0 --word1 @0=FX5.B1 --keys @0=FX5.B0r1 @1=C1r0 @2=D2r0`,
/// roles as RB).
fn at22_privacy_args(rb: &Made) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rb.value(),
        "--no-other-addenda",
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "B",
        "--seat-map",
        "B,C,D",
        "--replace",
        "@0",
        "--word1",
        &format!("@0={}", fxword1(FX_5, 'B')),
        "--keys",
        &fxkey(FX_5, 'B', 0, 1),
        &key('C', 1, 0),
        &key('D', 2, 0),
    ]);
    a.extend(roles(&RB_ROLES));
    a
}

/// AT22's empty form with <kept seats> and <all root seats> "@0" and no hot
/// clause (rows `fj2_at22_privacy_replacement`,
/// `fj2_at22_cosigner_seed_replacement`): the spec's literal.
const AT22_EMPTY_AT0: &str = "mr: A new root cannot back seats @0: they come from your old root's words, and this run gives the new root no seat (a seat replaced at its old letter keeps its seed; a co-signer's seat takes no root child). Leave out `--root -` and `--root-first-card`, or replace every seat your old root made (@0) at a new letter each to have one new root back them all";

#[test]
fn fj2_at22_privacy_replacement() {
    // TRACE: RB, the privacy replacement of @0 with a new root, stdin
    // `root_with_letters("E")`: exit 1, stderr exactly AT22's empty form;
    // nothing read from stdin; no card made.
    let rb = rb();
    let o = run_create(
        &at22_privacy_args(&rb),
        &root_stdin(&root_with_letters("E")),
    );
    exit(&o, 1);
    stderr_is(&o, &[AT22_EMPTY_AT0.to_owned()]);
    no_root_prompt(&o);
}

#[test]
fn fj2_at22_new_root_added_seats_only() {
    // TRACE: RB, a room successor whose new root fills only an added seat
    // (@3, gina=heir:E), stdin `root_with_letters("E")`: exit 1, stderr
    // exactly AT22 (kept @0, replaced @3); nothing read from stdin.
    let rb = rb();
    let e = root_with_letters("E");
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rb.value(),
        "--no-other-addenda",
        "--room",
        "16",
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "B",
        "--seat-map",
        "B,C,D,E",
        "--shapes",
        &rbr_shapes(),
        "--keys",
        &fxkey(FX_5, 'B', 0, 1),
        &key('C', 1, 1),
        &key('D', 2, 1),
        &format!("@3={}", wrec(&e, 'E', 3, 0)),
        "--word1",
        &format!("@3={}", wword1(&e, 'E')),
    ]);
    a.extend(roles(&[
        "alice=creator:B",
        "carol=cosigner:C",
        "dan=cosigner:D",
        "gina=heir:E",
    ]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    let o = run_create(&a, &root_stdin(&e));
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: A new root cannot back seats @0: they come from your old root's words. Giving @3 a new root would leave you two root plates to guard, each backing part of the set. Give @3 an ordinary seed with its own plate, or replace every seat your old root made (@0) to have one new root back them all".to_owned()],
    );
    no_root_prompt(&o);
}

#[test]
fn fj2_at22_privacy_replacement_runs() {
    // TRACE: `fj2_at22_privacy_replacement`'s command without `--root -` and
    // `--root-first-card`, with the tip and the sibling answer, empty stdin:
    // exit 0, a carry-over successor of RB; stdout holds AT77's privacy form
    // and, right before "1. Engrave this successor …", AT28 with "letter B"
    // and `<this card's strings> --card <RB's strings>`; (run what you print,
    // AT28) that command, stdin FX5: exit 0, "letter B: matched". (Home K:
    // AT28.)
    let rb = rb();
    let a = drop_flag(
        drop_flag(at22_privacy_args(&rb), "--root", 1),
        "--root-first-card",
        0,
    );
    let m = create_in(&a, "");
    assert!(
        matches!(
            m.card().header.link,
            Some(mr_codec::header::CardLink::Successor { .. })
        ),
        "a successor of RB"
    );
    has_line(
        &m.stdout,
        "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)",
    );
    let at28 = format!(
        "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} --card {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        m.strings.join(" "),
        printed_value(&rb)
    );
    let ls = m.lines();
    let at = ls
        .iter()
        .position(|l| l.starts_with("1. Engrave this successor"))
        .expect("the order of a successor");
    assert_eq!(
        ls[at - 1],
        at28,
        "AT28 right before the order:\n{}",
        m.stdout
    );
    let o =
        crate::m13a_common::run_with_stdin(&span_args(&at28, "mr child --check"), &fx_stdin(FX_5));
    exit(&o, 0);
    has_line(&text(&o), "letter B: matched");
}

#[test]
fn fj2_at22_privacy_beside_seed() {
    // TRACE: RN, `--supersedes RN --no-other-addenda --root - --root-first-card
    // --root-letters B,D --seat-map E,D --replace @0 --replace @1 --word1
    // @0=FX4.E1 --word1 @1=FX1.D1 --keys @0=FX4.E0r1 @1=FX1.D1r1 --role
    // alice=creator:E,D --role bob=heir:D`, stdin FX4: exit 1, stderr exactly
    // AT22 (kept @1, replaced @0, all @0 and @1); nothing read from stdin; no
    // card made.
    let rn = rn();
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rn.value(),
        "--no-other-addenda",
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "B,D",
        "--seat-map",
        "E,D",
        "--replace",
        "@0",
        "--replace",
        "@1",
        "--word1",
        &format!("@0={}", fxword1(FX_4, 'E')),
        "--word1",
        &format!("@1={}", fxword1(FX_1, 'D')),
        "--keys",
        &fxkey(FX_4, 'E', 0, 1),
        &fxkey(FX_1, 'D', 1, 1),
    ]);
    a.extend(roles(&["alice=creator:E,D", "bob=heir:D"]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    let o = run_create(&a, &fx_stdin(FX_4));
    exit(&o, 1);
    stderr_is(
        &o,
        &["mr: A new root cannot back seats @1: they come from your old root's words. Giving @0 a new root would leave you two root plates to guard, each backing part of the set. Give @0 an ordinary seed with its own plate, or replace every seat your old root made (@0 and @1) to have one new root back them all".to_owned()],
    );
    no_root_prompt(&o);
}

#[test]
fn fj2_at22_cosigner_seed_replacement() {
    // TRACE: RB, `--seat-map B,E,D --replace @1 --word1 @1=E1 --keys
    // @0=FX5.B0r0 @1=E1r1 @2=D2r0 --role alice=creator:B --role
    // carol=cosigner:E --role dan=cosigner:D`, stdin `root_with_letters("F")`:
    // exit 1, stderr exactly `fj2_at22_privacy_replacement`'s text; nothing
    // read from stdin; no card made.
    let rb = rb();
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rb.value(),
        "--no-other-addenda",
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "B",
        "--seat-map",
        "B,E,D",
        "--replace",
        "@1",
        "--word1",
        &format!("@1={}", word1('E', 1)),
        "--keys",
        &fxkey(FX_5, 'B', 0, 0),
        &key('E', 1, 1),
        &key('D', 2, 0),
    ]);
    a.extend(roles(&[
        "alice=creator:B",
        "carol=cosigner:E",
        "dan=cosigner:D",
    ]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    let o = run_create(&a, &root_stdin(&root_with_letters("F")));
    exit(&o, 1);
    stderr_is(&o, &[AT22_EMPTY_AT0.to_owned()]);
    no_root_prompt(&o);
}

#[test]
fn fj2_newroot_carry_over_runs() {
    // TRACE (with edit E400): RB, a carry-over successor with a new root for
    // every root-made seat, stdin `root_with_letters("E")`: exit 0; AT77's
    // seed-replacement form for @0; AT26; the T8 line names `mr child --check
    // --network testnet MR1_CARD`, which, run with that root, exits 0; the
    // T20 `verify` line ends with `--card <RB's strings>` inside its backtick
    // pair; that line filled (the E words `mr child` prints, <its E0r1> and
    // carol's and dan's mk1 plates as RB's kit sheet mints them): exit 0.
    let rb = rb();
    let e = root_with_letters("E");
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rb.value(),
        "--no-other-addenda",
        "--root",
        "-",
        "--root-first-card",
        "--root-letters",
        "B",
        "--seat-map",
        "E,C,D",
        "--replace",
        "@0",
        "--word1",
        &format!("@0={}", wword1(&e, 'E')),
        "--keys",
        &format!("@0={}", wrec(&e, 'E', 0, 1)),
        &key('C', 1, 0),
        &key('D', 2, 0),
    ]);
    a.extend(roles(&[
        "alice=creator:E",
        "carol=cosigner:C",
        "dan=cosigner:D",
    ]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    let m = create_in(&a, &root_stdin(&e));
    has_line(
        &m.stdout,
        "seat @0: letter E replaces B, round 1: a new seed (seed replacement)",
    );
    has_line(
        &m.stdout,
        "root 1: you attested this is its first card on testnet",
    );
    let close = checklist_of(&m.stdout);
    // T8, run with the root.
    let t8 = one_line_starting(
        &close,
        "on the offline computer, with root 1 read from its plate",
    );
    holds(&t8, "`mr child --check --network testnet MR1_CARD`");
    let check = fill(
        &span_args(&t8, "mr child --check"),
        &[("MR1_CARD", m.strings.clone())],
    );
    let o = crate::m13a_common::run_with_stdin(&check, &root_stdin(&e));
    exit(&o, 0);
    // T20, its `verify` command ending with <chain cards>.
    let t20 = one_line_starting(&close, "after `create`, export each seat's key again now");
    holds(
        &t20,
        &format!(
            "--keys \"KEY_1\" \"KEY_2\" --card {}`, MR1_CARD being",
            printed_value(&rb)
        ),
    );
    let o = crate::m13a_common::run_with_stdin(
        &s(&["child", "--network", "testnet", "--letters", "E"]),
        &root_stdin(&e),
    );
    exit(&o, 0);
    let e_words = child_of_words(&e, 'E').words_text().to_string();
    has_line(&err(&o), &e_words);
    // Carol's and dan's mk1 plates as RB's kit sheet mints them.
    let plates = vec![rb.plate(1), rb.plate(2)];
    let verify = fill(
        &span_args(&t20, "mr verify MR1_CARD"),
        &[
            ("MR1_CARD", m.strings.clone()),
            ("SEEDS_YOU_HOLD", vec![e_words]),
            ("KEY_1", vec![wrec(&e, 'E', 0, 1)]),
            ("KEY_2", plates),
        ],
    );
    let o = run(&verify);
    exit(&o, 0);
}
````

#### Edit R402: `crates/mr-cli/tests/fj2_t21.rs` (append)

````rust

/// TRACE's AT29 line for RRm's seat @1 (letter D) at `path`, as spec §5e
/// *AT29* writes it, `testnet` filled (rows `fj2_t21_at29_text`,
/// `fj2_t21_at29_privacy_replacement`).
fn at29_d(path: &str) -> String {
    format!(
        "seat @1 (letter D) is root-made and on no signer of yours: get its key at {path} in one of two ways: take the root plate out, run `mr child --network testnet --letters D`, load the words on a signer at this sitting with no passphrase, export the key, and wipe that signer; or ask its holder to export it from their own plate"
    )
}

#[test]
fn fj2_t21_at29_text() {
    // TRACE: RRm without `--keys`: exit 1; stderr, in order: the `--room`
    // line, AT76 for @0 and @1, then exactly AT29 for @1, then today's no-key
    // refusal; no AT29 for @0.
    let rn = rn();
    let a = drop_flag(rrm_args(&rn, &[]), "--keys", 2);
    let o = run_create(&a, "");
    exit(&o, 1);
    let at76_1 = "seat @1 (letter D): export its key at m/270028'/1'/33'";
    let at29 = at29_d("m/270028'/1'/33'");
    let no_key = "mr: create needs a key for every seat: --keys @<i>=<mk1 plate or [fingerprint/path]xpub record> …, in card seats, each the xpub its seat's signer exports at the seat's path: @0 at m/270028'/1'/32', @1 at m/270028'/1'/33'; `mr` never generates a seed";
    in_order(
        &err(&o),
        &[
            "`--room` on `--supersedes` makes a room successor (a full move): every seat gets a new round and every funded member is swept; drop `--room` and `--shapes` to replace only the `--replace` seats".to_owned(),
            "seat @0 (letter B): export its key at m/270028'/1'/32'".to_owned(),
            at76_1.to_owned(),
            at29.clone(),
            no_key.to_owned(),
        ],
    );
    assert_eq!(line_after(&err(&o), at76_1), at29);
    assert_eq!(line_after(&err(&o), &at29), no_key);
    lacks(&err(&o), "seat @0 (letter B) is root-made");
}

#[test]
fn fj2_t21_at29_runs() {
    // TRACE (run what you print): `mr child --network testnet --letters D`,
    // stdin FX1: exit 0, D's words on stderr's seed-print channel; their key
    // at m/270028'/1'/33' equals FX1.D1r1, and RRm given it runs (exit 0).
    let rn = rn();
    let o = run_create(&drop_flag(rrm_args(&rn, &[]), "--keys", 2), "");
    exit(&o, 1);
    let line = line_after(
        &err(&o),
        "seat @1 (letter D): export its key at m/270028'/1'/33'",
    );
    let cmd = span_args(&line, "mr child ");
    assert_eq!(cmd, s(&["child", "--network", "testnet", "--letters", "D"]));
    let o = crate::m13a_common::run_with_stdin(&cmd, &fx_stdin(FX_1));
    exit(&o, 0);
    let d = fx(FX_1, 'D');
    has_line(&err(&o), &d.words_text());
    lacks(&out(&o), &d.words_text());
    let k = record_of(&d, "m/270028'/1'/33'", NET);
    assert_eq!(k, fxrec(FX_1, 'D', 1, 1));
    let mut a = drop_flag(rrm_args(&rn, &[]), "--keys", 2);
    a.extend([
        "--keys".to_owned(),
        fxkey(FX_1, 'B', 0, 1),
        format!("@1={k}"),
    ]);
    create_in(&a, "");
}

#[test]
fn fj2_t21_at29_privacy_replacement() {
    // TRACE: RRm's command with `--replace @1 --word1 @1=FX1.D1` added and
    // without `--keys`: exit 1; stderr's line right after AT76's line for
    // seat @1 is exactly AT29 for @1 with that AT76 line's path; no AT29 for
    // @0; its printed command runs as `fj2_t21_at29_runs`.
    let rn = rn();
    let w = format!("@1={}", fxword1(FX_1, 'D'));
    let a = drop_flag(
        rrm_args(&rn, &["--replace", "@1", "--word1", &w]),
        "--keys",
        2,
    );
    let o = run_create(&a, "");
    exit(&o, 1);
    let at76 = one_line_starting(&stderr_lines(&o), "seat @1 (letter D): export its key at ");
    let path = at76
        .strip_prefix("seat @1 (letter D): export its key at ")
        .expect("AT76's path")
        .to_owned();
    let at29 = line_after(&err(&o), &at76);
    assert_eq!(at29, at29_d(&path));
    lacks(&err(&o), "seat @0 (letter B) is root-made");
    let cmd = span_args(&at29, "mr child ");
    let o = crate::m13a_common::run_with_stdin(&cmd, &fx_stdin(FX_1));
    exit(&o, 0);
    let d = fx(FX_1, 'D');
    has_line(&err(&o), &d.words_text());
    lacks(&out(&o), &d.words_text());
    let k = record_of(&d, &path, NET);
    assert_eq!(k, fxrec(FX_1, 'D', 1, 1));
    let mut a = drop_flag(
        rrm_args(&rn, &["--replace", "@1", "--word1", &w]),
        "--keys",
        2,
    );
    a.extend([
        "--keys".to_owned(),
        fxkey(FX_1, 'B', 0, 1),
        format!("@1={k}"),
    ]);
    create_in(&a, "");
}
````

#### Edit R403: `crates/mr-cli/tests/fj2_seats.rs` (append)

````rust

#[test]
fn fj2_heir_check_new_root_successor() {
    // TRACE: RBR (gina=heir:F at @3, a new root's child whose words RBR
    // prints): exit 0; its closing checklist holds, after the words prefix
    // and followed by the heir-plate re-run branch, exactly today's heir plate
    // check with `--card <RB's strings>`, and stdout holds that line once
    // (none after AT14); (run what you print) with MR1_CARD RBR's strings,
    // GINA_PLATES FX4.F's ms1 plate and GINA_BAG_MK1_PLATE_1,
    // GINA_BAG_MK1_PLATE_2 and so on the plates RBR's kit sheet lists for
    // gina's kit, one quoted value each (J2-PLAN-OPEN Q2 = B): exit 0.
    let rb = rb();
    let rbr = rbr(&rb);
    let line = format!(
        "before sealing gina's bag: `mr verify MR1_CARD --network testnet --set-id {} --seeds \"GINA_PLATES\" --keys \"GINA_BAG_MK1_PLATE_1\" \"GINA_BAG_MK1_PLATE_2\" --card {}`, GINA_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and GINA_BAG_MK1_PLATE_1, GINA_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each",
        rbr.set_id,
        printed_value(&rb)
    );
    let close = checklist_of(&rbr.stdout);
    let at = close
        .iter()
        .position(|l| *l == line)
        .unwrap_or_else(|| panic!("no {line:?} in:\n{}", close.join("\n")));
    assert_eq!(
        close[at - 1],
        "on the offline computer, in the shell you started with history off (bash or zsh: `unset HISTFILE` first; fish: `fish --private`), never on your everyday computer: this line types seeds' words"
    );
    assert_eq!(
        close[at + 1],
        "if `create`'s print for kit gina is gone, or this check fails: keep the paper root and destroy nothing yet; see \"When a day-0 check fails\" in `mr --help`"
    );
    assert_eq!(
        rbr.stdout.matches("before sealing gina's bag:").count(),
        1,
        "{}",
        rbr.stdout
    );
    // Gina's kit's plates, as RBR's kit sheet lists them: RBR's seats @0,
    // @1, @2, and (a kit new to this set) RB's seats @0, @1, @2 at round 0.
    let kit = rbr.kit("gina");
    assert!(
        kit.contains(&"  mk1 plates: seats @0, @1, @2".to_owned()),
        "{}",
        kit.join("\n")
    );
    assert!(
        kit.contains(&"  if this kit is new to this set: mk1 plates: seat @0 (letter B, round 0), seat @1 (letter C, round 0), seat @2 (letter D, round 0)".to_owned()),
        "{}",
        kit.join("\n")
    );
    let mut plates: Vec<String> = (0..3).map(|i| rbr.plate(i)).collect();
    for (i, r) in [
        (0u8, fxrec(FX_5, 'B', 0, 0)),
        (1, rec('C', 1, 0)),
        (2, rec('D', 2, 0)),
    ] {
        let l = line_with_prefix(
            &rbr,
            &format!("if new to this set, mk1 plate for seat @{i} "),
        );
        plates.push(plate_of(&mk_cmd_of(&l).replace("XPUB", &xpub_of(&r))));
    }
    let plate = ms1(&fx(FX_4, 'F'));
    has_line(
        &rbr.stderr,
        &format!("kit gina, ms1 plate of F: engrave this ms1 string: {plate}"),
    );
    let verify = fill(
        &span_args(&line, "mr verify MR1_CARD"),
        &[
            ("MR1_CARD", rbr.strings.clone()),
            ("GINA_PLATES", vec![plate]),
            ("GINA_BAG_MK1_PLATE_1", plates[..1].to_vec()),
            ("GINA_BAG_MK1_PLATE_2", plates[1..].to_vec()),
        ],
    );
    let o = run(&verify);
    exit(&o, 0);
}
````

#### Edit E400: `design/TRACE_mr_v0_1.md` (replace)

````
| §5e | L21746 | "A `--supersedes` run given `--root -` is the first card of each root it is given" | RB, a carry-over successor with a new root for every root-made seat: `--supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map E,C,D --replace @0 --word1 @0=<E1 of root_with_letters("E")> --keys @0=<its E0r1> @1=C1r0 @2=D2r0 --role alice=creator:E --role carol=cosigner:C --role dan=cosigner:D`, stdin `root_with_letters("E")`: exit 0; AT77's seed-replacement form for @0; AT26; the run's T8 line names `mr child --check --network testnet MR1_CARD`; `mr child --check --network testnet <its strings>` with that root: exit 0; (produced by §5e *It is that root's first card*, `verify` lines with <chain cards>) its T20 `verify` line ends with `--card <RB's strings>` inside its backtick pair; (run what you print) that line filled (MR1_CARD its strings, `--seeds` the E words `mr child` prints for `root_with_letters("E")`, `--keys` <its E0r1> and carol's and dan's RB plates, C1r0 and D2r0): exit 0 | O | FJ2 | fj2_newroot_carry_over_runs | |
````

````
| §5e | L21746 | "A `--supersedes` run given `--root -` is the first card of each root it is given" | RB, a carry-over successor with a new root for every root-made seat: `mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map E,C,D --replace @0 --word1 @0=<E1 of root_with_letters("E")> --keys @0=<its E0r1> @1=C1r0 @2=D2r0 --role alice=creator:E --role carol=cosigner:C --role dan=cosigner:D --no-other-cards-on-these-paths` and the tip, stdin `root_with_letters("E")`: exit 0; AT77's seed-replacement form for @0; AT26; the run's T8 line names `mr child --check --network testnet MR1_CARD`; `mr child --check --network testnet <its strings>` with that root: exit 0; (produced by §5e *It is that root's first card*, `verify` lines with <chain cards>) its T20 `verify` line ends with `--card <RB's strings>` inside its backtick pair; (run what you print) that line filled (MR1_CARD its strings, `--seeds` the E words `mr child` prints for `root_with_letters("E")`, `--keys` <its E0r1> and carol's and dan's mk1 plates as RB's kit sheet mints them, its lines "kit mk1 plate for seat @1:" and "kit mk1 plate for seat @2:", the plates of C1r0 and D2r0): exit 0 | O | FJ2 | fj2_newroot_carry_over_runs | |
````

### 8.6 Step 1's edits from section K: the move check, the heir check, AT32, `mr child`

#### Step 1 (RED), section K: the move check T21, the heir plate check, AT32, `mr child` (R500 to R503)

Section K's RED blocks: 14 TRACE rows and one rewritten fold I row, all
homed at step K (step 6). Every expected text is a literal copied from
its TRACE row (or, where the row writes "…" or names a spec text, the
spec's literal), filled from the fixtures; none is built by calling
`mr_codec::chain_text`, `mr_codec::error` or `kits`.

- **R500** appends section K's helpers to `fj2_common/mod.rs` (each with a
  `///` line naming its rows): `backticked`, `line_beginning`,
  `line_before`, `line_after_prefix` (named so: `fj1_common::line_after`
  exists and takes a text), `at28_text`, `ENGRAVE_ADDENDUM`,
  `ENGRAVE_SUCCESSOR`, `AT28_HEAD`, `at28_command`, `mr_with`,
  `rehearsal_text`, `REHEARSAL_HEAD`, `rehearsal_command`,
  `heir_check_text`, `heir_check_command`, `plate_minted`, `fx_index`,
  `PROCEDURE_END`, `CHECK_NOW`, `T23`. A printed command's CAPITALS are
  filled with `fj1_common::fill` (one argument per value).
- **R501** appends ten rows to `fj2_t21.rs`: `fj2_t21_at28_addendum`,
  `fj2_t21_at28_addendum_runs`, `fj2_t21_at28_successor_runs`,
  `fj2_t21_at28_privacy_only`, `fj2_child_at27_successor`,
  `fj2_child_at27_addendum`, `fj2_child_at20_text`,
  `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`,
  `fj2_t21_unused_root_plate`.
- **R502** appends four rows to `fj2_seats.rs`: `fj2_at32_last_line`,
  `fj2_heir_check_successor`, `fj2_heir_check_addendum` (its privacy half
  as FOLLOWUPS `mr-fold-j2-build` **r3 I3**'s fix text gives it: S's own
  `--replace @2` kept, `--word1 @2=F1`, `@2=F2r1` inside its `--keys`,
  `--role carol=heir:F`), `fj2_heir_check_room_successor_added_seat`.
- **R503** rewrites `fi_mr_child_letter_outside_mask_usage`
  (`fi3_root_child.rs`, Build impact (19)) to pin AT20's whole text as a
  stderr line, literally.

**Row table (§4.3) additions for the lead.** `fi_mr_child_letter_outside_mask_usage`
(`fi3_root_child.rs`, home K) must be in the row table, or the RED and
A/N checkers count it as an other failing test.

**No E block.** No TRACE row text had to change: every row of this section
was written as TRACE says and measured (K-green.md, *Machine checks*).
Readings the rows leave open are stated in K-green.md, *Author choices*.

**Measured at RED** (`aec6b2a7` + R500 to R503 alone, in
`/scratch/code/shibboleth/mr-j2-sec-K`): `cargo fmt --check` exit 0,
`cargo clippy --locked --all-targets -- -D warnings` exit 0, `cargo
nextest run --locked --no-fail-fast`: `3969 tests run: 3952 passed, 17
failed, 34 skipped`; the 17 are the 15 rows above, each failing at its
first J2 leg (no AT28, AT32, heir line, AT27 or AT20 yet), and the two
failures of the starting commit (`fj2_flag_root_letters_values`, home A;
`fj2_root_letters_no_seat`, home K).

#### Edit R500: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

````rust

// ---- section K's helpers (plan step 1, section K) --------------------------

/// The text between the backtick that opens the first span of `line`
/// beginning `prefix` and the next backtick (rows `fj2_t21_*`,
/// `fj2_child_*`, `fj2_heir_check_*`).
pub fn backticked(line: &str, prefix: &str) -> String {
    let open = format!("`{prefix}");
    let at = line
        .find(&open)
        .unwrap_or_else(|| panic!("no `{prefix}… in:\n{line}"))
        + 1;
    let end = at + line[at..].find('`').expect("a closed span");
    line[at..end].to_owned()
}

/// The stdout line of `m` that begins `prefix` (the first such line; rows
/// `fj2_t21_*`, `fj2_child_at27_addendum`, `fj2_heir_check_*`).
pub fn line_beginning(m: &Made, prefix: &str) -> String {
    m.lines()
        .into_iter()
        .find(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line beginning {prefix:?} in:\n{}", m.stdout))
}

/// The stdout line of `m` right before the first line beginning `prefix`
/// (rows `fj2_t21_at28_*`, `fj2_t21_two_roots`, `fj2_t21_unused_root_plate`,
/// `fj2_at22_privacy_replacement_runs`, `fj2_at21_option1_runs`).
pub fn line_before(m: &Made, prefix: &str) -> String {
    let ls = m.lines();
    let at = ls
        .iter()
        .position(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line beginning {prefix:?} in:\n{}", m.stdout));
    assert!(at > 0, "a line before {prefix:?}");
    ls[at - 1].clone()
}

/// The stdout line of `m` right after the first line beginning `prefix`
/// (rows `fj2_heir_check_*`).
pub fn line_after_prefix(m: &Made, prefix: &str) -> String {
    let ls = m.lines();
    let at = ls
        .iter()
        .position(|l| l.starts_with(prefix))
        .unwrap_or_else(|| panic!("no line beginning {prefix:?} in:\n{}", m.stdout));
    ls.get(at + 1).cloned().unwrap_or_default()
}

/// AT28 as TRACE `fj2_t21_at28_addendum` writes it (spec §5e *The move
/// check T21 on a later card*): `letters` its "any of letters B and D" (or
/// "letter B", …), `new` the new card (its strings bare, joined by one
/// space) and `chain` the `--card …` flags after them, as the row gives
/// them.
pub fn at28_text(letters: &str, new: &Made, chain: &str) -> String {
    format!(
        "before you engrave this card or deposit anything: with each root plate of this set that made {letters} out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} {chain}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        new.strings.join(" ")
    )
}

/// The line "1. Engrave this addendum …" opens with (spec §5d *The order of
/// an addition*; rows `fj2_t21_at28_addendum`, `fj2_at21_option1_runs`).
pub const ENGRAVE_ADDENDUM: &str = "1. Engrave this addendum ";

/// The line "1. Engrave this successor …" opens with (spec §5d *The order
/// of a successor*; rows `fj2_t21_at28_successor_runs`,
/// `fj2_t21_at28_privacy_only`, `fj2_t21_two_roots`,
/// `fj2_t21_unused_root_plate`, `fj2_at22_privacy_replacement_runs`).
pub const ENGRAVE_SUCCESSOR: &str = "1. Engrave this successor";

/// A line AT28 opens with (TRACE: "no line beginning \"before you engrave
/// this card\""; row `fj2_t21_at28_successor_runs`).
pub const AT28_HEAD: &str = "before you engrave this card";

/// The command of `m`'s AT28 (the span `mr child …` of its stdout line
/// beginning [`AT28_HEAD`]), split by `fj1_common::shell_words`, `mr`
/// left out: run what you print (rows `fj2_t21_*`, `fj2_child_at27_addendum`).
pub fn at28_command(m: &Made) -> Vec<String> {
    let line = line_beginning(m, AT28_HEAD);
    let mut w = crate::fj1_common::shell_words(&backticked(&line, "mr child"));
    assert_eq!(w.remove(0), "mr", "{line}");
    w
}

/// Runs `mr <args>` with `stdin` (a root's words, [`fx_stdin`]; rows
/// `fj2_t21_*`, `fj2_child_*`).
pub fn mr_with(args: &[String], stdin: &str) -> Output {
    run_with_stdin(args, stdin)
}

/// The successor's root rehearsal line (spec §5e *The successor's root
/// rehearsal line*; TRACE `fj2_t21_rehearsal_line_successor`'s form, its
/// "…" the spec's text): `letters` its "any of letters B and D" (or
/// "letter B"); the procedure pointer and the wipe line as §5c prints them
/// (literals). Rows `fj2_t21_at28_privacy_only`,
/// `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`,
/// `fj2_t21_unused_root_plate`.
pub fn rehearsal_text(letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made {letters} (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see \"Rehearsing the root\" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down"
    )
}

/// The head every successor rehearsal line opens with (TRACE: "none of
/// this form"; rows `fj2_t21_at28_privacy_only`,
/// `fj2_t21_rehearsal_line_successor`).
pub const REHEARSAL_HEAD: &str = "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate";

/// The command of a rehearsal line `line` (its span `mr child …`), split,
/// `mr` left out, MR1_CARD filled with `card`'s strings, one argument each
/// (rows `fj2_t21_at28_privacy_only`, `fj2_t21_rehearsal_line_successor`,
/// `fj2_t21_two_roots`, `fj2_t21_unused_root_plate`).
pub fn rehearsal_command(line: &str, card: &Made) -> Vec<String> {
    let mut w = crate::fj1_common::shell_words(&backticked(line, "mr child"));
    assert_eq!(w.remove(0), "mr", "{line}");
    crate::fj1_common::fill(&w, &[("MR1_CARD", card.strings.clone())])
}

/// The heir plate check on a later card as TRACE writes it (spec §5e
/// *The heir plate check on a later card*, J2-PLAN-OPEN Q2 = B and the S1
/// fold's `--seeds \"<NAME>_PLATES\"`): heir `name`, its capitals `up`, the new card's set id `set_id` and its
/// `--card …` flags `chain` (rows `fj2_heir_check_*`).
pub fn heir_check_text(name: &str, up: &str, set_id: &str, chain: &str) -> String {
    format!(
        "before sealing {name}'s bag: `mr verify MR1_CARD --network testnet --set-id {set_id} --seeds \"{up}_PLATES\" --keys \"{up}_BAG_MK1_PLATE_1\" \"{up}_BAG_MK1_PLATE_2\" {chain}`, {up}_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and {up}_BAG_MK1_PLATE_1, {up}_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each"
    )
}

/// The heir plate check's command (the span `mr verify …` of `line`),
/// split, `mr` left out, its CAPITALS filled by `subs`
/// (`fj1_common::fill`; rows `fj2_heir_check_*`).
pub fn heir_check_command(line: &str, subs: &[(&str, Vec<String>)]) -> Vec<String> {
    let mut w = crate::fj1_common::shell_words(&backticked(line, "mr verify"));
    assert_eq!(w.remove(0), "mr", "{line}");
    crate::fj1_common::fill(&w, subs)
}

/// The mk1 plate the `mk encode …` command of `m`'s stdout line beginning
/// `prefix` mints, its `XPUB` (a plate the run cannot mint) filled with
/// `record`'s xpub (rows `fj2_heir_check_*`: a bag's plates as the kit
/// sheet lists them).
pub fn plate_minted(m: &Made, prefix: &str, record: Option<&str>) -> String {
    let line = line_beginning(m, prefix);
    let cmd = backticked(&line, "mk encode");
    let cmd = match record {
        Some(r) => cmd.replace(
            "--xpub XPUB",
            &format!("--xpub {}", crate::fj1_common::xpub_of(r)),
        ),
        None => cmd,
    };
    crate::fj1_common::plate_of(&cmd)
}

/// The BIP-85 index of root `r`'s child `l` on testnet, no passphrase (the
/// `<i>` of "child of this root at index <i>"; rows
/// `fj2_t21_at28_addendum_runs`).
pub fn fx_index(r: &FixtureRoot, l: char) -> u32 {
    let e = mr_codec::root::read_root(1, r.words).expect("a fixture root");
    let x = mr_codec::root::root_master(&e, "").expect("root master");
    mr_codec::bip85::chain(&x, mr_codec::root::coin(NET), r.mask)
        .expect("its chain")
        .iter()
        .find(|k| k.letter == l as u8 - b'A')
        .expect("a mask letter")
        .index
}

/// The procedure-end wipe clause (spec §5c *Root mode*; literal; row
/// `fj2_child_at27_successor`).
pub const PROCEDURE_END: &str = "do not wipe the offline computer in the middle of a procedure: at a first card's sitting it is wiped once, at its end, after the closing checklist; see \"The offline computer\" in `mr --help` says when each other procedure ends";

/// What a `--check` run adds (spec §5c *Root mode*; literal; row
/// `fj2_child_at27_successor`).
pub const CHECK_NOW: &str = "after this check on its own (the yearly rehearsal): now: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down";

/// T23 (spec §5c), which `mr child`'s no-seat-matched refusal ends with
/// (rows `fj2_child_at27_successor`, `fj2_t21_unused_root_plate`).
pub const T23: &str = "if this root was made with a passphrase, run again and type it; a mistyped one gives these same letters with other keys";
````

#### Edit R501: `crates/mr-cli/tests/fj2_t21.rs` (append)

````rust

#[test]
fn fj2_t21_at28_addendum() {
    // TRACE: RA: exit 0; its stdout's line right before "1. Engrave this
    // addendum …" is exactly AT28 with "any of letters B and D" and
    // `<RA's strings> --card <RN's strings>`.
    let rn = rn();
    let ra = ra(&rn);
    assert_eq!(
        line_before(&ra, ENGRAVE_ADDENDUM),
        at28_text(
            "any of letters B and D",
            &ra,
            &format!("--card {}", printed_value(&rn))
        )
    );
}

#[test]
fn fj2_t21_at28_addendum_runs() {
    // TRACE: RA's AT28 command, stdin FX1: exit 0, stdout holds both seat
    // lines (seat @1, unused by RA's shape, takes RN's fingerprint) and
    // "letter B: matched", "letter D: matched".
    let rn = rn();
    let ra = ra(&rn);
    let o = mr_with(&at28_command(&ra), &fx_stdin(FX_1));
    exit(&o, 0);
    let t = out(&o);
    has_line(
        &t,
        &format!(
            "seat @0 letter B: child of this root at index {}: matches",
            fx_index(FX_1, 'B')
        ),
    );
    has_line(
        &t,
        &format!(
            "seat @1 letter D: child of this root at index {}: matches",
            fx_index(FX_1, 'D')
        ),
    );
    has_line(&t, "letter B: matched");
    has_line(&t, "letter D: matched");
}

#[test]
fn fj2_t21_at28_successor_runs() {
    // TRACE: RS: AT28 with "letter B" (D's seat is seed-replaced), `<RS's
    // strings> --card <RN's strings>`, before "1. Engrave this successor …";
    // run with FX1: exit 0, "letter B: matched", "letter D: replaced on this
    // card". RRm: AT28 with "any of letters B and D"; run: exit 0. RBR, J1's
    // A and J1's S: no line beginning "before you engrave this card".
    let rn = rn();
    let chain = format!("--card {}", printed_value(&rn));
    let rs = rs(&rn);
    assert_eq!(
        line_before(&rs, ENGRAVE_SUCCESSOR),
        at28_text("letter B", &rs, &chain)
    );
    let o = mr_with(&at28_command(&rs), &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter B: matched");
    has_line(&out(&o), "letter D: replaced on this card");
    let rrm = rrm(&rn);
    assert_eq!(
        line_before(&rrm, ENGRAVE_SUCCESSOR),
        at28_text("any of letters B and D", &rrm, &chain)
    );
    let o = mr_with(&at28_command(&rrm), &fx_stdin(FX_1));
    exit(&o, 0);
    let rb = rb();
    let n = n();
    for (name, m) in [("RBR", rbr(&rb)), ("A", a(&n)), ("S", s_(&n))] {
        assert!(
            !m.lines().iter().any(|l| l.starts_with(AT28_HEAD)),
            "{name}: no AT28:\n{}",
            m.stdout
        );
    }
}

#[test]
fn fj2_t21_at28_privacy_only() {
    // TRACE: RSp: exit 0; AT77's privacy lines for @0 and @1; right before
    // "1. Engrave this successor …", AT28 with "any of letters B and D" and
    // `<RSp's strings> --card <RN's strings>`; that command, stdin FX1: exit
    // 0, "letter B: matched", "letter D: matched"; Alice's kit notes end with
    // the rehearsal line ("… any of letters B and D ("), Bob's has none;
    // run with MR1_CARD = RSp's strings, stdin FX1: exit 0.
    let rn = rn();
    let rsp = rsp(&rn);
    has_line(
        &rsp.stdout,
        "seat @0: letter B kept, round 1: a new key from the same seed (privacy replacement)",
    );
    has_line(
        &rsp.stdout,
        "seat @1: letter D kept, round 1: a new key from the same seed (privacy replacement)",
    );
    assert_eq!(
        line_before(&rsp, ENGRAVE_SUCCESSOR),
        at28_text(
            "any of letters B and D",
            &rsp,
            &format!("--card {}", printed_value(&rn))
        )
    );
    let o = mr_with(&at28_command(&rsp), &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter B: matched");
    has_line(&out(&o), "letter D: matched");
    let notes = rsp.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters B and D (",
    );
    assert_eq!(last, rehearsal_text("any of letters B and D"));
    assert!(
        !rsp.notes("bob")
            .iter()
            .any(|l| l.starts_with(REHEARSAL_HEAD)),
        "Bob's kit has no rehearsal line:\n{}",
        rsp.stdout
    );
    let o = mr_with(&rehearsal_command(&last, &rsp), &fx_stdin(FX_1));
    exit(&o, 0);
}

#[test]
fn fj2_child_at27_successor() {
    // TRACE: `mr child --check --network testnet <RS's strings>`, stdin FX1:
    // exit 0, "letter D: replaced on this card", no "letter D is on no seat
    // of this card"; the same on RBR, stdin FX5: exit 1, "letter B: replaced
    // on this card", no T23, no other line after it but the procedure-end
    // wipe clause and the check-now line.
    let rn = rn();
    let rs = rs(&rn);
    let mut a = s(&["child", "--check", "--network", "testnet"]);
    a.extend(rs.strings.iter().cloned());
    let o = mr_with(&a, &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter D: replaced on this card");
    lacks(&all(&o), "letter D is on no seat of this card");
    let rb = rb();
    let rbr = rbr(&rb);
    let mut a = s(&["child", "--check", "--network", "testnet"]);
    a.extend(rbr.strings.iter().cloned());
    let o = mr_with(&a, &fx_stdin(FX_5));
    exit(&o, 1);
    let so = lines(&out(&o));
    assert_eq!(
        so.last().map(String::as_str),
        Some("letter B: replaced on this card"),
        "stdout ends with AT27:\n{}",
        all(&o)
    );
    lacks(&all(&o), T23);
    let se = stderr_lines(&o);
    assert!(
        !se.iter().any(|l| l.starts_with("mr: ")),
        "no refusal line:\n{}",
        all(&o)
    );
    assert_eq!(
        se[se.len().saturating_sub(2)..].to_vec(),
        vec![PROCEDURE_END.to_owned(), CHECK_NOW.to_owned()],
        "stderr ends with the two clauses:\n{}",
        all(&o)
    );
}

#[test]
fn fj2_child_at27_addendum() {
    // TRACE: RSA's AT28 command `mr child --check --network testnet <RSA's
    // strings> --card <RS's strings> --card <RN's strings>`, stdin FX1: exit
    // 0, "letter B: matched", "letter D: replaced on this card", not "letter
    // D is on no seat of this card"; without the two `--card`: the same;
    // RA's AT28 command unchanged.
    let rn = rn();
    let rs = rs(&rn);
    let rsa = rsa(&rs, &rn);
    let cmd = at28_command(&rsa);
    let mut bare = s(&["child", "--check", "--network", "testnet"]);
    bare.extend(rsa.strings.iter().cloned());
    let mut want = bare.clone();
    want.extend([
        "--card".to_owned(),
        rs.value(),
        "--card".to_owned(),
        rn.value(),
    ]);
    assert_eq!(cmd, want, "RSA's AT28 command");
    for c in [cmd, bare] {
        let o = mr_with(&c, &fx_stdin(FX_1));
        exit(&o, 0);
        has_line(&out(&o), "letter B: matched");
        has_line(&out(&o), "letter D: replaced on this card");
        lacks(&all(&o), "letter D is on no seat of this card");
    }
    let ra = ra(&rn);
    let o = mr_with(&at28_command(&ra), &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter D: matched");
    lacks(&out(&o), "replaced on this card");
}

#[test]
fn fj2_child_at20_text() {
    // TRACE: `mr child --network testnet --letters C`, stdin FX1: exit 2,
    // before any passphrase prompt, stderr AT20 after "mr: ".
    let o = mr_with(
        &s(&["child", "--network", "testnet", "--letters", "C"]),
        &fx_stdin(FX_1),
    );
    exit(&o, 2);
    has_line(
        &err(&o),
        "mr: this root's mask does not list C: this root makes only letters B and D, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`",
    );
    lacks(
        &err(&o),
        "the root's passphrase (empty for none; not shown):",
    );
}

#[test]
fn fj2_t21_rehearsal_line_successor() {
    // TRACE: RS: Alice's kit notes (creator:B) end with the rehearsal line
    // ("letter B"); Bob's (heir:H) has none; RA's and RBR's kits have none
    // of this form (RBR prints today's first-card line for its root 1); run
    // with MR1_CARD = RS's strings, stdin FX1: exit 0.
    let rn = rn();
    let rs = rs(&rn);
    let notes = rs.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
    assert!(
        last.starts_with("rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 "),
        "{last}"
    );
    assert_eq!(last, rehearsal_text("letter B"));
    assert!(
        !rs.notes("bob")
            .iter()
            .any(|l| l.starts_with(REHEARSAL_HEAD)),
        "Bob's kit has no rehearsal line:\n{}",
        rs.stdout
    );
    let ra = ra(&rn);
    let rbr = rbr(&rb());
    for (name, m) in [("RA", &ra), ("RBR", &rbr)] {
        assert!(
            !m.lines()
                .iter()
                .any(|l| l.trim_start().starts_with(REHEARSAL_HEAD)),
            "{name}: no successor rehearsal line:\n{}",
            m.stdout
        );
    }
    assert!(
        rbr.notes("alice").iter().any(|l| l.starts_with(
            "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing root 1's plate (its ms1 string) at its prompt"
        )),
        "RBR: today's first-card line:\n{}",
        rbr.stdout
    );
    let o = mr_with(&rehearsal_command(&last, &rs), &fx_stdin(FX_1));
    exit(&o, 0);
}

#[test]
fn fj2_t21_two_roots() {
    // TRACE: RJS: AT28 with "any of letters C, D, E, F, G and H" and `<RJS's
    // strings> --card <RJ's strings>`; that command with FX3: exit 0, B
    // replaced, C, D, G, H matched; with FX4: exit 0, E, F matched; Alice's
    // notes end with the rehearsal line ("… any of letters C, D, E, F, G and
    // H ("); run with MR1_CARD RJS's strings, FX3 and FX4: each exit 0.
    let rj = rj();
    let rjs = rjs(&rj);
    let letters = "any of letters C, D, E, F, G and H";
    assert_eq!(
        line_before(&rjs, ENGRAVE_SUCCESSOR),
        at28_text(letters, &rjs, &format!("--card {}", printed_value(&rj)))
    );
    let cmd = at28_command(&rjs);
    let o = mr_with(&cmd, &fx_stdin(FX_3));
    exit(&o, 0);
    let t = out(&o);
    has_line(&t, "letter B: replaced on this card");
    for l in ["C", "D", "G", "H"] {
        has_line(&t, &format!("letter {l}: matched"));
    }
    let o = mr_with(&cmd, &fx_stdin(FX_4));
    exit(&o, 0);
    has_line(&out(&o), "letter E: matched");
    has_line(&out(&o), "letter F: matched");
    let notes = rjs.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters C, D, E, F, G and H (",
    );
    assert_eq!(last, rehearsal_text(letters));
    for r in [FX_3, FX_4] {
        let o = mr_with(&rehearsal_command(&last, &rjs), &fx_stdin(r));
        exit(&o, 0);
    }
}

#[test]
fn fj2_t21_unused_root_plate() {
    // TRACE: RJS2: AT28 with "any of letters B, C, D, G and H" (root 2's
    // plate not named) and `<RJS2's strings> --card <RJ's strings>`; with
    // FX3: exit 0, B, C, D, G, H matched; with FX4: exit 1, E and F replaced,
    // no line ending ": matched", no T23, no "is on no seat of this card";
    // Alice's notes end with the rehearsal line ("… any of letters B, C, D,
    // G and H ("); run with MR1_CARD RJS2's strings, FX3: exit 0.
    let rj = rj();
    let rjs2 = rjs2(&rj);
    let letters = "any of letters B, C, D, G and H";
    assert_eq!(
        line_before(&rjs2, ENGRAVE_SUCCESSOR),
        at28_text(letters, &rjs2, &format!("--card {}", printed_value(&rj)))
    );
    let cmd = at28_command(&rjs2);
    let o = mr_with(&cmd, &fx_stdin(FX_3));
    exit(&o, 0);
    for l in ["B", "C", "D", "G", "H"] {
        has_line(&out(&o), &format!("letter {l}: matched"));
    }
    let o = mr_with(&cmd, &fx_stdin(FX_4));
    exit(&o, 1);
    let t = out(&o);
    has_line(&t, "letter E: replaced on this card");
    has_line(&t, "letter F: replaced on this card");
    assert!(
        !t.lines().any(|l| l.ends_with(": matched")),
        "no letter matched:\n{t}"
    );
    lacks(&all(&o), T23);
    lacks(&all(&o), "is on no seat of this card");
    let notes = rjs2.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters B, C, D, G and H (",
    );
    assert_eq!(last, rehearsal_text(letters));
    let o = mr_with(&rehearsal_command(&last, &rjs2), &fx_stdin(FX_3));
    exit(&o, 0);
}
````

#### Edit R502: `crates/mr-cli/tests/fj2_seats.rs` (append)

````rust

#[test]
fn fj2_at32_last_line() {
    // TRACE: J1's A and RA: exit 0, the last line of stdout is exactly AT32;
    // J1's S: no such line.
    let at32 = "next: put this card in every kit; see `mr procedure adding-a-person-addendum`";
    let n = n();
    let rn = rn();
    for (name, m) in [("A", a(&n)), ("RA", ra(&rn))] {
        assert_eq!(
            m.lines().last().map(String::as_str),
            Some(at32),
            "{name}'s last line:\n{}",
            m.stdout
        );
    }
    let s1 = s_(&n);
    assert!(
        !s1.lines().iter().any(|l| l == at32),
        "S: no AT32:\n{}",
        s1.stdout
    );
}

#[test]
fn fj2_heir_check_successor() {
    // TRACE: RS: right after AT14, exactly the heir plate check for bob with
    // `--set-id <idRS>` and `--card <RN's strings>`; run with MR1_CARD RS's
    // strings, BOB_PLATES `<H ms1>`, BOB_BAG_MK1_PLATE_1 FX1.B's @0 plate of RN
    // (Bob's bag from RN, one plate) and BOB_BAG_MK1_PLATE_2 left out: exit 0.
    let rn = rn();
    let rs = rs(&rn);
    let at14 = format!("old set {}, replaced by {}", rn.set_id, rs.digest);
    let line = line_after_prefix(&rs, &at14);
    assert_eq!(
        line,
        heir_check_text(
            "bob",
            "BOB",
            &rs.set_id,
            &format!("--card {}", printed_value(&rn))
        )
    );
    let cmd = heir_check_command(
        &line,
        &[
            ("MR1_CARD", rs.strings.clone()),
            ("BOB_PLATES", vec![ms1(&seed('H', 1))]),
            ("BOB_BAG_MK1_PLATE_1", vec![rn.plate(0)]),
            ("BOB_BAG_MK1_PLATE_2", Vec::new()),
        ],
    );
    let o = run(&cmd);
    exit(&o, 0);
}

#[test]
fn fj2_heir_check_addendum() {
    // TRACE: J1's A with `--role dan=heir:G`: exit 0, the heir plate check
    // for dan (`--set-id <idA'>`, `--card <N's strings>`) right after the
    // order of an addition; run with DAN_PLATES G's ms1 plate and
    // DAN_BAG_MK1_PLATE_1, DAN_BAG_MK1_PLATE_2 and so on the plates that
    // addendum's kit sheet lists for dan's kit, one quoted value each
    // (J2-PLAN-OPEN Q2 = B): exit 0. J1's S with `--word1 @2=F1`, `@2=F2r1` and `--role
    // carol=heir:F` (S's `--replace @2` kept, a privacy replacement; FOLLOWUPS
    // `mr-fold-j2-build` r3 I3's fix text): exit 0, AT77's privacy form for
    // @2, no line beginning "before sealing".
    let n = n();
    let ad = create(&swap(a_args(&n, &[]), "dan=cosigner:G", "dan=heir:G"));
    let line = line_after_prefix(&ad, "3. Only then take addresses from this addendum");
    assert_eq!(
        line,
        heir_check_text(
            "dan",
            "DAN",
            &ad.set_id,
            &format!("--card {}", printed_value(&n))
        )
    );
    // Dan's kit sheet: no main mk1 plate; new to this set, seats @0, @1, @2.
    let kit = ad.kit("dan");
    assert!(kit.iter().any(|l| l == "  mk1 plates: none"), "{kit:?}");
    assert!(
        kit.iter().any(|l| l
            == "  if this kit is new to this set: mk1 plates: seat @0 (letter B, round 0), seat @1 (letter C, round 0), seat @2 (letter F, round 0)"),
        "{kit:?}"
    );
    let plates: Vec<String> = [('B', 0u8), ('C', 1), ('F', 2)]
        .iter()
        .map(|&(l, i)| {
            plate_minted(
                &ad,
                &format!("if new to this set, mk1 plate for seat @{i} (letter {l}, round 0):"),
                Some(&rec(l, i, 0)),
            )
        })
        .collect();
    let cmd = heir_check_command(
        &line,
        &[
            ("MR1_CARD", ad.strings.clone()),
            ("DAN_PLATES", vec![ms1(&seed('G', 3))]),
            ("DAN_BAG_MK1_PLATE_1", plates[..1].to_vec()),
            ("DAN_BAG_MK1_PLATE_2", plates[1..].to_vec()),
        ],
    );
    let o = run(&cmd);
    exit(&o, 0);
    let args = s_args(&n, &s(&["--no-other-addenda"]), "bob=heir:C", &[]);
    let args = swap(
        args,
        &format!("@2={}", word1('H', 2)),
        &format!("@2={}", word1('F', 2)),
    );
    let args = swap(args, &key('H', 2, 1), &key('F', 2, 1));
    let args = swap(args, "carol=cosigner:H", "carol=heir:F");
    let o = create_output(&args);
    exit(&o, 0);
    has_line(
        &out(&o),
        "seat @2: letter F kept, round 1: a new key from the same seed (privacy replacement)",
    );
    assert!(
        !out(&o).lines().any(|l| l.starts_with("before sealing")),
        "no heir plate check:\n{}",
        out(&o)
    );
}

#[test]
fn fj2_heir_check_room_successor_added_seat() {
    // TRACE: `fj2_at18_slots_runs`'s run of AN0's AT18 command with `--role
    // dan=heir:G` in place of `dan=cosigner:G`: exit 0; right after AT14,
    // exactly the heir plate check for dan (`--set-id <id>` the successor's,
    // `--card <N0's strings>`); run with MR1_CARD the successor's strings,
    // DAN_PLATES G's ms1 plate and DAN_BAG_MK1_PLATE_1, DAN_BAG_MK1_PLATE_2
    // and so on the plates the successor's kit sheet lists for dan's kit,
    // one quoted value each (J2-PLAN-OPEN Q2 = B): exit 0.
    let n0 = n0();
    let o = run_create(&an0_args(&n0, &[]), crate::fj1_common::DEVICE);
    exit(&o, 1);
    let line = stderr_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("Then run `mr create --supersedes"))
        .unwrap_or_else(|| panic!("AT18's line 4:\n{}", all(&o)));
    let mut cmd = shell_words(&backticked(&line, "mr create"));
    assert_eq!(cmd.remove(0), "mr", "{line}");
    let file = shapes(&[N_BLOCKS[0], N_BLOCKS[1], "wsh(multi(2,@0,@3))"]);
    let mut cmd = fill(
        &cmd,
        &[
            ("@3=KEY", vec![key('G', 3, 0)]),
            ("@3=WORD1", vec![format!("@3={}", word1('G', 3))]),
            ("<file>", vec![file]),
            ("…", Vec::new()),
        ],
    );
    cmd.extend(roles(&[
        "alice=creator:B",
        "bob=heir:C",
        "carol=cosigner:F",
        "dan=heir:G",
    ]));
    cmd.push("--keys".to_owned());
    cmd.extend([key('B', 0, 1), key('C', 1, 1), key('F', 2, 1)]);
    cmd.push("--hot-cold-seed".to_owned());
    assert_eq!(cmd[0], "create", "{line}");
    let succ = create_in(&cmd[1..], crate::fj1_common::DEVICE);
    let at14 = format!("old set {}, replaced by {}", n0.set_id, succ.digest);
    let heir = line_after_prefix(&succ, &at14);
    assert_eq!(
        heir,
        heir_check_text(
            "dan",
            "DAN",
            &succ.set_id,
            &format!("--card {}", printed_value(&n0))
        )
    );
    // Dan's kit sheet: the mk1 plates of seats @0, @1 and @2 (round 1), and,
    // new to this set, N0's at round 0.
    let kit = succ.kit("dan");
    assert!(
        kit.iter().any(|l| l == "  mk1 plates: seats @0, @1, @2"),
        "{kit:?}"
    );
    assert!(
        kit.iter().any(|l| l
            == "  if this kit is new to this set: mk1 plates: seat @0 (letter B, round 0), seat @1 (letter C, round 0), seat @2 (letter F, round 0)"),
        "{kit:?}"
    );
    let mut plates: Vec<String> = (0..3).map(|i| succ.plate(i)).collect();
    for (l, i) in [('B', 0u8), ('C', 1), ('F', 2)] {
        plates.push(plate_minted(
            &succ,
            &format!("if new to this set, mk1 plate for seat @{i} (letter {l}, round 0):"),
            Some(&rec(l, i, 0)),
        ));
    }
    let v = heir_check_command(
        &heir,
        &[
            ("MR1_CARD", succ.strings.clone()),
            ("DAN_PLATES", vec![ms1(&seed('G', 3))]),
            ("DAN_BAG_MK1_PLATE_1", plates[..1].to_vec()),
            ("DAN_BAG_MK1_PLATE_2", plates[1..].to_vec()),
        ],
    );
    let o = run(&v);
    exit(&o, 0);
}
````

#### Edit R503: `crates/mr-cli/tests/fi3_root_child.rs` (replace)

````rust
fn fi_mr_child_letter_outside_mask_usage() {
    for l in ["C", "A", "P"] {
        let o = child_run(
            &["--letters", &format!("B,{l}")],
            &root_stdin(FX1.words, ""),
        );
        code(&o, 2);
        let e = err(&o);
        assert!(
            e.contains(&format!("this root's mask does not list {l}")),
            "{e}"
        );
````

````rust
fn fi_mr_child_letter_outside_mask_usage() {
    // Spec §5e *`mr child --letters` outside the mask* (fold J slice J2,
    // AT20): the refusal gains its way out; its whole text, literally.
    for l in ["C", "A", "P"] {
        let o = child_run(
            &["--letters", &format!("B,{l}")],
            &root_stdin(FX1.words, ""),
        );
        code(&o, 2);
        let e = err(&o);
        assert!(
            e.lines().any(|x| x == format!("mr: this root's mask does not list {l}: this root makes only letters B and D, fixed in its words. For a new person, make an ordinary seed at a letter no card of this set uses (choose word 1 from that letter's words, and dice or pills for the rest), keep its ms1 plate, write it in the journal, and add it with `mr create --addendum-to`")),
            "{e}"
        );
````


#### Edit R504: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

J2-PLAN-OPEN Q3 = A: fixtures RHB and RHBR (FOLLOWUPS `mr-fold-j2-build`
(10) r1-open `@<h>`; row `fj2_t21_hot_seat_only_kept`).

````rust

// ---- J2-PLAN-OPEN Q3 = A: a successor whose only kept root-made seat is `@<h>`

/// RHB's arguments (J2-PLAN-OPEN Q3 = A): a `--root` first card whose hot
/// seat @0 is numbered below its parent B at @2 (root FX5 {B}); C at @1 an
/// ordinary seed given by its key; stdin [`fx_stdin`]`(&FX5)`.
pub fn rhb_args() -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--shapes",
        &shapes(&["wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))"]),
        "--root",
        "-",
        "--root-first-card",
        "--seat-map",
        "hot,C,B",
        "--hot-child",
        "B:24",
        "--hot",
        "@0",
        "--first-hot-child",
        "B",
        "--keys",
    ]);
    a.extend([key('C', 1, 0), fxkey(&FX5, 'B', 2, 0)]);
    a.extend(roles(&["alice=creator:B,C"]));
    a.push("--no-other-cards-on-these-paths".to_owned());
    a
}

/// Fixture RHB.
pub fn rhb() -> Made {
    create_in(&rhb_args(), &fx_stdin(&FX5))
}

/// RHBR's arguments: RHB's room successor that drops @2 (B, the hot seat's
/// parent `@<p>`), keeping the hot seat @0 and C at @1; no `--root`, B's
/// words given by `--seeds` for the hot child; stdin `fj1_common::DEVICE`.
pub fn rhbr_args(rhb: &Made) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &rhb.value(),
        "--no-other-addenda",
        "--room",
        "16",
        "--shapes",
        &shapes(&["wsh(or_d(pk(@1),and_v(v:pk(@0),older(52560))))"]),
        "--keys",
    ]);
    a.push(key('C', 1, 1));
    a.extend(roles(&["alice=creator:B,C"]));
    a.extend(s(&[
        "--hot-child",
        "B:24",
        "--seeds",
        &fxwords(&FX5, 'B'),
        "--root-letters",
        "B",
        "--no-other-cards-on-these-paths",
    ]));
    a
}
````

#### Edit R505: `crates/mr-cli/tests/fj2_t21.rs` (append)

J2-PLAN-OPEN Q3 = A: the row (home K).

````rust

#[test]
fn fj2_t21_hot_seat_only_kept() {
    // TRACE (J2-PLAN-OPEN Q3 = A): RHB: exit 0. RHBR, its room successor
    // that drops @2 (B, `@<p>`): exit 0; its output holds "seat @2 (letter
    // B): dropped by this card"; stdout holds no line beginning "before you
    // engrave this card" and no line beginning "rehearse yearly, on the
    // offline computer: `mr child --check --network testnet MR1_CARD`,
    // typing in turn".
    let rhb = rhb();
    let o = run_create(&rhbr_args(&rhb), crate::fj1_common::DEVICE);
    exit(&o, 0);
    let both = all(&o);
    assert!(
        both.lines()
            .any(|l| l.trim_start() == "seat @2 (letter B): dropped by this card"),
        "{both}"
    );
    let so = out(&o);
    assert!(
        !so.lines()
            .any(|l| l.trim_start().starts_with("before you engrave this card")),
        "{so}"
    );
    assert!(
        !so.lines().any(|l| l.trim_start().starts_with(
            "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn"
        )),
        "{so}"
    );
}
````

### 8.7 Step 1's edits from section P: the pages, the root procedures, the guard

<!-- Section P's RED region (rows R600-R606; no E block). Written and run by
     section P's author in /scratch/code/shibboleth/mr-j2-sec-P from c0716e04. -->

#### Section P's RED blocks (R600 to R606)

Seven edits, applied in this order by `--step R` after the lead's D blocks
(they start from `c0716e04`):

- **R600** appends to `crates/mr-cli/tests/fj2_common/mod.rs` the section P
  helpers, each with a `///` line naming its rows: `spec_file_text`,
  `spec_page_of(part, title)` (a page's paragraphs read from the spec's
  §5d or §5e, never from `mr_codec`; its heading may run over several
  lines up to the first line that ends `body:`), `procedure_page(name)`,
  `mr_help()`, `squeezed(t)`, `backticked_command(t, start)`,
  `help_section(help, name, ends)`; for the guard: `RootGuardRun`,
  `root_guard_runs()` (the closed list below), `root_guard_head(g)`,
  `GuardOut`, `guard_out(args, stdin)`, `fj2_base_dir()`,
  `OLD_LATER_CARD_LINE`, `new_later_card_line(list)`, `AT31_TEXT`,
  `at26_line(n)`, `root_letters_list(roots)`. It is an append only: it
  edits none of the lead's items.
- **R601** appends the eight `fj2_pages.rs` rows: `fj2_proc_page_new_set`,
  `fj2_proc_page_new_set_command_runs`, `fj2_proc_page_adding_a_person`,
  `fj2_proc_page_replacing_a_seat`, `fj2_proc_list_and_help`,
  `fj2_proc_root_plate_text`, `fj2_proc_later_cards_text`,
  `fj2_proc_first_sitting_text`, in TRACE's order.
- **R602** appends to `fj2_guard.rs` the base capture `fj2_capture_base`
  (`#[ignore]`d, run once below and never again; named as J1's
  `fj1_capture_base`, so `test(/(^|::)fj2_/)` counts it as one skipped
  test) and the guard row `fj2_root_outputs_gain_only_j2_lines`.
- **R603 to R606** edit `crates/mr-cli/tests/fj1_guard.rs` (see
  "J1's guard row" below): two new functions `j2_root_line` and `j2_was`
  after `j1_line`, a comment line, and `fj1_first_card_outputs_gain_only_j1_lines`'s
  `kept` lines, which leave out AT26 and AT31 and read J2's reworded
  later-card line in its base form. At RED these lines do not print, so
  the row passes unchanged; from the step that prints any of them it keeps
  passing.

**The guard's closed list** (`root_guard_runs`, Build impact (17)): the
`create --root -` runs of fold I's journeys that make a first card on
testnet with keys from their roots' children, J1, J1c, J1d, J2 with Dan
at C, J3, J3b, J4 and J4d, then RB (the J2 rows' one first card that no
journey makes: RN is J1, RJ is J3b, RH is J4). Left out, measured: J8
(exit 1 at the base: T11m refuses it by design, "root 1's mask lists G,
which no seat of this card takes"); J2 with Dan at A and RHK (each prints
a 24-word phrase whose word 1 is in letter A's block, Dan's own seed A and
RHK's hot child 24/0 of C on stderr, and `fi_root_scan_every_letter_a_phrase_is_listed`
(`fi2_scan.rs:347`) refuses an unlisted letter-A phrase anywhere in
`crates/*/tests/`; measured: with them the scan failed on `fj2_base/runs.json`,
"phrase with tail 1e15a48031c5… is in neither list"). Each run is `create`
alone (stdout, stderr, exit code; this machine's paths written `<TMP>` and
`<DIR>`), run by `fj2_common::run_create` (the network, the sibling answer
and the tip added when missing), stdin each root's words, an empty line,
the empty passphrase twice, then `fj1_common::DEVICE`.

**How the guard tells an allowed line.** At HEAD each run is made with
`--root-first-card` after its last `--root -` (`root_guard_head` =
`fj2_common::first_card`, a no-op once step F's `Journey::create_args`
adds the flag). Then, per run: the exit code and the whole stderr equal
the base's; in stdout, (1) for each root n of the run, exactly one line
begins "root n has now made letters " and the line right after it is
exactly "root n: you attested this is its first card on testnet" (AT26);
that line is removed, and no other line contains "you attested this is
its first card"; (2) the base's stdout holds exactly one line that is an
indent followed by `OLD_LATER_CARD_LINE` (the base's later-card line,
copied from the base's output); it is replaced by the same indent followed
by `new_later_card_line(<list>)`, <list> every mask letter of the run's
roots, ascending, comma-separated (spec §7 `create` *Root mode: kits*);
HEAD's stdout holds exactly one such line, and the line right after it is
the same indent followed by `AT31_TEXT` (spec §5e *T12*), which is
removed, and no other line is AT31; (3) what is left of HEAD's stdout
equals the base's, line for line. Measured (scratch stubs of F's flag and
T25, N's AT26 and C's later-card line and AT31, never part of this plan):
the row passes; each mutation fails it: AT31 reworded ("j1: AT31 right
after the later-card line"), AT26 printed before its "has now made" line
("j1: AT26 right after …"), one extra kit line ("j1: stdout differs from
the base by more than AT26, the later-card line and AT31").

**J1's guard row** (R603 to R606; a defect in the steps that print J2's
root lines, found by this section). `fj1_first_card_outputs_gain_only_j1_lines`
(`fj1_guard.rs:563`) compares the J1 guard cards' runs with J1's base, and
three of them are `--root` first cards (`j1/create`, `j3/create`,
`j4/create`, kit notes on stdout): from the step that prints AT26 (N), AT31
or the reworded later-card line (C or N, `kits.rs:3212`), it fails with
"j1/create: stdout differs from the base by more than J1's lines" unless
it tolerates those lines. R603 to R606 make it tolerate exactly them (AT26
and AT31 left out, the reworded line read back in its base form), so they
sit in the RED step: they change nothing at RED, and the row passes at
every later step. Measured: with the stubs above and step F's
`create_args` flag stubbed too, both `fj1_first_card_*` rows pass; without
R603 to R606 the outputs row fails. The J2 guard row pins the lines
themselves.

**The base capture** (a RED-step command; it runs before any GREEN step,
on the tree the RED edits leave, which changes no output):

```sh
FJ2_CAPTURE=1 cargo nextest run --locked --run-ignored only -E 'test(/fj2_capture_base$/)' > target/gate/capture-fj2.log 2>&1; echo "capture exit $?"
ls -l crates/mr-cli/tests/fj2_base/
sha256sum crates/mr-cli/tests/fj2_base/runs.json
```

Expected: `capture exit 0`; one file, `runs.json`, 519934 bytes, 9 runs
(`j1`, `j1c`, `j1d`, `j2c`, `j3`, `j3b`, `j4`, `j4d`, `rb`), sha256
`24db0033bc03e2b274d2db13727189b4395b7771635e81f3f64f0f3cf440bfee`
(measured twice at `c0716e04` plus these blocks: the same bytes each
time). Any other hash: stop and ask (an output differs from the base's).
`git add crates/mr-cli/tests/fj2_base/runs.json` with the RED commit.
Never re-capture after it.

**At RED** (measured, `c0716e04` plus R600 to R606 and the capture; the
whole suite once): the eight `fj2_proc_*` rows and the guard row fail
(no J2 page, no `--root-first-card`); every other test passes, the two
`fj1_first_card_*` rows among them; `fj2_capture_base` is skipped.

#### Edit R600: `crates/mr-cli/tests/fj2_common/mod.rs` (append)

````

// ---- section P: `mr procedure`, `mr --help`, the guard (plan step P) -------

/// Rows `fj2_proc_*`: the spec's text (`design/SPEC_refugium_mr1.md`).
pub fn spec_file_text() -> String {
    std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../design/SPEC_refugium_mr1.md"),
    )
    .expect("the spec")
}

/// Rows `fj2_proc_page_*` and `fj2_proc_list_and_help`: page `title`'s
/// paragraphs as spec section `part` ("5d" or "5e") gives them, read from
/// the spec itself (never from `mr_codec`): the bullet that begins "-
/// **<title>** (", its heading ending at the first line that ends
/// "body:", then its quoted paragraphs, each kept on the spec's own lines,
/// its indent and outer quote marks removed and every `\"` read as `"`;
/// `--seeds THEIR_SEEDS` printed `--seeds "THEIR_SEEDS"` (spec §7 *Input
/// and output*).
pub fn spec_page_of(part: &str, title: &str) -> Vec<String> {
    let spec = spec_file_text();
    let lines: Vec<&str> = spec.lines().collect();
    let start = format!("### {part}. ");
    let s = lines
        .iter()
        .position(|l| l.starts_with(&start))
        .unwrap_or_else(|| panic!("no §{part}"));
    let e = (s + 1..lines.len())
        .find(|&i| lines[i].starts_with("### "))
        .expect("the next section");
    let head = format!("- **{title}** (");
    let at: Vec<usize> = (s..e).filter(|&i| lines[i].starts_with(&head)).collect();
    assert_eq!(at.len(), 1, "page {title:?}: one heading in §{part}");
    let body = (at[0]..e)
        .find(|&i| lines[i].ends_with("body:"))
        .unwrap_or_else(|| panic!("page {title:?}: no \"body:\""));
    let mut paras = Vec::new();
    let mut cur: Option<Vec<String>> = None;
    for l in &lines[body + 1..e] {
        let t = l.trim();
        match cur.as_mut() {
            None if t.starts_with('"') => cur = Some(vec![t[1..].to_owned()]),
            None => break,
            Some(c) => c.push(t.to_owned()),
        }
        let c = cur.as_mut().expect("a paragraph");
        let last = c.last().expect("a line").clone();
        if last.ends_with('"') && !last.ends_with("\\\"") {
            *c.last_mut().expect("a line") = last[..last.len() - 1].to_owned();
            let p = c
                .iter()
                .map(|x| x.replace("\\\"", "\""))
                .collect::<Vec<_>>()
                .join("\n")
                .replace("--seeds THEIR_SEEDS", "--seeds \"THEIR_SEEDS\"");
            paras.push(p);
            cur = None;
        }
    }
    assert!(cur.is_none(), "{title}: a paragraph left open");
    paras
}

/// Rows `fj2_proc_page_*`: `mr procedure <name>`'s stdout, asserted to
/// exit 0 with an empty stderr.
pub fn procedure_page(name: &str) -> String {
    let o = crate::fj1_common::run(&s(&["procedure", name]));
    crate::fj1_common::exit(&o, 0);
    assert!(
        crate::m11_common::err(&o).is_empty(),
        "{}",
        crate::m11_common::err(&o)
    );
    crate::m11_common::out(&o).replace("\r\n", "\n")
}

/// Rows `fj2_proc_list_and_help`, `fj2_proc_root_plate_text`,
/// `fj2_proc_later_cards_text`, `fj2_proc_first_sitting_text`: `mr
/// --help`'s stdout, asserted to exit 0.
pub fn mr_help() -> String {
    let o = crate::fj1_common::run(&s(&["--help"]));
    crate::fj1_common::exit(&o, 0);
    crate::m11_common::out(&o).replace("\r\n", "\n")
}

/// Rows `fj2_proc_*`: `t` with every run of whitespace one space, trimmed
/// (a phrase a page or `mr --help` wraps over two lines read as one).
pub fn squeezed(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Rows `fj2_proc_page_*` and `fj2_proc_first_sitting_text` (run what you
/// print): the text inside a backtick pair of `t` that begins with
/// `start`, its whitespace squeezed (a command printed over several lines
/// read as one). Asserts there is one such text (printed once or more,
/// each time the same).
pub fn backticked_command(t: &str, start: &str) -> String {
    let mut spans: Vec<String> = t
        .split('`')
        .skip(1)
        .step_by(2)
        .map(squeezed)
        .filter(|x| x.starts_with(start))
        .collect();
    spans.dedup();
    assert_eq!(
        spans.len(),
        1,
        "one backticked text beginning {start:?} in:\n{t}"
    );
    spans[0].clone()
}

/// Row `fj2_proc_first_sitting_text`: section `name` of `mr --help` (its
/// heading line, alone, to the next of `ends`' heading lines or the end).
pub fn help_section(help: &str, name: &str, ends: &[&str]) -> String {
    let ls: Vec<&str> = help.lines().collect();
    let at = ls
        .iter()
        .position(|l| *l == name)
        .unwrap_or_else(|| panic!("no heading line {name:?} in `mr --help`"));
    let end = (at + 1..ls.len())
        .find(|&k| ends.contains(&ls[k]))
        .unwrap_or(ls.len());
    ls[at..end].join("\n")
}

/// The guard row `fj2_root_outputs_gain_only_j2_lines`: one `create
/// --root -` run of the closed list [`root_guard_runs`].
#[derive(Debug, Clone)]
pub struct RootGuardRun {
    /// Its name in `tests/fj2_base/runs.json`.
    pub name: &'static str,
    /// `create`'s arguments (no leading "create"), `--root-first-card`
    /// left out; [`run_create`] adds the network, the sibling answer and
    /// the tip when they are missing.
    pub args: Vec<String>,
    /// Its stdin: each root's words, an empty line and the empty
    /// passphrase twice, then `fj1_common::DEVICE`.
    pub stdin: String,
    /// The roots, in `--root -` order.
    pub roots: Vec<&'static FixtureRoot>,
}

/// The guard row's runs (Build impact (17)), a closed list in this order:
/// fold I's root-mode journeys of `root_fixtures` that make a first card
/// on testnet with their keys from their roots' children (J1, J1c, J1d,
/// J2 with Dan at C, J3, J3b, J4, J4d; not J8, which T11m refuses by
/// design, and not J2 with Dan at A, whose own seed A prints a letter-A
/// phrase), then RB, the J2 rows' one first card that no journey makes
/// (RN is J1, RJ J3b and RH J4; not RHK, whose hot child's words on stderr
/// begin in letter A's block: `fi_root_scan_every_letter_a_phrase_is_listed`
/// refuses an unlisted letter-A phrase in `tests/`).
/// Each run's arguments have no `--root-first-card`: [`root_guard_head`]
/// adds it.
pub fn root_guard_runs() -> Vec<RootGuardRun> {
    let journey = |name: &'static str, mut j: root_fixtures::Journey| {
        j.keys_from_children(NET, "");
        let a: Vec<String> = j.create_args("testnet", true)[1..]
            .iter()
            .filter(|x| *x != "--root-first-card")
            .cloned()
            .collect();
        RootGuardRun {
            name,
            args: a,
            stdin: format!("{}{}", j.stdin(&[]), crate::fj1_common::DEVICE),
            roots: j.roots.clone(),
        }
    };
    let strip = |a: Vec<String>| -> Vec<String> {
        a.into_iter().filter(|x| x != "--root-first-card").collect()
    };
    vec![
        journey("j1", j1()),
        journey("j1c", root_fixtures::j1c()),
        journey("j1d", root_fixtures::j1d()),
        journey("j2c", root_fixtures::j2('C')),
        journey("j3", root_fixtures::j3()),
        journey("j3b", j3b()),
        journey("j4", j4()),
        journey("j4d", root_fixtures::j4d()),
        RootGuardRun {
            name: "rb",
            args: strip(rb_args(&[])),
            stdin: fx_stdin(&FX5),
            roots: vec![&FX5],
        },
    ]
}

/// The guard row: run `g`'s HEAD arguments, `--root-first-card` added
/// after its last `--root -` ([`first_card`]).
pub fn root_guard_head(g: &RootGuardRun) -> Vec<String> {
    first_card(g.args.clone())
}

/// The guard row: one run's exit code, stdout and stderr, each with this
/// machine's build paths written as `<TMP>` and `<DIR>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuardOut {
    /// Exit code.
    pub code: i32,
    /// Stdout.
    pub stdout: String,
    /// Stderr.
    pub stderr: String,
}

/// The guard row: `mr create <args>` with `stdin` ([`run_create`]),
/// normalised.
pub fn guard_out(args: &[String], stdin: &str) -> GuardOut {
    let norm = |t: String| {
        t.replace(env!("CARGO_TARGET_TMPDIR"), "<TMP>")
            .replace(env!("CARGO_MANIFEST_DIR"), "<DIR>")
    };
    let o = run_create(args, stdin);
    GuardOut {
        code: o.status.code().expect("an exit code"),
        stdout: norm(crate::m11_common::out(&o)),
        stderr: norm(crate::m11_common::err(&o)),
    }
}

/// The guard row's base directory, `crates/mr-cli/tests/fj2_base/`
/// (written once by `fj2_capture_base` at the J2 build's RED step).
pub fn fj2_base_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fj2_base")
}

/// The guard row: the later-card line at the J2 build's base (spec §7
/// `create` *Root mode: kits* before fold J slice J2), copied from the
/// base's output.
pub const OLD_LATER_CARD_LINE: &str = "later cards follow today's rules; root-made seeds are ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys";

/// The guard row: the reworded later-card line (spec §7 `create` *Root
/// mode: kits*, fold J slice J2), `<the procedure pointer "Restoring from
/// the root plate">` printed `see "Restoring from the root plate" in `mr
/// --help`` (§5c *The procedure pointer*), `<list>` `list`.
pub fn new_later_card_line(list: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys; give `create` `--root-letters {list}` on every later card of this set"
    )
}

/// The guard row: AT31 (spec §5e *T12, later cards keep fingerprints*).
pub const AT31_TEXT: &str = "later cards of this set keep fingerprints: `mr child` checks nothing without them, and the move check (T21) cannot pass";

/// The guard row: AT26 for root `n` on testnet (spec §5e
/// *`--root-first-card`*, *Printed back*).
pub fn at26_line(n: usize) -> String {
    format!("root {n}: you attested this is its first card on testnet")
}

/// The guard row: `<list>` of the later-card line for `roots`: every mask
/// letter of every root of the run, ascending, comma-separated.
pub fn root_letters_list(roots: &[&FixtureRoot]) -> String {
    let mut ls: Vec<char> = roots.iter().flat_map(|r| r.letters.chars()).collect();
    ls.sort_unstable();
    ls.dedup();
    ls.iter().map(char::to_string).collect::<Vec<_>>().join(",")
}
````

#### Edit R601: `crates/mr-cli/tests/fj2_pages.rs` (append)

````

#[test]
fn fj2_proc_page_new_set() {
    // Spec §5e *`mr procedure`: J2's pages*, "A new set when letters run
    // out": the title, an empty line and the page's four paragraphs, as
    // §5e gives them (read from the spec, never from `mr_codec`).
    let p = procedure_page("a-new-set-when-letters-run-out");
    let paras = spec_page_of("5e", "A new set when letters run out");
    assert_eq!(paras.len(), 4, "four paragraphs in §5e");
    assert_eq!(
        p,
        format!("A new set when letters run out\n\n{}\n", paras.join("\n\n"))
    );
    holds(&p, "`--round @J=R`, J that seat's number");
    // The page wraps its command: "holds" reads the page with each run of
    // whitespace one space.
    holds(&squeezed(&p), "--round @J=R --keys @J=KEY");
    lacks(&p, "@<j>");
}

#[test]
fn fj2_proc_page_new_set_command_runs() {
    // Run what you print: the page's command, filled from LX (X and its
    // three addenda, every letter A … P named): carried seed K at @0, a new
    // seed A at @1.
    let page = procedure_page("a-new-set-when-letters-run-out");
    let cmd = backticked_command(&page, "mr create --network NET");
    let words = shell_words(&cmd);
    assert_eq!(
        words,
        s(&[
            "mr",
            "create",
            "--network",
            "NET",
            "--shapes",
            "FILE",
            "--seat-map",
            "MAP",
            "--round",
            "@J=R",
            "--keys",
            "@J=KEY",
            "--role",
            "NAME=ROLE:LETTERS",
            "--sibling",
            "OLD_CARD",
            "--height",
            "H",
            "--time",
            "T",
        ]),
        "the page's command"
    );
    let (x, a1, a2, a3) = full_chain();
    let lx = [&x, &a1, &a2, &a3];
    let file = shapes(&["wsh(multi(2,@0,@1))"]);
    let tip = tip();
    let fill = |k0: &str, round0: &str| -> Vec<String> {
        let mut v = vec![words[1].clone()];
        for pair in words[2..].chunks(2) {
            let (flag, val) = (pair[0].as_str(), pair[1].as_str());
            match (flag, val) {
                ("--network", "NET") => v.extend(s(&["--network", "testnet"])),
                ("--shapes", "FILE") => v.extend(s(&["--shapes", &file])),
                ("--seat-map", "MAP") => v.extend(s(&["--seat-map", "K,A"])),
                // One `--round` for each carried seed's seat.
                ("--round", "@J=R") => v.extend(s(&["--round", round0])),
                // One `--keys` for each seat.
                ("--keys", "@J=KEY") => {
                    v.extend(s(&["--keys", k0]));
                    v.extend(s(&["--keys", &key('A', 1, 0)]));
                }
                // One `--role` for each holder.
                ("--role", "NAME=ROLE:LETTERS") => {
                    v.extend(s(&["--role", "alice=creator:K"]));
                    v.extend(s(&["--role", "zed=cosigner:A"]));
                }
                // One `--sibling` for every card of this set.
                ("--sibling", "OLD_CARD") => {
                    for c in lx {
                        v.extend(s(&["--sibling", &c.value()]));
                    }
                }
                ("--height", "H") => v.extend(s(&["--height", &tip[1]])),
                ("--time", "T") => v.extend(s(&["--time", &tip[3]])),
                other => panic!("unfilled {other:?}"),
            }
        }
        v
    };
    // K0r1, `--round @0=1`: exit 0, today's letter_reuse warning for A
    // (A's seat @3 on A1, another seed), and the order of a move from each
    // card of LX.
    let o = run(&fill(&key('K', 0, 1), "@0=1"));
    exit(&o, 0);
    has_line(
        &err(&o),
        &format!(
            "warning: the seed of seat @1 has letter A, as set {}'s seat @3, which is another seed: while that set's plates stay in the kits (§4), an heir holds two seeds of letter A; choose another letter unless the old seed's plates are gone",
            a1.set_id
        ),
    );
    for c in lx {
        has_line(
            &out(&o),
            &format!("the order of a move from set {}:", c.set_id),
        );
    }
    holds(&out(&o), "card digest: ");
    // K0r0, `--round @0=0`: the collision refusal naming seat @0.
    let o = run(&fill(&key('K', 0, 0), "@0=0"));
    exit(&o, 1);
    assert!(
        err(&o).lines().any(|l| l.starts_with(&format!(
            "mr: this card's seat @0 collides with set {}'s seat @0 (",
            x.set_id
        )) && l.contains("one key on two cards")),
        "the collision refusal naming seat @0:\n{}",
        err(&o)
    );
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj2_proc_page_adding_a_person() {
    // Spec §5e, "Adding a person (addendum)": the title, an empty line and
    // the page's four paragraphs.
    let p = procedure_page("adding-a-person-addendum");
    let paras = spec_page_of("5e", "Adding a person (addendum)");
    assert_eq!(paras.len(), 4, "four paragraphs in §5e");
    assert_eq!(
        p,
        format!("Adding a person (addendum)\n\n{}\n", paras.join("\n\n"))
    );
    let page: Vec<String> = p.split("\n\n").map(squeezed).collect();
    assert_eq!(page.len(), 5, "the title and four paragraphs");
    holds(
        &page[2],
        "with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card",
    );
    holds(
        &page[3],
        "a holder without `mr` reads instead the last 8 characters of the card's first string",
    );
    // Run what you print: the page's `mr verify` command, filled from J1's
    // A (A's strings, testnet, <dA>).
    let n = n();
    let a = a(&n);
    let cmd = shell_words(&backticked_command(&p, "mr verify MR1_CARD"));
    assert_eq!(
        cmd,
        s(&[
            "mr",
            "verify",
            "MR1_CARD",
            "--network",
            "NET",
            "--digest",
            "DIGEST"
        ])
    );
    let mut v = Vec::new();
    for w in &cmd[1..] {
        match w.as_str() {
            "MR1_CARD" => v.extend(a.strings.iter().cloned()),
            "NET" => v.push("testnet".to_owned()),
            "DIGEST" => v.push(a.digest.clone()),
            w => v.push(w.to_owned()),
        }
    }
    let o = run(&v);
    exit(&o, 0);
    let first = out(&o)
        .lines()
        .find(|l| l.starts_with("card digest: "))
        .map(str::to_owned)
        .expect("a line beginning \"card digest: \"");
    assert!(
        first.starts_with(&format!("card digest: {}", &a.digest[..8])),
        "{first}"
    );
    // Run what you print, step 3, for RSA's inputs: RS live, RN retired and
    // given as `--card`, no addendum of RS, so `--no-other-addenda`.
    let rn = rn();
    let rs = rs(&rn);
    let args = rsa_args(&rs, &rn, &[]);
    let at = args
        .iter()
        .position(|x| x == "--card")
        .expect("--card in RSA's command");
    assert_eq!(args[at + 1], rn.value(), "RN given as `--card`");
    assert!(args.iter().any(|x| x == "--no-other-addenda"));
    let o = run_create(&args, &fx_stdin(&crate::root_fixtures::FX1));
    exit(&o, 0);
    holds(&out(&o), "card digest: ");
}

#[test]
fn fj2_proc_page_replacing_a_seat() {
    // Spec §5e, "Replacing a seat": the title, an empty line and the page's
    // four paragraphs.
    let p = procedure_page("replacing-a-seat");
    let paras = spec_page_of("5e", "Replacing a seat");
    assert_eq!(paras.len(), 4, "four paragraphs in §5e");
    assert_eq!(p, format!("Replacing a seat\n\n{}\n", paras.join("\n\n")));
    // Its dry run: J1's S command without `--keys @2=H2r1`.
    let n = n();
    let args: Vec<String> = s_args(&n, &s(&["--no-other-addenda"]), "bob=heir:C", &[])
        .into_iter()
        .filter(|x| *x != key('H', 2, 1))
        .collect();
    let o = create_output(&args);
    exit(&o, 1);
    holds(
        &err(&o),
        "seat @2 (letter H): export its key at m/270028'/1'/34'",
    );
    lacks(&out(&o), "card digest:");
    for part in [
        "`--keys @I=KEY`, I the seat's number",
        "`--word1 @I=WORD1`",
        "`--word1 @I=`",
        "Give `--replace @I` for each seat to replace, I the seat's number",
    ] {
        holds(&squeezed(&p), part);
    }
    lacks(&p, "@<i>=");
    lacks(&p, "--replace @<i>");
}

#[test]
fn fj2_proc_list_and_help() {
    // Spec §5e: `mr procedure` lists J2's three pages after "The journal",
    // in this order, as its last three lines.
    let o = run(&s(&["procedure"]));
    exit(&o, 0);
    let ls = lines(&out(&o));
    assert!(ls.len() >= 4, "{ls:?}");
    assert_eq!(
        ls[ls.len() - 4..],
        s(&[
            "the-journal: The journal",
            "adding-a-person-addendum: Adding a person (addendum)",
            "replacing-a-seat: Replacing a seat",
            "a-new-set-when-letters-run-out: A new set when letters run out",
        ])[..]
    );
    // `mr --help` prints the three pages after "The journal", in that
    // order, word for word as the spec gives them, and they end it.
    let mut tail = vec![format!(
        "The journal\n\n{}",
        spec_page_of("5d", "The journal").join("\n\n")
    )];
    for t in [
        "Adding a person (addendum)",
        "Replacing a seat",
        "A new set when letters run out",
    ] {
        tail.push(format!("{t}\n\n{}", spec_page_of("5e", t).join("\n\n")));
    }
    let help = mr_help();
    assert!(
        help.trim_end()
            .ends_with(&format!("\n\n{}", tail.join("\n\n"))),
        "\"The journal\", then J2's three pages, end `mr --help`:\n{help}"
    );
}

#[test]
fn fj2_proc_root_plate_text() {
    // Spec §5c *Root mode*, "Where each item is stored", the root plate
    // paragraph as fold J slice J2 rewords it (§5e *Texts J2 retires*),
    // word for word (copied from §5c).
    const ROOT_PLATE: &str = "**The root plate** is kept while any card uses its seeds; it is no card's plate and is never retired with one. It restores keys, not the wallet: a card copy (any kit's) or your kit's re-mint sheet is also needed. The first card's kit notes (its root-plate note) say never to give it to `create` after its first card's sitting (a re-run at that sitting is the same first card, which `create` asks you to confirm with `--root-first-card`; a later card takes no root but a new one, on a successor that replaces every seat the old root made), that `mr child` on the offline computer reads it, never a signer, and that a wallet reading it at standard paths shows nothing.";
    let help = squeezed(&mr_help());
    assert_eq!(help.matches(ROOT_PLATE).count(), 1, "{help}");
    lacks(&help, "anything later is a later version of `mr`'s");
}

#[test]
fn fj2_proc_later_cards_text() {
    // Spec §5c *Root mode*, "Restoring from the root plate", the "Later
    // cards" paragraph as fold J slice J2 rewords it, word for word: §5c's
    // paragraph with its last sentence, "Loss and theft are a later version
    // of `mr`'s.", which J3 removes (§5e *Texts J2 retires*, §5f *Texts J3
    // retires*).
    const LATER_CARDS: &str = "**Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` `--root-letters` with your root letters on each. Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used. Loss and theft are a later version of `mr`'s.";
    let help = squeezed(&mr_help());
    assert_eq!(help.matches(LATER_CARDS).count(), 1, "{help}");
    lacks(&help, "Rotation, replacement and loss");
    lacks(&help, "**Later cards** follow today's rules");
}

#[test]
fn fj2_proc_first_sitting_text() {
    // Spec §5e *Texts J2 amends*: "The first sitting", step 5, and its
    // worked example run `create --root - --root-first-card`.
    let help = mr_help();
    let sitting = help_section(&help, "The first sitting", &["When create refuses a root"]);
    holds(&sitting, "--root - --root-first-card --keys @0=…");
    let example = sitting
        .split("\n\n")
        .find(|p| p.starts_with("**Worked example.**"))
        .expect("the worked example");
    holds(&squeezed(example), "--root - --root-first-card --keys");
    // Run what you print: the worked example's command, `--network
    // testnet`, REC_B FX1.B0r0, REC_D FX1.D1r0, `> report.txt` dropped,
    // with the inputs the example does not print.
    let cmd = shell_words(&backticked_command(example, "mr create"));
    assert_eq!(
        cmd,
        s(&[
            "mr",
            "create",
            crate::root_fixtures::J1_TEMPLATE,
            "--network",
            "mainnet",
            "--root",
            "-",
            "--root-first-card",
            "--keys",
            "@0=REC_B",
            "@1=REC_D",
            "--role",
            "alice=creator:B,D",
            "--role",
            "bob=heir:D",
            "--seat-map",
            "B,D",
            ">",
            "report.txt",
        ]),
        "the worked example's command"
    );
    let mut a: Vec<String> = Vec::new();
    for w in &cmd[1..cmd.len() - 2] {
        a.push(match w.as_str() {
            "mainnet" => "testnet".to_owned(),
            "@0=REC_B" => fxkey(FX_1, 'B', 0, 0),
            "@1=REC_D" => fxkey(FX_1, 'D', 1, 0),
            w => w.to_owned(),
        });
    }
    a.extend(s(&["--preset", "none", "--no-other-cards-on-these-paths"]));
    a.extend(tip());
    let o = crate::m13a_common::run_with_stdin(&a, &fx_stdin(FX_1));
    exit(&o, 0);
    holds(&out(&o), "card digest: ");
    // The same without `--root-first-card`: T25 (AT23), usage, exit 2.
    let b: Vec<String> = a
        .iter()
        .filter(|x| *x != "--root-first-card")
        .cloned()
        .collect();
    let o = crate::m13a_common::run_with_stdin(&b, &fx_stdin(FX_1));
    exit(&o, 2);
    holds(
        &err(&o),
        "mr: `--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root 1 on testnet (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root 1 made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)",
    );
    lacks(&out(&o), "card digest:");
}
````

#### Edit R602: `crates/mr-cli/tests/fj2_guard.rs` (append)

````

/// Captures the base outputs of the guard row's runs
/// ([`root_guard_runs`], without `--root-first-card`): run once, at the
/// RED step of `design/PLAN_build_fold-j2.md`, with `FJ2_CAPTURE=1`,
/// before any GREEN step (the RED commit changes no output), and never
/// again.
#[test]
#[ignore = "capture only: the RED step of design/PLAN_build_fold-j2.md, FJ2_CAPTURE=1"]
fn fj2_capture_base() {
    assert_eq!(
        std::env::var("FJ2_CAPTURE").as_deref(),
        Ok("1"),
        "set FJ2_CAPTURE=1 to capture"
    );
    let runs = root_guard_runs();
    let got: Vec<(String, GuardOut)> = std::thread::scope(|sc| {
        let hs: Vec<_> = runs
            .iter()
            .map(|g| sc.spawn(|| (g.name.to_owned(), guard_out(&g.args, &g.stdin))))
            .collect();
        hs.into_iter().map(|h| h.join().expect("a run")).collect()
    });
    let mut m = serde_json::Map::new();
    for (name, o) in got {
        assert_eq!(o.code, 0, "{name}: the base run exits 0:\n{}", o.stderr);
        m.insert(
            name,
            serde_json::json!({"code": o.code, "stdout": o.stdout, "stderr": o.stderr}),
        );
    }
    std::fs::create_dir_all(fj2_base_dir()).expect("tests/fj2_base");
    std::fs::write(
        fj2_base_dir().join("runs.json"),
        serde_json::to_string_pretty(&serde_json::Value::Object(m)).expect("json") + "\n",
    )
    .expect("runs.json");
}

#[test]
fn fj2_root_outputs_gain_only_j2_lines() {
    // Build impact (17): every guard run made at HEAD with
    // `--root-first-card` exits as at the base, prints the base's stderr,
    // and prints the base's stdout but for: AT26 right after each root's
    // "root <n> has now made letters …" line; the later-card line
    // reworded (its <list> every mask letter of the run's roots); AT31
    // right after it; and (J2-PLAN-OPEN Q2 = B, the S1 fold) each heir
    // plate check's `--seeds` and `--keys` (`heir_line_q2`). Nothing else.
    let text = std::fs::read_to_string(fj2_base_dir().join("runs.json"))
        .expect("tests/fj2_base/runs.json (the RED step captures it)");
    let base: serde_json::Value = serde_json::from_str(&text).expect("json");
    let base = base.as_object().expect("runs.json");
    let runs = root_guard_runs();
    assert_eq!(
        runs.iter().map(|g| g.name).collect::<Vec<_>>(),
        base.keys().map(String::as_str).collect::<Vec<_>>(),
        "the same runs"
    );
    let head: Vec<GuardOut> = std::thread::scope(|sc| {
        let hs: Vec<_> = runs
            .iter()
            .map(|g| sc.spawn(|| guard_out(&root_guard_head(g), &g.stdin)))
            .collect();
        hs.into_iter().map(|h| h.join().expect("a run")).collect()
    });
    for (g, h) in runs.iter().zip(&head) {
        let b = &base[g.name];
        let name = g.name;
        assert_eq!(
            i64::from(h.code),
            b["code"].as_i64().expect("code"),
            "{name}: exit code:\n{}",
            h.stderr
        );
        assert_eq!(
            h.stderr,
            b["stderr"].as_str().expect("stderr"),
            "{name}: stderr"
        );
        let mut hl: Vec<String> = h.stdout.lines().map(str::to_owned).collect();
        // AT26, once per root, right after its "has now made" line.
        for n in 1..=g.roots.len() {
            let made = format!("root {n} has now made letters ");
            let at: Vec<usize> = (0..hl.len())
                .filter(|&i| hl[i].starts_with(&made))
                .collect();
            assert_eq!(at.len(), 1, "{name}: one line beginning {made:?}");
            assert_eq!(
                hl.get(at[0] + 1).map(String::as_str),
                Some(at26_line(n).as_str()),
                "{name}: AT26 right after {:?}",
                hl[at[0]]
            );
            hl.remove(at[0] + 1);
        }
        assert!(
            !hl.iter()
                .any(|l| l.contains("you attested this is its first card")),
            "{name}: no other AT26 line"
        );
        // The later-card line: the base's one line, reworded at its indent.
        let mut bl: Vec<String> = b["stdout"]
            .as_str()
            .expect("stdout")
            .lines()
            .map(heir_line_q2)
            .collect();
        let old: Vec<usize> = (0..bl.len())
            .filter(|&i| bl[i].trim_start() == OLD_LATER_CARD_LINE)
            .collect();
        assert_eq!(old.len(), 1, "{name}: the base's later-card line, once");
        let indent = bl[old[0]][..bl[old[0]].len() - OLD_LATER_CARD_LINE.len()].to_owned();
        let new = format!(
            "{indent}{}",
            new_later_card_line(&root_letters_list(&g.roots))
        );
        bl[old[0]] = new.clone();
        // AT31 right after it, at its indent, once.
        let at: Vec<usize> = (0..hl.len()).filter(|&i| hl[i] == new).collect();
        assert_eq!(
            at.len(),
            1,
            "{name}: the reworded later-card line, once:\n{new}"
        );
        assert_eq!(
            hl.get(at[0] + 1).map(String::as_str),
            Some(format!("{indent}{AT31_TEXT}").as_str()),
            "{name}: AT31 right after the later-card line"
        );
        hl.remove(at[0] + 1);
        assert!(
            !hl.iter().any(|l| l.trim_start() == AT31_TEXT),
            "{name}: AT31 once"
        );
        assert_eq!(
            hl, bl,
            "{name}: stdout differs from the base by more than AT26, the later-card line, AT31 and the heir plate check's `--keys`"
        );
    }
}
````

(Edits R603 to R606 of the section draft, a second re-pin of
`fj1_guard.rs`'s J1 guard, were dropped by the lead: steps C (C14, C15)
and F (F40) re-pin that guard for the lines each adds.)

### 8.8 Step 1's lead TRACE edit (letter E)

#### Edit E1: `design/TRACE_mr_v0_1.md` (replace)

FOLLOWUPS `mr-fold-j2-build` **r3 I3** (review r3 §I3, its **Fix text**
verbatim): `fj2_heir_check_addendum`'s privacy half gave `--replace @2`
twice.

````
| §5e | L22156 | "for each seat of the new card whose seed is new on this card" | J1's A with `--role dan=heir:G` in place of `dan=cosigner:G`: exit 0, "before sealing dan's bag: `mr verify MR1_CARD --network testnet --set-id <idA'> --seeds \"DAN_PLATE\" --keys \"DAN_BAG_MK1_PLATES\" --card <N's strings>`" right after the order of an addition; run with DAN_PLATE G's ms1 plate and DAN_BAG_MK1_PLATES the plates that addendum's kit sheet lists for dan's kit: exit 0. J1's S command with `--replace @2 --word1 @2=F1 --keys @2=F2r1` in place of `--word1 @2=H1 --keys @2=H2r1` (a privacy replacement of @2) and `--role carol=heir:F` in place of `--role carol=cosigner:H`: exit 0, AT77's privacy form for @2 ("seat @2: letter F kept, round 1: a new key from the same seed (privacy replacement)"), and no line beginning "before sealing" | O | FJ2 | fj2_heir_check_addendum | |
````

````
| §5e | L22156 | "for each seat of the new card whose seed is new on this card" | J1's A with `--role dan=heir:G` in place of `dan=cosigner:G`: exit 0, "before sealing dan's bag: `mr verify MR1_CARD --network testnet --set-id <idA'> --seeds \"DAN_PLATE\" --keys \"DAN_BAG_MK1_PLATES\" --card <N's strings>`" right after the order of an addition; run with DAN_PLATE G's ms1 plate and DAN_BAG_MK1_PLATES the plates that addendum's kit sheet lists for dan's kit: exit 0. J1's S command with `--word1 @2=F1` in place of `--word1 @2=H1`, `@2=F2r1` in place of `@2=H2r1` inside its `--keys`, and `--role carol=heir:F` in place of `--role carol=cosigner:H` (S's own `--replace @2` kept, now a privacy replacement of @2): exit 0, AT77's privacy form for @2 ("seat @2: letter F kept, round 1: a new key from the same seed (privacy replacement)"), and no line beginning "before sealing" | O | FJ2 | fj2_heir_check_addendum | |
````

#### Edit E2: `design/TRACE_mr_v0_1.md` (replace)

J2-PLAN-OPEN Q2 = B (the plan fold's spec erratum): `fj2_heir_check_addendum`'s
heir line and fill, after E1.

````
| §5e | L22156 | "for each seat of the new card whose seed is new on this card" | J1's A with `--role dan=heir:G` in place of `dan=cosigner:G`: exit 0, "before sealing dan's bag: `mr verify MR1_CARD --network testnet --set-id <idA'> --seeds \"DAN_PLATE\" --keys \"DAN_BAG_MK1_PLATES\" --card <N's strings>`" right after the order of an addition; run with DAN_PLATE G's ms1 plate and DAN_BAG_MK1_PLATES the plates that addendum's kit sheet lists for dan's kit: exit 0. J1's S command with `--word1 @2=F1` in place of `--word1 @2=H1`, `@2=F2r1` in place of `@2=H2r1` inside its `--keys`, and `--role carol=heir:F` in place of `--role carol=cosigner:H` (S's own `--replace @2` kept, now a privacy replacement of @2): exit 0, AT77's privacy form for @2 ("seat @2: letter F kept, round 1: a new key from the same seed (privacy replacement)"), and no line beginning "before sealing" | O | FJ2 | fj2_heir_check_addendum | |
````

````
| §5e | L22156 | "for each seat of the new card whose seed is new on this card" | J1's A with `--role dan=heir:G` in place of `dan=cosigner:G`: exit 0, "before sealing dan's bag: `mr verify MR1_CARD --network testnet --set-id <idA'> --seeds \"DAN_PLATES\" --keys \"DAN_BAG_MK1_PLATE_1\" \"DAN_BAG_MK1_PLATE_2\" --card <N's strings>`, DAN_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and DAN_BAG_MK1_PLATE_1, DAN_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each" right after the order of an addition; run with DAN_PLATES G's ms1 plate and DAN_BAG_MK1_PLATE_1, DAN_BAG_MK1_PLATE_2 and so on the plates that addendum's kit sheet lists for dan's kit, one quoted value each (J2-PLAN-OPEN Q2 = B): exit 0. J1's S command with `--word1 @2=F1` in place of `--word1 @2=H1`, `@2=F2r1` in place of `@2=H2r1` inside its `--keys`, and `--role carol=heir:F` in place of `--role carol=cosigner:H` (S's own `--replace @2` kept, now a privacy replacement of @2): exit 0, AT77's privacy form for @2 ("seat @2: letter F kept, round 1: a new key from the same seed (privacy replacement)"), and no line beginning "before sealing" | O | FJ2 | fj2_heir_check_addendum | |
````

#### Edit E3: `design/TRACE_mr_v0_1.md` (replace)

J2-PLAN-OPEN Q2 = B: `fj2_heir_check_successor`'s heir line and fill.

````
| §5e | L22156 | "before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id <id>" | (produced by §5e *The heir plate check on a later card*) RS: exit 0; right after AT14, exactly "before sealing bob's bag: `mr verify MR1_CARD --network testnet --set-id <idRS> --seeds \"BOB_PLATE\" --keys \"BOB_BAG_MK1_PLATES\" --card <RN's strings>`"; (run what you print) with MR1_CARD RS's strings, BOB_PLATE `<H ms1>` and BOB_BAG_MK1_PLATES FX1.B's @0 plate of RN (Bob's bag from RN): exit 0 | O | FJ2 | fj2_heir_check_successor | |
````

````
| §5e | L22156 | "before sealing <name>'s bag: `mr verify MR1_CARD --network <net> --set-id <id>" | (produced by §5e *The heir plate check on a later card*; J2-PLAN-OPEN Q2 = B) RS: exit 0; right after AT14, exactly "before sealing bob's bag: `mr verify MR1_CARD --network testnet --set-id <idRS> --seeds \"BOB_PLATES\" --keys \"BOB_BAG_MK1_PLATE_1\" \"BOB_BAG_MK1_PLATE_2\" --card <RN's strings>`, BOB_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and BOB_BAG_MK1_PLATE_1, BOB_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each"; (run what you print) with MR1_CARD RS's strings, BOB_PLATES `<H ms1>`, BOB_BAG_MK1_PLATE_1 FX1.B's @0 plate of RN (Bob's bag from RN, one plate) and BOB_BAG_MK1_PLATE_2 left out: exit 0 | O | FJ2 | fj2_heir_check_successor | |
````

#### Edit E4: `design/TRACE_mr_v0_1.md` (replace)

J2-PLAN-OPEN Q2 = B: `fj2_heir_check_room_successor_added_seat`'s heir
line and fill.

````
| §5e | L22327 | "a seat an addendum or a room successor adds, or a seed replacement; never a privacy replacement" | (produced by §5e *The heir plate check on a later card*; review r1 I6 (a)) `fj2_at18_slots_runs`'s run of AN0's AT18 command with `--role dan=heir:G` in place of `dan=cosigner:G`: exit 0; right after AT14, exactly "before sealing dan's bag: `mr verify MR1_CARD --network testnet --set-id <id> --seeds \"DAN_PLATE\" --keys \"DAN_BAG_MK1_PLATES\" --card <N0's strings>`", <id> the successor's set id; (run what you print) with MR1_CARD the successor's strings, DAN_PLATE G's ms1 plate and DAN_BAG_MK1_PLATES the plates the successor's kit sheet lists for dan's kit: exit 0 | O | FJ2 | fj2_heir_check_room_successor_added_seat | |
````

````
| §5e | L22327 | "a seat an addendum or a room successor adds, or a seed replacement; never a privacy replacement" | (produced by §5e *The heir plate check on a later card*; review r1 I6 (a); J2-PLAN-OPEN Q2 = B) `fj2_at18_slots_runs`'s run of AN0's AT18 command with `--role dan=heir:G` in place of `dan=cosigner:G`: exit 0; right after AT14, exactly "before sealing dan's bag: `mr verify MR1_CARD --network testnet --set-id <id> --seeds \"DAN_PLATES\" --keys \"DAN_BAG_MK1_PLATE_1\" \"DAN_BAG_MK1_PLATE_2\" --card <N0's strings>`, DAN_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and DAN_BAG_MK1_PLATE_1, DAN_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each", <id> the successor's set id; (run what you print) with MR1_CARD the successor's strings, DAN_PLATES G's ms1 plate and DAN_BAG_MK1_PLATE_1, DAN_BAG_MK1_PLATE_2 and so on the plates the successor's kit sheet lists for dan's kit, one quoted value each: exit 0 | O | FJ2 | fj2_heir_check_room_successor_added_seat | |
````

#### Edit E5: `design/TRACE_mr_v0_1.md` (replace)

J2-PLAN-OPEN Q2 = B: `fj2_heir_check_new_root_successor`'s heir line and
fill.

````
| §5e | L22327 | "today's line with <chain cards> added, in today's place, in place of this line" | (produced by §5e *The heir plate check on a later card*, its new-root sentence, and §7 `create` *Root mode: day-0 checks*; review r1 I6 (b)) RBR (gina=heir:F at @3, a new root's child whose words RBR prints): exit 0; its closing checklist holds, after the words prefix and followed by the heir-plate re-run branch, exactly "before sealing gina's bag: `mr verify MR1_CARD --network testnet --set-id <idRBR> --seeds \"GINA_PLATE\" --keys \"GINA_BAG_MK1_PLATES\" --card <RB's strings>`", and stdout holds that line once (none after AT14); (run what you print) with MR1_CARD RBR's strings, GINA_PLATE FX4.F's ms1 plate and GINA_BAG_MK1_PLATES the plates RBR's kit sheet lists for gina's kit: exit 0 | O | FJ2 | fj2_heir_check_new_root_successor | |
````

````
| §5e | L22327 | "today's line with <chain cards> added, in today's place, in place of this line" | (produced by §5e *The heir plate check on a later card*, its new-root sentence, and §7 `create` *Root mode: day-0 checks*; review r1 I6 (b); J2-PLAN-OPEN Q2 = B) RBR (gina=heir:F at @3, a new root's child whose words RBR prints): exit 0; its closing checklist holds, after the words prefix and followed by the heir-plate re-run branch, exactly "before sealing gina's bag: `mr verify MR1_CARD --network testnet --set-id <idRBR> --seeds \"GINA_PLATES\" --keys \"GINA_BAG_MK1_PLATE_1\" \"GINA_BAG_MK1_PLATE_2\" --card <RB's strings>`, GINA_PLATES that bag's ms1 plates, comma-separated inside the one pair of quotes, or one pair of quotes each, and GINA_BAG_MK1_PLATE_1, GINA_BAG_MK1_PLATE_2 and so on that bag's mk1 plates, one quoted value each", and stdout holds that line once (none after AT14); (run what you print) with MR1_CARD RBR's strings, GINA_PLATES FX4.F's ms1 plate and GINA_BAG_MK1_PLATE_1, GINA_BAG_MK1_PLATE_2 and so on the plates RBR's kit sheet lists for gina's kit, one quoted value each: exit 0 | O | FJ2 | fj2_heir_check_new_root_successor | |
````
