# Fold J3: J3-OPEN consensus, step 3, final text (Opus, high)

Worktree `mr-fold-j3`, branch `spec/fold-j3`, head `a2acd0c4`. SPEC and TRACE are unchanged since `c5a71dda` (`git diff --stat c5a71dda a2acd0c4` lists only the four consensus reports), so every line number below is at `a2acd0c4` and at `c5a71dda` alike. Binary: `cargo build --locked -p mr-cli` in the worktree, "Finished"; `target/debug/mr --version` gives `mr 0.1.0-dev (a2acd0c4)`. Inputs: OP = `fold-j3-consensus-positions-opus.md`, FP = `fold-j3-consensus-positions-fable.md`, OC and FC = the step-1 critiques (Opus's, Fable's). The settled points are not reopened. Nothing was edited but this file.

**How to read an edit.** Each SPEC edit names its range at `a2acd0c4`, quotes the current text verbatim (copied from the file by script, not by hand), and gives the new text. Each TRACE edit gives the modified row old and new, or the new rows and the row they follow. A row's Line column is the current line of the paragraph it cites; TRACE's line numbers are not checked.

**Machine-checked before review** (so review need not redo it):
- Every SPEC range's first and last line, and every TRACE substitution, was asserted against the files at `a2acd0c4` by script. All 21 SPEC edits and 22 TRACE edits applied to scratch copies (in this session's scratchpad, not the repo; the fold author applies the text below).
- `python3 scripts/trace-quote-check.py --spec <applied SPEC> --trace <applied TRACE>`: "4028 rows with a Quote column: 3407 quote spec text, 621 cite none; 197 rows with a quote the spec does not hold (199 pieces: 0 new, 199 allowlisted); 0 stale allowlist entries; 0 unparsed". The baseline at `a2acd0c4` is 4012 rows and the same 199 allowlisted pieces. So the 16 new rows and every changed quote resolve, and no existing row's quote is stranded by the new text: the fold needs no allowlist entry.
- Every printed command these items add was run, or is marked not machine-checkable with the reason (checks K1-K11 and F1-F3, end of file).

**Counts.** 9 items; **9 BEYOND** (choices beyond both step-2 reports, for Brian; list at the end); 1 new Important finding (item 9, B6). Every new or changed TRACE row carries its J3-OPEN gate.

| # | item | call | source |
|---|---|---|---|
| 1 | Q1: `@<h>` in `--held`, the *Carriers* clause, the AT33 gloss | AGREED | OC L44-65 |
| 2 | Q2: AT47's When bullet and AT48 (option C′, with the "not gone" clause) | AGREED (c1 and c2 closed as OP holds them, Fable conceding c1) | OC L120-202; OP c1, c2 |
| 3 | Q3: the oldest deposit's case (option D), the AT39 note, the joiner | AGREED | OC L235-300; OP n2, n3, c3 |
| 4 | Q4: carriers after `--destroyed` (option D), with the c5 word fix | AGREED on D (OP CONCEDE, FP HOLD of D); c5 FIXED | FP L102-188; OP c5 |
| 5 | Q5: `--held` reads one or more values; the `none` rule; the `mr1…` echo rule | AGREED | OC L450-482; FC L433-453; OP c4, c7, c8, c10 |
| 6 | `--held` given twice: MERGE | DECIDED (the crossed step-2 point) | OP c6 over FP (c2), by the advice lens |
| 7 | Q6: an item on an addendum given without its base card | AGREED (OP's wider step-7 refusal), with B2 and B3 | OP L36-131; FP §3 |
| 8 | The status entry, the build impact lines, the marker block and §7's entry | CONSEQUENTIAL (no new choice but B8) | all four |
| 9 | `fj3_at48_member_runs` passes records where `member --for-spend` takes mk1 plates | FINDING, Important (B6) | this step |

---

## 1. Q1: `@<h>` in `--held`, the *Carriers* clause, the AT33 gloss

**Call: AGREED.** Source: OC L44-65 (Opus's sentence and Fable's AT33 gloss, both sides: OP table row Q1, FP table row Q1). The *Carriers* half ("other than the hot seat") is written in item 4's *Carriers* text, as both step-2 reports place it.

**SPEC L22893-L22901.** One edit carries Q1's sentence (OC L47-54) and Q5's one-list sentence (FC L437-438, widened to the repeated flag by item 6). Replaces:

~~~~
- **`--held`** (walk J-A8): the seats whose seed the runner holds now,
  as a plate or on a signer of theirs: `@<i>,@<j>…` (card seats of the
  positional card, comma-separated, each `@` and a decimal number;
  a seat given twice counts once) or `none`. It names no secret: no
  seed or key is given to this verb. <!-- J3-OPEN: Q1 --> The hot seat
  `@<h>` may be named: it means the runner holds the hot child's seed
  (the hot device, the child's own ms1 plate, or its parent seed); its
  parent's seat in `--held` counts as holding `@<h>` too (J3-OPEN Q1,
  option B, review r4 M-7).
~~~~

with:

~~~~
- **`--held`** (walk J-A8): the seats whose seed the runner holds now,
  as a plate or on a signer of theirs: `@<i>,@<j>…` (card seats of the
  positional card, comma-separated, each `@` and a decimal number;
  a seat given twice counts once) or `none`. Several values, and
  several `--held` flags, are one list (`--held @0,@2`, `--held @0 @2`
  and `--held @0 --held @2` are the same); `none` goes alone (step 2;
  J3-OPEN Q5). It names no secret: no
  seed or key is given to this verb. <!-- J3-OPEN: Q1 --> The hot seat
  `@<h>` may be named: it means the runner holds the hot child's seed
  (the hot device, the child's own ms1 plate, or its parent seed); its
  parent's seat in `--held` counts as holding `@<h>` too (J3-OPEN Q1,
  option B, review r4 M-7). `@<h>` in `--held` speaks for the hot seat
  only: it does not count as holding its parent's seat or seed (a kit
  whose role lists `hot` holds the child's own plate and never the
  parent, §5c *Kits by role*), and *Carriers* and AT50 never read it as
  a seat the parent's seed fills.
~~~~

**SPEC L22970-L22971.** AT33 gloss (OC L62-65; FC L67-69). Replaces:

~~~~
   the positional card, ascending, as "@<i> letter <L>" (the hot seat as
   "@<h> hot"), joined as a list.
~~~~

with:

~~~~
   the positional card, ascending, as "@<i> letter <L>" (the hot seat as
   "@<h> hot (its device, its own ms1 plate, or its parent seed)"),
   joined as a list.
~~~~

**TRACE row `fj3_refuse_at33`.** CONSEQ of the AT33 gloss. Old:

~~~~
| §5f | L22967 | "say which seats' seeds you hold now, as a plate or on a signer of yours" | (AT33) N, `ms1@2` without `--held`: exit 2, "mr: say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter C and @2 letter F), or `--held none`"; HN: the list "@0 letter B, @1 letter D and @2 hot"; the AT33 run with `--held @0` added: exit 0 | P | FJ3 | fj3_refuse_at33 | |
~~~~

New:

~~~~
| §5f | L22967 | "say which seats' seeds you hold now, as a plate or on a signer of yours" | (AT33) N, `ms1@2` without `--held`: exit 2, "mr: say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter C and @2 letter F), or `--held none`"; HN: the list "@0 letter B, @1 letter D and @2 hot (its device, its own ms1 plate, or its parent seed)"; the AT33 run with `--held @0` added: exit 0 | P | FJ3 | fj3_refuse_at33 | J3-OPEN Q1 |
~~~~

**TRACE: new rows after `fj3_held_hot_seat`.** BEYOND B9 (a row for OC's Q1 sentence; FC L37-50's moment).

~~~~
| §5f | L22901 | "`@<h>` in `--held` speaks for the hot seat only" | (Q1 option B, Q4 option D) HN, `--destroyed root --root-letters B,D --held @2`: exit 0; "no seat is left without a plate or signer: every shape spends as before"; AT50's line for seat @0 is "B now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists B does): tell them to engrave a plate now if not"; stdout holds no line "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now" | O | FJ3 | fj3_held_hot_seat_not_parent | J3-OPEN Q1, J3-OPEN Q4 |
~~~~

Run what you print: Q1 prints no new command; AT33's `--held @<i>,@<j>` template is unchanged. Every `lost-or-stolen` row here: verb not built, not machine-checkable (check K11).

---

## 2. Q2: AT47's When bullet and AT48 (option C′, with the "not gone" clause)

**Call: AGREED (c1 and c2 closed as OP holds them, Fable conceding c1).** Source: OC L120-202: the When bullet (L122-127), AT48 (L133-183), TRACE (L185-202). Opus c1 (KIT_PLATES) is OC L176-179, conceded in FP (c1). Opus c2 ("not gone" in the trigger, OC L153-159) defines the output FP's trigger left open: N, `ms1@2 --destroyed ms1@1 --destroyed signer@1 --held @0` prints " No path of it opens to the seeds you hold: tell the holders of its seats." (row `fj3_at48_not_gone`). Row names follow the source text (FP (c5)): `fj3_at48_r_empty`, `fj3_at48_not_gone`, `fj3_at48_member_no_plates`.

**SPEC L23248-L23251.** OC L122-127. Replaces:

~~~~
- **When.** <!-- J3-OPEN: Q2 --> (J3-OPEN Q2, option C; review r1 N1.)
  AT47 prints whenever <R> is not empty; then, for each compromised
  shape the seats in `--held` cannot sign by a path open now, AT48's
  lines (below). AT47 and AT48 never print when <R> is empty.
~~~~

with:

~~~~
- **When.** <!-- J3-OPEN: Q2 --> (J3-OPEN Q2, option C′; review r1
  N1.) AT47 prints whenever <R> is not empty. AT48's lines (below)
  follow it, and print whether or not <R> is empty (a seed that only a
  retired card carries leaves <R> empty).
~~~~

**SPEC L23384-L23415.** OC L133-183 verbatim (its trigger carries "and not gone", Opus c2; its gloss carries Opus c1's KIT_PLATES, conceded by Fable (c1)). Replaces:

~~~~
**AT48, a compromised shape the runner cannot sweep now** (owner, walk
J-A8; review r1 N1; review r8 M-3, its AT48 half; J3-OPEN Q2, option C).
For each compromised shape, in the sweep order, that the seats in
`--held` (the runner's seats, <U>; `@<h>` counted as J3-OPEN Q1's option
B says) sign by no path open now, one line: "you cannot sweep <shape>
now with the seeds you hold." followed by, each when it holds:
- when <U> has an opening on the shape: " Its <path> path opens to you
  <opening>; then sweep it with `mr member <c's strings> --network <net>
  --shape <k> --epoch E --slot S --for-spend --height H --time T --seeds
  THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`."
  (<path> that path's keys in summary words, <opening> as AT38's; <c's
  strings> the strings of the card that holds the shape, bare; `--shape
  <k>` only on a card with two or more shapes; <chain cards> `--card
  <strings>` for each other card this run was given, in the order given);
- when a path of the shape is open now and the seats outside `T_c` and
  <U> could complete it: " With <letters> as well (from their holders or
  the estate), you can sweep it now by its <path> path." (<letters> the
  fewest seats not in <U> and not in `T_c` that, with <U>, sign a path
  open now, as `member --for-spend`'s shortfall text gives them: one
  set's letters joined as a list, several alternatives joined by " or ";
  §7 `member`);
