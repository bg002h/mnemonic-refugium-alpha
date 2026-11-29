#### Edit T1: `ci/doc-flag-lint.test.sh` (replace)

````
   --check --network NET MR1_CARD` with it: it prints "this root makes
````

````
   --network NET --letters LETTERS MR1_CARD` with each, LETTERS the
````

#### Edit T2: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
3. **Print the children's words.** `mr child --network NET`, the root's
   words typed at its prompt, then the same passphrase. Check that the
````

````
3. **Print the children's words.** `mr child --network NET --letters
   LETTERS`, LETTERS as at step 2, the root's words typed at its prompt,
   then the same passphrase. Check that the
````

#### Edit T3: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
7. **Check the plate.** `mr child --check --network NET MR1_CARD`,
   MR1_CARD the card's strings from `report.txt`, the plate's ms1 string
````

````
7. **Check the plate.** `mr child --check --network NET --letters LETTERS
   MR1_CARD`, MR1_CARD the card's strings from `report.txt` and LETTERS
   the `--letters` of the root's T8 line there, the plate's ms1 string
````

#### Edit T4: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
   and run the root check (`mr child --check`) on each just after engraving it, once per root plate; it
   prints "this root makes letters …", which must be the letters the
````

````
   and run the root check (`mr child --check`) on each just after engraving it, with that root's LETTERS (its own T8 line); it
   must exit 0, and it prints "this root makes letters …", which must be the letters the
````

#### Edit T5: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
      `mr child --network NET`, load its words, export again, and run
      `create` again.
````

````
      `mr child --network NET --letters LETTERS` (LETTERS as in "The first
      sitting" step 3), load its words, export again, and run `create`
      again.
````

#### Edit T6: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
   no heir's words are printed (the chain still walks the whole mask). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To see which letters a plate makes, run `mr child
   --check --network NET MR1_CARD` with it: it prints "this root makes
   letters …" and no words. A plate whose letters are not the ones your
````

````
   no heir's words are printed (`mr child` prints the words of `--letters` alone). It
   exits 0 and prints the words of your own letters only.
   **With more than one root plate** (the plates read the same): try
   each plate in turn. To tell the plates apart, run `mr child --check
   --network NET --letters LETTERS MR1_CARD` with each, LETTERS the
   `--letters` your notes' rehearsal line gives for the root you want:
   that root's plate exits 0 and prints "this root makes letters …" and
   no words; another root's plate exits 2. A plate whose letters are not the ones your
````

#### Edit T7: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
give `create` `--root-letters` with your root letters on each.
Root-made seeds are then ordinary seeds, given by their words (steps 1
to 2) or by their keys; wipe as step 5 once the words are used.
````

````
give `create` on each the flags of the line "later cards …" in the kit
notes of this set's newest card, as printed (`--root-letters …` and
`--grown none`). Root-made seeds are then ordinary seeds, given by their
words (steps 1 to 2) or by their keys; wipe as step 5 once the words are
used.
````

#### Edit T8: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
   --network NET MR1_CARD`, typing root N's plate (its ms1 string) at its
   prompt and its passphrase from memory (none if it has none).
````

