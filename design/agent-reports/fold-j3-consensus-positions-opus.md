# Fold J3: J3-OPEN consensus, step 2, positions (Opus, high)

Worktree `mr-fold-j3`, branch `spec/fold-j3`, head `a5a61834`. Its only
change since `c5a71dda` is the two step-1 critiques (`git diff --stat
c5a71dda a5a61834`), so SPEC line numbers are still those of `c5a71dda`.
Inputs were `fold-j3-consensus-critique-opus.md` ("OC" below, my side)
and `fold-j3-consensus-critique-fable.md` ("FC"). Some points are
settled and are not reopened here: the frozen note, every machine check
so far, Q1-Q3 in principle, and Q5 (Important). Nothing was edited but
this file.

## The table

| # | item | call | final text source | reason |
|---|---|---|---|---|
| Q1 | hot seat in `--held`, *Carriers* clause | **AGREED** | OC L47-60 (FC L55-60 quotes it as "verbatim" but differs; take OC's) | Both sides agree. The difference in wording is in spec prose only. |
| Q2 | AT48: C′ plus the "not gone" clause | **AGREED** except rows c1 and c2 | OC L120-202 | Fable conceded C′. The two texts still differ at c1 and c2. |
| Q3 | D, the oldest deposit's case | **AGREED** | OC L235-300; delete range L23119-**23124** (note n2) | Fable conceded and adopted OC's text. |
| Q4 | carriers after `--destroyed` | **CONCEDE** to Fable's D, with c5 | FC L333-387, plus the c5 word fix | Fable's D gives the right verdict in the typical event, a fire at the creator's place. Mine gave a false "spends as before" there. |
| Q5 | `--held @0 @2` | **AGREED** except rows c6 and c7 | OC L452-482, plus FC L437-438 (the "one list; `none` alone" sentence), plus c6 | Both pick B, with the step-2 order and a `none` refusal. |
| Q6 | `hot` on an addendum given without its base card (AT79) | **HOLD, Important** | this report, §Q6 | Fable's Minor rests on a false premise. Followed literally, AT79 gives exit 0 and "Not an emergency today" while the thief can spend now. |
| c1 | Q2 gloss: KIT_PLATES when a kit-listed seed is lost with all its carriers | **HOLD, Important** | OC L170-182 | Filled as Fable's gloss says, AT48's command fails as printed (check X1). |
| c2 | Q2: the trigger of the "With <letters>" clause | **HOLD** (Minor; the output is undefined otherwise) | OC L153-159 ("…not in `T_c` and not gone") | Fable's trigger lacks "not gone", so the row `fj3_at48_not_gone` has no defined output. |
| c3 | Q3 TRACE: the sweep-order pin | **HOLD** (settled by the existing text) | OC L296-297 ("sweep order: shape 0 and shape 1") | FC L257 pins "shape 0, shape 1". The list joiner is ", … and": `fj3_verdict_at40` (TRACE L6736) already pins "sweep order: shape 0 and shape 1". |
| c4 | Q5 TRACE: the AT37 pin | **HOLD** (settled by the existing text) | FC's row with "you hold seats @0 and @2" | FC L448 pins "you hold seats @0, @2". That is the same joiner defect as c3. |
| c5 | Q4: who holds a root-made seed's own ms1 plate (AT50's new form 4, and the line's <why>) | **HOLD, Important** | this report, §c5 | "a kit whose role lists <L> does" is false for the creator's kit (L15476-15480). It tells the creator to skip the plate she must engrave. |
| c6 | Q5: `--held` given twice | **CONCEDE** (I drop my refusal in favour of merge) | this report, §c6 | This CLI merges a repeated variadic flag (check X2). Merging also makes Q4's "run this again with `--held @<i>`" work when it is appended. |
| c7 | Q5: the `none` refusal's wording | **CONCEDE** to FC | FC L445 | The two wordings mean the same. |
| c8 | Q5: echoing an mr1 string in the `--held` refusal | **HOLD** (Minor) | OC L470-471 ("…printed as \"mr1…\"") | FC is silent, which leaves the implementer to choose. `member` never echoes a card string. |
| c9 | Q1: the AT33 gloss | **AGREED** (adopt it) | OC L62-65 | FC offers it as optional and does not oppose it. |
| c10 | Q5: the main `--held` refusal's wording | **AGREED** (OC's "so give …") | OC L467-470 | The two wordings mean the same. |

