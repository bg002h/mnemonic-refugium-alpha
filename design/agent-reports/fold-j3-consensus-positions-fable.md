# Fold J3 consensus, step 2: Fable's positions (Fable, high)

Worktree `/scratch/code/shibboleth/mr-fold-j3`, branch `spec/fold-j3`, head
`a5a61834`. Read: `fold-j3-consensus-critique-fable.md` (mine; I own its
positions), `fold-j3-consensus-critique-opus.md`, SPEC §5f at the J3-OPEN
sites, §5c *Kits by role* (L15468-15490), §5d *The addendum* (L20340-20475)
and *Reading a chain* (L20896-20960). SPEC line numbers are at `a5a61834`;
the spec and TRACE are unchanged since `c5a71dda` (`git diff --stat` empty),
so both critiques' line numbers still hold. Settled and not reopened: the
frozen fold J note binds; every machine check so far matches; Q1, Q2 (C′
plus "not gone"), Q3 (Opus's D) and Opus Q5 agreed in principle; both Q5s
kept, mine is Q6. Nothing edited but this file. "Opus Ln" is a line of
`fold-j3-consensus-critique-opus.md`; "Fable Ln" of
`fold-j3-consensus-critique-fable.md`.

**Summary.** One HOLD (Q4, my merged text D, with three of Opus's wordings
folded in). Q6 is **conceded to Important**: a machine check overturns the
fact my Minor grade rested on. Six (c) items; on each, Opus's words are
taken. AGREED/CONCEDE: 11 rows; HOLD: 1.

---

## 1. The unified table

| Row | Verdict | Final text source | Reason |
|---|---|---|---|
| Q1 carriers clause | AGREED | Opus L44-54 (the `--held` bullet), Opus L62-65 (AT33 gloss, my wording); the Carriers "other than the hot seat" clause is carried by Q4's Carriers text below | Opus's sentence closes *Carriers* and AT50 at the rule's site; mine fixed AT48's <U> only. Both sides adopt the AT33 gloss. |
| Q2 AT47/AT48 | AGREED | Opus L120-183 (When bullet, AT48, gloss) with my "not gone" clause as Opus wrote it (L153-159); TRACE rows Opus L185-202 | Opus's C′ with my clause, one source text. The one place the two merged texts differ for the user is (c1) below, conceded. |
| Q3 relative locks | AGREED | Opus L235-300 (a)-(e) and its TRACE pins | Same option; Opus's writes the shape-level tie, defines "now to old deposits" once, and its (a) cross-reference "as the openings round" is true (SPEC L23054-23056 "rounded down to days, as §7 `current` rounds"). My "(so it errs toward sweeping early)" is dropped: a claim where a cross-reference suffices. |
| Q4 carriers | **HOLD** | §2 below (my D: Fable L333-387, revised with Opus's "one destroyed signer is never read as every signer of it", Opus's AT50 "other than the hot seat", and Opus's root-plate-first <source>) | Opus's C(1) fails open in the typical run (the fire at the creator's: a wrong "every shape spends as before", no successor command, the correction resting on a fact the runner may not hold). D fails closed in the unusual run and the holder corrects it with no new input. |
| Q5 `--held` values | AGREED | Opus L450-482 (L22847 text, step-2 text moved first, option list, TRACE rows) plus my `none` rule as Opus worded it (L472-473) and my third TRACE case (`--held none @0`, Fable L451-452) | Opus's B; the parse rule is Important (not fail-closed, one slip). Opus's text also pins `--held` twice (exit 2) and the `mr1…` echo rule, which mine left to the implementer: (c2), (c3). |
| Q6 `hot` on an addendum without its base | **CONCEDE (Important)** | Opus L504-527 (the §5d sentence, the new step-7 bullet first, the AT79/AT86 exclusions, row `fj3_addendum_hot_needs_base`) | My Minor grade assumed `signer@<h>` on the addendum alone hits "card <d> has no seat @<i>". It does not: the addendum's seat map repeats the parent's (§5d L20344-20349) and the seat map stores the hot child's letter at `@<h>` (decode of HS′: "`@2` = K"). The literal remedy then runs as a cold-seat ITEM and can print "Not an emergency today" while the thief spends the base card's hot shape. Likelihood test in §3. |
| (c1) Q2 gloss: KIT_PLATES and when `--keys` is left out | CONCEDE | Opus L170-182 | Mine says "leaving `--keys` out when this kit holds none"; Opus's says "an mk1 plate for every seat whose seed is not in THEIR_SEEDS … leave `--keys` out when THEIR_SEEDS fill every seat", and names where a plate comes from for a seed the kit lost. My condition prints a command that fails as printed in AT49's own scenario (a creator kit's seed stolen with its plate and signer): check C8 below, exit 1. |
| (c2) Q5: `--held` given twice | AGREED (Opus only) | Opus L452-456 | User-visible: exit 2, clap's "cannot be used multiple times" (Opus check C10). My text was silent, so a build could `Append` and merge; one rule, pinned. |
| (c3) Q5: a card string swallowed by `--held` | AGREED (Opus only) | Opus L467-471: <value> "the first such value (one whose first three characters are `mr1` is printed as "mr1…")" | User-visible: with `--held @0 mr1…` the refusal must not echo the card string (as `member`'s "not echoed" does, check C6/C3c). Mine had no echo rule. |
| (c4) Q5: the `none`-with-list refusal | AGREED | Opus L472-473: "`--held none` names no seat: give it alone, or only the seats you hold" | Two wordings of one refusal (mine: "`--held none`: give `none` alone, or the seats you hold"); Opus's names why. One text. |
| (c5) Q3 AT39 <until> parenthetical; TRACE row names | AGREED | Opus L280-283, L298-300; Q2 row names Opus L194-202 | No printed form changes (the relative-only until-form can no longer print); Opus's note says so where AT39 is read. Row names follow the source text: `fj3_at48_r_empty`, `fj3_at48_not_gone`, `fj3_at48_member_no_plates`, `fj3_verdict_relative_before_absolute`. |
| (c6) Q4 AT50 form 6 <source> | CONCEDE (folded into my HOLD text) | Opus L399-406, first branch | Latent wrong pointer in the author's text and in my step-1 text: root-made B, root plate intact, `--destroyed ms1@0 --destroyed signer@0` prints "restore a new signer from B's ms1 plate", which was just named destroyed. Root plate first. |

Not a (c) item (rule text only, no change to what a user sees): Opus's Q1
sentence carries a §5c parenthetical mine lacks (take Opus's); Opus's Q2
When bullet adds "(a seed that only a retired card carries leaves <R>
empty)" (take it); Opus's Q3 (c) replaces the AT38 bullet whole where mine
edited phrases (same output; take Opus's as the one source).

---

## 2. Q4: HOLD, final text

**The user moment Opus's C(1) gets wrong.** RN, root mode: Alice the
creator (`creator:B`, her kit holds the root plate in B's own plate's
place, §5c L15476-15480), Bob the heir (`heir:D`, holds D's own ms1 plate
and an mk1 plate of B). A fire at Alice's takes the root plate and her
signer, which were stored together (AT49's "at the same place"). Bob runs
`mr lost-or-stolen RN --destroyed root --destroyed signer@0 --root-letters
B,D --held @1 --network testnet --height H --time T`.

- *Opus's text prints* (Opus L376-388, L407-411): "seed B (seat @0):
  counted as still on its own ms1 plate, which exists only if a kit other
  than the creator's lists B in its role (…): if none does, B is gone: run
  again adding `--destroyed ms1@0`"; then "no seat is left without a plate
  or signer, counting the own ms1 plates above: every shape spends as
  before"; no "then make a successor" line, no AT47 (<R> is empty); last,
  "B now exists only on its holder's signer, and on its own ms1 plate if a
  kit other than the creator's lists B in its role: if none does, tell its
  holder to engrave a plate now" (its holder died in the fire).
- *What Bob does next.* To re-run he must know the role of every other
  kit. His kit's notes give his own role; the roles of the other kits are
  in the creator's records, which the fire took. If he takes the headline
  ("every shape spends as before"), no successor is made and deposits keep
  going to every shape that needs B, which nobody can sign. Fails open;
  one condition (a fire at the creator's, the J3 verb's own AT49 scenario).
  Important.
- *D prints*: AT43's forms for each shape that uses @0, by the survivors'
  opening (or "never spendable again: its funds are lost"); "sweep <shape>
  now …" where it applies; "then make a successor replacing seats @0";
  "seat @0 (letter B): counted as gone: its root plate and a signer
  holding it are destroyed, and `mr` cannot see whether a kit holds its
  own ms1 plate (the creator's kit holds none; a kit other than the
  creator's whose role lists B does); whoever still holds B, on a signer or
  its own ms1 plate, runs this again with `--held @0`, and B is not gone";
  AT44; AT47's successor command. Bob acts on the first line; the line
  names the one input that overturns it, and he knows nobody can give it.

**The moment D over-alarms, graded.** Alice alive; Bob's signer burned at
his house, her root plate lost in a separate event; she runs `--destroyed
root --destroyed signer@1 --root-letters B,D --held @0`. D prints the gone
forms for D's shapes and "seat @1 (letter D): counted as gone: …; whoever
still holds D … runs this again with `--held @1`, and D is not gone". Bob
holds D's own plate, re-runs, and gets "no seat is left without a plate
or signer". Fails closed (a needless successor at worst, no wrong card:
AT47 would replace a seat whose holder is told, in the same output, how
to say otherwise); no printed command fails; two unusual conditions: the
root plate destroyed in an event other than the heir's signer's, and the
heir's own plate surviving an event his signer did not. Minor by the test.

**Why not the conditional prefix (Opus's step-1 C′)**: unchanged from my
critique, Fable L288-297; Opus's step-2 text withdrew it (Opus L335-339).

**Final text (replaces the merged text of Fable L333-387).**

(a) Replace L23032-23042 (the **Carriers** bullet) with:

> - **Carriers** (for `--destroyed`; walk J-E9, J-E11; J3-OPEN Q4, option
>   D). A seed's **plates** are: for a root-made seed, the root plate, and
>   its own ms1 plate only when an `ms1@` item names it, plain or with
>   `--destroyed` (`mr` cannot see whether one exists: the creator's kit
>   holds the root plate in its place, §7 `create` *Root mode: kits*; a kit
>   other than the creator's whose role lists the letter holds one, §5c
>   *Kits by role*); for any other seed, its ms1 plate. A seed has **no
>   plate left** when every plate of it is named with `--destroyed` (`root`
>   for the root plate, `ms1@<i>` or `ms1@<L>` for its ms1 plate), and **no
>   carrier left** when, besides, a `signer@` item naming it is given with
>   `--destroyed` and no seat it fills, other than the hot seat, is in
>   `--held` (a seed the runner holds now has a carrier, `--held` saying
>   so: one destroyed signer is never read as every signer of it). A seat
>   whose seed has no carrier left is **gone**; the hot seat is gone when
>   its parent seed has no carrier left and `hot` is given with
>   `--destroyed`.

(b) In step 5 (AT43), after the sentence ending "`signer@<P>` are both
given with `--destroyed`)." (L23142-23144) and before "When a
`--destroyed` item is given and no seat is gone", insert:

> Then, for each gone card seat of the positional card, ascending: "seat
> @<i> (letter <L>): counted as gone: <why>; whoever still holds <L>, on a
> signer or its own ms1 plate, runs this again with `--held @<i>`, and
> <L> is not gone", <why> "its root plate and a signer holding it are
> destroyed, and `mr` cannot see whether a kit holds its own ms1 plate
> (the creator's kit holds none; a kit other than the creator's whose
> role lists <L> does)" for a root-made seed whose own ms1 plate no
> `ms1@` item named, else "its ms1 plate and a signer holding it are
> destroyed". A gone hot seat prints no line of its own: its parent's
> seat carries it.

(c) Replace L23225-23238 (AT50's last four forms) with:

> - its seed has no plate left, a seat it fills, other than the hot seat,
>   in `--held` (review r1 M5): "<L> now exists only on your signer,
>   unless you hold its own ms1 plate: if you do not, engrave a plate
>   now";
> - its seed has no plate left, no seat it fills, other than the hot seat,
>   in `--held`: for a root-made seed whose own ms1 plate no `ms1@` item
>   named, "<L> now exists only on its holder's signer, unless their kit
>   holds its own ms1 plate (a kit other than the creator's whose role
>   lists <L> does): tell them to engrave a plate now if not"; for any
>   other seed, "<L> now exists only on its holder's signer: tell them to
>   engrave a plate now";
> - its `signer@` carrier given with `--destroyed`, a plate left: "<L>'s
>   signer is gone: restore a new signer from <source>", <source> "the
>   root plate on the offline computer (see `mr procedure
>   restoring-from-the-root-plate`), or its own ms1 plate where a kit
>   other than the creator's holds one" for a root-made seed (its root
>   plate is then left: with the root plate destroyed, a root-made seed
>   has a plate left only when a plain `ms1@` item names it, and a seat
>   named plain prints no line), else "<L>'s ms1 plate".

The author's form 5 ("… whose own ms1 plate is left (no seat it fills in
`--held`): "<L> now exists only on its holder's signer and plate: tell
them"") is deleted: under (a) it can print only for a seat named plain,
which prints no line.

(d) Status entry (L10147-10149) and marker block (L23745-23749): Q4 with A
(the author's: count unless a seat it fills is in `--held`), B (never
count unless named), C (count by default, a re-run line: Fable's step-1
report), C′ (Opus: held → carrier; the uncertain plate as a conditional
prefix, then as a re-run line before AT43), **D (written)**: B plus "held
→ carrier" and the counted-as-gone line.

(e) TRACE: `fj3_destroyed_root` (RN, `--destroyed root --root-letters B,D
--held @0`) re-pins D's line to the hedged form ("D now exists only on
its holder's signer, unless their kit holds its own ms1 plate (a kit other
than the creator's whose role lists D does): tell them to engrave a plate
now if not"); `fj3_destroyed_never` gains the counted-as-gone line with
the plain <why>; new rows `fj3_destroyed_root_signer_gone` (RN,
`--destroyed root --destroyed signer@0 --root-letters B,D --held @1`: @0
gone, "then make a successor replacing seats @0", the line with the
root-made <why>, AT47 replacing @0), `fj3_destroyed_held_is_carrier` (the
same with `--held @0`: "no seat is left without a plate or signer: every
shape spends as before", AT50 "B now exists only on your signer, unless
you hold its own ms1 plate: if you do not, engrave a plate now"),
`fj3_carriers_held_signer` (Opus L421-424, S1P, `--destroyed signer@0
--destroyed ms1@0 --held @0`: no "never spendable again", no AT47, the
same AT50 line) and `fj3_at50_source_root_plate` (RN, `--destroyed ms1@0
--destroyed signer@0 --held @1`, root plate not named: "B's signer is
gone: restore a new signer from the root plate on the offline computer
(see `mr procedure restoring-from-the-root-plate`), or its own ms1 plate
where a kit other than the creator's holds one").

Residuals, Minor, not merged: AT46's "seats <list> left only on signers"
lists the run's count (one "(as counted)" if wanted); a hot-only parent
(fills no seat) that is root-made, with its root plate and signer
destroyed while someone still holds it, has no `@<i>` to give `--held`,
so its hot seat stays gone until the holder names it some other way
(three unusual conditions; fails toward a needless successor).

---

## 3. Q6: the likelihood test, and why the grade moves

My step-1 Minor (Fable L459-494) rested on: "`signer@<h>` and
`signer@<p>` on the addendum alone both hit step 7's first refusal, 'card
<d> has no seat @<i>'". That is false, on two spec facts and one decode:

- §5d L20344-20349: an addendum's "seat map, rounds field and purpose
  number cover every card seat 0 … m_a − 1. For the parent's seats they
  repeat the parent's values". So `@<p>` and `@<h>` are card seats of the
  addendum.
- §5d L20916-20918 and L20934-20935: a card given alone is one linked
  group and its own live chain, so step 6 refuses nothing.
- Decode of HS′ (below): the seat map stores the hot child's letter at the
  hot seat ("seat map (written): `@0` = B, `@1` = D, `@2` = K"; "@2 is
  the hot seat (child 24/1 of seed E, letter K)"). On the addendum alone
  there is no hot entry (§5d L20459-20463), so `@2` reads as a cold seat
  of letter K, "the given seed of its letter fills it by letter,
  unconfirmed" (L20379-20385).

The literal path, one slip. Dan's kit: base card HN and an addendum ADD
(a new person, shapes over the parent's cold seats and the new seat; the
hot shape stays on HN). The phone is stolen. Against page 1's "every card
in your kit" (L23437-23438) he gives ADD alone: `mr lost-or-stolen ADD hot
--held @1 …`. AT79: "`hot`: this card has no hot seat; name the signer by
the seat whose seed it held, as `signer@<i>`". The phone held seat @2's
seed; AT33 would list "@2 letter K"; his kit notes name the hot child K.
He runs `… ADD signer@2 --held @1 …`. Step 7 refuses nothing (`@2` is a
card seat; the addendum "has no hot seat", so the hot-seat refusal does
not fire). `T_c` = {@2}; no shape of ADD uses @2; the verdict is AT39's
last form, "Not an emergency today. Whoever holds the signer holding K
cannot spend any shape alone." The thief spends HN's hot shape now. AT36
hedges it only when ADD's own room is above 0 (§5d L20871-20878), and
then says "addenda", not "the base card".

Test: (1) fails: it does not fail closed; it prints a wrong verdict. (2)
holds: no printed command fails. (3) fails: one unusual condition (the
addendum given alone); following AT79 as printed is not a second one.
**Important**, as Opus graded it. Opus's text (Opus L504-527) is adopted
whole: the new step-7 bullet first, `<item>` and "run again", the letter
ITEM case for a hot-only parent (on the addendum alone its letter fills
no seat, so AT86's first form would send the user to `hot`, and AT79 back
again), and the AT79/AT86 exclusions.

One refinement, offered and not required (Minor by the test: two unusual
conditions, the addendum alone and naming the phone as `signer@<h>` where
page 1 says `hot`): the same wrong verdict is reached without AT79 by a
user who names `signer@<h>` on the addendum alone directly. A seat ITEM
naming a parent seat no shape of the positional addendum uses, when its
live base card is not given, could take the same refusal: "`<item>`: seat
@<i> sits in no shape of card <d> (an addendum): give its base card with
`--card` and run again". FOLLOWUPS `deferred-minor` if not taken.

---

## 4. Machine checks

Binary: `cargo build --locked -p mr-cli` in the worktree → "Finished";
`./target/debug/mr --version` → `mr 0.1.0-dev (a5a61834)`. Fixtures: the
checker's (`/scratch/code/shibboleth/mr-check-scratch/fx`, N′ digest
`dfff4792e30fd574`, HS′ as `HS.sh` gives it). Words and strings elided.

- **Q6 (decode of HS′)**: `mr decode <HS′ strings> --network testnet` →
  "seat map (written): `@0` = B, `@1` = D, `@2` = K" and "@2 is the hot
  seat (child 24/1 of seed E, letter K)". The seat map carries the child's
  letter at the hot seat; the hot entry is separate (bundle list), which
  an addendum lacks.
- **C8, (c1)** (the AT48 command as my gloss would have it filled by a
  creator kit that lost seed B with its carriers): `mr member <N′>
  --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --height
  1000000 --time 1900000000 --seeds "<C>" "<F>"` → exit 1, "mr: seat @0,
  letter B: no seed and no plate given: give seat @0's seed with `--seeds`
  or its mk1 plate with `--keys`; kits that do not hold seat @0's seed
  hold its mk1 plate; …" (after "warning: seat @0, letter B: missing").
- **C7, (c1)** (the same with every seed): `… --seeds "<B>" "<C>" "<F>"`
  → exit 0, "path @0: your seeds sign it; open now", "path @1: your seeds
  sign it; opens 328 days after each UTXO confirms", "warning: key @0
  alone spends now".
- `mr create --help | grep -i addendum` → no match: `--addendum-to` is not
  in this tree, so an addendum fixture cannot be made here; the Q6 path
  is argued from the decode above and §5d's seat-map rule, not run.

Not machine-checkable (unbuilt): the J3 verb, so no Q4 or Q6 line was
run. Every command the texts above print is C7's shape (AT48's `member`)
or J2's `create --supersedes`, unchanged here.

author: Fable, high
