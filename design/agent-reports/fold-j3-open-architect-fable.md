# Fold J3 spec: J3-OPEN architect report (Fable, high)

Worktree `/scratch/code/shibboleth/mr-fold-j3`, branch `spec/fold-j3`, head
`7095b3f4`. Inputs: `design/agent-reports/fold-j3-spec-author.md` §3, §4,
§5; `design/SPEC_refugium_mr1.md` §5f (L22743-23750); the frozen note
`design/DESIGN_fold_J.md` §2.1, §4.5, §7.2 rows AT33-AT52. Scope: the three
J3-OPEN questions, the author's §4 consequences, and machine checks. No
fresh audit of the rest of §5f. Nothing was edited but this file.

Fixture names below are TRACE's (L6680-6687): N (seats @0 B creator, @1 C
heir, @2 F co-signer; shape 0 `multi(2,@0,@1,@2)`, shape 1
`or_d(pk(@0),and_v(v:pk(@1),older(52560)))`), HN (hot seat @2, child of B
at @0), HS (hot parent E fills no seat).

## 1. Picks

### Q1: `--held` and the hot seat's seed. Pick: **B (as written)**, one sentence added

**User moment.** Alice's card is HS: the hot parent E fills no seat, the
hot child Y0 is seat @2. Her phone is stolen; E is on her signer. She runs
`mr lost-or-stolen CARD hot --held @0,@1,@2 --network signet --height H
--time T`. Under B, `@2` in `--held` says "I hold the hot child's seed
(through its parent E)". `mr` prints AT40 ("your hot wallet's seed is a
child of E: sweep it first; it needs no other key"), the sweep order, AT47
with H-K, and no AT48 line for the shape the hot path alone opens, since
<U> signs it now. She sweeps the hot wallet to the waypoint and makes the
successor. A second holder, Dan, whose kit's role lists `hot` (the child's
own ms1 plate, no parent; §5c *Kits by role*), runs `--held @2` and gets
the same, which is right: his plate re-derives nothing but signs the hot
path.

**Rejected options.**
- A (`--held @E`, the seatless parent's letter): Dan, who holds the child's
  plate but not E, has no form. He runs `--held none` and gets AT48 "you
  cannot sweep shape 1 now with the seeds you hold … With Y0 as well (from
  their holders or the estate)": a wrong sweep verdict, and the "holder" it
  sends him to is himself. On HN (parent B fills @0) A adds nothing: `@0`
  already counts. Never a wrong card or a failing command; the wrong verdict
  needs one unusual condition (a `hot`-role kit as the runner), so it is
  Important by the likelihood test, not Minor.
- C (no form): Alice above, the common H-N creator, gets the same wrong
  AT48 line for the hot path's shape, contradicting AT40 two lines above
  it. Important.

**Text.** B's bullet (SPEC L22897-22901) stands. Add after "(J3-OPEN Q1,
option B, review r4 M-7)." the one-directional rule, since AT48's <U> and
AT50's "a seat it fills in `--held`" read `--held` literally:

> `@<h>` in `--held` does not count as holding its parent's seat (a kit
> whose role lists `hot` holds the child's own plate and never the parent,
> §5c *Kits by role*).

Optional (no row text changes): AT33's <seats> element for the hot seat,
"@<h> hot", may read "@<h> hot (its device, its own ms1 plate, or its
parent seed)" so a first-time runner learns the form from the refusal.

### Q2: which runner gets AT47 and which AT48. Pick: **C (as written)**, one clause added

