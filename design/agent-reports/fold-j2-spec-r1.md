r1: 1C/15I/16M/2N

# Fold J slice J2 spec, review r1 (independent, adversarial)

Reviewer: Opus, high effort. Read-only on `spec/fold-j2` at `1f806935`; scope `git diff a93c86aa..HEAD` of SPEC, TRACE, PROCEDURES, plus the FOLLOWUPS entries named in the brief. §5d is byte-identical to `a93c86aa` (checked by diffing the section). The J1 build does not exist, so J1 behaviour is read from J1 text. Code facts below were read from `crates/` at head (clap definitions, `keys.rs`, `child.rs`, `verify.rs`, `error.rs`, `root_procedures.in`).

**Answer to the one question: no.** One Critical: a new root at a successor can silently keep an old-root seed. Fifteen Importants: five are Sonnet-proof gaps where the spec contradicts itself or leaves a case undecided (I1, I2, I6, I13, and I5 deferred to the build), and several printed commands fail as printed (I7, I8, I9, I15).

Fold accounting: findings from the J2-OPEN fold `3d90cf06` (Opus high) are I5, I14, and parts of I4 and I13 (AT87c and AT26b carry the defect forward), plus M10. M13 is pre-existing. Everything else comes from the author commit `ca57cac9` (Opus high).

---

## Critical

### C1 [design] [author ca57cac9]: a privacy replacement passes as "replacing" a root-made seat, so a new root can sit beside an old-root seed
**Where:** SPEC:21770-21778 (*Roots on a later card*, "A new root at a successor": "each is in `--replace`, or is left out …"); AT22's fills, SPEC:22070-22073 ("<kept seats> those of them the successor keeps (… and not in `--replace`)"); *What `create` checks: the J2 steps*, step 7 ("AT22 when … a root-made seat is kept").

