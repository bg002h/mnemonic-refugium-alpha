# Section T report: the toolkit manual's `mr` chapter in lockstep (spec §11.1 Build impact (10))

## Result

- Toolkit branch `build/mr-w14-stage1-manual` (worktree
  `/scratch/code/shibboleth/mt-w14s1-sec-t`, from `origin/master` `1291015a`),
  one commit `a8239cc8` ("manual(mr): W-14 stage 1 in lockstep (mr spec §11.1
  Build impact (10))"). Not pushed.
- mr built from `af5fc21b` (`mr 0.1.0-dev (af5fc21b)`), worktree
  `/scratch/code/shibboleth/mr-w14s1-sec-t`, `CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-t-target`.
- 45 edits: 44 in `docs/manual/src/40-cli-reference/45-mr.md`, 1 in
  `ci/doc-flag-lint.test.sh`. `docs/manual/tests/cli-subcommands.list` needs no
  change (no verb added or removed). No other toolkit file quotes the changed
  `mr` texts (grep of `docs/`, `ci/`, `design/`).
- STOPs: none.
- The pairs below are checked: applied from this report to `1291015a`'s two files, they reproduce `a8239cc8` byte for byte.

## What the edits cover

- `rootletters.py --list` printed 36 chapter lines at `1291015a` (confirmed).
  Every one that quotes a stage-1 text now carries the stage-1 text. The rest
  are unchanged because their wording did not change: the step 5 and step 7
  headers of lost-or-stolen, the AT87 and \<why\> glosses, line 6622
  "Without `--root-letters`, option (2) reads".
