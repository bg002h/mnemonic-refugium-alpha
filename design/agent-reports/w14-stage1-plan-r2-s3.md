plan-r2-s3: 0C/0I/1M/0N

# W-14 stage 1 build plan, review r2, slice S3: Steps 4-6 (GREEN C, P, L)

Reviewer: Opus, slice S3 of `coordinator/briefs/w14-stage1-plan-r2-slices.md`.
Plan `design/PLAN_build_w14-stage1.md` at `8af937ce` (plan `1e4eb8b4`,
plan-owned edits `497d8f43`, fold r1 `d72f6799`); spec §11.1 at `96fcc847`.
Probed on the r1 controller replay's built `mr`
(`/scratch/cache/w14s1-plan-target/debug/mr`, `mr 0.1.0-dev (db819150)`)
and on my own detached worktree at `db819150` (target
`/scratch/cache/w14s1-plan-r2-s3-target`, a reflink copy). Four probe tests
were added there only. Nothing tracked was edited, and nothing was committed.

**Verdict.** Steps 4-6 (L2030-L3845) did not change in fold r1, and the
replay's code commits C `aeae1e61`, P `c1c8ef1f` and L `d72d8a5f` still
build what the steps say. I re-checked the whole slice against §11.1 Build
impact (5)-(9) and §5e/§5f:
- Every command the build prints, or a page tells the holder to run, runs
  as printed.
- Every `--root-letters` / `--grown` case gives §5e's output or refusal, in
  §5e's order.
- No advice text gives a wrong card, a wrong seat binding or an unrunnable
  command, beyond the spec's settled limits.

