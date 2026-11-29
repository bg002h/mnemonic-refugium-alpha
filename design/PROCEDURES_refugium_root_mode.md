> Fold I documentation track (procedures for root mode), frozen at P6 plus the owner's 22:04 inline fix (2026-10-07), for the toolkit manual's `mr` chapter and `mr --help`; its sections enter the spec through FOLLOWUPS `mr-root-procedures-doc`. Copied from `handoffs/seed-set-card/fold-I-procedures-P6.md` in the project's shared folder.
>
> **Superseded by fold J J2 (2026-10-13), in part:** §6's root plate paragraph ("anything later is fold J's") and §7's "Later cards" paragraph ("Rotation, replacement and loss are fold J's") are superseded by the spec's reworded §5c procedure text (`design/SPEC_refugium_mr1.md` §5e, "Texts J2 retires"), which `mr --help` prints. This body stays frozen as written.
>
> **Superseded by fold J J3 (2026-10-14), in part:** §6's "Restoring from the root plate" **When** line ("a stolen signer is not this route: fold J"), §7's "Later cards" paragraph's last sentence ("Rotation, replacement and loss are fold J's"), and §9's "A forgotten passphrase" ("New seeds and a new seed set are fold J's"; "a move to a new seed set is fold J's") are superseded by the spec's reworded §5c procedure text and its new §5f, "Loss and theft" (`design/SPEC_refugium_mr1.md` §5f, "Texts J3 retires"), which `mr --help` and `mr procedure` print. This body stays frozen as written.
>
> **Superseded by W-14 stage 1 (2026-10-27), in part:** §3's step 3 ("`mr child --network NET`, the root's words"), step 7 ("`mr child --check --network NET MR1_CARD`, MR1_CARD the card's strings") and step 7's two-root paragraph ("run T8 on each just after engraving it, once per root plate"); §4's step 2.2 ("`mr child --network NET`, load its words"); §7's step 2 ("the chain still walks the whole mask"), its paragraph on more than one root plate ("To see which letters a plate makes") and its "Later cards" paragraph; and §10's step 1 ("`mr child --check --network NET MR1_CARD`, typing root N's plate") are superseded by the spec's reworded §5c procedure text (`design/SPEC_refugium_mr1.md` §11.1, Build impact (5)), which `mr --help` and `mr procedure` print. This body stays frozen as written.

# Fold I, procedures P6: root mode, step by step (documentation track)

**P6** (2026-10-07) is P5 with only the changes B6's folds need: the
Importants of the P5 journey review (`review-P5-journeys.md`: 0
Critical, 2 Important: JP5-1, JP5-2) and of the B5 reviews that land
here (WB5-I1 = JB5-I1 = RB5-I3 = JP5-2, RB5-I2, RB5-I1 with the owner's
typed ruling of 21:43 UTC: "The only thing we want ambiguous is the
plate itself. Documentation can be stored separately and ambiguity
doesn't matter for that."), folded by targeted edits (owner rule: every
P5 Minor and Nit is listed in "P5 Minors" at the end, none fixed except
where a fold rewrote its sentence); "P6 fold log" at the end records
each. Its binary half is `fold-I-binary-B6.md`; below, "B1" … "B5" read
as B6 wherever they name the binary half.

**P5** (2026-10-07) is P4, which passed its journey walk-through
(`review-P4-journeys.md`: 0 Critical, 0 Important), with only the
changes B5's folds need: the B4 review Importants that land here
(SB4-I1 / RB4-I1, JB4-1, JB4-2) and the owner's typed ruling of 21:09
UTC on the root plate's label ("label wording should be ambiguous",
`fold-I-binary-B5.md` §0), folded by targeted edits (owner rule: every
P4 Minor and Nit is listed in "P4 Minors" at the end, none fixed); "P5
fold log" at the end records each. Its binary half is
`fold-I-binary-B5.md`; below, "B1" … "B4" read as B5 wherever they
name the binary half.

**P4** (2026-10-07) is P3 with the two Importants of its journey review
(`review-P3-journeys.md`: 0 Critical, 2 Important) and the B3 review
Important that lands here (SB3-I1) folded by targeted edits, Criticals and
Importants only (owner rule: every P3 Minor and Nit is listed in "P3
Minors" at the end, none fixed); "P4 fold log" at the end records each.
Its binary half is `fold-I-binary-B4.md`; below, "B1", "B2" and "B3" read
as B4 wherever they name the binary half.

**P3** (2026-10-07) is P2 with the Importants of its journey review
(`review-P2-journeys.md`: 0 Critical, 5 Important) and of the B2 reviews
that land here folded by targeted edits, Criticals and Importants only
(owner rule: every P2 Minor and Nit is listed in "P2 Minors" at the end,
none fixed); "P3 fold log" at the end records each. Its binary half is
`fold-I-binary-B3.md`; below, "B1" and "B2" read as B3 wherever they name
the binary half.

**P2** (2026-10-07) is P1 with only the changes B2's folds need
(`fold-I-binary-B2.md` §20): §3 step 9 names T8 in the destroy gate
(SB1-I1), and §9 is self-contained, since `create --root` prints it word
for word as a sheet in the creator's kit notes (the owner's 20:11
"Printed procedure" card; SB1-I2, JB1-1, RB1-I1, WB1-I2). Below, "B1"
reads as B2 wherever it names the binary half. P's own journey review is
still to come.

**Status.** P1 (2026-10-07) is the documentation half of fold I's split.
The binary half, `fold-I-binary-B1.md`, is the spec PR's scope: it fixes
every rule, check, exit code, flag, stream and vector, and every printed
text in its short form. Each short text states what `mr` found, carries
the few safety sentences it must carry on its own, and ends with a pointer,
`see "NAME" in `mr --help``, naming one of the thirteen sections below.
**This document is reviewed by journey walk-throughs, separately from the
spec PR** (FOLLOWUPS `mr-root-procedures-doc`, B1 §6): a reviewer walks
each journey (B1 §5: J1, J1x, J2, J3, J3b, J3c, J4, J5, J7, J8, J11, J12)
through these sections, following each text's pointer, and checks that
following them literally never leads to a wrong card, a lost seed, a
wiped signer that held someone else's seed, or a secret left on a disk.
The sections then enter the spec (§5c, beside fold H's *If a seat's key is
in doubt*) in the documentation track's own spec PR; `mr --help` prints
them after its list of verbs, and the toolkit manual's `mr` chapter
(`45-mr.md`) carries them word for word.

**Source.** Every step below is F13's (`fold-I-design-F13.md`), moved out
of the printed texts it lived in; B1 §19 lists, text by text, what moved
here. The order of the branches is F13's corrected order (F12 and F13
reviews): a typo first; where `create` names another child of the same
root, the step-1 comparison before anything else; never wipe someone
else's signer; wipe the signers you loaded before destroying anything;
destroy only at the stated time. Nothing here adds a rule; where a step
needs a fact the spec states, the section cites B1.

**Form.** Section names are fixed by B1 §3.5 (a closed list; `mr`'s
pointers use them verbatim). Capital words are placeholders the reader
fills in: `NET` the network (`mainnet` or `signet`), `MR1_CARD` the card's
strings, `N` a root's number on `create`'s command line (1 for the first
`--root -`), `L` a letter, `@I` a seat. "Your" is the creator, Alice in the
journeys; heirs and co-signers are named where a step is theirs.

**The sections**

1. The offline computer
2. Choosing a root passphrase
3. The first sitting
4. When create refuses a root
5. When a day-0 check fails
6. Where each item is stored
7. Restoring from the root plate
8. Re-minting a lost card
9. Recovery without mr
10. Rehearsing the root
11. Rehearsing a seed's passphrase
12. A forgotten passphrase
13. An heir spending

---

## 1. The offline computer

*Pointed to by:* `mr child`'s procedure-end wipe clause (every `mr child`
run). The wipe line and the history-off line, which many texts print in
full, are explained here.

Everything that types a root, a root's passphrase or a seed's words runs
on the **offline computer**: `mr root`, `mr child`, `create --root -`, and
every closing-checklist line printed after "on the offline computer, in
the shell you started with history off … this line types seeds' words".
Never on your everyday computer, and never on a signer.