- The four root procedures ("The first sitting", "When create refuses a
  root", "Restoring from the root plate", "Rehearsing the root") and the six
  pages ("Adding a person (addendum)", "Replacing a seat", "Something is lost
  or stolen: first steps", "The root plate is stolen", "A lost item, kept as
  lost", "The journal: first pages") are copied word for word from what mr
  prints. A script checks it: for each of the 27 pages, the chapter block
  equals `mr procedure <name>` (all 27 match after the edits; 10 differed
  before).
- Every printed `mr child --check` names `--letters`: T8, the root rehearsal
  line, AT28 and the successor's rehearsal line (one command per root plate,
  shown as \<root commands\> with a gloss), and procedure steps 3, 7 and 2.2,
  the "more than one root plate" paragraph and Rehearsing step 1. Every
  printed `mr child --network` names `--letters`, including the has-no-key
  tail. The later-card line now has §5e's new text and placement.
- Review r1 M5's item-1 texts: (a) "the chain still walks the whole mask"
  (Restoring step 2, via RPI); (b) T3, renamed **T3g** with its text "root
  \<n\>'s grown window passes index \<b + 4095\> without letter \<L\>"; (c) the
  `mr child` section's "derives the whole chain" is now walk 2b (spec §7 `mr
  child`).
- `--horizon` rows of `create` and `upgrade`: "11 … 63".
- `create` and `lost-or-stolen`: the `--root-letters <[N:]L,…>` rows and new
  `--grown <none>` rows, each value name and help exactly as `--help` prints
  them.
- Quote check: every placeholder-free segment of each edited quote occurs in
  `chain_text.rs`, `lost_text.rs` or `error.rs` at `af5fc21b`. The only miss
  is the root rehearsal line's expanded wipe line, which was already there and
  is unchanged.
- Runnable, checked against clap on the built mr. Each of these gets past the
  argument parser and fails only later, on the bogus card or root:
  - `mr child --check --network signet --letters B,D MR1`
  - `mr child --network signet --letters B`
  - `mr lost-or-stolen MR1 root --root-letters 1:B,D --root-letters 2:E --grown none --card MR1 --held none --network signet --height 1 --time 1`
  - `mr create --supersedes MR1 --root - --root-first-card --root-letters B,D --grown none`

  `create --addendum-to … --root-letters … --grown none` gets past
  `requires = "later_card"` and stops on `--shapes`. That is the existing
  addendum requirement.

## Decisions for the lead (not STOPs)

1. **New stage-1 texts not added.** These are G31's two texts, refusals 1 to 4
   of the `--root-letters` values, the parser's two `--root-letters` reasons,
   the `--grown` parser reason and its repeat refusal, and the `--horizon`
   above-63 refusal. Build impact (10) does not list them, so the chapter
   does not quote them. The `--grown none` paragraph and lost-or-stolen
   step 1 do mention the repeat refusal and refusals 1 to 4 by name. If the
   lead wants them quoted word for word, the J2 section, after AT26b, is
   where they belong.
2. **Kept as mr prints them:** the unchanged RPI sections still say "A wrong
   passphrase gives a chain with the right letters" (The offline computer),
   and "The first sitting"'s worked example still has "`mr child --network
   mainnet` prints B's and D's words", with no `--letters`. Both are spec
   §5c text that stage 1 did not change, and the chapter quotes `mr --help`
   word for word. The worked example's command is a printed `mr child`
   without `--letters`, which the spec could note as a deferred minor of §5c.
   It is not this section's to change.
3. **Edit 45 (`ci/doc-flag-lint.test.sh`)** updates the stub help's last
   wrapped line to the real `mr --help`'s new line. The stub is only a
   fixture: the mutation test passes with or without this edit.

## Gate (run once each, logs under `/scratch/cache/w14s1-sec-t-gate/`)

Pinned sibling CLIs were built from their tags, as the workflow installs
them (`cargo install --git file:///scratch/code/shibboleth/<repo> --tag …
--root /scratch/cache/w14s1-sec-t-clis`): mk-cli-v0.13.0,
descriptor-mnemonic-md-cli-v0.20.3 (`--features cli-compiler`) and
ms-cli-v0.20.1. The `mk` in `~/.cargo/bin` reports 0.13.0 but is not the tag
build: it defines `--in`, so `make audit` with it fails 10 stale-marker
checks in `44-mk-cli.md`. That failure is unrelated to this change.
`mnemonic` was built from this branch with `cargo build --bin mnemonic`
(`CARGO_TARGET_DIR=/scratch/cache/w14s1-sec-t-mt-target`).

- mr CI job `manual-mr`, as `.github/workflows/ci.yml` runs it (the
  `tests/` copy with the `mr` lines of `cli-subcommands.list`;
  `bash docs/manual/tests/lint.sh SRC_DIR=… TESTS_DIR=… MNEMONIC_BIN=true
  MD_BIN=true MS_BIN=true MK_BIN=true MR_BIN=/scratch/cache/w14s1-sec-t-target/debug/mr`):
  exit 0, `[lint] OK`, no "MR_BIN unset". Baseline at `1291015a` with the same
  mr: exit 1, the only failures `flag --grown for \`mr create\`` and
  `flag --grown for \`mr lost-or-stolen\` is not documented`.
  - markdownlint: `Summary: 0 error(s)`
  - cspell: `Issues found: 0 in 0 files`
  - lychee: `0 Errors`
  - root-shaped: `[root-shaped-test] OK: 17 cases`
- toolkit `manual.yml`, step "Audit manual": `make audit MNEMONIC_BIN=<built>
  MD_BIN=md MS_BIN=ms MK_BIN=mk FIXTURES_DIR=…` exits 0 and prints:
  - `[lint] OK`
  - `[verify-examples] OK (62 transcripts pass)`
  - `OK anchor-check: 9 danglers in current run match baseline (no new, no shrunk)`
- `ci/doc-flag-lint.test.sh` (the mutation test, with the pinned CLIs):
  `15 passed, 0 failed`.
- `ci/doc-gate-guard.test.sh`: `158 passed, 0 failed`.
- `make pdf MERMAID_FILTER=skip`: exit 0, `build/m-format-manual.pdf` 1.8M.
  `make html MERMAID_FILTER=skip`: exit 0, `build/m-format-manual.html` 1.8M.
  `build/` is not tracked; `git status` is clean after the commit.

## The edits, in the order to apply

Each pair is applied in this order. When it is applied, `old` occurs exactly
once in its file, and is replaced by `new`. Paths are relative to the toolkit
repository root. Apply them with:

~~~~text
import os, sys
for k, (f, old, new) in enumerate(EDITS, 1):
    s = open(f, encoding='utf-8').read()
    assert s.count(old) == 1, (k, f)
    open(f, 'w', encoding='utf-8').write(s.replace(old, new))
~~~~

The same pairs as Python data are in
`/scratch/cache/w14s1-sec-t-gate/bin/edits.py`, which is applied by
`/scratch/cache/w14s1-sec-t-gate/bin/apply.py <toolkit root> <edits.py>`.
The page check is `/scratch/cache/w14s1-sec-t-gate/bin/pagecheck.py <mr> <chapter>`.

### Edit 1 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
3. **Print the children's words.** `mr child --network NET`, the root's
   words typed at its prompt, then the same passphrase. Check that the
~~~~

new:

~~~~text
3. **Print the children's words.** `mr child --network NET --letters
   LETTERS`, LETTERS as at step 2, the root's words typed at its prompt,
   then the same passphrase. Check that the
~~~~

(old and new each end with a newline)

### Edit 2 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
7. **Check the plate.** `mr child --check --network NET MR1_CARD`,
   MR1_CARD the card's strings from `report.txt`, the plate's ms1 string
~~~~

new:

~~~~text
7. **Check the plate.** `mr child --check --network NET --letters LETTERS
   MR1_CARD`, MR1_CARD the card's strings from `report.txt` and LETTERS
   the `--letters` of the root's T8 line there, the plate's ms1 string
~~~~

(old and new each end with a newline)

### Edit 3 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
   and run the root check (`mr child --check`) on each just after engraving it, once per root plate; it
   prints "this root makes letters …", which must be the letters the
~~~~

new:

~~~~text
   and run the root check (`mr child --check`) on each just after engraving it, with that root's LETTERS (its own T8 line); it
   must exit 0, and it prints "this root makes letters …", which must be the letters the
~~~~

(old and new each end with a newline)

### Edit 4 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
      `mr child --network NET`, load its words, export again, and run
      `create` again.
~~~~

new:

~~~~text
      `mr child --network NET --letters LETTERS` (LETTERS as in "The first
      sitting" step 3), load its words, export again, and run `create`
      again.
~~~~

(old and new each end with a newline)

### Edit 5 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
   no heir's words are printed (the chain still walks the whole mask). It
~~~~

new:

~~~~text
   no heir's words are printed (`mr child` prints the words of `--letters` alone). It
~~~~

(old and new each end with a newline)

### Edit 6 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
   each plate in turn. To see which letters a plate makes, run `mr child
   --check --network NET MR1_CARD` with it: it prints "this root makes
   letters …" and no words. A plate whose letters are not the ones your
~~~~

new:

~~~~text
   each plate in turn. To tell the plates apart, run `mr child --check
   --network NET --letters LETTERS MR1_CARD` with each, LETTERS the
   `--letters` your notes' rehearsal line gives for the root you want:
   that root's plate exits 0 and prints "this root makes letters …" and
   no words; another root's plate exits 2. A plate whose letters are not the ones your
~~~~

(old and new each end with a newline)

### Edit 7 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`);
give `create` `--root-letters` with your root letters on each.
Root-made seeds are then ordinary seeds, given by their words (steps 1
to 2) or by their keys; wipe as step 5 once the words are used.
~~~~

