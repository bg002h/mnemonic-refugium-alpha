# J2-PLAN-OPEN Fable architect, slice S2 (Q3, Q8, Q9, Q10)

Brief: `coordinator/briefs/plan-fold-j2-open-fable-slice.md`. Independent
decisions on the frozen J2 spec's terms and the code (`d7447993` base, J1
built); questions and author recommendations as they stood at `6fae6c0a`.
Worktree head at start: `4cbebc71` (S1 done and folded; Q2/Q11/Q12 not
revisited here). Opus comparison is a separate last pass, written after
every decision below.

## Progress

- Done: Q3, Q8, Q9, Q10, Opus comparison. Complete.

## Q3: the fixture for a successor whose only kept root-made seat is `@<h>`

**Options.** A (author's recommendation): fixture RHB (a `--root -`
first card, root FX5 {B}, `--seat-map hot,C,B`, hot @0 with its parent B
at @2) and its room successor RHBR (shapes on @0 and @1 only, `--seeds
"<FX5.B words>" --root-letters B`), and the row
`fj2_t21_hot_seat_only_kept` (`fj2_t21.rs`, home K): "RHBR: exit 0; no
line beginning "before you engrave this card"; no kit notes line
beginning "rehearse yearly, on the offline computer: `mr child --check
--network testnet MR1_CARD`, typing in turn"". B: another fixture the
owner names. C: no row (code review only).

**Pick: A.**

**Why.**
1. The case is a spec rule, so it owes a row (one spec rule = one TRACE
   row): §5e *The move check T21 on a later card* names it in so many
   words ("When the only root-made seat the new card keeps is `@<h>` (a
   room successor that drops `@<p>`, *Dropping a seat*), AT28 does not
   print: no root letter is on the card, so its run would exit 1"), and
   the rehearsal line's trigger excludes it ("keeps a root-made seat
   other than `@<h>` (as AT28 counts one)"). FOLLOWUPS `(10) r1-open
   `@<h>`` makes the row conditional only on the case existing. C is
   out.
2. The case exists, machine-settled at `d7447993` (installed `mr
   0.1.0-dev (d7447993)`), not taken from the author's word. I minted
   the records with a throw-away crate on mr-codec (removed) and ran, in
   a scratch dir off `/tmp` (removed):
   - **RHB** as printed, less `--root-first-card` (J2's usage gate, not
     in the binary; it changes no card) and plus the tip
     `--height 1000000 --time 1900000000` (`tip_args("testnet")`, which
     `run_create` adds to every fixture; the plan's 5 fixture command
     lines all omit it), stdin FX5's words, an empty line, the empty
     passphrase twice, then `Alice's phone`: **exit 0**; stdout "root 1
     makes seat @2", "hot child: child 24/0 of seed B, … letter I",
     "seat @0 (letter I): the hot child's own key", "seat @2 (letter B):
     child of root 1"; one 87-character string. So `create` accepts a
     hot seat numbered below its parent's on a `--root -` first card.
   - **RHBR** as printed, less `--root-letters B` (J2's flag) plus the
     same tip, `--supersedes` RHB's string, `--keys @1=<C1r1>`
     (`[b5120337/270028'/1'/33']tpub…`), stdin `Alice's phone`:
     **exit 0**; stdout "seat @0 (hot): child 24/0 of B (letter I)
     kept, round 1: a new key from the same child" and "seat @2 (letter
     B): dropped by this card"; stderr the kept-hot-child warning. So a
     room successor may drop `@<p>` (it is the highest seat, so AT89's
     lower-seat refusal does not fire) with the parent's words in
     `--seeds`.
3. The fixture is the spec's case exactly, checked rule by rule:
   `--root-letters B` passes AT87c (B is seat @2 of the `--supersedes`
   card, which is a card given); the live chain's root-made seats are
   @2 (letter B) and @0 (the hot seat, its parent filling root-made @2);
   RHBR keeps @0 alone, so <kept root letters> is empty; AT22 needs
   `--root -` (not given); AT29 never names `@<h>`; AT26b prints only on
   `--supersedes --root -`. Expected on the J2 build: exit 0, no AT28,
   no rehearsal line, which is the row's text. The two prefixes the row
   asserts absent are the spec's verbatim openings of AT28 and of the
   rehearsal line, and both have positive rows elsewhere at K, so the
   negative row cannot pass by a renamed line alone.
4. B has nothing to carry: a fixture the owner names would have to
   reach the same shape (a root-made parent at a seat above the hot
   seat, dropped by a room successor), and A's is the smallest one.

**Text/behaviour.** The fixture, row name, file and home exactly as the
Q3 block prints them (RHB with `--root-first-card`, RHBR with
`--root-letters B`; the harness adds the tip). The plan fold adds the
TRACE row, the fixtures and the test; the FOLLOWUPS `(10) r1-open
`@<h>`` line stops saying the build "stops to ask for the fixture" and
names RHB/RHBR and the row (r1-KP N2 noted the same). Optional
strengthening, Minor, the fold's call: the row may also assert stdout
holds "seat @2 (letter B): dropped by this card", pinning that the run
is the `@<p>`-dropped case and not some other exit-0 path; I would add
it, but A stands without it.

**Consequence.** A successor that drops the hot seat's root-made parent
gets a row proving `mr` stays silent where the spec says a check would
fail as printed; nothing a holder sees changes. Not a C/I: no printed
command, no wrong result.

**Transparency.** FOLLOWUPS:3744 (a line I grepped for the `(10)
r1-open `@<h>`` build line) records "Decided J2-PLAN-OPEN Q3 = A (Opus
architect …)". I had not read the Opus report; the decision above was
formed on the spec and the measurements, but I note the leak.

