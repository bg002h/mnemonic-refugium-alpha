r2-s4-6: 0C/4I/5M/3N

# J1 build plan review r2, slice s4-6 (Steps 4 A, 5 S, 6 H)

Reviewer: Opus, adversarial, independent. Worktree `/scratch/code/shibboleth/mr-plan-fold-j1`,
branch `plan/fold-j1`, head `0cd8c953`. Slice: `design/PLAN_build_fold-j1.md` L3307-5323 plus
the edit blocks those steps apply (A1-A18, S1, H1-H3, H6-H11) and the step-1 texts and rows they
call (R41 `at15_hot_parent`/`at16_list`/`at17_first`, R42, R50-R58). I ran no build probe and made
no scratch worktree: every finding below comes from reading plan text against code at
`53113fef` (unchanged in `crates/` at `0cd8c953`) and the spec.

Owned known gaps: **STOP 1 graded Important (I-1)**. **STOP 2 graded Important (I-2)**, with a
type defect found on the same line. The STOP 2 behaviour alone would be Minor under the
likelihood test; the reasons are in I-2.

## Critical

None.

## Important

### I-1 (STOP 1) [author; inherited by r1-fold 587108a9 and r1-stops-fold 6369afdb] `<HS base>` gives `--no-other-addenda` beside `--card` addenda: three rows exit 2, never 1

- Where: plan L5001-5002 (`<HN base>`/`<HS base>` include `--no-other-addenda`); L5006
  `fj1_hot_no_free_letter_for_new_parent` ("The successor: `<HS base> --card <A1> --card <A2>
  --card <A3> --replace @2 --hot-child K:24 …`"); L5026 `fj1_hot_at80_seatless_no_free_letter`
  ("The chain and successor of fj1_hot_no_free_letter_for_new_parent", and its STOP 3 leg).
  Against: A-2 step 3 (L3341): "`addenda` non-empty and `--no-other-addenda` →
  `Failure::usage(no_other_addenda_with_addendum(..))`". Spec §5d step 4 (L21920-21927).
- Failure: A1-A3 are addenda of HS (`--addendum-to HS`), so `addenda` is non-empty. All three
  runs stop at step 4 with exit 2 and "mr: `--no-other-addenda`: card <dA1> given with `--card` is
  an addendum of card <dHS>: drop `--no-other-addenda`". The rows expect exit 1 and AT17
  (HotParent; HotChild twice), which step 9 would print. Step H's gate prints `step-FAIL`, and the
  cause is a row cell the step text does not explain: stop and ask. TRACE's own texts (TRACE
  L6286; R52) give no `--no-other-addenda`, so the plan cells and TRACE disagree. R58's cell
  (L5027) already says "with `--no-other-addenda` left out".
- Fix (L5006, "The successor:" sentence): "The successor: `<HS base>` with `--no-other-addenda`
  left out (addenda are given), then `--card <A1> --card <A2> --card <A3> --replace @2
  --hot-child K:24 --keys @0=B0r0 @1=D1r0` (AT17 fires at step 9, before keys)." L5026: add
  "(`--no-other-addenda` left out, as in that row)" after "without `--hot-child K:24`".

### I-2 (STOP 2) [author e35a06a9; contradicting doc added by r1-stops-fold 6369afdb] Step 9 item 4 calls `at15_hot_parent` with the wrong type, and prints AT15 with an empty list where spec and plan say AT17

- Where: plan L4775-4778, item 4: "when every letter A … P is in `named` → `at17_first(HotParent,
  &used)`; else when `x` is in `named` → `at15_hot_parent(x, <its digest>, i.free_list)`".
  `SuccessorHotIn.free_list: &'a str` (L4730) holds the filled `at16_list` text. R41 (L13931)
  defines `pub fn at15_hot_parent(letter: u8, d: &str, fresh: &[u8])`, and line 4978 ("takes
  AT16's list form filled") still describes the pre-dedup signature. The struct doc (L4724-4729,
  r1-stops-fold) says: "When it is empty, item 4 or 4b refuses with AT17's first sentence alone
  …; `at16_list(&[])` is never printed". Spec L21461-21463 says AT17's hot-parent form is "in
  place of AT15's second form, whose AT16 list would be empty", and *AT16* says the list leaves
  out the run's `--seeds`/`--word1` letters.
- Failure, two parts:
  1. The call does not type-check (`&str` for `&[u8]`). `SuccessorHotIn` carries no letter list,
     so Sonnet must invent a field or reparse the text. That is an undecided point (the step is
     prose and not compiled).
  2. STOP 2: fifteen letters are named by the cards given and the run's own `--word1`/`--seeds`
     takes the sixteenth. The hot parent fills no seat, and `--hot-child` names a used letter.
     Item 4's first test fails (not all 16 are named), so the second fires with an empty list:
     "… Make a new seed at a free letter. free letters: . Choose word 1 from a free letter's
     words, and dice or pills for the rest". That contradicts the spec sentence, the plan's own
     struct doc and item 4b's rule. On its own this would be Minor (it fails closed and prints
     no command; it needs a seatless hot parent, fifteen named letters, the run's own letter
     taking the last, and `--hot-child` naming a used letter). It is graded Important together
     with part 1 because the slice holds two contradictory texts for one decision.