new:

~~~~text
procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`);
give `create` on each the flags of the line "later cards …" in the kit
notes of this set's newest card, as printed (`--root-letters …` and
`--grown none`). Root-made seeds are then ordinary seeds, given by their
words (steps 1 to 2) or by their keys; wipe as step 5 once the words are
used.
~~~~

(old and new each end with a newline)

### Edit 8 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
1. On the offline computer, in the history-off shell: `mr child --check
   --network NET MR1_CARD`, typing root N's plate (its ms1 string) at its
   prompt and its passphrase from memory (none if it has none).
~~~~

new:

~~~~text
1. On the offline computer, in the history-off shell: `mr child --check
   --network NET --letters LETTERS MR1_CARD`, LETTERS the `--letters` your
   kit notes' rehearsal line gives for root N, typing root N's plate (its
   ms1 string) at its prompt and its passphrase from memory (none if it
   has none).
~~~~

(old and new each end with a newline)

### Edit 9 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
| `--root-letters <L,…>` | The letters your set's roots made, as every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill |
~~~~

new:

~~~~text
| `--root-letters <[N:]L,…>` | The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill |
| `--grown <none>` | The seeds of this set grown from another seat's seed, as the line "later cards …" in the kit notes of this set's newest card prints them: `none` |
~~~~

(old and new each end with a newline)

### Edit 10 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
| `--no-fingerprints` | Leave out the Fingerprints TLV |
| `--horizon <years>` | The heir's default scan horizon in years (11 … 31; 10 is the default, written by omitting the field) |
~~~~

new:

~~~~text
| `--no-fingerprints` | Leave out the Fingerprints TLV |
| `--horizon <years>` | The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field) |
~~~~

(old and new each end with a newline)

### Edit 11 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
seeds: root-made seeds stay ordinary seeds given by their words or keys, every later card of
the set takes `--root-letters`, and a new root joins the set only on a successor that
~~~~

new:

~~~~text
seeds: root-made seeds stay ordinary seeds given by their words or keys, every later card of
the set takes the flags of the later-card line (`--root-letters …`, one value per root, and
`--grown none`), and a new root joins the set only on a successor that
~~~~

(old and new each end with a newline)

### Edit 12 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
for a wallet whose seeds share a letter) |
| `--horizon <years>` | The heir's default scan horizon in years (11 … 31; 10 is the default, written by omitting the field) |
~~~~

new:

~~~~text
for a wallet whose seeds share a letter) |
| `--horizon <years>` | The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field) |
~~~~

(old and new each end with a newline)

### Edit 13 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
letter outside the mask is a usage error), prints ``this root makes letters <list>``, and
derives the whole chain for the network's coin.
~~~~

new:

~~~~text
letter outside the mask is a usage error), prints ``this root makes letters <list>``, and
derives each letter's child by walk 2b for the network's coin: every letter's search starts at
the base index, so `--letters D` gives the same D as a run over every mask letter.
~~~~

(old and new each end with a newline)

### Edit 14 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
**`--root-letters`**: the letters the set's roots made, as every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, or the journal's setup page.
Its grammar is `create`'s (letters B … P, comma-separated, either case; any other value is
the argument parser's refusal, usage, exit 2). A cold seat is root-made when its letter on
~~~~

new:

~~~~text
**`--root-letters`** (repeatable, one value per root): the letters the set's roots made, as the line "later cards …" in the kit notes of this set's newest card prints them (one value per root, or the bare list when the set has one root), or the journal's setup page.
Its values, the parser's refusals and the four refusals of the values read together are
`create`'s (usage, exit 2); wherever this verb reads `--root-letters` it reads the union of
the values, so naming `root` still marks every root's letters. A cold seat is root-made when its letter on
~~~~

(old and new each end with a newline)

### Edit 15 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
`--destroyed` (AT34); given without `root`, it still marks seats root-made.
~~~~

new:

~~~~text
`--destroyed` (AT34); given without `root`, it still marks seats root-made.

**`--grown none`**: taken, and it changes nothing, so the later-card line's flags are given
whole; any other value is the argument parser's refusal, and a repeat the usage refusal
`create` prints.
~~~~

(old and new each end with a newline)

### Edit 16 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
`--height` or `--time`, a `--held` or `--destroyed` with no value, an invalid
`--root-letters` value, a `--sibling` value that is no mr1 string.
~~~~

new:

~~~~text
`--height` or `--time`, a `--held` or `--destroyed` with no value, an invalid
`--root-letters` or `--grown` value, a `--sibling` value that is no mr1 string. Then, before
step 2, the four refusals of the `--root-letters` values read together and the repeated
`--grown none` refusal, as `create` prints them (usage, exit 2).
~~~~

(old and new each end with a newline)

### Edit 17 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
`root` needs `--root-letters`: copy the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made
~~~~

new:

~~~~text
`root` needs `--root-letters`: give the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made
~~~~

(old and new each end with a newline)

### Edit 18 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
; copy the letters again from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if <L> is in them, give every card of this set with `--card`, retired cards included
~~~~

new:

~~~~text
; copy the values again (the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if <L> is in them, give every card of this set with `--card`, retired cards included
~~~~

(old and new each end with a newline)

### Edit 19 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
; if a root made <L>, its root plate still carries it: run this again adding `--root-letters` with the letters from every line "root … made letters …" in the kit notes of this set's cards
~~~~

new:

~~~~text
; if a root made <L>, its root plate still carries it: run this again adding the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed
~~~~

(old and new each end with a newline)

### Edit 20 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
if a root made any seed of this set, add `--root-letters` with the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) after `--no-other-addenda` or the last `--card`: `create` then prints the root's move check, which runs before the card is engraved
~~~~

new:

~~~~text
if a root made any seed of this set, add the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved
~~~~

(old and new each end with a newline)

### Edit 21 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
off main; `--root-letters <list>` when the run was given `--root-letters`; on a room
~~~~

new:

~~~~text
off main; one `--root-letters <value>` per value when the run was given `--root-letters` (the
bare list, or the `<n>:` values in ascending \<n\>, each in capitals, ascending); on a room
~~~~

(old and new each end with a newline)

### Edit 22 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
seat's letter, each seat of \<R\>'s new letter, `hot` at `@<h>`; \<rl\> the run's
`--root-letters` list), followed, when `@<p>` is in \<list\>, by the second text:
~~~~

new:

~~~~text
seat's letter, each seat of \<R\>'s new letter, `hot` at `@<h>`), followed, when `@<p>` is in
\<list\>, by the second text:
~~~~

(old and new each end with a newline)

### Edit 23 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
added after `--root-letters <rl>` (and after `--room 16` when the command has it)
~~~~

new:

~~~~text
added after the command's last `--root-letters` value (and after `--room 16` when the command has it)
~~~~

(old and new end without a newline: an in-line replacement)

### Edit 24 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
| `--root-letters <L,…>` | The letters this set's roots made, as every line "root … made letters …" in the kit notes of this set's cards gives them (letters B to P, comma-separated); needed when `root` is named |
~~~~

new:

~~~~text
| `--root-letters <[N:]L,…>` | The letters this set's roots made: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated); needed when `root` is named |
| `--grown <none>` | The seeds of this set grown from another seat's seed, as the line "later cards …" in the kit notes of this set's newest card prints them: `none` |
~~~~

(old and new each end with a newline)

### Edit 25 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
person in a role and, if a root made any seed of this set,
`--root-letters` with the letters from every line "root … made
letters …" in the kit notes of this set's cards (the first card's,
and each successor's made with `--root -`): `create` then prints the root's
move check, which runs before the card is engraved. 4. Follow the order of an addition that `create`
~~~~

new:

~~~~text
person in a role and, if a root made any seed of this set, the flags
of the line "later cards …" in the kit notes of this set's newest
card, as printed (`--root-letters …` and `--grown none`): `create`
then prints each root's move check, which runs before the card is
engraved. 4. Follow the order of an addition that `create`
~~~~

(old and new each end with a newline)

### Edit 26 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
several at once are allowed. If a root made any seed of this set, give
`--root-letters` with the letters from every line "root … made
letters …" in the kit notes of this set's cards (the first card's,
and each successor's made with `--root -`): `create` then prints the root's move check, which
runs before the card is engraved. A new root may back the new seeds
~~~~

new:

~~~~text
several at once are allowed. If a root made any seed of this set, give
the flags of the line "later cards …" in the kit notes of this set's
newest card, as printed (`--root-letters …` and `--grown none`):
`create` then prints each root's move check, which runs before the
card is engraved. A new root may back the new seeds
~~~~

(old and new each end with a newline)

### Edit 27 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
always add `--root-letters` with the letters from every such line in
the kit notes of this set's cards (the first card's, and each
successor's made with `--root -`), or from the journal's setup page.
~~~~

new:

~~~~text
always add the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, or copy them from the
journal's setup page.
~~~~

(old and new each end with a newline)

### Edit 28 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
OTHER_CARD --held SEATS --network NET --height H --time T`, LETTERS from
every line "root … made letters …" in the kit notes of this set's
cards (the first card's, and each successor's made with `--root -`),
~~~~

