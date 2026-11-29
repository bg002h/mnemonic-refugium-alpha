# Fold J3: J3-OPEN architect (Opus, high)

Worktree `mr-fold-j3`, branch `spec/fold-j3`, head `7095b3f4`. Scope: the
three J3-OPEN questions, the author's §4 consequences (and §5 changed
lines that carry a choice), and machine checks of the dependencies.
Not a fresh audit of J3. Settled facts in the brief (quote gate, marker
and row counts, 12 build items, J1/J2 frozen) were not re-derived.

**Summary.** Q1: **B**, with one carriers clause added. Q2: **C′** (C plus
three fixes, one of them forced by Q3). Q3: **D**, a new option: the
verdict assumes the oldest deposit. C as written gives a wrong verdict
in three reachable cases (below). Of the §4 bullets, 5 are CHOICE. One
of them (carriers) can give a wrong verdict, so it goes to Brian as new
question Q4. A machine check also found that `--held @0 @2` is misread
(new question Q5).

---

## 1. Picks

### Q1. `--held` and the hot seat's seed: **B**

**User moment.** HS: hot parent E fills no seat. Shape 1 is
`or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2)))`, with @2 the hot
seat. Erin's kit lists `hot`, so she holds the hot child's own ms1 plate
and nothing else. The phone is stolen. Erin runs `mr lost-or-stolen HS hot
--held …`. The thief can spend shape 1 now through @2. Erin can race the
thief, because her plate signs the same @2 path now. Machine check 4: `mr
member … --for-spend --seeds "<E words>"` prints "path @2: your seeds
sign it; open now". `fj1_add_at5_hot_shape_runs` shows the same for the
child's own plate in `--seeds`.

- **B**: Erin gives `--held @2`. AT48 then either prints no line (she
  signs a path that is open now) or prints the `member` command. AT33
  already lists "@2 hot" among "this card's seats", so the refusal's own
  hint leads to B's form.
- **A** (`@<L>`, the seatless parent's letter): a holder of E can say so,
  but Erin, who holds only the child, cannot. She is told "No path of it
  opens to the seeds you hold", which is a **wrong sweep verdict** while
  a thief is spending the same path. **Important.** A also leaves AT33's
  "@<h> hot" hint undefined.
- **C** (no form): the same wrong verdict for Erin, and also for a holder
  of E who holds no seat. **Important.**

**Text.** Replace SPEC L22897-22901 (from "<!-- J3-OPEN: Q1 --> The hot
seat" to "review r4 M-7).") with:

> <!-- J3-OPEN: Q1 --> The hot seat `@<h>` may be named: it means the
> runner holds the hot child's seed (the hot device, the child's own ms1
> plate, or its parent seed); its parent's seat in `--held` counts as
> holding `@<h>` too (J3-OPEN Q1, option B, review r4 M-7). `@<h>` in
> `--held` speaks for the hot seat only: it says nothing of the parent
> seed, and *Carriers* and AT50 never read it as a seat the parent fills.

In *Carriers* (L23033-23035), change "its own ms1 plate when no seat it
fills is in `--held`" to "its own ms1 plate when no seat it fills, other
than the hot seat, is in `--held`". Without that change, `--held @2` from
Erin uncounts root-made parent B's own plate, and AT50 tells her "B now
exists only on your signer". That is misleading advice behind a hedge
(Minor). Q4 below may replace this rule anyway.

### Q2. Which runner gets AT47 and which AT48: **C′**

**User moment.** On N, Carol's plate is stolen (`ms1@2`). Alice, the
creator, holds only B and runs `--held @0`. Shape 0 is 2-of-3. Alice
cannot sweep it alone, but she is the one who makes the successor.
Separately, on HN, the phone is stolen and Bob the heir runs `hot --held
@1`. The thief spends shape 1 now through the hot seat. Bob's D path is
`older(52560)`.