Counts: 6 AGREED (Q1, Q2, Q3, Q5, c9, c10), 3 CONCEDE (Q4, c6, c7), 7
HOLD (Q6, c1, c2, c3, c4, c5, c8).

## Q6: HOLD, Important

**Fable's premise is false.** FC L466-470 says that `signer@<h>` and
`signer@<p>` on the addendum alone hit step 7's "card <d> has no seat
@<i>". The spec says otherwise:
- An addendum's seat map "cover[s] every card seat 0 … m_a − 1. For the
  parent's seats they repeat the parent's values" (L20343-20345).
- Its new seats are numbered above every seat of the base card
  (L20333-20335).

So Dan's addendum, "the card that added his seat", has seats @<p> and
@<h>. With no hot entry, @<h> there is an ordinary seat whose letter is
the hot child's letter.

**The user moment** (HN; AH, an addendum of HN that adds seat @3):
1. **Dan's run.** Dan's phone is stolen. He runs `mr lost-or-stolen <AH>
   hot --held @0 …` and does not give HN.
2. **The refusal.** AT79 refuses with exit 1: "`hot`: this card has no
   hot seat; name the signer by the seat whose seed it held, as
   `signer@<i>`". (Step 7: the addendum has no hot seat, L22887-22889.)
3. **He follows it.** The phone held the hot child X0. AH's seat @2 is
   X0's (AT33 on AH lists "@2 letter X0"), so Dan runs `signer@2`.
4. **Nothing refuses it.** The hot-seat refusal needs a hot entry,
   which AH does not have.
5. **The wrong verdict.** `T_c` = {@2}. The hot seat sits in one shape
   of the chain, a shape of the base card (chain-wide check 4,
   L21029-21031; `--hot` is refused with `--addendum-to`,
   L20464-20472). So no shape of AH uses @2, and AH has no compromised
   shape. AT39 prints, exit 0: "Not an emergency today. Whoever holds
   the signer holding X0 cannot spend any shape alone." (L23113-23118).
   In fact the thief can spend HN's shape 1 now.
6. **The same result by letter.** If Dan names `@X0` instead, he reaches
   the same result through AT86's cold-seat form ("letter X0 is seat
   @2's: name it as `@2` …"). So my step-1 claim that "a cold seat's
   letter keeps AT86's cold form, which is right" was wrong for this
   case, and my step-1 rule (`hot`, plus letters that no seat has) does
   not close it.

**The likelihood test.**
- (1) Does it fail closed? **No.** The first refusal does, but it names
  the wrong problem ("this card has no hot seat") and the wrong remedy.
  Its literal path exits 0 with a false "Not an emergency".
- (2) Does a printed command fail as printed? No, it holds: nothing
  fails, and the run succeeds wrongly.
- (3) The unusual conditions are two: (i) the addendum is given
  positionally; (ii) its base card is left out. Following the refusal
  is not a third condition.

Condition (1) fails, and a wrong result stays C or I however rare. So
this is **Important**. It is the same class as Q5: a wrong emergency
verdict that a slip and a literally followed refusal produce.

**Why the refusal must cover parent seats.** Without HN, `mr` cannot
tell which parent seat of AH is the hot seat. So the only rule a build
can implement that closes the AT79 → `signer@<h>` path refuses every
item that names a parent seat. Such a run also silently misses the base
card's shapes for any parent seat. New seats and privacy items are
judged correctly from the addendum alone: no base shape uses a new
seat, since its letter is fresh (L20338-20340).

**Final text.**

(a) L22888-22889: "(else it has no hot seat)" becomes "(else step 7
refuses every item that needs that card; J3-OPEN Q6)".

(b) Step 7: insert as its **first** bullet:

> - when the positional card is an addendum and its live base card is
>   not among the cards given (J3-OPEN Q6, option B): any item but
>   `mk1@<i>`, `card`, `journal` and a seat ITEM naming one of the
>   addendum's new seats (card seats m_a − n_new … m_a − 1, §5d *The
>   addendum*): "`<item>`: card <d> is an addendum of set <parent set
>   id>, and its base card is not given: the base card holds the hot
>   seat and every shape of the seats it shares with this card, so `mr`
>   cannot judge `<item>` from this card alone: give the base card and
>   every other card of this set with `--card`, and run again", <d> the
>   positional card's digest and <item> the first such item in step 7's
>   order;

