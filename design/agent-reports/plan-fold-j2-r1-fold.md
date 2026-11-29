# J2 build plan, review r1 fold

Fold author: Opus (high). Brief:
`refugium-coordinator/coordinator/briefs/plan-fold-j2-r1-fold.md`. Input:
review r1, five slices, persisted in `f1ff3e50` (0 C / 5 I / 24 M / 14 N).

## Outcome

Four of the five Importants are folded: CF I1, AN I1, KP I1 and tail I1.
**front I1 is a STOP:** its ruling needs one more owner decision (below).
The gate passes on the folded plan. All 24 Minors and 14 Nits are
deferred.

## Commits (branch `plan/fold-j2`, each pushed)

1. `88ab0edb`: FOLLOWUPS deferral. Five entries
   `mr-fold-j2-plan-r1-{front,CF,AN,KP,tail}-deferred-minors`, status
   `deferred-minor`, 38 item lines (24 M + 14 N, counted by grep). Each
   line is owned by the J2 plan r2 or the J2 build. The ungraded design
   concerns are listed as the owner's.
2. `421a75f0`, `81dd3981`: WIP checkpoints (CF/AN/KP, then tail).
3. `1493b13d`: the fold, with the gate summary in its message.
4. `a03c05a8`: `design/plan-fold-j2-parts/` removed. The plan equalled
   `assemble.py`'s output at `f1ff3e50`. This fold edited the plan
   directly, so the parts would now rebuild the pre-fold plan. Only agent
   reports name the directory.
5. This report.

## What changed, per Important

- **CF I1** (folded): step 3's checker now reads every `f…` row and keeps
  each failure's last `::` part, the same as steps 2, 4 and 6. The "J1
  checker … the lead's copy governs" parenthesis is deleted.
- **AN I1** (folded): step 5's run prints step 4's block with `S=N`. Its
  Expected line is the reviewer's text.
- **KP I1** (folded): step 7's run prints the full block with `S=P`. Its
  Expected line is the reviewer's text, with
  `4008 tests run: 4008 passed, 35 skipped`. The commit block is
  explicit:
  `git add -A crates scripts design`, the status check, and
  `git commit -m "GREEN P: …"`.
- **Uniform GREEN run blocks** (brief): all six steps now print the same
  block, apart from the step letter:
  - build, fmt, clippy, rustdoc, `cargo test --locked --doc`, nextest,
    the Summary line, `trace-quote-check` and the step checker;
  - step 6 also keeps its exact-name rows run;
  - then a git add / status / commit block.

  A script asserted that the six checker blocks and the six gate blocks
  are identical apart from the letter. Steps 3 and 5 gain doctest and the
  quote check, which also covers CF M1. Step 7's trace line changed from
  `trace exit` to the shared `trace-quote exit` form so all six match. The
  KP fix text had kept `trace exit`: this is the one place I chose
  uniformity over that fix text.