**Failure:** J1 lets `--replace @<i>` with the seat's old letter be a **privacy replacement**: the same seed at a new round (§5d *Which replacement `create` read*). §5e treats every seat in `--replace` as replaced. Here is a run, the owner's walk J-F4 situation: chain RN (root FX1 made B at @0 and heir Bob's D at @1). Alice runs `create --supersedes RN … --root - --root-first-card --root-letters B,D --replace @0 --word1 @0=E1 --replace @1 --word1 @1=<D's own word 1> …`, stdin a new root {E}, because Bob does not want a new plate. Taken literally, the spec gives these results:
- AT22 does not fire: neither seat is "kept".
- AT26b prints "root-made seats @0 and @1".
- T10 passes, since the new root is new.
- The card is made, with @1 still FX1's child D at round 1, beside new root E.

That is exactly what O22 and AT22 refuse with no override: "a successor that keeps any root-made seat takes ordinary seeds", and "the old root's letters stay retired" (design note §3.3). In the stolen-root case (R-Q12) whoever holds the old root still derives D's new key. This is an unmet guarantee with no refusal, so the likelihood test cannot lower it.

**Fix text:**
- In *A new root at a successor*, replace "each is in `--replace`, or is left out" with "each is in `--replace` as a seed replacement (a new letter; a privacy replacement keeps the old root's seed), or, for `@<h>`, in `--replace` with `@<p>` a seed replacement; or is left out".
- In AT22's fills, replace "and not in `--replace`)" with "and not in `--replace`, or in `--replace` as a privacy replacement, or, for `@<h>`, whose `@<p>` keeps its seed)".
- AT22's check runs in step 8, right after the letters are read (it needs each replaced seat's letter), still before any prompt. Say so in step 7 and step 8 of *the J2 steps*.
- Add row `fj2_at22_privacy_replacement`: RB, `--supersedes RB --no-other-addenda --root - --root-first-card --root-letters B --seat-map B,C,D --replace @0 --word1 @0=FX5.B1 --keys @0=FX5.B0r1 @1=C1r0 @2=D2r0` (roles as RB), stdin `root_with_letters("E")`. Expected: exit 1, AT22 with <kept seats> "@0".

---

## Important

### I1 [design] [author ca57cac9]: AT21 runs before the `--shapes` file is read, but its text needs the seats the addendum adds
**Where:** SPEC:21977-21980 ("in step 7 … before the `--shapes` file is read"); SPEC:22362-22364 (J2 step 7: "first AT21 … then the `--shapes` file read as today").

**Failure:** The following parts of AT21 all need "each seat the addendum run adds, `@<s>`":
- part 4a;
- the Letters bullet: the added seat's letter and role, and <L+>;
- the <file> clause ("added as seat @<s>");
- "No fresh letter at all" ("AT17 for the first seat the addendum run adds").

§5d defines those seats only through the addendum's shapes ("1 + the highest card seat any of its shapes maps"). Before the file is read, Sonnet cannot compute `@3` in `fj2_at21_text`, and the spec and the row contradict each other.

**Fix text:**
- At SPEC:21979, replace "in step 7 of *What `create` checks* before the `--shapes` file is read" with "in step 7 of *What `create` checks*, right after the `--shapes` file is read and σ_base computed, before no room (AT18); nothing is read from stdin".
- In the J2 steps, step 7 becomes: "`--addendum-to` only: the `--shapes` file read as today, σ_base computed; then AT21 when `--root -` is given (or AT17, when no letter is fresh); then no room (AT18 in full)."

### I2 [design] [author ca57cac9]: AT80 refuses the hot form of AT21 (2)'s command, and the source rule for a new root is undecided
**Where:** SPEC:21961-21965 (H-S's new-root source line: "give no seed and no records for it"); J1 §5d step 9 (AT80 "with neither source", where the source is "seed <X> in `--seeds`, or the new child's records") is not amended by *the J2 steps*.

**Failure:** `fj2_at21_hot_parent_root_made` runs the printed command, which has `--replace @2 --hot-child <P'>:24 --first-hot-child <P'>` and no seed or records, and expects exit 0. By J1 step 9, AT80 fires (exit 1), and it fires before step 10, where the root is read. So the printed command fails as printed, or Sonnet must invent an exception.

**Fix text:** add to *The new-root form*:

> "In a `--supersedes` run given `--root -`, step 9's AT80 does not fire for `--hot-child <P'>:<len>` when `<P'>` is the letter the run's `--seat-map` gives `@<p>`: the new root derives that child after the roots are read (step 10). Right after the mask checks of step 10, if no root's mask lists `<P'>` and neither source is given, AT80 fires then, in its parent-replaced form."

Add the case to `fj2_at21_hot_parent_root_made`, and add a negative row: the same run with a root whose mask lacks `<P'>` gives exit 1 and AT80.

### I3 [design] [author ca57cac9]: with two roots, AT28 and the successor's rehearsal line check only one root
**Where:** SPEC:22076-22093 (AT28: "with the root plate out, run `mr child --check …`; it must pass"); SPEC:22111-22126 (rehearsal: "typing the plate of the root that made letters <letters>", <letters> being all of `--root-letters`).

**Failure:** A set made with two roots (fold I supports it; fixture J3b is FX3 {B,C,D,G,H} with FX4 {E,F}) gets one rehearsal line naming "the root that made letters B, C, D, E, F, G and H". No such single plate exists. `mr child --check` with FX3 checks only FX3's mask (`child.rs` selects mask letters) and exits 0, so FX4 is never rehearsed or move-checked, and the line reads as passed. A forgotten root-2 passphrase then goes undetected. This does not fail closed, so it cannot be Minor. It was recorded as Minor in `fold-j2-open-architect-opus.md` Q1.

**Fix text:**
- AT28: "… with each root plate of this set out in turn, run `mr child --check --network <net> <new card strings> <chain cards>` once per root plate, typing that plate at its prompt; each run must pass …"
- Rehearsal line: "… typing each root plate of this set in turn (together they made letters <letters>; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory), each run must exit 0 …"
- Row: a J3b-made card's carry-over successor, its rehearsal line run once per root, each exit 0.

### I4 [design] [author ca57cac9; extended by fold 3d90cf06] (re-grades F3 and ratify nit 1 from deferred-minor): "the line … in your first card's kit notes" is wrong after a new-root successor and ambiguous with two roots, and following it silently bypasses AT22 and AT28
**Where:**
- `--root-letters` help, SPEC:21806-21810;
- the required-with-`--root` usage text, SPEC:21811-21815;
- AT87c, SPEC:21826-21839;
- AT26b, SPEC:21843-21853;
- AT21 "Without `--root-letters`", SPEC:22045-22051;
- the pages, SPEC:22267-22271 and 22308-22313.

**Failure:** After a new-root successor RS′ (new root {E,F}), the new root's index line "root 1 made letters E (…), F (…)" is in RS′'s kit notes, not the first card's. Take a later successor of RS′ that brings in a third root while keeping F. The user follows the text and gives `--root-letters B,D` (and the retired RN, which AT87c's remedy tells them to give). The results:
- No live seat is root-made, so AT22 passes and the card is backed by two roots, which O22 forbids.
- AT26b's own check ("if the line … names a letter not in <list>, stop") passes, because the first card's line is B, D.
- AT28 does not print for root 2's seats.

