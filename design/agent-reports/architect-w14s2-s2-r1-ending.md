architect w14s2-s2-r1-ending: 3 answered; 2 prior rulings changed (S21's ending; S17-as-W103's warning wording and <e'> bound)

# Architect: W14S2 S2 spec, the create/upgrade boundary-line ending after r1

Inputs: spec worktree `/scratch/cache/w14s2-s2-spec` at f5c92131, §16 items 4-5
(L37215-37320), E68 (`SPEC_ERRATA_mr_v0_1.md` L15410 on), reviews r1-s1 I-1
and r1-s2 I2/I4/"Design concern". W103 ("I agree. Drop it.") binds and is not
changed. Build: detached worktree `/scratch/cache/arch-s2r1-wt` at f5c92131,
cargo 1.85.0 (toolchain pin 1.85.0), `cargo build --locked -p mr-cli`, target
`/scratch/cache/arch-s2r1-target`. Both were removed by exact path afterwards.
Fixture words were expanded from the spec's `fixture:` lines by a scratch script.

## What I checked by running it (all at f5c92131)
- `create VX TIP INPUTS` (VX from s2 I2): rc 0, "earliest epoch ... (≥ 30 days): 0".
  The card it prints is the same as s2's CARD_VX, compared as a string.
  `create VD TIP --preset none --delta-blocks 16384 SEATS` (s1's small-Δ card): rc 0, floor 0.
- Hand arithmetic, B(e) = A_j(e) − O_i. VX: B(0)=264,465, B(1)=317,025 (≤ tip
  323,000), B(2)=369,585, so e'=2. VD: B(3)=322,212 ≤ tip, B(4)=338,596, so e'=4.
  V, VL and VEB: B(1)=423,740. VS9: B(1)=425,560−56,940=368,620. VC60 and VC65: B(1)=371,180.
  `date -u -d @1761391100` gives 2025-10-25, VX's reached date (1,793,000,000 − 58,535·540).
- `mr address` at the epoch each new line prints. Every run below had rc 0 and no `mr:` line:
  V AT_B `--epoch 1` (and `--change`), deadline 480,680; VX TIP `--epoch 2`, member (2, 0),
  deadline 435,120; VD TIP `--epoch 4`, deadline 395,536; VCR TIP `--epoch 1`;
  V `--height 423739 --time 1854043400 --epoch 1` (last block the V line allows);
  V `--height 423740 --time 1854044000 --epoch 2`. `address CARD_VX TIP --epoch 1` also
  has rc 0, but in that epoch the order has already flipped (s2 I2 holds).
- `current CARD_V --height 423740 ... --lead 30d` answers "slot 0: epoch 1", and
  B(1)=423,740 is at or below that tip. Under item 5, `current` warns there and
  names `--epoch 2`, so "follow `mr current`" from B' on gives the right epoch.
- `current` names paths by their keys: "path @2 opens about 355 days ..." (V AT_B,
  VCR TIP, VX TIP). It prints no "spending path <n>" numbering anywhere.
- e_hi is a real bound: `address CARD_V TIP --epoch 11` gives rc 1 with "mr: epoch 11
  is beyond the heir's default scan: e_hi = 10 ...". I did not get e' past e_hi:
  `--delta-blocks` 420,480, 525,600 and 1,000,000 cards still scan "epochs 0 … 1",
  and `--epoch 1` gives rc 0. I have not proved it cannot happen, so the rule
  below adds an explicit bound (Q1).

## Q1. The item 4 line's ending
**Answer.** Define <e'> as follows: the smallest epoch of slot 0 greater than <e>,
up to slot 0's last valid epoch and e_hi at the run's tip, whose boundary
B_0(e') is above both <B> and the run's tip, or that has no boundary. The
line then ends in one of three forms:
- (a) <e'> has a boundary <B'> = B_0(e'), printed with thousands separators: ", so for a coin deposited from then on pass `--epoch <e'>` to `mr address` before block <B'>, and from block <B'> on follow `mr current`"
- (b) <e'> has no boundary: ", so for a coin deposited from then on pass `--epoch <e'>` to `mr address`"
- (c) no <e'> exists: the line ends at "after() date" with no clause after it, as item 5's no-remedy warning does. This replaces ", and slot 0 has no later epoch".

Yes to the bound, and it is written "before block <B'>" rather than s1's
"until block <B'−1>": the holder compares it with the `--height` they pass to
`address`, with no off-by-one to work out. Yes to the pointer, as "follow
`mr current`".

**Why.** The old ending printed `<e+1>`, and that is wrong in two ways (s1
I-1, s2 I2). First, on VX at the tip it names an epoch whose order has
already flipped. Second, every kit note goes stale from B(e+1) on, and kit
notes are kept for years. Both cases are wrong results, since following the
printed advice gives the flip the line warns about, so the ending has to change.
- A bound with no pointer would leave the holder with no next step. A pointer
  with no epoch would add a `current` run to every deposit made before <B'>.
  Printing <e'> together with the bound costs the fewest holder steps.
- `current`'s j is any `after()` path, a superset of the heir-only j used here,
  so its boundary is never later. From <B'> on it either warns and names an
  epoch (item 5), or answers an epoch whose boundary the tip has not reached.
  Either way "follow `mr current`" is right.
- The threshold is max(<B>, tip) and not the tip alone. When the boundary is
  not yet reached, the range the advice covers starts at <B>, so <B'> has to
  lie above it (s1's condition). When the boundary is reached it is the same
  as item 5's rule.
- I added the e_hi bound because `address` refuses an epoch past e_hi
  (measured above), and a printed epoch that `address` refuses is a command
  that fails as printed. On every fixture the bound changes nothing.
- Form (c) was a tie: either ending is true. Silence is shorter, and it matches
  item 5's decided no-remedy form. The old text "slot 0 has no later epoch"
  is false when later epochs exist but every one of their boundaries is
  already reached.

**Fixture texts.** The ending for V, VL (upgrade) and VEB is ", so for a coin
deposited from then on pass `--epoch 1` to `mr address` before block 423,740,
and from block 423,740 on follow `mr current`". VS9 is the same with 368,620,
and VC60 and VC65 with 371,180. VX gives `--epoch 2` and 369,585. VD (not
rowed) gives `--epoch 4` and 338,596.

## Q2. Every place that changes (fold needed: one spec fold, plus E68 and FOLLOWUPS)
1. §16 item 4, the *In `create` and `upgrade`* template (L37243). Replace the
   ending with `<ending>` and add: "<ending> is one of *Ending*'s three forms".
   In the V example (L37247), use V's form (a) text from Q1.
2. *Ending* (L37252-37259). Replace the whole paragraph. It is no longer a
   change note, and it drops the stale e_hi reason:
   "*Ending* (S6, S21, r1). <e'> is the smallest epoch of slot 0 greater than <e>, up to slot 0's last valid epoch and e_hi at the run's tip, whose boundary B_0(e') is above both <B> and the run's tip, or that has none (item 5's <e'> with <B> added; `address` refuses an epoch past e_hi). The line ends (a) when <e'> has a boundary <B'> = B_0(e'): ", so for a coin deposited from then on pass `--epoch <e'>` to `mr address` before block <B'>, and from block <B'> on follow `mr current`"; (b) when it has none: ", so for a coin deposited from then on pass `--epoch <e'>` to `mr address`"; (c) when no <e'> exists, at "after() date". Following `mr current` means passing the epoch its boundary warning names (item 5), or the epoch it answers when it prints none; its j is any height-`after()` path, so it warns no later than this line's heir-only boundary. On every fixture but VX, e' = e + 1; on VX at the fixtures' tip B(1) = 317,025 is at or below the tip and e' = 2. Forms (b) and (c) are unrowed: (b) needs a later epoch with no boundary, and (c) needs every later epoch up to slot 0's end or e_hi to be past its boundary at the tip."
3. *Reached boundary* (L37265-37266): use the VS9, VC60 and VC65 form (a) texts
   from Q1. L37269: change "pass `--epoch <e+1>`" to "pass `--epoch <e'>`".
4. The six boundary rows (L37461, 37488, 37496, 37504, 37512, 37520). In each
   `stdout-has:`, the text from ", so for a coin" onwards becomes that card's
   form (a) ending from Q1.
5. Add s2 I2's VX fixture and row `w14s2s2_boundary_create_line_skips_passed_epochs`
   (RED). Its `stdout-has` is s2's text with the ending "... pass `--epoch 2` to `mr address` before block 369,585, and from block 369,585 on follow `mr current`".
   Add the GREEN advice row `w14s2s2_boundary_skip_advice_address_runs`, with cmd
   `address CARD_VX TIP --epoch 2 --slot 0 --index 0 --seeds MS1_A MS1_H MS1_I MS1_P`,
   exit 0, `stdout-has: member (2, 0): chain 68, receive chain; shape 0 (id f1d98888)`,
   and `stderr-lacks-part: mr: ` (I ran this command: rc 0). The counts and the
   (P) and allowlist treatment follow s2 I1/I3, which is the fold's own
   work. This row is a (P) partial-command-advice row.
6. Item 5's <e'> definition (L37295-37297): add "and e_hi at the tip" after
   "up to the slot's last valid epoch". The values do not change.
7. E68. In item 3 (entry L35-37), the ending text becomes "… pass `--epoch <e'>` to `mr address` before block <B'>, and from block <B'> on follow `mr current`" (forms (b) and (c) as in §16), and ", and slot 0 has no later epoch" is struck. In item 4 (L44-48), change the warning text as Q3 says and add the e_hi bound. In the "Fold 4b" paragraph (L99-101), keep its record of what fold 4b did, then append: "Review r1 (s1 I-1, s2 I2) found that `<e+1>` can name an epoch whose boundary the tip has reached, and that it goes stale from B(e+1) on. The ending is now §16 item 4's <e'> form, with a bound "before block <B'>" and "follow `mr current`" after that. Form (c) replaces ", and slot 0 has no later epoch"." Also fix s1 N-5: write "E68 item 3's (§16 item 4's) line".
8. Build impact (7) and FOLLOWUPS (7): add the VX row. Build impact (9) at
   L37792, and FOLLOWUPS (9): S21 becomes "item 4's endings (b) and (c)" in
   place of "the 'no later epoch' ending, for e+1 past slot 0's last valid
   epoch". Build impact (5) needs no text change: its "item 4's line with its
   ending" now covers the new form.
9. Coverage (L37705 on): map the VX row as "item 4's <e'> past an epoch whose
   boundary the tip also reached". Under "Not rowed", list forms (b) and (c).
   s1 M-3's stale "or later" clauses go in the same edit.

## Q3. Path naming in `current`'s warning and in the create line
**Answer.** Each output names a path the way the lines printed around it do.
The `create` and `upgrade` line keeps "spending path <n>", because it prints
directly under the kit notes' own "spending path n: @k (name) …" lines. Item 5's
`current` warning switches to `current`'s <keys> naming, the <keys> of §7
`current`'s `older()` lines ("path @2 opens about …"). The template becomes:
"warning: if path <keys_j> is an heir's: at slot <s>, epoch <e> passed its boundary at block <B>: a coin deposited now opens path <keys_i> no earlier than path <keys_j>'s after() date; to keep path <keys_i> first, pass `--epoch <e'>` to `mr address`"
The no-remedy form stops at "after() date". The `Boundary { path_i, path_j }`
typed field keeps item 2's numbers, so the typed API does not change.

**Why.** `current` prints only "path @k" (measured on V, VCR and VX). An heir
running `current` without the kit notes cannot map "spending path 3" to a
key, which is s2's "Design concern". A kit holder reads "spending path 3: @2
(bob)" in the notes and can map either name. So naming by keys costs the
holder no step and removes one. Changed texts:
- `w14s2s2_current_no_seats_warns` `stderr-has` (V AT_B): "warning: if path @3 is an heir's: at slot 0, epoch 0 passed its boundary at block 371,180: a coin deposited now opens path @2 no earlier than path @3's after() date; to keep path @2 first, pass `--epoch 1` to `mr address`"
- `w14s2s2_current_creator_after_no_seats_warns` (VCR TIP; j = @1's `after(375560)`): "warning: if path @1 is an heir's: at slot 0, epoch 0 passed its boundary at block 318,620: a coin deposited now opens path @2 no earlier than path @1's after() date; to keep path @2 first, pass `--epoch 1` to `mr address`"
- s2 I4's `w14s2s2_current_skips_passed_epochs` (VX TIP): "warning: if path @3 is an heir's: at slot 0, epoch 0 passed its boundary at block 264,465: a coin deposited now opens path @2 no earlier than path @3's after() date; to keep path @2 first, pass `--epoch 2` to `mr address`"
- The same change applies to §16 item 5's template and examples (L37293, L37298-37302),
  E68 item 4 and the manual text in Build impact (5).

## Open questions and notes (not decided here)
- Minor (new, unrowed): <keys> does not separate two paths that have the same
  key set. A path i and a path j with identical keys would read "opens path @1
  no earlier than path @1's after() date". The remedy epoch is still right, and
  `current`'s `older()` lines already share this limit. Record it; no fix.
- The model counts a coin from its deposit height, so an address made at
  B'−1 that confirms at B' or later lands on a modelled tie. This is the
  existing boundary semantics that item 5 also uses, and is not reopened here.
- s2 I1, I3 and I4 (the (P) and allowlist treatment, advice-run rows, VX
  current rows) are the fold's own work. This report only fixes their texts
  where Q1 and Q3 touch them.

3 answered; 2 prior rulings changed (S21, S17 as changed by W103); 0 Critical, 0 Important, 1 Minor raised; fold needed (spec §16 items 4-5, rows, E68, Build impact/FOLLOWUPS (7)/(9), Coverage).
