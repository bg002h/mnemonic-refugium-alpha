**⚠ architect w14s2-s2-stops: 9 answered; 2 prior rulings changed (U9: anchor reads as the tip and the test is on the path; U12: anchor reads as the tip, and a pair already inverted at the tip also warns)**

# Architect rulings on the W14S2 S2 spec STOPs S1-S9

Inputs: author report and spec §16 at `spec/w14s2-s2` 9ee0b8e6 (§16 starts at
`SPEC_refugium_mr1.md:L37002`); staging rulings `architect-w14s2-staging.md@7c44cb7:L77-112`;
walk `handoffs/w14s2-gui-walk.md` W80-W100. `mr` built at afac5572 (`target/debug/mr`), run
through §16's fixtures (TIP, INPUTS) with my own expander. Values below are from those runs.

## What I checked

- mr's anchor: `SPEC:L13486` "the anchor A_k is the smallest `after()` of kind k in the
  template". On V the only `after()` is Carol's 428,120, so "after() minus anchor" is 0 on every
  default Vault. **S1's premise is confirmed.** U12's text ("a coin deposited at the anchor",
  staging report L104) has the same word and is degenerate in the same way: at d = A_k = A_j both
  coins are one coin.
- `create V TIP INPUTS`: rc 0; "earliest epoch the tool will hand out (≥ 30 days): 0";
  "slot 0, epoch 0: deadline: height 428,120". So E = 0 at the tip 323,000.
