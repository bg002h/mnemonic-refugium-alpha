r2-edits-r: 0C/1I/2M/2N

# J1 build plan, review r2, slice `edits-r` (§8.3, plan L12239-14925)

Reviewer: Opus, high effort. Read-only on `plan/fold-j1` @ `0cd8c953`.
No scratch worktree was made: the base `mr` on PATH is `0f651aa4`, and
`crates/` is identical between it and `53113fef` (only a test file
differs). I used it for `--help` and clap probes.

Scope:
- R1-R11: fixtures and test-file headers.
- R21-R25 and R31-R58: TRACE edits.
- R41-R44: `chain_text.rs` texts.
- Weighted toward the r1 folds' changes in this slice:
  - R1 `hot_children` asserts.
  - R22's STOP 2 leg.
  - R50's (ii) remedy run.
  - R51 and R42's AT84.
  - R52 (Q6 = C).
  - R58 (new).
  - `NoLetterFor::HotChild`.
- Known gap STOP 1, which I co-own with s4-6.

## Critical / Important

### I-1: known gap STOP 1 is confirmed, graded Important. The cells' successor runs end at step 4's usage refusal (exit 2), never at AT17 (exit 1)

Origin:
- [author e35a06a9; Opus high]: L5006, the
  `fj1_hot_no_free_letter_for_new_parent` cell.
- [fold-Q1-15 eba86fb9; Opus high]: L5026, the
  `fj1_hot_at80_seatless_no_free_letter` cell (R52), which inherits that
  command.
- [r1-stops-fold 6369afdb; Opus high]: R52's STOP 3 leg, also inherited.
- The R52 TRACE text itself (L13625) is correct. It names no
  `--no-other-addenda`.

