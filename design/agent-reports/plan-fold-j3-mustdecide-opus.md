Q1 A / Q2 A+ (item (13) adopted, extended to the heir test) / Q3 A; 1 new Important (on the default text of Q2), 1 out-of-scope Important (export labels)

# J3 plan must-decides: Opus architect

Brief: `coordinator/briefs/plan-fold-j3-mustdecide-opus.md`. Worktree
`/scratch/code/shibboleth/mr-plan-fold-j3`, branch `plan/fold-j3` from
`origin/master` `d7447993`. Read-only on the plan, spec, TRACE, FOLLOWUPS and
WORDING_REVIEW; this file is the only edit. Line numbers are at `d7447993`
(the r4 report's are at `a8dabd93`, 66 lines lower in §5f).

Sources: `design/agent-reports/fold-j3-spec-r4.md` I-1 to I-3 (the fix texts
are the defaults), FOLLOWUPS `mr-fold-j3-r4-renumbered-shape-mapping`,
`mr-fold-j3-r4-member-renumbered-paths`, `mr-fold-j3-r4-heir-page-destination`,
`mr-fold-j3-build`; SPEC §3 *Shapes* (L11014), §5f *Paths* (L23231-23238),
AT48 (L23671-23725), procedure 2 step 2 (L23796-23800), procedure 7
(L23920-23940), §7 `member` (L29855-29880), §7a step (3) (L32012-32045).

## What I ran (machine-settled)

`cargo build --locked -p mr-cli` (dev profile, opt-level 2; target on
/scratch): `mr 0.1.0-dev (d7447993)`. Seeds and records from
`/scratch/code/shibboleth/mr-check-scratch/fx/N.sh` (B = seat 0's, C = 1's,
F = 2's). Tip `--height 1000000 --time 1900000000`.

- **RV** (r4 I-1's fixture), rebuilt: `mr create --network testnet --shapes
  RV.shapes --seat-map B,C,F --keys "@0=<N_REC_0>" "@1=<N_REC_1>"
  "@2=<N_REC_2>" --role alice=creator:B --role bob=heir:C --role
  carol=cosigner:F --hot-cold-seed --no-other-cards-on-these-paths <tip>`,
  `RV.shapes` as r4 gives it: exit 0, set id `bac1e49726d32cad`, digest
  `bf51a0595d812e0a` (the same as r4's).
- Plates: `member --for-spend` refuses records as keys and prints the `mk
  encode` line; minted each seat's plate with `mk encode --xpub <xpub>
  --origin-fingerprint <fp> --origin-path "m/270028'/1'/<i>'"
  --policy-id-stub 13f4fbb7 --policy-id-stub 11c5f58d`, exit 0 for i = 0, 1, 2.
- `mr member <RV> --network testnet --shape K --epoch E --slot 0 --for-spend
  <tip> --seeds "<X>" --keys <the other two seats' plates>`, K ∈ {0, 1},
  E ∈ {0, 1}, X ∈ {B, C, F}: 12 runs, all exit 0. Shape 0 (identity mapping)
  is right in every run. Shape 1 prints `script:
  wsh(or_d(multi(2,@0,@1),and_v(v:pkh(@2),after(999000))))`, "member @0 =
  card @0", "member @1 = card @2", "member @2 = card @1", and then, under
  "seats in the card's numbering", local seats:
  - B: "path @0, @1: your seeds give 1 of the 2 signatures it needs; the
    rest: @1; open now" (card @1 is C, the heir; the co-signer needed is F);
  - C: "path @0, @1: … the rest: @0" (C is in no multi); "path @2: nothing
    you gave signs it" (C signs that path); step (3) "DESTINATION is the
    address `mr address` gave"; no heir line;
  - F: "path @2: your seeds sign it; open now", "warning: key @2 alone spends
    now" (F signs nothing alone); step (3) "DESTINATION is an address of a
    wallet of your own, never this card's: as an heir spending after the
    owner …", and the heir line "if you are an heir spending after the owner
    (the seeds given sign no path of slot 0 that is open today, only a later
    one): …".
  The last two bullets are new to r4: the heir test (`handout::heir_shape`,
  `crates/mr-codec/src/handout.rs` L671-726, called from `member.rs` L636 with
  card seats `seeds` L332) compares card seats with `member_key_sets`' local
  sets too. On shape 1 the heir (C) is sent to the card, and the co-signer
  (F) is called an heir.
- **SUB**, a shape k ≥ 1 that is NOT reordered but skips a seat (shape 0 as
  RV's; shape 1 `template wsh(or_d(pk(@0),and_v(v:pkh(@2),after(999000))))`;
  roles creator:B, heir:C, heir:F): create exit 0; `member --shape 1 --epoch 1
  --for-spend --seeds "B,C,F"` prints "member @1 = card @2" and "path @1: your
  seeds sign it; opens 2031-02-02 (322 days)" for card @2's path. So the
  class is every shape k ≥ 1 whose seats are not exactly @0 … @n−1 in order
  (any later shape that leaves out a seat, and, on J2's addenda, a shape
  that uses an added seat), not only reordered shapes.
- `mr export <RV> --network testnet --seeds "<C>" --keys <@0 plate> <@2
  plate> <tip>`: exit 0; shape 1's member lines read "@0, @1 any time; @2
  from height 999,000 (reached)" (card: @0, @2 any time; @1 from height): the
  same class in `export::member_unlocks` (`export.rs` L923-931). Out of the
  three questions: see "Outside the three questions".
- J2: `git diff --stat origin/master...origin/plan/fold-j2` touches design
  files only; `design/PLAN_build_fold-j2.md` on that branch names neither
  `member.rs`, `handout.rs`, `export.rs`, `address.rs` nor `lost.rs` (grep,
  0 hits). J2's `block_mapping` gives each addendum shape a local-to-chain
  seat mapping.

---

## Q1. `mr-fold-j3-r4-renumbered-shape-mapping`

**Question.** §5f's triage (`T_c`, the verdict, the sweep order, AT43, AT48
and its `With <letters>` clause, the older-epoch line) reads paths "as
`member --for-spend` reads them (`member_key_sets` …)" and compares them with
card seats. `member_key_sets` gives a shape k ≥ 1's sets in its local `@j`.
Must the triage map, and how is that written?

**Options.**
- **A** (r4 I-1's fix, the default): one sentence in *Paths* requiring the
  triage to map every set and path key to its card seat by the shape's
  mapping before any comparison, and to print card seats only; AT48's
  <letters> sentence reworded to "in card seats"; Build impact (3) extended;
  fixture RV and row `fj3_compute_renumbered_shape`.
- **B**: `lost-or-stolen` refuses a card with a shape k ≥ 1 whose mapping is
  not the identity (fails closed).
- **C**: no text; trust the implementer to map (status quo).

**Pick: A**, verbatim.

**Why.**
- §3 *Shapes* (L11014) already says shape k ≥ 1 maps local `@j` to card
  seats, and §5f *The live chain's seats* (L23303) says seat numbers are card
  seats. A only makes the reading the spec implies explicit, so it is
  decidable on the spec's own terms. No owner choice is needed.
- B refuses at the worst moment, an emergency. SUB shows the class covers
  any later shape that leaves out a seat, and J2's addendum shapes map to
  chain seats, so B would refuse on many ordinary chains.
- C fails the Sonnet-proof rule. r4 showed that a build copying `member`
  passes every fj3 row, and that the result (a missed EMERGENCY line, a
  wrong sweep order, "With C as well" naming the stolen seed) does not fail
  closed.

**Exact text (spec erratum, as r4 I-1 gives it).**
- §5f *Paths*: after "A set of seats **signs** a path when one of its
  minimal signing sets is a subset of it." (L23236-23237), add:
  "`member_key_sets` gives each set, and each path's keys, in the shape's own
  `@j` (§3 *Shapes*: shape k ≥ 1 maps its local `@j` to card seats); the
  triage maps every one to its card seat, by that shape's mapping, before any
  comparison with `T_c`, the gone seats, the surviving seats or <U>, and every
  seat, letter and <path> it prints is a card seat's (review r4 I-1)."
- AT48's <letters> sentence (L23706): replace "as `member --for-spend`'s
  shortfall text gives them" with "in card seats, in the form `member
  --for-spend`'s shortfall text uses".
- Build impact (3) (L10204): after "through `Evaluator::member_key_sets`" add
  "with each set mapped to card seats by the shape's mapping (review r4 I-1)".
- TRACE: fixture RV and row `fj3_compute_renumbered_shape`, verbatim from
  r4 I-1 **Fix (TRACE)**.

**Build note (for the plan, not spec text).** "That shape's mapping" is
`Shape::seats()` (`crates/mr-codec/src/card.rs` L1132) of the card that
holds the shape: index j gives local `@j`'s card seat. `address` already maps
this way (`address.rs` L125-130). On a J2 addendum, that card's shape maps to
chain seats. **J2 assumption:** J2's built `Shape::seats()` on an addendum
card returns chain seats, as `block_mapping` computes them in J2's plan. If
the J2 build stores them otherwise, the J3 plan states the mapping it reads
and stops to ask.

**Advice lens (RV, `signer@1 --held @0`, C stolen, runner holds B).**

| line | mapped (A) | unmapped (C) |
|---|---|---|
| verdict shape 0 | EMERGENCY, C alone, now | same (identity mapping) |
| shape 1 extra line | "can also spend shape 1 now: C alone" | missing |
| sweep order | shape 0 and shape 1 | shape 1 last |
| AT48 shape 1 | "With F as well … by its 2 of {B, F} path" | nothing, or "With C" (the stolen seed) |
| AT48 command | runs `member --for-spend --compromised --shape 1`, which is right only with Q2 | wrong shortfall (Q2) |

AT48 checked by hand against L23671-23713: <U> = {B} has no opening that is
now on shape 1 (the multi needs F, and the pkh is C's), so the second form
prints. <U> alone opens no path, so there is no "Its … path" clause. The
multi has no lock and B + F are neither in `T_c` nor gone, so the "With F as
well" clause prints. On shape 0, pk(B) is open now, so there is no AT48 line.
That matches r4's row.

**Consequence.** The triage's verdict, sweep order and AT43/AT48 seats are
right on every shape k ≥ 1, addenda included. The cost is one sentence of
erratum and one fixture and row. The AT48 command it prints is safe only once
Q2 holds too.

---

## Q2. `mr-fold-j3-r4-member-renumbered-paths` (and whether Build impact (13) is adopted)

**Question.** `member --for-spend` prints its path list, its shortfall ("the
rest: …") and "key @i alone spends" in a shape's local `@j`, under the header
"seats in the card's numbering" (§7 `member`, L29865). J3 sends the user
there from the older-epoch line, both AT48 forms, the heir page and
procedure 2 step 2. Is the fix a J3 build item (13), and what does it cover?

**Options.**
- **A** (r4 I-2's fix, the default): adopt Build impact (13) as r4 words it
  (`spend_path_lines`, `share_text`'s shortfall, `single_key_lines_of`, the
  spend recipe's per-path lines), with row `fj3_member_renumbered_shape_paths`.
- **A+**: A, plus the heir test (`handout::heir_shape` / `heir_shape_hot`),
  which picks step (3)'s <destination> and prints the heir line.
- **B**: fix `member` outside J3 (its own FOLLOWUP and PR, before or after J3).
- **C**: `member --for-spend` refuses a shape k ≥ 1 with a non-identity
  mapping.
- **D**: no fix (J3's printed commands keep pointing at the wrong text).

**Pick: A+.** Item (13) is adopted, extended to the heir test.

**Why.**
- §7 `member` already says "seats in the card's numbering", so this fixes a
  CLI defect against existing spec text, and the spec decides it without an
  owner choice.
- **⚠ Important (new, on r4's default text): r4's item (13) leaves out the
  heir test.** Measured on RV shape 1 above: the heir (C) gets "DESTINATION
  is the address `mr address` gave" and no heir line, which is the very
  re-lock §7a forbids and r4 I-3 grades. The co-signer (F) gets the heir's
  destination ("a wallet of your own") and the heir line. Both are wrong
  destinations, printed by the command J3's heir page sends an heir to (Q3).
  `heir_shape` (`handout.rs` L701-704) iterates `member_key_sets(e, 0)` and
  tests `is_disjoint(seeds)` against card seats (`member.rs` L332, L636).
  It is the same defect as the other four line families, so it belongs in
  the same item. The `hot_own` seat `heir_shape_hot` sets aside is a card
  seat (`member.rs` L615), so it is compared after the mapping too.
- B leaves J3's printed commands wrong until a separate PR lands, and the
  J3 rows could not pin the commands J3 prints (run what you print).
- C refuses on every multi-shape card where a later shape leaves out a seat
  (SUB) and on J2's addendum shapes, and `member --for-spend` is the
  recovery route.
- D fails the advice lens: "nothing you gave signs it" on the only path the
  runner can use now, during a race (r4 I-2).
- Scope stays `member`. The same class in `export`'s member labels and
  possibly in `address`'s `single_key_lines` is reported separately below,
  not added to (13).

**Exact text (spec erratum: Build impact (13), with its `owed-to-build` line in
`mr-fold-j3-build`).** This is r4's text, with the heir-test clause added and
marked [added]:

"(13) mr-cli `member --for-spend` (`handout::spend_path_lines`,
`share_text`'s shortfall, `handout::single_key_lines_of`, the spend recipe's
per-path lines, [added] and the heir test `handout::heir_shape` /
`handout::heir_shape_hot`, which picks step (3)'s <destination> and the
heir's line, §7a): on a shape k ≥ 1 each key set and seat that
`member_key_sets` gives in the shape's own `@j` is mapped to its card seat
(the shape's mapping, §3 *Shapes*) before it is compared with the seats the
seeds and plates fill [added] (in the heir test, the seeds' seats and the
hot child's seat it sets aside), and every seat these lines print is a card
seat, as their header \"seats in the card's numbering\" says; the `script:`
line, the `member @<j> = card @<i>` lines, the descriptor and the policy are
unchanged (review r4 I-2; the class FOLLOWUPS
`mr-address-compromised-shape-seats` fixed in `address`); row
`fj3_member_renumbered_shape_paths`."

FOLLOWUPS `mr-fold-j3-build` gains "**(13)** … `owed-to-build`". Its
**Freeze (r4)** line already names item (13) as added if the plan adopts this
must-decide.

**TRACE row `fj3_member_renumbered_shape_paths`.** r4 I-2's **Fix (TRACE)**
row verbatim, plus this sentence at its end [added]:

"(heir test, this decision) the C run's stderr also holds \"DESTINATION is an
address of a wallet of your own, never this card's\" and a line that starts
\"if you are an heir spending after the owner (the seeds given sign no
path\"; the B run's and the F run's each hold \"DESTINATION is the address
`mr address` gave\", and no line of either starts \"if you are an heir\"."

I worked these values out from the mapped sets with `heir_shape`'s rule
(L671-726). It reads member (e₁, 0), e₁ the first receivable epoch at a lead
of at least 2,017 blocks, which is epoch 1 at this tip (lock 1,051,560):
- C signs only pkh(C), which opens in 322 days, so it is later only, and the
  run is an heir's;
- B and F each sit in the open multi, so the run is not an heir's.

Today's unmapped output is the reverse for C and F (measured above). The
RED run must see exactly that reversal, which shows the row can fail.

**Build note (for the plan).** Pass the shape's mapping (`shape.seats()`,
already bound as `shape_seats` at `member.rs` L130) to the five functions,
or map `member_key_sets`' output once in a helper that they share. Plain
`member` (no `--for-spend`) reaches `single_key_lines_of` through the same
call (`member.rs` L344, `only` = None), so its "key @i alone spends" lines
change on shapes k ≥ 1 too. The plan names every golden output that changes
and re-pins it by name. `address.rs` L244 (`single_key_lines`) is not in
(13).

**J2 assumption.** J2's plan touches none of `member.rs` or `handout.rs`.
`member` reads a chain's shape through `chain::set_evaluator(&cards, 0,
shape.index())` (`member.rs` L156) and maps by `card_shape(…)`'s
`seats()`. The J3 plan re-checks both against the merged J2 build before
RED.

**Advice lens (RV shape 1, `--for-spend --compromised` as AT48 prints it, and
plain, as the heir page and the older-epoch line print it).**

| runner | path list (A+) | step (3) destination (A+) | today |
|---|---|---|---|
| B (owner) | "path @0, @2: … the rest: @2" (F) | `mr address` gave (plain) / the destination rule (`--compromised`) | "the rest: @1" (C, the stolen seed) |
| C (heir) | "path @1: your seeds sign it", "key @1 alone spends now" | wallet of your own + heir line | "nothing you gave signs it"; `mr address` gave |
| F (co-signer) | no "your seeds sign it", no "alone spends" | `mr address` gave | "key @2 alone spends now"; wallet of own + heir line |
| procedure 2 step 2 (race check) | "key @I alone spends" names card seats | | names local seats |

With `--compromised` the heir test is not run (`member.rs` L633-634:
`HeirShape::Unknown`, and `SweepTo::Compromised` wins), so AT48's commands
depend only on r4's four line families. The heir page's and the older-epoch
line's plain runs depend on the heir test too.

**Consequence.** Every `mr member` command J3 prints is right on shapes
k ≥ 1, and so is `member` itself for every user today, heirs included. The
cost is one more build item (13), with one row covering three runs. Without
the [added] clause, Q3's per-run destination would be wrong for an heir on
any shape k ≥ 1 whose seats are not in order.

---

## Q3. `mr-fold-j3-r4-heir-page-destination`

**Question.** Procedure 7, "An heir finds a chain in the kit" (L23920-23940),
tells the heir to sweep a late deposit on a retired card with its own `mr
member … --for-spend --seeds "YOUR_SEED"` command, "and send it to an address
`mr address` gives on the live card". On a run with the heir's shape, §7a
step (3) (L32030-32033) and that same command's output say "an address of a
wallet of your own, never this card's … not to the current epoch". Which one
does the page say?

**Options.**
- **A** (r4 I-3's fix, the default): the page defers to the run's own step
  (3). When it names a wallet of your own, sweep there with no change, never
  to a card of this set. Otherwise use the live card's `mr address`.
- **B**: always a wallet of the heir's own (the page's reader is an heir).
- **C**: keep "the live card" (the frozen text).

**Pick: A**, verbatim.

**Why.**
- §7a is normative, and r4 measured `member`'s step (3) following it on N
  (K = 1: a wallet of your own; K = 0: `mr address` gave). A makes the page
  agree with §7a and with the command the page prints, so the spec decides
  it on its own terms.
- C re-locks the deposit behind the heir's lock and opens it to the owner's
  key first: a wrong destination, worse than saying nothing (r4 I-3).
- B is safe for an heir's path, but it overrides `member` when the heir
  signs together with a co-signer by an open path (N, K = 0). There `member`
  says "the address `mr address` gave", and the two texts would disagree
  again. A has one rule: follow what the run prints.
- A is correct on a shape k ≥ 1 only with Q2's [added] heir-test clause.
  Without it, the run's step (3) is itself inverted there (measured, RV
  shape 1: the heir C gets "`mr address` gave"). **Q3 depends on Q2 A+.**

**Exact text (spec erratum, procedure 7, as r4 I-3 gives it).** At L23937-23939,
replace "and send it to an address `mr address` gives on the live card, never
to the card that held it (its \"migrate on spend\" line does not apply)."
with:

"and send it where that run's step (3) says DESTINATION is: when it names a
wallet of your own (you sign by an heir's path, after the owner), sweep it
there with no change, never to a card of this set (§7a); otherwise to an
address `mr address` gives on the live card, never to the card that held it
(its \"migrate on spend\" line does not apply) (review r4 I-3)."

The `mr procedure` page and `mr --help` (Build impact (6)), the toolkit
manual's procedure 7 (item (11)) and `scripts/fold-i-clean-procedures.py`'s
reading of §5f all take this text.

**TRACE.** Extend `fj3_proc_page_heir_chain` with r4 I-3's **Fix (TRACE)**
sentence verbatim. That is enough: the per-run destination on a shape k ≥ 1
is pinned by Q2's row (the C run on RV).

**Advice lens (every case the page reaches; the page's reader is an heir,
after the owner).**

| run's step (3) <destination> (§7a L32028-32041) | the page says | correct? |
|---|---|---|
| heir's shape: "an address of a wallet of your own, never this card's …" (N K = 1, measured by r4) | names a wallet of your own: own wallet, no change, never a card of this set | yes, §7a |
| owner's or co-signer's run: "the address `mr address` gave" (N K = 0, measured by r4: heir + co-signer by the open multi) | otherwise: `mr address` on the live card | yes, agrees with `member`; the co-signer signs the PSBT and sees the address |
| cannot be told (no receivable epoch on the retired card at the tip, likely for a late deposit; or only the set-aside test finds the heir's shape): "the address `mr address` gave, or, if you are an heir spending after the owner, an address of a wallet of your own …" | it names a wallet of your own: own wallet | yes: the page's reader is an heir after the owner, which is that form's own condition, so §7a holds. The parenthesis "(you sign by an heir's path …)" may not match if the heir signs with a co-signer by an open path, and a reader who then picks "otherwise" gets the live card: also safe. Neither reading gives a wrong card or an address of a retired card |
| `--compromised` form | the page's command never gives `--compromised` | not reached |
| shape k ≥ 1 with a non-identity mapping | as the rows above, once Q2 A+ is built | yes with Q2 A+; inverted without it (measured) |

Every command the page prints (`mr export …`, `mr member … --for-spend
--seeds "YOUR_SEED" --keys KIT_PLATES …`, `mr address` on the live card) uses
flags that exist at `d7447993`. r4 ran the `member` command (K = 0 and
K = 1, exit 0). The `mr address` command is described, not printed with
flags, so nothing can fail as printed.

**J2 assumption.** None. Procedure 7 and `member`'s step (3) are J3 text and
pre-J2 code, and J2's plan touches neither.

**Consequence.** A late deposit an heir finds on a retired card goes where
§7a and the heir's own `member` run say: the heir's own wallet when the heir
signs by the heir's path, and the live card otherwise. The page grows by
one clause.

---

## Outside the three questions

- **⚠ Important, pre-existing, same class, not decided here:**
  `export::member_unlocks` (`crates/mr-codec/src/export.rs` L923-931) labels a
  shape k ≥ 1's member lines in local `@j`. Measured on RV, `mr export … --seeds
  "<C>"`, exit 0: "member (0, 0) … @0, @1 any time; @2 from height 999,000
  (reached); shape 1", where the card reads @0, @2 any time and @1 from height
  999,000. Procedure 7 step 2 sends the heir to read `export`'s output. An heir
  holding C reads that their seat is in the any-time path, and that seat @2's
  path is the timelocked one. No command or destination is taken from these
  labels, and Q2 A+ makes the `member` run that follows correct. It is still a
  wrong result printed as card seats. Recommend a FOLLOWUP (tier
  `v0.1-blocker`, as `mr-address-compromised-shape-seats`): a cross-verb audit
  of every reader of `member_key_sets` and `member_paths` on shapes k ≥ 1,
  covering `export`'s labels, `address`'s `single_key_lines` (`address.rs`
  L244; I did not measure it, because `address` refused RV's past-deadline
  epoch 0 and I did not chase a receivable member) and `create`'s per-shape
  lines (`create.rs` L1044-1046 already pass a mapping). Whether J3 takes it
  or a later fold does is Brian's call (**NEEDS BRIAN** on scheduling only).
- r4's design concern on §5c's "For an heir" page (AT72's yearly "move any
  late deposit to the live card"): AT72 is the creator's page. I did not
  re-grade it, as it is out of scope.

## Summary for comparison with the Fable architect

| question | pick | deviation from r4's default | depends on |
|---|---|---|---|
| Q1 renumbered-shape-mapping | A | none (verbatim) | J2's `Shape::seats()` on addenda (assumed chain seats) |
| Q2 member-renumbered-paths | A+: (13) adopted | adds the heir test (`heir_shape`, `heir_shape_hot`) to (13), and a heir-test sentence to row `fj3_member_renumbered_shape_paths` (⚠ I, measured) | J2 leaves `member.rs` and `handout.rs` alone (verified for the plan) |
| Q3 heir-page-destination | A | none (verbatim) | Q2 A+ for shapes k ≥ 1 |