**User moment.** Carol's plate is stolen (N). Alice, who holds B only
today (C is on Bob's signer this year), runs `ms1@2 --held @0`. Under C
she gets AT47 ("next: seat @2: … then run this: `mr create --supersedes
… --replace @2 --keys @2=KEY --word1 @2=WORD1 …`"), which is what the
page's step 4 needs from her, and then AT48's line for shape 0: "you
cannot sweep shape 0 now with the seeds you hold. With C as well (from
their holders or the estate), you can sweep it now by its 2 of {B, C, F}
path." She calls Bob, sweeps, and makes the successor. Bob, running
`ms1@2 --held @1`, gets AT47 too (the kit's mk1 plates and Carol's new
export fill it; review r1 N1) and the same AT48 line, so neither is told
to act alone with a card nobody else can sign.

**Rejected options.**
- A (AT47 only when the held seats sweep every compromised shape now):
  Alice above gets no successor command, though she is the one who makes
  it. She composes `create --supersedes` by hand from §5e. The note's §2.1
  says why that is the one thing to avoid: "The `--replace` set is what
  keeps a thief's key off the successor, and `create` cannot check it: no
  refusal names a compromised seat that is not in `--replace`." A hand
  composition that forgets `--replace @2` is a **wrong card** that `mr`
  accepts. Critical by exposure, even if rare.
- B (AT48 only for `--held none`): Bob (`--held @1`, D signs nothing open
  now) gets AT47 and no AT48, so the sweep guidance (when his D path opens;
  which letters would complete a path now) is lost; and a helper with
  `--held none` gets AT48 but no AT47, though the plates let him compose.
  No wrong card; a missing verdict. Important for the heir moment the walk
  (J-A8) was written for.

**Text.** The "When" bullet (L23248-23251) and *AT48* (L23384-23415)
stand. One clause in AT48's second bullet (L23398-23404): a seat whose
seed has no carrier left (AT43's gone seats) cannot complete a path, so
"<letters> the fewest seats not in <U> and not in `T_c` that, with <U>,
sign a path open now" reads

> <letters> the fewest seats not in <U>, not in `T_c` and not gone (*What
> it computes*, Carriers) that, with <U>, sign a path open now

Without it a run such as `ms1@2 --destroyed signer@1 --held @0` on N
(Carol's plate stolen, Bob's signer burned, Bob's plate never engraved)
prints "With C as well (from their holders …)" for a seed that no longer
exists: advice that cannot be followed, Minor (two unusual conditions, no
wrong card).

Not a change, for the record: AT47 before AT48 within step 10 follows the
note's output order item 7; the pages put the sweep (step 3) before the
successor (step 4), so a build may find the reverse order reads better,
but nothing turns on it.

### Q3: relative locks in the verdict. Pick: **D**, a variant of B

**User moment.** Bob's signer, holding C, is stolen (N; shape 1's C path
is `older(52560)`, one year). Alice's set is three years old; shape 1
holds deposits from every year. The thief can spend every deposit older
than a year **today**. The page says "Its first verdict line says whether
this is an emergency" (procedure 1, L23442-23443), and page 1 of the
journal is read in panic. What `mr` prints first decides what Alice does
next:
- A (the note's text): "Not an emergency today. Whoever holds the signer
  holding C cannot spend any shape alone until 52560 blocks after each
  deposit (shape 1)." False for two of her three years of deposits. She
  reads "Not an emergency", books the sweep for the weekend. **Wrong
  emergency verdict**, funds-losing. Critical.
- C (the author's, written): the same first sentence, then "A deposit to
  shape 1 older than 52560 blocks is open to them now: sweep it first."
  The clause is true, but the line still opens "Not an emergency today",
  and that is the verdict the page tells her to read. The same holds
  for the common hot template `older(144)` (one day, the golden `HOT`
  fixture): after a stolen phone nearly every deposit is older than the
  lock, and the lead says "Not an emergency". A verdict whose first words
  are wrong in the common case; Important at least, and the clause's
  "sweep it first" contradicts the lead in the same line.
- B (EMERGENCY): right lead, but AT38's "can spend <shape> now" is
  unqualified, so a one-month-old set with a one-year lock is told the
  thief spends now. Over-alarm only: the holder sweeps at once, which
  procedure 2 step 3 asks anyway, since the lock's clock runs on every
  deposit. No wrong card, no lost funds, one imprecise sentence.

`mr` keeps no state and cannot know deposit ages, so the verdict must
assume the worst and say what it assumed. D = B with the qualifier.

**Text.** Replace, in *What it computes* (L23060-23063), the wait
definition's relative part:

> A path's **wait** is, in blocks from the tip, 0 when every absolute
> lock on it is reached at the tip (a relative lock does not wait: a
> deposit older than it is open now), else its absolute part's (height −
> tip height, or (time − tip time) / 600 rounded up); ties among paths
> of wait 0: a path with no relative lock before one with.

Replace step 4's first two bullets and delete the third (L23097-23124):

> 4. **The verdict, leading** (walk J-E1), when a plain item is given. In
>    this step a path is **open now** when every absolute lock on it is
>    reached at the tip, whatever its relative locks: a relative lock
>    counts from each deposit's confirmation (§7a step (1)), `mr` keeps no
>    state, and a deposit older than the lock is open now (J3-OPEN Q3,
>    option D).
>    - When `T_c` signs a path open now on some compromised shape of some
>      card (**AT38**): for the first such shape in the sweep order,
>      "EMERGENCY. Whoever holds <what> can spend <shape> now without
>      anyone else: <letters> together meet its threshold. Sweep <shape>
>      first.", one letter "<L> alone meets its threshold" in place of
>      "<letters> together meet its threshold"; when that path has a
>      relative lock, "now" reads "now, from every deposit older than <n>
>      blocks" ("older than <d> days" for a time lock, <d> as the opening's
>      day count); for each further shape open now, in the sweep order,
>      "Whoever holds <what> can also spend <shape> now: <letters> together
>      meet its threshold." (or "<L> alone …"), "now" qualified the same
>      way; then, for each other compromised shape on which `T_c` has an
>      opening, in the sweep order: "<Shape> opens to them <opening>."
>      (<Shape> is <shape> with a capital S, <opening> "at height <h>" or
>      "at height <h>, and <n> blocks after each deposit"; a path open now
>      never prints here). <letters> are the letters (the seat map's; the
>      hot seat's child letter) of the smallest minimal signing set within
>      `T_c` of that path (ties: the lowest seat numbers), joined as a
>      list.
>    - Otherwise (**AT39**): "Not an emergency today. Whoever holds <what>
>      cannot spend any shape alone until <until> (<shape>)." for the
>      first compromised shape on which `T_c` has an opening (the sweep
>      order's first), <until> that opening's until form (always with an
>      absolute part here: "height <h>" or "height <h>, and <n> blocks
>      after each deposit"); or, when `T_c` has no opening on any shape,
>      "Not an emergency today. Whoever holds <what> cannot spend any shape
>      alone."

The openings' forms (L23049-23059) stay as written: AT43 and AT48 use
them for the survivors' and the runner's own paths, where "<n> blocks
after each deposit" is exact advice, not a verdict about a thief. For
symmetry add to AT48's first bullet (L23390-23393), after "<opening>":
"(a deposit older than a relative lock you can sweep now)".

The Q3 marker block (L23745-23749) and the status entry's Q3 line
(L10146-10149) gain "D, B's EMERGENCY lead with 'now, from every deposit
older than <n> blocks'" as the written option. TRACE rows
`fj3_verdict_at38_two_items` and `fj3_verdict_relative_clause` (L6734-6735)
re-pin: N, `ms1@2 signer@1 --held @0`: "EMERGENCY. Whoever holds the ms1
plate of F or the signer holding C can spend shape 0 now without anyone
else: C and F together meet its threshold. Sweep shape 0 first." then
"Whoever holds the ms1 plate of F or the signer holding C can also spend
shape 1 now, from every deposit older than 52560 blocks: C alone meets
its threshold."; N, `@1 --held @0`: "EMERGENCY. Whoever holds seed C can
spend shape 1 now, from every deposit older than 52560 blocks, without
anyone else: C alone meets its threshold. Sweep shape 1 first." (the
qualifier sits after "now", before "without anyone else"; the build keeps
one placement for both sentences). The sweep order for that run lists
shape 1 among the open-now shapes, after any shape open with no lock.

## 2. The author's §4 consequences: FOLLOWS or CHOICE

| # | §4 bullet | verdict | source / wrong-result check |
|---|---|---|---|
| 1 | verdict reads members (0, s) over every slot | CHOICE | the note's §4.5 "for each path" names no member. Safe: "Every lock value is non-decreasing in e" (SPEC L13305, the `shift:-1` row's lock at e is D(e − 1), still non-decreasing), so epoch 0 is the earliest opening and the error is over-alarm only. The member command AT48 prints takes E and S from the runner, so no printed command depends on it. |
| 2 | ITEMs resolve on the positional card; a seed fills by letter, and by fingerprint where both cards carry one; an addendum's hot entry is its base card's | FOLLOWS for the fill rule (note L1490: "equal master fingerprints where the cards give both, else the same letter"); CHOICE for the positional anchor and the addendum rule | the anchor is safe (a replaced seat's old seed is named by giving the retired card positionally, L22884-22886). The addendum rule has a wrong-result path through AT79: see Q5 below. |
| 3 | exit 0 for every triage; usage 2 vs 1 | CHOICE | no wrong result; step 4's usage refusal after step 3's read is an order choice only. |
| 4 | no tip check, no `--accept-tip` | FOLLOWS | note L1483-1484 "Like `member --for-spend`, no tip check runs; only the tip line prints." |
| 5 | not-linked refuses; AT7, AT74, chain-wide checks warn | FOLLOWS | note AT74 row (L1844) lists `lost-or-stolen` among "the same text prefixed warning:"; SPEC L20916 "every verb but `export` refuses" for not-linked. |
| 6 | AT36 whenever the chain's room over the cards given is above 0; AT1/AT2 not printed | FOLLOWS for AT36 (note L1504 "On a live base card with room > 0"); CHOICE for "over the cards given" and for AT1/AT2 | safe: AT36 is the warning that covers what AT1/AT2 would say here. |
| 7 | AT45's <date> from `--time` | FOLLOWS | note L1483 "`mr` never reads the clock"; the `<x>` convention. |
| 8 | carriers: a root-made seed's own ms1 plate counts unless a seat it fills is in `--held` | CHOICE | **wrong result possible**: see Q4 below. The note's AT50 (L1820) gives only the creator's two forms; §4.5 defines "no carrier" without saying whose plate counts. |
| 9 | privacy-only runs replace AT41 with a privacy line | CHOICE | safe; the note's AT41 ("sweep in the order above, then make a successor replacing seats") would be false for `card`/`mk1@`/`journal` alone, and §4.2 procedure 4 says privacy only. |
| 10 | letters skip A only under root-line (i) and (ii); AT29 never follows AT76 in AT47 | FOLLOWS (note §2.1 Letters: "in an AT47 run where the root line's conditions (i) and (ii) hold") | the AT29 claim is machine-checked: `mr upgrade --help` lists no `--root` (check 5), so no `upgrade` card is root-made. |
| 11 | kit lines AT72, AT52, AT73 appended last, in that order | CHOICE | safe; the note's §5.1 gives the lines, not an order. |
| 12 | J3's journal events on a new page; J1's page unchanged | CHOICE | safe; J2-OPEN Q8 A precedent. |
| 13 | §7a: several sets sharing X each get their own successor | FOLLOWS | §5d: a successor takes no `--hot-on`; one successor per card. |

§5 changed lines that carry a choice: none beyond §4's. The "When" line of
"Restoring from the root plate" and the "A forgotten passphrase" routes
follow note §6 and §4.4; §7a's destination (b) follows note §4.3.

## 3. New questions for Brian

**Q4. Whose ms1 plate does a root-made seed have?** (from §4 bullet 8;
*What it computes*, Carriers, L23032-23042.)

User moment: Alice (creator, root FX1 made B and D; her kit holds the
root plate in place of B's ms1 plate, §5c *Kits by role*: "the root plate
stands in for the ms1 plates of every letter the creator lists that a
root made"; Bob's kit holds D's own ms1 plate, §7 *Root mode: kits*, L26307)
dies in a house fire with the root plate and her signer. Bob runs `mr
lost-or-stolen CARD --destroyed root --destroyed signer@0 --root-letters
B,D --held @1 …`. Seat @0 is not in `--held`, so the author's rule counts
B's "own ms1 plate" as a plate left; B is not gone; AT43 prints "no seat
is left without a plate or signer: every shape spends as before" and
AT50 "B now exists only on its holder's signer and plate: tell them". B
has no carrier: the verdict is wrong, the "then make a successor replacing
seats" line omits @0, and the successor Bob makes keeps a seat nobody can
sign (new deposits to a shape that needs B are lost). The rule assumes
the runner is the creator; the note's AT50 forms assume the same. Not
fail-closed; one unusual event (a creator's loss with the root), so
Important, not Minor.

Options:
- A (author's): count a root-made seed's own ms1 plate when no seat it
  fills is in `--held`.
- B: never count a root-made seed's own ms1 plate unless the run names it
  (`ms1@<i>` plain or with `--destroyed`). Wrong the other way: Alice
  running `--destroyed root --destroyed signer@1` (Bob's signer died)
  gets "D: never spendable again" for a seed whose plate sits in Bob's
  kit; over-alarm, a needless successor.
- **C (recommended)**: keep A's default and make the assumption visible
  and overridable. Under AT43, for each root-made seat not in `--held`
  whose root plate is given with `--destroyed` and whose own plate the
  rule counted: "seat @<i> (letter <L>): counted as still on its holder's
  own ms1 plate (an heir's kit holds one); if its holder has none, run
  again with `--destroyed ms1@<i>`". `--destroyed ms1@<i>` already means
  "that plate is gone" (ITEM table), which covers a plate that never
  existed. Bob reads the line, knows the creator's kit had none, re-runs,
  and gets the gone verdict. Fail-closed by one printed re-run, no new
  input.

**Q5. `hot` on an addendum given without its live base card** (from §4
bullet 2; L22886-22889 and AT79, L22986-22988).

User moment: Dan's kit holds the addendum (the card that added his seat)
and the base card; his phone is stolen; page 1 says "one as the card",
he gives the addendum positionally and forgets `--card`. The addendum
carries no bundle list, so "it has no hot seat", and AT79 refuses: "`hot`:
this card has no hot seat; name the signer by the seat whose seed it held,
as `signer@<i>`". He follows the remedy literally, names `signer@<p>` of
the hot parent, and gets an EMERGENCY on every shape the parent sits in,
AT41 "replacing seats @<p>, @<h>" and an AT47 command that replaces the
parent's seat: a wrong card from a right kit. Two unusual conditions
(addendum positional, base card left out), but the remedy itself gives
the wrong seat, which the advice lens forbids. Important.

Options:
- A (as written): AT79's text on an addendum too.
- **B (recommended)**: on a positional addendum whose live base card is
  not among the cards given, `hot` (plain or `--destroyed`) and the letter
  ITEMs refuse at step 7 with "`hot`: card <d> is an addendum and carries
  no hot entry: give its base card with `--card`, and name the phone
  `hot` again" (exit 1), AT79 staying for a card that is no addendum and
  has no hot seat. A text fix that needs no new input; Brian's ruling is
  asked only because it adds a refusal text the note does not list.

## 4. Machine checks

Built in the worktree: `cargo build --locked -p mr-cli` → `Finished`,
`./target/debug/mr --version` → `mr 0.1.0-dev (7095b3f4)`.

1. **The verbs and the global flag.** `mr --help` lists `create upgrade
   verify decode repair member address current units export root child
   help`; `lost-or-stolen` and `procedure` are absent (unbuilt, as the
   author says). `member --help` lists `--network` among the verb's
   options and `--for-spend`, `--shape <k>`, `--epoch`, `--slot`,
   `--seeds`, `--keys`, `--seat-check <[SET_ID:]@I=sc:HEX>`, `--height`,
   `--time`, `--accept-tip`, `--compromised`; no `--card` (J1, unbuilt).
   `export --help` has `--card <mr1>` today. `create --help` has
   `--hot-child`, `--first-hot-child`, `--retire-child`, `--seat-map`,
   `--word1`, `--room`, `--root <->`, `--role`; no `--supersedes`,
   `--replace`, `--root-letters`, `--root-first-card`, `--no-other-addenda`
   (J1/J2, unbuilt).
2. **AT48's printed `member` command runs as printed**, on the golden
   `HOT` card (testnet, `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),after(1260000)),and_v(v:pkh(@2),older(144)))))`,
   hot seat @2, child of A), with its two seeds recomputed from the test
   corpus (`test_entropy`, `corpus_m10a.rs:71`):
   ```
   mr member mr1l9mu7qsqpj9u34gvvqzqxsgrp2patmxgpqsgqpsfs2r9xd94kcwxmq74uul46a mr1l9mu7qsgqyeeupxd9ecqqqqzgqhe3ypydyh9v744f540lfg6kkrpjsaws246ll --network testnet --epoch 0 --slot 0 --for-spend --as descriptor --height 1000000 --time 1900000000 --seeds "<A words>,<B words>"
   exit 0
     path @0: your seeds sign it; open now
     path @1: your seeds sign it; opens 2034-08-28 (4.4 years)
     path @2: your seeds sign it; opens 21 hours after each UTXO confirms
   warning: key @0 alone spends now
   warning: key @2 alone spends after 21 hours
   ```
   `--network testnet` after the verb is accepted (AT48's form); before
   the verb (`mr --network testnet member …`) exit 0 as well.
3. **`--shape 0` on a one-shape card is accepted** (same command with
   `--shape 0` added: exit 0, the same three path lines). So AT48's "`--shape
   <k>` only on a card with two or more shapes" is a style choice, not a
   refusal avoided; printing it always would also run.
4. **A seed subset refuses before the path report** (bears on AT48's
   KIT_PLATES): with seed B only, exit 1, "mr: seat @0, letter A: no seed
   and no plate given: give seat @0's seed with `--seeds` or its mk1 plate
   with `--keys` … (seat @2 (letter K) is missing too)"; with seed A only,
   exit 1 naming seat @1 only, so the hot child K is derived from its
   parent A and needs no plate. AT48's command therefore needs
   KIT_PLATES for every seat the runner's seeds do not fill, which the
   gloss asks for ("this kit's mk1 plates"), and a kit that lists the hot
   parent needs none for @<h> (§5c). The refusal is exit 1, not a usage
   check, and comes after the card is read: no early check pre-empts the
   seating refusal.
5. **No root-made `upgrade` card**: `mr upgrade --help | grep -- --root`
   prints nothing (the hot flags `--hot-child`, `--hot`, `--hot-on`,
   `--hot-record`, `--hot-key`, `--hot-parent-passphrase`,
   `--hot-parent-fp`, `--hot-cold-seed` are there). §4 bullet 10's "no
   root made one" holds.
6. **`member` without seeds or keys** is a usage refusal, exit 2: "mr:
   member needs the keys: --keys MK1_PLATES or --seeds SEEDS", before any
   `--shape` check; relevant only in that AT48's command always carries
   `--seeds`/`--keys`.
7. **`create` with seeds alone** (the SPEC L18600 vector form, signet,
   `--template-preset owner-heir --hot @0 --hot-child A:24 --first-hot-child
   A --seeds A,H --role alice=creator:A,H --role bob=heir:H`) refuses, exit
   1: "create needs a key for every seat: --keys @j=KEY … typed @1 at
   m/270028'/1'/1'; `--seeds` checks the keys' letters but supplies no key
   (§5c)". So every AT47 command's `--keys @<i>=KEY` is load-bearing for a
   replaced seat even when the runner gives its seed in `--seeds`, as the
   note's "Why `--word1` is always printed" bullet assumes; the author's
   AT47 prints both.

Not machine-checkable today: the J3 verb's own parser (`--destroyed` one
value per flag, the `mr1` positional split, `--held` not clap-required so
AT33 prints after the cards are read), and the J1 `--card` on `member`.
These are build items (1) and (2) in FOLLOWUPS `mr-fold-j3-build`.

author: Fable, high
