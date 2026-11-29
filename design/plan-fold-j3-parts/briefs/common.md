# Fold J slice J3 build plan: brief common to every section author

You are a **section author** of the fold J slice J3 build plan
(`design/PLAN_build_fold-j3.md`, assembled later by the lead). The lead
splits the plan into GREEN steps; you write one step (your section brief
names it) as plan text and edit blocks, machine-check it in your own
scratch worktree, and write it into the files your section brief names.
The lead assembles every section into the plan, applies all blocks in
order, and runs the whole gate. You run on Opus at high effort. **The
implementer who will follow the plan is Haiku (high effort): it follows
text literally and stops at any silence.** Wherever a choice exists, you
make it and write it into the plan as exact code, exact text and exact
cases; never leave a point to the implementer, and never resolve one by
dropping scope.

## Read first (in this order)

1. `/scratch/code/shibboleth/refugium-coordinator/coordinator/RULES.md`
   and the repo's `CLAUDE.md` (in your worktree).
2. The J3 spec, frozen and normative: `design/SPEC_refugium_mr1.md` §5f
   (`grep -n '^### 5f' design/SPEC_refugium_mr1.md` to `## 6.`), and the
   status-block entry "Fold J, slice J3" with its **Build impact** (1) to
   (13) (`grep -n 'Fold J, slice J3: loss and theft' design/SPEC_refugium_mr1.md`).
   Your worktree's spec already holds the plan's decided texts for the
   three must-decides (Q1: the *Paths* mapping sentence and AT48's
   <letters> "in card seats"; Q2: Build impact (13); Q3: procedure 7's
   destination clause); they are binding. Where the spec and anything
   else disagree, the spec wins.
3. TRACE section "Fold J, slice J3" (`design/TRACE_mr_v0_1.md`, from
   `## Fold J, slice J3` to `## Export per-shape epoch axis fix`): its
   header, **Files**, **Fixtures** (fixture RV is the plan's, measured)
   and *Rows J3 changes*, then the rows your section brief lists.
4. FOLLOWUPS `mr-fold-j3-build` (every `owed-to-build` line), the
   must-decide entries `mr-fold-j3-r4-renumbered-shape-mapping`,
   `mr-fold-j3-r4-member-renumbered-paths`,
   `mr-fold-j3-r4-heir-page-destination`,
   `mr-fold-j3-cross-verb-local-seat-audit`, and the deferred-minor
   entries your section brief names (grep `design/FOLLOWUPS.md`).
5. The lead's row table `/scratch/code/shibboleth/mr-j3-parts/rows.md`
   (row, file, home step, author section): binding. A row you author
   that must home elsewhere: say so in your summary (the lead moves it).
6. J2's plan conventions, for shape only:
   `design/agent-reports/plan-fold-j2-author.md` (in full) and, of
   `design/PLAN_build_fold-j2.md` (785 KB: never read it whole), §4
   (`grep -n '^## 4\.' design/PLAN_build_fold-j2.md`, about 60 lines),
   one GREEN step's head and run block (`grep -n '^### Step 4:'`, read
   about 150 lines from there), and its §6 and §7.
7. The J2 build's lessons (whole-diff r1 0 C / 1 I / 6 M / 5 N, r2 0 / 0
   / 1 / 0; every finding a missing pin on code measured correct):
   **(a)** a rule that reads several inputs had one row for one input, so
   dropping the others left the suite green: in J3 every input a rule
   names gets its own row or its own leg, and you name, per row, the
   one-line mutation it kills; **(b)** "first match" and refusal orders
   between two rules had no row: pin each order the spec states; **(c)**
   an agreement check between two sources needs its disagreeing leg, not
   only the agreeing one; **(d)** toolkit manual texts: value names
   exactly as clap prints them, and no backslash escapes inside code
   spans.