````
   --network NET --letters LETTERS MR1_CARD`, LETTERS the `--letters` your
   kit notes' rehearsal line gives for root N, typing root N's plate (its
   ms1 string) at its prompt and its passphrase from memory (none if it
   has none).
````

#### Edit T9: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
| `--root-letters <L,…>` | The letters your set's roots made, as every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill |
````

````
| `--root-letters <[N:]L,…>` | The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill |
| `--grown <none>` | The seeds of this set grown from another seat's seed, as the line "later cards …" in the kit notes of this set's newest card prints them: `none` |
````

#### Edit T10: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
| `--horizon <years>` | The heir's default scan horizon in years (11 … 31; 10 is the default, written by omitting the field) |
| `--min-deposit <sats>` | The minimum sensible deposit to print, in sat |
````

````
| `--horizon <years>` | The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field) |
| `--min-deposit <sats>` | The minimum sensible deposit to print, in sat |
````

#### Edit T11: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
the set takes `--root-letters`, and a new root joins the set only on a successor that
````

````
the set takes the flags of the later-card line (`--root-letters …`, one value per root, and
`--grown none`), and a new root joins the set only on a successor that
````

#### Edit T12: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
| `--horizon <years>` | The heir's default scan horizon in years (11 … 31; 10 is the default, written by omitting the field) |
````

````
| `--horizon <years>` | The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field) |
````

#### Edit T13: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
derives the whole chain for the network's coin.
````

````
derives each letter's child by walk 2b for the network's coin: every letter's search starts at
the base index, so `--letters D` gives the same D as a run over every mask letter.
````

#### Edit T14: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**`--root-letters`**: the letters the set's roots made, as every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, or the journal's setup page.
Its grammar is `create`'s (letters B … P, comma-separated, either case; any other value is
the argument parser's refusal, usage, exit 2). A cold seat is root-made when its letter on
its card is in `--root-letters`; the hot seat is root-made when its parent's letter is,
never by its own child letter. It is required when `root` is named, plain or with
`--destroyed` (AT34); given without `root`, it still marks seats root-made.
````

````
**`--root-letters`** (repeatable, one value per root): the letters the set's roots made, as the line "later cards …" in the kit notes of this set's newest card prints them (one value per root, or the bare list when the set has one root), or the journal's setup page.
Its values, the parser's refusals and the four refusals of the values read together are
`create`'s (usage, exit 2); wherever this verb reads `--root-letters` it reads the union of
the values, so naming `root` still marks every root's letters. A cold seat is root-made when its letter on
its card is in `--root-letters`; the hot seat is root-made when its parent's letter is,
never by its own child letter. It is required when `root` is named, plain or with
`--destroyed` (AT34); given without `root`, it still marks seats root-made.

**`--grown none`**: taken, and it changes nothing, so the later-card line's flags are given
whole; any other value is the argument parser's refusal, and a repeat the usage refusal
`create` prints.
````

#### Edit T15: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--root-letters` value, a `--sibling` value that is no mr1 string.
````

````
`--root-letters` or `--grown` value, a `--sibling` value that is no mr1 string. Then, before
step 2, the four refusals of the `--root-letters` values read together and the repeated
`--grown none` refusal, as `create` prints them (usage, exit 2).
````

#### Edit T16: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`root` needs `--root-letters`: copy the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made
````

````
`root` needs `--root-letters`: give the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made
````

#### Edit T17: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>); copy the letters again from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if <L> is in them, give every card of this set with `--card`, retired cards included
````

````
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>); copy the values again (the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if <L> is in them, give every card of this set with `--card`, retired cards included
````

#### Edit T18: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
; if a root made <L>, its root plate still carries it: run this again adding `--root-letters` with the letters from every line "root … made letters …" in the kit notes of this set's cards
````

````
; if a root made <L>, its root plate still carries it: run this again adding the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed
````

#### Edit T19: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
if a root made any seed of this set, add `--root-letters` with the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved
````

````
if a root made any seed of this set, add the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved
````

#### Edit T20: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
off main; `--root-letters <list>` when the run was given `--root-letters`; on a room
````

````
off main; one `--root-letters <value>` per value when the run was given `--root-letters` (the
bare list, or the `<n>:` values in ascending \<n\>, each in capitals, ascending); on a room
````

#### Edit T21: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
seat's letter, each seat of \<R\>'s new letter, `hot` at `@<h>`; \<rl\> the run's
`--root-letters` list), followed, when `@<p>` is in \<list\>, by the second text:

```text
Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card --seat-map <map>` added after `--root-letters <rl>` (and after `--room 16` when the command has it), KEY and WORD1 of seats <list> then from the new root's children
````

````
seat's letter, each seat of \<R\>'s new letter, `hot` at `@<h>`), followed, when `@<p>` is in
\<list\>, by the second text:

```text
Or, to give seats <list> a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters <letters>, and run the same command with `--root - --root-first-card --seat-map <map>` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats <list> then from the new root's children
````

#### Edit T22: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
| `--root-letters <L,…>` | The letters this set's roots made, as every line "root … made letters …" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named |
````

````
| `--root-letters <[N:]L,…>` | The letters this set's roots made: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated); needed when `root` is named |
| `--grown <none>` | The seeds of this set grown from another seat's seed, as the line "later cards …" in the kit notes of this set's newest card prints them: `none` |
````

#### Edit T23: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
person in a role and, if a root made any seed of this set,
`--root-letters` with the letters from every line "root … made
letters …" in the kit notes of this set's cards (the first card's,
and each successor's made with `--root -`): `create` then prints the root's
move check, which runs before the card is engraved. 4. Follow the order of an addition that `create`
````

````
person in a role and, if a root made any seed of this set, the flags
of the line "later cards …" in the kit notes of this set's newest
card, as printed (`--root-letters …` and `--grown none`): `create`
then prints each root's move check, which runs before the card is
engraved. 4. Follow the order of an addition that `create`
````

#### Edit T24: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--root-letters` with the letters from every line "root … made
letters …" in the kit notes of this set's cards (the first card's,
and each successor's made with `--root -`): `create` then prints the root's move check, which
runs before the card is engraved. A new root may back the new seeds
````