- **C′ (pick)**: AT47 whenever <R> is not empty, plus AT48 per shape, as
  the author wrote it, with three fixes:
  1. **AT48 must read Q3's oldest-deposit case.** Under C as written, Bob
     on HN is told "you cannot sweep shape 1 now with the seeds you hold"
     (TRACE `fj3_at48_text`). But machine check 1 shows `member
     --for-spend` already lets him sweep every deposit older than 52560
     blocks now ("opens 328 days after each UTXO confirms"; "send once
     the UTXO has at least 52560 confirmations"). He is told to wait
     while the thief spends. That is a **wrong sweep verdict, Important.**
  2. **AT48 must not be gated on <R>.** A seed that only a retired card
     carries (a replaced seat's old seed) compromises that card's shapes
     while <R> stays empty. AT48 is then silent on whether the runner can
     sweep them. The verdict and the sweep order still print. Minor, and
     cheap to fix.
  3. **KIT_PLATES may be empty.** A creator kit that lists every seed
     holds no mk1 plate (§5c *Kits by role*, L15476-15478). AT48 can
     reach that kit when a theft takes a seed's plate and signer
     together. `--keys` with no value then fails: machine check 3 gives
     exit 2, "a value is required for '--keys …'". That is a **printed
     command that fails as printed.** J1's AT5 already has the fix
     (L21272-21273, "leaving `--keys` out when this kit holds no plate
     and no record").
- **A** (AT47 only when the held seats sweep every compromised shape
  now): Alice gets no successor command, and she is told the note's "you
  hold no seed of the creator's: you cannot make a successor", which is
  false. In most multi-party sets nobody reaches the threshold alone, so
  nobody ever gets AT47. The note's AT48 command (`--keys KIT_PLATES` and
  no `--seeds`) also **fails as printed** on an heir kit, which holds no
  plate of its own seat. Machine check 2: exit 1, "seat @1, letter C: no
  seed and no plate given". **Important** (failing printed command), on
  top of the design defect.
- **B** (AT48 only for `--held none`): Bob gets AT47 and is never told
  that he cannot sweep shape 0. No wrong card. It fails closed later,
  when `member` prints its shortfall. **Minor.**
- Residual, true of B and C alike (Minor, not part of the pick): an heir
  who runs AT47's command makes a second successor. AT7 then refuses
  hand-outs (fail closed). An optional line after "next:" would prevent
  it: "make one successor for this set: if another holder (usually the
  creator) makes it, give them this output instead of running it".

**Text.** Replace SPEC L23248-23251 (the **When** bullet) with:

> - **When.** <!-- J3-OPEN: Q2 --> (J3-OPEN Q2, option C′; review r1 N1.)
>   AT47 prints whenever <R> is not empty. AT48's lines (below) follow
>   it, and print whether or not <R> is empty.

Replace SPEC L23384-23406 (from "**AT48, a compromised shape the runner
cannot sweep now**" through "tell the holders of its seats.\".") with:

> **AT48, a compromised shape the runner cannot sweep in full now**
> (owner, walk J-A8; review r1 N1; review r8 M-3, its AT48 half; J3-OPEN
> Q2, option C′; J3-OPEN Q3, option D). For each compromised shape, in
> the sweep order, on which the seats in `--held` (the runner's seats,
> <U>; `@<h>` counted as J3-OPEN Q1's option B says) have no opening that
> is now, one line:
> - when <U>'s opening on the shape is now to old deposits (*What it
>   computes*): "you can sweep every deposit to <shape> older than <n>
>   blocks now with the seeds you hold, by its <path> path, and each
>   younger deposit once it is <n> blocks old: sweep with `mr member
>   <c's strings> --network <net> --shape <k> --epoch E --slot S
>   --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES
>   KIT_SEAT_CHECKS <chain cards>`." (a time lock: "older than <d> days"
>   and "once it is <d> days old");
> - otherwise: "you cannot sweep <shape> now with the seeds you hold."
>   followed, when <U> has an opening on the shape, by " Its <path> path
>   opens to you <opening>; then sweep it with `mr member <c's strings>
>   --network <net> --shape <k> --epoch E --slot S --for-spend --height H
>   --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain
>   cards>`.";
>
> then, on either form, when a path of the shape whose opening is now
> could be signed by <U> together with seats outside `T_c` and <U>: "
> With <letters> as well (from their holders or the estate), you can
> sweep all of it now by its <path> path." ("sweep it now" on the second
> form). Or, on the second form, when neither clause printed: " No path
> of it opens to the seeds you hold: tell the holders of its seats."
> (<path>, <opening>, <c's strings>, `--shape <k>`, <chain cards> and
> <letters> as before.)