With two roots on one card the notes hold two such lines, but every text says "the line". F3's "fails safe" covers only AT28 (AT89 and chain check 6), not the AT22 bypass, so it no longer holds.

**Fix text:** in each of the places above, replace "the line \"root … made letters …\" in your first card's kit notes" with "every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)". In AT26b, replace "If the line … names a letter not in <list>" with "If any of those lines names a letter not in <list>". Add a row: a new-root successor of RN, then its successor with a third root keeping F, given `--root-letters B,D --card RN`. Expected: under the fixed text the user gives E,F as well, and AT22 refuses.

### I5 [design] [fold 3d90cf06] (re-grades F4 from deferred-minor): AT21 with <seats> empty and no added seat the new root fills prints an empty letter list and a command that cannot run
**Where:** SPEC:22007-22011 (*<seats> empty*: "'with letters <letters> and <L+>' is the added seats' letters alone"); FOLLOWUPS `mr-fold-j2-open-deferred-minors` F4 (owning phase "J2 build").

**Failure:** Take RS2A with the added seat a co-signer's (`gina=cosigner:G`). The new root fills no seat, so the text reads "make the new root with letters , then run". The command's `--root -` meets fold I's mask checks: a root with no seat is refused by T11m's no-seat form, and no root can have an empty mask. A printed command that fails stays Important however rare. Deferring the wording to the build leaves Sonnet to write spec text.

**Fix text:** add a bullet to AT21:

> "**No seat for a new root.** When <seats> is empty and no added seat is one the new root fills, option (2) is not printed: the text after option (1)'s command reads ". A new root would make no seed here: a root makes only the creator's and the heirs' seeds"."

Add row `fj2_at21_no_seat_for_new_root` (RS2A with `gina=cosigner:G`). Close F4.

### I6 [design] [author ca57cac9]: the heir plate check on a later card misses one case and leaves another undecided
**Where:** SPEC:22220-22236.

**Failure:** The rule covers "a seat the addendum adds, or a seed replacement". Two cases fall outside it:
- (a) **A seat a room successor adds**, filled by an ordinary heir seed, gets no line. This is AT18's own route for "adding a person" when room runs out: the addendum's heir seat moves to the room successor in line 4. The heir's bag is sealed unchecked, while the same seat added by an addendum is checked.
- (b) **A new-root successor's seed-replaced heir seat** matches both the §5e line (after AT14) and "today's line for each heir seat whose words it printed" (closing checklist). Whether it prints once or twice, and where, is undecided.

**Fix text:** replace "(a seat the addendum adds, or a seed replacement; never a privacy replacement)" with "(a seat an addendum or a room successor adds, or a seed replacement; never a privacy replacement)". Replace "A new-root successor prints today's line …" with "A new-root successor prints, for each heir seat whose words it printed, today's line with <chain cards> added, in today's place, in place of this line; any other heir seat whose seed is new gets this line." Add row `fj2_heir_check_room_successor_added_seat`, and pin (b) on RBR, whose @3 is an heir.

