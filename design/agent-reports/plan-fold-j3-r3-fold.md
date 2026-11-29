r3-fold: 0C/0I/1M/2N

# J3 build plan review r3, slice `fold`

Head `4733f4e4` (branch `plan/fold-j3`). Scope: `git diff 6bd65e6e..16a0fe1e`
(plan, TRACE, FOLLOWUPS) and every passage it touches; fold record
`design/agent-reports/plan-fold-j3-r2-fold.md`. Reviewer: Opus, slice `fold`.

## Progress
- [x] diff read in full (592 lines: plan, TRACE, FOLLOWUPS)
- [x] AT48 / `lost::path_key_words` (G2), H3's `words`, H1 deletion
- [x] H-D2, H1 <path> prose, H stop question, H *Not covered*
- [x] thresh leg (`fj3_compute_renumbered_shape`): ran it, its printed command, and the advice
- [x] `fj3_retired_hot_no_line` HN leg; `fj3_destroyed_item_lines` hot leg
- [x] Kills cells (§4.3, G, V, H tables), §3.1 D20, §7, §2 row, B25, step 11 count
- [x] deferred-minor re-grade
- [x] create-input / case table / advice / run what you print
- Scratch worktree `/scratch/code/shibboleth/scratch-j3-r3-fold` (step 11, `137b7896`) removed.

## What was run (scratch worktree at replay step 11 `137b7896`, one added scratch test, single row)

The thresh card exactly as the leg builds it
(`wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))`, `slots none`,
`delta-blocks 52560`, seat map B,C, keys B0r0 C1r0, N2_ROLES):

| Run | Result |
|---|---|
| `lost-or-stolen <th> ms1@1 --held @0` | exit 0; AT48 exactly the leg's line; AT38 "Not an emergency today. Whoever holds the ms1 plate of C cannot spend any shape alone until height 1,001,000 (shape 0)." (the race is warned) |
| `signer@1 --held @0`, `ms1@0 --held @1` | exit 0; the same "Its 1 of {B, C} path opens to you at height 1,001,000" line |
| `ms1@1 --held none` | exit 0; "No path of it opens to the seeds you hold: tell the holders of its seats." |
| the AT48 command filled: E=0, S=0, THEIR_SEEDS B's words, KIT_PLATES C's plate only (the advice read literally), H=1,000,000 | exit 0; "path 1 of @0, @1: your seeds sign it; opens 2030-03-23 (6 days)"; destination rule printed, no "migrate on spend" |
| the same at H=1,001,000; with both plates | exit 0; "path 1 of @0, @1: your seeds sign it; open now" |
| the same with `--keys` left out | exit 1, "mr: seat @1, letter C: no seed and no plate given: …" (fails closed, names the fix) |

`member`'s own path words ("1 of @0, @1") agree with AT48's "1 of {B, C}".

## Create-input table (commands the fold's text prints or runs)