- Fix: `SuccessorHotIn` gains, after `free_list`:
  `/// A-2 step 8's \`free\`, ascending (AT16's letters). pub free: &'a [u8],`. Item 4 becomes:
  "4. **AT15's second form / AT17** (`in_r`, `p_seat` None, `--hot-child` X with `x != P`, `x`
  in `named`): `i.free` empty → `at17_first(NoLetterFor::HotParent, &used)` (`used` = the named
  letters ascending); else `at15_hot_parent(x, <its digest>, i.free)`. (`x` not in `named` falls
  to 4b and 5.)" Item 4b's test becomes "`i.free` empty". Line 4978: "`at15_hot_parent` takes the
  fresh letters (`SuccessorHotIn.free`)". Add a leg to `fj1_hot_no_free_letter_for_new_parent`:
  the HS chain with the eleven letters HS does not name but P (A, C, F, H, I, J, K, L, M, N, O),
  then the successor `--replace @1 --replace @2 --word1 @1=<P word 1> --hot-child K:24 --keys
  @0=B0r0 @1=P1r1`. Expect exit 1 and stderr exactly "mr: " +
  `at17_first(HotParent, A … O)`, never "free letters: .".

### I-3 [author e35a06a9; reached by rows of fold-Q1-15, r1-fold and r1-stops-fold] Every addendum of a card with a hot seat is refused by today's role checks: the HS and HN addenda chains, and AH, cannot be made

- Where: plan L3357 (A-4 item 6: "`--role`: today's refusals, unchanged (the addendum's seat map
  covers every card seat)"); A-4 item 7 (`bundle: None` on an addendum); `kc.hot` is set only
  from `hot_run` (`create.rs:3446-3457`), and an addendum has none. Code: `kits::check_roles`
  (`crates/mr-codec/src/kits.rs:2148-2157`, `ListedLetterUnused`; :2198-2206, `SeatUnlisted`,
  which skips only `card.hot_seat()`). `KitCard::new` seats every letter of `letters` (all m
  card seats, A-4 item 2).
- Failure:
  - The HN addenda of `fj1_hot_at17_new_child_seated_parent` (L5027; R58) use roles
    `alice=creator:B,D …, bob=heir:D`. Seat @2's letter is J (X0), no role lists it, and
    `card.hot` is None, so the run is refused with "no kit holds seed J: add it to the role that
    keeps it, as `--role NAME=heir:J` …".
  - The HS addenda of `fj1_hot_no_free_letter_for_new_parent` and R52 (L5006, L5026) use
    `alice=creator:B,D,E`. E (the seatless hot parent) is on no seat and in no bundle entry of
    the addendum, so `ListedLetterUnused` fires first ("role alice lists seed E, which no seat of
    this card uses …").
  - AH (`fj1_common::ah`, roles B, D, G; rows `fj1_add_at4_chunked_card_runs` and Q1's
    `fj1_add_hot_parent_seat_unused`, step X) is refused the same way as the HN addenda.
  - The fixtures fail, so steps H and X stop. Worse, the advice lens: followed literally,
    `SeatUnlisted`'s remedy (`--role NAME=heir:J`) passes on an addendum, since `RoleChildLetter`
    runs only with `card.hot`. Step A's new-kit part (A-5, `ms1` = each listed seed not in the
    main list) then tells an heir's kit to hold seed J's ms1 plate, the hot child's words. On
    the predecessor `create` refuses that (§5c: "that heir would hold the hot path").
  - Spec §5d *Kit sheets of a later card* (L21825-21829) says a role holds "the hot seat's key of
    every card whose hot entry's parent is a seed it lists". So on an addendum a role lists the
    parent, not the child letter, which today's checks refuse.