In the gloss line (L23407-23415), make two changes:
- "THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted
  value" becomes "THEIR_SEEDS your seeds, each its words or its ms1 plate
  in one quoted value (for the hot seat: its parent's, or the hot child's
  own ms1 plate)".
- "KIT_PLATES this kit's mk1 plates (one quoted value each)" becomes
  "KIT_PLATES this kit's mk1 plates (one quoted value each), leaving
  `--keys` out when this kit holds none".

TRACE: `fj3_at48_text` becomes the first form: HN, `hot --held @1`:
"you can sweep every deposit to shape 1 older than 52560 blocks now with
the seeds you hold, by its D path, and each younger deposit once it is
52560 blocks old: sweep with `mr member …`. With B as well (from their
holders or the estate), you can sweep all of it now by its B path."
`fj3_at48_member_runs` runs unchanged. Add a row: a run with <R> empty
(an old seed given positionally on a retired card) prints AT48 and no
AT47.

### Q3. Relative locks in the verdict: **D (new)**, the oldest deposit's case

**User moment.** On N, Bob's seed C is stolen (`@1 --held @0`). Shape 1's
C path is `older(52560)`. The deposits were made two years ago and never
refreshed, which is the normal state of an inheritance wallet. The thief
can spend all of shape 1 now. `mr` cannot see deposit ages.