| Command | Where | Checked | Result |
|---|---|---|---|
| `create --shapes <thresh> --seat-map B,C --keys @0=B0r0 @1=C1r0 --role alice=creator:B --role bob=heir:C` (+ helper's network/tip) | thresh leg | ran | exit 0 |
| `lost-or-stolen <th> ms1@1 --held @0 --network testnet --height H --time T` | thresh leg, TRACE L7045 | ran | exit 0 |
| AT48's `mr member <th> --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` (no `--shape`: one-shape card, H3 `command`) | thresh leg, H-D2, D20 | ran filled | exit 0 |
| the older-epoch line's command (same text) | same run | same command | exit 0 |
| `create --supersedes <HN> --no-other-addenda --role alice=creator:B,K --role bob=heir:K --replace @1 --word1 @1=K1 --keys @0=B0r0 @1=K1r1 @2=<x0 record>` | `fj3_retired_hot_no_line` | equals `fj1_kits.rs` L273-290 verbatim; row passes in the replay | exit 0 |
| `lost-or-stolen <HN> hot --held @0 --card <kept>` | same | replay pass | exit 0 |
| `lost-or-stolen <HN> --destroyed hot --held @0`; `… hot --held @0,@1` | `fj3_destroyed_item_lines` | replay pass | exit 0 |
| step 11's `plan-edits.py … --step B --subst … GH=$G_H …` expecting "applied 25 edit(s)" | step 11 | `<GH>` is substituted; replay log | 25 applied |

## Case table

**AT48 <path> (H-D2 → G2 `path_key_words`)**

| Input | Decided output | Source | Row |
|---|---|---|---|
| a key | its letter ("D", "B") | G2 doc; H-D2 | `fj3_at48_text` |
| a `multi(2,@0,@2)` (renumbered shape) | "2 of {B, F}", not "B and F" | H-D2 | `fj3_compute_renumbered_shape` (RV) |
| `thresh` with a lock child, path {B or C, lock} | "1 of {B, C}" (k′ = k − 1 lock child) | H-D2; G2 doc "k′ its threshold less those" | thresh leg (new) |
| hash | "a hash preimage" (G2; spec §7 *A path in words*) | G2 doc | no AT48 row (old H1 gave no word; unreached either way) |
| `tr()` key path | its internal key's letter | G2 doc | none (§7 lists it) |
| `thresh` of sub-policies, mixed and/or in a `thresh` | G2's parentheses rules | G2 doc; spec §7 *Lists and groups* | AT43's G row reaches "B and 1 of {C, F}"; no AT48 row (§7 lists it) |
| `card.shape(k)` fails | `path_key_words` returns "no key" (was: H3 returned no line via `?`) | G2 block | unreachable: AT48 iterates shapes already read |

Every cell is decided. The spec is met (§5f AT48 "<path> is that path's
keys in summary words"; AT43 the same; §7 *A path in words*): locks are
left out, as "keys" requires.

**`retired_warnings`' `hot` arm**

| Input | Decided | Row |
|---|---|---|
| positional N (no hot seat), `--card S`, `hot` | exit 1 AT79, no "is retired" | existing leg |
| positional HN, live successor keeps the hot child, `hot --held @0` | exit 0, no "is retired" (children agree) | new HN leg; kills M28 alone (mut-results) |
| AH addendum, own base HN | line prints | `fj3_retired_hot_warning` |

**AT50 "seat @<h> (hot): assumed safe"**

| Input | Decided | Row |
|---|---|---|
| HN, `hot` plain or `--destroyed`, `--held @0[,@1]` | no such line (`named` holds the hot seat, L1 `Item::Hot => named.extend(pos_hot_seat)`, lost.rs L625) | new leg; kills `Item::Hot => {}` alone |
| HN, `signer@1 --held @0` (hot not named) | the line prints | `fj3_los.rs` L1521-1526 (the disagreeing leg exists) |

## Kills cells, D20, §7, bookkeeping

- §4.3 (L629, L683, L693) and the G (L7176), V (L4401) and H (L9659)
  tables agree with each other and with `r2-fold/mut-results.txt`: M26
  fails this row and `fj3_destroyed_at43_path_words`; the old H1/H3 walk
  fails this row alone ("2 of {B, C}"); restated M18 fails nine rows,
  among them `fj3_compute_renumbered_shape` and `fj3_at48_shortfall`; M28
  fails `fj3_retired_hot_no_line` alone; `Item::Hot => {}` fails
  `fj3_destroyed_item_lines` alone.
- D20 (a) to (d) match the blocks: `two_seats` stays private and the leg
  inlines its arguments. No `h_path_words` or `h_parts` is left in the
  plan's blocks, TRACE, FOLLOWUPS or the replayed crates (grep).
- §2's new row (H | H), FOLLOWUPS' owed line and B25's old text match one
  for one; step 11 and §7 say 25 B edits.
- Homing: the thresh leg is in a row homed H (AT48 is H's); the HN leg in
  a V row (retired warnings, V); the hot leg in a G row (AT50, G, after
  L's `named`). Each passes at its home step (replay `step-ok`).

## Findings

### Critical
None.

### Important
None.

### Minor
- **M-1 [r2-fold]** `design/PLAN_build_fold-j3.md` L10387-10391 (H's
  *Not covered*, "<path> past the simple forms"): says G2's walk is what
  "G's `fj3_destroyed_at43_path_words` pins for AT43", listing a `thresh`
  of sub-policies and a `tr()` key path. That row reaches `and`, `thresh`,
  "B and 1 of {C, F}" and a lock-child `thresh`, but no `tr()` key path
  and no `thresh` of sub-policies. §7's own bullet (L14453-14456) states
  the gap correctly. Text only; no output changes. Fix: "…G2's walk
  (H-D2); G's `fj3_destroyed_at43_path_words` pins its `and`, `thresh`
  and lock-child forms for AT43, and no row reaches a `thresh` of
  sub-policies or a `tr()` key path in either line; …".

### Nit
- **N-1 [r2-fold]** The thresh leg pins its printed `mr member` command
  as text only (no `h_run`). I ran it (the table above: exit 0, "path 1 of
  @0, @1", destination rule), and other rows run AT48's `--shape`-less
  form, so nothing fails. Optional leg: `h_run(&line, 0, 0, H,
  &[words('B', 0)], Some(&[th.plate(1)]))`, exit 0,
  `h_compromised_member_run`.
- **N-2 [r2-fold]** TRACE L7045's thresh case says "its one AT48 line"
  but leaves out that the fixture's block is `slots none`/`delta-blocks
  52560`, so the run also prints the older-epoch line and "E and S"
  after it. The row's `h_at48_lines` leaves those lines out, so the row is
  right; the TRACE text is incomplete.

## Deferred minors in touched text (re-graded)

| Entry / id | Touched by the r2 fold? | Re-grade |
|---|---|---|
| r1 L M-1 (AT48 alternatives from one path; "on that path") | AT48 <path> text and `words(x.slot, &x.path)` | still Minor: `shortfall` is unchanged, and the path's words now come from the same slot and path |
| r1 HK M-1 (H decisions do not record the one-path alternatives) | H-D2 rewritten next to it | still Minor (no decision line added; no output effect) |
| r1 HK M-2 (`older_epoch`'s per-card `--compromised` unpinned; §7 gaps) | §7's gaps bullet extended | still Minor (still not listed) |
| r1 V M-1 (rows that cannot fail for `retired_hot` index-only etc.) | `fj3_retired_hot_no_line` gains a leg | still Minor; the new leg covers the agreeing child, not the index-only reading |
| r1 front M-4 (five Kills cells name no mutation, incl. `fj3_retired_hot_warning`) | neighbouring Kills cells edited | still Minor (unchanged) |

No other open `deferred-minor` has text in this diff. None is now C or I.

## Outside the slice (Critical only)
None.

## Design note (ungraded)
- AT48 says "Its 1 of {B, C} path opens to you" while C is the stolen
  seed; the same path opens to the thief at the same height. AT38's "Not an
  emergency today … until height 1,001,000" carries the race, so this is
  wording, settled by AT43 and G-D3.