````
the flags of the line "later cards …" in the kit notes of this set's
newest card, as printed (`--root-letters …` and `--grown none`):
`create` then prints each root's move check, which runs before the
card is engraved. A new root may back the new seeds
````

#### Edit T25: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
always add `--root-letters` with the letters from every such line in
the kit notes of this set's cards (the first card's, and each
successor's made with `--root -`), or from the journal's setup page.
````

````
always add the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, or copy them from the
journal's setup page.
````

#### Edit T26: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
OTHER_CARD --held SEATS --network NET --height H --time T`, LETTERS from
every line "root … made letters …" in the kit notes of this set's
cards (the first card's, and each successor's made with `--root -`),
````

````
OTHER_CARD --held SEATS --network NET --height H --time T`, `--root-letters
LETTERS` being the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one
`--root-letters` per root),
````

#### Edit T27: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
--card OTHER_CARD --held SEATS --network NET --height H --time T`, and
act now, not when convenient: each seed the root made is now on one
````

````
--card OTHER_CARD --held SEATS --network NET --height H --time T`
(`--root-letters LETTERS` being the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed), and act now, not when convenient: each seed the root made is now on one
````

#### Edit T28: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
shows its words: yes or no"; and, for a set made with a root, once:
"root made letters LIST", copied from every line "root … made letters
…" in the kit notes of this set's cards.
````

````
shows its words: yes or no"; and, for a set made with a root:
"later-card flags FLAGS", FLAGS the flags of the line "later cards
…" in the kit notes of this set's newest card, copied as printed
(`--root-letters …` and `--grown none`); write it again after a
successor made with `--root -`.
````

#### Edit T29: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
`--root -` is that root's first card. Every later card of a set made with `--root` takes
`--root-letters` with the letters from every line "root … made letters …" in the kit notes
of the set's cards: `create` then prints the root's move check (AT28). `--seat-map` is taken
````

````
`--root -` is that root's first card. Every later card of a set made with `--root` takes the
flags of the line "later cards …" in the kit notes of the set's newest card, as printed
(`--root-letters …`, one value per root, and `--grown none`): `create` then prints each root's
move check (AT28). `--seat-map` is taken
````

#### Edit T30: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**`--root-letters`**: without it, a `--supersedes` run given `--root -` is refused (usage,
exit 2); a letter that fills no seat of the cards given is refused (AT87c, exit 1); a
`--supersedes` run given `--root -` prints the letters back (AT26b, stdout, before any
prompt):

```text
`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill
```

```text
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>). Copy the letters again from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if <L> is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out
```

```text
`--root-letters <list>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If any line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in <list>, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card
````

````
**`--root-letters`** (repeatable: the bare list `<L>,<L>…` for a set with one root, or one
`<n>:<L>,<L>…` per root, \<n\> the root's number in the kit notes; the rules below read the
union of the values): without it, a `--supersedes` run given `--root -` is refused (usage,
exit 2); a letter that fills no seat of the cards given is refused (AT87c, exit 1); a
`--supersedes` run given `--root -` prints the values back (AT26b, stdout, before any
prompt; \<values\> the run's values as the successor command prints them, joined by
" --root-letters "):

```text
`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill
```

```text
`--root-letters`: letter <L> fills no seat of the cards given (their letters: <list>). Copy the values again: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If <L> is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out
```

```text
`--root-letters <values>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If the line "later cards …" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card
````

#### Edit T31: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
--seat-map <map>`), with `--root-letters <list>` after `--network <net>` when the run was
given `--root-letters`:
````

````
--seat-map <map>`), with one `--root-letters <value>` per value of the run after `--network <net>`
when the run was given `--root-letters`:
````