- **tail I1** (folded): edit T18 added. It replaces the manual's "Root-mode
  texts" heir plate check, using the reviewer's old and new text verbatim.
  Also updated:
  - step 9's Expected line: `applied 18 edit(s)`;
  - the author's machine-check line: 18 edits, `365 insertions(+), 17
    deletions(-)`, measured at `fc420d11`;
  - step 9's Items, `manual-msg.txt` and the manual PR body's **After**
    now name fold I's heir plate check (J2 plan Q2).

  `make audit` exits 0 with T18. cspell needed nothing.
- **front I1: STOP**, see below. Nothing for it is in the plan, spec or
  TRACE. Its deferral entry and the progress file say so.

## front I1: STOP (not folded)

**The question.** Ruling A says: whenever AT18 would refuse the addendum
(*No room*, either form), AT21's option (1) is not printed and the line
offers only option (2), the room successor. The spec's existing bullet
*No seat for a new root* (§5e *AT21*) says: in a run given
`--root-letters`, when <seats> is empty and no added seat is one the new
root fills, option (2) is not printed. When both hold, the two rules
together leave AT21 with **neither option**: the line would read "a root
makes seeds at its first card only, so root <n> cannot back a new seat
here, and this set's chain has no room for another shape" plus *No
seat*'s ". A new root would make no seed here: …", with no command at
all. Neither the reviewer's fix text, its sibling sentence nor the
ruling decides this case, so it needs a choice.

**Reachable in the plan's code** (read, not measured): edit A1 (step 4,
A-1) calls `s7.at21(…)` whenever `--root` is given, "whatever the room",
and `At21Option2`'s precedence picks `NoSeatForNewRoot` from <seats> and
the added seats' roles alone, without regard to `eight_shapes` or
`no_room`. Conditions: `--root -` given on an addendum; `--root-letters`
whose letters name only retired cards' seats (every root-made seat
replaced earlier); every added seat a co-signer's or not a role's (or
no added seat); and the chain full (8 shapes, or shapes plus added more
than 8) or out of slots.

**Options for the owner:**
- **(a) recommended:** in that case AT18 prints in place of AT21, as
  AT17 does under *No fresh letter at all*. A new root makes no seed
  there, so the remedy is AT18's plain room successor (line 4), which
  carries no root. One spec sentence: "When AT18 would refuse the
  addendum and option (2) would not print (*No seat for a new root*),
  AT18 prints in place of AT21." One code branch in A1, and a row.
- (b) Keep option (1) in this one case. Its command then meets AT18,
  which names the successor. That is the printed-command failure I1
  objects to, so it contradicts ruling A's intent.
- (c) Print the dead-end line. Not recommended: the user is given no
  command.

**Ready to fold once answered.** These parts follow the ruling as
written, without a choice:
1. Append to the *Eight shapes* bullet, verbatim from the reviewer:
   "Option (1) is not printed (no addendum can add a shape to this
   chain): the line reads "a root makes seeds at its first card only, so
   root <n> cannot back a new seat here, and this set's chain has no
   room for another shape. A new root for the whole set: " followed by
   option (2)'s text from "a room successor (a full move)" on,
   unchanged."
2. Add the sibling sentence for AT18's slots form: "When AT18 would
   refuse the addendum (*No room*, either form), option (1) is not
   printed …", with the same opener and the slots form's usual <file>
   clause.
3. Make these edits as new step Q edits, applied to this branch's SPEC,
   TRACE and FOLLOWUPS. Add a step 0 grep for the new sentence.
4. Rows: `fj2_at21_eight_shapes` gains the reviewer's legs. These are:
   no "Either (1)" and no "funds stay where they are" on stderr; and
   RBA without `--root -` on RB8 exits 1 with AT18's 8-shapes sentence.
   Add a new row for the slots form, for example RB with `--room 0`
   plus RBA with `--root -`, which exits 1 with AT21 and no option (1).
   Add a row for the chosen corner case.
5. Code: in edit A2, `Step7::at21` takes `no_room`, and `at21` in C
   (`chain_text`) gets an input that drops option (1).
6. Build impact (2) gains a line, and so does FOLLOWUPS
   `mr-fold-j2-build`.
7. The FJ2 count goes from 71 to 72 or 73. TRACE Total and every
   nextest count change with it.

**Wording note** (not a STOP, for the owner's eye): in AT18's slots form
the opener "this set's chain has no room for another shape" can be loose.
A chain with spare slots may still fit a smaller shape. "no room for this
addendum" (AT18's own words) is exact in both forms.

## Gate (re-earned by the fold): PASS

The replay ran in a fresh detached worktree of `d7447993` (off `/tmp`),
with toolchain 1.85.0 and `MR_REQUIRE_TOOLS=1`. Each step's `sh` blocks
were extracted from the plan by script and run verbatim, in order. Step
0's worktree lines and step 9's worktree path and base (`fc420d11` in
place of `origin/master`) were substituted; nothing else was. After the
replay I checked that the plan's step 1 to 7 blocks were byte-identical
to the replayed ones. The only edit after the replay was §7's prose.

- **Q and step 0:**
  - Q: 18 edits applied.
  - Step 0: `12`; `1 1 0 4 1 1`; `mk 0.13.0`; fifteen `1`s; E `--check`
    OK.
  - Base: `3938 passed, 34 skipped`; quote check 0 new, 0 stale.
- **RED:**
  - Edits applied: D 9, R 37, E 12.
  - Capture: 519934 B, sha256 `24db0033…bfee`.
  - TRACE: Total 3254 → 3325; FJ2 `71 [0, 34, 0, 33, 3, 1, 0]`; 72
    `fn fj2_`.
  - nextest: `4009 tests run: 3928 passed, 81 failed, 35 skipped`. The
    ten rewritten tests fail and no J2 row passes.
  - Commit block: `unexpected: 1`.
- **GREEN:** each step printed **`step-ok` from its own printed block**,
  with doctest and trace-quote exit 0 and `unexpected: 1`.

  | Step | nextest |
  |---|---|
  | C | 4009 run: 3936 passed, 73 failed |
  | F | 4008 run: 3954 passed, 54 failed |
  | A | 3969 passed, 39 failed |
  | N | 3982 passed, 26 failed |
  | K | 4000 passed, 8 failed; exact-name run 18/18 |
  | P | `4008 tests run: 4008 passed, 35 skipped` |

  At P, `fold-j` exits 0 and both page hashes are as printed.
- **Step 8, as printed:**
  - B: 36 edits applied, with the replay's real hashes. Re-pins listed.
  - Full `cargo nextest run --locked`: `4008 tests run: 4008 passed, 35
    skipped`.
  - These all exit 0: doc, fmt, clippy, rustdoc, vendor-freshness, the
    trace quote check (`0 new`, `0 stale`), its tests, `plan-edits`'
    tests and both identity scripts (`matches`).
  - Rows `9 71`, `71 tests run: 71 passed`.
  - **Regtest** (`scripts/regtest-spend/run.sh`, nix Core 31.1): `31
    tests run: 31 passed, 0 skipped`.
  - TRACE FJ2 rows: `71`.
- **M:** all 3 edits apply (`--check`, stand-in TK values).
- **§2:** `19 True`.
- **Clippy, run exactly as the brief wrote it:**
  `PATH=$HOME/.rustup/toolchains/1.85.0-x86_64-unknown-linux-gnu/bin:$PATH cargo clippy --locked --all-targets -- -D warnings`:
  exit 0.
- **Step 9 at toolkit `fc420d11`:**
  - `applied 18 edit(s) of step T`; no flag missing (`flags-checked`).
  - These all exit 0: guard test, mnemonic build, `make audit`,
    flag-lint (`12 passed, 0 failed`) and pdf.
  - `git status` shows only ` M …45-mr.md`.

The scratch worktrees (refugium replay, toolkit) are removed.

## front I1 fold

The owner answered on 2026-10-16 ("I accept the recommendations").
The rulings:
- The corner case takes answer **(a)**. When AT18 would refuse the
  addendum and option (2) would not print either (*No seat for a new
  root*), AT18 prints in place of AT21.
- The opener uses AT18's own words, "no room for this addendum", in both
  forms.

The fold is in `4c3c9b55`, with the gate summary in its message. The
earlier WIP checkpoint is `53de34a5`.

**What changed**

- **Spec erratum (step Q, now 19 edits).**
  - Q1: the *Eight shapes* bullet gets the reviewer's sentence, with
    "no room for this addendum" in place of "no room for another
    shape".
  - Q1: a new **No room** bullet. Whenever AT18 would refuse (either
    form), option (1) is not printed and the line opens "a root makes
    seeds at its first card only, so root <n> cannot back a new seat
    here, and this set's chain has no room for this addendum. A new root
    for the whole set: ". Option (2)'s text follows, from "a room
    successor (a full move)" on. When option (2) does not print either,
    AT18 prints in place of AT21.
  - Q2: Build impact (2) names both new rows.
  - New Q19: step 7 of *What `create` checks* names AT18's place.
  - The branch's SPEC and TRACE are regenerated as `d7447993` plus the
    19 Q edits. Before the change I confirmed they equalled `d7447993`
    plus the old 18.
- **TRACE (Q3).**
  - `fj2_at21_eight_shapes` now asserts the *No room* form: no "Either
    (1)" and no "funds stay where they are". It gains a leg for the old
    option (1): RBA without `--root -` on RB8 exits 1 with AT18's
    8-shapes sentence.
  - New row `fj2_at21_no_room_slots`, AT18's slots form. RB0 is RB with
    `--room 0`, and RB0A is RBA on it. Its legs are the AT21 *No room*
    line, the old option (1) meeting AT18's slots sentence, and option
    (2) run, exit 0.
  - New row `fj2_at21_no_room_no_seat`, the (a) corner. RS2A8c is RS2A
    with gina a co-signer and eight added shapes. Its legs:
    - stderr is byte-equal to the same run without `--root -` (AT18
      whole), starting with AT18's 8-shapes sentence, with no AT21 text;
    - (run what you print) line 4's command filled: exit 1 with the
      `--hot-cold-seed` refusal, then exit 0 with the flag.
- **Code.**
  - C: `At21In.no_room`. `at21` drops option (1) under one opener and
    `debug_assert`s that it is never given with `NoSeatForNewRoot`.
  - A1 and A2: `Step7::at21(root_made, no_room)` returns `self.at18(…)`
    in the (a) corner.
  - Rows: R300 adds `at21_no_room_line` and `rs2a8_blocks`; R301 holds
    the three rows. The test text is the `cargo fmt` output of a probe
    tree, where all three passed with clippy clean.
- **Bookkeeping.**
  - §4.3: `no_room_slots` homed N (it passes at A, measured, like
    `eight_shapes`) and `no_room_no_seat` homed A.
  - Step 4's row table and §2 gain a row each (**(2) r1-front**,
    closing at N).
  - FOLLOWUPS gains the build line (2) r1-front (Q4 and the branch),
    closed by the new **B37**. Step B now has 37 edits.
  - Step 0 gains two greps (`1`, `1`).
  - WORDING_REVIEW gains J2-W66, the opener.
  - Every count in the plan is from the replay.

**Gate: PASS.** The replay ran from a fresh `d7447993`, with every
step's printed `sh` blocks run verbatim. Afterwards I confirmed the
replayed plan's blocks and all 246 edits are byte-identical to the
committed plan's.

- **Step 0:** markers `12`, then `1 1 0 4 1 1 1 1`.
- **RED:**
  - TRACE: Total 3254 → **3327**; FJ2 **73** `[0, 36, 0, 33, 3, 1, 0]`;
    74 `fn fj2_`.
  - nextest: `4011 tests run: 3928 passed, 83 failed, 35 skipped`. The
    10 rewritten tests fail and no J2 row passes.
  - The three front I1 rows fail at RED, C and F and pass from A.
- **GREEN:** each step printed `step-ok` from its own block, with
  doctest and trace-quote exit 0 and `unexpected: 1`.

  | Step | nextest |
  |---|---|
  | C | 4011 run: 3936 passed, 75 failed |
  | F | 4010 run: 3954 passed, 56 failed |
  | A | 3971 passed, 39 failed |
  | N | 3984 passed, 26 failed |
  | K | 4002 passed, 8 failed; exact-name run 18/18 |
  | P | `4010 tests run: 4010 passed, 35 skipped` |

  The page hashes are unchanged.
- **Step 8:**
  - B: 37 edits applied.
  - nextest `--locked`: `4010 passed, 35 skipped`.
  - These all exit 0: doc, fmt, clippy, rustdoc, vendor, the trace
    quote check (0 new, 0 stale), its tests, `plan-edits`' tests and
    the identity scripts.
  - Rows `9 73`, 73/73.
  - Regtest (Core v31.1.0): 31/31.
  - TRACE FJ2 rows: 73.
- **M, §2, clippy:** M 3 apply; §2 `19 True`; clippy, run exactly as the
  brief wrote it, exits 0.
- **Step 9 at `fc420d11`:** 18 T edits apply; `flags-checked`. The
  guard test, mnemonic build, `make audit`, flag-lint and pdf all exit
  0.

No STOP. The scratch worktrees are removed.