- when neither holds: " No path of it opens to the seeds you hold: tell
  the holders of its seats.".
After the first line that printed the `mr member` command, one line:
"E and S: the epoch and slot of a member that holds funds (`mr export`
with every card of this set finds them); THEIR_SEEDS your seeds,
each its words or its ms1 plate in one quoted value; KIT_PLATES this
kit's mk1 plates (one quoted value each) and KIT_SEAT_CHECKS the
`--seat-check` arguments this kit's notes give, each with its flag; H and
T the tip's `blocks` and `mediantime` from your node's `bitcoin-cli
getblockchaininfo` when you run it". The label line AT48's design text
ends with is AT45, printed at step 9.
~~~~

with:

~~~~
**AT48, a compromised shape the runner cannot sweep in full now**
(owner, walk J-A8; review r1 N1; review r8 M-3, its AT48 half; J3-OPEN
Q2, option C′; J3-OPEN Q3, option D). For each compromised shape, in
the sweep order, on which the seats in `--held` (the runner's seats,
<U>; `@<h>` counted as J3-OPEN Q1's option B says) have no opening that
is now (*What it computes*), one line:
- when <U>'s opening on the shape is now to old deposits: "you can
  sweep every deposit to <shape> older than <n> blocks now with the
  seeds you hold, by its <path> path, and each younger deposit once it
  is <n> blocks old: sweep with `mr member <c's strings> --network <net>
  --shape <k> --epoch E --slot S --for-spend --height H --time T --seeds
  THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain cards>`." (a time
  lock: "older than <d> days" and "once it is <d> days old");
- otherwise: "you cannot sweep <shape> now with the seeds you hold.",
  followed, when <U> has an opening on the shape, by " Its <path> path
  opens to you <opening>; then sweep it with `mr member <c's strings>
  --network <net> --shape <k> --epoch E --slot S --for-spend --height H
  --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS <chain
  cards>`.";

then, on either form, when a path of the shape whose opening is now
could be signed by <U> together with seats not in <U>, not in `T_c` and
not gone (*Carriers*): " With <letters> as well (from their holders or
the estate), you can sweep all of it now by its <path> path." ("sweep
it now" on the second form). Or, on the second form when neither clause
printed: " No path of it opens to the seeds you hold: tell the holders
of its seats.".

<path> is that path's keys in summary words. <opening> is as AT38's,
and here always has an absolute part. <c's strings> are the strings of
the card that holds the shape, bare. `--shape <k>` prints only on a
card with two or more shapes. <chain cards> is `--card <strings>` for
each other card this run was given, in the order given. <letters> are
the fewest such seats that, with <U>, sign a path whose opening is now,
as `member --for-spend`'s shortfall text gives them: one set's letters
joined as a list, several alternatives joined by " or " (§7 `member`).

After the first line that printed the `mr member` command, one line:
"E and S: the epoch and slot of a member that holds funds (`mr export`
with every card of this set finds them); THEIR_SEEDS your seeds, each
its words or its ms1 plate in one quoted value (for the hot seat: its
parent's, or the hot child's own ms1 plate); KIT_PLATES an mk1 plate
(one quoted value each) for every seat whose seed is not in
THEIR_SEEDS: your kit holds one for each seat whose seed your role
does not list, and for a seat whose seed you no longer hold, any kit
whose role does not list its letter holds one; leave `--keys` out when
THEIR_SEEDS fill every seat; KIT_SEAT_CHECKS the `--seat-check`
arguments this kit's notes give, each with its flag; H and T the
tip's `blocks` and `mediantime` from your node's `bitcoin-cli
getblockchaininfo` when you run it". The label line AT48's design text
ends with is AT45, printed at step 9.
~~~~

**TRACE row `fj3_at48_text`.** OC L186-193; the quote moves to the first form. Old:

~~~~
| §5f | L23387 | "you cannot sweep <shape> now with the seeds you hold." | (AT48) HN, `hot --held @1`: AT47 prints, then "you cannot sweep shape 1 now with the seeds you hold. Its D path opens to you 52560 blocks after each deposit; then sweep it with `mr member <HN's strings> --network testnet --shape 1 --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`. With B as well (from their holders or the estate), you can sweep it now by its B path.", then the gloss line "E and S: the epoch and slot of a member that holds funds …" | O | FJ3 | fj3_at48_text | J3-OPEN Q2 |
~~~~

New:

~~~~
| §5f | L23387 | "you can sweep every deposit to <shape> older than <n> blocks now with the seeds you hold" | (AT48) HN, `hot --held @1`: AT47 prints, then "you can sweep every deposit to shape 1 older than 52560 blocks now with the seeds you hold, by its D path, and each younger deposit once it is 52560 blocks old: sweep with `mr member <HN's strings> --network testnet --shape 1 --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`. With B as well (from their holders or the estate), you can sweep all of it now by its B path.", then the gloss line "E and S: the epoch and slot of a member that holds funds …" | O | FJ3 | fj3_at48_text | J3-OPEN Q2, J3-OPEN Q3 |
~~~~

**TRACE row `fj3_at48_shortfall`.** CONSEQ: the old quote's "you can sweep it now by its <path> path." is no longer one string of the spec (C′ writes "sweep all of it now" with "sweep it now" as a variant); its pins are unchanged (the second form). Old:

~~~~
| §5f | L23398 | "With <letters> as well (from their holders or the estate), you can sweep it now by its <path> path." | N, `ms1@2 --held none`: "you cannot sweep shape 0 now with the seeds you hold. With B and C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; N, `ms1@2 --held @0`: "… With C as well …" (F, a thief's key, is never suggested) | O | FJ3 | fj3_at48_shortfall | J3-OPEN Q2 |
~~~~

New:

~~~~
| §5f | L23398 | "With <letters> as well (from their holders or the estate)" | N, `ms1@2 --held none`: "you cannot sweep shape 0 now with the seeds you hold. With B and C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path."; N, `ms1@2 --held @0`: "… With C as well …" (F, a thief's key, is never suggested) | O | FJ3 | fj3_at48_shortfall | J3-OPEN Q2 |
~~~~

**TRACE: new rows after `fj3_at48_no_path`.** OC L195-202 (rows r_empty, not_gone, member_no_plates), each given its fixture and pins here.

~~~~
| §5f | L23248 | "print whether or not <R> is empty" | (Q2 option C′) N positional with `--card <S's strings>` (N retired: S replaced its @2), `ms1@2 --held @0`: exit 0; no "next:" line (<R> is empty: F fills no seat of S, the live chain); "you cannot sweep shape 0 of card <dN> now with the seeds you hold. With C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path." | O | FJ3 | fj3_at48_r_empty | J3-OPEN Q2 |
| §5f | L23384 | "not in `T_c` and not gone (*Carriers*)" | (Q2 option C′, the "not gone" clause) N, `ms1@2 --destroyed ms1@1 --destroyed signer@1 --held @0`: exit 0; "you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats."; no line holds "C as well"; AT43's lines hold "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone" | O | FJ3 | fj3_at48_not_gone | J3-OPEN Q2, J3-OPEN Q4 |
| §5f | L23407 | "leave `--keys` out when THEIR_SEEDS fill every seat" | (run what you print; Q2 option C′, the gloss) the `mr member` command AT48 prints for N's shape 1 on N, `signer@0 ms1@0 --held @1,@2` (its first form, by the C path), filled with E = 0, S = 0 and no KIT_SEAT_CHECKS: THEIR_SEEDS = "<B words>" "<C words>" "<F words>" and `--keys` left out (a kit whose seeds fill every seat): exit 0, its path list holds "path @0: your seeds sign it; open now"; THEIR_SEEDS = "<C words>" "<F words>" and KIT_PLATES = B-plate (seat @0's plate from a kit whose role does not list B): exit 0, "path @1: your seeds sign it; opens 328 days after each UTXO confirms"; the second with `--keys` left out: exit 1, stderr holds "seat @0, letter B: no seed and no plate given" | P | FJ3 | fj3_at48_member_no_plates | J3-OPEN Q2 |
~~~~

Run what you print (the AT48 `mr member` command, on N′ shape 1, tip 1000000/1900000000):
- K1, THEIR_SEEDS fill every seat, `--keys` left out: exit 0, "path @0: your seeds sign it; open now", "path @1: your seeds sign it; opens 328 days after each UTXO confirms".
- K3 and K3b, seeds C and F plus seat @0's mk1 plate from another kit (bound `@0=<plate>` and bare): exit 0 both, "path @1: your seeds sign it; opens 328 days after each UTXO confirms".
- K2, seeds C and F, no `--keys`: exit 1, "mr: seat @0, letter B: no seed and no plate given: give seat @0's seed with `--seeds` or its mk1 plate with `--keys`; kits that do not hold seat @0's seed hold its mk1 plate; …".
- K4, `--keys` with no value: exit 2, "error: a value is required for '--keys <mk1…|records>...' but none was supplied" (why the gloss says "leave `--keys` out").
- Every required input of the printed command is present (card, `--network`, `--epoch`, `--slot`, `--for-spend`, `--height`, `--time`); E, S, H and T are glossed. The HN form of `fj3_at48_text` was not run: HN is not built in this tree; its command has K3b's shape.
- The `lost-or-stolen` side of each row: verb not built, not machine-checkable.

---

## 3. Q3: the oldest deposit's case (option D), the AT39 note, the joiner

**Call: AGREED.** Source: OC L235-300: (a) wait, L240-252, with "as the openings round" (OP n3); (b) the sweep order's tie, L254-256; (c) AT38, L260-278; (d) AT39's note, L280-283, and deletion of the Old deposits bullet L23119-23124 whole (OP n2); TRACE L289-300. The joiner is "… and …" (OP c3; TRACE's `fj3_verdict_at40` already pins "sweep order: shape 0 and shape 1"). Row name `fj3_verdict_relative_before_absolute` (FP (c5)).

**SPEC L23060-L23066.** OC L240-252 (n3: "as the openings round"); the Q3 marker moves here from the deleted Old deposits bullet. Replaces:

~~~~
  and <n> blocks after each deposit"). A path's **wait** is, in blocks from the
  tip, its absolute part's (height − tip height, or (time − tip time) /
  600 rounded up), its relative part's (n, or v · 512 / 600 rounded up),
  or the larger of the two; 0 when now. A seat set's **opening on a
  shape** is the opening of the path it signs with the least wait (ties:
  the lower slot, then the path's order in `member_key_sets`); it has
  none when it signs no path of the shape.
~~~~

with:

~~~~
  and <n> blocks after each deposit"). <!-- J3-OPEN: Q3 --> A path's
  **wait** is, in blocks from the tip, its absolute part's (height − tip
  height, or (time − tip time) / 600 rounded up), 0 when every absolute
  lock is reached at the tip. A relative part adds nothing (J3-OPEN Q3,
  option D): a relative lock counts from each deposit's confirmation
  (§7a step (1)), so a deposit older than it has already waited it out,
  and the verdict, the sweep order and AT48 take that oldest deposit's
  case. A path with wait 0 is open **now** when it has no relative lock,
  and **now to old deposits** when it has one: open to every deposit
  older than <n> blocks (a time lock: <d> days, `v · 512 s` rounded down
  to days, as the openings round). A seat set's **opening on a shape**
  is the opening of the path it signs with the least wait (ties: a path
  with no relative lock first, then the lower slot, then the path's
  order in `member_key_sets`); it has none when it signs no path of the
  shape.