In AT79 (L22986), "on a card with no hot seat" becomes "on a card that
is no addendum and has no hot seat". AT86's forms are unchanged, because
the new bullet now runs before them.

(c) TRACE:
- New fixture **AH**: J1's A command with `--addendum-to HN` in place of
  `--addendum-to N`, HN's `--role` values plus `--role dan=cosigner:G`,
  and `--keys @0=B0r0 @3=G3r0`. `A.shapes` is unchanged, so n_new is 1
  and the new seat is @3.
- New row `fj3_addendum_needs_base`, runs on AH alone:
  - `hot --held @0`: exit 1 with the text and `hot`;
  - `signer@2 --held @0`: exit 1 with `signer@2`;
  - `@X0 --held @0`: exit 1 with `@X0`;
  - `ms1@3 --held @0`: exit 0 (a new seat);
  - `mk1@2 --held @0`: exit 0 (a privacy item);
  - `hot --held @0` with `--card <HN's strings>`: exit 0, and AT40
    prints.
- `fj3_refuse_at79` (N) is unchanged.

## c1: HOLD, Important (the Q2 gloss)

**The user moment.** Card N with `creator:B,C,F`. A burglary takes B's
signer and B's plate. Alice runs `signer@0 ms1@0 --held @1,@2`.

1. **What prints.** Shape 1 is compromised, because B's path is open
   now. <U> = {C, F} reaches it by C's `older(52560)` path, so AT48's
   first form prints its `mr member` command.
2. **What Fable's gloss says.** "KIT_PLATES this kit's mk1 plates,
   leaving `--keys` out when this kit holds none." The creator's kit
   holds none.
3. **She runs it.** She runs the command with `--seeds "<C>" "<F>"` and
   no `--keys`. It exits 1 (check X1).
4. **What would work.** It runs only with seat @0's mk1 plate from
   another kit (step-1 check C9, exit 0).

So a printed command fails as printed. Fable's own grade for fix 3(a)
was Important, and the same holds here.

**Final text:** OC L170-182, with KIT_PLATES as "…for a seat whose seed
you no longer hold, any kit whose role does not list its letter holds
one; leave `--keys` out when THEIR_SEEDS fill every seat". The row
`fj3_at48_member_no_plates` carries both forms (C2 and C9).

## c2: HOLD (the "not gone" trigger)

FC L145-150 triggers on "seats outside `T_c` and <U>" and filters out
the gone seats only inside <letters>.

**The user moment.** N, `ms1@2 --destroyed ms1@1 --destroyed signer@1
--held @0`:
- C is the only seat outside both sets, and C is gone.
- So FC's trigger fires with an empty <letters>, and the output is
  undefined.
- It should be OC's " No path of it opens to the seeds you hold: tell
  the holders of its seats."

**Final text:** OC L153-159, which puts "and not gone" in the trigger.

## c5: HOLD, Important (Fable's Q4 text)

**The rule.** "A kit holds the ms1 plates of the letters its `--role`
lists … the root plate stands in for the ms1 plates of every letter the
creator lists that a root made" (L15476-15480). So the creator's role
lists B, but her kit holds no own ms1 plate of B.

**The user moment.** RN, Alice the creator. Her root plate is destroyed
in a flood at the bank, and her signer is safe. Bob runs `--destroyed
root --root-letters B,D --held @1`.
- B has no plate left and has a carrier, so FC's new AT50 form 4
  prints: "B now exists only on its holder's signer, unless their kit
  holds its own ms1 plate (a kit whose role lists B does): tell them to
  engrave a plate now if not".
- Bob passes this on to Alice. Her role lists B, so the line tells her
  she holds the plate, and she does not engrave one.
- B then lives on one signer with no backup. That is advice that leaves
  a seed with no backup, the class the advice lens forbids.

FC's <why> clause, "(the creator's holds none; a kit whose role lists
<L> does)", is right only if "a kit" is read as "another kit".

**Final text:**
- **AT50 form 4.** For a root-made seed whose own ms1 plate no `ms1@`
  item named: "<L> now exists only on its holder's signer, unless their
  kit holds its own ms1 plate (a kit other than the creator's whose role
  lists <L> holds one; the creator's kit holds the root plate in its
  place): tell them to engrave a plate now if not".
