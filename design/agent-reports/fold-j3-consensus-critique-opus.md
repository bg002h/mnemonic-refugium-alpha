# Fold J3: J3-OPEN consensus, step 1, cross-critique (Opus, high)

Worktree `mr-fold-j3`, branch `spec/fold-j3`, head `c5a71dda`. The scope
is the six substance differences in `fold-j3-open-architect-check.md`
and the TEXT-ONLY rows. Settled facts (the frozen note, J1/J2, the 19
MATCH replays, claims (a)-(g), Q1 pick B) are not re-derived. SPEC line
numbers are at `c5a71dda`. Fixtures N, HN, HS and HOT are TRACE's or the
verifier's (§7). Nothing was edited but this file.

| # | difference | call |
|---|---|---|
| 1 | Q1 carriers clause | **AGREE** (merged: both sentences, plus Fable's AT33 gloss) |
| 2 | Q2: C′ vs C + "not gone" | **HOLD** on fixes 1 and 3 (Important), fix 2 kept (Minor); **CONCEDE** Fable's not-gone clause (adopted) |
| 3 | Q3: two D variants | **AGREE** on D; merged text is Opus's, because only it writes the sweep-order tie that Fable's own TRACE row assumes |
| 4 | Q4 carriers | **HOLD** on C(1) and the AT50 order; **CONCEDE** Fable's re-run mechanism (adopted) |
| 5 | Opus Q5, `--held @0 @2` | **HOLD** (Important) |
| 6 | Fable Q5, `hot` on an addendum without its base | **CONCEDE** (Important); text refined |

Keep both Q5s. They are separate defects: one is argv parsing, the
other is how an addendum resolves its hot entry. Fable's should be
renumbered **Q6**. HOLD count: 3.

---

## 1. Q1 carriers clause: AGREE (merged)

**Critique of Fable.** Fable's added sentence says "`@<h>` in `--held`
does not count as holding its parent's seat". That fixes AT48's <U>. It
does not reach *Carriers* or AT50. Both of those test "a seat it fills
in `--held`", and L22883-22884 says a parent seed **fills** "the hot seat
of each card whose hot entry names that letter as its parent". So `@<h>`
in `--held` still counts as a seat the parent fills.

**User moment.** Take HN in root mode (B is root-made and is the hot
parent). Dan's kit lists `hot`. He runs `--destroyed root --root-letters
B,D --held @2`. A literal build stops counting B's own ms1 plate, because
a seat B fills (@2) is in `--held`. B then has no plate left. AT50's held
form prints "B now exists only on your signer, unless you hold its own
ms1 plate: if you do not, engrave a plate now". Dan has no B signer, so
the advice cannot be followed. This is Minor: the instruction is wrong,
but no wrong card and no wrong seat binding follow. Opus's text closes it
at the rule's own site.

**Merged text.** Replace L22897-22901 (from "<!-- J3-OPEN: Q1 --> The
hot seat" to "review r4 M-7).") with:

> <!-- J3-OPEN: Q1 --> The hot seat `@<h>` may be named: it means the
> runner holds the hot child's seed (the hot device, the child's own ms1
> plate, or its parent seed); its parent's seat in `--held` counts as
> holding `@<h>` too (J3-OPEN Q1, option B, review r4 M-7). `@<h>` in
> `--held` speaks for the hot seat only: it does not count as holding its
> parent's seat or seed (a kit whose role lists `hot` holds the child's
> own plate and never the parent, §5c *Kits by role*), and *Carriers*
> and AT50 never read it as a seat the parent's seed fills.

*Carriers* (L23033-23035) gets "other than the hot seat". This is
written into Q4's merged *Carriers* below. If Q4 is ruled A, apply only
this change: "its own ms1 plate when no seat it fills is in `--held`"
becomes "its own ms1 plate when no seat it fills, other than the hot
seat, is in `--held`".

**TEXT-ONLY row: Fable's wording is better here, so adopt it.** AT33
(L22970-22971): "(the hot seat as "@<h> hot")" becomes "(the hot seat as
"@<h> hot (its device, its own ms1 plate, or its parent seed)")". The
refusal then teaches Dan the form at the moment he needs it.

---

## 2. Q2: HOLD on fixes 1 and 3, CONCEDE the not-gone clause

**Critique of Fable (C, plus its Q3 parenthetical in AT48).**

- **Fix 1 (Important, wrong sweep verdict).** Fable's D redefines "open
  now" only "in this step" (step 4). AT48 keeps "sign by no path open
  now" and its lead.
  - *User moment:* HN, the phone is stolen, and Bob the heir runs `hot
    --held @1`. The thief spends shape 1 now through the hot seat. Bob's
    D path is `older(52560)`. Under Fable, Bob reads "you cannot sweep
    shape 1 now with the seeds you hold. Its D path opens to you 52560
    blocks after each deposit (a deposit older than a relative lock you
    can sweep now); …".
  - The lead is false for every deposit older than the lock. `member`
    already lets him sweep those deposits (check C4: "path @1: your seeds
    sign it; opens 328 days after each UTXO confirms").
  - Fable graded exactly this shape of defect Important in the author's
    Q3 C: a first sentence that is wrong in the common case, followed by
    a correcting clause. Bob reads "cannot", calls Alice, and waits while
    the thief drains the shape.
- **Fix 3 (Important, a printed command that fails as printed).** It
  covers two cases. Fable's §4 check 4 assumes every seat not in
  THEIR_SEEDS has a plate in this kit. That is false in both:
  - (a) *KIT_PLATES empty.* A creator kit that lists every seed holds no
    mk1 plate (§5c *Kits by role*). `--keys` with no value exits 2 (check
    C3). With `--keys` left out, the same command exits 0 (checks C2 and
    C11, the latter with KIT_SEAT_CHECKS kept).
  - (b) *A kit-listed seed lost with all its carriers.* N with
    `creator:B,C,F`: a burglary takes B's signer and plate together,
    which is AT49's own scenario. Alice runs `signer@0 ms1@0 --held
    @1,@2`. AT48 prints the `member` command for shape 1. Filled as the
    gloss says (THEIR_SEEDS C and F, no kit plates), it exits 1: "seat
    @0, letter B: no seed and no plate given" (check C8). It runs only
    with seat @0's mk1 plate from another kit (check C9, exit 0). That
    plate exists, because any kit whose role does not list B holds one
    (§5c), but neither gloss says to fetch it. The `member` refusal hints
    at it. Under "run what you print" this is still a printed command
    that fails as printed. Opus's earlier report found (a) only.
- **Fix 2 (Minor).** A seed only a retired card carries leaves <R>
  empty, so "AT47 and AT48 never print when <R> is empty" silences AT48
  for a shape that holds funds. This fails safe (the verdict and the
  sweep order still print). It is kept because the fix is one sentence.
- **Concede: Fable's "not gone" clause is right and is adopted.** One
  correction to its example. `ms1@2 --destroyed signer@1 --held @0` does
  not make C gone: C's ms1 plate is not named, so it is presumed
  available (L22805-22806). The gone case is `ms1@2 --destroyed ms1@1
  --destroyed signer@1 --held @0`. Without the clause, that run prints
  "With C as well (from their holders or the estate)" for a seed that no
  longer exists. Minor (fail closed: the advice cannot be followed, and
  nothing is made).

**Merged text.**

(a) Replace L23248-23251 (the **When** bullet) with:

> - **When.** <!-- J3-OPEN: Q2 --> (J3-OPEN Q2, option C′; review r1
>   N1.) AT47 prints whenever <R> is not empty. AT48's lines (below)
>   follow it, and print whether or not <R> is empty (a seed that only a
>   retired card carries leaves <R> empty).

(b) Replace L23384-23415 (from "**AT48, a compromised shape the runner
cannot sweep now**" through "…`getblockchaininfo` when you run it\".")
with:

> **AT48, a compromised shape the runner cannot sweep in full now**
> (owner, walk J-A8; review r1 N1; review r8 M-3, its AT48 half; J3-OPEN
> Q2, option C′; J3-OPEN Q3, option D). For each compromised shape, in
> the sweep order, on which the seats in `--held` (the runner's seats,
> <U>; `@<h>` counted as J3-OPEN Q1's option B says) have no opening that
> is now (*What it computes*), one line:
> - when <U>'s opening on the shape is now to old deposits: "you can
>   sweep every deposit to <shape> older than <n> blocks now with the
>   seeds you hold, by its <path> path, and each younger deposit once it
>   is <n> blocks old: sweep with `mr member <c's strings> --network <net>
>   --shape <k> --epoch E --slot S --for-spend --height H --time T --seeds
>   THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`." (a time
>   lock: "older than <d> days" and "once it is <d> days old");
> - otherwise: "you cannot sweep <shape> now with the seeds you hold.",
>   followed, when <U> has an opening on the shape, by " Its <path> path
>   opens to you <opening>; then sweep it with `mr member <c's strings>
>   --network <net> --shape <k> --epoch E --slot S --for-spend --height H
>   --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain
>   cards>`.";
>
> then, on either form, when a path of the shape whose opening is now
> could be signed by <U> together with seats not in <U>, not in `T_c` and
> not gone (*Carriers*): " With <letters> as well (from their holders or
> the estate), you can sweep all of it now by its <path> path." ("sweep
> it now" on the second form). Or, on the second form when neither clause
> printed: " No path of it opens to the seeds you hold: tell the holders
> of its seats.".
>
> <path> is that path's keys in summary words. <opening> is as AT38's,
> and here always has an absolute part. <c's strings> are the strings of
> the card that holds the shape, bare. `--shape <k>` prints only on a
> card with two or more shapes. <chain cards> is `--card <strings>` for
> each other card this run was given, in the order given. <letters> are
> the fewest such seats that, with <U>, sign a path whose opening is now,
> as `member --for-spend`'s shortfall text gives them: one set's letters
> joined as a list, several alternatives joined by " or " (§7 `member`).
>
> After the first line that printed the `mr member` command, one line:
> "E and S: the epoch and slot of a member that holds funds (`mr export`
> with every card of this set finds them); THEIR_SEEDS your seeds, each
> its words or its ms1 plate in one quoted value (for the hot seat: its
> parent's, or the hot child's own ms1 plate); KIT_PLATES an mk1 plate
> (one quoted value each) for every seat whose seed is not in
> THEIR_SEEDS: your kit holds one for each seat whose seed your role
> does not list, and for a seat whose seed you no longer hold, any kit
> whose role does not list its letter holds one; leave `--keys` out when
> THEIR_SEEDS fill every seat; KIT_SEAT_CHECKS the `--seat-check`
> arguments this kit's notes give, each with its flag; H and T the
> tip's `blocks` and `mediantime` from your node's `bitcoin-cli
> getblockchaininfo` when you run it". The label line AT48's design text
> ends with is AT45, printed at step 9.

(c) TRACE:
- `fj3_at48_text` (HN, `hot --held @1`) becomes "you can sweep every
  deposit to shape 1 older than 52560 blocks now with the seeds you
  hold, by its D path, and each younger deposit once it is 52560 blocks
  old: sweep with `mr member <HN's strings> --network testnet --shape 1
  --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS
  --keys KIT_PLATES KIT_SEAT_CHECKS`. With B as well (from their holders
  or the estate), you can sweep all of it now by its B path.", then the
  gloss line.
- New rows:
  - `fj3_at48_r_empty`: an old seed given positionally on a retired card
    prints AT48 and no AT47.
  - `fj3_at48_not_gone`: N, `ms1@2 --destroyed ms1@1 --destroyed
    signer@1 --held @0` prints "you cannot sweep shape 0 now with the
    seeds you hold. No path of it opens to the seeds you hold: tell the
    holders of its seats.", and the line contains no letter C.
  - `fj3_at48_member_no_plates` (run what you print): C2's form exits 0
    and C9's form exits 0.

---

## 3. Q3: AGREE on D; the merged text is Opus's

Both sides pick D: an EMERGENCY lead, scoped to deposits older than the
lock, because `mr` cannot see deposit ages. Neither variant gives a
wrong emergency verdict. The rest is wording, except one point.

- **Sweep-order tie.** Fable's TRACE text says "The sweep order for that
  run lists shape 1 among the open-now shapes, after any shape open with
  no lock". Its spec text has no sentence that produces this. Its tie is
  path-level ("ties among paths of wait 0"). The sweep order's tie
  (L23068) stays "the card's order, then the shape number". So on a card
  whose relative shape has the lower number, a literal build lists that
  shape first and fails Fable's own row. The implementer has to choose,
  which breaks the Sonnet-proof rule. Opus's (b) writes the tie. Minor
  as a result, but it would stop the build.
- **Scope of "now".** Fable limits it to step 4 ("In this step a path is
  open now …"). That is why its AT48 lead stays false (§2, fix 1).
  Opus defines "now to old deposits" once, in *What it computes*, and
  the verdict, the sweep order and AT48 all read it.
- **Qualifier wording (TEXT-ONLY).** Opus: "can spend every deposit to
  shape 1 older than 52560 blocks now without anyone else". Fable: "can
  spend shape 1 now, from every deposit older than 52560 blocks, without
  anyone else". Both are true. Opus's wording is kept because it is the
  same phrase AT48's first form uses, so the verdict and the runner's
  line say one thing in one wording. Brian may take either.
- **Adopted from Fable.** The openings' forms (L23049-23060) stay as
  written. AT43 and AT48 keep "<n> blocks after each deposit" as exact
  advice.

**Merged text.**

(a) Replace L23060-23065 (from "A path's **wait** is" to "the lower
slot, then the path's order in `member_key_sets`);") with:

> A path's **wait** is, in blocks from the tip, its absolute part's
> (height − tip height, or (time − tip time) / 600 rounded up), 0 when
> every absolute lock is reached at the tip. A relative part adds nothing
> (J3-OPEN Q3, option D): a relative lock counts from each deposit's
> confirmation (§7a step (1)), so a deposit older than it has already
> waited it out, and the verdict, the sweep order and AT48 take that
> oldest deposit's case. A path with wait 0 is open **now** when it has
> no relative lock, and **now to old deposits** when it has one: open to
> every deposit older than <n> blocks (a time lock: <d> days, `v · 512 s`
> rounded down to days, as the openings round). A seat set's **opening on
> a shape** is the opening of the path it signs with the least wait
> (ties: a path with no relative lock first, then the lower slot, then
> the path's order in `member_key_sets`);

(b) L23068: "(ties: the card's order, then the shape number)" becomes
"(ties: a shape on which `T_c`'s opening is now before one on which it is
now to old deposits, then the card's order, then the shape number)".

(c) Replace L23098-23112 (the AT38 bullet) with:

> - When `T_c` has an opening of wait 0 on some compromised shape of some
>   card (**AT38**; J3-OPEN Q3, option D): for the first such shape in
>   the sweep order, "EMERGENCY. Whoever holds <what> can spend <spend>
>   now without anyone else: <letters> together meet its threshold.
>   Sweep <shape> first.", one letter "<L> alone meets its threshold" in
>   place of "<letters> together meet its threshold"; for each further
>   shape on which `T_c`'s opening has wait 0, in the sweep order,
>   "Whoever holds <what> can also spend <spend> now: <letters> together
>   meet its threshold." (or "<L> alone …"); then, for each other
>   compromised shape on which `T_c` has an opening, in the sweep order:
>   "<Shape> opens to them <opening>." (<Shape> is <shape> with a capital
>   S; <opening> the opening above, here always with an absolute part:
>   "at height <h>" or "at height <h>, and <n> blocks after each
>   deposit", or their time-axis forms). <spend> is <shape> when `T_c`'s
>   opening on it is now, and "every deposit to <shape> older than <n>
>   blocks" (a time lock: "older than <d> days") when it is now to old
>   deposits. <letters> are the letters (the seat map's; the hot seat's
>   child letter) of the smallest minimal signing set within `T_c` of
>   that path (ties: the lowest seat numbers), joined as a list.

(d) In AT39 (L23116), "<until> that opening's until form" becomes
"<until> that opening's until form (here always with an absolute part:
"height <h>" or "height <h>, and <n> blocks after each deposit", or their
time-axis forms)". Delete L23119-23124 (the "**Old deposits**" bullet).

(e) Add D to L10146-10149 and L23745-23749 as the written option:
"**D (written)**, the oldest deposit's case: a relative lock counts as
waited out, and AT38 reads "can spend every deposit to <shape> older
than <n> blocks now"".
- `fj3_verdict_relative_clause` (N, `@1 --held @0`) becomes "EMERGENCY.
  Whoever holds seed C can spend every deposit to shape 1 older than
  52560 blocks now without anyone else: C alone meets its threshold.
  Sweep shape 1 first."
- `fj3_verdict_at38_two_items` keeps shape 0's line, then "Whoever holds
  the ms1 plate of F or the signer holding C can also spend every
  deposit to shape 1 older than 52560 blocks now: C alone meets its
  threshold.", with no "opens to them" line, and "sweep order: shape 0
  and shape 1".
- New row `fj3_verdict_relative_before_absolute`: two shapes on the
  stolen seed, one `after(<tip + 1000>)` and one `older(52560)`. The
  sweep order puts the `older()` shape first, and AT38 prints, not AT39.

---

## 4. Q4 carriers: HOLD on C(1) and the AT50 order, CONCEDE the re-run mechanism

**Critique of Fable (C: the author's default plus a re-run line).**

- **User moment (RN).** Alice is the creator, with the root plate in her
  kit in place of B's ms1 plate. Bob is the heir (`heir:D`); his kit
  holds D's own ms1 plate and an mk1 plate of B. Alice dies in a fire
  with the root plate and her signer. Bob runs `--destroyed root
  --destroyed signer@0 --root-letters B,D --held @1`.
- **What Fable's text prints.** First AT43's "no seat is left without a
  plate or signer: every shape spends as before". That is false: B has
  no carrier. Then Fable's line: "seat @0 (letter B): counted as still
  on its holder's own ms1 plate (an heir's kit holds one); if its holder
  has none, run again with `--destroyed ms1@0`". Bob *is* the heir, and
  his kit *does* hold an own ms1 plate (D's), so "(an heir's kit holds
  one)" invites the wrong conclusion. The line never says that the
  creator's kit holds none, which is the one fact that decides the case.
- **What follows.** AT50's root form "B now exists only on its holder's
  signer and plate: tell them" also prints, because it is checked before
  the signer-gone form while the signer is listed as destroyed. If Bob
  does not re-run, <R> is empty, so no successor command prints, and new
  deposits keep going to a shape that needs a seed nobody has.
- **Grade.** Important, the same as Fable's own grade: a wrong verdict
  printed first, with the recovery resting on a fact the line misstates.
- **Two signers of one seed.** Fable does not cover this case. Alice's B
  is on two signers. One burns with B's plate. She runs `--destroyed
  signer@0 --destroyed ms1@0 --held @0`, still holding the second
  signer. The rule reads one destroyed signer as every signer, so B is
  gone. On a one-seat shape (S1P) AT43 prints "never spendable again:
  its funds are lost" to a holder whose signer works. A holder told that
  may never try to sweep. Important. C(1) fixes it with one clause.
- **Concede.** Fable's mechanism is the better design: keep the default
  and print a re-run that names `--destroyed ms1@<i>`. After the re-run,
  <R>, AT43 and AT47 are all unconditional and correct. Opus's
  conditional AT43 forms left <R> and AT47 undecided in the uncertain
  case, which is not Sonnet-proof.
- **Merged.** Fable's re-run, worded with the discriminator (only a
  non-creator kit can hold the plate), printed *before* AT43's forms, and
  with the false headline qualified. Opus's C(1) and the AT50 order are
  kept. AT50's signer-gone <source> also had a latent wrong pointer:
  "<L>'s ms1 plate" for a creator's root-made seed whose root plate is
  intact, where no own plate exists and the right source is the root
  plate. It is fixed here because the text is the same.

**Merged text.**

(a) Replace L23032-23042 (*Carriers*) with:

> - **Carriers** (for `--destroyed`; walk J-E9, J-E11; J3-OPEN Q4,
>   option C). A seed's **plates** are: for a root-made seed, the root
>   plate, and also its own ms1 plate when an `ms1@` item names it or
>   when no seat it fills, other than the hot seat, is in `--held` (a kit
>   other than the creator's whose role lists a root-made letter holds
>   that seed's own ms1 plate, §7 `create` *Root mode: kits*; the
>   creator's kit holds the root plate in its place); for any other seed,
>   its ms1 plate. A seed has **no plate left** when every plate of it is
>   named with `--destroyed` (`root` for the root plate, `ms1@<i>` or
>   `ms1@<L>` for its ms1 plate), and **no carrier left** when, besides,
>   a `signer@` item naming it is given with `--destroyed` and no seat it
>   fills, other than the hot seat, is in `--held` (a seed the runner
>   holds now has a carrier: one destroyed signer is never read as every
>   signer of it). A seat whose seed has no carrier left is **gone**; the
>   hot seat is gone when its parent seed has no carrier left and `hot`
>   is given with `--destroyed`. A root-made seed's own ms1 plate is
>   **assumed** when it is counted only because no seat it fills is in
>   `--held` (no `ms1@` item names it) and `root` is given with
>   `--destroyed`: it exists only when a kit other than the creator's
>   lists the letter, which `mr` cannot see.

(b) In AT43 (step 5, L23125), put this before "for each shape of each
card given that uses a gone seat":

> First, for each seed whose own ms1 plate is assumed (*Carriers*) and
> that a `signer@` item given with `--destroyed` names, in the order of
> the lowest seat it fills on the positional card: "seed <L> (seat
> @<i>): counted as still on its own ms1 plate, which exists only if a
> kit other than the creator's lists <L> in its role (the creator's kit
> holds the root plate in its place; each kit's notes list its role): if
> none does, <L> is gone: run again adding `--destroyed ms1@<i>`". This
> line prints whether or not a seat is gone.

In the same step (L23145-23146), "no seat is left without a plate or
signer: every shape spends as before" reads, when that line printed, "no
seat is left without a plate or signer, counting the own ms1 plates
above: every shape spends as before".

(c) Replace L23225-23238 (AT50's last four forms) with:

> - its seed has no plate left, a seat it fills, other than the hot
>   seat, in `--held` (review r1 M5): "<L> now exists only on your
>   signer, unless you hold its own ms1 plate: if you do not, engrave a
>   plate now";
> - its seed has no plate left, no seat it fills, other than the hot
>   seat, in `--held`: "<L> now exists only on its holder's signer: tell
>   them to engrave a plate now";
> - its `signer@` carrier given with `--destroyed`, a plate left: "<L>'s
>   signer is gone: restore a new signer from <source>". <source> is, for
>   a root-made seed whose root plate is not given with `--destroyed`,
>   "the root plate on the offline computer (see `mr procedure
>   restoring-from-the-root-plate`), or its own ms1 plate where a kit
>   other than the creator's holds one"; for a root-made seed whose root
>   plate is given with `--destroyed`, "its own ms1 plate, if a kit holds
>   one (the line before AT43)"; and else "<L>'s ms1 plate";
> - a root-made seed whose root plate is given with `--destroyed` and
>   whose own ms1 plate is assumed (*Carriers*): "<L> now exists only on
>   its holder's signer, and on its own ms1 plate if a kit other than the
>   creator's lists <L> in its role: if none does, tell its holder to
>   engrave a plate now".

(d) TRACE, new rows:
- `fj3_carriers_assumed_plate`: RN, `--destroyed root --destroyed
  signer@0 --root-letters B,D --held @1`. Prints "seed B (seat @0):
  counted as still on its own ms1 plate, …: run again adding `--destroyed
  ms1@0`" before "no seat is left without a plate or signer, counting
  the own ms1 plates above: every shape spends as before". The re-run
  adding `--destroyed ms1@0` prints AT43 with @0 gone and AT47 replacing
  @0.
- `fj3_carriers_held_signer`: S1P, `--destroyed signer@0 --destroyed
  ms1@0 --held @0`. Prints no "never spendable again" and no AT47, and
  AT50 prints "B now exists only on your signer, unless you hold its own
  ms1 plate: if you do not, engrave a plate now".

---

## 5. Opus Q5, `--held @0 @2`: HOLD (Important)

**Critique.** Fable did not raise this. Its §4 notes only that `--held`
is not clap-required, which bears on AT33 and not on parsing.

- **User moment.** Alice has just typed `--keys "@0=…" "@2=…"`. `member`
  takes several values per flag, and check C5 shows clap giving `--keys`
  every value up to the next flag. She then runs `mr lost-or-stolen <N>
  ms1@2 --held @0 @1 --network testnet --height H --time T`.
- **What `mr` does.** `--held` takes one value (L22847). clap routes
  `@1` to the positionals: check C6 shows the same routing on `member`'s
  single-value `--epoch`. `@1` is a valid ITEM, so seed C becomes
  compromised.
- **What she reads.** "EMERGENCY. Whoever holds the ms1 plate of F or
  seed C can spend shape 0 now without anyone else: C and F together meet
  its threshold." That is false: the thief has only F, and shape 0 is 2
  of 3. AT41 then says "replacing seats @1 and @2", and AT47's command
  replaces Bob's safe seat. That is a wrong verdict and a wrong seat
  binding on the successor, from one slip. The misread does show in
  <what>, but the line that shows it is also the one telling her to act
  now.

**Merged text.**

(a) L22847: "`--held` takes one value." becomes "`--held` takes one or
more values, up to the next flag (J3-OPEN Q5, option B): each is `none`
or a list of seats, and the lists are merged, so `--held @0 @2` reads as
`--held @0,@2`. `--held` given twice is the argument parser's refusal
(usage, exit 2)." Check C10 shows clap's text for a repeated single-set
flag: "error: the argument '--epoch <E>' cannot be used multiple times".

(b) Step 2 (L22961-22963): replace "a `--held` value that is neither
`none` nor a list of `@<i>`: "`--held <value>`: give the seats whose
seeds you hold, as `--held @0,@2`, or `--held none`"" with the text
below, and move it to the **start** of step 2. Otherwise the step's
earlier checks pre-empt it: with `--held @0 ms1@2` the ITEM list is
empty, and "name what is lost, stolen, compromised or destroyed …"
would print instead.

> first in this step, a `--held` value that is neither `none` nor a list
> of `@<i>`: "`--held <value>`: give the seats whose seeds you hold, as
> `--held @0,@2`, or `--held none`; `--held` reads every value up to the
> next flag, so give the card's strings and the items before it", <value>
> the first such value (one whose first three characters are `mr1` is
> printed as "mr1…"); `none` with another `--held` value: "`--held none`
> names no seat: give it alone, or only the seats you hold";

(c) Add the option list to L10139-10149 and to the J3-OPEN block (Q5: A,
one value; **B (written)**, values up to the next flag, merged; C,
refuse an `@<i>` positional that follows `--held`'s value by its argv
index). Add TRACE rows:
- `fj3_held_values` (N, `ms1@2 --held @0 @1`): "you hold seats @0 and
  @1", and <what> is "the ms1 plate of F" only.
- `fj3_held_takes_item` (N, `--held @0 ms1@2`): exit 2 with the `--held
  ms1@2` text, and no "name what is lost" line.

---

## 6. Fable Q5 (renumber Q6), `hot` on an addendum without its base: CONCEDE

**Fable is right.** The AT79 remedy "name the signer by the seat whose
seed it held, as `signer@<i>`" leads Dan to `signer@<p>` of the hot
parent. That gives an EMERGENCY on every shape the parent sits in, and
an AT47 that replaces a safe parent: a wrong seat binding from a refusal
followed literally. Under the advice lens that is Important, even though
it needs two conditions.

**Refinements to Fable's text.**
- The text "`hot`: … name the phone `hot` again" is wrong for a letter
  ITEM (`@E` is not the phone). Use `<item>` and "run again".
- Only a letter that **no seat of the addendum has** can be the missing
  hot parent. A cold seat's letter keeps AT86's cold form, which is right
  as it stands.
- The AT79 and AT86 conditions must exclude this case, or they pre-empt
  it. The new bullet goes first.

**Merged text.**

(a) L22888-22889: "(else it has no hot seat)" becomes "(else `hot` and a
letter ITEM naming no seat of it are refused at step 7; J3-OPEN Q6)".

(b) Step 7: insert, before the AT79 bullet (L22986):

> - `hot` (plain or with `--destroyed`), or a letter ITEM whose letter no
>   seat of the positional card has, when the positional card is an
>   addendum and its live base card is not among the cards given (J3-OPEN
>   Q6, option B): "`<item>`: card <d> is an addendum and carries no hot
>   entry (its live base card's bundle list holds it): give that card
>   with `--card` and run again", <d> the positional card's digest;

In AT79 (L22986), "on a card with no hot seat (**AT79**)" becomes "on a
card with no hot seat, other than the addendum case above (**AT79**)". In
AT86's first form (L22995-22996), "a letter no seat of the positional
card has and that is not the hot parent's" becomes the same with ",
other than the addendum case above" appended.

(c) Add a TRACE row `fj3_addendum_hot_needs_base`: an addendum of HN
given alone with `hot --held @1` exits 1 with that text. The same run
with HN as `--card` prints AT40.

---

## 7. Machine checks

Build: `cargo build --locked -p mr-cli` gave "Finished", and
`target/debug/mr --version` gave `mr 0.1.0-dev (c5a71dda)`.

Fixtures were regenerated with the verifier's `zz_dump` test (copy repo
`/scratch/code/shibboleth/mr-check-scratch`). Their seeds are
`root_fixtures::own_seed(letter, seat, "")`: N′ seats B=`own_seed('B',0)`,
C=`own_seed('C',1)` and F=`own_seed('F',2)`, digest `dfff4792e30fd574`;
HS′ E=`own_seed('E',99)`. These are the labels Opus's N′ digest lacked.
Plates were minted with `mk encode`, as the verifier minted them. The
script was `checks.sh` in my scratchpad. In the commands below, card and
plate strings are elided as `mr1…`/`mk1…` and seed words as `<B>` etc.

- **C1a, HS′ `create` as Opus printed it**: `mr create --shapes <HS
  shapes> --network testnet --height 1000000 --time 1900000000 --keys
  "@0=[8d8cd58a/…]tpub…" "@1=[2b8e2efe/…]tpub…" --role
  alice=creator:B,E --seat-map B,D,hot --no-other-cards-on-these-paths
  --hot-child E:24 --hot @2 --first-hot-child E --seeds "<E>"` (stdin
  "Alice's phone") gave exit 1: "mr: no kit holds seed D: add it to the
  role that keeps it, as `--role NAME=heir:D` …".
- **C1b, HS′ fixed** (the fixture to cite from now on): the same command
  with `--role bob=heir:D` added after `--role alice=creator:B,E` gave
  exit 0, "card digest: 1cffab4c7827c587". Every required input is
  given: `--keys` for @0 and @1, both roles, `--seeds` E, and the
  device-name prompt on stdin.
- **C2, AT48 command with `--keys` left out**: `mr member mr1… mr1…
  --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --height
  1000000 --time 1900000000 --seeds "<B>" "<C>" "<F>"` gave exit 0, "path
  @0: your seeds sign it; open now" and "path @1: your seeds sign it;
  opens 328 days after each UTXO confirms".
- **C3, the same with an empty KIT_PLATES** (`… --keys`): exit 2,
  "error: a value is required for '--keys <mk1…|records>...' but none was
  supplied".
- **C4, Bob's case** (`--seeds "<C>" --keys "@0=mk1…" "@2=mk1…"`): exit 0,
  "path @1: your seeds sign it; opens 328 days after each UTXO confirms".
- **C5, a variadic flag takes the next value**: C4 plus a trailing `@1`
  gave exit 2, "mr: `--keys` value 3: a binding is `@i=KEY`".
- **C6, a single-value flag leaves it to the positionals**: `… --epoch 0
  @2 --slot 0 …` gave exit 2, "error: a card argument is not an mr1
  string (not echoed); …".
- **C7, the shortfall text**: shape 0, `--seeds "<B>" --keys "@1=mk1…"
  "@2=mk1…"` gave exit 0, "path 2 of @0, @1, @2: your seeds give 1 of
  the 2 signatures it needs; the rest: @1 or @2; open now".
- **C8, a kit-listed seed lost with its carriers**: `--seeds "<C>" "<F>"`
  with no `--keys` gave exit 1, "mr: seat @0, letter B: no seed and no
  plate given: give seat @0's seed with `--seeds` or its mk1 plate with
  `--keys`; kits that do not hold seat @0's seed hold its mk1 plate; …".
- **C9, the same plus another kit's plate** (`--keys "@0=mk1…"`): exit
  0, "path @1: your seeds sign it; opens 328 days after each UTXO
  confirms".
- **C10, a single-set flag twice** (`--epoch 0 --epoch 0`): exit 2,
  "error: the argument '--epoch <E>' cannot be used multiple times".
- **C11, `--seat-check` without `--keys`** (`--seeds "<B>" "<C>" "<F>"
  --seat-check "@0=sc:ece9…bf65"`): exit 0. So the merged gloss may keep
  KIT_SEAT_CHECKS when `--keys` is left out.

**Not machine-checkable.** The J3 verb is unbuilt, so these were not
run:
- `--held` with several values, and the step-2 order;
- the Q6 refusal and `--card` on `lost-or-stolen`;
- Q4's re-run with `--destroyed ms1@<i>`.

Their clap behaviour is shown by proxy: C5 (variadic), C6 (single
value) and C10 (repeated flag). The re-run uses only flags and ITEMs
that §5f already defines (`--destroyed` with one ITEM per flag; `ms1@<i>`
in the ITEM table).

author: Opus, high