~~~~

**SPEC L23067-L23069.** OC L254-256. Replaces:

~~~~
- **The sweep order**: the compromised shapes of every card given, by
  `T_c`'s opening on the shape, least wait first (ties: the card's
  order, then the shape number), those `T_c` has no opening on last.
~~~~

with:

~~~~
- **The sweep order**: the compromised shapes of every card given, by
  `T_c`'s opening on the shape, least wait first (ties: a shape on which
  `T_c`'s opening is now before one on which it is now to old deposits,
  then the card's order, then the shape number), those `T_c` has no
  opening on last.
~~~~

**SPEC L23098-L23124.** AT38: OC L260-278. AT39: OC L280-283 (the settled AT39 note). The Old deposits bullet L23119-23124 is deleted whole (n2). Replaces:

~~~~
   - When `T_c` signs a path open now on some compromised shape of some
     card (**AT38**): for the first such shape in the sweep order,
     "EMERGENCY. Whoever holds <what> can spend <shape> now without
     anyone else: <letters> together meet its threshold. Sweep <shape>
     first.", one letter "<L> alone meets its threshold" in place of
     "<letters> together meet its threshold"; for each further shape
     open now, in the sweep order, "Whoever holds <what> can also spend
     <shape> now: <letters> together meet its threshold." (or "<L>
     alone …"); then, for each other compromised shape on which `T_c`
     has an opening, in the sweep order: "<Shape> opens to them <opening>."
     (<Shape> is <shape> with a capital S, <opening> the opening above,
     "at height <h>", "<n> blocks after each deposit", …). <letters> are
     the letters (the seat map's; the hot seat's child letter) of the
     smallest minimal signing set within `T_c` of that path (ties: the
     lowest seat numbers), joined as a list.
   - Otherwise (**AT39**): "Not an emergency today. Whoever holds <what>
     cannot spend any shape alone until <until> (<shape>)." for the
     first compromised shape on which `T_c` has an opening (the sweep
     order's first), <until> that opening's until form; or, when `T_c`
     has no opening on any shape, "Not an emergency today. Whoever holds
     <what> cannot spend any shape alone."
   - <!-- J3-OPEN: Q3 --> **Old deposits** (J3-OPEN Q3, option C): after
     each AT38 or AT39 sentence whose <opening> has a relative part, the
     same line goes on " A deposit to <shape> older than <n> blocks is
     open to them now: sweep it first." (for a time lock, "older than <d>
     days"), since a relative lock counts from each deposit's
     confirmation (§7a step (1)).
~~~~

with:

~~~~
   - When `T_c` has an opening of wait 0 on some compromised shape of some
     card (**AT38**; J3-OPEN Q3, option D): for the first such shape in
     the sweep order, "EMERGENCY. Whoever holds <what> can spend <spend>
     now without anyone else: <letters> together meet its threshold.
     Sweep <shape> first.", one letter "<L> alone meets its threshold" in
     place of "<letters> together meet its threshold"; for each further
     shape on which `T_c`'s opening has wait 0, in the sweep order,
     "Whoever holds <what> can also spend <spend> now: <letters> together
     meet its threshold." (or "<L> alone …"); then, for each other
     compromised shape on which `T_c` has an opening, in the sweep order:
     "<Shape> opens to them <opening>." (<Shape> is <shape> with a capital
     S; <opening> the opening above, here always with an absolute part:
     "at height <h>" or "at height <h>, and <n> blocks after each
     deposit", or their time-axis forms). <spend> is <shape> when `T_c`'s
     opening on it is now, and "every deposit to <shape> older than <n>
     blocks" (a time lock: "older than <d> days") when it is now to old
     deposits. <letters> are the letters (the seat map's; the hot seat's
     child letter) of the smallest minimal signing set within `T_c` of
     that path (ties: the lowest seat numbers), joined as a list.
   - Otherwise (**AT39**): "Not an emergency today. Whoever holds <what>
     cannot spend any shape alone until <until> (<shape>)." for the
     first compromised shape on which `T_c` has an opening (the sweep
     order's first), <until> that opening's until form (here always with
     an absolute part: "height <h>" or "height <h>, and <n> blocks after
     each deposit", or their time-axis forms); or, when `T_c`
     has no opening on any shape, "Not an emergency today. Whoever holds
     <what> cannot spend any shape alone."
~~~~

**TRACE fixture text.** BEYOND B9: neither report gave these rows a fixture. Both commands were run (checks F1, F2). Replaces:

~~~~
D heir, one shape `J1_TEMPLATE`).
~~~~

with:

~~~~
D heir, one shape `J1_TEMPLATE`).
- NA and NS (J3-OPEN Q3's sweep-order rows): NA is `mr create --network
  testnet --shapes NA.shapes --seat-map B,C --keys @0=B0r0 @1=C1r0
  --role alice=creator:B --role bob=heir:C
  --no-other-cards-on-these-paths` with the tip, `NA.shapes` two blocks:
  `template wsh(or_d(pk(@0),and_v(v:pk(@1),after(1001000))))`, `slots
  none`, `delta-blocks 52560` (member (0, 0)'s lock is height H + 1000)
  and `template wsh(or_d(pk(@0),and_v(v:pk(@1),older(52560))))`, `slots
  none`; NS is `mr create --network testnet --shapes NS.shapes
  --seat-map B,C,F --keys @0=B0r0 @1=C1r0 @2=F2r0 --role
  alice=creator:B --role bob=heir:C --role carol=cosigner:F
  --hot-cold-seed --no-other-cards-on-these-paths` with the tip,
  `NS.shapes` N's two blocks in the other order (shape 0 the
  `older(52560)` block, shape 1 `wsh(multi(2,@0,@1,@2))`).
~~~~

**TRACE row `fj3_verdict_at38_one_letter`.** CONSEQ: quote only; the pins are unchanged (shape 1's path is open now, so <spend> is <shape>). Old:

~~~~
| §5f | L23099 | "can spend <shape> now without anyone else: <letters> together meet its threshold" | (AT38) N, `signer@0 --held @1`: "EMERGENCY. Whoever holds the signer holding B can spend shape 1 now without anyone else: B alone meets its threshold. Sweep shape 1 first."; "sweep order: shape 1 and shape 0"; no "opens to them" line (shape 0 has no opening for {@0}) | O | FJ3 | fj3_verdict_at38_one_letter | |
~~~~

New:

~~~~
| §5f | L23099 | "can spend <spend> now without anyone else: <letters> together meet its threshold" | (AT38) N, `signer@0 --held @1`: "EMERGENCY. Whoever holds the signer holding B can spend shape 1 now without anyone else: B alone meets its threshold. Sweep shape 1 first."; "sweep order: shape 1 and shape 0"; no "opens to them" line (shape 0 has no opening for {@0}) | O | FJ3 | fj3_verdict_at38_one_letter | J3-OPEN Q3 |
~~~~

**TRACE row `fj3_verdict_at38_two_items`.** OC L293-297 (joiner "and", OP c3). Old:

~~~~
| §5f | L23103 | "Whoever holds <what> can also spend <shape> now" | N, `ms1@2 signer@1 --held @0`: "EMERGENCY. Whoever holds the ms1 plate of F or the signer holding C can spend shape 0 now without anyone else: C and F together meet its threshold. Sweep shape 0 first.", then "Shape 1 opens to them 52560 blocks after each deposit. A deposit to shape 1 older than 52560 blocks is open to them now: sweep it first." | O | FJ3 | fj3_verdict_at38_two_items | J3-OPEN Q3 |
~~~~

New:

~~~~
| §5f | L23103 | "Whoever holds <what> can also spend <spend> now" | N, `ms1@2 signer@1 --held @0`: "EMERGENCY. Whoever holds the ms1 plate of F or the signer holding C can spend shape 0 now without anyone else: C and F together meet its threshold. Sweep shape 0 first.", then "Whoever holds the ms1 plate of F or the signer holding C can also spend every deposit to shape 1 older than 52560 blocks now: C alone meets its threshold.", no "opens to them" line, then "sweep order: shape 0 and shape 1" | O | FJ3 | fj3_verdict_at38_two_items | J3-OPEN Q3 |
~~~~

**TRACE row `fj3_verdict_relative_clause`.** OC L289-292. Old:

~~~~
| §5f | L10148 | "A deposit to <shape> older than <n> blocks is open to them now: sweep it first." | (AT39, Q3) N, `@1 --held @0`: "Not an emergency today. Whoever holds seed C cannot spend any shape alone until 52560 blocks after each deposit (shape 1). A deposit to shape 1 older than 52560 blocks is open to them now: sweep it first." | O | FJ3 | fj3_verdict_relative_clause | J3-OPEN Q3 |
~~~~

New:

~~~~
| §5f | L23098 | "every deposit to <shape> older than <n> blocks" | (AT38, Q3 option D) N, `@1 --held @0`: "EMERGENCY. Whoever holds seed C can spend every deposit to shape 1 older than 52560 blocks now without anyone else: C alone meets its threshold. Sweep shape 1 first."; no "Not an emergency" line and no "A deposit to" line; "sweep order: shape 1 and shape 0" | O | FJ3 | fj3_verdict_relative_clause | J3-OPEN Q3 |
~~~~

**TRACE: new rows after `fj3_verdict_relative_clause`.** relative_before_absolute: OC L298-300 with fixture NA. sweep_order_now_first: BEYOND B9 (the tie OC (b) writes has no row that tells it from "the shape number": in N the open-now shape is also shape 0).

~~~~
| §5f | L23060 | "A relative part adds nothing" | (Q3 option D) NA, `@1 --held @0`: "EMERGENCY. Whoever holds seed C can spend every deposit to shape 1 older than 52560 blocks now without anyone else: C alone meets its threshold. Sweep shape 1 first.", then "Shape 0 opens to them at height <h>." (<h> = H + 1000, written as the tip line writes a height), then "sweep order: shape 1 and shape 0"; no "Not an emergency" line | O | FJ3 | fj3_verdict_relative_before_absolute | J3-OPEN Q3 |
| §5f | L23067 | "a shape on which `T_c`'s opening is now before one on which it is now to old deposits" | (Q3 option D, the sweep order's tie) NS, `ms1@2 signer@1 --held @0`: "EMERGENCY. Whoever holds the ms1 plate of F or the signer holding C can spend shape 1 now without anyone else: C and F together meet its threshold. Sweep shape 1 first.", then "Whoever holds the ms1 plate of F or the signer holding C can also spend every deposit to shape 0 older than 52560 blocks now: C alone meets its threshold.", then "sweep order: shape 1 and shape 0" | O | FJ3 | fj3_verdict_sweep_order_now_first | J3-OPEN Q3 |
~~~~

Run what you print: Q3 prints no command. The two fixtures were run on the real `mr` (tip 1000000/1900000000, seeds and records of the checker's N′):
- F1, NA as printed in the fixture bullet: exit 0, card digest df430a0f69c9a83c. Without `--no-other-cards-on-these-paths`: exit 1, "mr: the sibling question is mandatory: …"; without `delta-blocks 52560` in block 0: exit 1, "mr: a height after() needs its delta, and the header carries none: give `--delta-blocks N`". Both inputs are in the printed fixture.
- F2, NS as printed: exit 0, card digest e385733f8639efa4 (without `--no-other-cards-on-these-paths`: exit 1, the same sibling refusal).
- F3, NA shape 0 at member (0, 0): `mr member <NA> --network testnet --shape 0 --epoch 0 --slot 0 --for-spend --height 1000000 --time 1900000000 --seeds "<C>" --keys "@0=<plate>"`: "locks: after(1001000)", "path @1: your seeds sign it; opens 2030-03-23 (6 days)": wait 1000 blocks, as the row needs.
- The `lost-or-stolen` side of each row: verb not built, not machine-checkable.

---

## 4. Q4: carriers after `--destroyed` (option D), with the c5 word fix

**Call: AGREED on D (OP CONCEDE, FP HOLD of D); c5 FIXED.** Source: FP §2 (a)-(e), L102-188, which already folds OC's held → carrier clause, OC's "other than the hot seat" and OC's root-plate-first <source> (OP c5 and c6 concessions). The c5 fix: FC's step-1 form 4 said "(a kit whose role lists <L> does)", which tells the creator, whose role lists B, that her kit holds B's own ms1 plate; SPEC L15476-15480 says the root plate stands in for it. Every place the Q4 text names who holds that plate now says the creator's kit holds none: *Carriers* (FP's text), the counted-as-gone <why> (FP's text), and AT50 form 4, which here reuses <why>'s own parenthetical, "(the creator's kit holds none; a kit other than the creator's whose role lists <L> does)", so the two lines say one thing in one wording (FP's form 4 lacked the creator clause; OP c5's said "the creator's kit holds the root plate in its place", which is stale once that plate is destroyed, the only case form 4 prints). OP's optional "counted-as-gone line before AT43" is not taken (OP marks it optional and not held).

**SPEC L23032-L23042.** FP (a) L102-119 verbatim, the marker added. Replaces:

~~~~
- **Carriers** (for `--destroyed`; walk J-E9, J-E11). A seed's
  **plates** are: for a root-made seed, the root plate, and also its own
  ms1 plate when no seat it fills is in `--held` (an heir's kit holds
  its root-made seed's own ms1 plate, §7 `create` *Root mode: kits*) or
  when an `ms1@` item names it; for any other seed, its ms1 plate. A
  seed has **no plate left** when every plate of it is named with
  `--destroyed` (`root` for the root plate, `ms1@<i>` or `ms1@<L>` for
  its ms1 plate), and **no carrier left** when, besides, a `signer@`
  item naming it is given with `--destroyed`. A seat whose seed has no
  carrier left is **gone**; the hot seat is gone when its parent seed
  has no carrier left and `hot` is given with `--destroyed`.
~~~~

with:

~~~~
- <!-- J3-OPEN: Q4 --> **Carriers** (for `--destroyed`; walk J-E9,
  J-E11; J3-OPEN Q4, option D). A seed's **plates** are: for a
  root-made seed, the root plate, and its own ms1 plate only when an
  `ms1@` item names it, plain or with `--destroyed` (`mr` cannot see
  whether one exists: the creator's kit holds the root plate in its
  place, §7 `create` *Root mode: kits*; a kit other than the creator's
  whose role lists the letter holds one, §5c *Kits by role*); for any
  other seed, its ms1 plate. A seed has **no plate left** when every
  plate of it is named with `--destroyed` (`root` for the root plate,
  `ms1@<i>` or `ms1@<L>` for its ms1 plate), and **no carrier left**
  when, besides, a `signer@` item naming it is given with `--destroyed`
  and no seat it fills, other than the hot seat, is in `--held` (a seed
  the runner holds now has a carrier, `--held` saying so: one destroyed
  signer is never read as every signer of it). A seat whose seed has no
  carrier left is **gone**; the hot seat is gone when its parent seed
  has no carrier left and `hot` is given with `--destroyed`.
~~~~

**SPEC L23144.** FP (b) L121-134, with <rerun> in place of "with `--held @<i>`" (BEYOND B1). Replaces:

~~~~
   `signer@<P>` are both given with `--destroyed`). When a `--destroyed`
~~~~

with:

~~~~
   `signer@<P>` are both given with `--destroyed`). Then, for each gone
   card seat of the positional card, ascending (J3-OPEN Q4): "seat @<i>
   (letter <L>): counted as gone: <why>; whoever still holds <L>, on a
   signer or its own ms1 plate, runs this again <rerun>, and <L> is not
   gone", <why> "its root plate and a signer holding it are destroyed,
   and `mr` cannot see whether a kit holds its own ms1 plate (the
   creator's kit holds none; a kit other than the creator's whose role
   lists <L> does)" for a root-made seed whose own ms1 plate no `ms1@`
   item named, else "its ms1 plate and a signer holding it are
   destroyed"; <rerun> "with `--held @<i>` in place of `--held none`"
   when this run's `--held` is `none`, else "adding `--held @<i>`". A
   gone hot seat prints no line of its own: its parent's seat carries
   it. When a `--destroyed`
~~~~

**SPEC L23225-L23238.** FP (c) L136-156, form 4's parenthetical replaced by <why>'s (the c5 fix, above), and <source>'s clause conditioned (BEYOND B4). The author's form 5 is deleted (FP L158-161). Replaces:

~~~~
    - its seed has no plate left, a seat it fills in `--held` (review r1
      M5): "<L> now exists only on your signer, unless you hold its own
      ms1 plate: if you do not, engrave a plate now";
    - its seed has no plate left, no seat it fills in `--held`: "<L> now
      exists only on its holder's signer: tell them to engrave a plate
      now";
    - a root-made seed whose root plate is given with `--destroyed` and
      whose own ms1 plate is left (no seat it fills in `--held`): "<L>
      now exists only on its holder's signer and plate: tell them";
    - its `signer@` carrier given with `--destroyed`, a plate left: "<L>'s
      signer is gone: restore a new signer from <source>", <source> "the
      root plate on the offline computer (see `mr procedure
      restoring-from-the-root-plate`)" for a root-made seed whose own ms1
      plate is not counted (above), else "<L>'s ms1 plate".
~~~~

with:

~~~~
    - its seed has no plate left, a seat it fills, other than the hot
      seat, in `--held` (review r1 M5): "<L> now exists only on your
      signer, unless you hold its own ms1 plate: if you do not, engrave a
      plate now";
    - its seed has no plate left, no seat it fills, other than the hot
      seat, in `--held`: for a root-made seed whose own ms1 plate no
      `ms1@` item named, "<L> now exists only on its holder's signer,
      unless their kit holds its own ms1 plate (the creator's kit holds
      none; a kit other than the creator's whose role lists <L> does):
      tell them to engrave a plate now if not"; for any other seed, "<L>
      now exists only on its holder's signer: tell them to engrave a
      plate now";
    - its `signer@` carrier given with `--destroyed`, a plate left: "<L>'s
      signer is gone: restore a new signer from <source>", <source>, for
      a root-made seed, "the root plate on the offline computer (see `mr
      procedure restoring-from-the-root-plate`)" followed, unless its own
      ms1 plate is given with `--destroyed`, by ", or its own ms1 plate
      where a kit other than the creator's holds one" (its root plate is
      then left: with the root plate destroyed, a root-made seed has a
      plate left only when a plain `ms1@` item names it, and a seat named
      plain prints no line); else "<L>'s ms1 plate".
~~~~

**TRACE row `fj3_destroyed_at43`.** CONSEQ: a seat is gone in this run, so the new line prints. Old:

~~~~
| §5f | L23128 | "still spendable now by <letters> (its <path> path)" | (AT43, AT44) N, `--destroyed ms1@0 --destroyed signer@0 --held @1`: no AT38 or AT39; "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)", "shape 1: spendable by C 52560 blocks after each deposit (its C path)", "sweep shape 0 now by its 2 of {B, C, F} path", "then make a successor replacing seats @0", "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`", and "journal: DATE: the ms1 plate of B and the signer holding B destroyed; seats none left only on signers; seats @0 left with no plate or signer"; AT47 follows with <R> = @0 | O | FJ3 | fj3_destroyed_at43 | |
~~~~

New:

~~~~
| §5f | L23128 | "still spendable now by <letters> (its <path> path)" | (AT43, AT44) N, `--destroyed ms1@0 --destroyed signer@0 --held @1`: no AT38 or AT39; "shape 0: still spendable now by C and F (its 2 of {B, C, F} path)", "shape 1: spendable by C 52560 blocks after each deposit (its C path)", "sweep shape 0 now by its 2 of {B, C, F} path", "then make a successor replacing seats @0", "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone", "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`", and "journal: DATE: the ms1 plate of B and the signer holding B destroyed; seats none left only on signers; seats @0 left with no plate or signer"; AT47 follows with <R> = @0 | O | FJ3 | fj3_destroyed_at43 | J3-OPEN Q4 |
~~~~

**TRACE row `fj3_destroyed_never`.** FP (e) L174-175 (N1P's seat @0 is letter B; FC L382's "letter A" was a slip), with B1's <rerun> for `--held none`. Old:

~~~~
| §5f | L23135 | "never spendable again: its funds are lost" | N1P, `--destroyed ms1@0 --destroyed signer@0 --held none`: "shape 0: never spendable again: its funds are lost", no sweep line, "then make a successor replacing seats @0" | O | FJ3 | fj3_destroyed_never | |
~~~~

New:

~~~~
| §5f | L23135 | "never spendable again: its funds are lost" | N1P, `--destroyed ms1@0 --destroyed signer@0 --held none`: "shape 0: never spendable again: its funds are lost", no sweep line, "then make a successor replacing seats @0", then "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone" | O | FJ3 | fj3_destroyed_never | J3-OPEN Q4 |
~~~~

**TRACE row `fj3_destroyed_root`.** FP (e) L170-174, worded by the c5 fix. Old:

~~~~
| §5f | L23232 | "now exists only on its holder's signer and plate: tell them" | RN, `--destroyed root --root-letters B,D --held @0`: AT50 "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now" and "D now exists only on its holder's signer and plate: tell them"; no AT47 | O | FJ3 | fj3_destroyed_root | |
~~~~

New:

~~~~
| §5f | L23228 | "unless their kit holds its own ms1 plate" | RN, `--destroyed root --root-letters B,D --held @0`: "no seat is left without a plate or signer: every shape spends as before"; no "counted as gone" line; AT50 "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now" and "D now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists D does): tell them to engrave a plate now if not"; no AT47 | O | FJ3 | fj3_destroyed_root | J3-OPEN Q4 |
~~~~

**TRACE row `fj3_destroyed_signer_only`.** CONSEQ of FP (c)'s <source> (OP c6 concession). Old:

~~~~
| §5f | L23234 | "signer is gone: restore a new signer from <source>" | N, `--destroyed signer@1 --held @0`: AT50 "C's signer is gone: restore a new signer from C's ms1 plate"; RN, `--destroyed signer@0 --root-letters B,D --held @0`: "B's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)" | O | FJ3 | fj3_destroyed_signer_only | |
~~~~

New:

~~~~
| §5f | L23234 | "signer is gone: restore a new signer from <source>" | N, `--destroyed signer@1 --held @0`: AT50 "C's signer is gone: restore a new signer from C's ms1 plate"; RN, `--destroyed signer@0 --root-letters B,D --held @0`: "B's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`), or its own ms1 plate where a kit other than the creator's holds one" | O | FJ3 | fj3_destroyed_signer_only | J3-OPEN Q4 |
~~~~

**TRACE: new rows after `fj3_destroyed_signer_only`.** root_signer_gone and held_is_carrier: FP (e) L175-181. rerun_adding_held: BEYOND B9 (run what you print for B1's "adding" form). carriers_held_signer: FP L182-184 / OC L421-424, moved to N1P (BEYOND B9; S1P carries letter H and is not in J3's fixture list), and doubling as the run of fj3_destroyed_never's printed re-run. at50_source_root_plate: FP L184-188 with `--root-letters B,D` added (BEYOND B5: without it B is not root-made, its one plate is destroyed, and B is gone, so the row's pin is false) and pinned to B4's form.

~~~~
| §5f | L23144 | "counted as gone: <why>" | (Q4 option D) RN, `--destroyed root --destroyed signer@0 --root-letters B,D --held @1`: exit 0; "shape 0: spendable by D 52560 blocks after each deposit (its D path)", "then make a successor replacing seats @0", then "seat @0 (letter B): counted as gone: its root plate and a signer holding it are destroyed, and `mr` cannot see whether a kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists B does); whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone", then AT44; AT47 follows with <R> = @0; AT50 "D now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now" | O | FJ3 | fj3_destroyed_root_signer_gone | J3-OPEN Q4 |
| §5f | L23144 | "runs this again <rerun>, and <L> is not gone" | (run what you print; Q4 option D, Q5 option B) `fj3_destroyed_root_signer_gone`'s command with a second flag `--held @0` appended: exit 0; "you hold seats @0 and @1"; "no seat is left without a plate or signer: every shape spends as before"; no "counted as gone" line; no AT47 | O | FJ3 | fj3_destroyed_rerun_adding_held | J3-OPEN Q4, J3-OPEN Q5 |
| §5f | L23032 | "a seed the runner holds now has a carrier" | (Q4 option D) RN, `--destroyed root --destroyed signer@0 --root-letters B,D --held @0`: exit 0; "no seat is left without a plate or signer: every shape spends as before"; no "counted as gone" line; no AT47; AT50 "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now" and "D now exists only on its holder's signer, unless their kit holds its own ms1 plate (the creator's kit holds none; a kit other than the creator's whose role lists D does): tell them to engrave a plate now if not" | O | FJ3 | fj3_destroyed_held_is_carrier | J3-OPEN Q4 |
| §5f | L23032 | "one destroyed signer is never read as every signer of it" | (run what you print; Q4 option D) `fj3_destroyed_never`'s command with `--held @0` in place of `--held none` (its printed re-run; the runner holds B on a second signer): exit 0; no "never spendable again"; "no seat is left without a plate or signer: every shape spends as before"; no AT47; AT50 "B now exists only on your signer, unless you hold its own ms1 plate: if you do not, engrave a plate now"; the same command with `--held @0` appended after `--held none` instead: exit 2, "mr: `--held none` names no seat: give it alone, or only the seats you hold" | O | FJ3 | fj3_carriers_held_signer | J3-OPEN Q4, J3-OPEN Q5 |
| §5f | L23234 | "or its own ms1 plate where a kit other than the creator's holds one" | (Q4 option D, AT50's <source>) RN, `--destroyed ms1@0 --destroyed signer@0 --root-letters B,D --held @1` (the root plate not named): exit 0; "no seat is left without a plate or signer: every shape spends as before"; AT50's line for seat @0 is exactly "B's signer is gone: restore a new signer from the root plate on the offline computer (see `mr procedure restoring-from-the-root-plate`)" (its own ms1 plate is given with `--destroyed`, so the clause "or its own ms1 plate …" is left out) | O | FJ3 | fj3_at50_source_root_plate | J3-OPEN Q4 |
~~~~

Run what you print: the counted-as-gone line prints a `lost-or-stolen` re-run (verb not built, not machine-checkable: K11, "error: unrecognized subcommand"). Its merge behaviour is shown by proxy: K5 and K6 (a repeated variadic flag merges in this CLI). The re-run is pinned by rows `fj3_destroyed_rerun_adding_held` (the "adding" form) and `fj3_carriers_held_signer` (the "in place of `--held none`" form, and the append that form forbids, exit 2).
Who holds what, checked against the spec: N1P's seat @0 is letter B (TRACE J1 fixture block, `--seat-map B`), so FC L382's "letter A" was a slip; RN is `alice=creator:B,D --role bob=heir:D` (TRACE L6423-6426): the creator's kit holds the root plate in place of B's and D's own ms1 plates, and Bob's kit holds D's own ms1 plate, as the Q4 text says. RN's one shape is `J1_TEMPLATE` = `wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))` (`root_fixtures/mod.rs:422`), which gives `fj3_destroyed_root_signer_gone`'s "spendable by D 52560 blocks after each deposit (its D path)".

---

## 5. Q5: `--held` reads one or more values; the `none` rule; the `mr1…` echo rule

**Call: AGREED.** Source: OC L450-482 (L22847 text, step 2 order and texts, option list, rows), FC L433-453 (the one-list sentence L437-438, the third TRACE case L449, the build note L450-453), the `none` refusal as OC words it (L472-473; FP (c4), the settled wording), OC's main refusal (OP c10), OC's echo rule (L470-471; FP (c3)). AT37's joiner is "@0 and @1" (OP c4).

**SPEC L22837.** Synopsis (CONSEQ). Replaces:

~~~~
                    [--held <seats>|none] --height H --time T
~~~~

with:

~~~~
                    [--held <seats>…|none] --height H --time T
~~~~

**SPEC L22847-L22849.** OP c6 L227-232 verbatim (MERGE), the marker added. Replaces:

~~~~
  ITEM after it is never read as its value). `--held` takes one value.
  `--height` and `--time` are required (clap's missing-argument text,
  usage, exit 2). The verb takes no `--accept-tip` (below).
~~~~

with:

~~~~
  ITEM after it is never read as its value). <!-- J3-OPEN: Q5 -->
  `--held` takes one or more values, up to the next flag, and may be
  given more than once (J3-OPEN Q5, option B). Each value is `none` or a
  list of seats, and all of them are one list, so `--held @0 @2` and
  `--held @0 --held @2` read as `--held @0,@2`. A card string or an ITEM
  after it is read as its value and refused (step 2), so give them
  before it. `--height` and `--time` are required (clap's
  missing-argument text, usage, exit 2). The verb takes no
  `--accept-tip` (below).
~~~~

**SPEC L22942-L22963.** The `--held` checks move to the front (OC L459-473, OP c10, the settled `none` wording OC L472-473, the settled echo rule OC L470-471; title from FC L440); every other clause of step 2 is unchanged, word for word. BEYOND B7: "either case" and "a second `none` included". Replaces:

~~~~
2. The positional values (usage, exit 2): no value beginning `mr1`:
   "give the card's strings: `mr lost-or-stolen MR1_CARD … ITEM …`, with
   every other card of this set as `--card`"; an ITEM that is none of
   the forms above, plain or as a `--destroyed` value: "`<value>` is not
   an item: name `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`,
   `mk1@<i>`, `card` or `journal` (<i> a seat number, as `@2`), or the
   hot seat's parent by its letter as `@<L>`, `ms1@<L>` or `signer@<L>`";
   `--destroyed @<i>` or `--destroyed @<L>` (**AT35**): "`--destroyed
   @<i>`: name what was destroyed: `ms1@<i>` (its seed plate) or
   `signer@<i>` (a signer holding it); seat @<i> lives on while any plate
   or signer of it survives" (with `@<L>`, `<L>` in place of `@<i>`'s
   number: "`--destroyed @<L>`: name what was destroyed: `ms1@<L>` (its
   seed plate) or `signer@<L>` (a signer holding it); seed <L> lives on
   while any plate or signer of it survives"); one item both plain and
   with `--destroyed`: "`<item>` is named both plain and with
   `--destroyed`: name it once, plain unless you know it was destroyed";
   no ITEM at all: "name what is lost, stolen, compromised or destroyed:
   one or more of `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`,
   `mk1@<i>`, `card`, `journal`, plain, or with `--destroyed` only if
   you know it was destroyed"; a `--held` value that is neither `none`
   nor a list of `@<i>`: "`--held <value>`: give the seats whose seeds
   you hold, as `--held @0,@2`, or `--held none`".
~~~~

with:

~~~~
2. The positional values and `--held`'s (usage, exit 2; J3-OPEN Q5):
   first, a `--held` value that is neither `none` nor a list of `@<i>`:
   "`--held <value>`: give the seats whose seeds you hold, as `--held
   @0,@2`, or `--held none`; `--held` reads every value up to the next
   flag, so give the card's strings and the items before it", <value>
   the first such value in the order given (one whose first three
   characters are `mr1`, either case, is printed as "mr1…"); then `none`
   with another `--held` value, a second `none` included: "`--held none`
   names no seat: give it alone, or only the seats you hold"; then no
   value beginning `mr1`:
   "give the card's strings: `mr lost-or-stolen MR1_CARD … ITEM …`, with
   every other card of this set as `--card`"; an ITEM that is none of
   the forms above, plain or as a `--destroyed` value: "`<value>` is not
   an item: name `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`,
   `mk1@<i>`, `card` or `journal` (<i> a seat number, as `@2`), or the
   hot seat's parent by its letter as `@<L>`, `ms1@<L>` or `signer@<L>`";
   `--destroyed @<i>` or `--destroyed @<L>` (**AT35**): "`--destroyed
   @<i>`: name what was destroyed: `ms1@<i>` (its seed plate) or
   `signer@<i>` (a signer holding it); seat @<i> lives on while any plate
   or signer of it survives" (with `@<L>`, `<L>` in place of `@<i>`'s
   number: "`--destroyed @<L>`: name what was destroyed: `ms1@<L>` (its
   seed plate) or `signer@<L>` (a signer holding it); seed <L> lives on
   while any plate or signer of it survives"); one item both plain and
   with `--destroyed`: "`<item>` is named both plain and with
   `--destroyed`: name it once, plain unless you know it was destroyed";
   no ITEM at all: "name what is lost, stolen, compromised or destroyed:
   one or more of `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`,
   `mk1@<i>`, `card`, `journal`, plain, or with `--destroyed` only if
   you know it was destroyed".
~~~~

**TRACE row `fj3_refuse_held_value`.** CONSEQ: the refusal's new tail. Old:

~~~~
| §5f | L22962 | "give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`" | N, `ms1@2 --held 0,2`: exit 2, "mr: `--held 0,2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`" | P | FJ3 | fj3_refuse_held_value | |
~~~~

New:

~~~~
| §5f | L22962 | "give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`" | N, `ms1@2 --held 0,2`: exit 2, "mr: `--held 0,2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it" | P | FJ3 | fj3_refuse_held_value | J3-OPEN Q5 |
~~~~

**TRACE: new rows after `fj3_refuse_held_value`.** held_values and held_takes_item: OC L479-482 (AT37's joiner "and", OP c4), held_takes_item's second case pins the settled echo rule. held_none_alone: FC L449 (Fable's third case), with B7's second `none`.

~~~~
| §5f | L22847 | "`--held` takes one or more values, up to the next flag" | (Q5 option B) N, `ms1@2 --held @0 @1`: exit 0; "you hold seats @0 and @1"; "Not an emergency today. Whoever holds the ms1 plate of F cannot spend any shape alone."; no line names seed C (`@1` is `--held`'s value, not an ITEM) | O | FJ3 | fj3_held_values | J3-OPEN Q5 |
| §5f | L22942 | "`--held` reads every value up to the next flag, so give the card's strings and the items before it" | (Q5 option B, step 2's order) N, `--held @0 ms1@2` (no other item): exit 2, "mr: `--held ms1@2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it", and stderr holds no "name what is lost"; `mr lost-or-stolen ms1@2 --held @0 <N's strings> --network testnet --height H --time T`: exit 2, that text with `--held mr1…` in place of `--held ms1@2`, and stderr holds none of N's strings | P | FJ3 | fj3_held_takes_item | J3-OPEN Q5 |
| §5f | L22942 | "`--held none` names no seat: give it alone, or only the seats you hold" | (Q5 option B, the `none` rule) N, `ms1@2 --held none @0`: exit 2, "mr: `--held none` names no seat: give it alone, or only the seats you hold"; N, `ms1@2 --held none none`: exit 2, the same | P | FJ3 | fj3_held_none_alone | J3-OPEN Q5 |
~~~~

Run what you print: the refusals print no command but name a form (`--held @0,@2`, `--held none`); the verb is not built, so its parser is not machine-checkable. Its clap shapes, by proxy on `member`:
- K8, a variadic flag takes the next value: `--keys "@0=…" "@2=…" @1` gives exit 2, "mr: `--keys` value 3: a binding is `@i=KEY`".
- K9, a one-value flag leaves it to the positionals: `--epoch 0 @2 --slot 0` gives exit 2, "error: a card argument is not an mr1 string (not echoed); …".
- Pre-emption (T16-style): step 1 is clap's; nothing in it can fire for a `--held` value that is an ITEM or a card string. A clap-`required` positional would: with every value after `--held`, clap's missing-argument text would print instead of step 2's `--held` refusal, so the build note says the positional is never clap-`required` (B8). Every TRACE row and every printed command in the spec puts a flag after `--held`'s value (grep: 59 × `--held @0`, … all followed by a flag or the end), so no existing row changes meaning.

---

## 6. `--held` given twice: MERGE

**Call: DECIDED (the crossed step-2 point).** Source: OP c6 (L223-237) takes MERGE; FP (c2) takes EXIT 2 from OC's step-1 text (OC L452-456, check C10). Both behaviours exist in this CLI (controller's check; K5, K6, K7 here). **Decided by the advice lens: MERGE.** Q4's counted-as-gone line tells the user to run the command again with `--held @<i>`. A runner who appends it to a command that already has `--held @1` must get a run, as printed. Under EXIT 2 that run is clap's "cannot be used multiple times" (K7's text), a printed command failing as printed. MERGE also matches `member`'s own `--seeds` and `--keys` (K5, K6). The one case MERGE alone does not fix, appending to `--held none`, is the `none` refusal (exit 2, fail-closed), and B1 words the line for that run so it never asks for an append there. B′ (EXIT 2) is listed in the options for Brian (item 8).

**TRACE: new rows after `fj3_held_none_alone`.** Item 6 (MERGE).

~~~~
| §5f | L22847 | "`--held @0 --held @2` read as `--held @0,@2`" | (Q5 option B, a repeated `--held` merged) N, `ms1@2 --held @0 --held @1`: exit 0, stdout as `fj3_held_values`'s ("you hold seats @0 and @1"); N, `ms1@2 --held none --held @0`: exit 2, "mr: `--held none` names no seat: give it alone, or only the seats you hold" | P | FJ3 | fj3_held_repeated_merges | J3-OPEN Q5 |
~~~~

SPEC text: item 5's L22847-22849 edit ("and may be given more than once … so `--held @0 @2` and `--held @0 --held @2` read as `--held @0,@2`"), item 1's L22893-22901 edit ("Several values, and several `--held` flags, are one list …"), and item 8's build note ("appended across repeats"). TRACE: the row below, plus `fj3_destroyed_rerun_adding_held` and `fj3_carriers_held_signer` (item 4).
Run what you print (proxies on `member`):
- K5, `--seeds "<B>" --seeds "<C>" "<F>"`: exit 0, "seed 1 read as English: …", "seed 2 …", "seed 3 …", and the shape 1 member.
- K6, `--keys "@0=<plate>" --keys "@2=<plate>"`: exit 0.
- K7, `--epoch 0 --epoch 0`: exit 2, "error: the argument '--epoch <E>' cannot be used multiple times".

---

## 7. Q6: an item on an addendum given without its base card

**Call: AGREED (OP's wider step-7 refusal), with B2 and B3.** Source: OP §Q6 (L36-131): (a) L98-99, (b) L101-113, (c) L119-131; FP §3 concedes Important and adopts it. FP's offered refinement (an item naming a parent seat on the addendum alone) is covered by this wider refusal, so it needs no FOLLOWUPS line. B2: OP's AT79 rewording ("on a card that is no addendum and has no hot seat") is not applied. The new check runs first, so AT79 needs no exclusion; and that rewording opens a hole: A (an addendum of N) with `--card <N's strings>` and `hot` passes the new check (the base card is given) and would pass AT79 (A is an addendum), so `hot` would reach the triage on a chain with no hot seat, and AT40 would print "a child of <P>" with no <P>. `fj3_refuse_at79` pins that case. B3: "the hot seat" in the refusal becomes "this chain's hot seat, if it has one": the refusal fires on chains with no hot seat too (any parent-seat item), where "the base card holds the hot seat" is false.

**SPEC L22887-L22889.** OP Q6 (a). Replaces:

~~~~
  the positional card is an addendum, which carries no bundle list
  (§5d), its hot seat and hot entry are its live base card's, when that
  card is given (else it has no hot seat). A seat is **named** when a
~~~~

with:

~~~~
  the positional card is an addendum, which carries no bundle list
  (§5d), its hot seat and hot entry are its live base card's, when that
  card is given (else step 7 refuses every item that needs that card;
  J3-OPEN Q6). A seat is **named** when a
~~~~

**SPEC: insert before L22983.** OP Q6 (b), inserted before L22983 ("   - a seat ITEM or a `--held` seat naming no card seat of it:"). "first, before every bullet below" and the closing parenthesis make OP's "first bullet" and its TRACE row (`ms1@3 --held @0` exit 0) explicit. BEYOND B3: "this chain's hot seat, if it has one" in place of "the hot seat". BEYOND B2: AT79 (L22986) is left unchanged; OP's rewording "on a card that is no addendum and has no hot seat" is not applied.

~~~~
   - <!-- J3-OPEN: Q6 --> first, before every bullet below, when the
     positional card is an addendum and its live base card is not among
     the cards given (J3-OPEN Q6, option B): any item but `mk1@<i>`,
     `card`, `journal` and a seat ITEM naming one of the addendum's new
     seats (card seats m_a − n_new … m_a − 1, §5d *The addendum*):
     "`<item>`: card <d> is an addendum of set <parent set id>, and its
     base card is not given: the base card holds this chain's hot seat,
     if it has one, and every shape of the seats it shares with this
     card, so `mr` cannot judge `<item>` from this card alone: give the
     base card and every other card of this set with `--card`, and run
     again", <d> the positional card's digest and <item> the first such
     item in step 7's order (`--held` and `--root-letters` are not items
     here);
~~~~

**TRACE fixture text.** AH is J1's; OP's AH definition equals it. Replaces:

~~~~
J1's fixtures N, A, AX, AY, S, S′, X, N0, N1P, HN, HS and U
~~~~

with:

~~~~
J1's fixtures N, A, AX, AY, S, S′, X, N0, N1P, HN, HS, U and AH (the addendum of HN that `fj1_add_at4_chunked_card_runs` makes; new seat @3, letter G)
~~~~

**TRACE row `fj3_refuse_at79`.** BEYOND B2: pins the case OP's AT79 rewording would have let through. Old:

~~~~
| §5f | L22987 | "`hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`" | (AT79) N, `hot --held @0`: exit 1, the text; N, `--destroyed hot --held @0`: exit 1, the same | P | FJ3 | fj3_refuse_at79 | |
~~~~

New:

~~~~
| §5f | L22987 | "`hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`" | (AT79) N, `hot --held @0`: exit 1, the text; N, `--destroyed hot --held @0`: exit 1, the same; A with `--card <N's strings>` (an addendum given with its base card, which has no hot seat), `hot --held @0`: exit 1, the same | P | FJ3 | fj3_refuse_at79 | J3-OPEN Q6 |
~~~~

**TRACE: new rows after `fj3_refuse_at79`.** OP Q6 (c) L119-131 (fixture AH = J1's; `--destroyed signer@0` added, a parent seat named destroyed, which OP's "any item" covers).

~~~~
| §5f | L22983 | "is an addendum of set <parent set id>, and its base card is not given" | (Q6 option B) AH alone: `hot --held @0`: exit 1, "mr: `hot`: card <dAH> is an addendum of set <HN's set id>, and its base card is not given: the base card holds this chain's hot seat, if it has one, and every shape of the seats it shares with this card, so `mr` cannot judge `hot` from this card alone: give the base card and every other card of this set with `--card`, and run again" (<dAH> AH's card digest, <HN's set id> as `mr decode` prints it); `signer@2 --held @0`: exit 1, that text with `signer@2`; `@<X0> --held @0`: exit 1, that text with `@<X0>`; `--destroyed signer@0 --held @0`: exit 1, that text with `signer@0`; `ms1@3 --held @0`: exit 0; `mk1@2 --held @0`: exit 0; AH with `--card <HN's strings>`, `hot --held @0`: exit 0, and AT40 prints ("your hot wallet's seed is a child of B: sweep it first; it needs no other key") | P | FJ3 | fj3_addendum_needs_base | J3-OPEN Q6 |
~~~~

Run what you print: the refusal prints no command (it says to give the base card with `--card`, a flag §5f already defines). Fixture AH is J1's (row `fj1_add_at4_chunked_card_runs`: `mr create --network testnet --addendum-to HN --no-other-addenda --shapes AH.shapes --word1 @3=G1 --keys @0=B0r0 @3=G3r0 --role alice=creator:B,D --role bob=heir:D --role dan=cosigner:G`), which equals OP's. Not machine-checkable here: K10, `mr create --help | grep -c -i addendum` gives 0 (no `--addendum-to` in this tree), and the verb is not built. The addendum facts are read from the spec: n_new is in the addendum's link fields (L20310-20311), so its new seats are known without the base card; its seat map repeats the parent's seats (L20343-20345).

---

## 8. The status entry, the build impact lines, the marker block and §7's entry

**Call: CONSEQUENTIAL (no new choice but B8).** Source: The options are the reports': Q2 C′ (OC), Q3 D (OC L285-288), Q4 (FP (d) L163-168), Q5 (OC L475-477, with B′ for item 6), Q6 (OP's B; FC L482-488 as A). The build-impact (1) note is FC L450-453 (adopted in OP c6) plus B8. (2) and (4) and §7's entry follow items 4, 5 and 7, and drop the old-deposit clause that Q3 deletes.

**SPEC L10139-L10150.** Options from OC, FC, OP and FP (Q2 C′ OC L120-202; Q3 D OC L285-288; Q4 FP (d) L163-168; Q5 OC L475-477 plus B′ for the item-6 choice; Q6 OP Q6 and FC L482-488). Replaces:

~~~~
> **J3-OPEN questions** (each spot is marked `<!-- J3-OPEN: Qn -->` in
> §5f and written as the recommended option; the TRACE rows that depend
> on one carry "J3-OPEN Qn" in their Gate column): Q1, `--held` and the
> hot seat's seed (review r4 M-7): A `@<L>` for a seatless parent, **B
> `@<h>` (recommended)**, C no form; Q2, which runner gets AT47 and which
> AT48 (walk J-A8; review r1 N1): A AT47 only when the held seats can
> sweep every compromised shape now, B AT48 only for `--held none`, **C
> AT47 whenever <R> is not empty plus AT48's lines per shape
> (recommended)**; Q3, relative locks in AT38 and AT39: A the design
> note's text, B such a shape is an EMERGENCY, **C a clause "A deposit to
> <shape> older than <n> blocks is open to them now: sweep it first."
> (recommended)**. **Build impact** (one `owed-to-build` line each in
~~~~

with:

~~~~
> **J3-OPEN questions** (each spot is marked `<!-- J3-OPEN: Qn -->` in
> §5f and written as the recommended option; the TRACE rows that depend
> on one carry "J3-OPEN Qn" in their Gate column): Q1, `--held` and the
> hot seat's seed (review r4 M-7): A `@<L>` for a seatless parent, **B
> `@<h>`, which speaks for the hot seat only (recommended)**, C no form;
> Q2, which runner gets AT47 and which AT48 (walk J-A8; review r1 N1): A
> AT47 only when the held seats can sweep every compromised shape now, B
> AT48 only for `--held none`, C AT47 whenever <R> is not empty plus
> AT48's lines per shape, **C′ C with AT48 printed whether or not <R> is
> empty, its first form for a relative lock the held seats have waited
> out, its "With <letters>" clause never naming a gone seat, and its
> `member` command's `--keys` left out when the seeds fill every seat
> (recommended)**; Q3, relative locks in AT38 and AT39: A the design
> note's text, B such a shape is an EMERGENCY, C a clause "A deposit to
> <shape> older than <n> blocks is open to them now: sweep it first.",
> **D the oldest deposit's case: a relative lock counts as waited out,
> and AT38 reads "can spend every deposit to <shape> older than <n>
> blocks now" (recommended)**; Q4, which plates carry a seed after
> `--destroyed` (*Carriers*): A a root-made seed's own ms1 plate counted
> unless a seat it fills is in `--held`, B never counted unless an
> `ms1@` item names it, C A plus a re-run line naming `--destroyed
> ms1@<i>`, C′ a seat in `--held` always a carrier and the uncertain
> plate a conditional line, **D B plus "a seat in `--held` is a carrier"
> and a counted-as-gone line naming `--held @<i>` (recommended)**; Q5,
> how `--held` reads its values: A one value, **B one or more values up
> to the next flag, a repeated `--held` merged into one list, `none`
> alone, checked first in step 2 (recommended)**, B′ as B but a repeated
> `--held` refused (the argument parser's, usage, exit 2), C an `@<i>`
> positional after `--held`'s value refused by its argv index; Q6, an
> addendum given without its base card: A a second AT79 text, for `hot`
> only, **B step 7 refuses every item but `mk1@<i>`, `card`, `journal`
> and the addendum's new seats, naming the base card (recommended)**.
> **Build impact** (one `owed-to-build` line each in
~~~~

**SPEC L10156-L10158.** FC L450-453 build note (adopted in OP c6); the positional clause is BEYOND B8. Replaces:

~~~~
> §5f *Invocation* (the positional split by `mr1`, `--card`,
> `--destroyed` one value per flag, `--held`, `--root-letters`,
> `--height`, `--time`, the global `--network`; no `--accept-tip`); rows
~~~~

with:

~~~~
> §5f *Invocation* (the positional split by `mr1`, `--card`,
> `--destroyed` one value per flag, `--held` (clap `num_args(1..)`,
> appended across repeats, never `required`; J3-OPEN Q5), the positional
> values never clap-`required` (so step 2's `--held` refusal, not clap's
> missing-argument text, answers a run whose every value follows
> `--held`), `--root-letters`,
> `--height`, `--time`, the global `--network`; no `--accept-tip`); rows
~~~~

**SPEC L10161-L10163.** CONSEQ. Replaces:

~~~~
> order*, steps 1 to 7, every refusal text and exit code (AT33, AT34,
> AT35, AT79, AT86, AT87, the item, value, seat and both-forms
> refusals); rows `fj3_refuse_*`;
~~~~

with:

~~~~
> order*, steps 1 to 7, every refusal text and exit code (AT33, AT34,
> AT35, AT79, AT86, AT87, the item, value, seat and both-forms
> refusals, the `--held` value and `none` refusals first in step 2 (Q5),
> the addendum refusal first in step 7 (Q6)); rows `fj3_refuse_*`,
> `fj3_held_*`, `fj3_addendum_*`;
~~~~

**SPEC L10169-L10173.** CONSEQ: the old-deposit clause is deleted by Q3. Replaces:

~~~~
> (4) mr-cli `lost-or-stolen` output: the tip line, AT36, AT37, AT38 and
> AT39 with the old-deposit clause (Q3), AT43, AT44 and the destroyed
> item lines, AT40, the sweep order, AT41, AT42 and the privacy form,
> AT45, AT46, AT49, AT50, AT51; rows `fj3_verdict_*`, `fj3_out_*`,
> `fj3_destroyed_*`;
~~~~

with:

~~~~
> (4) mr-cli `lost-or-stolen` output: the tip line, AT36, AT37, AT38 and
> AT39 (Q3, the oldest deposit's case), AT43 with the counted-as-gone
> line (Q4), AT44 and the destroyed
> item lines, AT40, the sweep order, AT41, AT42 and the privacy form,
> AT45, AT46, AT49, AT50, AT51; rows `fj3_verdict_*`, `fj3_out_*`,
> `fj3_destroyed_*`, `fj3_carriers_*`;
~~~~

**SPEC L23728-L23749.** As the status entry above, in the block's own (written) style. Replaces:

~~~~
**J3-OPEN questions** (the owner rules; each spot above is written as
the recommended option; the status block's entry "Fold J, slice J3"
gives the options):
<!-- J3-OPEN: Q1 --> Q1, `--held` and the hot seat's seed (review r4
M-7): A, `--held` also takes the seatless hot parent's letter as
`@<L>`; **B (written)**, `--held` takes `@<h>` for the hot seat's seed
(its device, its own ms1 plate or its parent), its parent's seat
counting too; C, no form: the hot seat is held only through its
parent's seat.
<!-- J3-OPEN: Q2 --> Q2, AT47 and AT48 (review r1 N1; walk J-A8): A,
AT47 only when the held seats sign a path open now of every
compromised shape, else AT48 alone with the design note's lead "you
hold no seed of the creator's: you cannot make a successor"; B, AT48
only for `--held none`; **C (written)**, AT47 whenever <R> is not
empty, and AT48's lines for each compromised shape the held seats cannot
sweep now, its lead "you cannot sweep <shape> now with the seeds you
hold".
<!-- J3-OPEN: Q3 --> Q3, relative locks in the verdict (AT38, AT39): A,
the design note's text alone ("… until <n> blocks after each deposit");
B, a shape whose earliest opening is relative is an EMERGENCY; **C
(written)**, the line goes on "A deposit to <shape> older than <n>
blocks is open to them now: sweep it first."
~~~~

with:

~~~~
**J3-OPEN questions** (the owner rules; each spot above is written as
the recommended option; the status block's entry "Fold J, slice J3"
gives the options):
<!-- J3-OPEN: Q1 --> Q1, `--held` and the hot seat's seed (review r4
M-7): A, `--held` also takes the seatless hot parent's letter as
`@<L>`; **B (written)**, `--held` takes `@<h>` for the hot seat's seed
(its device, its own ms1 plate or its parent), its parent's seat
counting too, and `@<h>` speaks for the hot seat only; C, no form: the
hot seat is held only through its parent's seat.
<!-- J3-OPEN: Q2 --> Q2, AT47 and AT48 (review r1 N1; walk J-A8): A,
AT47 only when the held seats sign a path open now of every
compromised shape, else AT48 alone with the design note's lead "you
hold no seed of the creator's: you cannot make a successor"; B, AT48
only for `--held none`; C, AT47 whenever <R> is not empty, and AT48's
lines for each compromised shape the held seats cannot sweep now, its
lead "you cannot sweep <shape> now with the seeds you hold", both only
when <R> is not empty; **C′ (written)**, C with AT48 printed whether or
not <R> is empty, its first form "you can sweep every deposit to
<shape> older than <n> blocks now" when the held seats' opening is now
to old deposits, its "With <letters>" clause never naming a gone seat,
and its `member` command's `--keys` left out when the seeds fill every
seat.
<!-- J3-OPEN: Q3 --> Q3, relative locks in the verdict (AT38, AT39): A,
the design note's text alone ("… until <n> blocks after each deposit");
B, a shape whose earliest opening is relative is an EMERGENCY; C, the
line goes on "A deposit to <shape> older than <n> blocks is open to
them now: sweep it first."; **D (written)**, the oldest deposit's case:
a relative lock counts as waited out, and AT38 reads "can spend every
deposit to <shape> older than <n> blocks now".
<!-- J3-OPEN: Q4 --> Q4, which plates carry a seed after `--destroyed`
(*Carriers*; walk J-E9, J-E11): A, a root-made seed's own ms1 plate is
counted unless a seat it fills is in `--held`; B, it is never counted
unless an `ms1@` item names it; C, A plus a line naming the re-run with
`--destroyed ms1@<i>`; C′, a seat in `--held` is always a carrier, and
the uncertain plate is a conditional line before AT43; **D
(written)**, B plus "a seat in `--held` is a carrier" and, for each
gone seat, a line naming the re-run with `--held @<i>`.
<!-- J3-OPEN: Q5 --> Q5, how `--held` reads its values: A, one value
(an `@<i>` after it is read as an ITEM); **B (written)**, one or more
values up to the next flag, a repeated `--held` merged into one list,
`none` alone, checked first in step 2; B′, as B but a repeated
`--held` is the argument parser's refusal (usage, exit 2); C, an
`@<i>` positional that follows `--held`'s value refused by its argv
index.
<!-- J3-OPEN: Q6 --> Q6, an addendum given without its base card
(*Seats and seeds of an ITEM*; AT79): A, AT79 gains a second text, for
`hot` only, naming the base card; **B (written)**, step 7 refuses every
item but `mk1@<i>`, `card`, `journal` and a seat ITEM of the
addendum's new seats, naming the base card.
~~~~

**SPEC L28600-L28612.** CONSEQ: §7's entry follows Q5 (synopsis, `none`) and Q6 (the addendum refusal), its exit-2 list in step 2's new order. Replaces:

~~~~
- `mr lost-or-stolen <mr1>… [ITEM …] [--card <mr1> …] [--destroyed ITEM
  …] [--root-letters <L>,<L>…] [--held <seats>|none] --height H --time
  T` (fold J, slice J3; owner, walk J-A2, J-E8) — triage of a lost,
  stolen, compromised or destroyed item, from the cards alone: the
  verdict per shape, the sweep order, both branches with the recommended
  one first, the label and journal lines, the successor's command, and
  what is assumed safe, as §5f gives them. It reads cards and writes
  nothing; the urge refuses nothing. **Exit codes**: 0 the triage
  printed (an EMERGENCY included); 2 a usage refusal (the argument
  parser's, a value that is no ITEM, AT35, an item both plain and
  destroyed, no ITEM, a bad `--held` value, AT33, AT34); 1 any other
  refusal (a card that does not decode, the not-linked refusal, a seat
  the card lacks, AT79, the hot-seat item, AT86, AT87).
~~~~

with:

~~~~
- `mr lost-or-stolen <mr1>… [ITEM …] [--card <mr1> …] [--destroyed ITEM
  …] [--root-letters <L>,<L>…] [--held <seats>…|none] --height H --time
  T` (fold J, slice J3; owner, walk J-A2, J-E8) — triage of a lost,
  stolen, compromised or destroyed item, from the cards alone: the
  verdict per shape, the sweep order, both branches with the recommended
  one first, the label and journal lines, the successor's command, and
  what is assumed safe, as §5f gives them. It reads cards and writes
  nothing; the urge refuses nothing. **Exit codes**: 0 the triage
  printed (an EMERGENCY included); 2 a usage refusal (the argument
  parser's, a bad `--held` value, `none` with another `--held` value, a
  value that is no ITEM, AT35, an item both plain and destroyed, no
  ITEM, AT33, AT34); 1 any other refusal (a card that does not decode,
  the not-linked refusal, an addendum given without its base card, a
  seat the card lacks, AT79, the hot-seat item, AT86, AT87).
~~~~

Run what you print: nothing printed.

---

## 9. `fj3_at48_member_runs` passes records where `member --for-spend` takes mk1 plates

**Call: FINDING, Important (B6).** Source: Found in this step; in neither report. The row is AT48's run-what-you-print row (J3-OPEN Q2). Its KIT_PLATES are `@0=B0r0 @2=<X0rec>`. TRACE defines `L<i>r<r>` and `<X0rec>` as records (TRACE L6091, L6171), and `member --for-spend` refuses a record as a key. So the row's printed command fails as printed, which the likelihood test grades Important. The fix uses HN's own mk1 plates, as J1's rows use B-plate (TRACE L6174-6180).

**TRACE row `fj3_at48_member_runs`.** BEYOND B6 (an Important finding of this step): as written the row passes records to `member --for-spend --keys`, which refuses them (check K3c, exit 1), so the row's printed command fails as printed. Old:

~~~~
| §5f | L23390 | "then sweep it with `mr member <c's strings> --network <net>" | (run what you print) `fj3_at48_text`'s command with E = 0, S = 0, THEIR_SEEDS = "<seed D's words>", KIT_PLATES = `@0=B0r0 @2=<X0rec>` and no KIT_SEAT_CHECKS: exit 0; its path list names @1's path with "your seeds sign it" | P | FJ3 | fj3_at48_member_runs | J3-OPEN Q2 |
~~~~

New:

~~~~
| §5f | L23390 | "then sweep it with `mr member <c's strings> --network <net>" | (run what you print) `fj3_at48_text`'s command with E = 0, S = 0, THEIR_SEEDS = "<seed D's words>", KIT_PLATES = HN's mk1 plates for seats @0 and @2, round 0 (the plates the `mk encode` commands of HN's "kit mk1 plate for seat @0" and "@2" lines print; Bob's kit, heir:D, holds both), one quoted value each and no KIT_SEAT_CHECKS: exit 0; its path list names @1's path with "your seeds sign it" | P | FJ3 | fj3_at48_member_runs | J3-OPEN Q2 |
~~~~

Run what you print:
- K3c, the row's form on N′ (`--seeds "<C>" --keys "@0=<record>" "@2=<record>"`): exit 1, "mr: record 1: `member --for-spend` takes mk1 plates as keys; a `[fingerprint/path]xpub` record is a key only in `create`, `upgrade` and `verify`, …".
- K3/K6b, the same with mk1 plates (minted with `mk encode` from the stubs `member` prints): exit 0.
- HN's own run was not made (HN is not built in this tree).

---

## BEYOND: choices beyond both step-2 reports (for Brian)

- **B1** (item 4) The counted-as-gone line's re-run is <rerun>: "adding `--held @<i>`", or "with `--held @<i>` in place of `--held none`" when the run's `--held` is `none`. Both reports print "with `--held @<i>`". That wording is ambiguous between replace and append, and an append to `--held none` is the `none` refusal (exit 2). Rows `fj3_destroyed_rerun_adding_held` and `fj3_carriers_held_signer` run both forms.
- **B2** (item 7) AT79 is left unchanged; OP's rewording is not applied, because it lets `hot` through on an addendum whose given base card has no hot seat. `fj3_refuse_at79` gains that case.
- **B3** (item 7) In the addendum refusal, "the hot seat" becomes "this chain's hot seat, if it has one".
- **B4** (item 4) In AT50's <source> for a root-made seed, ", or its own ms1 plate where a kit other than the creator's holds one" is left out when that plate is given with `--destroyed`. Without this it points to a plate the run just named destroyed, which is the latent-pointer class FP (c6) fixed for the root plate. Row `fj3_at50_source_root_plate` pins it.
- **B5** (item 4) `fj3_at50_source_root_plate` gains `--root-letters B,D`. Without it B is not root-made: its one plate (ms1@0) is destroyed and its signer too, so B is gone and the row's pin is false.
- **B6** (item 9) `fj3_at48_member_runs` uses mk1 plates in place of records. Important: as written, its printed command exits 1 (K3c).
- **B7** (item 5) Step 2's echo rule says "either case", matching the positional split's "`mr1` (either case)". A second `none` (`--held none none`, or `--held none --held none`) is "another `--held` value" and is refused.
- **B8** (items 5, 8) The build note says the positional values are never clap-`required`. Otherwise clap's missing-argument text pre-empts step 2's `--held` refusal when every value follows `--held`, which is the exact slip Q5 exists for.
- **B9** (items 1, 3, 4) New rows and fixtures in neither report: `fj3_held_hot_seat_not_parent` (Q1's sentence had no row), `fj3_verdict_sweep_order_now_first` with fixture NS (the tie OC (b) writes had no row that can fail on it: in N the open-now shape is also shape 0), `fj3_destroyed_rerun_adding_held` (run what you print for B1), and fixture NA for `fj3_verdict_relative_before_absolute` (neither report gave one). `fj3_carriers_held_signer` moves from S1P (OC; OP L218-221 dropped it, wrongly saying S1P does not exist: it is a J1 fixture, TRACE L6145, but not in J3's fixture list) to N1P, where it also runs `fj3_destroyed_never`'s printed re-run.

## Residuals (Minor, not merged; FOLLOWUPS `deferred-minor` if Brian agrees)

- When a *different* holder runs the re-run ("adding `--held @<i>`" to the first runner's command), MERGE gives the union of both people's seats. The gone count is then right, but AT37, AT48 and AT50 speak to that union as "you". The tool fails closed: no wrong card and no failing command.
- Pre-existing, outside the J3-OPEN items, not graded here: on `fj3_at48_r_empty`'s run (a retired card given positionally, its old seed named plain) AT41 still prints, and its <list> (the compromised seats of the live chain) is empty, so it reads "… then make a successor replacing seats ". AT41 has no form for an empty <list>. A reviewer should grade it.
- FP's residuals stand as FP gives them: AT46's "(as counted)", and the root-made hot-only parent that cannot be named in `--held`. OP's optional placement of the counted-as-gone line before AT43 is not taken.

## Machine checks

Binary `target/debug/mr`, `mr 0.1.0-dev (a2acd0c4)`. Fixture N′ is the checker's (`/scratch/code/shibboleth/mr-check-scratch/fx/N.sh`: TRACE's N shapes, seeds B, C, F, card digest `dfff4792e30fd574`). mk1 plates were minted with `mk encode --xpub … --origin-fingerprint … --origin-path … --policy-id-stub 9229657a --policy-id-stub 3b7d256c` (the stubs `member`'s record refusal prints). Tip `--height 1000000 --time 1900000000` (= `m11_common::TIP`, TRACE's H and T). Words, records and plates are elided. The base command is `mr member <N′> --network testnet --shape 1 --epoch 0 --slot 0 --for-spend --height 1000000 --time 1900000000` plus:

- K1 `--seeds "<B>" "<C>" "<F>"`: exit 0; "path @0: your seeds sign it; open now", "path @1: your seeds sign it; opens 328 days after each UTXO confirms".
- K2 `--seeds "<C>" "<F>"`: exit 1; "warning: seat @0, letter B: missing", "mr: seat @0, letter B: no seed and no plate given: give seat @0's seed with `--seeds` or its mk1 plate with `--keys`; kits that do not hold seat @0's seed hold its mk1 plate; a set made without kits has an extra mk1 plate for seat @0, stored with another seed's ms1 plate (§1a): ask for a copy (an executor-mode heir's kit holds none: its executor's kit does)".
- K3 `--seeds "<C>" "<F>" --keys "@0=<B plate>"`: exit 0; "path @0: nothing you gave signs it: it needs @0; open now", "path @1: your seeds sign it; opens 328 days after each UTXO confirms". K3b, the plate bare (`--keys "<B plate>"`): exit 0, the same lines.
- K3c `--seeds "<C>" --keys "@0=<B record>" "@2=<F record>"`: exit 1; "mr: record 1: `member --for-spend` takes mk1 plates as keys; a `[fingerprint/path]xpub` record is a key only in `create`, `upgrade` and `verify`, and confirms a seed in `member` and `address`: give the seat's mk1 plate (`mk encode` mints it from the record, …)".
- K4 `--seeds "<B>" "<C>" "<F>" --keys`: exit 2; "error: a value is required for '--keys <mk1…|records>...' but none was supplied".
- K5 `--seeds "<B>" --seeds "<C>" "<F>"`: exit 0; "seed 1 read as English", "seed 2 …", "seed 3 …", the member printed (a repeated `num_args(1..)` flag appends).
- K6 `--seeds "<C>" --keys "@0=<B plate>" --keys "@2=<F plate>"`: exit 0. K6b, one `--keys` with both plates: exit 0.
- K7 `--epoch 0` given twice: exit 2; "error: the argument '--epoch <E>' cannot be used multiple times".
- K8 `--seeds "<C>" --keys "@0=<record>" "@2=<record>" @1`: exit 2; "mr: `--keys` value 3: a binding is `@i=KEY`" (the variadic flag took `@1`).
- K9 `mr member <N′> --network testnet --shape 1 --epoch 0 @2 --slot 0 --for-spend …`: exit 2; "error: a card argument is not an mr1 string (not echoed); a card is its mr1 strings, and epoch and slot are named flags (--epoch E --slot S)".
- K10 `mr create --help | grep -c -i -- addendum`: 0.
- K11 `mr lost-or-stolen --help`: exit 2; "error: unrecognized subcommand at position 1 (not echoed)".
- F1-F3: item 3 (NA, NS, NA's lock at member (0, 0)).
- The CLI's own clap shapes: `crates/mr-cli/src/seat.rs:32` (`--seeds`, `num_args = 1..`) and `:81` (`--keys`, `num_args = 1..`), both `Vec<String>`, whose default action appends; `common.rs:2061` reads `ArgAction::Append` for one-value flags.

**Not machine-checkable** (and why): every `mr lost-or-stolen` output, refusal and re-run (the verb is not built, K11); the Q6 rows (no `--addendum-to` in this tree, K10); HN's forms of the AT48 command (HN is not built here: its command has the shape of K3b and K1). AT47's `create --supersedes` commands are J2's and unchanged by these items.

author: Opus, high
