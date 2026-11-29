# J3 plan must-decides, Fable architect (independent of the Opus report)

- Brief: `refugium-coordinator/coordinator/briefs/plan-fold-j3-mustdecide-fable.md`
  (builds on `plan-fold-j3-mustdecide-opus.md`).
- Worktree: `/scratch/code/shibboleth/mr-plan-fold-j3`, branch `plan/fold-j3`.
- Rule followed: the Opus report (`plan-fold-j3-mustdecide-opus.md`) is NOT read
  until all three decisions below are written and committed; the comparison is
  a separate last section.
- Read-only on spec, TRACE, FOLLOWUPS, WORDING_REVIEW; the only output is this
  file. Decisions are written so each can be compared: question, options, pick,
  why, exact text or behaviour implied, consequence.

## Progress

- [x] Q1 `mr-fold-j3-r4-renumbered-shape-mapping` (pick B: r4's text verbatim + one codec mapping helper)
- [x] Q2 `mr-fold-j3-r4-member-renumbered-paths` (pick A+: adopt (13) in J3, extended with the heir test `heir_shape`)
- [x] Q3 `mr-fold-j3-r4-heir-page-destination` (pick B: r4's rule, lead-in "sweep it off that card", the cannot-be-told form goes to the heir's own wallet)
- [x] Comparison with the Opus report (Q1 AGREE, Q2 AGREE on pick / DIFFER on its TRACE sentence, Q3 DIFFER) and view on its new Important (agreed, measured independently)

## Q1 `mr-fold-j3-r4-renumbered-shape-mapping`

**Question.** §5f *Paths* (SPEC:23231-23237) reads a shape's paths through
`member_key_sets`, which on a shape k >= 1 returns the shape's local `@j`
(§3 *Shapes*, SPEC:11013-11014: "shape k >= 1 carries a mapping from its
local `@j` to card seats"), while `T_c`, the gone seats, <U> and every
printed seat and letter are card seats (*The live chain's seats*,
SPEC:23303). §5f never says to map. Which rule does the J3 plan bind the
build to?

**Machine-settled (master `mr 0.1.0-dev (d7447993)`, the installed binary;
scratch `/scratch/code/shibboleth/mr-fable-scratch`, removed at the end).**
RV built from r4's recipe with J1's records for B0r0, C1r0, F2r0: exit 0,
set id `bac1e49726d32cad`, digest `bf51a0595d812e0a` (r4's values).
`mr member <RV> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend
--compromised --height 1000000 --time 1900000000 --seeds "<B>" --keys
<C-plate> <F-plate>`: exit 0, `script:
wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after(999000))))`, "member @1 =
card @2", "member @2 = card @1", "path @0, @1: your seeds give 1 of the 2
signatures it needs; the rest: @1; open now", "path @2: nothing you gave
signs it: it needs @2; open now". So the evaluator's sets for RV's shape 1
are local ({0, 1} and {2}) where the card's are {0, 2} and {1}: r4 I-1's
premise holds on today's master. `crates/mr-codec/src/card.rs` L1130-1140:
`Shape::seats()` is the local-to-card vector (shape 0: identity unless an
addendum's `shape0_mapping`); `crates/mr-cli/src/create.rs` L1058-1066
already maps through it by a local closure, `member.rs` L115 and L170 map
through it for other lines, and no reader of `member_key_sets` in
`handout.rs` (L531, L701, L1174), `export.rs` (L931) or `address.rs`
(`member_paths`, L139) maps. J2's branch (`origin/plan/fold-j2` at
`947b2c49`) changes none of `member.rs`, `handout.rs`, `card.rs`,
`paths.rs`, `export.rs`, `address.rs` (empty `git diff --stat`), so this
decision does not depend on J2 code.

**Options.**
- **A.** r4 I-1's fix text verbatim: the *Paths* sentence, AT48's <letters>
  rewording, Build impact (3)'s clause; TRACE fixture RV and row
  `fj3_compute_renumbered_shape`. The build maps in `lost.rs`.
- **B.** A's text verbatim, plus one plan-level rule on WHERE the mapping
  lives: a single codec helper on `Shape` (local <-> card, both directions),
  which `lost.rs`, Q2's `member` fix and the J3 audit's readers all call;
  no caller writes its own closure.
- **C.** Map the other way: translate `T_c`, the gone seats and <U> into
  each shape's local seats, compare locally, map back only to print.
- **D.** Fail closed: `mr lost-or-stolen` refuses a card whose shape k >= 1
  is not numbered `@0 … @n-1` in order.

**Pick: B.**

**Why.** A is the spec's own answer: *Paths* already says a path is read
"as `member --for-spend` reads them" and *The live chain's seats* already
says every printed seat is a card seat; the missing sentence only closes
the gap between the two, with no new design. B adds what the plan owes a
Sonnet implementer: the defect's shape is three callers mapping (or not)
by hand (`create.rs`'s closure, `member.rs`'s two `shape.seats()` lines,
`handout`'s none), so a fourth hand-written mapping in `lost.rs` is the
same risk again; and Q2 and the audit (`mr-fold-j3-cross-verb-local-seat-audit`)
need the same function, so one helper means one place a reviewer checks.
C is rejected: every printed seat, letter and <path> still needs
local-to-card, so C doubles the directions in play, and a card seat not in
the shape has no local image (it must be silently dropped, a step with no
spec sentence). D is rejected: it fails closed but gives no triage at all
on a card `create` admits today (RV builds, exit 0), on the one verb whose
purpose is the emergency verdict; the fix is small and exact.

**Exact text and behaviour implied.**
- Spec erratum (the J3 spec is frozen; recorded as an E-entry when the J3
  build PR edits the spec), word for word r4 I-1's **Fix (SPEC)**: in §5f
  *Paths*, after "A set of seats **signs** a path when one of its minimal
  signing sets is a subset of it.", add: "`member_key_sets` gives each set,
  and each path's keys, in the shape's own `@j` (§3 *Shapes*: shape k ≥ 1
  maps its local `@j` to card seats); the triage maps every one to its
  card seat, by that shape's mapping, before any comparison with `T_c`,
  the gone seats, the surviving seats or <U>, and every seat, letter and
  <path> it prints is a card seat's (review r4 I-1)." In AT48's <letters>
  sentence (SPEC:23706) replace "as `member --for-spend`'s shortfall text
  gives them" with "in card seats, in the form `member --for-spend`'s
  shortfall text uses". In Build impact (3) (SPEC:10204), after "through
  `Evaluator::member_key_sets`", add "with each set mapped to card seats by
  the shape's mapping (review r4 I-1)".
- TRACE: fixture RV and row `fj3_compute_renumbered_shape` exactly as r4
  I-1's **Fix (TRACE)** gives them (RV's `--keys @0=B0r0 @1=C1r0 @2=F2r0`
  in the fixture list's existing notation; the fixture asserts "member @1
  = card @2" and "member @2 = card @1"; the row's AT38 line, "also spend
  shape 1" line, sweep order "shape 0 and shape 1", AT48 "With F as well
  … by its 2 of {B, F} path", no "With C", and the codec assertion that
  `lost::openings` of RV's shape 1 for card seats {@1} is now and for {@0}
  none). Checked against the card: card @1 is C, `pkh(C)` behind
  `after(999000)` is reached at the tip, so {C} opens both shapes now;
  {B} alone opens shape 1 never (its multi needs F). The row's expected
  text is right.
- Plan (J3 build, Build impact (3)): mr-codec gains one helper on
  `Shape` in `crates/mr-codec/src/card.rs` (name for the plan:
  `Shape::seat_map()` returning a small value with `to_card(j: u8) -> u8`,
  `set_to_card(&BTreeSet<u8>) -> BTreeSet<u8>`, `to_local(i: u8) ->
  Option<u8>` and `set_to_local(&BTreeSet<u8>) -> BTreeSet<u8>`, built
  from `Shape::seats()`; shape 0 without `shape0_mapping` is the
  identity). `lost::openings` and every `T_c`, gone, surviving and <U>
  comparison in `lost.rs` take card seats only: `lost.rs` maps each
  `member_key_sets` set and each `Path.keys` with `set_to_card` once, at
  the point it reads them, and never holds a local seat. The rule the plan
  states in one line: **compare in card seats, evaluate in the shape's
  evaluator in local seats, print card seats.** `create.rs` L1058-1066's
  closure may move onto the helper in the same build (optional, not a
  RED row).

**Consequence in plain words.** On a card whose later shape renumbers its
keys, the thief's keys, the sweep order, AT43 and AT48 are computed and
printed in the card's seat numbers, the same numbers the letters, the
plates and the kit sheets use. A build that copies today's `member`
fails row `fj3_compute_renumbered_shape` (RV prints "With C", the stolen
seed, instead of "With F"). The mapping is one function that Q2 and the
audit reuse.

**Advice lens (RV, `signer@1 --held @0`, the runner holds B; the
decision's text followed literally).** `T_c` = {@1} = {C}; shape 0: {C}
signs `pkh(@1)` now: AT38 "C alone meets its threshold", first in the
sweep order; shape 1: the sets in card seats are {0, 2} and {1}; {1} ⊆
`T_c`: "can also spend shape 1 now"; <U> = {B} = {0}: no set ⊆ {0}, so
"you cannot sweep shape 1 now with the seeds you hold"; the open path
{0, 2} needs F (@2), not in `T_c`, not gone: "With F as well … by its 2
of {B, F} path". No line names C as a helper, no command changes, the
`member` command it prints is AT48's unchanged form (its own seats are
Q2's). Nothing fails open.

## Q2 `mr-fold-j3-r4-member-renumbered-paths`

**Question.** `member --for-spend` prints its path list, its shortfall
("the rest: …"), "key @i alone spends" and the recipe's per-path lines in
a shape's local `@j` under the header "seats in the card's numbering";
J3's printed commands send the user there in four places (the
older-epoch line, AT48's two forms, the heir page's command, procedure 2
step 2's race check). Does the J3 plan adopt Build impact item (13) (fix
`member --for-spend` in the J3 build), and with what scope?

**Machine-settled (master `d7447993`, RV as in Q1, tip `--height 1000000
--time 1900000000`, all exit 0).**
- `--for-spend --compromised`, shape 1, `--seeds "<B>" --keys <C-plate>
  <F-plate>`: "path @0, @1: your seeds give 1 of the 2 signatures it
  needs; the rest: @1; open now" (card @1 is C, the seed Q1's scenario
  calls stolen; the co-signer needed is F, card @2); "path @2: nothing you
  gave signs it: it needs @2; open now".
- the same with `--seeds "<C>" --keys <B-plate> <F-plate>`: "path @0, @1:
  … the rest: @0" and "path @2: nothing you gave signs it: it needs @2"
  (C is in no multi and C alone signs the pkh path, open now).
- the same with `--seeds "<F>" --keys <B-plate> <C-plate>`: "path @2: your
  seeds sign it; open now" and "warning: key @2 alone spends now" (F
  signs nothing alone).
  These three are r4 I-2's measurements, reproduced on master.
- **New, the heir test.** Plain `--for-spend` (no `--compromised`), shape
  1: `--seeds "<C>"` prints "DESTINATION is the address `mr address` gave"
  and no heir line, though C signs only the `after(999000)` pkh path and
  is the heir; `--seeds "<F>"` prints "DESTINATION is an address of a
  wallet of your own, never this card's: as an heir spending after the
  owner …" and the line "if you are an heir spending after the owner …",
  though F is a co-signer of the open 2-of-2; `--seeds "<B>"` prints the
  owner's form (right by accident: card @0 is local @0). The control on
  shape 0 (identity mapping), `--seeds "<C>"`: the heir's destination and
  the heir line, right. Cause: `handout::heir_shape`
  (`crates/mr-codec/src/handout.rs` L671-722) tests `seeds` (card seats:
  `member.rs` L332, `seating.seed_seats`) against `ev.member_key_sets(e,
  0)`'s local sets (`!x.is_disjoint(seeds)`, L702-705), so the swap
  between card @1 and @2 swaps the heir and the co-signer. `member.rs`
  L634-645 turns that answer into `SweepTo::Heir` / `Current`, which is
  step (3)'s DESTINATION text and the heir line.
- The code paths (13) names, read: `member.rs` L330-357 builds `signers`
  in card seats and passes them unmapped to
  `handout::single_key_lines_of` (L371; filters the evaluator's local
  `slow.seats()` with `only.contains(&x)`, prints `@{x}`),
  `handout::spend_path_lines` (L515; `path_verdict` L480 compares local
  `Quorum::Sets` with card `signers`, and its `Groups`/`Over` fallback
  calls `ev.min_signers_within(s, p, signers)`, an evaluator call that
  needs local seats), `share_text` (L591) and `handout::spend_recipe`'s
  per-path lines (L1174, the same `path_verdict`). The hand-out run's
  `single_key_lines` (L364) is the same function with `only = None`.
- J2 (`origin/plan/fold-j2` at `947b2c49`) does not touch `member.rs` or
  `handout.rs`: no dependency on J2 code.

**Options.**
- **A.** Adopt (13) as r4 I-2 wrote it (path list, shortfall, "key @i
  alone spends", the recipe's per-path lines), plus its row
  `fj3_member_renumbered_shape_paths`, in the J3 build.
- **A+.** A, with the heir test added to (13)'s list (`heir_shape`, so
  `heir_shape_hot`, step (3)'s DESTINATION and the heir line), and the
  row extended by two plain-`--for-spend` cases. Everything else about
  `member` (`script:`, `member @j = card @i`, descriptor, policy, the
  migrate-on-spend line, `--as policy`'s map) unchanged. `export`,
  `address` and the hand-out lines outside these functions stay with the
  audit (`mr-fold-j3-cross-verb-local-seat-audit`).
- **B.** Do not adopt (13): file `member`'s fix as its own PR, merged
  before J3's build starts (the defect is pre-existing, not J3 text).
- **C.** Leave `member` as it is and change J3's printed text instead:
  the triage prints the mapped seats itself and tells the user to read
  `member`'s "member @j = card @i" lines.

**Pick: A+.** (Disclosure: before writing this I had seen, in FOLLOWUPS
`mr-fold-j3-cross-verb-local-seat-audit`'s text, which the brief names as
in scope, the phrase "Q2 A+"; I did not read the Opus report, and the
heir-test extension here comes from my own measurement above, which the
option letter does not describe.)

**Why.** J3's advice lens forbids a printed command that gives a wrong
seat binding, and J3 prints `member --for-spend` as the answer in four
places; so J3 cannot close GREEN while `member` answers in local seats
on the very shapes Q1 makes the triage right about (the triage would say
"With F", `member` "the rest: @1" = C). C cannot reach "key @2 alone
spends", which procedure 2 step 2 reads as the race check, nor step (3)'s
DESTINATION. B is sound but costs a PR, a review loop and a merge before
J3 can start, for code J3's RED rows (RV) exercise anyway, and the
J2-unmerged pipeline would then have two build PRs queued; A+ keeps one
implementer on the files, which J2 does not touch. The heir test must be
in scope because it is the same comparison in the same file, its wrong
answer is a wrong destination (the heir sent to the live card's current
epoch, where B spends first; the co-signer sent out of the set), and
Q3's fix text below makes the heir page follow step (3), so step (3) has
to be right on a renumbered shape or Q3 moves the defect rather than
fixing it.

**Exact text and behaviour implied.**
- Spec erratum (J3 spec frozen; the build PR's E-entry): Build impact
  item (13), r4 I-2's text with one clause added (in bold here, plain in
  the spec): "(13) mr-cli `member --for-spend` (`handout::spend_path_lines`,
  `share_text`'s shortfall, `handout::single_key_lines_of` **, the heir
  test `handout::heir_shape` (so `heir_shape_hot`, step (3)'s DESTINATION
  and the heir's line)** and the spend recipe's per-path lines): on a
  shape k ≥ 1 each key set and seat that `member_key_sets` gives in the
  shape's own `@j` is mapped to its card seat (the shape's mapping, §3
  *Shapes*) before it is compared with the seats the seeds and plates
  fill, and every seat these lines print is a card seat, as their header
  \"seats in the card's numbering\" says; the `script:` line, the `member
  @<j> = card @<i>` lines, the descriptor and the policy are unchanged
  (review r4 I-2; the class FOLLOWUPS `mr-address-compromised-shape-seats`
  fixed in `address`); row `fj3_member_renumbered_shape_paths`." One
  `owed-to-build` line for (13) in FOLLOWUPS `mr-fold-j3-build`.
- TRACE row `fj3_member_renumbered_shape_paths`: r4 I-2's row verbatim
  (its three `--compromised` cases and "in all three, no line holds \"the
  rest: @1\""), extended with: "(the heir test) the same command without
  `--compromised`: with `--seeds \"<seed C's words>\" --keys <RV's @0
  plate> <RV's @2 plate>`: exit 0, stderr holds \"DESTINATION is an
  address of a wallet of your own, never this card's\" and a line
  starting \"if you are an heir spending after the owner\"; with `--seeds
  \"<seed F's words>\" --keys <RV's @0 plate> <RV's @1 plate>`: exit 0,
  stderr holds \"DESTINATION is the address `mr address` gave\" and no
  line starts \"if you are an heir\"". Both are RED today (measured
  above: C gets the owner's form, F the heir's).
- Plan (J3 build): `member.rs` keeps `signers` and `seeds` in card
  seats. The `handout` functions named in (13) take the shape's
  `SeatMap` (Q1's helper) as one more parameter and apply the rule
  **compare in card seats, call the evaluator in local seats, print card
  seats**: each `Quorum::Sets` set and each `Path.keys` is mapped with
  `set_to_card`/`to_card` before `is_subset`, `is_disjoint`,
  `share_text` and any `format!("@{…}")`; the evaluator calls
  (`min_signers_within`, `member_count(...).value(&{x})`) get
  `set_to_local(signers)` or the local `x` they iterate; shape 0's map is
  the identity, so every existing golden output is unchanged (a guard
  the plan states: no snapshot outside RV's rows changes). The hand-out
  `single_key_lines` (`only = None`) prints card seats by the same
  change; no text format changes, so the toolkit manual's `mr` chapter
  needs no lockstep edit for (13) (the plan says so in its lockstep
  line).
- Not in (13): `export::member_unlocks`, `address`'s lines, `describe`,
  `current`, `guard` readers of `member_paths`: the audit's.

**Consequence in plain words.** After the J3 build, `member --for-spend`
on any shape tells the user which card seats sign each path, who is
still needed, which key spends alone, and whether this run is the heir's
(so where the sweep goes), all in the card's numbering, the numbers on
the plates and letters. Today on a renumbered shape it names the wrong
co-signer, the wrong lone key, and swaps the heir's and the co-signer's
destinations. J3's four printed `member` commands then give the right
seats; the cost is one extra parameter through four `handout` functions
and two extra RED cases on RV.

**Advice lens (every J3 text that reaches `member`, followed literally on
RV shape 1 after A+).** Older-epoch line and AT48 (runner B): "path @0,
@2: your seeds give 1 of the 2 signatures it needs; the rest: @2" = F,
matching Q1's "With F as well"; "path @1: nothing you gave signs it: it
needs @1" = C. Procedure 2 step 2 (race check, runner F): no "key @2
alone spends" (F signs nothing alone); runner C: "key @1 alone spends
now", true. Heir page's command (C, plain): "path @1: your seeds sign it;
open now", DESTINATION "a wallet of your own", heir line printed: the
right destination for Q3's text to follow. Co-signer F's plain run:
owner's form, no heir line. No command changes shape; nothing prints a
seat that is not a card seat.

## Q3 `mr-fold-j3-r4-heir-page-destination`

**Question.** Procedure 7's page (SPEC:23928-23940) tells the heir who
finds a late deposit on a retired card to "sweep it to the live card: run
`mr member CARD … --for-spend --seeds \"YOUR_SEED\" …` … and send it to an
address `mr address` gives on the live card, never to the card that held
it (its \"migrate on spend\" line does not apply)". §7a (SPEC:32025-32040)
makes `<destination>` follow the run: the owner's or a co-signer's run
"the address `mr address` gave"; a run with the heir's shape "an address
of a wallet of your own, never this card's: as an heir spending after the
owner, sweep with no change out of the card, not to the current epoch,
whose paths open to the other keys before yours"; a run that cannot be
told, both. What does the page say?

**Machine-settled (master `d7447993`; N's plates minted from `member`'s
own `mk encode` line; tip `--height 1000000 --time 1900000000` unless
said).**
- The page's command on N, `--seeds "<C>" --keys <B-plate> <F-plate>`:
  K = 1: exit 0, "path @1: your seeds sign it; opens 328 days after each
  UTXO confirms", step (3) "DESTINATION is an address of a wallet of your
  own, never this card's: as an heir spending after the owner …", and the
  heir line "if you are an heir spending after the owner … sweep every
  UTXO with no change to a wallet of your own, as step (3) above builds
  it, not to the current epoch (§7a)". K = 0: exit 0, "path 2 of @0, @1,
  @2: your seeds give 1 of the 2 signatures it needs; the rest: @0 or @2;
  open now", "DESTINATION is the address `mr address` gave". r4 I-3's two
  measurements, reproduced.
- **New: the "cannot be told" form is reachable with the page's command.**
  RV shape 0 (`or_d(pk(@0),and_v(v:pkh(@1),after(999000)))`, an
  epoch-axis card), `--seeds "<C>"`, `--height 600000000 --time
  1900000000` (a tip past every epoch's lock, as a retired card's can be
  years later; `member --for-spend` runs no tip check, §7): exit 0, "path
  @1: your seeds sign it; open now", step (3) "DESTINATION is the address
  `mr address` gave, or, if you are an heir spending after the owner, an
  address of a wallet of your own, never this card's (§7a)", the "migrate
  on spend" line, no heir line. The same at `--height 1100000`: the heir's
  form and the heir line. So on a retired card whose epochs have all
  passed, `member` offers both destinations and leaves the choice to the
  reader.
- `member --for-spend` on an epoch-axis card prints the "migrate on spend"
  line on every plain run (measured on RV; not on N, which is
  epoch-less): the page's parenthesis about it is needed only in the
  live-card branch.

**Options.**
- **A.** r4 I-3's fix text verbatim: the clause at the end becomes "send
  it where that run's step (3) says DESTINATION is: when it names a
  wallet of your own (you sign by an heir's path, after the owner), sweep
  it there with no change, never to a card of this set (§7a); otherwise to
  an address `mr address` gives on the live card, never to the card that
  held it (its \"migrate on spend\" line does not apply) (review r4
  I-3)." The sentence's lead-in "sweep it to the live card:" stays.
- **A′.** A, with the lead-in "sweep it to the live card:" changed to
  "sweep it off that card:" (A as written says "sweep it to the live
  card" and three lines later "sweep it there [a wallet of your own]").
- **B.** A′, and the "cannot be told" form (step (3) offers both) goes to
  the heir's own wallet, not to A's "otherwise" branch.
- **C.** The page says "a wallet of your own" always, step (3) not
  consulted.
- **D.** Keep the live card (reject I-3).

**Pick: B.**

**Why.** D is I-3's harm: the page overrides the destination the run
itself printed, and on the live card the deposit lands behind the current
epoch's heir lock, open to the other keys first; worse than saying
nothing. C contradicts the step (3) the reader has just been told to run,
and is wrong for the page's own measured K = 0 case (the heir co-signing
the owner's open 2-of-3: §7a says `mr address`). A is the right rule but
its text keeps "sweep it to the live card:" as the instruction's head,
which a reader following literally obeys before reaching the clause that
says otherwise, so A′'s one-word repair is owed. B over A′: the
both-destinations form is reachable with the page's exact command
(measured), precisely on the old retired card the page is about, and A's
"otherwise" sends that reader to the live card: the I-3 harm again, in
the case `member` says it cannot decide. §7a's own text for that form
already names the heir alternative ("or, if you are an heir spending
after the owner"), and the page's reader is, by its title and first
sentence, that heir; so the page can resolve the form on the spec's own
terms, and must, since a Sonnet build prints the page verbatim and the
reader's only other guide is the "migrate on spend" line, which names
the retired card's current epoch. A wrong destination is not fail-closed,
so this stays Important however rare; no NEEDS BRIAN.

**Exact text implied (spec erratum; the J3 spec is frozen, recorded as
an E-entry by the build PR; `scripts/fold-i-clean-procedures.py`
regenerates the page from §5f, and the help test prints it word for
word).** In procedure 7's body (SPEC:23929-23940) replace "sweep it to
the live card: run" with "sweep it off that card: run", and replace "and
send it to an address `mr address` gives on the live card, never to the
card that held it (its \"migrate on spend\" line does not apply)." with:

"and send it where that run's step (3) says DESTINATION is: when it names
a wallet of your own (you sign by an heir's path, after the owner), or
offers one \"if you are an heir spending after the owner\" (this page's
reader is), sweep it there with no change, never to a card of this set
(§7a); when it names only the address `mr address` gave (you sign on the
owner's path, with the other keys), send it to an address `mr address`
gives on the live card, never to the card that held it (its \"migrate on
spend\" line does not apply) (review r4 I-3)."

TRACE row `fj3_proc_page_heir_chain`, extended: "(review r4 I-3) the page
holds \"sweep it off that card: run\" and \"or offers one \\\"if you are an
heir spending after the owner\\\" (this page's reader is), sweep it there
with no change, never to a card of this set\", and no line holds \"sweep
it to the live card\"; (run what you print) the K = 1 run's stderr holds
\"DESTINATION is an address of a wallet of your own, never this card's\",
the K = 0 run's \"DESTINATION is the address `mr address` gave\", and the
page's command on RV (Q1's fixture) with K = 0, E = 0, S = 0, YOUR_SEED
seed C's words, KIT_PLATES RV's @0 and @2 plates and `--height 600000000
--time 1900000000`: exit 0, stderr holds \"DESTINATION is the address `mr
address` gave, or, if you are an heir spending after the owner, an
address of a wallet of your own\"". The last case pins that the
both-destinations form the page now resolves is the one `member` prints.

Build impact (6) is unchanged in wording (the page is one of its seven);
the toolkit manual's copy of the page changes in lockstep under (11).

**Consequence in plain words.** The heir who finds an old deposit on a
retired card runs the command the page gives and then does what its step
(3) says: an heir's deposit goes to the heir's own wallet, with no
change, and never back into this set's cards, including when `member`
cannot tell and offers both; only a deposit the heir can spend on the
owner's path together with the other keys goes to the live card's
address. Nothing is ever sent to the retired card. The page no longer
says one thing in its head and another in its tail.

**Advice lens (the text followed literally in each case it reaches).**
N, K = 1 (heir path, "opens 328 days"): step (3) names a wallet of your
own: there, no change. N, K = 0 (open 2-of-3 with B or F): step (3)
names only `mr address`: the live card's address. RV shape 1, C, after
Q2's A+: the heir's form: own wallet (before A+, `member` prints the
owner's form and this page would send the heir to the live card: Q3
depends on Q2 A+, which is why the heir test is in (13)). RV shape 0 at a
tip past the horizon: both offered: own wallet. In every case the
command is the page's unchanged `mr member` line; "sweep it off that
card" is true in both branches; the "migrate on spend" line (printed on
epoch-axis cards) is addressed in the live-card branch and is already
countermanded by the heir line in the other. No branch gives an
unrunnable command or a destination of a card of the set to an heir
spending after the owner.

## Comparison with the Opus report

Read after the three decisions above were committed (`7b03d39f`,
`526622c8`, `4f053313`). Source: `design/agent-reports/plan-fold-j3-mustdecide-opus.md`
(commit `7e5091f2`).

| Q | Opus pick | Fable pick | Verdict | How they differ |
|---|---|---|---|---|
| Q1 | A, r4 I-1 verbatim | B: A's text verbatim + one codec mapping helper | **AGREE** on every spec sentence, the AT48 rewording, Build impact (3)'s clause, fixture RV and row `fj3_compute_renumbered_shape`; differ only in a plan note | Opus's build note lets each caller map through `Shape::seats()`; mine binds the plan to one helper on `Shape` (`seat_map()`, both directions) that `lost.rs`, (13)'s `handout` functions and the audit's readers share, with the rule "compare in card seats, evaluate in local seats, print card seats". No spec text differs; nothing for Brian to arbitrate unless he prefers the plan to leave the implementation open. Opus's J2 assumption (an addendum's `Shape::seats()` returns chain seats) is compatible: the helper reads `Shape::seats()` whatever J2 stores, and master already carries `shape0_mapping` (`card.rs` L1134-1137). |
| Q2 | A+: (13) adopted, extended to the heir test | A+: the same | **AGREE** on the pick and on (13)'s scope (Opus's wording adds "the hot child's seat it sets aside"; mine "step (3)'s DESTINATION and the heir's line"; same substance, the build maps both). **DIFFER** on the TRACE sentence: see below | Opus's added TRACE sentence pins the heir-test outcomes ("the C run's stderr also holds \"DESTINATION is an address of a wallet of your own\" … the B run's and the F run's each hold \"DESTINATION is the address `mr address` gave\"") on **r4's row's runs, which are `--for-spend --compromised`**. With `--compromised` `member.rs` L633-645 skips the heir test (`HeirShape::Unknown`, `SweepTo::Compromised`) and prints "DESTINATION is a place the destination rule below names, never an address of this card" (measured on all three of my RV `--compromised` runs; Opus's own advice-lens note at its L275-277 says the same). So Opus's sentence cannot pass as written; the row would stay RED and the implementer would stop. Mine pins the same outcomes on "the same command without `--compromised`" (C and F), which is what the heir page and the older-epoch line run. |
| Q3 | A, r4 I-3 verbatim | B: A's rule, lead-in "sweep it off that card", and the "cannot be told" form resolved to the heir's own wallet | **DIFFER** (two points) | (1) Lead-in: Opus keeps "sweep it to the live card: run …"; mine changes it, because A as written then says "sweep it to the live card" and, three lines later, "sweep it there [a wallet of your own]". (2) The both-destinations form: Opus's table (its row 3) reads A's "when it names a wallet of your own" as satisfied by that form, and adds that a reader who takes "otherwise" "gets the live card: also safe"; r4 I-3 and Opus's own Q3 "Why" grade the live card as the wrong destination for an heir after the owner (re-locked behind the heir lock, open to the other keys first), so under A that case has two literal readings, one of which is I-3's harm. I measured the form reachable with the page's exact command (RV shape 0 at `--height 600000000`, a retired card past its horizon) and resolved it in the text, on §7a's own words ("or, if you are an heir spending after the owner") and the page's title. Opus did not measure the case. If Brian prefers r4's text verbatim, A′ (A with the lead-in fixed) is the minimum I would accept; A as written leaves the contradiction in the page's head. |

**View on the Opus report's new Important (Build impact (13) omits the
heir test).** Agreed, and independently measured before reading it (Q2
above: on RV shape 1 the heir C gets the owner's destination and no heir
line; the co-signer F gets the heir's destination and the heir line;
cause `handout::heir_shape` L702-705 testing card-seat `seeds` against
local sets). It is Important, not Minor: a wrong destination printed by
the command the heir page sends an heir to, not fail-closed, on one
ordinary condition (a later shape whose seats are not in order). It is
load-bearing for Q3 under either pick, since both Q3 texts defer to step
(3). The one correction is the TRACE sentence noted in the table: the
heir-test pins must be on plain `--for-spend` runs, as my row text has
them. I grade that ⚠ Important for the fold that writes the plan (a RED
row that cannot go GREEN as written), with a one-line fix.

**Outside the questions.** The export audit is in J3 scope by Brian's
ruling (FOLLOWUPS `mr-fold-j3-cross-verb-local-seat-audit`); nothing to
add. One measurement of mine for its scope: the hand-out run `mr member
<RV> --shape 1 --epoch 0 --slot 0 --seeds "<C>" --keys <@0 plate> <@2
plate>` (no `--for-spend`) exits 1 at this tip for an unrelated reason I
did not chase; `single_key_lines` (`only = None`) is reached by (13)'s
change anyway.

## Record

- Measurements: master `mr 0.1.0-dev (d7447993)` (the installed binary),
  scratch `/scratch/code/shibboleth/mr-fable-scratch` (RV built from r4's
  recipe with J1's N records; plates minted from `member`'s own `mk encode`
  line), removed after this report.
- Read-only on spec, TRACE, FOLLOWUPS and WORDING_REVIEW, as the brief
  requires; no plan written.
- Commits: `278be3e8` start, `7b03d39f` Q1, `526622c8` Q2, `4f053313` Q3,
  then this final commit.
