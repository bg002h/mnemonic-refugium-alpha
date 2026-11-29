# Fold J3 consensus, step 1: Fable's cross-critique (Fable, high)

Worktree `/scratch/code/shibboleth/mr-fold-j3`, branch `spec/fold-j3`, head
`c5a71dda`. Read: `fold-j3-open-architect-fable.md` (my side; I own its
positions), `fold-j3-open-architect-opus.md`, `fold-j3-open-architect-check.md`,
`fold-j3-spec-author.md` §3-§4, SPEC §5f at the `J3-OPEN` markers. Settled
and not re-derived: the frozen note binds; J1/J2 frozen; 19 MATCH / 0
MISMATCH; claims (a)-(g) hold; Q1's pick is B. Scope: the six substance
differences only, plus text-only rows where the other wording is better.
Nothing edited but this file.

**Summary.** (1) Q1 carriers clause: CONCEDE. (2) Q2: CONCEDE (Opus C′, my
"not gone" clause kept). (3) Q3: CONCEDE (Opus's D text; same option, better
words and a complete tie rule). (4) Q4: HOLD, with a merged text that is
neither side's: Opus's fix 1 plus the opposite default from the one I
recommended. (5) Opus Q5: AGREE (Important). (6) Fable Q5: CONCEDE on
severity (Minor, not Important); keep as a one-line refusal refinement or
defer. One HOLD. Fixtures: the checker's regenerated (`mr-check-scratch/fx`,
N′ digest `dfff4792e30fd574`); the binary is this worktree's, `mr 0.1.0-dev
(c5a71dda)`.

---

## 1. Q1 carriers clause (Opus only)

**Critique.** My earlier sentence ("`@<h>` in `--held` does not count as
holding its parent's seat") reads *What it computes*' `--held` uses, but
*Carriers* (L23033-23035) and AT50 (L23226-23233) do not say "holding its
parent's seat"; they say "a seat it fills in `--held`", and the hot seat
*is* a seat the parent's seed fills (L22880-22882: "the hot seat of each
card whose hot entry names that letter as its parent"). My sentence
therefore left both rules reading `@<h>` literally. Opus's sentence
("speaks for the hot seat only … *Carriers* and AT50 never read it as a
seat the parent fills") closes both, and its Carriers edit is the
mechanical consequence.

User moment, the author's text as written: HN, root-made parent B at @0,
hot seat @2. A fire takes Erin's phone and the root plate; she holds the
hot child's own ms1 plate (her role lists `hot`). She runs `mr
lost-or-stolen HN --destroyed hot --destroyed root --root-letters B --held
@2 --network testnet --height H --time T`. B's plates: the root plate
(destroyed), its own ms1 plate not counted (B fills @2, which is in
`--held`) → no plate left; the signer is not destroyed → not gone. AT50's
form 3 prints "B now exists only on your signer, unless you hold its own
ms1 plate: if you do not, engrave a plate now" — to a runner who has no
signer with B. Under Opus's clause: counted → form 5 "B now exists only on
its holder's signer and plate: tell them". Hedged, no wrong card, no
failing command, two unusual conditions (a destroyed root in the same run;
a `hot`-role runner): Minor. But it is one clause in a bullet Q1 edits
anyway.

**Merged text.** Replace L22897-22901 (from `<!-- J3-OPEN: Q1 -->` to
"review r4 M-7).") with Opus's text, verbatim:

> <!-- J3-OPEN: Q1 --> The hot seat `@<h>` may be named: it means the
> runner holds the hot child's seed (the hot device, the child's own ms1
> plate, or its parent seed); its parent's seat in `--held` counts as
> holding `@<h>` too (J3-OPEN Q1, option B, review r4 M-7). `@<h>` in
> `--held` speaks for the hot seat only: it says nothing of the parent
> seed, and *Carriers* and AT50 never read it as a seat the parent fills.

In *Carriers* (L23034-23035), "its own ms1 plate when no seat it fills is
in `--held`" → "its own ms1 plate when no seat it fills, other than the
hot seat, is in `--held`". (If §4 below is adopted, its Carriers text
restates this and the clause is subsumed.)

Text-only, optional (my side's): AT33's <seats> element for the hot seat
(L22966), "@<h> hot" → "@<h> hot (its device, its own ms1 plate, or its
parent seed)". Keep or drop; no row depends on it.

**Verdict: CONCEDE.**

---

## 2. Q2: Opus C′ (three fixes) vs my C + "not gone"

**Critique.** Opus's three fixes each survive a user moment; my clause is
orthogonal and Opus did not contest it. Keep all four.

- *Fix 1 (AT48 reads the oldest deposit).* HN, phone stolen, Bob the heir
  runs `hot --held @1`; his D path is `older(52560)`. C as written prints
  "you cannot sweep shape 1 now with the seeds you hold. Its D path opens
  to you 52560 blocks after each deposit". Machine check C2 (N′, the same
  lock, heir seed C plus the kit's plates): `member --for-spend` says
  "path @1: your seeds sign it; opens 328 days after each UTXO confirms"
  and "send once the UTXO has at least 52560 confirmations". Every
  deposit older than a year is his to sweep now, while the thief spends
  the hot path now. Told to wait: a wrong sweep verdict in the normal
  state of an inheritance wallet. **Important.** I conceded the same
  mechanism in my Q3 ("the thief can spend every deposit older than a
  year today") and then left AT48's lead unchanged: inconsistent.
- *Fix 2 (not gated on <R>).* A replaced seat's old seed named on the
  retired card given positionally: `T_c` and a compromised shape on that
  card, <R> empty (the live chain's seats are not in it), so C prints
  neither AT47 (right) nor AT48 (the runner is not told whether they can
  sweep the retired card's shape, which "may still hold funds", L22922).
  Minor; one sentence.
- *Fix 3 (`--keys` left out when the kit holds no plate).* A creator kit
  that lists every seed holds no mk1 plate (§5c L15476-15478). Check C4:
  `--keys` with no value is exit 2, "a value is required for '--keys
  <mk1…|records>...'". A printed command that fails as printed:
  **Important.** Check C1 and C7: the same command with `--keys` left out
  runs (exit 0) when the seeds fill every seat. J1's AT5 gloss has the
  wording (L21272-21273).
- *My "not gone" clause* (<letters> excludes AT43's gone seats): Minor,
  unchanged, unopposed.

Opus's residual ("make one successor for this set" line): Minor and
outside the six differences; not merged.

**Merged text.** Replace L23248-23251 (the **When** bullet) with:

> - **When.** <!-- J3-OPEN: Q2 --> (J3-OPEN Q2, option C′; review r1 N1.)
>   AT47 prints whenever <R> is not empty. AT48's lines (below) follow
>   it, and print whether or not <R> is empty.

Replace L23384-23406 (from "**AT48, a compromised shape the runner cannot
sweep now**" through "tell the holders of its seats.".") with:

> **AT48, a compromised shape the runner cannot sweep in full now**
> (owner, walk J-A8; review r1 N1; review r8 M-3, its AT48 half; J3-OPEN
> Q2, option C′; J3-OPEN Q3, option D). For each compromised shape, in
> the sweep order, on which <U>, the seats in `--held` (`@<h>` counted
> as J3-OPEN Q1's option B says), has no opening that is now (*What it
> computes*), one line:
> - when <U>'s opening on the shape is now to old deposits: "you can
>   sweep every deposit to <shape> older than <n> blocks now with the
>   seeds you hold, by its <path> path, and each younger deposit once it
>   is <n> blocks old: sweep with `mr member <c's strings> --network
>   <net> --shape <k> --epoch E --slot S --for-spend --height H --time T
>   --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain
>   cards>`." (a time lock: "older than <d> days" and "once it is <d>
>   days old");
> - otherwise: "you cannot sweep <shape> now with the seeds you hold."
>   followed, when <U> has an opening on the shape, by " Its <path> path
>   opens to you <opening>; then sweep it with `mr member <c's strings>
>   --network <net> --shape <k> --epoch E --slot S --for-spend --height H
>   --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain
>   cards>`.";
>
> (<path> that path's keys in summary words, <opening> as AT38's; <c's
> strings> the strings of the card that holds the shape, bare; `--shape
> <k>` only on a card with two or more shapes; <chain cards> `--card
> <strings>` for each other card this run was given, in the order given.)
> Then, on either form, when a path of the shape that is open now could
> be signed by <U> together with seats outside `T_c` and <U>: " With
> <letters> as well (from their holders or the estate), you can sweep
> all of it now by its <path> path." (on the second form: "sweep it
> now"), <letters> the fewest seats not in <U>, not in `T_c` and not gone
> (*What it computes*, Carriers) that, with <U>, sign a path open now, as
> `member --for-spend`'s shortfall text gives them: one set's letters
> joined as a list, several alternatives joined by " or " (§7 `member`).
> Or, on the second form, when neither clause printed: " No path of it
> opens to the seeds you hold: tell the holders of its seats.".

In the gloss (L23408-23414): "THEIR_SEEDS your seeds, each its words or
its ms1 plate in one quoted value" → "THEIR_SEEDS your seeds, each its
words or its ms1 plate in one quoted value (for the hot seat: its parent's,
or the hot child's own ms1 plate)"; "KIT_PLATES this kit's mk1 plates (one
quoted value each)" → "KIT_PLATES this kit's mk1 plates (one quoted value
each), leaving `--keys` out when this kit holds none".

TRACE: `fj3_at48_text` re-pins to the first form (HN, `hot --held @1`:
"you can sweep every deposit to shape 1 older than 52560 blocks now with
the seeds you hold, by its D path, and each younger deposit once it is
52560 blocks old: sweep with `mr member <HN's strings> --network testnet
--shape 1 --epoch E --slot S --for-spend --height H --time T --seeds
THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`. With B as well (from their
holders or the estate), you can sweep all of it now by its B path.");
`fj3_at48_member_runs` unchanged; two new rows: `fj3_at48_without_r` (a
retired card positional, its old seed plain: AT48 prints, AT47 does not)
and `fj3_at48_member_runs_no_plates` (the printed command with `--keys`
left out, every seat's seed in `--seeds`: exit 0; check C7 is its shape).

**Verdict: CONCEDE** (Opus's three fixes adopted; my clause kept).

---

## 3. Q3: the two D variants

**Critique.** Same option, three differences, Opus's better on each:

1. *Qualifier wording and position.* Mine: "can spend shape 1 now, from
   every deposit older than 52560 blocks, without anyone else". Opus's:
   "can spend every deposit to shape 1 older than 52560 blocks now without
   anyone else". Opus's puts the scope in the object, so the sentence is
   true as a whole and reads in one pass; mine interrupts "now … without
   anyone else" with a clause a panicked reader skips.
2. *Tie rule.* Mine ties at the path level only ("a path with no relative
   lock before one with", inside the wait definition). Opus ties at both
   levels: the path (opening on a shape) and the shape (sweep order: "a
   shape on which `T_c`'s opening is now before one open now to old
   deposits"). Without the shape-level rule, two shapes of wait 0 fall to
   "the card's order, then the shape number", and a lock-free shape may
   sort behind an `older()` shape. Mine was incomplete.
3. *AT48's parenthetical.* My "(a deposit older than a relative lock you
   can sweep now)" is superseded by §2's first form.

Opus's (a) also defines "now to old deposits" once, where AT38, the sweep
order and AT48 all read it; my text defined "open now" inside step 4 and
left AT48 to re-derive it. Opus's AT39 is unchanged (its relative-only
until-form can no longer print), which is lighter than my rewrite and
equivalent.

**Merged text** (Opus's, with its TRACE pins; the only edit is a
cross-reference in (c)):

(a) Replace L23060-23065, from "A path's **wait** is" to "the path's order
in `member_key_sets`);", with:

> A path's **wait** is, in blocks from the tip, its absolute part's
> (height − tip height, or (time − tip time) / 600 rounded up), 0 when
> every absolute lock is reached at the tip. A relative part adds nothing
> (J3-OPEN Q3, option D): a relative lock counts from each deposit's
> confirmation (§7a step (1)), so a deposit older than it has already
> waited it out, and the verdict, the sweep order and AT48 take that
> oldest deposit's case. A path with wait 0 is open **now** when it has
> no relative lock, and **now to old deposits** when it has one: open to
> every deposit older than <n> blocks (a time lock: <d> days, `v · 512 s`
> rounded down to days, so it errs toward sweeping early). A seat set's
> **opening on a shape** is the opening of the path it signs with the
> least wait (ties: a path with no relative lock first, then the lower
> slot, then the path's order in `member_key_sets`);

(b) L23067-23069, "(ties: the card's order, then the shape number)" →
"(ties: a shape on which `T_c`'s opening is now before one open now to
old deposits, then the card's order, then the shape number)".

(c) In AT38 (L23098-23105): "When `T_c` signs a path open now on some
compromised shape of some card (**AT38**)" → "When `T_c` has an opening of
wait 0 on some compromised shape of some card (**AT38**; J3-OPEN Q3,
option D)"; "can spend <shape> now without anyone else" → "can spend
<spend> now without anyone else"; "for each further shape open now" →
"for each further shape on which `T_c`'s opening has wait 0"; "can also
spend <shape> now:" → "can also spend <spend> now:". After the <letters>
sentence add: "<spend> is <shape> when `T_c`'s opening on it is now, and
"every deposit to <shape> older than <n> blocks" (a time lock: "older than
<d> days") when it is now to old deposits (*What it computes*). "Sweep
<shape> first." is unchanged; a shape of wait 0 never prints as "<Shape>
opens to them <opening>"."

(d) Delete L23119-23123 (the **Old deposits** bullet). AT39 unchanged.

(e) The status entry (L10147-10149) and the marker block (L23745-23749)
add: "**D (written)**, a relative lock counts as waited out (the oldest
deposit's case): such a shape is an EMERGENCY scoped "every deposit to
<shape> older than <n> blocks", for the verdict, the sweep order and
AT48"; C's "(written)" and bold move to D. TRACE:
`fj3_verdict_relative_clause` (N, `@1 --held @0`): "EMERGENCY. Whoever
holds seed C can spend every deposit to shape 1 older than 52560 blocks
now without anyone else: C alone meets its threshold. Sweep shape 1
first."; `fj3_verdict_at38_two_items` (N, `ms1@2 signer@1 --held @0`):
AT38 for shape 0 as pinned, then "Whoever holds the ms1 plate of F or the
signer holding C can also spend every deposit to shape 1 older than 52560
blocks now: C alone meets its threshold.", no "opens to them" line, sweep
order "shape 0, shape 1"; new row `fj3_sweep_order_relative_first`: two
shapes, one `after(<tip + 1000>)` and one `older(52560)`, both on the
stolen seed: the `older()` shape first in the sweep order, AT38 not AT39.

**Verdict: CONCEDE.**

---

## 4. Q4: carriers (different recommendations) — HOLD, merged text

**Critique of Opus.** Right on two points, under-specified on the third.

- *Fix 1 (a seed filling a seat in `--held`, other than through `@<h>`,
  always has a carrier)* is correct and I had missed it. `--held` means "I
  hold this seed now, as a plate or on a signer of mine" (L22893-22895);
  a run that also says the seed is gone contradicts its own input. It
  closes Opus's two-signer case: a seed listed in two roles (§5c's
  `creator:A,H` and `heir:H`) is on two signers; `--destroyed ms1@1
  --destroyed signer@1 --held @1` from the holder of the other signer now
  gives "not gone" instead of "never spendable again: its funds are lost".
- *The creator's kit holds no own ms1 plate of a root-made seed* (§7
  `create` *Root mode: kits*; §5c L15476-15478). This is the fact that
  decides the default, and Opus names it; I argued from Bob's moment but
  kept the author's count-by-default, which is wrong exactly in the run
  that names `--destroyed root` together with `--destroyed signer@<i>`:
  a fire at the creator's place, where the root plate and the creator's
  signer are stored together (AT49's "at the same place"). The creator's
  seeds are the ones with no own plate. So "count unless held" is wrong
  in the typical run, and my re-run line only corrects a lead that was
  printed wrong first ("every shape spends as before", then "counted as
  still on its holder's own ms1 plate … run again"). A user who reads the
  lead and stops keeps depositing to a shape that needs a gone seed.
- *Fix 2 (the conditional prefix "if no kit holds an own ms1 plate of
  <L> (…): " on each affected AT43 form, and a conditional AT50 line)*
  prints no false sentence, which is its merit, but it leaves a Sonnet
  implementer to decide what happens to the lines that follow: does "then
  make a successor replacing seats <list>" print, prefixed or not; does
  AT46's journal line list the seat as gone; does <R> hold it, so that
  AT47 replaces it; does AT41's <list> hold it. Each is a decision the
  spec must make, and the conditional form forces it to be made twice
  (one answer per branch). Fix 3 (AT50 form order) only patches form 5,
  which the merged text below removes.

**Merged position (neither side's; closest to both reports' option B,
made safe by fix 1 and one printed line).** Default to the worst case,
as Q3's D does for locks: a root-made seed's own ms1 plate is never
counted unless an `ms1@` item names it. Every AT43, AT41, AT46 and AT47
line is then unconditional and true under a stated assumption; one line
states the assumption and names the one input that overrides it
(`--held @<i>`, from whoever holds the seed), which fix 1 makes
authoritative. Over-alarm is confined to a seed listed in a non-creator
role whose signer was destroyed in the same event as the root plate (two
places burned, or the heir's signer kept at the creator's): unusual, fails
toward a needless successor, and the line routes it to the holder.

Moments under the merged text:
- Bob (heir, holds D) after the fire at Alice's: `--destroyed root
  --destroyed signer@0 --root-letters B,D --held @1`. B: root destroyed,
  own plate not counted, signer destroyed, not held → gone. AT43 "shape 0:
  never spendable again: its funds are lost" (or the survivors' form),
  "then make a successor replacing seats @0", then "seat @0 (letter B):
  counted as gone: its root plate and a signer holding it are destroyed,
  and `mr` cannot see whether a kit holds its own ms1 plate (the
  creator's holds none; a kit whose role lists B does); whoever still
  holds B, on a signer or its own ms1 plate, runs this again with `--held
  @0`, and B is not gone". Bob knows nobody does. Right verdict, first
  line.
- Alice alive, Bob's signer and her root plate both lost: `--destroyed
  root --destroyed signer@1 --root-letters B,D --held @0`. D counted as
  gone; the line tells her Bob runs it with `--held @1`. Bob does; D is
  not gone; AT50 tells him "D now exists only on your signer, unless you
  hold its own ms1 plate" (he does). Over-alarm for one run, corrected by
  the holder with no new input.
- The author's `fj3_destroyed_root` run (RN, `--destroyed root
  --root-letters B,D --held @0`): no signer destroyed, nothing gone; B
  form 3 as pinned; D form 4, now hedged (below).

**Merged text.** Replace L23032-23042 (the **Carriers** bullet) with:

> - **Carriers** (for `--destroyed`; walk J-E9, J-E11; J3-OPEN Q4, option
>   D). A seed's **plates** are: for a root-made seed, the root plate,
>   and its own ms1 plate only when an `ms1@` item names it, plain or
>   with `--destroyed` (`mr` cannot see whether one exists: the
>   creator's kit holds none, the root plate standing in for it, §7
>   `create` *Root mode: kits*; a kit whose role lists the letter holds
>   one); for any other seed, its ms1 plate. A seed has **no plate left**
>   when every plate of it is named with `--destroyed` (`root` for the
>   root plate, `ms1@<i>` or `ms1@<L>` for its ms1 plate), and **no
>   carrier left** when, besides, a `signer@` item naming it is given
>   with `--destroyed` and no seat it fills, other than the hot seat, is
>   in `--held` (`--held` says the runner holds that seed now, as a plate
>   or on a signer of theirs: it always has a carrier). A seat whose seed
>   has no carrier left is **gone**; the hot seat is gone when its parent
>   seed has no carrier left and `hot` is given with `--destroyed`.

In step 5 (AT43), after L23144's sentence ending "`signer@<P>` are both
given with `--destroyed`)." and before "When a `--destroyed` item is given
and no seat is gone", insert:

> Then, for each gone seat of the positional card but `@<h>`, ascending:
> "seat @<i> (letter <L>): counted as gone: <why>; whoever still holds
> <L>, on a signer or its own ms1 plate, runs this again with `--held
> @<i>`, and <L> is not gone", <why> "its root plate and a signer holding
> it are destroyed, and `mr` cannot see whether a kit holds its own ms1
> plate (the creator's holds none; a kit whose role lists <L> does)" for
> a root-made seed whose own ms1 plate no `ms1@` item named, else "its
> ms1 plate and a signer holding it are destroyed".

In AT50 (L23228-23233): form 4 ("its seed has no plate left, no seat it
fills in `--held`") gains a variant: for a root-made seed whose own ms1
plate no `ms1@` item named, "<L> now exists only on its holder's signer,
unless their kit holds its own ms1 plate (a kit whose role lists <L>
does): tell them to engrave a plate now if not"; the plain form stays for
every other seed. Form 5 (L23231-23233, "a root-made seed whose root plate
is given with `--destroyed` and whose own ms1 plate is left …") is
deleted: under the rule above an own plate is left only when a plain
`ms1@` item names it, and a seat named plain prints no line. Form 6's
<source> rule ("a root-made seed whose own ms1 plate is not counted") is
unchanged and now always true for a root-made seed no `ms1@` item names.

Status entry and marker block: add Q4 with A (the author's: count unless a
seat it fills is in `--held`), B (never count unless named), C (count by
default, print a re-run line: my earlier report), C′ (Opus: held → carrier;
uncertain plate as a conditional prefix), **D (merged, written)**: B plus
"held → carrier" and the counted-as-gone line. TRACE: `fj3_destroyed_root`
re-pins D's line to the hedged form 4; `fj3_destroyed_never` gains the
counted-as-gone line ("seat @0 (letter A): counted as gone: its ms1 plate
and a signer holding it are destroyed; whoever still holds A … `--held
@0` …"); new rows `fj3_destroyed_root_signer_gone` (RN, `--destroyed root
--destroyed signer@0 --root-letters B,D --held @1`: B gone, the line with
the root-made <why>) and `fj3_destroyed_held_is_carrier` (the same with
`--held @0`: nothing gone, "no seat is left without a plate or signer").

Residual, not merged (Minor): AT46's destroyed journal line "seats <list>
left only on signers" lists a root-made seed whose own plate may exist in
an heir's kit; the line is the run's count, and the journal is the user's
to word. One "(as counted)" would do if wanted.

**Verdict: HOLD** (new merged text; concedes Opus's fix 1 and its decisive
fact; withdraws my count-by-default; rejects the conditional prefix as
under-specified for the lines that follow it).

---

## 5. Opus Q5: `--held @0 @2` read as a positional ITEM

**Critique.** Opus is right, and the slip is likely: `member`'s `--seeds`
and `--keys` take several space-separated values, so a user who has run
the kit's commands types `--held @0 @2`. Check C3c (single-value flag):
`--epoch 0 @2` routes `@2` to the positionals (exit 2 on `member` only
because `@2` is not an mr1 string; on this verb `@2` is a valid ITEM).
Checks C3a/C3b (variadic flags): `--seeds <C words> @2` and `--keys …
@2` swallow `@2` and refuse it (exit 1 "seed 2: these words are not a
valid BIP-39 phrase"; exit 2 "`--keys` value 3: a binding is `@i=KEY`").

Moment, as written: N, Bob's plate (C, seat @1) stolen; Alice holds B and
F and types `ms1@1 --held @0 @2`. `mr` reads held {@0}, items {ms1@1,
@2}, so `T_c` = {@1, @2}: AT37 "you hold seats @0"; "EMERGENCY. Whoever
holds the ms1 plate of C or seed F can spend shape 0 now without anyone
else: C and F together meet its threshold. Sweep shape 0 first." (false:
C alone does not meet shape 0's threshold; the true run's EMERGENCY, under
D, is shape 1's old deposits); AT41 "replacing seats @1, @2"; AT48 for
shape 0: <U> = {@0} and no seat is outside `T_c` and <U>, so " No path of
it opens to the seeds you hold: tell the holders of its seats." (false:
B and F, both hers, sweep it now); AT47 replaces @2, the seat she holds
and nobody stole. One slip; the misread item shows only as "seed F" in
<what>. A wrong sweep verdict and a needless replacement: **Important**
(not fail-closed; one condition).

Opus's B (one or more values up to the next flag; each `none` or an
`@<i>` list; merged) makes `--held @0 @2` mean what was typed and refuses
anything else that lands there. Two refinements: `none` with a seat list
must refuse (Opus's "merged" does not say), and step 2 must check
`--held`'s values *first*, else `--held @0 ms1@2` (the item swallowed)
falls into "no ITEM at all: name what is lost …", which is false. Opus's
C (raw argv order) is rightly rejected.

**Merged text.** L22847, "`--held` takes one value." → "`--held` takes one
or more values, up to the next flag, each `none` or a list of `@<i>`
(below); a card string or an ITEM after it is read as its value and
refused (step 2), so give them before it." In the `--held` bullet
(L22893-22896), after "or `none`." add: "Several values are one list
(`--held @0,@2` and `--held @0 @2` are the same); `none` goes alone." In
step 2 (L22946-22963), move the `--held` check to the front of the list
("The positional values and `--held`'s (usage, exit 2): first, a `--held`
value that is neither `none` nor a list of `@<i>`: …") and extend its text
to: "`--held <value>`: give the seats whose seeds you hold, as `--held
@0,@2`, or `--held none`; `--held` reads every value up to the next flag:
give the card's strings and the items before it"; then "`none` with a
seat list: "`--held none`: give `none` alone, or the seats you hold"".
Step 1's "a `--held` or `--destroyed` with no value" stays. TRACE
`fj3_refuse_held_value` gains: `ms1@2 --held @0 @2` → exit 0, AT37 "you
hold seats @0, @2"; `--held @0 ms1@2` (no other item) → exit 2, the
extended text, not the no-ITEM text; `--held none @0` → exit 2, the `none`
text. Build note (Opus's §4 #3, adopted): `--held` is clap
`num_args(1..)`, never `required`, so AT33 still prints after the cards
are read; the build item (1) in FOLLOWUPS `mr-fold-j3-build` should say
so.

**Verdict: AGREE** (Opus's B, with the `none` rule and the step-2 order).

---

## 6. Fable Q5: `hot` on an addendum given without its base card

**Critique of my own position.** I graded it Important because AT79's
remedy ("name the signer by the seat whose seed it held, as `signer@<i>`")
names the wrong carrier. Walking it literally on the addendum: the seat
whose seed the phone held is the hot seat, a card seat of the live base
card (§5d L20459-20463: an addendum carries no bundle list; the chain's
hot entry is the base card's); the hot parent's seat is on the base card
too (an addendum's new seats are ordinary seeds, R-Q3). So `signer@<h>`
and `signer@<p>` on the addendum alone both hit step 7's first refusal,
"card <d> has no seat @<i>; its seats are <list>" (exit 1). The wrong
card needs a second slip: Dan swaps the base card in positionally *and*
keeps `signer@<p>` from the earlier refusal. Fail-closed on the literal
path; two unusual conditions (addendum given positionally; its base left
out, against page 1's "every card in your kit"): **Minor** by the
likelihood test, not Important. Opus's FOLLOWS on §4 #2 was the better
grade.

What remains is advice-lens text: AT79 says "this card has no hot seat" to
a holder whose chain has one, which is the confusion that starts the
second slip. The fix is one alternative text in the same refusal, no new
input.

**Merged text.** In step 7's AT79 bullet (L22986-22988), after the quoted
text add: "; when the positional card is an addendum and no card given is
its live base card: "`hot`: card <d> is an addendum and carries no hot
entry: give its base card with `--card`, and name the phone `hot`
again"". TRACE `fj3_refuse_at79` gains that case. If Brian prefers no
new text in J3, it goes to FOLLOWUPS as `deferred-minor` instead; either
is consistent with the rules.

**Keep both Q5s?** Yes: Opus's goes in (Important, parse rule). Mine is a
Minor text refinement, included only because it is one clause in a
refusal J3 already writes.

**Verdict: CONCEDE** on severity; text offered, not required.

---

## 7. Text-only rows

| Row | Better wording | Action |
|---|---|---|
| Q1 AT33 gloss | mine (optional) | keep as optional, §1 |
| §4 #1 members (0, s) | Opus's note that the runner side (AT48 "opens to you") is optimistic for later epochs but `member --epoch E` fails closed | no text change; add to the row's rationale if the author wants |
| §4 #3 exit codes | Opus's "keep `--held` out of clap `required`" | carried into §5's build note |
| §4 #5, #6 | neither | none |
| Two UNREPRODUCIBLE items | Opus's HS′ `create` needs `--role bob=heir:D` (seat @1's letter) and the N′ digest depends on the hashed labels | no spec effect; noted for the record |

---

## 8. Machine checks

Binary: `cargo build --locked -p mr-cli` in the worktree → Finished;
`./target/debug/mr --version` → `mr 0.1.0-dev (c5a71dda)`. Fixtures: the
checker's `zz_dump` test re-run in its scratch copy
(`/scratch/code/shibboleth/mr-check-scratch`, `MRDUMP=…/fx`): N′ (testnet,
TRACE's N shapes, seeds B, C, F from hashed labels, card digest
`dfff4792e30fd574`), the golden HOT card (`mr1l9mu7qs…` pair, seeds A =
`SeedSpec::tag(0,"A13")`, B = `Fx` default), plates minted with `mk encode`
from the stubs `member`'s refusal prints. `TIP` = `--height 1000000 --time
1900000000`. Words and plates elided below.

- **C1** (AT48's command, `--keys` left out; §2 fix 3): `mr member <HOT>
  --network testnet --epoch 0 --slot 0 --for-spend --height 1000000 --time
  1900000000 --seeds "<A words>,<B words>"` → exit 0; "path @0: your seeds
  sign it; open now", "path @1: your seeds sign it; opens 2034-08-28 (4.4
  years)", "path @2: your seeds sign it; opens 21 hours after each UTXO
  confirms", "warning: key @0 alone spends now", "warning: key @2 alone
  spends after 21 hours". **C1b** the same plus `--shape 0` → exit 0,
  same lines.
- **C2** (the relative path; §2 fix 1, §3): `mr member <N′> --network
  testnet --shape 1 --epoch 0 --slot 0 --for-spend <TIP> --seeds "<C
  words>" --keys "@0=<plate>" "@2=<plate>"` → exit 0; "path @0: nothing
  you gave signs it: it needs @0; open now", "path @1: your seeds sign it;
  opens 328 days after each UTXO confirms", "the @1 path: that input's
  `sequence` 52560 (the older() as written), transaction version 2; send
  once the UTXO has at least 52560 confirmations, counting the block that
  confirmed it (your seeds sign it)".
