r1-S: 0C/1I/1M/1N

# J3 build plan review r1, slice S (Step 7, §8.7: AT47 and `--sibling`)

Plan `design/PLAN_build_fold-j3.md` at `ad0b5ec8`, lines 8267-9279 and 19082-20576.
Reviewer: Opus, high. Scratch worktree `/scratch/code/shibboleth/scratch-j3-r1-S` (removed after),
with the plan's D, R, E, M, L, V, O, G and S edits applied by `plan-edits.py` (all applied clean).

## Progress
- Done: Step 7 and §8.7 read in full; spec §5f AT47, §5d *Changed seats and rounds*, *Fresh letters*,
  *Keys and AT76* read; the S rows run at S (all 26 S rows, plus V's two S-homed rows, pass; the
  only failures in `fj3_at47.rs` are rows homed H); four probes and one mutation run (below).
- Not done: G's three S-homed rows were not separately re-graded (their AT47 legs are the paths
  `fj3_at47_r_sources` and `fj3_at47_addendum_form` cover).

## Findings

### I-1 [author; the rule is the frozen spec's §5f *Letters*, pre-existing]: AT47 prints a successor command that `create` refuses because the new hot child has no free letter

- Location: plan 8373-8384 (S3 step 5, `need`) and 8616-8634 (the S3 block, `need` and the
  AT17 test); spec §5f *AT47*, *Letters* ("When fewer letters are free than the step needs").
- What goes wrong: when `@<h>` is in <R> (H-K, H-S and H-N), the successor makes a new hot child,
  and that child's letter must also be fresh. §5d *Fresh letters* AT17 says `create` refuses with
  "no letter is free for the hot seat's new child" when every letter is named by a card given or
  by the run's `--word1`/`--seeds`. S3's `need` counts the seats of <R> but `@<h>`, plus one for
  H-N's <P'>, and never counts the hot child. So when the free letters number exactly `need`
  (zero for H-K), AT47 prints a full command and line 7, and the command fails as printed.