- Arithmetic: tip-measured n = 428,120 − 323,000 = **105,120 ≥ 65,535, so silent**; the
  boundary B(0) = 428,120 − 56,940 = **371,180** (U11's value); B(1) = 423,740.
- `create` exits 0 today, E = 0, on three more templates (V with Carol's path replaced):
  `after(373000)`; `and_v(v:after(375560),older(60000))`; `and_v(v:after(375560),older(65535))`.
  Each one is used as a vector below.
- `create`'s table "who can spend refuge 0 alone, counting every seed a person holds or can
  regrow from a plate they hold": on V it gives carol "alone" only on path 4 and bob only on
  path 3 (createV run, lines 39-43).
- `current`'s typed result is `mr_codec::current::Answer { epoch, lines, warnings }`
  (`crates/mr-codec/src/current.rs:L150-158`). `address` already takes `--epoch` and `--change`.
- I re-derived item 2's condition: for O_j < O_i and A_i absent or below A_j, j opens strictly
  before i exactly when d > A_j − O_i. The author's h and b are right.

## Rulings

**S1. U9 is measured from the tip of the `create` run, and it tests the path.** Choice (a),
tightened. Rule: in `create` only, for each refuge at E (item 2's E), a path j in S2's set with a
height `after()` warns when A_j(E) − tip < 65,535 **and** O_j < 65,535 (that is, when
t_j(tip) − tip < 65,535). For a time `after()` it warns when A_j(E) − `--time` < 39,321,000 and
the path has no block `older(65535)`. n = A_j(E) − tip (or − `--time`). Text:
"warning: refuge <k><q>, spending path <j>: its after() opens <n> blocks after the tip, under
65,535, so it can open before an older() wait at mr's cap". The time form is the same with
"<n> seconds after the tip, under 39,321,000". Defaults: n = 105,120, so V is silent, which
matches the walk (the wizard's floor is 65,535 past Finish, so Brian's defaults never warn).
- Why: W81 ("455 days from creation", the Finish tip = `create --height`) and mr's own
  definition (L13486) make "anchor" mean 0. The tip is W81's own reference.
- Why the O_j clause (a change to U9): with `older(65535)` on the same path the path cannot open
  before tip + 65,535, so U9's "so it can open before an older() wait at mr's cap" would print a
  false claim. W81's "path should be after 455 days" is about the path.
- Why `create` only: `upgrade`'s tip is not Finish. Measured there, a card made correctly would
  warn after about 6.5 months (105,120 − 65,535 = 39,585 blocks).
- Rows (fold, `create … TIP INPUTS`):
  - Carol `and_v(v:after(375560),older(60000))` warns, n = 52,560.
  - Carol `and_v(v:after(375560),older(65535))` is silent.
  - V is silent.

**S2. "Heir role" means a path that one heir-role person can spend alone.** Narrowed (a). Use
the reading of `create`'s existing "who can spend refuge <k> alone" table: count every seed the
person holds or can regrow. Paths that need a creator key, or two people, are out.
- Why: W80 and W85 define the secondary heir path as one heir (Carol). Reusing a table mr already
  prints adds no new reading.
- On V only path 4 qualifies (carol). E's path is the creator's, so U9 never fires on it.

**S3. Time locks: item 2 checks heights only, and prints a note when it skips.** Choice (c), as
one line per refuge. Condition: the refuge has an `after()` and at least one time lock (a time
`after()` or a time `older()`). Text, on stderr, exit status unchanged: "note: refuge <k><q>: a
spending path has a time lock, so mr checks the unlock order for every coin only between height
after() and block older() locks".
- Why: the wizard is heights-only (U11). A fully mixed check would need ρ ranges, a date form of
  h and BIP-379 unit rules for b. That is large, and it is for CLI hand-builds only. Silence would
  look like a pass, and the note avoids that.
- A refuge with no `after()` cannot invert, so it stays silent, which is correct.

**S4. Item 2 is printed by `create` and `upgrade` only.** Choice (b).
- Why: the verdict depends only on the template's A and O, which epoch moves leave unchanged
  (item 2's own proof). Hand-out verbs would only repeat it. The per-coin moment is the
  boundary's job (S6/S7), and U13 rules out a separate per-coin late-deposit reminder.
- This was a tie, and I picked the smaller spec.

**S5. One line per j, naming the binding i, printed at the reorder test's point.** Choices (b)
and (x).
- Rule: for each j that has a qualifying i, i is the qualifying path with the largest O_i (on a
  tie, the smallest i).
- Order: by refuge k, then by j ascending.
- Each line is an Io line on stderr, printed where the §6 reorder test prints its own lines (so
  before the report and card text).
- Why: b = max O_i clears every inversion of that j at once, and this i gives the earliest h. The
  other pairs add no remedy. No new rule about where the line goes is needed.

**S6. The boundary is defined generically and reported in `create`, `current` and the typed
`current` answer.** Definition (b), restricted; report (z).
- Definition: B(e) = min over pairs (i, j), where:
  - j is an S2 path with a height `after()`;
  - i ≠ j has a block `older()` O_i > 0, and A_i is absent or below A_j(e);
  - the value is A_j(e) − O_i. With no such pair there is no boundary.
- For slot s it is computed on member (s, e)'s own paths. On V: B(0) = 371,180, the same as U11
  (a tie height, in blocks, never from dates). There is no O_j condition: V has O_Carol >
  O_Bob and still has U11's boundary.
- `create`: one stdout line per refuge, after its spending-path lines:
  "      epoch move: from block <B> (estimated between <d1> and <d2>), a coin deposited in epoch <e> opens spending path <i> no earlier than spending path <j>'s after() date, so `mr current` answers epoch <e+1> from then on".
  The date pair is mr's existing after() estimate. "No earlier" is true at the tie block too.
- Typed: `current::Answer` gains `boundary: Option<Boundary { height, path_i, path_j }>` for the
  answered member. The fold amends `SPEC_mr_codec_api.md` (§16 Status says that file changes only
  if a STOP is ruled into it, and this ruling does that).
- Why: S2's goal is "every later screen only shows what mr has decided". rw needs a typed height
  for U13's "(height <h>)", and a CLI holder needs the line.
- Restricting j to heir paths keeps U13's "<secondary heir>" true.

**S7. `current` answers past the boundary, and the override is the explicit `address --epoch`.**
Choice (a).
- Rule: `current` answers the smallest epoch e that meets today's lead rule and has tip < B_s(e).
  When the boundary raised the answer, it adds one `Answer.lines` entry:
  "epoch <e> passed its boundary at block <B>: a coin deposited now opens spending path <i> no earlier than spending path <j>'s after() date, so this answers epoch <e+1>".
  With no boundary, `current` is unchanged.
- The override is to pass the source or current epoch to `address --epoch <n>` (with `--change`
  for change). That needs no new flag and prints no warning (W100: "user can reject it").
- Why: `--lead` is a duration at 540 s per block and cannot state a block-exact boundary (U11).
  This is W100's default, decided in mr.
- Vector: at `--height 371180` on V, `current` answers 1, because B(1) = 423,740 > tip.
- Build impact: report any existing `current` test whose answer moves. Do not re-expect it.

**S8. No role-order check.** Choice (a).
- Why: U12 states what is enforced: "Enforce the order in mr §6 … The per-coin rule goes beside
  it" (staging report L101-104). mr has no primary or secondary heir role to order. U9 says "a
  hand-built refuge is not wrong". The wizard writes the order (U11), and U9, U10 and U14 cover
  the rest.

**S9. A pair already inverted at the tip warns with item 2's text, and h is clamped to the tip.**
Choice (c), and a change to U12.
- Rule: drop item 2's clause "t_i(tip) < t_j(tip)". The condition becomes only the A/O part. Print
  h = max(A_j(E) − O_i + 1, tip).
- Why this is needed: the A/O part implies i is first for d < A_j − O_i. So at every later epoch,
  early deposits have Bob first and late deposits have Carol first. Example: Carol `after(373000)`,
  Bob 56,940, Δ 52,560 gives epoch 1's A_j = 425,560. A deposit at 340,000 opens Bob (396,940)
  first; a deposit at 370,000 opens Carol (425,560) first.
- So silence breaks W97 ("Epoch move should keep order of unlocks"), and U12's literal two-coin
  comparison would be silent there. U12 contradicts its own W97 purpose, so it is changed.
- The remedy b = O_i still holds: O_j ≥ O_i gives t_j ≥ t_i for every d.
- Row (fold): `create` with Carol `after(373000)` prints item 2's line with "at height 323,000 or
  later" and "at least 56,940 blocks" (h unclamped would be 316,061). U9 also fires (n = 50,000).
- This also makes item 2's condition one clause shorter.

## Prior rulings changed

1. **U9.** "after the anchor" becomes "after the tip" (the `create` tip). The condition adds
   O_j < 65,535, so the test is the path's opening. Reason: as written it prints n = 0, and a
   false claim on after()∧older(65535) paths.
2. **U12.** "deposited at the anchor" reads as the tip, which is what item 2 already does. Pairs
   already inverted at the tip also warn, with h clamped (S9). Reason: the literal text is
   degenerate under mr's anchor and silent on a W97 break.

## Fold needed (Sonnet spec author, §16)

- Item 3: the S1 and S2 texts, conditions and the three rows above.
- Item 2: drop the clause, add the clamp (S9), add the S3 note, and the S5 selection and position.
- Items 4 and 5: the S6 and S7 texts, the `Answer.boundary` field in `SPEC_mr_codec_api.md`, and
  the `current` row at 371,180.
- Toolkit manual list: add the U9, note and boundary lines.
- E68 and the FOLLOWUPS items for items 3-5. Remove the STOP list.

Counts: ruled 9 / needs walk 0
