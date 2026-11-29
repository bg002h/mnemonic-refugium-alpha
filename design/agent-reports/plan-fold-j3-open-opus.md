J3-PLAN-OPEN opus: Q1 A (erratum), Q2 B, Q3 B, Q4 A, Q5 A, Q6 A (erratum), Q7 C+, Q8 A (erratum + row), Q9 B+

# J3-PLAN-OPEN answers, Opus architect (Q1-Q9)

Plan `design/PLAN_build_fold-j3.md` at `4434d924`; measured on
`/scratch/code/shibboleth/mr-j3-replay` (`target/debug/mr`), runs in
`target/arch-opus/`.

## Q1
**Question.** An addendum given with `--card`: does it take a hot seat and hot entry? (§5f gives one only to a positional addendum.)

**Options.** A: its live base card's, as for the positional one (built). B: none, as written. C: the base card it links to.

**Pick: A. Spec erratum only; no code change.**

**Why.** The options differ in no output on any chain `create` can make. Chain-wide check 4 (SPEC L21175, "the hot seat in exactly one shape") keeps every addendum's shapes off the hot seat. `fj1_add.rs:1697-1720` pins that `create --addendum-to` refuses exactly the fixture the author would need (HN plus `wsh(or_d(pk(@0),pk(@2)))`: exit 1, "…: the hot seat is in one shape of a chain"). So an addendum's `@h` reaches no shape, id or sweep line. AT41 lists the base card's `@h` once under any option, and C's retired-addendum case cannot be reached. `lost::hot_of` (lost.rs:1099) is A: `chain.live_base_of(c)`'s entry, or none.

**Consequence.** None. The spec and the code then say the same thing.