new:

~~~~text
OTHER_CARD --held SEATS --network NET --height H --time T`, `--root-letters
LETTERS` being the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one
`--root-letters` per root),
~~~~

(old and new each end with a newline)

### Edit 29 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
--card OTHER_CARD --held SEATS --network NET --height H --time T`, and
act now, not when convenient: each seed the root made is now on one
~~~~

new:

~~~~text
--card OTHER_CARD --held SEATS --network NET --height H --time T`
(`--root-letters LETTERS` being the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed), and act now, not when convenient: each seed the root made is now on one
~~~~

(old and new each end with a newline)

### Edit 30 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
shows its words: yes or no"; and, for a set made with a root, once:
"root made letters LIST", copied from every line "root … made letters
…" in the kit notes of this set's cards.
~~~~

new:

~~~~text
shows its words: yes or no"; and, for a set made with a root:
"later-card flags FLAGS", FLAGS the flags of the line "later cards
…" in the kit notes of this set's newest card, copied as printed
(`--root-letters …` and `--grown none`); write it again after a
successor made with `--root -`.
~~~~

(old and new each end with a newline)

### Edit 31 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
`--root -` is that root's first card. Every later card of a set made with `--root` takes
`--root-letters` with the letters from every line "root … made letters …" in the kit notes
of the set's cards: `create` then prints the root's move check (AT28). `--seat-map` is taken
~~~~

new:

~~~~text
`--root -` is that root's first card. Every later card of a set made with `--root` takes the
flags of the line "later cards …" in the kit notes of the set's newest card, as printed
(`--root-letters …`, one value per root, and `--grown none`): `create` then prints each root's
move check (AT28). `--seat-map` is taken
~~~~

(old and new each end with a newline)

### Edit 32 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
**`--root-letters`**: without it, a `--supersedes` run given `--root -` is refused (usage,
exit 2); a letter that fills no seat of the cards given is refused (AT87c, exit 1); a
`--supersedes` run given `--root -` prints the letters back (AT26b, stdout, before any
prompt):
~~~~

new:

~~~~text
**`--root-letters`** (repeatable: the bare list `<L>,<L>…` for a set with one root, or one
`<n>:<L>,<L>…` per root, \<n\> the root's number in the kit notes; the rules below read the
union of the values): without it, a `--supersedes` run given `--root -` is refused (usage,
exit 2); a letter that fills no seat of the cards given is refused (AT87c, exit 1); a
`--supersedes` run given `--root -` prints the values back (AT26b, stdout, before any
prompt; \<values\> the run's values as the successor command prints them, joined by
" --root-letters "):
~~~~

(old and new each end with a newline)

### Edit 33 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill
~~~~

new:

~~~~text
`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill
~~~~