- **<why>.** "…and `mr` cannot see whether a kit holds its own ms1 plate
  (a kit other than the creator's whose role lists <L> does; the
  creator's holds none)".
- **TRACE.** `fj3_destroyed_root` pins D's line in this form.
- **Optional, Minor and not held.** Print FC's counted-as-gone line
  before AT43's forms rather than after them. In the rare over-alarm
  case, "counted as gone" is then read before "never spendable again".

**Why I concede the rest of Q4.** FC's own user moment holds. In a fire
at the creator's place (root plate and her signer), my default printed
"spends as before" first, and the truth followed only in a line after
it. D prints the true verdict first. Its over-alarm needs a non-creator
seed's signer to be destroyed in the same event as the root plate. It
fails toward a successor that was not needed, and the line routes the
case to the holder. FC also adopts held → carrier, which closes my
two-signer case. Form 5 becomes unreachable and is rightly deleted. Form
6's <source>, the root plate, is now always true for a root-made seed
that no `ms1@` item names, which also fixes my step-1 latent pointer. My
step-1 TRACE row `fj3_carriers_held_signer` used fixture S1P, which does
not exist. That row is dropped, and FC's `fj3_destroyed_held_is_carrier`
replaces it.

## c6: CONCEDE (`--held` given twice merges)

`member` merges a repeated `--seeds` (check X2). L22847 becomes:

> `--held` takes one or more values, up to the next flag, and may be
> given more than once (J3-OPEN Q5, option B). Each value is `none` or a
> list of seats, and all of them are one list, so `--held @0 @2` and
> `--held @0 --held @2` read as `--held @0,@2`. A card string or an ITEM
> after it is read as its value and refused (step 2), so give them
> before it.

It is clap `num_args(1..)` with append, never `required` (FC's build
note). Under my step-1 refusal, a holder who appended FC's Q4 re-run
"`--held @<i>`" to a command that already had `--held` would get exit
2. Merging removes that.

## Notes that change no output (for step 3, no call needed)

- **n1, Q1.** FC L58-60 presents OC's sentence as verbatim, but it is a
  paraphrase. Take OC L47-54.
- **n2, Q3.** The Old deposits bullet spans L23119-23124. Its last line
  is "confirmation (§7a step (1)).", as `sed -n 23117,23126p` shows. So
  FC L242's "L23119-23123" leaves that fragment behind.
- **n3, Q3.** Rounding rationale: take OC's "as the openings round",
  which ties it to L23053-23054. FC's "errs toward sweeping early" is
  not wrong.
- **n4, row names.** Step 3 should pick one name for each pair:
  `fj3_at48_r_empty` or `fj3_at48_without_r`; `fj3_at48_member_no_plates`
  or `…_runs_no_plates`; `fj3_verdict_relative_before_absolute` or
  `fj3_sweep_order_relative_first`.

## Machine checks

The binary is `target/debug/mr` in this worktree, `mr 0.1.0-dev
(c5a71dda)`; head differs only by the report files. Fixture N′ is from
`/scratch/code/shibboleth/mr-check-scratch/fx/N.sh` (digest
`dfff4792e30fd574`). Card strings and words are elided. The tip is
`--height 1000000 --time 1900000000`.

- **X1 (c1).**
  - Command: `mr member <N′> --network testnet --shape 1 --epoch 0
    --slot 0 --for-spend <tip> --seeds "<C>" "<F>"`.
  - Result: exit 1. stderr "warning: seat @0, letter B: missing", then
    "mr: seat @0, letter B: no seed and no plate given: give seat @0's
    seed with `--seeds` or its mk1 plate with `--keys`; kits that do not
    hold seat @0's seed hold its mk1 plate; …".
- **X2 (c6).**
  - Command: the same with `--seeds "<B>" --seeds "<C>" "<F>"`.
  - Result: exit 0. stderr "seed 1 read as English: …", "seed 2 …" and
    "seed 3 …", and stdout the shape 1 member. A repeated variadic flag
    merges.
- **X3 (Q6).** `mr create --help | grep -c -i addendum` gives 0. This
  binary has no `--addendum-to`, so the Q6 runs on AH cannot be built
  here. Q6 is argued from the spec lines cited.
- **X4 (n2).** `sed -n 23117,23126p` shows that L23124 is the Old
  deposits bullet's last line.

author: Opus, high