### I7 [design] [author ca57cac9]: a new-root carry-over successor's T20 `verify` line lacks <chain cards>, so it fails on a kept seat's plate
**Where:** SPEC:21781-21796 (a new-root successor applies "the day-0 checks (T20's `verify` lines, the heir plate checks, T8)" unchanged; only the heir check gains <chain cards>, SPEC:22235-22236).

**Failure:** T20's line gives "a seat whose signer is not at this sitting: its mk1 plate". On a carry-over successor (`fj2_newroot_carry_over_runs`: carol's C and dan's D kept), those plates were minted for RB. Each carries only RB's stub, and the successor's (0, 0) stub differs because @0's seed changed. `verify` fails on a stub mismatch with no override (`error.rs:1869-1875`). Only the stub check across a chain, which needs the chain cards, passes them. So the printed T20 line fails.

**Fix text:** in the "It is that root's first card" bullet, after "the day-0 checks (T20's `verify` lines, …)", add: "each `mr verify` line it prints (T20's and the heir plate checks) ending with <chain cards> (AT4's), so a kept seat's plate passes the stub check across a chain". Extend `fj2_newroot_carry_over_runs` to run the T20 line with C's and D's RB plates; expected exit 0.

### I8 [design] [author ca57cac9]: fold I's procedures print `create … --root -` without `--root-first-card`, so after J2 they fail as printed
**Where:**
- SPEC:19254-19255 ("The first sitting", step 5: `mr create … --network NET --root - --keys @0=… --role … --seat-map … > report.txt`);
- SPEC:19320-19326 (the worked example, `mr create "wsh(…)" --network mainnet --root - --keys @0=REC_B @1=REC_D …`);
- SPEC:14662 (`create --root - --keys …`);
- RPI:141-142 and 209-212;
- MAN:690-691 and 758-762 (toolkit at `1b788d7b`).

Build impact (16) regenerates only RPI:504 and RPI:620, and (18) does not list these lines.

**Failure:** `mr --help`'s "The first sitting" is the first command a new user types. After J2 it exits 2 with AT23 (T25), as does the worked example pasted with its placeholders filled.

**Fix text:** add `--root-first-card` right after `--root -` in each of those lines. Add them to "Texts J2 retires" (or a new "Texts J2 amends"), Build impact (16) (RPI:141-142, 209-212) and (18) (MAN:690-691, 758-762), with row `fj2_proc_first_sitting_text`: `mr --help`'s step 5 and worked example hold `--root - --root-first-card`, and the worked example run as printed (testnet fill) exits 0.

### I9 [row-text] [author ca57cac9; one-backtick rule by fold 3d90cf06]: AT21 option (1)'s whole command lacks every other input
**Where:** SPEC:21984-21986 ("run `mr create --addendum-to <card strings> <chain flags>` without `--root`"); §5e item 8 calls it a whole command in one backtick pair.