8. The fixtures: `crates/mr-cli/tests/fj3_common/mod.rs` (the lead's;
   binding names), and the helpers it builds on,
   `crates/mr-cli/tests/fj1_common/mod.rs`, `fj2_common/mod.rs`,
   `root_fixtures/mod.rs`, `m11_common/mod.rs`.

## Your worktree

Create your own scratch worktree from the commit your section brief
names, never under `/tmp`, and build there:

```sh
cd /scratch/code/shibboleth/mr-j3-lead
git worktree add --detach /scratch/code/shibboleth/mr-j3-sec-<X> <commit>
cd /scratch/code/shibboleth/mr-j3-sec-<X>
export PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$HOME/.cargo/bin:$PATH
export CARGO_BUILD_JOBS=4 MR_REQUIRE_TOOLS=1
cargo clippy --version   # must print clippy 0.1.85 (4d91de4e48 2025-02-17)
```

Use a POSIX shell for scripts (`bash -c '…'`; the login shell is fish).
Never `--release`; never bare `git stash`; capture each test run once to
a file under `target/gate/` and grep it. Other section authors build in
parallel on this machine: keep `CARGO_BUILD_JOBS=4`. Do not touch any
other worktree; never commit or push in
`/scratch/code/shibboleth/mr-plan-fold-j3` or `/scratch/code/shibboleth/mr-j3-lead`
(the lead's). You may commit in your own worktree (detached) to keep
your state; nothing you commit there is published.

The skeleton (commit `2abac883`, on top of master's code at `cea58b14`,
whose full suite is `4012 tests run: 4012 passed, 35 skipped`, measured
by the lead) adds, as the plan's step 1 lead edits (letter D):
`mr_codec::paths::CardSeatMap` and `CardShape::card_seat_map()` (Q1's
one mapping helper: **every** reader of `member_key_sets` or
`member_paths` that compares with card seats maps through it, by one
rule: compare in card seats, call the shape's evaluator in local seats,
print card seats); `mr_codec::lost` (the input types `SeatRef`, `Item`
with `Item::parse` and `Item::text`, `Held`, `Input`; `Analysis` and
`analyse` as stubs for step L); `mr_codec::lost_text` (empty: the J3
texts' module, each step appending its own section); the fixtures
`fj3_common`; the empty row files `fj3_los.rs`, `fj3_at47.rs`,
`fj3_pages.rs`, `fj3_kits.rs`, `fj3_lost.rs`, `fj3_member.rs`, each
listed in `tests/all.rs`; and the plan-owned spec and TRACE edits for
Q1 to Q3. Cite code by file and function, with the line at your
starting commit, resolved by grep, never from memory or a doc comment.

## What you write

Files in `/scratch/code/shibboleth/mr-j3-parts/` (your **region**; the
lead copies them into the plan, so write them as plan text):

1. `<X>-red.md`: your step-1 (RED) edit blocks: every row your section
   authors, as complete Rust test functions appended to the row's file
   (`#### Edit R<n>: \`crates/mr-cli/tests/fj3_<file>.rs\` (append)`),
   in your number range (section brief); any helper your rows need
   appended to `fj3_common/mod.rs` with a `///` line naming its rows,
   its name prefixed with your letter in lower case and an underscore
   (`v_held_args`), so that sections never collide (never edit the
   lead's items); any existing test J3 rewrites (its new text as a
   `replace` block). Also, as **E** blocks in your range, any TRACE
   row-text fix your measurements force (each with one line: what you
   measured and why the row as written is false), against
   `design/TRACE_mr_v0_1.md`.
2. `<X>-green.md`: your GREEN step, in J2's shape: `### Step <n>: GREEN
   <X>, <title> (letter <X>)`, then `#### Items` (the Build impact items
   and FOLLOWUPS lines it builds), `#### What exists (at <commit>)`
   (grep-resolved citations), `#### What to build` (exact names,
   signatures, order, every text as a literal, every edge case decided;
   it explains the blocks and is not an instruction to write code),
   `#### Rows homed here` (a table: row, what makes it pass, **the
   one-line mutation of the code it kills**), `#### The edits of step
   <n> (letter <X>)` (every edit block), `#### Step <n>'s run` (the
   commands and their expected output, ending with the step checker; the
   lead fills its counts), `#### Stop questions`, `#### Decisions` (each
   "Decided: X" with its consequence; never "Recommend"), `#### Candidate
   J3-PLAN-OPEN questions` (below), `#### Deferred minors` (below),
   `#### New wordings` (any printed wording the spec does not give),
   `#### Not covered` (what your machine checks did not reach), `####
   Machine checks (run by this section's author)` (commands and their
   measured output, each count printed by a command, never hand-counted).
3. `<X>-planowned.md`: text the lead folds into the plan-owned commit
   (spec, TRACE, FOLLOWUPS), each as an exact anchor and its new text:
   every **new TRACE row** you add (lesson (a), (b), (c); a deferred
   minor you decide with a row), in TRACE's table form for section
   "Fold J, slice J3" (`| §5f | L<line> | "<quote from the spec>" |
   <rule> | <Kind> | FJ3 | <name> | |`; the quote must be spec text, the
   lead runs the quote check), and any FOLLOWUPS disposition line. A new
   row is also in your `<X>-red.md` and in your "Rows homed here".
4. `<X>-progress.md`: your progress, kept current (what is done, what is
   next, your worktree's commit), so a fresh agent can resume your
   section from it if you halt.

As your **final action**, write `<X>-summary.md` (at most 20 lines: the
paths, your edit counts, the rows you wrote and added, your measured
run's summary line and checker output, the candidate questions, any ⚠
re-graded minor, and any defect you found in another section's area),
then return only that summary's path and its first three lines.

## Edit blocks

The grammar is `scripts/plan-edits.py`'s docstring: a heading `#### Edit
<ID>: \`<path>\` (replace|insert-before|insert-after|append|delete)`,
then one or two blocks, each opened by a line of four backticks (an
optional language tag) and closed by a line of four backticks alone.
`<ID>` is one capital letter and a number. Your GREEN blocks use your
step letter (V1, V2, …); your RED blocks use `R` and `E` in your number
range. Every FIND or ANCHOR block must occur **exactly once** in the
file as the earlier edits leave it. Prefer short, distinctive FIND
blocks (a function's signature line and the lines you change), so that
another section's edits to the same file do not collide with yours.
`plan-edits.py` never creates a file: a new file is created by a
`touch` line in your step's run block, before its edits (RED's new
files are the lead's).

**Every file change is an edit block** (the brief's rule; J2 allowed a
few prose-described changes, J3 allows none). A file generated by a
committed script (the procedure pages) is generated by a command in the
run block whose output's sha256 the step pins, the script's own changes
being edit blocks; anything else that cannot be an edit block: say why
in the step and pin the change by a named row.

Apply your blocks only with the script, in your worktree:

```sh
python3 scripts/plan-edits.py /scratch/code/shibboleth/mr-j3-parts/<X>-red.md --step R --check
python3 scripts/plan-edits.py /scratch/code/shibboleth/mr-j3-parts/<X>-green.md --step <X>
```

## Rows (every row you author)

- One `#[test] fn <row name>()` per TRACE row, in the file the row
  table gives, and no other `#[test]` in any `fj3_*` file (helpers go in
  `fj3_common`).
- **Every expected text is a literal copied from the TRACE row**, its
  `<x>` filled from the fixtures in the test (a digest, set id, display
  id or card strings from a `Made`, a record from `rec`/`arec`). Never
  build an expected text by calling the code under test
  (`mr_codec::lost_text`, `chain_text`, `error`, `kits`, any `mr` output
  used as its own oracle).
- **Every leg can fail.** For each leg ask: if the rule were broken in
  the most likely way (the text reworded, the refusal not reached, the
  command not run, the step order swapped, one input of several
  ignored), would this assertion fail? Pin exact lines where TRACE says
  "exactly" or quotes a line; pin "no card made" by asserting no "card
  digest:" on stdout; pin an order with an `in_order`-style check of
  line positions. Name, per row, the one-line mutation it kills (a
  mutation you ran where you could; say which you ran).
- **Run what you print.** A row that runs a printed command takes it
  from the run's own output (the text inside its one backtick pair),
  splits it with `fj1_common::shell_words`, fills its CAPITALS and `…`
  exactly as the row says, and runs that, never a hand-written copy.
- A row whose text cannot be written as it says (a fixture command
  refused for a reason the row does not name, a value no output prints,
  two readings): do not adapt it. Measure what you can, write the row as
  TRACE says, and list it under candidate questions or as an E block
  (row-text defect), with the measurement.
- **Every row fails at RED.** At RED the verb `lost-or-stolen` does not
  exist (clap's "unrecognized subcommand", exit 2): a row that checks
  only an exit code of 2 would pass; pin the text too.

## Texts

Every printed text is the spec's words exactly (§5d's convention:
`<x>` filled by `mr`, CAPITALS by the user), as a pure function or
constant with a `///` line citing its spec paragraph, in
`crates/mr-codec/src/lost_text.rs` under your section's heading ("// ----
step <X>: <what> ----"), unless your brief says otherwise (AT47's
command parts belong to `chain_text.rs`, beside J2's `successor_command`).
Wording style is not your concern; wording that is wrong, ambiguous or
unrunnable is.

## Decide, or ask

Where the frozen spec is **silent or self-contradictory**, or a choice
goes beyond the spec, the owner's rulings and the plan's three decided
must-decides, do not choose silently: write a **candidate J3-PLAN-OPEN
question**: the spot (spec line), the question, options A, B (C), your
recommendation and its consequence in plain words, and which rows depend
on it; build your step for the recommended option and say so. A choice
that the spec's text forces, or a placement or name it leaves free that
changes no behaviour, is a **decision** ("Decided: X", with its
consequence) under "Decisions". The owner's rulings (J3-OPEN Q1-Q6,
J3-OPEN-R1 Q1-Q6, J3-OPEN-R3 Q1) are settled: do not reopen them.

## Deferred minors

For each open `deferred-minor` line your section brief assigns you: say
whether your step decides it within the spec (how, which row pins it),
leaves it Minor (why), or must ask (a candidate question). Re-grade any
whose text your step changes; one that is now Critical or Important gets
a ⚠ in your summary. The likelihood test (RULES.md) applies.

## Close J2's classes in your step

- Every remedy or command your step prints: run it (or say why it cannot
  run yet), and check each of its flags against `clap`'s
  `conflicts_with`/`requires` of the verb it names and against every
  early usage check that could fire first.
- Every refusal: place it at its step of *What `mr lost-or-stolen`
  checks, in order*, and pin each order the spec states with a row leg.
- Every successor and addendum form: sibling and seat binding as §5d
  gives them (`--card`, `--no-other-addenda`, `--sibling`).

## The step checker and order

The GREEN steps run in the order **M, L, V, O, G, S, H, K, P** (M
`member --for-spend` mapping and the audit; L the codec `lost.rs`; V the
verb, its checks and the triage frame; O the verdict and the plain-item
lines; G the destroyed items, carriers and gone seats; S AT47; H AT48,
the older-epoch line and "E and S"; K kits and the destination rule; P
the pages). Each step's run ends with the checker printing `step-ok`
when every row homed at or before the step passes and every other test
of the suite passes (only rows homed later may fail). In your worktree
run it as

```sh
python3 /scratch/code/shibboleth/mr-j3-parts/sec-check.py <X> target/gate/<X>.log <X>
```

over a full `cargo nextest run --locked --no-fail-fast` captured once to
`target/gate/<X>.log`; in your worktree only your section's rows (and
those of the sections your base holds) exist. The lead re-measures the
assembled plan.