- **A** (the note's text): "Not an emergency today … until 52560 blocks
  after each deposit". In the common case that is a **wrong emergency
  verdict**: funds go to the thief while the user waits. **Critical.**
- **B** (EMERGENCY with AT38's plain text): "can spend shape 1 now" is
  false when every deposit is young. It errs toward over-urgency, and B
  as stated leaves the sweep order and AT48 unfixed. **Important** (false
  verdict text, low harm).
- **C** (author's clause) has four defects, three of them wrong verdicts:
  1. AT39 prints one sentence, for the sweep order's first shape. When
     `T_c` also has an absolute opening on another shape that comes
     sooner (an `after()` deadline less than 52560 blocks away), AT39
     cites that shape. The relative shape then gets no clause: "Not an
     emergency today … cannot spend any shape alone until height <h>
     (shape 0)", while every old deposit in shape 1 is open now. Every
     set whose absolute deadline comes within about a year reaches this
     state. **Important.**
  2. The sweep order ranks the relative shape by n blocks, behind shapes
     whose old deposits are less exposed. **Important** (wrong sweep
     priority).
  3. AT48 tells the runner "you cannot sweep … now" (Q2, fix 1).
     **Important.**
  4. On a path with both locks and an unreached absolute lock, the
     clause says "open to them now", which is false: it opens at height
     <h>. **Important** under the rule (wrong text), though harmless. The
     lead "Not an emergency today" also stays on a line that ends "sweep
     it first".
- **D (pick)**: for the verdict, the sweep order and AT48, a relative
  lock counts as already waited out, which is the oldest deposit's
  case. A shape that is open now to old deposits gets AT38's EMERGENCY
  with its scope stated: "every deposit to <shape> older than <n>
  blocks". Every sentence is then true whatever the deposit ages. Like B,
  D drops the note's AT39 relative-only until-form ("… until <n> blocks
  after each deposit (shape <k>)"), which can no longer print. Its
  combined form, "until height <h>, and <n> blocks after each deposit",
  stays. Q3 is Brian's to rule, so that is his call.

**Text.** Make these changes.

(a) Replace SPEC L23059-23065, from "A path's **wait** is" to "the lower
slot, then the path's order in `member_key_sets`);", with:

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

(b) In *The sweep order* (L23067-23069), change "(ties: the card's
order, then the shape number)" to "(ties: a shape on which `T_c`'s
opening is now before one open now to old deposits, then the card's
order, then the shape number)".

(c) In AT38 (L23098-23105), make these replacements:
- "When `T_c` signs a path open now on some compromised shape of some
  card (**AT38**)" becomes "When `T_c` has an opening of wait 0 on some
  compromised shape of some card (**AT38**; J3-OPEN Q3, option D)".
- "can spend <shape> now without anyone else" becomes "can spend <spend>
  now without anyone else".
- "for each further shape open now" becomes "for each further shape on
  which `T_c`'s opening has wait 0".
- "can also spend <shape> now:" becomes "can also spend <spend> now:".

Then add: "<spend> is <shape> when `T_c`'s opening on it is now, and
"every deposit to <shape> older than <n> blocks" (a time lock: "older
than <d> days") when it is now to old deposits." "Sweep <shape> first."
is unchanged.

(d) Delete L23119-23123 (the "**Old deposits** (J3-OPEN Q3, option C)"
bullet). AT39's text is unchanged. Its <until> is now always "height
<h>" or "height <h>, and <n> blocks after each deposit" (or the time-axis
forms).

(e) Update the option lists in the status entry (L10146-10149) and the
J3-OPEN block (L23745-23749) to add D, and the TRACE rows:
- `fj3_verdict_relative_clause` (N, `@1 --held @0`): "EMERGENCY. Whoever
  holds seed C can spend every deposit to shape 1 older than 52560
  blocks now without anyone else: C alone meets its threshold. Sweep
  shape 1 first."
- `fj3_verdict_at38_two_items`: AT38 for shape 0 as written, then
  "Whoever holds the ms1 plate of F or the signer holding C can also
  spend every deposit to shape 1 older than 52560 blocks now: C alone
  meets its threshold.", and no "opens to them" line.
- New row: two shapes, one with `after(<tip + 1000>)`, the other with
  `older(52560)`, both on the stolen seed. The sweep order puts the
  `older()` shape first, and AT38, not AT39, prints.

---

## 2. §4 bullets: FOLLOWS or CHOICE

| # | author's bullet | verdict | source / note |
|---|---|---|---|
| 1 | verdict reads members (0, s) over every slot | FOLLOWS | §5 L13305 (every lock non-decreasing in e) plus statelessness. Epoch 0 is the worst case on the thief's side. On the runner's side (AT48 "opens to you") it is optimistic for later epochs, but `member --epoch E` shows the true lock, so it fails closed (Minor). |
| 2 | ITEMs on the positional card; fills by letter and fingerprint; an addendum's hot entry is its base card's | FOLLOWS | note §4.5 *What it computes* ("equal master fingerprints where the cards give both, else the same letter"); §5d (an addendum carries no bundle list). |
| 3 | exit 0 for every triage; 2 for command-line faults, 1 for card faults | FOLLOWS | note §4.5 ("refuses nothing because of the urge"); the spec-wide exit convention. `--held` is bracketed in *Invocation* and refused at step 4, so a clap `required` cannot pre-empt AT33. Keep it that way in the build. |
| 4 | no tip check, no `--accept-tip` | FOLLOWS | note §4.5 ("Like `member --for-spend`, no tip check runs"). Machine check 6. `member` still takes `--accept-tip` as a no-op; dropping the flag here fails closed (exit 2). |
| 5 | not-linked refuses; AT7, AT74 and chain-wide checks warn | not-linked and AT74 FOLLOW (§5d L20915 "every verb but `export`"; note AT74 row). **AT7 and the chain-wide checks as warnings: CHOICE** | The note's AT7 row says "every verb given the chain: refusal". J1 Q7 A lists only `export`, `member --for-spend`, `decode` and `current` as warning. The author's pick is safe: under AT7 or check 3, AT47 prints no command. No wrong result. |
| 6 | AT36 when room over the cards given > 0; no AT1/AT2 | FOLLOWS | note AT36 row and §4.5 output order 1; note AT1 row's verb list excludes this verb. |
| 7 | AT45 <date> from `--time` | FOLLOWS | `<x>` convention: `mr` never reads the clock. |
| 8 | carriers: a root-made seed's own ms1 plate counts unless a seat it fills is in `--held`; AT50 split | **CHOICE**, partly derived from the note's two AT50 forms | **Can give a wrong verdict** (see Q4): "every shape spends as before" for a creator's root-made seed whose root plate and signer burned together. Also: one destroyed `signer@` is read as every signer of that seed. |
| 9 | privacy-only runs replace AT41 | **CHOICE** | Safe: every sentence is true for `card`, `mk1@` and `journal`. |
| 10 | letters skip A only under root-line (i)+(ii); AT29 never follows AT76 | FOLLOWS | note §2.1 *Letters* (L472-476); §5d L20497 (only an `upgrade` card lacks the convention); machine check 7 (`upgrade` takes no `--root`). |
| 11 | AT72, AT52, AT73 appended at the end of the notes, in that order | **CHOICE** | Placement only; no wrong result. |
| 12 | J3's journal events on a new page, J1's unchanged | **CHOICE** | Follows the J2-OPEN Q8 A precedent; no wrong result. |
| 13 | §7a: several sets sharing X each get their own successor | FOLLOWS | §5d (`--hot` and `--hot-on` are not taken with `--supersedes`). |
| §5 | L19752 and L19997 slugs; L19984 passphrase routes; §7a rewrite | FOLLOWS | Slugs follow the page titles (J2's `replacing-a-seat` form); note §4.4 (O15, routes (a)/(b)); note §4.3 (O14, waypoint reused). |

**5 CHOICE items** (5, 8, 9, 11, 12). Only #8 can give a wrong result.

---

## 3. New questions for Brian

### Q4. Carriers: which plates and signers a seed still has (§4 #8)

**Moment.** Root mode: Alice's root made B, C and D, and her kit holds
the root plate in place of B's and C's ms1 plates (§7 `create` *Root
mode: kits*). A fire destroys her root plate and the signer holding B.
She honestly runs `--destroyed root --destroyed signer@0 --root-letters
B,D --held none`. B fills no seat in `--held`, so the rule counts B's own
ms1 plate, which does not exist. B is not "gone", and `mr` prints AT43
"no seat is left without a plate or signer: every shape spends as
before". AT50's root form then says "B now exists only on its holder's
signer and plate: tell them". That form comes before the signer-gone
form, so it prints even though the signer is listed as destroyed. In
truth B is gone. **Wrong verdict.** One fire at one place is the case
AT49 warns about.

The second case runs the other way. A seed sits on two signers, one of
them is destroyed (`--destroyed signer@0`), and its plate is gone. The
runner still holds the second signer (`--held @0`). The rule says "no
carrier left", and AT43 prints "never spendable again: its funds are
lost". **Wrong verdict.**

- **A**: as written.
- **B**: never count a root-made seed's own ms1 plate unless an `ms1@`
  item names it. This makes the opposite error: "its funds are lost" for
  an heir whose kit holds the plate.
- **C (recommended)**: three changes.
  1. A seed that fills a seat in `--held` (other than through `@<h>`)
     always has a carrier left.
  2. A root-made seed whose root plate is destroyed, none of whose seats
     is in `--held`, and whose own plate is not named has an
     **uncertain** own ms1 plate. Where that plate decides gone-ness,
     AT43 prefixes each affected shape's form with "if no kit holds an
     own ms1 plate of <L> (the creator's kit holds none; an heir's or
     co-signer's kit whose role lists <L> does): ". AT50 prints "<L>: if
     its holder's kit holds its own ms1 plate, restore a signer from it
     now; if not, <L> is gone (AT43 above)".
  3. AT50's "signer and plate" form is checked after the signer-gone
     form.

### Q5. `--held @0 @2` is read as an item (surfaced by machine check 8)

`--held` takes one value. clap puts a following `@2` into the positionals
(machine check 8 shows the same routing on `member`). In this verb `@2`
is a valid ITEM, so the slip silently makes seat @2's seed
**compromised**. The verdict may then print EMERGENCY, and AT41 and AT47
replace a safe seat. One slip is enough. This is a wrong result, though
the misread item does show in <what>.

- **A**: as written.
- **B (recommended)**: `--held` takes one or more values up to the next
  flag, each an `@<i>` list or `none`, merged. Any other value is
  refused with the `--held` value text plus "; name the items before
  `--held`" (fails closed).
- **C**: refuse a positional `@<i>` that follows `--held` directly. This
  needs raw argv order, and clap does not keep it.

---

## 4. Machine checks

Build: `cargo build --locked -p mr-cli` gave "Finished `dev` profile", and
`target/debug/mr --version` gave `mr 0.1.0-dev (7095b3f4)`. The fixtures
are in my scratchpad and were made with the real `mr create`:
- N′: testnet; TRACE's N shapes; seeds B, C and F from hashed labels;
  keys from a pure-Python BIP-32; plates from `mk encode`.
  `--hot-cold-seed`; exit 0; digest f42c267949160733.
- HS′: `--seat-map B,D,hot --hot @2 --hot-child E:24 --first-hot-child E`,
  `--role alice=creator:B,E`; exit 0.

1. **Relative path in `member --for-spend`** (Q2, Q3). N′ shape 1, Bob's
   seed C plus plates @0 and @2: exit 0. Output: "path @1: your seeds sign
   it; opens 328 days after each UTXO confirms" and "the @1 path: that
   input's `sequence` 52560 …; send once the UTXO has at least 52560
   confirmations". So a runner can sweep old deposits now, and C's "you
   cannot sweep … now" is false.
2. **The note's AT48 command, heir kit** (Q2 A): `mr member <N′> --network
   testnet --shape 1 --epoch 0 --slot 0 --for-spend --height 1000000
   --time 1900000000 --keys "@0=<plate>" "@2=<plate>"` gave exit 1, "mr:
   seat @1, letter C: no seed and no plate given: …".
3. **Empty KIT_PLATES** (Q2 fix 3): `… --seeds "<B>" "<C>" "<F>" --keys`
   gave exit 2, "error: a value is required for '--keys <mk1…|records>...'
   but none was supplied". `--keys --seat-check …` gives the same.
4. **Seatless hot parent in `--seeds`** (Q1): HS′ shape 1, `--seeds "<E
   words>" --keys "@0=<plate>" "@1=<plate>"` gave exit 0. Output: "seat @2:
   confirmed by the Fingerprints TLV", "path @2: your seeds sign it; open
   now".
5. **Shortfall text** (AT48's source): N′ shape 0, seed B: "path 2 of @0,
   @1, @2: your seeds give 1 of the 2 signatures it needs; the rest: @1
   or @2; open now".
6. **No tip check** (§4 #4): `member --for-spend --height 600000000` gave
   exit 0 and "tip = 600,000,000, ≈ 2030-03-17; this must be the current
   tip".
7. **`upgrade --help`**: no `--root` among its flags (§4 #10).
8. **A stray value after a one-value flag** (Q5): `mr member <N′> --network
   testnet --shape 1 --epoch 0 @2 --slot 0 --for-spend …` gave exit 2,
   "a card argument is not an mr1 string …". clap routes `@2` to the
   positionals.

**Not machine-checked:**
- The verb itself and J1/J2's flags (`member --card`, `create
  --supersedes`) are not built.
- The hot child's own ms1 plate in `--seeds` needs BIP-85. I relied on
  `fj1_add_at5_hot_shape_runs` for it.
- I made no zero-plate creator kit. The rule is §5c L15476-15478, and J1's
  row cites "Alice's kit (creator:B,D, no mk1 plate)".

author: Opus, high