#### Edit T32: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
(2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command
````

````
(2) a new root for the whole set: a room successor (a full move) that replaces every seat root <n> made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, and it prints that successor's command
````

#### Edit T33: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
when `--root-letters` is given and the card keeps a root-made seat other than `@<h>`; with one letter, "any of
letters \<L\>" reads "letter \<L\>"):

```text
before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn (the lines "root … made letters …" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network <net> <new card strings> <chain cards>` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back
````

````
when `--root-letters` is given and the card keeps a root-made seat other than `@<h>`;
\<root commands\> one per root named, ascending \<n\>, joined by "; ", each ``with root <n>'s
plate, `mr child --check --network <net> --letters <root n's letters> <new card strings> <chain cards>` ``,
\<root n's letters\> the letters of root \<n\>'s `--root-letters` value (the bare list is root
1's) that a seat of the new card has, comma-separated; a root with none is not named):

```text
before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: <root commands>; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back
````

#### Edit T34: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
successor without `--root -` given `--root-letters`, whose card keeps a root-made seat other than `@<h>`):

```text
rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing in turn each root plate of this set that made any of letters <kept root letters> (the lines "root … made letters …" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints "letter <L>: replaced on this card". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; <the procedure pointer "Rehearsing the root">. Then wipe the offline computer: <the wipe line>
````

````
successor without `--root -` given `--root-letters`, whose card keeps a root-made seat other than `@<h>`;
\<root commands\> one per root the move check names, as there, each ending in `MR1_CARD` in place
of \<new card strings\> \<chain cards\>):

```text
rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): <root commands>; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; <the procedure pointer "Rehearsing the root">. Then wipe the offline computer: <the wipe line>
````

#### Edit T35: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**T3, the chain** (a chain that cannot find a mask letter in its window):

> root \<n\>'s chain passes index \<b + 4095\> without letter \<L\>
````

````
**T3g, the grown window** (walk 2b cannot find a mask letter's child in its window):

> root \<n\>'s grown window passes index \<b + 4095\> without letter \<L\>
````

#### Edit T36: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
> `mr` never generates a seed: on the offline computer, `mr child --network <net>`, root \<n\> typed at its prompt, prints root \<n\>'s child \<L\>'s words; load them on this seat's signer with no passphrase and export the key at \<path\>; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)
````

````
> `mr` never generates a seed: on the offline computer, `mr child --network <net> --letters <L>`, root \<n\> typed at its prompt, prints root \<n\>'s child \<L\>'s words; load them on this seat's signer with no passphrase and export the key at \<path\>; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)
````

#### Edit T37: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**The T8 line** (the first card's kit notes; the sitting's report):

> on the offline computer, with root \<n\> read from its plate, run `mr child --check --network <net> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; see "When a day-0 check fails" in `mr --help`

**The root rehearsal line** (the first card's kit notes):

> rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing root \<n\>'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root \<n\>'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see "Rehearsing the root" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down
````

````
**The T8 line** (the first card's kit notes; the sitting's report; \<letters\> every letter root \<n\> makes, its mask's letters, which are its seats' letters on this card, in capitals, ascending, comma-separated, as `mr child --letters` takes them):

> on the offline computer, with root \<n\> read from its plate, run `mr child --check --network <net> --letters <letters> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; see "When a day-0 check fails" in `mr --help`

**The root rehearsal line** (the first card's kit notes; \<letters\> as the T8 line's):

> rehearse yearly, on the offline computer: `mr child --check --network <net> --letters <letters> MR1_CARD`, typing root \<n\>'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root \<n\>'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see "Rehearsing the root" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down
````

#### Edit T38: `docs/manual/src/40-cli-reference/45-mr.md` (replace)

````
**The later-card line** (the creator's kit notes; \<list\> every mask letter of every root of the run, ascending, comma-separated):

> later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see "Restoring from the root plate" in `mr --help`) or their keys; give `create` `--root-letters <list>` on every later card of this set
````

````
**The later-card line** (once in the creator's kit notes of every card of a set made with a root: in a `--root` run, before AT31; in an `--addendum-to` or `--supersedes` run without `--root -` given `--root-letters`, right after the block table; \<N\> the number of roots, \<root|roots\> "root" when \<N\> is 1, else "roots"; \<root values\> `--root-letters <list>` with one root, else one `--root-letters <n>:<list>` per root, ascending \<n\>, joined by spaces; each \<list\> that root's letters in capitals, ascending, comma-separated: in a `--root` run its mask letters, else the run's value for it):

> later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see "Restoring from the root plate" in `mr --help`) or their keys; this set has \<N\> \<root|roots\>: give `create` on every later card of this set these flags, as printed: `<root values> --grown none`, and `mr lost-or-stolen` on this set the same flags
````