New this round: one Minor (a test gap in the parser's `none`-reason order).
r1's M1, M2 and N1 are re-graded below. All stay deferred, and none is C or I.

## 1. Create-input table (printed command vs the built `mr`, run)

Help, re-read this round (`create --help`, `lost-or-stolen --help`,
`child --help`):
- `--root-letters <[N:]L,…>` and `--grown <none>` print §5e's and §5f's help
  texts word for word.
- `mr child --letters <L,…>` takes a comma list of A-P.
- Clap refuses `create --grown none` and `create --root-letters` without
  `--addendum-to`/`--supersedes` with its "required arguments" text (exit 2).

| Printed text (step) | Form | Run by | Result |
|---|---|---|---|
| T8 line, stdout and kit notes (C) | `mr child --check --network N --letters L,… MR1_CARD` | `w14s1_t8_line_names_letters` (RN; R3 roots 1, 2; swapped plate), `w14s1_t8_letters_rule` (J4, hot seat) | exit 0; swapped plate exit 2 |
| Root rehearsal line (C) | same | `w14s1_root_rehearsal_line_names_letters` | exit 0 |
| "has no key" root tail (C) | `mr child --network N --letters L` | `w14s1_has_no_key_root_tail_letters` | exit 0, D's words only |
| RPI, the eight places (C) | §5c's forms | `w14s1_proc_*` (R rows); RPI equals §5c (`fi_help_prints_the_thirteen_procedures_word_for_word`) | as §5c |
| AT28, one command per root (P) | `with root n's plate, mr child --check … --letters … <strings> --card …` | `w14s1_at28_per_root`, `fj2_t21_two_roots`; r2 probe on R3A with values given in reverse order and in lower case | exit 0; commands ascending by root, letters in capitals |
| Successor rehearsal line (P) | `… --letters … MR1_CARD` | `w14s1_successor_rehearsal_line_per_root` (R3S, RS) | exit 0 |
| AT21 option (1), part 1b per value (P) | `create --addendum-to … --root-letters 1:… --root-letters 2:… …` | `w14s1_at21_per_value` | exit 0, R3A's card |
| **AT21 option (2), two roots** (P) | `create --supersedes … --root-letters 1:B,C,D,G,H --root-letters 2:E,F --room 16 --root - --root-first-card --seat-map I,…,P …` | **r2 probe, not in any row**: R3A + `--root -`, the command filled (new root `root_with_letters("IJKLMNO")`, round-1 keys @0-@6, ordinary P at @7, J3's shapes + `multi(2,@0,@7)`) | **exit 0**; AT26b "root-made seats @0 … @6", G31 "2 roots"; new card's line `--root-letters I,J,K,L,M,N,O --grown none`, "1 root" |
| Part 1b, AT47 line 10, root line (P) | `create --supersedes … --root-letters …` | `w14s1_part1b_per_value`, `w14s1_at47_line10_root_letters`, `w14s1_at47_root_line_last_value` | exit 0 |
| Pages (P/L) | `mr lost-or-stolen MR1_CARD … --root-letters …`, page stems | `w14s1_page_*` | exit 0 |
| Later-card line, `create` (L) | `<root values> --grown none` | `w14s1_later_card_line_*`, `w14s1_at26b_values` (RN → RNR) | exit 0, the same cards |
| Later-card line, `mr lost-or-stolen` (L) | `… --root-letters … --grown none` | `w14s1_later_card_line_root_run`; r1 probe R3S2 two roots (AT87, then `--card R3`: exit 0) | as §5f |
| G31, both clauses (L) | "run `create` again with its values/flags as printed" | `w14s1_g31_printed_back` | exit 0 |
| `--grown` reasons (P) | "give `none` …", "give it alone" | `w14s1_grown_*`, `w14s1_flag_grown_none_*`; r2 shell probes | following either text gives a run that is taken |

The full suite on my worktree (4301 rows + 4 probes) passed, 4305/4305,
under the one mutation of §4 below. That mutation touches no row that runs
a printed command.

## 2. Case tables

**`--grown` parser** (r2, shell on the built `mr`, `lost-or-stolen
--height 1 --time 1 --grown <v>`).
- Taken: `none`, `NONE`, ` None `.
- Refused with the parser's text: `x`, ``, `none,none`, `B=@0`, `non e`. The
  text reads "invalid value for '--grown <none>' at position 7 (not echoed):
  give `none`, as …"; 7 is the value's argv index, as §7 *Input and output*
  defines <p>.
- Both match §5e.

**`--grown` repeat order.**
- `mr lost-or-stolen`: `--grown none --grown none` gives "`--grown none`
  names no seed: give it alone" (exit 2) ahead of `--held @x` and ahead of a
  bad positional. With rule 2's values also given, rule 2 prints first. A
  bad `--grown x` is clap's refusal, ahead of everything.
- `create` (r2 probes): RNR without `--root-first-card`, given `1:B 1:D`,
  gives T25 (AT23) first. RA + `--root -` given `1:B 1:B` gives rule 2 (step
  1), not AT21 (step 7). RA + `--root -` given `--grown none --grown none`
  gives the repeat, not AT21.
- All match §5e/§7 step 1 and §11.1 (6) (`rootrun::step1`, `rootrun.rs:126`,
  read).

**Parser and refusals 1-4.** Read in `chain_text::parse_root_letters` and
`root_letters` (L2177, L2313) against §5e.
- <n>: digits only, no sign, no leading zero, 1-15.
- The letters part `none` (any case, trimmed) gets the cut's reason. This is
  checked before <n>, so `x:none` and `16:none` get it too, as §5e words it.
  The rule is unpinned: §4 M1.
- Items are trimmed, letters B-P in either case, and a repeat counts once.
- Rule 1: two bare values, or a bare value beside an `<n>:` value.
- Rule 2: the lowest repeated <n> (`BTreeSet::first`).
- Rule 3: the lowest letter, then the two lowest holders (BTreeMap order).
  The holder pick is pinned by the leg `1:B,E 2:E 3:C,E`. The lowest-letter
  pick is r1 M1.
- Rule 4: the lowest missing number below the top one.
- r1's probe table (about 40 values) stands, since the code is unchanged.

**Union and per-root readers.**
- Only AT28, the successor rehearsal line, G31 and the later-card line read
  `roots()` (`chainrun.rs` `t21_letters` L2295; L1). Everything else reads
  `union()`.
- `t21_letters` names root n with every letter of its value that a seat of
  the new card has, and leaves out a root with none. That is §5e's <root n's
  letters> exactly.
- r2 probe, R3S with only `1:B,C,D,G,H` (root 2 dropped): exit 0. G31 says
  "this set has 1 root", and the line becomes `--root-letters B,C,D,G,H`.
  This is §5e's documented catch, G31 being information only.

**Later-card line** (r1's table stands; r2 adds two cases).
- Values given in reverse order and in lower case (`2:f, e`, `1: h,g,d,c,b`)
  print ascending and in capitals.
- A new-root successor made from AT21 option (2) on a two-root set prints
  only the new root, as "1 root".
- The `if !root_mode` guard in L1 keeps a `--supersedes --root -` run to
  one line. `k_note` asserts one line, so a second line would fail RNR's
  row.

**G31.**
- Values print as part 1b prints them (ascending; a lone `1:` is kept).
- <N> is the number of values.
- It follows AT26b, and it also prints on a run that AT21 refuses later
  (step 6 comes before step 7).
- It is the "none" form without values, and absent on a first card.

## 3. Advice lens

Each new or changed text was followed literally:
- T8, the rehearsal lines and the "has no key" tail.
- RPI's eight places. "LETTERS as at step 2/3", "your notes' rehearsal
  line", "another root's plate exits 2" (shown above).
- AT87c, AT26b, G31, AT28, the successor rehearsal line.
- AT21 option (1) and (2). Option (2) with two roots was run end to end this
  round, which no row does.
- AT21's form without `--root-letters`. Adding the line's values makes it
  print option (2)'s command.
- The required-`--root-letters` text, AT34, AT87, the gone seat's <why>,
  AT47 line 10 and the root line.
- The later-card line (both verbs), the pages and both `--grown` reasons.

None gives a wrong card or a wrong seat binding. Kits made before stage 1:
- **One-root kits.** The old line, `--root-letters <union>` without
  `--grown`, still runs: a later card without `--grown` "runs as before".
  A root of two or more letters is "re-make it" (§5c; RF L97).
- **Multi-root kits.** The bare union is read as one root, so AT28 prints
  one command that exits 2 with every plate. This is spec-settled (r1 M7;
  no real card). Whether §3.3's "no printed command fails as printed" holds
  is S1's question (see the last section).

Settled spec texts I relied on and did not grade:
- AT21's "replaces every seat root 1 made (@0, …, @6)" on a two-root set,
  where root 2 made @2 and @4. <n> is the first `--root -`. r1 lists it as
  settled.
- AT87c's "or leave <L> out" with per-root values (spec r1 M1, deferred).
- The swapped-plate exit 2 (spec r1 M2).

## 4. Findings (new this round)

### M1 [plan] The `none` reason's precedence over a bad <n> is unpinned

Location:
- §8.2 `w14s1_root_letters_none_refused` (plan L9323), and its TRACE row
  (plan L13689/L13694; TRACE L7221). Its legs are `none`, `NONE`,
  ` none `, `1:none` and `2:None`, all with a valid <n>.
- §5e (L22355-L22362) gives the cut's reason to any value whose letters
  part (the whole value, or what follows its first `:`) is `none`, so it
  covers `x:none` and `16:none`. The build does this: the check at
  `chain_text.rs:2184` runs before the <n> match. r1's probe got the cut's
  reason for `x:none`.

Shown: at `db819150` I moved the `none` check (L2184-L2186) below the <n>
match (L2187-L2196). `cargo nextest run --locked --no-fail-fast` then gave
**4305 tests run: 4305 passed** (4301 + 4 probes). The mutant prints
"give root letters B to P, …" for `16:none`.

Minor (RULES likelihood test):
1. It fails closed: both texts are usage refusals with exit 2, and both
   point the holder to the later-card line.
2. No printed command fails.
3. It needs two slips in one value: an invalid <n> (`0`, `16`, `01`, a
   non-digit) and a letters part of `none`, which no kit prints.

It is the same class as r1 M1.

Fix:
- In §8.2's `w14s1_root_letters_none_refused`, after its first loop, add:
  ```rust
      for bad in ["16:none", "x:none"] {
          let a = with_root_letters(&ra_args(&rn, &[]), &[bad]);
          let p = p_pos(p_value_at(&a, "--root-letters", 0));
          p_parser(&create_out(&a, ""), &p_root_letters_parse(p, P_NONE_REASON));
      }
  ```
- In the row's Rule cell, append "; RA's command with `16:none` and with
  `x:none`: the same reason (the letters part decides, before <n> is read)".
- In §4.5, add "**P.3b** chain_text.rs:2184: the `none` check moved below
  the `<n>` match".

## 5. Re-grades (RULES: deferred minors whose text the fold touched)

Fold r1 changed none of Steps 4-6. Its §5-intro hunk (L853-L867) sits
directly above r1 M2's lines but does not change them. I re-grade r1 M1 and
M2, which the fold report lists among the duplicate groups.

- **r1 S3 M2** (= S1 M4 = S2 M2 = S4 M-2), the checker's name.
  - Now at L883, `python3 design/plan-w14s1-check.py $S target/gate/$S.log`,
    and L887, "(written by step 1, edit R1)". Step 1 writes
    `design/w14-tools/stage1steps.py` (edit R209, now L13144), and every
    step block runs that path: L1195, L1730, L2053, L2308, L3668.
  - The fold's new rule ("Run each `sh` block whole …") covers `sh` blocks
    only. L873-L884 is a `text` block, and L885 says "each step's block
    spells them out with its letter".
  - A Sonnet that ran it anyway would get "can't open file" and stop.
  - **Stays Minor.** The fix is unchanged; only the lines moved (L865 →
    L883, L869 → L887, R209 → L13144).
- **r1 S3 M1** (= S1 M2), the "lowest" picks in rules 2 and 3. Code and
  tests are unchanged, and r1's mutants still survive by construction.
  §4.5's current P.5 (L759) and P.6 (L760) mutations do not cover the pick.
  **Stays Minor.** The fix is r1's, with lines now L9356/L9368 (tests) and
  L759/L760 (§4.5).
- **r1 S3 N1** (a lone `1:` in the later-card line and G31, unpinned): the
  text is untouched. It stays a Nit.

## 6. Sonnet-proof procedure in Steps 4-6

Each `sh` block sets no variable and reads none. Each needs only §5's `cd`
and the two exports, and spells out its letter. The run blocks (L2042,
L2295, L3657) and commit blocks (L2058, L2313, L3673) each run whole in a
fresh shell.

The Expected lines match the fold replay:

| Step | Edits | Files | Summary |
|---|---|---|---|
| C | 13 | 4 | 4194 passed / 107 failed |
| P | 71 | 14 | 4279 / 22 |
| L | 7 | 4 | 4301 / 0, `nextest exit 0` |

- Each step ends `step-ok`, and the two TRACE lines are unchanged since
  step 1.
- Step P's pages SHA-256 is pinned.
- D6's "9 changes, the header and the eight places" counts the 8 edit
  blocks C6-C13, with C11 covering two places.
- No stop point is unreachable.
- The commit-message placeholders are named.
- `git add -A crates scripts design` covers every path P touches (incl.
  `scripts/api-stub*`).

## Outside this slice (ungraded)

- S1 (§3.3 vs `w14s1_at28_root_off_card_not_named` exit 2): the exit-2
  command prints only when a multi-root set is given the bare union. That
  happens with a pre-stage-1 multi-root kit, which RF L97 says does not
  exist for real, or with a holder's copying slip, which G31's "this set
  has 1 root" flags. I leave the grade to S1.
- Cleanup owed: the `rm -rf` hook blocked removing
  `/scratch/cache/w14s1-plan-r2-s3-target` (a reflink copy, `du` 17G) and
  `/scratch/cache/w14s1-plan-r2-s3/`, which holds four logs:
  `probe1-3.log` and `mutN.log`. The probe worktree was removed with
  `git worktree remove`.