**Where:**
- Plan L5002 defines `<HS base>` as "`--supersedes <HN>
  --no-other-addenda --network testnet` + the tip +
  `--no-other-cards-on-these-paths` + roles … the same on HS".
- L5006: "The successor: `<HS base> --card <A1> --card <A2> --card <A3>
  --replace @2 --hot-child K:24 --keys @0=B0r0 @1=D1r0`".
- L5026: "The chain and successor of fj1_hot_no_free_letter_for_new_parent
  without `--hot-child K:24`", plus its STOP 3 leg ("the same command with
  `--hot-child E:24 --seeds …`").

**Failure:**
- A-2 item 3 (L3341, step 4, run before step 9 for both chain flags) sees
  that `addenda` is non-empty: A1-A3 are addenda whose `parent_set_id` is
  HS's set id. It also sees `--no-other-addenda` given, so it returns
  `Failure::usage(no_other_addenda_with_addendum(dA1, dHS))`, exit 2.
- That is three runs, each expected to exit 1 with AT17's exact line, and
  each actually exiting 2:
  - `fj1_hot_no_free_letter_for_new_parent` (expected AT17 HotParent);
  - R52's main run (expected AT17 HotChild);
  - R52's STOP 3 leg (expected AT17 HotChild).
- The rows can never go GREEN. A Sonnet implementer who follows the cells
  meets a failing RED it cannot resolve, which is an implementer-must-choose
  stop.
- Its sibling cell L5027 (R58, written in the same fold) already says
  "`<HN base>` with `--no-other-addenda` left out (addenda are given)",
  which confirms the intended reading.

**Related, in the same cells (already deferred, not counted again):**
- s4-6 M-5 (FOLLOWUPS L3359): "A's helper" does not exist. Step A's row
  L4379 builds its chain inline with `fj1_common::create(..)`.
- The cells' "each `--addendum-to HS --card` the earlier ones" gives the
  *first* addendum neither `--card` nor `--no-other-addenda`. That run is
  refused with `addenda_answer_needed`, exit 2. The step A row writes
  `--no-other-addenda` on its first addendum (XA); these cells do not.

**Fix (exact text):**
- L5006: replace "The successor: `<HS base> --card <A1>" with:

  > The successor: `<HS base>` with `--no-other-addenda` left out (addenda
  > are given), then `--card <A1>

  The rest of the command is unchanged.
- In the same cell, replace "(each `--addendum-to HS --card` the earlier
  ones," with:

  > (the first `--addendum-to HS --no-other-addenda`, each later one
  > `--addendum-to HS --card` the earlier ones,

- In L5027, make the same change for HN: "(the first `--addendum-to HN
  --no-other-addenda`, each later one `--addendum-to HN --card` the
  earlier ones,".
- Optionally, close s4-6 M-5 in the same edit: replace "built by step A's
  helper for `fj1_add_no_free_letter_refused` with HS as its base (stop and
  ask if A's helper takes no base)" with "built in the test with
  `fj1_common::create(..)`, as step A's row builds X's".
- L5026 then needs no change, since it reads "the chain and successor of"
  L5006.

## Minor

- **M-1 [author e35a06a9]: `create_output` is not idempotent, but
  `<HN base>`/`<HS base>` include its defaults.**
  - Where: R1 `create_output` (L12533-12547), against §4.1 L5000-5002.
  - `create_output` always appends `--no-other-cards-on-these-paths`
    (unless `--sibling` is given) and `tip_args` (`--height`/`--time`).
  - `<HN base>`/`<HS base>` are defined to include the tip and
    `--no-other-cards-on-these-paths`. A cell's command passed whole to
    `create_output` duplicates both. Clap then refuses it, exit 2. Probed
    at base: "error: the argument '--no-other-cards-on-these-paths' cannot
    be used multiple times".
  - It fails loudly in a test, and `hn1_args` shows the intended pattern.
  - Fix: skip each default when it is already present, as
    `--network` is skipped. Or say at L5002 that a cell's command goes to
    `create_output` without the network, the tip and that flag.
- **M-2 [r1-stops-fold 6369afdb; Opus high]: the spec's HotParent
  condition does not exclude `<P>`.**
  - Where: spec L21459-21462, the plan-owned AT17 bullet. HotParent
    applies "when `--replace @<h>` is given, the hot parent fills no seat
    and `--hot-child` names a letter while none is fresh".
  - Read literally, this covers R52's STOP 3 leg (`--hot-child E:24`, and
    E is <P>), so the spec gives "the hot seat's new parent seed".
  - R52 expects "the hot seat's new child", as step H item 4 (L4775,
    `x != P`) and the clause "in place of AT15's second form" intend.
  - The plan decides it, so the build is safe. But "the plan is the
    defect" when it disagrees with the spec.
  - Fix in the plan-owned spec edit: "`--hot-child` names a letter other
    than <P>".

## Nit

- **N-1 [pre-existing master text, kept by R51]:** R51's command reads
  "`--replace @1 --word1 @1=K1 @1=K1r1 --hot-child B:24`". It has no
  `--keys` (and no `@0=`), so `@1=K1r1` reads as a second `--word1` value.
  The §4.1 cell (L5017) gives the full command, so it governs.
- **N-2 [fold-Q1-15 eba86fb9]:** R56/R57 define "<dAE>, <dA> those
  addenda's digests", where <dA> is *A on NT*'s digest. Elsewhere, fixture
  A is A on N. Using `a(&n).digest` gets AT3 in place of the exact
  expected line, so it fails loudly. Name it `<dA_NT>`.

## Known gap STOP 1 (graded)

Confirmed as I-1 (Important). The proposed fix is correct as far as it
goes: omit `--no-other-addenda` in the two cells. It should also give the
first addendum of each chain `--no-other-addenda` (I-1's fix).

## Check 1: create-input table

Flags were checked against base `--help` (`0f651aa4`, crates equal to
`53113fef`). The flags the plan adds count as existing:
- on `create`: `--addendum-to`, `--supersedes`, `--card`,
  `--no-other-addenda`, `--replace`;
- through `ChainArgs`: `--card` and `--kits-updated` on `address`,
  `member`, `current`, `verify` and `decode`.

| Command (slice row) | Flags | Status |
|---|---|---|
| R1/R10/R11 fixtures (`create`) | `--shapes --seat-map --keys --role --hot-cold-seed --no-fingerprints --accept-typed-letter --horizon --bundle-account --hot-child --hot --first-hot-child --seeds --retire-child --sibling --word1` + chain flags + network + tip | all exist; NT/HSP/X2 were run at base in r1 |
| R23 AT6 rerun | `--addendum-to S --card N` + A's flags (`--no-other-addenda` is correctly kept: N is not an addendum) | ok (M-3 r1, deferred) |
| R35/R36 `address`/`member` | `--card --keys --seat-check --kits-updated` + tip | ok |
| R37/R38 `create`/`decode` | `--horizon --room`; RT carry-over `--supersedes RT --card NT --no-other-addenda --replace @2 --word1 --keys --role --hot-cold-seed` | ok; `--no-other-addenda` is right (NT is no addendum) |
| R39/R40 `address`/`member`/`verify` | `--card --kits-updated --epoch --slot --index --keys --seeds --seat-check --for-spend` | ok |
| R47-R51 `create` (room, carry-over) | `--supersedes --no-other-addenda --room --shapes --keys --hot-child --seeds --retire-child --compromised --sibling --replace --word1` | ok; R51's TRACE shorthand is N-1 |
| R52, `fj1_hot_no_free_letter_for_new_parent` | `<HS base>` + `--card` addenda | **I-1** (exit 2) |
| R53 `create` | `--hot-record --hot-key --hot-parent-passphrase` | ok |
| R54/R55 `create` | as A and the HS room successor | ok |
| R56 `export` | `--card --seeds` + tip | ok |
| R57 `address`/`current` | `--card --kits-updated --epoch --slot --index --seeds --lead` + tip | ok |
| R58 `create` | `--supersedes HN --card ×3 --replace @1 --replace @2 --word1 --keys` (TRACE names no `--no-other-addenda`; the cell drops it) | ok |
| R41 AT4/AT5, R44 AT53 and the check line, `mk encode` lines | `mr address`/`member`/`verify` flags; `mk encode --xpub --origin-fingerprint/--privacy-preserving --origin-path --policy-id-stub` | all exist (`mk encode --help` checked) |

## Check 2: case tables, the rules changed since r1

- **`at17_first` <what>** (R41; step H items 4 and 4b):

  | Case | Output |
  |---|---|
  | Seat(i) | "seat @i" |
  | seatless, `--hot-child` x≠P, every letter named | HotParent |
  | `--replace @h` with the free list empty, otherwise (any `p_seat`, any source) | HotChild |

  Each is decided. The spec wording gap is M-2.
- **AT84 remedies** (R42/R51), each walked literally:

  | Remedy | Followed literally | Outcome |
  |---|---|---|
  | (a) add `--replace @2` | keeps `@2=<X0rec>` | refused by create.rs:2682 "drop its `--keys`", which fails closed; already s4-6 M-6, deferred, re-graded below |
  | (b) drop `--hot-child` | `--seeds` is kept | B fills @0, so it seats |
  | (c) `--room 16 --shapes <file>` | keys re-exported at round 1, including the hot device's record at m/270028'/1'/34' | that record equals the derived key of the kept child X0, so create.rs:2671's comparison passes: runs |
- **AT85 own/below, Q8, Q17 and Q5:** unchanged since r1, which walked
  them. They are decided.
- **R50 (ii)'s remedy:**
  - Floor: X2's B/24/3, so the next index is 4.
  - Named letters: HN gives B, D, J; X2 gives K, L, J.
  - B/24/4's letter is G, measured in r1, and G is free. Decided.
- **R58's AT17 HotChild:**
  - `named` = the cards given (HN: B, D, J; addenda: A, C, E, F, G, H, I,
    K, L, M, N, O).
  - The list is A … O, P being the run's `--word1`. That matches
    `HotInputs.named` (L4724) and spec L21470.
  - The steps before 4b do not fire: item 1 needs `!in_r`, item 2 needs
    `!in_r`, item 3 needs x≠P or a parent replaced, and item 4 needs
    `p_seat` None.

## Check 3: advice lens (new or changed texts)

- AT84, AT85, Q8, Q17 and Q5: as above. Each remedy runs, or fails closed
  and names its fix.
- AT17 HotChild: a refusal with no remedy in J1 (J2 adds the way out).
  It fails closed.
- `kept_hot_child_warning`:
  - It leads to `--retire-child` or `--compromised`, then AT85, then
    `--replace`.
  - R47 runs the first path and R50 (i) the second.
- AT6 (both forms) and AT3: run by R23, R36 and R39.
- `no_path_convention`'s "give `--room`" meets ROOM_WITHOUT_SHAPES. That is
  FOLLOWUPS L3187 M-9 (deferred). Its text is unchanged by the r1 folds,
  so it stays Minor.

## Check 4: run what you print

- **Rows that run the printed remedy:**
  - R23 (AT6 create);
  - R36 (AT3, `--kits-updated <dN>`);
  - R39 (AT6 hand-out);
  - R47 and R48 (AT85 `--replace @2`);
  - R50 (i);
  - R50 (ii): new in r1's fold. It now runs Q14's `--sibling` sentence,
    expecting B/24/4;
  - R51: every AT84 remedy;
  - R53: Q8 and Q17;
  - R54: Q5's first option.
- **Rows that pin text only:**
  - R31 ("ask the sender");
  - R33 (the stub-check failure);
  - R38's first-card `--horizon` refusal;
  - R40 (iii)'s warning;
  - R52 and R58 (AT17 alone; J2 owns the way out);
  - R54's second option ("use seat @1 in a shape");
  - R57's "epoch 1 does not exist".
- **Rows that cannot pass as the cells write them:**
  `fj1_hot_no_free_letter_for_new_parent` and R52's two runs (I-1).

## Derivations of unbuilt legs (gate blind spot)

- R37, R38, R56 and R57 are derived from first-card analogues. r1 measured
  them, and the 6369afdb fold did not change them.
- R38's "0 … 0 (" lines were derived by the Q16 fold in a scratch build.
  They agree with create.rs:3606-3614: shape 0's line prints whenever
  `horizon` is `Some`, while a later shape's line needs an axis, so RT has
  exactly one "horizon: " line.
- R22's STOP 2 leg:
  - `PASSPHRASE_PRICE_NO_FP` and `MINT_WITH_FINGERPRINT` (create.rs:3694
    and :3736) are among S2's 15 `fps_on` reads.
  - The re-mint note's "`--no-fingerprints`" item reads `card.fingerprints`
    (kits.rs:3781).
  - Shapes files are content-addressed (`write_shapes_file`).
  - So the two runs can print byte-equal output. Sound.

## Deferred minors whose text is in this slice (re-graded)

Five of these lie in text the r1 folds changed:
- **s4-6 M-6** (AT84 (a) keeps `@2=`): AT84 changed in 587108a9. Stays
  Minor: it fails closed and names "drop its `--keys`".
- **edits-r N-1** (R22's "N0"): R22 gained the NP leg in 6369afdb. Stays a
  Nit, since the new leg says NP.
- **edits-r N-4** (AT84/AT85 doc line cites): AT84 changed. The doc still
  cites L20893-20898, while the spec is now at L20924-20932. Stays a Nit.
- **edits-r N-6** (`hot_children` collision list): asserts were added and
  the list is unchanged. Stays a Nit.
- **s4-6 M-5** (A's helper): the L5026/L5027 cells repeat it. Stays Minor,
  and I-1's fix can close it.

These are unchanged and stay deferred:
- edits-r M-1 to M-7.
- front M-6.

## Fold accounting

Previous round's fix commits (both Opus high):
- r1 fold 587108a9: no new finding.
- r1 STOPs fold 6369afdb:
  - M-2;
  - part of I-1 (R52's STOP 3 leg inherits the defective command).

Pre-existing in the plan:
- I-1's root, L5006, is author e35a06a9.
- I-1's R52 cell is fold-Q1-15 eba86fb9.
- M-1 is author.
- N-2 is fold-Q1-15.
- N-1 is master TRACE text.

## Design concern (ungraded)

- R58's AT17 lists A … O and says no letter is free for the new child. It
  does not say that P is taken by this run's own `--word1 @1=`, so a holder
  is not told that keeping seat @1's seed would free P for the child.

0 / 1 / 2 / 2