1. **Before typing a root or any words**, start a shell that keeps no
   history, as `mr` prints it: "on the offline computer, before typing a
   root or any words: start a shell that keeps no history (bash or zsh:
   `unset HISTFILE` as its first command; fish: start it as `fish
   --private`; dash keeps none), or use a live system with no persistent
   storage". Fish writes each command to its history file as it runs, so
   start the private shell *before* the first such command, never after.
   (The zsh and fish forms are owed a check, `mr-wipe-line-shells`.)
2. **Type secrets at the prompt.** The root (its 24 words or its ms1
   string), a root's passphrase and the draws of `mr root` are typed at
   `mr`'s prompts, never on the command line (`mr` refuses them there,
   but by then the shell has seen them) and never piped from `printf` or
   `echo`, which puts them in the shell's history. Each input ends with an
   empty line; the passphrase is asked only after the input is accepted.
3. **Where secrets appear.** `mr` prints every secret (a root's words, a
   child's words, every ms1 string `create` prints for you to engrave) and
   every root fingerprint on the screen's error stream (stderr) only. A
   saved report (`create … > report.txt`, or `| tee`) and the kit notes
   never hold them. A root fingerprint is screen-only: never write it
   down (beside a plate it shows whether a passphrase exists).
4. **Wiping**, as `mr` prints it (the wipe line): "wipe the offline
   computer: if its shell was not started with history off, close every
   shell first and only then delete its history file (bash writes the
   session back on exit); then delete every file this sitting wrote; a
   live system with no persistent storage is wiped by shutting it down".
   (Tested under bash 5: `unset HISTFILE` first leaves no history file;
   deleting the file before `exit` gets it rewritten.)
5. **When to wipe: once, at the end of the whole procedure, never in its
   middle.** A wipe in the middle deletes `create`'s report and the
   exported key records, or shuts a live system down, before later steps
   use them.
   - **A first card's sitting** (§3): once, at its very end, after the
     card is engraved, the kit notes are printed, and the closing
     checklist and the destroy line are done (§3 steps 8 and 9). Every `mr child`
     run at the sitting (step 3, and T8 at step 7) and every refusal
     during it says "do not wipe yet".
   - **A restore** (§7) or **recovery without mr** (§9): once the words
     are loaded on their new signers and the printed words destroyed.
   - **A re-mint** (§8): once its digest matches, never before.
   - **A rehearsal** (§10), a `mr child --check` run on its own: right
     after it, as `mr child --check` prints ("after this check on its own
     (the yearly rehearsal): now: <the wipe line>").

## 2. Choosing a root passphrase

*Pointed to by:* the layout note in the first card's kit notes. T22's root
form (printed whenever you type a non-empty root passphrase) and the
passphrase line in `create`'s report say the same in short.

1. **Decide before the root is made** (sitting step 2), and give exactly
   the same passphrase, or none, at steps 3, 5 and 7 (`mr child`, `create
   --root -`, T8). A wrong passphrase gives a chain with the right letters
   and other keys, so a slip shows only as keys that do not match.
2. **What it costs.** Passphrases are hard to remember over years. Forget
   the root's and the root plate restores nothing: the seeds it made then
   live only on your signers (and heirs' plates), and are lost when those
   signers are. Nothing can recover it, not `mr`, not a plate, not a kit.
   Rehearse typing it every year (§10).
3. **What it buys.** Only the bare root plate is deniable (§6): a finder
   of the plate alone cannot tell which passphrase, or none, is meant. The
   plate together with a card copy, the first card's notes, a saved report
   or `mr child` output, the extra plates' seat checks, any other plate of
   a seed the root made, or a label carrying the set id, gives an offline
   test of every guess. Its strength then carries the protection.
4. **How to keep it.** Your secret alone: no heir needs it (the heirs'
   plates carry no passphrase), and with the root plate it spends every
   shape at once. `mr` writes it nowhere. Keep it apart from every plate
   and every kit, never in a bundle. Use ASCII characters only, or keep a
   note of how its characters are typed (the keyboard layout) **with the
   passphrase itself, never in a kit**; never write the passphrase or any
   part of it in a kit.
5. **The children carry none.** Every word set `mr child` prints is loaded
   with no passphrase and its keys exported with none. An heir who wants a
   passphrase brings an independent seed of their own (J8), decided at
   sitting step 1, before the root is made.
6. **No checksum, no flag.** Nothing on the plate or the card records
   whether a passphrase exists. When a root does not match, `mr` says: "if
   this root was made with a passphrase, run again and type it; a mistyped
   one gives these same letters with other keys".

## 3. The first sitting

*Pointed to by:* the destroy line (`mr root`, and the last line of a root
run's closing checklist); the offline-guessing note (for the signet
rehearsal).

**Before the real one: rehearse on signet with a throwaway root only.**
Give every command of the rehearsal that takes `--network` (`mr child`,
`create`, T8, the closing checklist's lines) `--network signet`: `create`
with no `--network` makes a mainnet card. "First card" is per network; a
signet root is never used on mainnet.

**A rehearsal engraves nothing.** Where a step below engraves (the root
plate, the card, the heirs' plates, the mk1 plates and extras), write the
string on paper instead, and type T8 and the checklist's lines from that
paper. End the rehearsal before the real sitting: wipe every signer you
loaded with the rehearsal root's children (never a signer that holds
someone else's seed) and delete any hot wallet it set up; destroy every
paper and print it made (the throwaway root's words, every child's words,
its ms1 strings, card strings, kit notes, bag sheets and draw record) and,
if anything was engraved after all, every such plate (root plate, heir
plates, mk1 plates, extras, card: grind or cut through every character);
then wipe the offline computer (§1). The real root plate is engraved only
at the real sitting, so no rehearsal plate, whose label would read word
for word as the real one's, ever lies beside it.

**What you need:** the offline computer (§1), every signer, a sitting
signer for each heir whose seed the root makes, coins, dice or an Entropia
pill bag, paper, the plate tools, and every co-signer's and independent
heir's exported key.

1. **Settle the seat map.** Write down, for every seat, its letter and its
   holder: your letters, each heir's letter whose seed the root will make,
   and every co-signer's and independent heir's letter (their seeds exist
   already). The root makes only your letters and your heirs' (not a
   co-signer's). Keep this plan: steps 5 and 8 compare against it. The hot
   seat, if any, is `hot` in the seat map.
2. **Make the root.** Choose its passphrase or none (§2). On the offline
   computer, in the history-off shell, run `mr root --letters LETTERS
   --from coins|dice|pills`, LETTERS the letters the root makes (step 1).
   `mr` never draws randomness; it arranges yours:
   - **coins:** exactly 237 flips, H or T (or 1 or 0), in order.
   - **dice:** at least 92 rolls of a six-sided die, 99 recommended,
     digits 1 to 6.
   - **pills:** exactly 22 draws. One draw is one pill tossed: shake the
     bag, take one pill, toss it in your hand, type only the word facing
     up (never the other side), put it back. Typing both sides of one pill
     gives about 10 bits for two words (11 pills read on both sides give
     about 110 bits, below the 128-bit floor).
   Type the draws at the prompt over as many lines as you like, then an
   empty line. A biased coin, a draw without putting the pill back, or a
   side not chosen by the toss weakens the root; `mr` checks only for an
   all-equal input and for the spec's published example draws. Then type
   the passphrase twice (empty for none). Copy the 24 words onto paper.
   Compare later fingerprints with the "root fingerprint with this
   passphrase" it shows, on the screen only. **Do not engrave yet.**
   The hand procedure for ordinary seeds (word 1 from a block, a device
   completing word 24) is not used for a root: a device that completes word
   24 would load the root as its seed.
3. **Print the children's words.** `mr child --network NET`, the root's
   words typed at its prompt, then the same passphrase. Check that the
   root fingerprint it shows equals `mr root`'s and that the network is
   the one you mean. Copy each letter's words onto paper. Do not wipe.
4. **Load and export.** Load each child's words on its signer (a sitting
   signer for an heir's), **with no passphrase**, and export each key at
   its seat's path.
5. **Make the card.** On the offline computer, `mr create … --network NET
   --root - --keys @0=… --role … --seat-map … > report.txt`, NET the
   network of step 3 (with no `--network`, `create` makes a mainnet card),
   the root typed at its prompt, the same passphrase. `> report.txt` sends
   only `create`'s report (stdout: the card's strings, the kit notes and
   the closing checklist) to that file; never redirect stderr (no `2>`,
   `2>&1` or `&>`), where the prompts and every secret print, so they stay
   on the screen only. Steps 7 and 8 read the report from `report.txt`,
   which the wipe at the end of step 9 deletes. `create` checks every key against its child. If it
   refuses: §4. If you made the root on a signer by mistake, wipe it there
   before any deposit (`create` reminds you). Keep the command line you
   ran: a re-run at this sitting uses the same one (§5).
6. **Engrave the root plate**, only now: the ms1 string `create` printed
   for root N ("root N's plate: engrave this ms1 string: …", on the
   screen, never in a saved report). Label it as `create` prints.
7. **Check the plate (T8).** `mr child --check --network NET MR1_CARD`,
   MR1_CARD the card's strings from `report.txt`, the plate's ms1 string
   typed at its prompt, the passphrase from memory.
   It must exit 0 (it prints no words). If not: §5. Do not wipe.
   **With two roots** (`--root -` twice), the two plates carry the same
   label and nothing else tells them apart: engrave them one at a time,
   and run T8 on each just after engraving it, once per root plate; it
   prints "this root makes letters …", which must be the letters the
   notes list for that root. Add nothing to the labels; keep the plates
   apart, each at its own place, in the order the notes list the roots.
8. **Engrave and check the rest.** The card, from the strings in
   `report.txt` (`create`'s report, stdout, holds no secret), and in a root
   run a second copy for the extras' place; print the kit notes from the
   same file and keep them as §6 says: your kit's notes (the index line, the
   re-mint sheet, the digest and the "Recovery without mr" sheet among
   them) and each heir's kit notes and bag sheet. The heirs' plates, each
   from the ms1 string `create` printed for its kit; the mk1 plates and
   extras the report lists. Type MR1_CARD from the engraved card in the
   lines below, so they check it too. Then the closing checklist, every line that types words
   on the offline computer in the history-off shell: T20 (export each
   seat's key again from its signer and run the `verify` line), the
   extras lines, each heir's plate check; then, anywhere, the per-shape
   signer-screen lines (register each shape's policy on a signer and check
   its first address on the screen). Any failure: §5. Deposit nothing
   until every line passes.
9. **Close.** Seal the bags; wipe the sitting signers of the heirs'
   children. **Only now**, with T8 passed on each root's kept plate and
   every `verify` line passed, destroy:
   - the paper root, every paper copy of every child's words (the hot
     child's included) and the record of your flips, rolls or draws;
   - for each root, every plate of it but the one that passed T8, a
     mis-engraved one included: grind or cut through every character (a few wrong
     characters are repairable: an ms1 string corrects up to 4);
   - every heir's plate that failed its check, the same way;
   - any copy of an ms1 string `create` printed that is written on
     paper, photographed or saved in a file (never a plate this step
     keeps: each root's plate that passed T8, each heir's plate that
     passed its check, and the hot child's plate where a role lists
     `hot`).
   Each of these is the root or a seed it made. Then, with the card
   engraved and the kit notes printed (step 8), wipe the offline computer
   (§1); the wipe deletes `report.txt` with every other file the sitting
   wrote. Store each item as §6 says.

**An unused root** (one `create` refused for good, or a draw abandoned) is
never engraved. Wipe every signer you loaded with its children, then
destroy its paper, the words `mr child` printed from it and its draw
record. No plate of it exists, so no unlabelled letter-A plate is ever
left.

**Worked example (J1).** Alice and heir Bob: letters B (hers) and D
(Bob's) settled; `mr root --letters B,D --from dice` (99 rolls), its
passphrase chosen first; `mr child --network mainnet` prints B's and D's
words; B on her signer, D on a sitting signer, both keys exported; `mr
create "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(52560))))" --network mainnet
--root - --keys
@0=REC_B @1=REC_D --role alice=creator:B,D --role bob=heir:D --seat-map
B,D > report.txt`; root plate engraved from root 1's printed string; T8 exits 0; the
card and its second copy engraved and the kit notes printed; Bob's
plate, the mk1 plates and the two extras engraved; T20 on keys exported
again exits 0 with `record 1 → seat @0`; the extras lines and Bob's plate
check pass; the signer-screen line for shape 0; the bag sealed, the
sitting signer wiped; only then papers and draw record destroyed and the
offline computer wiped. Then the first deposit.

## 4. When create refuses a root

*Pointed to by:* T6 (both forms), T11m (both forms), the disjoint-mask
refusal, the `--seeds`-in-mask refusal, T20c and T20r: every text ending
with "nothing is minted: keep this root's paper, destroy nothing, and
never wipe a signer that holds someone else's seed".

Nothing is minted, and no plate of the root exists yet: the paper root is
its only copy. Keep it, destroy nothing, and do not wipe the offline
computer (the sitting goes on). Then take the steps in this order, as the
table at the end assigns them to each refusal; stop at the first that
resolves the refusal and run `create` again with the same root and
passphrase (steps 1, 2, 3 and 7), or start again from a new root (step
6).

1. **Where `create` printed a fact line** ("seat @I's key is root N's
   child M's; with this `--seat-map`, seat @I (path …) is letter L, listed
   by …, and letter M is at seat @J (path …), listed by …"; T20c or T20r),
   do the **step-1 comparison** first, and nothing else from this list for
   those seats:
   1. Compare `--seat-map` with the seat map you settled at sitting step 1
      (each letter at the seat whose path you meant for its holder). If it
      differs, correct it and run again: nothing to wipe.
   2. If it matches, **never change it to fit the keys**: the keys are
      crossed. If `--keys @I=` and `@J=` each name the record exported
      from the other seat's signer, correct them and run again: nothing
      to wipe.
   3. Otherwise the two seats' signers hold each other's words: wipe
      each, load on it the words `mr child` printed for its own seat's
      letter, with no passphrase, export again, and run again.
   A map typo, two swapped `--keys` arguments and two crosswise-loaded
   signers give `create` the same keys; fixing the wrong one crosses your
   heirs' paths with every check green (J3). So the plan from step 1
   decides, never the keys.
2. **T20r only: the root and the network.** T20r shows this run's root
   fingerprint, network and base index.
   1. If `mr child` showed another root fingerprint, the root words or the
      passphrase differ. If its print is gone, run `mr child` again on the
      offline computer with the passphrase you gave `create`, and compare
      child L's first words with your paper copy: if they differ, this is
      the cause. If this root was made with a passphrase, type it again: a
      mistyped one gives these same letters with other keys. Then run `mr
      child` again with the root and passphrase you give `create`, load
      its words on the signers again, export again, destroy the first
      run's printed words, and run `create` again.
   2. If the fingerprints agree, compare the network and base index: if
      they differ, the network you mean decides. If `create`'s is the
      other one, give `create` `--network NET` and run it again; else run
      `mr child --network NET`, load its words, export again, and run
      `create` again.
   (T20c needs neither: its matching seat rules out root, passphrase and
   network.)
3. **A typo.** If a `--seat-map` or `--role` letter is mistyped against
   your step-1 plan, correct it and run again. Keep this root's paper.
4. **Whose seed is the failing seat's key?** (T20c and T20r; the other
   refusals go straight to step 5.)
   - **Someone else's seed** (an heir's own, a co-signer's, or anyone's
     own seed, not one of this root's children): **never wipe that
     person's signer**; their seed stays as it is. Go on to steps 5 and 6:
     it is the root that must change. No refusal asks a co-signer to
     change a seed (T6: a root makes no co-signer's seed).
   - **One of this root's children, on a signer you loaded,** with
     `--seat-map` right (step 1 or 3 found nothing): skip steps 5 and 6 and
     go to step 7.
5. **Wipe before destroying.** Before anything is destroyed, wipe every
   signer you loaded with this root's children.
6. **The root's remedy.** The mask is fixed by the root's words, so a root
   whose letters do not fit the card is replaced, never edited (the old
   draws with another mask would give the same tail):
   - **A new root from new draws**, `mr root --letters …` without the
     letter at fault (T6, T20c, T20r: without that letter; T11m: with
     exactly the card's root-made letters; the disjoint-mask refusal: one
     of the two roots made again; the `--seeds`-in-mask refusal: either
     drop seed N from `--seeds`, since root N makes L, or a new root
     without L). Then destroy the old root's paper, the words `mr child`
     printed from it and its draw record (it was never engraved), and
     start again at sitting step 2.
   - **The only-letter remedy**, when the letter at fault is the root's
     only letter (T6's only-letter form, T11m's no-seat form, or T20r and
     T20c on a one-letter root): if each seat of yours has a seed of its
     own, give `create` only keys exported from each seat's own seed, run
     `create` without `--root`, and destroy this root's paper (its words
     and the words `mr child` printed from it) and its draw record; if a
     seat of yours has none, make a new root from new draws without that
     letter, and destroy this root's paper and its draw record.
7. **Your own signer, with `--seat-map` right** (from step 4). The signer
   you loaded for that seat holds other words, a passphrase, or another
   letter's words: wipe it, load the words `mr child` printed for its
   seat's letter with no passphrase, export again, and run `create` again.
   Keep this root's paper; nothing is destroyed.

| Refusal | Steps |
|---|---|
| T6 ("is co-signer …'s, and root N's mask lists L") | 3, then 5, 6 |
| T6, no-role ("is in no role, and root N's mask lists L") | 3, then 5, 6 |
| T11m, general ("mask lists L, which no seat of this card takes") | 3, then 5, 6 (a new root with the card's letters) |
| T11m, no-seat ("no seat of this card is root N's") | 3, then 5, 6 (the only-letter remedy) |
| Disjoint masks ("roots N and M both make letter L") | 5, 6 |
| `--seeds` in a mask ("seed N has letter L … is not root N's child L") | 3, then 5, 6 |
| T20c (a seat fails beside a matching one) | with a fact line: 1 only; else 3, then 4 (someone else's seed: 5, 6; your own signer: 7) |
| T20r (no keyed child seat matches) | 1 for the seats a fact line names; then 2; then 3, then 4 (someone else's seed: 5, 6; your own signer: 7) |

## 5. When a day-0 check fails

*Pointed to by:* T20 (the closing checklist's `verify` line), T8 (the
root check), the heir-plate re-run branch. The `same_fp` sentence ("If you
wrote this record's fingerprint in by hand …") points to fold H's "If a
seat's key is in doubt"; for a root child, step 5.1(c) below is that
case.

Deposit nothing until every check passes. Destroy nothing: the paper root
and every printed word still exist until sitting step 9, and some branches
below need the paper root.

### 5.1 T20, a `verify` line, fails

Export again first: each seat's key from its loaded signer now (a
co-signer from theirs), never the file given to `create`; a seat whose
signer is not at the sitting gives its mk1 plate. List every word set `mr
child` printed for this card in `--seeds` (leaving out an heir's gives
exit 1), and every other seed your role lists that has no passphrase of
its own (a seed of yours no root made: its ms1 plate, or its words); a
seed with its own passphrase is given by its seat's record in `--keys`.
Without that seed in `--seeds`, a signer that took a passphrase before
its key was first exported passes unseen.

- **(a) It exits 1 naming a record** ("the seating rule fails: record K at
  seat @I's path … carries fingerprint X, but the card declares Y for seat
  @I"): that signer holds other words or a passphrase.
  - If the seat is a root child: wipe that signer, load the words `mr
    child` printed with no passphrase, export again and run the `verify`
    line again. The card stays.
  - If it is someone's own seed (an heir's, a co-signer's, or yours from
    before): **never wipe it.** Its holder exports again from that seed
    with its own passphrase (or none if it has none), and you run the line
    again.
- **(b) It names a seed of `--seeds`:** retype that word set. If you
  printed it with `mr child` again and this root was made with a
  passphrase, run `mr child` again and type it: a mistyped one gives these
  same letters with other keys.
- **(c) It says seed N and record K "have the same master fingerprint …
  but give different keys"**, and you wrote that record's fingerprint in
  by hand: the signer holds other words or a passphrase, not another path.
  For a root child: wipe it, load the words with no passphrase, export
  again, run the line again. For any other seed: fold H's "If a seat's key
  is in doubt" (the holder exports from their own seed with the passphrase
  the wallet uses).
- **(d) It names a seed of yours that no root made, and that seed's
  fingerprint is not the card's for its seat** ("seed N and record K give
  different keys: … (seed N has fingerprint X, not the card's Y for seat
  @I …)", or "seat @I, letter L: no given seed has its fingerprint; seed
  N has this letter but fp X, not the card's Y"), and retyping its words
  or plate does not help: its signer took a passphrase (or held other
  words) when the key you gave `create` was exported, so the card itself
  declares the wrong key for that seat. Deposit nothing. **Never leave
  the seed out of `--seeds` to make the line pass**: `mr`'s "if seed N
  has one, leave it out" is only for a seed that really has its own
  passphrase. Never wipe that signer: its seed is yours from before.
  - First, on that signer with no passphrase entered, check its master
    fingerprint: if it is not X, the plate or words you gave in `--seeds`
    are not this signer's seed; stop, change nothing, and find the seed's
    right plate or words before going on.
  - If the seed has no passphrase of its own: turn the signer's
    passphrase off (never wipe it) and export that seat's key again with
    none. Then make the first card again at this sitting: destroy this
    card and every plate engraved for it but the root plate (its heir
    plates, extra plates and the mk1 plates of your seats; grind or cut
    through every character), as §5.2 does; keep the root plate, the
    paper root and the words `mr child` printed. Before the re-make,
    destroy everything printed or engraved from the first run's report
    but the plates kept: the card (both engraved copies), the kit notes,
    every bag sheet, the re-mint and no-mr sheets, any printed label,
    every mk1 plate made for that card and report.txt; keep each root
    plate, each heir plate that passed its check and each seed's own ms1
    plate; then print the notes and bag sheets again from the new report
    (§3 step 8) and engrave the new card (owner, 2026-10-07 22:04 UTC).
    Run `create --root -`
    again on the offline computer with the same command line, `--keys`
    giving that seat the new record, the same root and root passphrase;
    it prints the same root and heir ms1 strings. Engrave from its
    prints, and run T8 and every closing-checklist line again. A card
    destroyed before any deposit is no existing card: the re-run is the
    same first card.
  - If you mean the seed to keep that passphrase from now on (you can
    recall it, and will rehearse it every year, §11): make the first card
    again the same way, giving `create` that seed as a seed with its own
    passphrase, by today's rules (`--seeds` and its passphrase, which
    prints the passphrase warning), beside its record. In the `verify`
    line it is then left out of `--seeds`, and its record in `--keys`
    fills its seat.
- **A signer that exports no fingerprint.** Write in place of `00000000`
  the fingerprint `create` printed for that seat ("seat @I: the key's
  fingerprint 00000000 is replaced by … FP"), as `[FP/PATH]XPUB`, or the
  seat's fingerprint `mr decode MR1_CARD` lists. A record left at
  `00000000` always fails; a wrong signer still fails with the right
  fingerprint, since its key differs (case (c)).

It passes when it exits 0 and prints, for your seat, a line beginning
`record K → seat @I` (a `, sc:…` suffix is the seat check, not a failure).

### 5.2 T8, the root check, fails

- **The plate does not read** (the ms1 string's checksum fails, it lists
  letters other than the card's root-made ones, or `mr` refuses its
  letter: word 1 or 2 mis-engraved):
  1. Check that you typed the string as engraved.
  2. Re-engrave the plate from the ms1 string `create` printed for root
     N, if that print is still on the screen (it went to stderr, so a
     saved report does not hold it).
  3. If it is gone: on the offline computer, run `create --root -` again
     with the same command line (the same first card), typing the paper
     root, which still exists at this step, and its passphrase, and
     re-engrave from the string it prints for root N. No other route from
     the paper words to the plate's string exists.
  4. Run T8 again. Once the new plate passes, destroy the plate that did
     not read (grind or cut through every character: with a few wrong
     characters it still gives the root back, since an ms1 string
     corrects up to 4), and engrave no further root plate.
- **The plate reads, and T8 still fails:** check the network first. The
  card carries none and `mr child` takes any, so T8's `--network NET` must
  be the one on `create`'s command line (kept at sitting step 5; none given
  is mainnet), and MR1_CARD this card's strings, never a rehearsal card's. If
  either was wrong, run T8 again with the right one: never re-make the card
  for that. If both are right and T8 still fails after the plate and the
  passphrase are typed again (`mr child`'s failure text says "if this
  root was made with a passphrase, run again and type it"): the passphrase
  is wrong, since `create` refused every other mismatch. Then:
  1. Remove the words loaded at this sitting from every signer, and delete
     the hot wallet set up at this sitting from its device.
  2. Destroy this card, its heir plates, its extra plates, the mk1 plates
     of your seats, every printed word and the printed label. **Keep the
     root plate and the paper root.** Destroy too everything else printed
     from the first run's report: the second card copy, the kit notes,
     every bag sheet, the re-mint and no-mr sheets and report.txt; after
     the re-make, print the notes and bag sheets again from the new
     report (§3 step 8) (owner, 2026-10-07 22:04 UTC).
  3. Make the first card again with this root, from the plate, with the
     passphrase you will keep, and run every check again. A destroyed card
     whose printed words and plates were destroyed before any deposit is
     no existing card: the re-run is the same first card. It ends, as
     every sitting does, with the destroy line (which covers every paper
     copy of words its `mr child` run printed; the root plate stays) and
     the wipe.
- **The paper root is gone too and the plate still does not read:**
  destroy the plate with everything this sitting made, and make a new root
  from new draws with `mr root` (§3 from step 2).

### 5.3 An heir's plate check fails, or its string is gone

If `create`'s print of kit NAME's ms1 string is gone, or the heir plate
check (`mr verify MR1_CARD --network NET --set-id ID --seeds NAME_PLATE
--keys <that bag's mk1 plates>`) fails on a mis-engraved plate: on the
offline computer, before the destroy line, run `create --root -` again with
the same command line (the same first card), typing the paper root (it
still exists at this step) and its passphrase, and engrave a new plate from
the string it prints for kit NAME. Destroy the failed plate (grind or cut
through every character), then run the check again. `create`'s stderr
print is the only source of a root-made plate's string, and a text console
keeps no scrollback.

### 5.4 The signer-screen lines

Before the first deposit to each shape, register that shape's policy on a
signer and check its first `mr address --shape K` on the signer's screen.
If the screen disagrees, deposit nothing to that shape.

## 6. Where each item is stored

*Pointed to by:* the offline-guessing note. The kit lines, the root
plate's label and the storage lines give the same places as data.

**Your kit** (the creator's; a kit may be spread over several places):

| Item | Where |
|---|---|
| Root plate (each root's) | at a place of its own, apart from every card copy and from the first card's notes |
| The card, with the first card's kit notes | together, at a second place, apart from every root plate |
| A second card copy (root runs) | at the extras' place |
| Extra plates | all at the extras' place, apart from every root plate and every ms1 plate of yours |
| mk1 plates | one for each seat whose letter you do not list (a co-signer's, or an heir who brings their own seed) |
| ms1 plates | none for the letters a root made (the root plate stands in for them); one for each seed of yours no root made |
| Root's passphrase | in your memory; any layout note with it; never in any kit |

Why the second card copy at the extras' place: no one place then holds
every card copy and every re-mint sheet. Losing the notes' place leaves
that copy and the root plate, so the wallet and its keys are both kept and
nothing needs re-minting; losing the extras' place leaves the card and the
notes. The extras already carry values that move with the passphrase, so
this copy costs no deniability, and the root plate's place stays bare.

**An heir's kit:** the heir's child's own ms1 plate ("for NAME's kit:
letter L, no passphrase"), beside the sealed bag, as today. The bag sheet
names each of your seats' mk1 plates in that bag; the root is nowhere in
it. **A co-signer's kit:** unchanged.

**Letter A.** The root has letter A; another letter-A seed is allowed, and
`create` labels it "seed A (your own seed, not a root)". Tell the plates
apart by their labels. When the hot child lands on A, only the hot
child's plate goes on a hot device. Never load the root plate on a signer
or a hot device, and never decode it into one.

**The root plate** is kept while any card uses its seeds; it is no card's
plate and is never retired with one. It restores keys, not the wallet: a
card copy (any kit's) or your kit's re-mint sheet is also needed. The
first card's kit notes (its root-plate note) say never to give it to
`create` after its first card's sitting (a re-run at that sitting is the
same first card; anything later is fold J's), that `mr child` on the
offline computer reads it, never a signer, and that a wallet reading it
at standard paths shows nothing.

**Plates that look ordinary.** A plain random 24-word seed and a root,
or a seed a root made, look the same: 24 English words, or an ms1
string. Nothing on a plate says which it is. By default the root
plate's label reads only "may hold funds at nonstandard derivation
paths; keep it; never load it on a signer or online device": it does
not say it is a root, and reads the same with or without a passphrase.
A plate so labelled is a root plate; only the plate is ambiguous, and
the documentation, kept apart from it, says so. A root's words, loaded in a wallet (never do so: see
"Letter A" above), show an empty wallet, since a root holds no coins
itself; a child's words alone show none either, since its coins sit in
the card's wallets. So never judge such a plate worthless from an empty
wallet, and never destroy or give away a plate for that reason. Only
the kit notes and the labels record which plate is which: keep the
first card's notes as the table above says. With `create
--root-label-set-id` the label says plainly "a seed-set root; it holds
no coins itself and rebuilds the set's seeds", with the set id (and
the plate is then not deniable; below).

**One plate spends everything it made.** The root plate with its
passphrase spends every shape, every hot wallet of those seeds included.
Keep it as you would keep all your seeds together. Until destroyed at
sitting step 9, so do the paper root, the children's paper words and the
draw record.

**Deniability, and its limit.** Only the bare root plate is deniable. Each
of these, beside it, lets its holder learn whether the root has a
passphrase and test any guess offline:
- any copy of the card (every kit holds one, an heir's bag included);
- the first card's kit notes (each child's index, the set id and the
  digest move with the passphrase);
- a saved `create` report or `mr child` output;
- the extra plates' seat checks;
- any other plate of a seed the root made (an heir's or the hot child's
  ms1 plate, the mk1 plate of a root seat);
- the plate's own label, if you gave `create --root-label-set-id`.
So keep the notes with a card copy and every item above apart from the
root plate. If the root has a passphrase, its strength carries this; keep
it apart from every plate and every kit. `--root-label-set-id` puts the
set id on the label: the labelled plate is then not deniable either, but
the label might help with future spending if every card copy and the
first card's notes are lost. Without it the label carries no set id and
does not say what the plate is ("Plates that look ordinary", above). Recovery (§7, §9) brings plate and
notes together on the offline computer for its duration only.

## 7. Restoring from the root plate

*Pointed to by:* the root-plate note, the creator's key-source gloss, the
later-card line, the J11 line, `mr child`'s no-card print.

**When:** every signer of yours is lost or broken (a stolen signer is not
this route: fold J), your kit intact. Also whenever a text names "the
plate of the root that made it" as a seed's source.

1. On the offline computer, in the history-off shell (§1), bring the root
   plate and the first card's notes together.
2. Run your restore line from the notes: `mr child --network NET
   --letters YOUR_LETTERS MR1_CARD`, the root plate's ms1 string typed at
   its prompt, the root's passphrase from memory (none if it has none).
   YOUR_LETTERS are your own root-made letters only, less every heir's, so
   no heir's words are printed (the chain still walks the whole mask). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To see which letters a plate makes, run `mr child
   --check --network NET MR1_CARD` with it: it prints "this root makes
   letters …" and no words. A plate whose letters are not the ones your
   notes list for the root you want is another root's plate, not a wrong
   passphrase; give each plate only the letters it makes. Only when
   every root plate fails is the passphrase in doubt.
   **If it exits 2** ("this root's mask does not list L"): this plate is
   another root's, or the line names letters of two roots; check as just
   said and try the other root plate.
   **If it exits 1** ("not a child of this root as read", or "this root
   made no seat of this card"): load nothing and destroy nothing; the root
   plate stays. Check `--network` against your notes' restore line and the
   plate's string as engraved, try the other root plate if there is one,
   and type the passphrase again ("if this root was made with a
   passphrase, run again and type it; a mistyped one gives these same
   letters with other keys"). If it still fails, or you cannot recall the
   passphrase: deposit nothing more to this card's shapes, and keep the
   root plate and your kit as they are (the plate restores your seeds in
   full if you recall the passphrase later). Every signer of yours is
   lost, so your own seats cannot sign until then: spend or move this
   card's coins through the card's other paths while they can (with your
   co-signers now, where the card has them, or by the heirs' path once
   its timelock opens, with that heir; a move to a new seed set is fold
   J's). If the card has no other path, its coins stay locked until the
   passphrase is recalled: keep everything, the plate, the kit and every
   card copy. Wipe the offline computer (§1). (§12's paragraph on the
   root's passphrase is for a signer that still works; it does not apply
   here.)
3. Load each letter's words into its own new signer, one seed per signer
   as before, **with no passphrase**. Heirs' letters stay on their plates.
4. Heirs' and co-signers' seats come from your kit's mk1 plates (or the
   extras), or from their bags. Then `mr export` with the seeds and
   plates; it seats them by letter and fingerprint.
5. Destroy every paper copy of words this run printed (the root plate
   stays). Then wipe the offline computer (§1).

**Words printed without a card** ("not checked against any card"): at a
first card's sitting `create --root` checks the keys exported from them.
Otherwise never use them as printed: print them again with a card of this
set that carries fingerprints (every first card does), `mr child --network
NET --letters L MR1_CARD` on the offline computer, the root plate typed at
its prompt and its passphrase from memory. It prints a letter's words only
when they match the card: use those, and destroy every paper copy of the
print made without a card. (A `--check` run tests only what is typed in
that run, never words printed earlier.) With no card left, re-mint the
card and check its digest (§8). A letter
printed under "not checked against this card (no fingerprint)" is checked
with `mr verify MR1_CARD --network NET --seeds <these words> --keys <that
seat's extra plate or exported key>`.

**A key source.** Where your kit names "the ms1 plate of L, or the plate
of the root that made it", the plate's words come from steps 1 to 2 with
`--letters L`; once they are used, wipe as step 5.

**Later cards** follow today's rules. Root-made seeds are then ordinary
seeds, given by their words (steps 1 to 2) or by their keys; wipe as step
5 once the words are used. Rotation, replacement and loss are fold J's.

## 8. Re-minting a lost card

*Pointed to by:* the re-mint sheet's per-seat source line and mismatch
line; `mr child`'s no-card print.

**When:** every copy of the card is lost; your kit's re-mint sheet
survives. The sheet's first line: "a re-mint replaces only the card: check
its digest, then keep your kit exactly as the first card's notes list it;
engrave nothing else this run names: no ms1 plate of a root child (the
root plate stands in for them) and no new extra plate (the first card's
extras stay at the extras' place)".

1. On the offline computer, in the history-off shell, for each seat the
   sheet lists as "child of root N": `mr child --network NET --letters L`,
   the root plate typed at its prompt, its passphrase from memory; it
   prints the words with no card (or check them against any surviving
   copy). Do not wipe yet.
2. Give the words in `--seeds`, and the seat's key as its extra plate in
   `--keys` (or load the words on a signer with no passphrase and export
   the key at the seat's path). Other seats as the sheet says ("ms1 plate
   L", "mk1 plate"). The hot child's input is the sheet's own
   (`--first-hot-child`, `--retire-child` or `--hot-on`, as printed).
3. Run `create` with every input the sheet prints (the template or the
   shapes file in full, `--room`, the roles, the seat map), **never with
   `--root`**.
4. Check the digest against the one the kit notes give (`mr verify
   MR1_CARD --digest DIGEST`), never the digest the re-mint prints.
5. **If the digest differs, or `create` refuses a child's words:** never
   drop the seed, and never conclude from a mismatch that the backup is
   lost: the root plate and your kit stay as they are. First compare
   every other input with the sheet, character by character: the shapes
   file or template, `--room`, the roles, `--seat-map` and the hot child's
   input; each changes the digest. Correct any that differs and run
   `create` again. Only if they all match: run `mr child` again, the root plate typed at its
   prompt, retyping the root's passphrase first: if this root was made
   with a passphrase, a mistyped one gives these same letters with other
   keys. Check that it prints the network you re-mint on (NET, and the
   base index the sheet gives). Destroy every paper copy of words the
   earlier run printed (the root plate stays), and go back to step 2. Do
   not wipe before the digest matches.
6. Once the digest matches: destroy every paper copy of words this re-mint
   printed (the root plate stays), engrave the card, and wipe the offline
   computer (§1).

An heir's or co-signer's sheet names each root-child seat's mk1 plate in
that kit ("mk1 plate of seat @J, in this bag"), and never `mr child` or
the root.

## 9. Recovery without mr

*Pointed to by:* the root-plate note in the first card's kit notes.
`create --root` prints this section word for word as a sheet in those
notes, so it is written to be read alone, with no `mr`.

**When:** `mr` is not available and your signers must be restored from
the root plate. The root plate is an ms1 string but no signer's seed:
never decode it into a signer, never type its words into one, and never
use a signer's codex32 import (a Coldcard's Import Codex32 or any other)
on it.

**Placeholders:** `N` is the root's number, as the first card's notes
name it ("root N"); no plate shows it, so with more than one root plate
try each plate in turn (step 4); `L` is a letter; `I` is the index those notes list
for letter L.

1. Bring the root plate and the first card's notes together on the offline
   computer, never a signer. Before typing the plate or any words, start
   a shell that keeps no history (bash or zsh: `unset HISTFILE` as its
   first command; fish: start it as `fish --private`; dash keeps none), or
   use a live system with no persistent storage.
2. **Decode the plate to the root's 24 English words**, in that shell:
   - with ms-cli: `ms decode -`, then type the plate's string and end
     with Ctrl-D on a line of its own (end of input, not an empty line).
     Never put the string on the command line: ms-cli refuses it (since
     0.17.0), after your shell has already saved it;
   - or by hand: ignore spaces and hyphens, read upper and lower case
     alike, drop the first 9 characters (`ms10entrs`) and the last 13 (the
     checksum); read each other character as 5 bits by its place in
     `qpzry9x8gf2tvdw0s3jn54khce6mua7l` (q = 0, l = 31); join them, read
     bytes of 8 bits and drop the 0 to 4 bits left over (all 0s). The
     first byte is 00 (a root is English); the other 32 bytes are the
     entropy. Read its bits 11 at a time, each a word's place in the
     BIP-39 English list, counting from 0. The 24th word is short: its
     remaining 3 bits are the start of its place, and the rest of its
     place is the first 8 bits of the entropy's SHA-256, computed on the
     offline computer. Checking the plate's own checksum also needs a
     computer.
3. Give a BIP-85 tool that takes an index, on the offline computer and
   never a signer, the root's 24 words and root N's passphrase, typed from
   memory (none if it has none; no kit holds it). Ask it, per letter, for
   the BIP-85 BIP-39 application, English, 24 words, index I: the index
   the first card's notes list for that letter ("root N made letters L
   (BIP-85 BIP-39 application, English, 24 words, index I, …)").
4. **Check each letter's words before loading any.** Word 1 of letter L's
   words must lie, in alphabetical order, in L's block of the BIP-39
   English list (both ends included): B `avoid` to `cable`; C `cactus` to
   `copper`; D `copy` to `divide`; E `divorce` to `exit`; F `exotic` to
   `garment`; G `gas` to `husband`; H `hybrid` to `lend`; I `length` to
   `morning`; J `mosquito` to `paper`; K `parade` to `quiz`; L `quote` to
   `say`; M `scale` to `soup`; N `source` to `that`; O `theme` to
   `useful`; P `useless` to `zoo`. If any letter's word 1 does not: load
   nothing and destroy nothing. If this root was made with a passphrase,
   type it again: a mistyped or forgotten one gives valid words of other
   wallets. Check also the index and your reading of the plate. With
   more than one root plate, the plates read the same: a plate that fails
   this check may be another root's plate, not a wrong passphrase, so
   decode each other root plate and check again from step 2; only when
   every root plate fails is the passphrase in doubt. This catches about
   15 slips in 16; passing it is no proof.
5. Load each of your own letters' words (never an heir's) on its own new
   signer, with no passphrase.
6. Only then destroy every paper copy of words this procedure produced
   (the root plate stays), and wipe the offline computer: if its shell was
   not started with history off, close every shell first and only then
   delete its history file (bash writes the session back on exit); then
   delete every file this procedure wrote; a live system with no
   persistent storage is wiped by shutting it down.

Signer menus do not reach index 270,028; a tool that takes an index is
needed. The indexes move with the root's passphrase, which is one reason
the notes are kept apart from the plate.

## 10. Rehearsing the root

*Pointed to by:* the root rehearsal line (the first card's kit notes).
T22's root form names it as "your kit's yearly `mr child --check` line".

**Who:** the creator; only her kit's notes carry it. A heir never
rehearses the root and never needs its passphrase. Root-mode cards always
carry seat fingerprints, so any card copy of the set serves.

**Every year:**
1. On the offline computer, in the history-off shell: `mr child --check
   --network NET MR1_CARD`, typing root N's plate (its ms1 string) at its
   prompt and its passphrase from memory (none if it has none).
2. It must exit 0. It prints the per-seat lines and no words; it tests the
   passphrase too, if there is one.
3. Then wipe the offline computer, now (§1).

**If it fails:** type the passphrase again, and the plate's string as
engraved ("if this root was made with a passphrase, run again and type
it; a mistyped one gives these same letters with other keys"); check the
network. If it still fails, or you cannot recall the passphrase: keep
every signer, wipe none of them, deposit nothing more to this card's
shapes, and go to §12.

## 11. Rehearsing a seed's passphrase

*Pointed to by:* the seed rehearsal line (in every kit holding an ms1 plate
other than a root plate) and T22's seed form.

**Which seeds:** a seed with a BIP-39 passphrase of its own (`--passphrase
N=…` or the prompt), whose ms1 plate is in this kit. Never a root plate:
the root's check is §10. Root children carry no passphrase and need no
rehearsal.

**Every year, on the signer that holds the seed:** enter the passphrase
there. **Never wipe or re-import the seed for this check.** Check the
master fingerprint the signer shows against your kit's reference, which
the kit's line prints by card mode:

| Your kit | Reference |
|---|---|
| holds its card loose (the creator, a co-signer, an open heir) | the fingerprint `mr decode MR1_CARD` lists for the seat; a hot child's parent that fills no seat: the one the notes give for it |
| a sealed or executor-mode heir's kit | the fingerprint this kit's seat-key line for the seat gives; never the card in the bag (or with the executor) |
| a card without fingerprints, a sealed or executor-mode heir's kit | the xpub the signer shows at each of this kit's seat-key lines' origin path, matched against that line |
| a card without fingerprints, a kit holding its card loose | export the record at the seat's origin path (the kit's "seat @I (letter L): origin path" line) with the passphrase entered; give it to `mr verify MR1_CARD --network NET --keys …` beside the kit's mk1 plates and the `--seat-check` values the notes give: it passes when it prints a line beginning `record K → seat @I` |

**If you cannot recall the passphrase:** deposit nothing more to this
card's shapes, and never power off or update a signer that still has it.
Go to §12 now: a session ends at the next power-off.

## 12. A forgotten passphrase

*Pointed to by:* the root and seed rehearsal lines (through §10 and §11).

**The root's passphrase.** Nothing can recover it, not `mr`, not a plate,
not a kit. The root plate no longer backs your seeds, but your signers
still hold and spend them. Keep every signer and wipe none of them;
deposit nothing more to this card's shapes; make a new backup before a
signer fails. New seeds and a new seed set are fold J's: this release has
no designed route for that new backup.

**A seed's own passphrase.**
- **If your signer still has it** (a stored passphrase, or a session still
  open): while that signer still signs, spend or move this card's coins
  with it (on a card made without `--root`, by today's spending
  procedure; on a card made with `--root`, a move to a new seed set is
  fold J's), never powering it off or updating it meanwhile, and deposit
  nothing more to this card's shapes. A session ends at the next
  power-off, so use the window; do not wait it out.
- **Otherwise:** on most signers, which ask for the passphrase at each
  start, this seat can no longer sign. Spend or move this card's coins
  through the card's other paths while they can (in the same way), and
  deposit nothing more. The seed's plate restores another wallet without
  the passphrase.

## 13. An heir spending

*Pointed to by:* no fold I text (the bag sheet is today's); included so
the manual's `mr` chapter covers the heir's journey of a root-mode card.

The heir's seed (letter D for Bob) was made by the creator's root, but it
is an ordinary seed: Bob's plate carries no passphrase, and he never needs
the root or its passphrase.

1. **Before sealing** (the creator, at sitting step 8): `mr verify
   MR1_CARD --network NET --set-id ID --seeds BOB_PLATE --keys <the bag's
   mk1 plates>` must pass (exit 0, `seed 1 → seat @3`, "passed, but …
   only filled" is a pass).
2. **When the heir path opens** (its timelock passed), Bob opens his bag
   and types his plate only on an offline computer, in a shell started
   with history off (as §1: bash or zsh, `unset HISTFILE` as its first
   command; fish, `fish --private`): his plate alone now spends the heir
   path. There he checks the card with `mr verify MR1_CARD --digest
   DIGEST` (the digest his bag sheet gives), then runs `mr export --seeds
   BOB_PLATE --keys <the bag's mk1 plates>`. His plate seats by letter and fingerprint; on
   a card with several shapes, `--shape` is in every spend line it prints.
3. To put his seed on a signer: decode his ms1 plate to its words on the
   offline computer, in a shell started with history off, with `ms decode
   -` (type the string, end with Ctrl-D, never the string on the command
   line), or by hand (§9 step 2, his plate's length), and enter the words
   with the signer's import by words, with no passphrase. Never use a
   codex32 import on an ms1 plate. A plate labelled "may hold funds at
   nonstandard derivation paths; keep it; never load it on a signer or
   online device" (or "root N, letter A …") is a root
   plate, never decoded into a signer (`mr member --for-spend`'s recipe says so).
   When he is done (after step 2, or after this step if he takes it), he
   wipes the offline computer as §1 says (the wipe line).
4. **An heir with a passphrase of her own** (Carol, J8) brought an
   independent seed: her kit holds no root-made plate, and her passphrase
   lives in her memory, never in a kit (§2); she rehearses it as §11 says.

A stolen sealed bag's plate spends the heir path when the timelock opens;
that is the accepted cost of a root-made heir seed carrying no passphrase.

---

## P3 fold log (one line per Important folded here)

| Id | Disposition in P3 |
|---|---|
| WB2-I1 | §3 step 9: the gate reads "with T8 passed on each root's kept plate", and the list "for each root, every plate of it but the one that passed T8", matching B3's destroy line (two roots keep one plate each). |
| JB2-1 | §9 (the printed sheet): new step 4, before any load or destroy, checks word 1 of each letter's words against that letter's block of the English list, given as alphabetical word ranges B `avoid`–`cable` … P `useless`–`zoo` (places 128·L to 128·L+127, A = 0, computed from BIP-39's `english.txt`, sha256 `2f5eed53…`, 2048 words, checked sorted and equal to the vendored `bip39` list), with the passphrase clause on failure; old steps 4–5 become 5–6. Still data-free and identical with or without a passphrase. |
| JB2-2 | §7 "Words printed without a card": print them again with a card of this set (`mr child --network NET --letters L MR1_CARD`), use the words it prints (only when they match), destroy the cardless print; the `--check` route there is dropped. |
| JP2-1 | §5.2: a readable plate failing T8 is first checked for the network (`create`'s, from the kept command line) and the card's strings (never a rehearsal card's); a wrong one is corrected and T8 run again, never a re-make. |
| JP2-2 | §3: the rehearsal gives every command that takes it `--network signet`; step 5 gives `create` `--network NET` (none is mainnet); the worked example shows `--network mainnet`; §4 step 2.2 lets the network you mean decide whether `create` or `mr child` is re-run. |
| JP2-3 | §8 step 5: a mismatch first sends the reader to compare the shapes file or template, `--room`, the roles, `--seat-map` and the hot child's input with the sheet; only then `mr child` and the passphrase; a mismatch never means the backup is lost. |
| JP2-4 | §13 step 2: Bob types his plate only on an offline computer in the history-off shell (as §1), and wipes it at the end (after step 2 or 3). |
| JP2-5 | §3 step 8 engraves the card (and its second copy in a root run) and prints the kit notes (index line, re-mint sheet, digest, the no-`mr` sheet, heirs' notes and bag sheets) and types MR1_CARD from the engraved card in the checklist; step 9 and §1 step 5 wipe only after. B3 §3.3 restores today's "unrecoverable until this card is engraved" opening in root runs. |

## P2 Minors (not fixed; owner rule)

Every P2 Minor and Nit of `review-P2-journeys.md`, deferred to
`mr-fold-i-deferred-minors` with its id: **JP2-6** (internal ids in the
sections; T20c's and T20r's table rows not quoted); **JP2-7** (§4 step 6
never re-plans your own letter); **JP2-8** (JB1-5, JB1-6, JB1-7, JB1-10
unchanged); **JP2-9** (no hot-seat step in §3); **JP2-10** (no branch for
the extras lines, an mk1 plate or §5.4's next step); **JP2-11** (§9's
gaps: (a) SHA-256 of the bytes, (b) which tool checks the checksum, (c)
no check of the result: covered in part by JB2-1's fold, the word-1
check; registering the policy stays, (d) "the offline computer"
undefined, the constant's lines, the hot wallet); **JP2-12** (§8 step 3's
prompts on a re-mint); **JP2-13** (the screen-only fingerprint; what
captures stderr); **JP2-14** (§7 stops at loading: no failure branch, no
policy registration, no hot wallet); **JP2-15** (§5.2's last resort
without a wipe; "word 1 or 2"); **JP2-16** (§4 steps 4 and 7: the wrong
signer against the wrong seed); **JP2-17** (§12's "fold J" in the seed
branch); **JP2-18** (each seat's path at step 4; the label flag at step
5); the five Nits (§2 step 4's layout note; §3 step 9's "for each root":
covered by WB2-I1's fold; §13 step 1's `@3`; §4 step 6's "seed N … root
N"; §13 step 3's pointer to §9 step 2).

## P4 fold log (one line per Important folded here)

| Id | Disposition in P4 |
|---|---|
| JP3-1 | §3, after the rehearsal paragraph: a rehearsal engraves nothing (strings on paper, T8 and the checklist typed from it) and is ended before the real sitting: every signer loaded with the rehearsal root's children wiped (never one holding someone else's seed), any hot wallet deleted, every paper and print destroyed and any plate engraved after all ground or cut through, then the offline computer wiped; the real root plate is engraved only at the real sitting. |
| JP3-2 | §3 step 5: `mr create … > report.txt`, stdout only, never `2>`, `2>&1` or `&>` (the prompts and secrets stay on the screen); step 7 takes MR1_CARD from it; step 8 engraves the card and prints the kit notes from it; step 9's wipe deletes it with every other file the sitting wrote; the J1 worked example's `create` line gains `> report.txt`. B4 needs no change for it (B4 §22). |
| SB3-I1 | §3 step 9: the last destroy item reads "any copy of an ms1 string `create` printed that is written on paper, photographed or saved in a file (never a plate this step keeps: each root's plate that passed T8 and each heir's plate that passed its check)", matching B4's destroy line. |

## P3 Minors (not fixed; owner rule)

Every P3 Minor and Nit of `review-P3-journeys.md`, deferred to
`mr-fold-i-deferred-minors` with its id: **JP3-3** (§9's "Signer menus do
not reach index 270,028" is false for SeedSigner); **JP3-4** (§3 step 8
and §6 promise a second card copy in every root run, B4 only where the run
mints extras); **JP3-5** ((a) §9's hand decode has no self-check of the
root's word 1; (b) §9 steps 3 and 4 derive heirs' words too); **JP3-6**
(§10's "any card copy of the set serves" against a later card without
fingerprints; a plate that does not read sent to §12); **JP3-7** (Nits:
§4's "steps 1, 2, 3 and 7"; §10's "A heir"; §13 step 2's history-off forms).

## P5 fold log (one line per Important or ruling folded here)

| Id | Disposition in P5 |
|---|---|
| SB4-I1 / RB4-I1 | §5.1: `--seeds` lists every word set `mr child` printed and every other seed your role lists that has no passphrase of its own (its ms1 plate or its words); a seed with its own passphrase goes by its seat's record in `--keys`, matching B5's T20 (today's SEEDS_YOU_HOLD). |
| JB4-1 | §3 step 9: the kept list in the last destroy item gains "and the hot child's plate where a role lists `hot`", matching B5's destroy line. |
| JB4-2 | §7 step 2: a branch for `mr child` exiting 1 during a restore: load and destroy nothing, the root plate stays; check `--network` and the plate's string, retype the passphrase; if it still fails or the passphrase is gone, deposit nothing more, keep the plate and the kit, the card's other paths still spend; wipe, then §12. |
| R 21:09 (label wording ambiguous) | §6: the root plate paragraph quotes the default label's last clause; a new paragraph "Plates that look ordinary" (a root and its children look like ordinary seeds; a root's words in a wallet show an empty wallet, so a plate is never judged worthless; only the kit notes and labels record which plate is which; the plain label only with `--root-label-set-id`); the deniability paragraph's last sentence; §13 step 3 names both labels. |

## P4 Minors (not fixed; owner rule)

Every P4 Minor and Nit of `review-P4-journeys.md`, deferred to
`mr-fold-i-deferred-minors` with its id: **JP4-1** (§8 never saves the
re-mint `create`'s report to a file); **JP4-2** (§13 step 2's `mr
export` omits the card `export` requires); **JP4-3** (§5.1 (a) and (c)
wipe "that signer" without first checking which device the record came
from; extends JP2-16); **JP4-4** (§4 step 1.3 loops on a duplicated
`--keys` record); **JP4-5** (printing the kit notes and the disk wipe
leave copies: a networked printer, swap and hibernation, the signers'
SD cards); **JP4-6** (T5 has no route in §4); **JP4-7** (Nits: §3 step
6's "Label it as `create` prints"; "sitting signer" undefined; `>
report.txt` under bash's `noclobber`).

## P6 fold log (one line per Important or ruling folded here)

| Id | Disposition in P6 |
|---|---|
| WB5-I1 = JB5-I1 = RB5-I3 = JP5-2 | §5.1 (d): `verify`'s two texts for a seed of yours no root made whose fingerprint is not the card's; deposit nothing; never leave the seed out of `--seeds` (`mr`'s "leave it out" is for a seed with its own passphrase only); never wipe that signer; first check its fingerprint with no passphrase; with no passphrase of its own, turn the signer's passphrase off, export with none and re-make the first card at this sitting (destroy the card and every plate engraved for it but the root plate, as §5.2; keep the root plate, the paper root and the printed words); meant to keep the passphrase, re-make giving it to `create` as a seed with its own passphrase. B6 §3.3 widens "the first card" to this re-run and prints "Never leave a seed out of `--seeds` to make this line pass" in T20. |
| JP5-1 | §7's exit-1 branch: no longer goes to §12; your own seats cannot sign; spend or move the coins through the card's other paths while they can (co-signers now, or the heirs' path once its timelock opens); with no other path the coins stay locked until the passphrase is recalled: keep everything. |
| RB5-I2 | §3 step 7 (two roots: engrave and T8 each plate in turn, once per root plate; nothing added to the labels; plates kept apart in the notes' root order); §7 (try each root plate, `mr child --check` to see a plate's letters, another root's plate is not a wrong passphrase; a branch for exit 2 "this root's mask does not list L"; exit 1 tries the other plate); §9, the sheet (placeholder N, and step 4's failure clause: try each root plate before doubting the passphrase). |
| RB5-I1 and R 21:43 | §6: the label quote is the new default, "may hold funds at nonstandard derivation paths; keep it; never load it on a signer or online device", said plainly to be a root plate's; the root plate paragraph names the kit notes (the root-plate note), not the label, as carrying "never give it to `create` after its first card's sitting", `mr child` and the empty-wallet note; §13 step 3 quotes the new label. |

## P5 Minors (not fixed; owner rule)

Every P5 Minor and Nit of `review-P5-journeys.md`, deferred to
`mr-fold-i-deferred-minors` with its id: **JP5-3** (two roots' plates
identical, P5 never says how to tell them apart: covered in part by
RB5-I2's fold, §7 and §9; the §6 sentence stays); **JP5-4** (§6's "look
the same" overstates it); **JP5-5** (§7's exit-1 branch treats any exit 1
as a passphrase doubt even when other letters matched); **JP5-6** (the
finder of an ambiguously labelled plate gets no next step); **JP5-7**
(Nit: "Nothing on a plate says which it is" beside "tell the plates apart
by their labels"). The B5 reviews' Minors that touch this track (WB5-M5,
SB5-M1, SB5-M2, JB5-M1 … JB5-M4) are listed in B6 §8b "B5 Minors".