## Q8: AT21's and AT18's added-seat letter from `--seeds` at step 7

**Options.** A: at step 7 an added seat's letter comes from `--seat-map`
and `--word1` only; a seat only `--seeds` names is "named nowhere" (AT21
(2) fills it with an ordinary seed; AT18 line 2 prints AT76's no-letter
form). B (author's recommendation; built in step A's `step7_letters`):
step 7 also reads `--keys` (with `--keys-file`) and `--seeds` into a
report that is dropped; nothing prints, no stdin is read, a value that
does not read names no letter, and their refusals stay the later steps'.

**Pick: B.**

**Why.**
1. The spec decides it. §5e *AT21*, *Letters* (L22407-22409) reads an
   added seat's letter "from its `--seat-map`, `--seeds` or `--word1`",
   and *No room* line 2 (L22640-22641) repeats the list for AT18's
   AT76 lines; §5d step 8 itself reads "each new addendum seat's letter
   … from `--seeds` and `--word1`". The plan follows the spec where they
   disagree (CLAUDE.md). A would need a spec erratum, and r3 M2 is a
   deferred Minor about mechanics, not a design defect in the list.
2. A would give wrong advice in the common case. On J1's cards a new
   seat's letter is given by `--seeds` as often as by `--word1`
   (`fj1_add.rs`: 3 uses each; the fixtures' helper adds the hot
   parent's words by `--seeds`), and an heir's own words are the
   natural input when the heir is present. Under A, `create
   --addendum-to CARD --root - … --keys @3=KEY --seeds "<heir words>"
   --role bob=heir:D` would print AT21 (2) with "make the new root with
   letters E" (the heir's seat left to "an ordinary seed at F") and AT18
   line 2 would print the heir's AT76 in its no-letter form: a plan for
   the next card that leaves the heir's seat off the new root, against
   the spec's list. AT21 refuses the run either way, so neither option
   changes what is made; B keeps the printed plan right.
3. B's mechanics hold on the code's terms. A seed names a seat only
   through the key it derives, so the seed read needs the keys: the
   built reader calls `a.keys.read_typed` / `read_no_fingerprints`,
   which is `keys::read("--keys", &self.keys, self.keys_file.as_deref(),
   r)` (d7447993 `crates/mr-cli/src/seat.rs:240-276`), so `--keys-file`
   is read too; `seedrun::read` reads `--seeds` and `--seed-language`.
   Neither `--keys`, `--keys-file` nor `--seeds` has a stdin form
   (`create --help`: plates or records; a file; plates or words), so
   AT21's "nothing is read from stdin" stands. The order
   (`--seat-map`, else `--word1`, else the seed deriving the seat's
   key) is `RunLetters::of_seat`'s, the same step 8 uses, so step 7 and
   step 8 cannot name different letters for one seat.
4. Edge I followed to its end: a run whose sources conflict (a
   `--seat-map` item and a seed naming different letters for one added
   seat). Step 7 prints AT21 with the `--seat-map` letter; option (1)'s
   re-run without `--root` meets the step 8 `--seat-map` refusal
   (L22304). The same happens under A, nothing is made, and it needs
   two unusual choices on one addendum (both sources, and `--root -`):
   Minor by the likelihood test, not a reason to change the pick.

**Text/behaviour.** No spec change. The plan's step A text and code
stand as built (`step7_letters` and its doc comment "its `--seat-map`
item, else its `--word1`, else the seed in `--seeds` that derives its
key in `--keys` … the keys and seeds go into a report that is
dropped"). One wording fix in the Q8 block's option B for the answers
fold: "reads `--keys` and `--seeds` from the command line" should read
"reads `--keys` (and `--keys-file`) and `--seeds`", which is what the
code does. FOLLOWUPS r3 M2 closes as decided by Q8 = B. Rows: none
(every AT21 row names the added seat by `--word1`); a row with the
added seat named by `--seeds` alone would pin this and is cheap (the
author measured RH's addendum so: "filled by the new root's child at
F"), but it is not owed by a spec rule, so I leave it to the fold.

**Consequence.** A holder who adds an heir with `--seeds` alone sees
AT21 and AT18 plan the heir's seat on the new root, as the spec says;
nothing is read from stdin and no new refusal appears. Not a C/I.

## Q9: an addendum given `--root -` that adds no seat

**Options.** A (author's recommendation; built in step A): AT21 prints
as for any run: option (1) keeps its words ("give the new seat an
ordinary seed at a free letter (<free letters>)"), option (2) takes the
spec's no-added-seat forms (the `<file>` clause without "with the new
person's seat added …"); when no letter is fresh as well, "(<free
letters>)" prints as "()" and, given `--root-letters`, option (2) ends
in *Letters short* for the seats of <R>. B: with no added seat and no
fresh letter, AT17 for the first seat of <R> in place of AT21.

**Pick: A.**

**Why.**
1. The spec already covers the no-added-seat run inside AT21: *Letters*
   ends "with none, the words " with the new person's seat added as
   seat @<s>, filled by the new root's child at <L+>" are left out"
   (L22423-22426). So AT21 is the refusal the spec gives this run; only
   its no-fresh-letter sub-case is undecided, because *No fresh letter
   at all* (L22474-22476) names "the first seat the addendum run adds",
   and there is none.
2. That rule's own reason decides the sub-case against B. It reads:
   "AT17 for the first seat the addendum run adds prints in place of
   AT21 (an addendum then cannot add a seat either way)". AT17 replaces
   AT21 because the addendum is doomed without a fresh letter. An
   addendum that adds no seat needs no letter (*Fresh letters*: only a
   replacement's new letter, an added seat's letter and a new hot
   parent's must be fresh), so it is not doomed: dropping `--root -` is
   the whole fix, and that is exactly option (1)'s command ("run `mr
   create --addendum-to <card strings> <chain flags> …` without
   `--root`", "…" this run's line less `--root -` and
   `--root-first-card`). Advice lens: that re-run is a J1 addendum over
   live seats and passes. Under B the holder reads AT17 for a seat of
   <R>, "no letter is fresh for seat @<i> … The way out is a new seed
   set: see `mr procedure a-new-set-when-letters-run-out`", a remedy
   that sends them to a full move for a run one flag away from working.
   B is a wrong remedy; A is an untidy one.
3. What A prints wrongly is cosmetic: "give the new seat an ordinary
   seed at a free letter ()" names a seat the run does not add and an
   empty list. Nothing is read from stdin, nothing is made, and every
   command it prints runs. Likelihood test: the sub-case needs `--root
   -` on a shape-only addendum (a root is given to make a person's seed,
   and no person is added) and a chain whose cards name every letter B
   … P in a seat map or bundle list; both unusual, the tool refuses and
   names the problem, no printed command fails. Minor, as r3 M3 was.
4. B also invents a form the spec does not give ("AT17 for the first
   seat of <R>"), and <R> may be empty (no `--root-letters`, or every
   root letter on retired cards), where B has no seat to name either.

**Text/behaviour.** No spec change; the plan's step A stands as built
(AT21 with the spec's forms, "()" when no letter is fresh, *Letters
short* over <R> with `--root-letters`, the "run this command again with
`--root-letters`" form without it). r3 M3 stays a deferred Minor whose
fix, if any, is a spec wording for option (1) with no added seat
("without `--root`" alone, no "new seat" sentence): owning phase the
wording review, not this plan. Rows: none owed; a row for the plain
no-added-seat run with `--root -` (exit 1, AT21, `<file>` clause without
the new person's words) would pin the spec's "with none" branch cheaply,
the fold's call.

**Consequence.** A holder who gives `--root -` to a shape-only addendum
is told to run it without `--root`, which works; in the rarest case they
also see an empty "()". No card, no wrong command. Not a C/I.

## Q10: a `--role` value that does not parse, read at step 7 or 8

**Options.** A (author's recommendation; built in steps A and N,
`run_roles`): steps 7 and 8 read every `--role` value that parses and
leave the rest to step 10's refusal, unmoved. B: refuse a value that
does not parse at step 7 or 8, with step 10's text.

**Pick: A.**

**Why.**
1. The spec's step order is a ruling, and it puts the role refusal at
   step 10: §5d *What `create` checks, in order* ("each step refuses …
   before the next runs"; step 10 "Today's `create` checks in today's
   order … seeds; roles; the sibling question"), and §5e *the J2 steps*
   lists what steps 7 and 8 add and names no role refusal. B adds a
   refusal to steps 7 and 8 that the spec does not give; that is a spec
   erratum, not a plan choice, and the plan follows the spec.
2. Measured at `d7447993` (the text A leaves in place): `mr create
   --network testnet --height 1000000 --time 1900000000
   --template-preset owner-heir --delta-blocks 52560
   --no-other-cards-on-these-paths --role alice=creator:A --role
   bob=hier:B` (no keys, stdin closed): exit 1, "mr: `--role` value 2:
   unknown role (creator, heir, cosigner or helper); write `--role
   NAME=ROLE[:LETTERS]`"; `bob heir:B` gives "no `=` after the name";
   both print before the keys refusal and read no stdin. So a run that
   passes steps 7 to 9 still meets the role refusal before any prompt.
3. Advice lens, A followed to its end on a later card. (a) Addendum
   with `--root -` and an heir role that does not parse: step 7 prints
   AT21 with that heir's added seat classed as "an ordinary seed at
   <L+>" and its letter left out of "make the new root with letters …"
   (or, with <seats> empty too, AT18 in place of AT21). Option (1)'s
   re-run without `--root` meets the role refusal at step 10, the
   holder fixes the typo, and the addendum proceeds. Option (2), if
   followed before any re-run, has the holder make a root without the
   heir's letter and an ordinary seed for the heir, then run the
   successor command, which carries the typo in its literal "…" and is
   refused by step 10's role text before the root prompt; fixed and
   re-run, it makes a valid card whose heir seat holds the ordinary
   seed the plan told them to make. Different from the spec's intended
   plan, never a wrong seat binding, never a command that fails as
   printed (the "…" is the holder's own line). (b) Successor with
   `--root -` (step 8): AT22's <replaced seats> may drop that seat, so
   AT22 takes its other form, or the empty form; the run is refused
   either way, and the next run meets the role refusal. (c) AT18 line 2
   and AT29: a missing AT29 line for an heir whose role did not parse;
   the successor run prints it at its own step 10 once the role is
   fixed. Likelihood test: fails closed every time, no printed command
   fails as printed, and each path needs a `--role` typo plus `--root
   -` on a later card (plus choosing option (2) for the costly one):
   Minor.
4. B's gain is one refusal earlier for a typo; its cost is a step
   order the spec does not have, and on a `--supersedes --root -` run
   it would put today's role text before AT22, where the spec says AT22
   is "still before any prompt" and step 10 follows. The author's "no
   refusal moves" is the spec's principle, not a convenience.

**Text/behaviour.** No spec change. The plan's `run_roles` (step N) and
step A's role reading stand as built: `mr_codec::kits::parse_role` over
each value, those that parse kept, the rest left to step 10's refusal
in today's text and place. Rows: none owed (no spec rule names the
case). If Brian prefers B's friendlier order, it is a spec erratum on
§5e *the J2 steps* (steps 7 and 8 gain "a `--role` value that does not
parse is refused first, with step 10's text") and a one-line plan edit
(`run_roles` returns the error); I do not recommend it.

**Consequence.** A holder with a role typo on a later card sees the
later-card refusal first and the typo second; nothing is made, no
command fails as printed, and the worst path costs a root plate made
with one letter fewer than intended, which the next run names. Not a
C/I.

## Opus comparison (read after every decision above was written)

`design/agent-reports/plan-fold-j2-open-opus.md` Q3, Q8, Q9, Q10, and
the plan's `ANSWERED` lines (plan L355, L430, L443, L457).

| Q | Fable | Opus | Plan folded | Verdict |
|---|---|---|---|---|
| Q3 | A | A | A | **AGREE.** Same fixture and row. Opus took the measurement from the author's M6 ("both measured (M-Q3a)"); I re-ran RHB and RHBR at `d7447993` myself (Q3, why 2) and checked the fixture against AT87c, *Dropping a seat*, AT22, AT29 and AT26b rule by rule (why 3). Opus adds that the row pins the spec's outcome rather than the code's `@<h>` exclusion and leaves that branch to the whole-diff review; I agree, and my optional "dropped by this card" assertion is the cheap half of the same point. |
| Q8 | B | B | B | **AGREE.** Same reason (the spec's three-source list; A would call an heir added with `--seeds` alone "named nowhere"). I add the code reading: the dropped report goes through `keys::read` with `keys_file`, so `--keys-file` is covered and the Q8 text's "from the command line" should say so; and that no key or seed flag has a stdin form. |
| Q9 | A | A | A | **AGREE.** Opus: AT21's trigger is the flag pair and option (1) tells the holder what to do. I add the decisive reading of the exception's own parenthetical ("an addendum then cannot add a seat either way" is false here) and that B's AT17 remedy ("a new seed set") is wrong advice where dropping `--root -` suffices. |
| Q10 | A | A | A | **AGREE.** Same reason (the spec places the role refusal at step 10; B moves it). I add the measured today's text and order at `d7447993`, the three advice-lens traces to their ends (the costliest: a root made with one letter fewer, named by the next run), and that B is a spec erratum, not a plan choice. |

No DIFFER. No Critical or Important in this slice. NEEDS BRIAN: none
(every question decides on the spec's terms; Q10's B is noted as an
erratum he could still prefer, not as a question I could not decide).

## Housekeeping

- Scratch: a throw-away crate `scratch-j2-s2-fable-keys` (mr-codec,
  `CARGO_TARGET_DIR` = the J1 build worktree's target) to mint the three
  `[fp/path]tpub` records, and its `run/` dir with RHB.shapes,
  RHBR.shapes and the outputs: both removed, with the crate's artifacts
  in that target; `mr-fold-j1-build` shows no dirty file. The plan at
  `6fae6c0a` was read from a copy in the session scratchpad.
- Nothing edited but this report. Plan, spec, TRACE and FOLLOWUPS
  untouched.