**Exact change.** In §5f *Seats and seeds of an ITEM*, after "(else step 7 refuses every item that needs that card; J3-OPEN Q6)." insert: "An addendum given with `--card` takes its live base card's hot seat and hot entry the same way, when that card is given, and none otherwise (J3-PLAN-OPEN Q1, option A; chain-wide check 4 keeps every addendum's shapes off the hot seat, so no line depends on it)." No TRACE row (`create` refuses the fixture; `fj1_add`'s check-4 leg pins that). Plan §3.2: "J3-PLAN-OPEN Q1 ANSWERED: A".

**Built option matches?** Yes. The code needs no change; only this erratum is added.
## Q2
**Question.** `mk1@<i>` naming a seat the positional card lacks: refuse it?

**Options.** A: not refused (built). B: the seat refusal, as for `@<i>`, `ms1@<i>`, `signer@<i>` and `--held`.

**Pick: B.**

**Why.** Measured on the replay build, with a three-seat testnet card (the `m11_golden` card):
```
$ mr lost-or-stolen <C1> <C2> mk1@7 --network testnet --held none --height 1000000 --time 1900000000
… Optionally make a successor with new rounds for seats @7: see `mr procedure a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen`
journal: DATE: an mk1 plate of seat @7 reported missing or taken; …
seat @0 (letter A): assumed safe, since you did not name it
seat @1 (letter B): assumed safe, since you did not name it
seat @2 (hot): assumed safe, since you did not name it
exit 0
$ mr lost-or-stolen <C1> <C2> ms1@7 …
mr: `ms1@7`: card f0098c948e2d3508 has no seat @7; its seats are @0, @1 and @2
exit 1
```
Only a typo reaches this. Under A, the seat whose plate was really lost is called "assumed safe", the journal names a seat that does not exist, and the advice points at a successor `create` refuses. That is a wrong result, not a clean refusal.

**Consequence.** One more arm in the check; a typo gets refused and the user types it again.

**Exact change.**
- Spec erratum, §5f step 7: "a seat ITEM or a `--held` seat naming no card seat of it" becomes "a seat ITEM, an `mk1@<i>` item (plain or with `--destroyed`) or a `--held` seat naming no card seat of it (J3-PLAN-OPEN Q2, B)".
- Code, `crates/mr-cli/src/lost_or_stolen.rs`, in step 7's `for it in &items` match, before `_ => {}`:
```rust
            Item::Mk1(i) if usize::from(*i) >= n => {
                return Some(lost_text::no_such_seat(&text, &d, *i, &seat_list(c0)));
            }
```
  The `lost_text::no_such_seat` doc gains ", or an `mk1@<i>` item".
- TRACE `fj3_refuse_seat_out_of_range` gains a leg: "`mk1@7` (and `--destroyed mk1@7`): exit 1, \"mr: `mk1@7`: card <d> has no seat @7; its seats are …\" (the same form), no triage on stdout". It kills dropping the new arm.

**Built option matches?** No.
## Q3
**Question.** `member`'s `script:` line on a shape k ≥ 1 prints the shape's own `@j`, beside lines in card seats.

**Options.** A: unchanged (built). B: in card seats (`shape.in_card_seats`), like every other line. C: in the member's numbering.

**Pick: B.**

**Why.** The settled D1 rule is "print card seats", and under A one screen contradicts itself. RVR(off keep) slot 1 prints "shape 1: drops: @0, @2" (card seats) beside "shape 1: script: wsh(and_v(v:pkh(@2),after(1051560)))". That `@2` is local and means card `@1` (RV shape 1 `seats()` = [0, 2, 1], step L), so a reader takes it for the dropped seat. Templates are typed in card seats, so B also matches what the user wrote.

**Consequence.** On k ≥ 1 the script line shows card seats. Shape 0 is unchanged (its mapping is the identity).

**Exact change.**
- Spec erratum, status block Build impact (13): "the `script:` line, the `member @<j> = card @<i>` lines, the descriptor and the policy are unchanged" becomes "the `member @<j> = card @<i>` lines, the descriptor and the policy are unchanged, and (14)'s mapping covers the `script:` line too (J3-PLAN-OPEN Q3, B)".
- Code, `crates/mr-cli/src/member.rs` (step M's block at plan L1608): replace the `.map(|l| { if l.starts_with("script: ") { l } else { shape.in_card_seats(&l) } })` with `.map(|l| shape.in_card_seats(&l))`, and the comment with "Every line in card seats (J3 Build impact (14); J3-PLAN-OPEN Q3, B)."
- TRACE `fj3_member_renumbered_member_lines` leg (1): "shape 1: script: wsh(and_v(v:pkh(@2),after(1051560)))" becomes "shape 1: script: wsh(and_v(v:pkh(@1),after(1051560)))", and its parenthesis "(13)'s `script:` line unchanged" becomes "the `script:` line in card seats". The fold re-measures the literal. It kills leaving the script line unmapped. Plan row table L538 and L1070: "the `script:` line mapped too (leg 1)" becomes "the `script:` line unmapped (leg 1)".

**Built option matches?** No (a one-line change).
## Q4
**Question.** On an addendum, `create`'s "template, in the stored numbering:" prints the stored `@j` ("wsh(multi(2,@0,@1))" for card seats @0, @3) with no map line.

**Options.** A: unchanged (built). B: add a map line.

**Pick: A.**

**Why.** The label is accurate: this is the wire text, the same numbering the card stores. No command, comparison or later step reads it. The role table, kit notes and the audit-fixed lines that follow are in card seats (Build impact (14)). Nothing wrong reaches a card, a seat binding or a command (likelihood test (1) to (3)).

**Consequence.** None.

**Exact change.** Plan §3.2: "J3-PLAN-OPEN Q4 ANSWERED: A". No plan change otherwise.

**Built option matches?** Yes, no plan change.
## Q5
**Question.** Two audited readers that no fixture reaches (`create`'s same-seed lines and `CostUnsignable` on an addendum's shape 0).

**Options.** A: defer as `deferred-minor` (built). B: map them now, with no row.

**Pick: A.**

**Why.** The first is unreachable: new seats take fresh letters (AT15), and the hot pair is kept out of addendum shapes (check 4, Q1). The second fails closed. B would add code with no row, the unpinned class J2's review graded.

**Consequence.** None observable.

**Exact change.** Keep the author's FOLLOWUPS `mr-fold-j3-audit-unreached-readers`, adding to **What:** "the first is unreachable while AT15 and chain-wide check 4 hold (J3-PLAN-OPEN Q5)". Plan §3.2: "J3-PLAN-OPEN Q5 ANSWERED: A".

**Built option matches?** Yes, no plan change.
## Q6
**Question.** AT50 for the hot seat when its seatless parent has no carrier left but the hot seat is not gone (HS, `--destroyed ms1@E --destroyed signer@E`, `hot` kept or `@2` held).

**Options.** A: no line (built). B: the fourth form as written. C: a new line.

**Pick: A, with a spec erratum.**

**Why.** B prints "E now exists only on its holder's signer: tell them to engrave a plate now" when the same run names E's signer destroyed, which is false. Under A nothing false prints. The run still prints AT47's H-N line ("its parent E, which fills no seat, is replaced"), because §5f *<R>* puts `@<h>` in <R> when both of the parent's carriers are destroyed. So the user is told what to do. This is the only case where a seed has no carrier left and its seat is not gone. A cold seat's seed with no carrier left makes the seat gone, and the second bullet already prints no line for that.

**Consequence.** One line fewer, and nothing is lost.

**Exact change.** Spec erratum, §5f item 12 (AT50), second bullet: "the seat gone, or named plain: no line (AT43, AT41 cover it);" becomes "the seat gone, its seed with no carrier left (*Carriers*; the hot seat whose parent has none: AT47's H-N or H-S line replaces the parent), or named plain: no line (AT43, AT41 cover it; J3-PLAN-OPEN Q6, A);". The row stays `fj3_hot_gone_three_conditions` leg 2 (as built), and its TRACE text cites "J3-PLAN-OPEN Q6 A".

**Built option matches?** Yes. Only the spec erratum is added.
## Q7
**Question.** AT47's fresh letter can be one that a `--sibling` set uses, because the verb reads no siblings. `create` then refuses the printed command (AT15).

**Options.** A as written; B a warning sentence after line 5; C a `--sibling` flag on the verb; D the full sibling answer as a required flag; **C+** (mine): C optional, plus a one-line hint when no `--sibling` is given.

**Pick: C+.**

**Why.** A breaks "run what you print": the command fails as printed (AT15, measured by the author). B still prints a failing command. It warns only after the seed is made, leaves the user to find a free letter by hand, and line 6's AT76 then names the wrong letter. D adds a required answer to an urgent verb and changes every row's invocation. With C+, users without siblings get a command that works, and users with siblings are told to re-run before making any seed. Code read, not run: `create`'s freshness set (`chainrun::named_digests`) is the chain cards, `--sibling` and `--bundle-card`, and AT47's "…" never gives `--bundle-card`, so the chain plus `--sibling` letters are fresh in that `create`.

**Consequence.** One new optional flag (with the manual in lockstep, step T), one new hint line, and the letters step reads the siblings. The chain logic does not change.

**Exact change.**
- Spec erratum §5f *Invocation*: after `[--card <mr1> …]` add `[--sibling <mr1> …]`. After the `--card` sentence add: "`--sibling` gives each other card of the owner's on these origin paths, one card per value (a chunked card's strings in that one value, separated by spaces), as `create`'s `--sibling` takes an mr1 card; the verb reads it only for the letters it names (AT47's *Letters*): it is not a card of the chain, and no other step, line or text reads it." Step 3: "the positional card, then each `--card`, then each `--sibling`".
- §5f AT47 *Letters*: "the lowest letter that no card given to this run names" becomes "… no card given to this run, `--sibling` cards included, names". AT17's <list> counts them as well.
- §5f AT47 *The lines*: insert after line 2 "2a. when line 3 or 4 prints and this run was given no `--sibling`: \"these letters leave out only what the cards given to this run name: if you have another card on these origin paths (one the command below takes as `--sibling`), run this again with each such card as `--sibling` before you make any seed\"".
- Code: `crates/mr-cli/src/lost_or_stolen` gains the clap arg `sibling: Vec<String>` (help: "Another card of the owner's on these origin paths, one card per value (a chunked card's strings in one value, separated by spaces), read only for its letters; repeat for each card"). Step 3 decodes each as `--card` values are decoded. `succ.rs`'s letter set unions `letters_named(c)` over the siblings. The constant is `lost_text::AT47_SIBLING_HINT` (the text above), pushed after line 2's.
- Rows: every AT47 exact block that prints line 3 or 4 gains the hint line before the first seat line (the author counted 14 rows). New row **`fj3_at47_sibling_letters`** (file `fj3_at47.rs`, Kind O), on N with the author's probe sibling (a first card on N's origin paths with letters A, K, L):
  - (i) `ms1@2 --held @0 --sibling <S>`: line 3 is the one-letter form for D (copy … divide; the probe's AT15 list begins "D = words copy … divide"), and there is no hint line.
  - (ii) that command, filled as in `fj3_at47_runs_carry_over` with D's KEY and WORD1 and `--sibling <S>` in place of `--no-other-cards-on-these-paths`: exit 0, "card digest:".
  - (iii) without `--sibling`: the hint line is right before "seat @2: ".
  - (iv) `--sibling` with a value that does not decode: exit 1, its value position named.
  - Kills: the siblings left out of the letter set ((i), (ii)); the hint printed always or never ((i), (iii)); the siblings not decoded ((iv)).
- FOLLOWUPS `mr-fold-j3-spec-asides` A2: "decided J3-PLAN-OPEN Q7 C+ (owed-to-build, closed by GREEN S)". The flag reaches the manual through step T, which must say so in the toolkit PR.

**Built option matches?** No.
## Q8
**Question.** AT48's <letters> with several alternatives of two or more seats: §5f's gloss ("one set's letters joined as a list, several alternatives joined by \" or \"") or `member`'s forms ("any 2 of …")?

**Options.** A: §5f's gloss (built). B: `member`'s forms.

**Pick: A, with an erratum that drops the contradictory "the form `member` uses" and fixes the order.**

**Why.** TRACE pins the gloss's one-set form ("With B and C as well", `fj3_at48_shortfall`), and `member`'s one-set form ("@0, @2") differs, so B breaks a pinned row. Neither gives a wrong result. Built: `h_letters` joins with `and_list` and " or ", in `fewest_with`'s BTreeSet order, which the spec does not state.

**Consequence.** Wide quorums get "C and D or C and F". No fixture reaches that case today.

**Exact change.**
- Spec erratum, §5f *AT48*: "in the form `member --for-spend`'s shortfall text uses: one set's letters joined as a list, several alternatives joined by \" or \" (§7 `member`)" becomes "each set's letters joined as a list (§5d's join: \"B and C\", \"B, C and F\"), and, when several sets of that fewest size sign such a path, the sets in ascending order of their card seats (compared seat by seat, lowest first) joined by \" or \" (J3-PLAN-OPEN Q8, A)".
- New TRACE row **`fj3_at48_letters_alternatives`** (file `fj3_lost.rs`, codec, Kind O): `mr_codec::lost_text::h_letters(&[BTreeSet::from([1u8, 2]), BTreeSet::from([1, 3])], &[1, 2, 3, 5])` == "C and D or C and F", and `h_letters(&[BTreeSet::from([0u8, 1, 2]), BTreeSet::from([0, 1, 3])], &[1, 2, 3, 5])` == "B, C and D or B, C and F". It kills: the joiner " or " changed, a set joined other than by `and_list`, and `member`'s "any 2 of" form. (`fewest_with`'s order has no CLI fixture; that is left as a known survivor in plan §7.)

**Built option matches?** Yes for the code. The erratum and the one unit row are added.
## Q9
**Question.** The destination rule's (b), printed by `member --for-spend --compromised` on a seed theft too (AT48, the older-epoch line), says "`mr lost-or-stolen` with `hot` prints its command"; read literally on a hot card it gives a successor that keeps the stolen seat.

**Options.** A as frozen; B the author's one-clause erratum to (b); C B plus "`--kits-updated` its digest"; **B+** (mine): B, and the same seed-theft words in the rule's header and (a), which have the same defect.

**Pick: B+.**

**Why.** B is true for a hot loss and a seed theft alike, and changes no behaviour. A fails the advice lens: the successor silently keeps the stolen seat. C's extra words are M-6, which fails closed (AT3 names the digest), so it stays Minor. On the replay, `handout::destination_rule()` (handout.rs:850) prints one rule for every `--compromised` run, and its header and (a) are hot-only too: "no key of the lost device can spend", "(a) … on which no child that was ever on the lost device … fills any seat". On a seed theft there is no lost device, so read literally both conditions are empty. (a) then allows another card in every kit on which the stolen seed fills a seat (one seed in two sets is ordinary). Procedure 2 step 3 is right ("uses no compromised seed"), but the rule `member` prints beside the sweep command contradicts it. That is a wrong destination, the I-4 note's class, so it is decided here.

**Consequence.** Three printed lines change. No logic changes.

**Exact change (answers' fold).**
- Spec erratum, §5f *The hot-device recipe per shape*, the quoted (b) line: replace "(`mr lost-or-stolen` with\n`hot` prints its command)" by "(`mr lost-or-stolen`, given every item that is lost or stolen, prints its command)". Replace "prints\nthe destination rule's (b) and (c) lines (`handout::destination_rule`)\nas:" by "prints the destination rule's header, (a), (b) and (c) lines (`handout::destination_rule`) as: \"destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device or of a compromised seed can spend, in this order:\", \"  (a) a member of another card already in every kit on which no compromised seed (a stolen one, or a child that was ever on the lost device, or on any device or cloud backup synced with it) fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)\",". The status block's Build impact (10) gains: "(erratum, J3-PLAN-OPEN Q9, B+: the header, (a) and (b) as §5f quotes them)".
- Code: in K3, replace (b)'s literal as below. A new edit **K3a** (`crates/mr-codec/src/handout.rs`, replace) swaps the header and (a) string literals for the two texts above, wrapped as the file wraps them.
- (b)'s new text, used everywhere: `  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)`.
- The literals, **six** places, not five: K3; R701 (`fj3_destination_rule_lines`, its header, (a) and (b) entries); K18; K19; R710 (`m14_regtest_hot_lost_step4`'s `has` literal); **T10** (the toolkit manual's (b) block; it also gains the header and (a) blocks, and its lead-in becomes "its header, (a), (b) and (c)"). K18 and K19 each gain a second replace block for the header and (a) lines of the snapshot.
- TRACE `fj3_destination_rule_lines`: the Quote becomes "a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command)", and the row text "its destination rule's header, (a), (b) and (c) lines are §5f's". Mutation it kills: reverting any one of the three literals (each is pinned exactly). It adds no allowlist entry, because this PR writes the row.
- FOLLOWUPS: `mr-fold-j3-spec-r3-deferred-minors` I-4 note and `mr-fold-j3-spec-r4-deferred-minors` M-3 become "decided J3-PLAN-OPEN Q9 B+ (owed-to-build, closed by GREEN K)".
- K-D11 becomes: "The (b), (a) and header lines are §5f's erratum texts (J3-PLAN-OPEN Q9 ANSWERED: B+)".

**Built option matches?** No (built A).

## For the answers' fold
- Nine "J3-PLAN-OPEN Qn ANSWERED: <pick>" lines, as above (step 0 counts 9).
- New rows: `fj3_at47_sibling_letters` (Q7) and `fj3_at48_letters_alternatives` (Q8). That makes FJ3 182 → 184 and D16's added rows 70 → 72, and step 1.4's count row and §4.3 change with them. Changed rows: `fj3_refuse_seat_out_of_range` (Q2), `fj3_member_renumbered_member_lines` (Q3), every AT47 exact block that prints a seat line (Q7), and `fj3_destination_rule_lines`, `m14_regtest_hot_lost_step4`, `m11_golden_member` and `m11_golden_pinned_constants` (Q9). The spec errata in Q1, Q2, Q3, Q6, Q7, Q8 and Q9 strand quotes. Per CLAUDE.md, the PR that writes these rows fixes their quotes, so `trace-quote-check` must end at `0 new … 0 stale`.
- Each decision that changes behaviour (Q2, Q3, Q7, Q9) gets an `owed-to-build` FOLLOWUPS line, closed by its GREEN commit (V, M, S, K; Q7's manual by T).
- ⚠ Beyond the question as asked: Q9's header and (a) lines are a wrong destination on a seed theft (Important by the likelihood test: a wrong result). B+ decides them. Plan defect: K-Q1's "five literal edits" misses T10, the manual's copy of (b).