- Fix (A-4 item 6, replace): "6. `--role`: today's refusals, with the live base card's hot entry
  standing in for the addendum's (an addendum has no bundle list): when `cards[0]` has a hot entry
  `<P>/<len>/<j>` with hot seat `@h`, `kc` gains `chain_hot: Option<(u8, u8, u8)>` (`h`, `<P>`,
  the child letter) and `kits::check_roles` treats it as `card.hot` for exactly three tests:
  `SeatUnlisted` skips `@h`, `ListedLetterUnused` counts `<P>` as used, and `RoleChildLetter`
  refuses a role listing the child letter. Nothing else reads it (no hot slot, plate or note)."
  Stop and ask the architect if that scope is wrong. This is a design point the spec implies but
  does not spell out. Add `chain_hot` to `KitCard` in edit form and run AH and the R58 chain.

### I-4 [author e35a06a9; reached by R53, fold-Q1-15 eba86fb9] S-3 item 3 gates the kept-seat fingerprint test on `chain.fingerprints`, which on a room successor is the new card's flag: HSP's room successor meets an undecided comparison with no fingerprint

- Where: plan L4196 (S-3 item 3: "on a chain with the Fingerprints TLV (`chain.fingerprints`): a
  kept seat … whose key's master fingerprint differs from the seat's fingerprint on the cards
  given → `at89_kept_fingerprint(i, fp, L, fp_seat)`"); L4191 (`fingerprints` = room:
  `!a.no_fingerprints`); R41 `at89_kept_fingerprint(seat, fp: &str, letter, fp_seat: &str)`.
  Spec L20648-20651: "on a chain with the Fingerprints TLV". That is the cards given, not the
  card being made. The same holds for the privacy-replacement test (spec L20695-20697: "On a card
  with the Fingerprints TLV").
- Failure: R53 (`fj1_hot_room_keeps_unconfirmed_child_then_runs`) is a room successor of HSP
  (made with `--no-fingerprints`) without `--no-fingerprints`, so `chain.fingerprints` is true.
  Its kept seats @0 and @1 are checked right after `seat_keys` (`create.rs:2072`), before
  `hot_run` (:2522). Every seat fingerprint on HSP is `None`. The plan has just said this is "a
  chain with the Fingerprints TLV", so it does not say what "differs" means against `None`, and
  `fp_seat` is a `&str` that must be filled. A natural reading (`fps[i] != Some(fp)`, or
  `.expect(..)` on the entry) refuses with AT89 or panics before H2b's text. The row's exact
  stderr then cannot appear, and AT89's remedy ("export it from seed B's signer, or give
  `--replace @0`") is wrong advice for a key that is right. This affects every room successor of
  a card without the TLV.
- Fix (L4196, first clause): "3. Right after a seat's key is read …, when the cards given carry
  the Fingerprints TLV (`cards[0].card.card_seats().fingerprints.iter().any(Option::is_some)`;
  not `chain.fingerprints`, which on a room successor is this run's `--no-fingerprints` decision;
  spec L20648-20651), and the seat has a fingerprint there: …". The privacy-replacement test
  takes the same condition. Add to R53's cell: "no stderr line begins 'mr: seat @0: this key's
  fingerprint'".

## Minor (one line each)

- M-1 [author] L3345 (A-2 step 8): an addendum's new seat with no letter source is left to step
  10, after AT15/AT17, but spec step 8 (L21949-21954) refuses it before AT15. It fails closed and
  prints no command. It needs a new seat with no letter source plus another new seat with a used
  letter (or no fresh letter).
- M-2 [author] L4189 (S-2 5d) with A-2's "When `(0..16) − used` is empty: at17_first(Seat(i)) …
  (`i` the first new seat … that has no letter left)": nothing says the hot seat is outside the
  test (spec L20698: "This letter rule skips the hot seat"). A literal reading prints AT17 "seat
  @2" at step 8 in the I-1 rows. It fails closed and the rows catch it. Add "(the hot seat is
  never tested here; AT17 at step 8 fires only in place of an AT15 for a seat whose letter the
  run reads)".
- M-3 [r1-fold 587108a9] L4285-4291 (`carried_spec`): own-wallet marks lose `open_consent`. A
  carried open own-wallet row is refused at a tip where it is open unless the run gives
  `--open-slot`, though S-3 item 4 copies the mark verbatim. It fails closed and the refusal
  names the flag. It needs an own-wallet mark plus an open row at the tip.
- M-4 [author] L5001-5002: `<HN base>`/`<HS base>` include `--network testnet`, the tip and
  `--no-other-cards-on-these-paths`, which `fj1_common::create_output` appends again. A
  duplicated `--height` gives clap's "cannot be used multiple times" (`clap_builder` format.rs:158),
  exit 2. Say: "pass the base without those three to `create_output`/`create`, as `hn1_args`
  does".
- M-5 (re-grade of r1 s4-6 M-5) [r1-stops-fold] L5027: R58's new cell leans again on "step A's
  helper … with HN as its base", which is still unnamed (now without the "stop and ask" clause).
  It stays Minor; name it, e.g. `fj1_common::addenda_chain(base, letters, first_seat, per, roles)`.

## Nits (one line each)

- N-1 [r1-fold] L4191: `CardShape::in_card_seats(describe::template_text(&walk))` is a method
  (`card.rs:1159`): write `shape.in_card_seats(&describe::template_text(walk))`.
- N-2 [r1-fold] L4889: "A-2 step 7's `used`" means A-2's list item 7 (spec step 8): write "A-2's
  step 8 `used`".
- N-3 [author] L4909-4911: "(H edit H4/H5: a parser conflict)" still cites dropped edits (= r1
  N-1, text unchanged).

## Mandatory checks

### 1. Create-input table

| Command (slice) | Checked against | Result |
|---|---|---|
| Steps 4-6 runs (`touch`, `plan-edits.py --step A/S/H`, cargo build/fmt/clippy/doc/nextest, gate script, git) | edit counts 18/1/9; `mkdir -p target/gate` at step 0 (L1135) | ✓ (machine-checked per brief) |
| `<HS base> --card …` (L5006, L5026) | A-2 step 3 (addenda answer) | **exit 2 (I-1)** |
| HN/HS addenda (`--addendum-to HN|HS`, roles B,D[,E] + new letters) | `kits::check_roles` | **refused (I-3)** |
| R53 HSP room successor | S-3 item 3 | **undecided, likely AT89 (I-4)** |
| `fj1_succ_carry_over_shape_flags_usage` (positional template appended after `--hot-cold-seed`) | clap `num_args`, `CARRY_OVER_FLAGS`, `--shapes` conflicts | ✓ positional; each flag reaches S-2 7(b) |
| `fj1_hot_flags_usage` (`--hot @2`, `--hot-on`) | A1 `conflicts_with_all`, `requires = "hot_child"` (HN1 gives it) | ✓ exit 2 |
| AT84 remedies (a)(b)(c) on HN (K at @1) | step 9 items 1-9, rounds | ✓ each reaches exit 0 (traced: NewChild B/24/1 letter F; Kept; SameChild with the warning) |
| AT80 parent-replaced, AT83, AT82, AT81, AT85, X2 (ii) remedy, Q8/Q17 remedies | step 9 order, H5/H5b | ✓ traced (with I-4 for R53) |
| R58 runs 1 and 2 | 4b (free empty: P is the run's `--word1` letter) | ✓ AT17 HotChild, A … O |
| `<HN base>` passed to `create_output` | `create_output` appends | M-4 |

### 2. Case tables

- Step 9 item 4/4b (seatless parent, `--replace @h`, `--hot-child X`):
  - X used, all 16 named → AT17 HotParent ✓.
  - X used, 15 named plus the run's own letter → **AT15 with empty list (I-2)**.
  - X used, free non-empty → AT15 with the list ✓.
  - X not named, free empty (X is the run's seed) → 4b HotChild ✓.
  - X == P → item 5 ✓.
- Addenda answer: {live addendum given, flag} → usage (I-1 rows hit this); the other three cells ✓
  (r1 I-3 fix correct).
- Kept-seat fingerprint test:
  - carry-over, predecessor with the TLV → test ✓.
  - carry-over, predecessor without → no test ✓.
  - room, predecessor with → test ✓.
  - **room, predecessor without, new card with the TLV → undecided (I-4)**.
- Role checks on an addendum: base card without a hot entry ✓; **base card with a hot entry →
  refused (I-3)**.
- Horizon, set-wide e_hi, carry-over shapes, fps_on reads (19 counted at `53113fef`, 15/4 split
  matches the grep): ✓.

### 3. Advice lens

- AT15 second form with an empty list: no letter to choose (I-2).
- `SeatUnlisted` on an addendum of a hot card: followed literally, it puts the hot child's seed
  in an heir's kit (I-3).
- AT89 kept-fingerprint on a no-TLV predecessor: tells the holder to re-export a right key (I-4).
- AT80 seatless, AT80 parent-kept/replaced, AT81, AT82, AT83, AT84 (three remedies), AT85 (both
  forms), `kept_child_unconfirmed`, `kept_child_record_unconfirmed`, `addendum_key_unused`, AT17
  both hot forms: each followed literally reaches a run the slice's rows make, or a named
  refusal ✓.
- Design note below on AT80 seatless's H-N remedy.

### 4. Run what you print

The rows that run their printed remedy are as r1 listed, plus R52's STOP 3 leg and R58 (both
refusal-only, with exact text). The rows that pin text only are unchanged from r1:
`fj1_add_at4_text`, `fj1_add_at5_text`, `fj1_add_order_of_an_addition`,
`fj1_succ_order_and_at14`, `fj1_succ_at4_at5`, `fj1_succ_no_key_texts`,
`fj1_succ_report_at8_at9`. I-1 and I-3 stop three hot rows from running at all as written.

### 5. Deferred minors in touched text (this slice)

- `mr-fold-j1-plan-r1-stops-deferred-minors` M-1 (`chain_kept` silent) and M-2 (`free` drops a
  seatless `--seeds` letter) stay Minor; text unchanged since filing.
- r1 s4-6 M-1 to M-6, N-1 to N-4 (filed in aea9c1f7) stay Minor or Nit. M-4's text (S-3 item 3)
  is unchanged; I-4 is a separate defect in the same sentence. M-5 is re-touched by R58 (M-5 above).

### 6. External protocol facts

There are no new BIP or Core facts in the slice's changed text. The BIP-85 child letters the rows
rely on (B@0: J, F, N, J, G; E@31: G) are r1's measurements, and the rows here agree with them.

## Fold accounting

- From r1-fold 587108a9: M-3, N-1, N-2. R52's cell carries I-1.
- From r1-stops-fold 6369afdb: the contradicting struct doc of I-2, the R52 STOP 3 leg of I-1,
  and M-5.
- Both folds were authored on Opus at high effort. I-3 and I-4 are [author] text that rows added
  by later folds now reach.

## Outside the slice (Critical only)

None.

## Design concern (ungraded)

- AT80 seatless (frozen spec text) always prints H-N's new-parent remedy. With exactly one fresh
  letter, a new parent there leaves no letter for its child, so that remedy ends in AT17 "the hot
  seat's new child". For the next spec round.

C / I / M / N = 0 / 4 / 5 / 3