**Failure:** As printed (`mr create --addendum-to <RB> --no-other-addenda --network testnet --root-letters B`), it has no `--shapes`, which J1 requires with `--addendum-to` (clap's missing-argument text), and no keys, roles, tip or sibling answer. Unlike option (2) it has no "…". `fj2_at21_option1_runs` adds `--shapes`, keys, word1, roles, the sibling answer and the tip, none of them printed.

**Fix text:** option (1)'s command ends with " …" inside its backtick pair, and add a bullet: "Option (1)'s "…" stands for the rest of this run's command line but `--root -` and `--root-first-card`: its `--shapes`, `--keys`, `--word1`, `--seat-map`, `--role`, the tip and the sibling answer, the new seat's `--keys` and `--word1` now that seat's ordinary seed's." Re-pin `fj2_at21_text` and `fj2_at21_option1_runs` with the "…".

### I10 [row-text] [author ca57cac9]: `fj2_at21_option2_runs` pins AT9 lines that J1's display-id rule does not produce
**Where:** TRACE:6537 (expects "shape 0 (id <id>): replaces shape 0 of card <dRB>: sweep its funds" and "shape 1 (id <id>): new on this card").

**Failure:** RB has the Fingerprints TLV (root mode, T2). RBR seed-replaces @0 (B to E), so shape 0's P_k, and with it the display id, changes. §5d *Reports*: "a room successor then reports such a shape as dropped and new". The correct output is:
- "shape 0 (id <id>): new on this card"
- "shape 1 (id <id>): new on this card"
- "shape 0 (id <id>) of card <dRB>: dropped by this card: sweep its funds into a shape of this card"

The row as written forces Sonnet to break J1's rule or fail the row.

**Fix text:** replace the row's AT9 clause with those three lines, in that order (successor shapes, then dropped chain shapes).

### I11 [row-text] [author ca57cac9]: "Rows J2 changes" is incomplete and names a row that does not exist
**Where:** TRACE:6508-6518; spec Build impact (19); FOLLOWUPS `mr-fold-j2-build` (19).

**Failure:** These J1 rows change with J2 but are not listed:
- `fj1_add_eight_shapes_refused` (TRACE:6281 pins "exit 1, exactly" AT18's 8-shapes first sentence, which J2 continues);
- `fj1_proc_list` (TRACE:6367: "17 lines"; J2 makes it 20);
- `fj1_proc_help_appends_pages` (TRACE:6372: "`mr --help` ends with the three fold J pages"; J2's pages now end it);
- every J1 golden or exact-stdout assertion of a `create --addendum-to` run, which gains AT32 as its last line.

Also, `fj1_hot_no_free_letter_for_parent` (TRACE:6514, 6565; FOLLOWUPS) does not exist. The J1 row is `fj1_hot_no_free_letter_for_new_parent` (TRACE:6286). A name-exact phase gate then reports a short count.

**Fix text:** add the three rows and "every J1 test asserting `create --addendum-to`'s stdout whole or its last line (AT32 is appended)" to *Rows J2 changes*, Build impact (19) and FOLLOWUPS (19). Rename to `fj1_hot_no_free_letter_for_new_parent` in all three places.

### I12 [row-text] [author ca57cac9]: the "Adding a person" page tells the user to drop `--no-other-addenda` when the chain has a retired card
**Where:** SPEC:22267 ("with every other card of this set as `--card` (or `--no-other-addenda` when there is none)").

**Failure:** After any successor, "every other card" includes the retired card, so by this text the user gives `--card RN` and no `--no-other-addenda`. J1 step 4 then refuses (usage): `--no-other-addenda` is required unless a `--card` is an addendum of the live base card (fixture RSA gives both). It fails closed, but only one common condition (a set that has had a successor) is needed, so the likelihood test keeps it Important.

**Fix text:** "with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card".

### I13 [row-text] [author ca57cac9; AT26b fold 3d90cf06]: two fills are undecided
**Where:** part 1b, SPEC:21949-21953 ("<list> the run's `--root-letters`, as given, comma-separated, ascending"), reused by AT26b and AT21 option (1); AT22's "<replaced seats> the run's `--replace` seats", SPEC:22072.

**Failure:**
- (a) For `--root-letters b,d,d` (accepted, row `fj2_flag_root_letters_values`), "as given" and "ascending" leave open whether the list prints "b,d,d", "b,d" or "B,D". No row pins it.
- (b) A room successor given `--root -` and no `--replace` (the new root to fill only added seats) while root-made seats are kept fires AT22 with <replaced seats> empty: "Giving  a new root … Give  an ordinary seed". Sonnet must invent the text.

**Fix text:**
- (a) "<list> the run's `--root-letters` in capitals, each once, ascending, comma-separated".
- (b) "<replaced seats> the seats this run gives the new root's children (its `--replace` seats and the seats it adds whose letter is in a creator's or heir's role), ascending". Add row `fj2_at22_new_root_added_seats_only`.

### I14 [row-text] [fold 3d90cf06]: `fj2_at21_no_live_root_seat` pins a printed command it never runs
**Where:** TRACE:6540.

**Failure:** The <seats>-empty form is a distinct command: <R> empty, no part 4, the root filling only an added seat, `--card RN`. The row checks its text only, which breaks "run what you print".

**Fix text:** append "; that command, filled (`--keys @2=<E2r0 of root_with_letters("E")> --word1 @2=<its E1>`, `--shapes` RS2's block then RS2A's block, "…" as §5d lists it: the tip, `--role alice=creator:C --role bob=heir:H --role gina=heir:E`, `--keys @0=C0r2 @1=H1r2`, the sibling answer), stdin `root_with_letters("E")`: exit 0; AT26b reads "root-made seats none"".

### I15 [row-text] [author ca57cac9]: the J2 pages print values for the user to fill as `@<j>` and `@<i>`
**Where:** SPEC:22327 and 22333-22334 ("Run `mr create … --round @<j>=R --keys @<j>=KEY …`"); SPEC:22298-22313 (`--keys @<i>=KEY`, `--word1 @<i>=WORD1`, `--replace @<i>`, `--word1 @<i>=`).

**Failure:** §5e adopts §5d's convention: "`<x>` filled by `mr`, CAPITALS by the user". A page is static, so `mr` fills nothing. A user who fills the CAPITALS of the "new set" command and pastes it gets `--round @<j>=R`, which bash, zsh and fish parse as input redirection from a file `j`. The command fails as printed. Fold I's pages use `@I` and `@J` (RPI:228-237).

**Fix text:** in the three J2 pages, `@<j>` becomes `@J` and `@<i>` becomes `@I`, glossed "J that seat's number" and "I the seat's number". The quoted AT76 output "seat @<i> (letter <L>): export its key at <path>" may stay, as a quotation. Re-pin `fj2_proc_page_*`.

---

## Minor (one line each)
- M1 [row-text][author]: every `fj2_*` Line column is stale by about 45-110 lines (L21810 for `--root-first-card`, now 21855; AT21 L21929, now 21977; later-card line L24879, now 24948; status L9900, now 10008).
- M2 [row-text][author]: Build impact (4) and FOLLOWUPS (4) cite rows `fj2_cmd_*`, which do not exist. Spec (1) omits `fj2_t25_*` and `fj2_at24_help_text`, which FOLLOWUPS (1) lists.
- M3 [design][author]: `--supersedes --root -` on a set made without a root cannot be run. `--root-letters` is required, but the set has no root letters, and the usage text points to a kit line that does not exist. Fails closed. Conditions: a set made without a root, and a new root wanted at a successor.
- M4 [row-text][author]: AT23's parenthesis `--supersedes --root - --root-first-card --replace …` omits the now-required `--root-letters`. Fails closed: the usage text names it.
- M5 [row-text][author]: "`--root-letters` without a later card" and "`--root-first-card` without `--root -`" are called argument parser conflicts with "clap's own conflict text" (row `fj2_flag_root_letters_values`), but clap reports a missing requirement there, not a conflict.
- M6 [row-text][author]: §7 `mr child` (SPEC:27203) reads "(T17; on a successor, AT27, §5e)" and omits the addendum case (N1).
- M7 [design][author]: AT27 prints "replaced on this card" also for a mask letter whose seat a room successor dropped (AT89). Not failed and not checked, so harmless.
- M8 [row-text][author]: AT21's "Letters short" prints AT17's "no letter is free for …" when only A (which roots skip) is free, or when fewer letters are free than needed. The wording is inexact; fails closed.
- M9 [row-text][author]: the heir plate check is placed "in the closing checklist" and also "right after the order of an addition or of a successor". The rows pin the second.
- M10 [row-text][fold]: AT26b's "every other seat is an ordinary seed to this run" is false for seats the new root fills (added seats).
- M11 [row-text][author]: the new §7 `create` paragraph "Later cards, slice J2" (SPEC:24695-24705) is missing from the status block's list of J2 edits outside §5e. It is additive, not a J1 change.
- M12 [row-text][author]: AT29's `@<p>` branch (the hot parent's seat) has no row.
- M13 [pre-existing] (fold I `error::heir_plate_check`): `--keys "<NAME>_BAG_MK1_PLATES"` is one quoted value, but a `--keys` value is one key (`keys.rs:4`). A bag of several plates, such as `fj2_heir_check_addendum`'s new heir kit, fails if filled as glossed. The tests substitute a vector, so they never see this.
- M14 [design][author]: a carry-over successor that privacy-replaces a root-made heir seat prints AT76 but no AT29 (AT29 applies to room successors only).
- M15 (known gap, author-flagged): J1 is unbuilt, so I2, I7, I10 and I11 were found from J1 text alone. Graded Minor as a process risk. The J2 plan should re-run every `fj2_*` expectation against the J1 build before RED.
- M16 (known gap, author-flagged): a letter left out of `--root-letters` is detected only by AT26b's print-back. Accepted per O31 and Q1's ruling, so Minor, but I4 makes the print-back itself misdirect.

**Deferred minors re-graded** (`mr-fold-j2-open-deferred-minors`):
- F3 and ratify nit 1 are now Important (I4).
- F4 is now Important (I5).
- F1, F2 and F5 stay Minor: they fail closed, and the printed commands run.
- Ratify nit 2 stays a Nit.

## Nits
- N1: TRACE's "Counts per phase" has no FJ2 row (nor FJ1).
- N2: AT21's "root <n> … every seat root <n> made" credits the old root's seats to the root given to the addendum run, which is wrong when that root is a fresh one (the design note's wording).

## Mandatory checks (summary)
1. **Create-input table.**
   - Every flag J2 prints exists in clap (`create.rs`, `child.rs`, `verify.rs`) or is declared new by J1 (`--addendum-to`, `--supersedes`, `--replace`, `--card`, `--no-other-addenda`, `child --card`) or by J2 (`--root-first-card`, `--root-letters`).
   - Missing required inputs: AT21 (1) (`--shapes` and the rest: I9) and §5c's `--root -` commands after T25 (`--root-first-card`: I8). AT23's fragment lacks `--root-letters` (M4).
   - Placeholders that do not parse: `@<j>` and `@<i>` in pages (I15). §5d's `--shapes <file>` is J1's own and was not re-graded.
   - Commands checked and correct: AT28, AT29, rehearsal, heir check (but I7, M13), AT18 line 4, AT21 (2) (but I2 and I5), the new-set page (but I15), `mr procedure <name>`.
2. **Case table.** Undecided cells: AT21 versus the shapes file (I1); AT80 with a new root's hot parent (I2); <seats> empty with no root seat (I5); heir check for room-successor added seats and the new-root double line (I6); part 1b's case and duplicates and AT22 with empty <replaced seats> (I13); a privacy replacement counted as replaced (C1). Every other rule's cells (T25 and AT23, AT87c, AT26b, T10 order, kept-seat `--seat-map`, AT27, AT20, AT17, AT18 forms, AT32) are decided in the text.
3. **Advice lens.** AT26b and AT87c misdirect after a new-root successor or with two roots (I4). AT28 and the rehearsal line check one root of two (I3). The page's `--no-other-addenda` advice fails after a successor (I12). AT87c's remedy, AT20, AT22's ordinary-seed branch, AT24 and AT29 followed literally give no wrong card or seat binding.
4. **Run what you print.**
   - Rows that run their printed commands: `fj2_at21_option1_runs`, `fj2_at21_option2_runs`, `fj2_at21_cosigner_seat_ordinary`, `fj2_at21_hot_parent_root_made`, `fj2_at18_*`, `fj2_t21_*`, `fj2_child_*`, `fj2_heir_check_*`, `fj2_proc_page_*`.
   - Text-only pins of a printed command: `fj2_at21_no_live_root_seat` (I14); the new-root successor's heir and T20 lines (no row; I6, I7); `fj2_kit_later_card_line_and_at31` (a fragment, acceptable).
5. **Deferred minors:** as re-graded above.
6. **External facts.** BIP-39 word-1 letter blocks (128·L … 128·L + 127) and "about U times in 16" hold for random entropy; the BIP-85 index line is unchanged from fold I. J2 adds no new protocol facts.

## Design concerns (ungraded)
- J1 never decides a later card's re-mint sheet, and §5e applies "the re-mint and no-`mr` sheets" unchanged to a new-root successor. Its re-mint command makes a first card, which the digest check then refuses.
- AT29 tells the creator that the hot parent's seat `@<p>` is "on no signer of yours" even when it is her own seat.

C / I / M / N: 1 / 15 / 16 / 2