- **C3a** (variadic flag swallows a following value; §5): the C2 command
  with `--seeds "<C words>" @2` → exit 1, "mr: seed 2: these words are not
  a valid BIP-39 phrase in any wordlist: 1 word, and a BIP-39 phrase has
  12, 15, 18, 21 or 24". **C3b**: `… --keys "@0=<plate>" "@2=<plate>" @2`
  → exit 2, "mr: `--keys` value 3: a binding is `@i=KEY`". **C3c**
  (single-value flag routes the value to the positionals): `… --epoch 0
  @2 --slot 0 …` → exit 2, "error: a card argument is not an mr1 string
  (not echoed); a card is its mr1 strings, and epoch and slot are named
  flags (--epoch E --slot S)". So a one-value `--held` sends `@2` to the
  positionals, where it is a valid ITEM; a `num_args(1..)` `--held`
  takes it.
- **C4** (`--keys` with no value; §2 fix 3): `… --seeds "<B>" "<C>" "<F>"
  --keys` → exit 2, "error: a value is required for '--keys
  <mk1…|records>...' but none was supplied".
- **C5** (AT48 <letters> source): N′ shape 0, `--seeds "<B words>" --keys
  "@1=<plate>" "@2=<plate>"` → exit 0, "path 2 of @0, @1, @2: your seeds
  give 1 of the 2 signatures it needs; the rest: @1 or @2; open now".
- **C7** (creator kit, zero plates, the merged AT48 command as printed):
  N′ shape 1, `--seeds "<B>" "<C>" "<F>"`, no `--keys` → exit 0; "path
  @0: your seeds sign it; open now", "path @1: your seeds sign it; opens
  328 days after each UTXO confirms", "warning: key @0 alone spends now".
- **C8** (an heir kit that drops `--keys` though it holds plates): N′
  shape 1, `--seeds "<C words>"` only → exit 1, "mr: seat @0, letter B: no
  seed and no plate given: give seat @0's seed with `--seeds` or its mk1
  plate with `--keys`; …" (warnings "seat @0, letter B: missing", "seat
  @2, letter F: missing" first). Fail-closed; the gloss's "leaving
  `--keys` out when this kit holds none" is the right condition.

Not machine-checkable today (unbuilt): the J3 verb's parser (so the
`--held` rule in §5 is argued from `member`'s clap shapes in C3), `member
--card`, `create --supersedes`. Every command the merged texts print is
one of C1/C1b/C2/C7's shapes (AT48's `member` with or without `--keys`);
AT47's `create --supersedes` is J2's, unchanged here.

author: Fable, high