(old and new each end with a newline)

### Edit 34 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
Copy the letters again from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if <L> is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out
~~~~

new:

~~~~text
Copy the values again: the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If <L> is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave <L> out
~~~~

(old and new each end with a newline)

### Edit 35 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
`--root-letters <list>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If any line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in <list>, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card
~~~~

new:

~~~~text
`--root-letters <values>`: root-made seats <seats>; every other seat is an ordinary seed to this run. If the line "later cards …" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card
~~~~

(old and new each end with a newline)

### Edit 36 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
--seat-map <map>`), with `--root-letters <list>` after `--network <net>` when the run was
given `--root-letters`:
~~~~

new:

~~~~text
--seat-map <map>`), with one `--root-letters <value>` per value of the run after `--network <net>`
when the run was given `--root-letters`:
~~~~

(old and new each end with a newline)

### Edit 37 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
run this command again with `--root-letters <L>,<L>…`, the letters from every line "root … made letters …" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command
~~~~

new:

~~~~text
run this command again with the `--root-letters` values of the line "later cards …" in the kit notes of this set's newest card, as printed, and it prints that successor's command
~~~~

(old and new each end with a newline)

### Edit 38 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
when `--root-letters` is given and the card keeps a root-made seat other than `@<h>`; with one letter, "any of
letters \<L\>" reads "letter \<L\>"):

```text
before you engrave this card or deposit anything: with each root plate of this set that made any of letters <kept root letters> out in turn (the lines "root … made letters …" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network <net> <new card strings> <chain cards>` once per such plate, typing that plate at its prompt; each run must pass.
~~~~

new:

~~~~text
when `--root-letters` is given and the card keeps a root-made seat other than `@<h>`;
\<root commands\> one per root named, ascending \<n\>, joined by "; ", each ``with root <n>'s
plate, `mr child --check --network <net> --letters <root n's letters> <new card strings> <chain cards>` ``,
\<root n's letters\> the letters of root \<n\>'s `--root-letters` value (the bare list is root
1's) that a seat of the new card has, comma-separated; a root with none is not named):

```text
before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: <root commands>; each run must pass.
~~~~

(old and new end without a newline: an in-line replacement)

### Edit 39 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
successor without `--root -` given `--root-letters`, whose card keeps a root-made seat other than `@<h>`):

```text
rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing in turn each root plate of this set that made any of letters <kept root letters> (the lines "root … made letters …" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints "letter <L>: replaced on this card". If a run fails
~~~~

new:

~~~~text
successor without `--root -` given `--root-letters`, whose card keeps a root-made seat other than `@<h>`;
\<root commands\> one per root the move check names, as there, each ending in `MR1_CARD` in place
of \<new card strings\> \<chain cards\>):

```text
rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): <root commands>; each run must exit 0 (it prints no words). If a run fails
~~~~

(old and new end without a newline: an in-line replacement)

### Edit 40 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
**T3, the chain** (a chain that cannot find a mask letter in its window):

> root \<n\>'s chain passes index \<b + 4095\> without letter \<L\>
~~~~

new:

~~~~text
**T3g, the grown window** (walk 2b cannot find a mask letter's child in its window):

> root \<n\>'s grown window passes index \<b + 4095\> without letter \<L\>
~~~~

(old and new each end with a newline)

### Edit 41 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
> `mr` never generates a seed: on the offline computer, `mr child --network <net>`, root \<n\> typed
~~~~

new:

~~~~text
> `mr` never generates a seed: on the offline computer, `mr child --network <net> --letters <L>`, root \<n\> typed
~~~~

(old and new end without a newline: an in-line replacement)

### Edit 42 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
**The T8 line** (the first card's kit notes; the sitting's report):

> on the offline computer, with root \<n\> read from its plate, run `mr child --check --network <net> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat
~~~~

new:

~~~~text
**The T8 line** (the first card's kit notes; the sitting's report; \<letters\> every letter root \<n\> makes, its mask's letters, which are its seats' letters on this card, in capitals, ascending, comma-separated, as `mr child --letters` takes them):

> on the offline computer, with root \<n\> read from its plate, run `mr child --check --network <net> --letters <letters> MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat
~~~~

(old and new end without a newline: an in-line replacement)

### Edit 43 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
**The root rehearsal line** (the first card's kit notes):

> rehearse yearly, on the offline computer: `mr child --check --network <net> MR1_CARD`, typing root
~~~~

new:

~~~~text
**The root rehearsal line** (the first card's kit notes; \<letters\> as the T8 line's):

> rehearse yearly, on the offline computer: `mr child --check --network <net> --letters <letters> MR1_CARD`, typing root
~~~~

(old and new end without a newline: an in-line replacement)

### Edit 44 — `docs/manual/src/40-cli-reference/45-mr.md`

old:

~~~~text
**The later-card line** (the creator's kit notes; \<list\> every mask letter of every root of the run, ascending, comma-separated):

> later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see "Restoring from the root plate" in `mr --help`) or their keys; give `create` `--root-letters <list>` on every later card of this set
~~~~

new:

~~~~text
**The later-card line** (once in the creator's kit notes of every card of a set made with a root: in a `--root` run, before AT31; in an `--addendum-to` or `--supersedes` run without `--root -` given `--root-letters`, right after the block table; \<N\> the number of roots, \<root|roots\> "root" when \<N\> is 1, else "roots"; \<root values\> `--root-letters <list>` with one root, else one `--root-letters <n>:<list>` per root, ascending \<n\>, joined by spaces; each \<list\> that root's letters in capitals, ascending, comma-separated: in a `--root` run its mask letters, else the run's value for it):

> later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see "Restoring from the root plate" in `mr --help`) or their keys; this set has \<N\> \<root|roots\>: give `create` on every later card of this set these flags, as printed: `<root values> --grown none`, and `mr lost-or-stolen` on this set the same flags
~~~~

(old and new each end with a newline)

### Edit 45 — `ci/doc-flag-lint.test.sh`

old:

~~~~text
   --check --network NET MR1_CARD` with it: it prints "this root makes
~~~~

new:

~~~~text
   --network NET --letters LETTERS MR1_CARD` with each, LETTERS the
~~~~

(old and new each end with a newline)