- Measured (probe test in the scratch worktree; HS plus `s_hs_chain`'s three addenda, so all 16
  letters are used; `hot --held @0,@1`): AT47 printed the H-K hot line and "then run this:
  `mr create --supersedes … --replace @2 --hot-child E:24 --retire-child E/24/I …`". Run with
  `--retire-child` left out and "…" = `--seeds <E's words> --keys` for every kept seat, the roles,
  `--no-other-cards-on-these-paths` and the tip, it exited 1 with "mr: no letter is free for the
  hot seat's new child: a set has 16 letters (A to P), … see `mr procedure
  a-new-set-when-letters-run-out`. …". H-S and H-N have the same gap whenever the free letters
  equal `need`: <P'> takes the last free letter and the hot child has none.
- Grade: Important. The tool fails closed (`create` refuses and names the way out), but a printed
  command fails as printed. Unusual conditions: (1) a chain that has used 16 − `need` letters,
  and (2) a hot seat in <R>. Under the likelihood test that still stays I.
- Fix (plan-owned erratum plus the S3 block):
  - Spec §5f *Letters*, append: "When `@<h>` is in <R>, the step also needs one free letter for
    the successor's new hot child (§5d *Fresh letters*: the child search takes only a fresh
    letter); when none is left after the seats and <P'> take theirs, AT17 prints with "the hot
    seat's new child" last in <what>."
  - S3: `let need = seats.len() + usize::from(new_parent) + usize::from(hot_replaced);`, where
    `hot_replaced` is `h.is_some_and(|h| a.replaced.contains(&h))`. The short test becomes
    `pool.len() < need`. `at47_short_what` gains a third argument `hot_child: bool` that appends
    "the hot seat's new child". Also add a row `fj3_at47_letters_short_hot_child`, built on HS plus
    `s_hs_chain` with `hot --held @0,@1`: after "next:" there is one line, AT17 "no letter is free
    for the hot seat's new child: …", and no "then run this".

### M-1 [author]: no row checks the root line's condition (i) through `--destroyed root`
- I mutated S3 so that `root_named` ignores `--destroyed root` (`let root_named =
  run.plain.contains(&Item::Root);`). The result was the same 186 fj3 tests run with the same 41
  failures as the unmutated tree, so the mutation survives. The code's behaviour is correct:
  probing RN with `--destroyed root --destroyed signer@0 --destroyed signer@1 --root-letters B,D
  --held none` prints the A skip (C, E) and the root line. Add that probe as a leg of
  `fj3_at47_root_line_conditions` (lesson (a): one row per input a rule reads).

### N-1 [author]: S-D2 and the S3 step-4 prose say `compromised` means "named plain by a letter item"
- `SeedAnalysis::compromised` also holds for a root-made seed when `root` is named plain. A
  seatless parent can never be root-made, because the verb refuses a `--root-letters` letter that
  fills no seat (probe: "`--root-letters`: letter E fills no seat of the cards given …"). The two
  readings therefore never differ. This is a prose fix only.

## Mandatory checks

**1. Create-input table** (commands this slice prints; flags against `create`/`lost-or-stolen` as built at S)

| Printed command / form | Run by | Result |
|---|---|---|
| Line 8, carry-over, part 4 (`--replace @i --keys @i=KEY --word1 @i=WORD1`) | `runs_carry_over`, `chain_flags` (with `--card A`), `sibling_letter` | exit 0 |
| Line 8, H-K (`--hot-child B:24 --retire-child B/24/I`) | `hk_runs` (left out), `hk_runs_retire_child` (I=1) | exit 0 |
| Line 8, H-S (`--hot-child A:24 --first-hot-child A`) | `hs_runs`, `root_line_hot_parent` | exit 0 |
| Line 8, H-N | `hn_runs` | exit 0 |
| Line 8, room (`--room 16 … --shapes <file>`) | `room_successor` | exit 0 |
| Line 8, part 1b `--root-letters` | `root_line_runs`, `part1b_without_root` | exit 0 |
| Line 9, root form (`--root - --root-first-card --seat-map …[,hot]`) | `root_line_runs`, `root_line_hot_parent`; my probe of a mixed <R> (root-made @0 and @1, plus ordinary @2, positional addendum) | exit 0 |
| Line 8 with three `--card` addenda (`root_line_conditions` (iii)); retired positional card as `--card` (`chain_flags` first leg) | text only | not run (the same J1/J2 forms run elsewhere) |
| Line 8 when the free letters equal `need` with `@<h>` in <R> | none | **fails**: I-1 |
| Line 2a: rerun `lost-or-stolen … --sibling <card>` | `sibling_letter`, `sibling_hint` | exit 0 |
| Addendum form: rerun with `--card <base>` | V's `fj3_addendum_needs_base` (`hot` leg only); my probe (`ms1@2` on an addendum with `--card RN`) | exit 0, AT47 command printed |
| `mr procedure a-new-set-when-letters-run-out`, `the-root-plate-is-stolen` | page list row `fj3_pages.rs` | names exist |

**2. Case table**
- <R> empty → no AT47: `addendum_form` (`mk1@2`) and `fate_triggers` (`--destroyed hot`; one carrier). Decided.
- AT7, then check 3, then addendum: S-D3 decides the order. The case where AT7 and check 3 both hold has no fixture (declared under *Not covered*).
- Letters short: for seats this is decided, and so is H-N's <P'>. For the hot child it is **not decided** (I-1).
- Parent's fate: H-K, H-S and H-N each come from every trigger, and the seatless kept parent too. All decided, with rows. H-R is decided by S-D8 but has no fixture (known gap, M8).
- Root line (i), (ii) and (iii), and <list> not empty: each has a row except (i) through `--destroyed` (M-1).
- Line 2a: printed with no `--sibling`, absent with `--sibling`, absent when lines 3 and 4 do not print. Decided, with rows.
- Line 6 on a room successor covers every live seat but `@<h>`, at the round `round_on` computes. Decided, with a row.
- Chain flags: order given, copies once, `--no-other-addenda`. Decided, with rows.

**3. Advice lens**
- Line 2a: run, and correct.
- Line 8's consent clause and the `--retire-child … I` instruction: run with I left out and with I = 1.
- Line 9: run in each form.
- Line 10 (J2's wording): text only. Its literal route is "add `--root-letters` after `--no-other-addenda`". That is equivalent to `part1b_without_root`'s command, which runs.
- AT47_CHECK3 and AT17 point to an existing page.
- The addendum form's rerun works.
- Under seed theft and lost devices alike, the one failing path is I-1.

**4. Run what you print**
- Text-only rows: `fj3_at47_text_carry_over`, `hk_text`, `hs_text`, `hn_text`, `root_line`, `letters_short`, `at7_form`, `check3_form`, `r_sources`, `fate_triggers`, `root_line_conditions` and `letters_short_new_parent`. Each has a `_runs` sibling or another running row for its command form, except the three-`--card` and retired-positional forms noted above.
- `fj3_recipe_hot_command` runs §7a's `lost-or-stolen` command but not the `create` it prints. `hk_runs` runs that same `create`.

**5. Deferred minors (this slice)**
- `mr-fold-j3-spec-r1-deferred-minors` M-8, AT47 part: closed by `hk_runs_retire_child`. Agreed.
- `mr-fold-j3-spec-asides` A2: closed by Q7 C+ and its two rows. Agreed. The rows pass at S.
- `mr-fold-j3-spec-r3-deferred-minors` M-4, the `hot`-line half: remains Minor. Agreed.

**6. External facts:** the BIP-39 ranges in the rows' literals (A abandon…avocado, C cactus…copper, D copy…divide, E divorce…exit, H hybrid…lend, I length…morning, J mosquito…paper, P useless…zoo) match the output of the build (`mr` reads the vendored list).

## Design concern (ungraded)
- Line 10 tells the holder to add `--root-letters` to `create`. AT47's own letters (the A skip and the root line) are only right when `--root-letters` was given to `lost-or-stolen`. Pointing the holder to rerun the verb with it might serve them better.
