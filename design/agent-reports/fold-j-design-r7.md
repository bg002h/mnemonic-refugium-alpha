# Fold J design note: pre-spec review r7 (scoped to the r6 fold, the composition rule)

**Counts: 0 Critical / 4 Important / 2 Minor / 2 Nit.**

Artifact: `design/DESIGN_fold_J.md`, branch `spec/fold-j`, head `867a20c0`.
Diff reviewed: `git diff 24fa3143 75038351 -- design/DESIGN_fold_J.md
design/FOLLOWUPS.md` (fold `83fb0c5c`, FOLLOWUPS `75038351`). Inputs:
`fold-j-design-r6.md`, `fold-j-r6-consensus-c-text.md` (= C),
`fold-j-r6-consensus-c-errata.md` (E1-E11), `fold-j-design-r6-fold.md`.
Line numbers are at `867a20c0`: §2.1 rule 404-557 (Inputs 416-449, part 3
474-480, "…" 510-520, H-K source 523-527), §4.5 thief's keys 1488-1494,
AT21 1792, AT47 1818, AT80 1851.

## Machine checks run for this review

- **Transcription, mechanical.** C §5.1's block with E4, E5 and E6 applied
  (each find matched once) is present in the design after whitespace
  normalisation. AT47's cell, less the lead-in "Printed in this order, each
  part when its condition holds: ", equals C §5.2's AT47 text with E3
  applied. AT80's cell equals C §5.2's AT80 text. AT18, AT21 (with E8),
  AT43, AT81 (E7) and AT83 were read against C §5.2 and match. §5.3 (b)
  to (j) are each present once, and (a) with E1 by reading (lines
  1728-1735). None of the 7 dead-text probes is still in the file.
- **The author's three notes.** (1) AT21: the replacement's leading quote
  mark would have opened a second quote inside the row's open quote, so
  dropping it is the only well-formed paste. (2) AT83: the replacement
  closes the row's quote itself ("Add `--replace @<h>` and " followed
  by …), so the row's old closing quote after `--hot-parent-fp` would have
  dangled, and dropping it is right. (3) AT47: C §5.2 frames the cell with
  that same lead-in, so carrying it into the cell keeps the parts' order
  and conditions normative. All three are faithful.
- **FU slugs.** `mr-fold-j-successor-role` (J1) and
  `mr-fold-j-successor-root-seat-map` (J2) carry C §5.6 lines 1 and 2
  verbatim in substance. M-4 is folded in AT84 per the owner's ruling, so
  the r6 FU entry rightly holds only M-1, M-2, N-1 and N-2.
- **Flags.** `cargo build --locked`: Finished, `mr 0.1.0-dev (867a20c0)`.
  The fold's added lines name 26 flags. Present in `mr create --help`:
  `--first-hot-child --height --help --hot-child --hot-key --hot-parent-fp
  --hot-parent-passphrase --hot-record --keys --retire-child --role --room
  --root --seat-map --seeds --shapes --sibling --time --word1`. Absent:
  `--addendum-to --card --destroyed --replace --root-first-card
  --root-letters --supersedes`, as expected. `mr lost-or-stolen` exits 2.
- **What `create` requires today**, read from the code, since the rule's
  "…" bullet claims to list exactly what the command lacks. The sibling
  answer is mandatory (`crates/mr-cli/src/create.rs:1908-1911`: "the
  sibling question is mandatory: pass every existing mr1 or md1 card of
  yours on these origin paths with --sibling CARD, or attest there is none
  with --no-other-cards-on-these-paths"). A template needs a slot table
  (`create.rs:843-845`: "--slots FILE … or --preset none|classic; there is
  no default"). Every seat needs a key (`create.rs:1207`). `--network`
  defaults to main (`mr create --help`). Every seat's key path, the hot
  seat's included, is taken at `card::convention_path(i, round, network)`
  (`create.rs:1294`).
- `check_word1` (`crates/mr-codec/src/seeds.rs:1632-1660`) refuses only
  when a word disagrees with the `--seat-map` letter or a given seed's
  letter, as the rule's "Why `--word1`" bullet says.
- SPEC:17286-17293: the hot-child history premise is that each run is
  given "the newest earlier card with a child of L". `--sibling` takes "a
  hot-child history card" (`mr create --help`).

## Answer to the one question

- **r6 I-1 and r6 I-2 are closed.** In cells 12b, R1, R1b, K1 and K2 the
  rule prints one command, and that command names every seat of <R> (table
  below). Nothing in the text still prints a second command. M-4 (AT84)
  closes K1'.
- **The transcription is faithful.** Every defect below is in the approved
  text or older. None comes from the fold's transcription, except Nit N-1,
  which the fold narrowed.
- **Not every command composes correctly across the case space.**
  - The closed "…" list leaves out inputs `create` requires. The one with
    funds at stake is the H-K history card, which a printed text never
    asks for (I-1).
  - The new-root map and AT21's `@<s>` are defined from "the predecessor",
    which is wrong on a chain whose addenda added seats (I-2).
  - Two texts leave the implementer a choice (I-3).
  - One thief-key cell is pre-existing in §4.5 and reaches the rule
    through <R> (I-4).

## Case table (cards of C §5.8; R: @0 = B, @1 = C both root-made, @2 hot = child C/24/3)

C0 = `mr create --supersedes <card strings> <chain flags>`; G(i) =
`--replace @i --keys @i=KEY --word1 @i=WORD1`. WC wrong card, WB wrong
seat binding, UR unrunnable as the text says to complete it, TK thief key,
CH choice left.

| # | card, input | <R>, clause, letters | composed (parts 2-7) | WC | WB | UR | TK | CH | verdict |
|---|---|---|---|---|---|---|---|---|---|
| 12b (r5, r6) | N, `signer@0 signer@B` | {@0, @2}; H-N; @0 = D, P' = E | G(0) `--replace @2 --hot-child E:24 --first-hot-child E` … | no | no | I-1 | no | no | r6 I-1 seatless half closed |
| R1 (r6) | R, `root --root-letters B,C` | {@0, @1, @2}; H-S; skip A: D, E; P' = E | G(0) G(1) `--replace @2 --hot-child E:24 --first-hot-child E` …; root line `--seat-map D,E,hot` | no | no | I-1 | no | no | r6 I-1 seat half closed |
| R1b (r6) | S, `signer@0 signer@1` | {@0, @1, @2}; H-S; C, D; P' = D | G(0) G(1) `--replace @2 --hot-child D:24 --first-hot-child D` … | no | no | I-1 | no | no | closed |
| K1 (r6) | N, `hot signer@0` | {@0, @2}; H-K; @0 = D | G(0) `--replace @2 --hot-child B:24 --retire-child B/24/I` … | see H1 | no | I-1 | no | no | r6 I-2 closed |
| K2 (r6) | S, `hot signer@0` | {@0, @2}; H-K, B at @1 kept | as K1, source line ends `--hot-parent-fp <fp>` | no | no | I-1 | no | I-3 (b) | closed |
| K1' (r6) | K1, user drops `--replace @2` | — | AT84 now leads with "add `--replace @<h>` … (always, when the hot device was lost or stolen)" | — | — | refusal | no | no | M-4 closed |
| D1 (r6) | N, `--destroyed hot --destroyed signer@B --destroyed ms1@B` | {@2}; H-N; P' = D | `--replace @2 --hot-child D:24 --first-hot-child D` … | no | no | I-1 | no | no | r6 M-3 closed |
| 11, 11b, 14s, 18s (r5) | N, `hot`; AT18/AT81 room | as r6 | unchanged | no | no | I-1 | no | no | OK |
| U1, X5, M1, M4, N7r, G1, S3r, S3r' (consensus) | as C §6 and errata §3 | as there | as there | no | no | I-1 | no | no | OK |
| M3 (consensus) | S (root made B), AT21 (2) | {@1, @2}; H-S; C; <L+> = D; @<s> = @3 | `--room 16 --root - --root-first-card --seat-map A,C,hot,D` G(1) `--replace @2 --hot-child C:24 --first-hot-child C --shapes <file>` … | no | no | **yes**: "…" holds no `--keys @3=KEY` (I-1 (b)) | n/a | no | I-1 |
| **H1** | K1, and seed B's newest child (index 4) is on set Y's card, whose phone is live | {@0, @2}; H-K | as K1; no text asks for Y's card; the sibling refusal's no-check answer fits ("cards … on these origin paths": Y is on other paths) | **yes**: search above 3 can take B/24/4, set Y's live key (§2.1 History bullet, 369-371) | no | — | no | no | **I-1** |
| **A2** | S (root made B), an addendum added seat @3 (letter E); AT21 (2) | {@1, @2}; C; <L+> = D | "as seat @3", `--seat-map A,C,hot,D`: @3 is the addendum's seat; no letter for it ("as the predecessor shows it") | — | **yes** | yes | — | yes | **I-2** |
| **A2r** | as A2, AT47 root line | — | the root line's <map> has no letter for @3 | — | — | yes | — | yes | **I-2** |
| **V-AT21** | V, AT21 (2) (@<h> not in <seats>) | {@0}; H-R | "AT18's hot line prints before the command": before "make the new root …" or after "then run "? | — | — | — | — | **yes** | **I-3 (a)** |
| **SS** | one seed fills @0 and @3 (letter A, equal fingerprints; `--same-seed` or no quorum overlap), `signer@0` | {@0} (§4.5: "every seat named plain") | G(0) …; @3 is carried with seed A | no | no | no | **yes** | no | **I-4** (pre-existing) |
| **T1** | card without the path convention, `signer@0`, a template given | room; {@0}; H-R | "…" = "its template or `--shapes`"; the template also needs `--slots`/`--preset` | no | no | yes (one refusal) | no | no | I-1 (c) |
| **NW** | N on signet, `hot` | {@2}; H-K | no part carries `--network signet`; `create` defaults to main and takes the hot key at the main coin path (`create.rs:1294`) | yes, unless another check stops it (not established) | no | — | no | no | I-1 (d) |
| **AT18-old** | S, addendum `--shapes` not using @2 (old shapes do) | ∅; no H-R (hot line condition false) | `--room 16` …; the successor's full `--shapes` uses @2 | no | no | AT81 refusal | n/a | no | M-1 |

---

## Important

### I-1. The closed "…" list leaves out inputs `create` requires, and the H-K history card it needs is asked for nowhere, so a stolen-phone successor can take another set's live hot key

**Tags.** From the consensus text: the word "Exactly" and the list at
510-520, the §7.2 sentence at 1763-1768 that defers to it, and H-K's
source line at 523-527. Pre-existing (r3): the kept line never asked for
another set's card. Not from the fold's transcription.

**Where.** §2.1 "What "…" stands for" (510-520): "Exactly: the tip …;
`--role` …; on a room successor, each kept seat's `--keys` … and … its
template or `--shapes`; when part 5 printed, the hot child's source …;
and, for a new ordinary seed …, that seed in `--seeds`". The rule's lead
(413-414) adds that "its closing "…" stands only for what the "…" bullet
lists". §7.2 (1763-1768) narrows the general meaning, "flags the run's own
refusals name", to this list.

**What it leaves out.**
- (a) **The sibling answer.** It is mandatory on every `create`
  (`create.rs:1908-1911`), and the design exempts no successor from the
  question (only from the collision, 376-380). On H-K, the history premise
  (SPEC:17286-17293) needs the newest card with a child of <P>. §2.1's
  History bullet (368-371) says to give another set's such card as
  `--sibling`: "without it the search of a `--replace @<h>` can take an
  index that set's live device holds". No printed text says so: not
  AT47's H-K lead, not H-K's source line, not AT80.
- (b) **AT21 (2)'s new person's seat key**, `--keys @<s>=KEY`. That seat is
  neither kept nor replaced, so it is in neither part 4 nor "…". Consensus
  cell M3 composes without it, and `create` refuses "needs a key for every
  seat" (`create.rs:1207`).
- (c) **A template's slot table** (`--slots` or `--preset`, and the epoch,
  delta and anchor flags a template takes; `create.rs:843-845`). This
  applies on a room successor given a template rather than `--shapes`.
- (d) **`--network <net>` off mainnet.** `lost-or-stolen` and the AT18 and
  AT21 runs take `--network`, but no part prints it, and `create` defaults
  to main.

**Literal failing case (cell H1).**
1. Alice uses seed B (in a vault) as the hot parent of set X (child
   B/24/3) and of set Y (child B/24/4, on Y's phone).
2. X's phone is stolen. She runs `mr lost-or-stolen X_CARD hot signer@0
   --held …`. The rule composes `mr create --supersedes X_CARD
   --no-other-addenda --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace
   @2 --hot-child B:24 --retire-child B/24/I …`, with "…" exactly the tip,
   `--role` and seed B.
3. `create` refuses on the sibling question. Y's card is on other origin
   paths, so "attest there is none with --no-other-cards-on-these-paths"
   reads as true, and she gives it.
4. The run's history is X's card alone, so its floor is 3, and the search
   can take index 4. That is Y's live hot key, now also X's hot seat. Only
   §2.1's History bullet warns of this, and no user reads it. For (d): on
   signet, a `hot`-only carry-over gives no `--keys` that could draw the
   coin-type hint (`create.rs:1301-1307`), so nothing in the composed
   command stops the hot key from being derived at coin 0'.

**Fix (exact text).**

(1) §2.1 "The command", part 1 (472). Replace
"1. "`mr create --supersedes <card strings> <chain flags>`";" with:

"1. "`mr create --supersedes <card strings> <chain flags>`", then, when the
   run's network is not main, " `--network <net>`" (<net> the run's own);"

(2) §2.1 "What "…" stands for" (510-520). Replace "`--role`, typed as for
any `create`;" with:

"`--role`, typed as for any `create`; the sibling answer, as for any
`create`: `--sibling` with each card of yours on these origin paths that
the command does not already give and, under H-K, each card of another set
that holds a child of <P> (the History bullet above), or else
`--no-other-cards-on-these-paths`;"

and replace "and, where part 6 did not print, its template or `--shapes`;"
with:

"and, where part 6 did not print, its template with the table flags a
template takes (`--slots` or `--preset`, and its epoch, delta and anchor
flags), or `--shapes`; in AT21 (2), the new person's seat's `--keys
@<s>=KEY`, the new root's child at <L+> exported at seat @<s>'s path at
round 0;"

(3) §2.1 "Source lines", H-K (523-527). Append before the closing
semicolon: ", then "; give every card of another set that holds a child
of <P> as `--sibling`: the new child must sit above that set's children
too"".

AT47's H-K lead and AT80's kept and seatless-branch-1 forms then print it
through the source line, with no row edit.

### I-2. Part 3's <map> and AT21's `@<s>` are defined from "the predecessor", which is wrong on a chain whose addenda added seats

**Tags.** From the consensus text (C §5.1 part 3, written for C6). The
owner confirmed appending the new seat (`@<s>`). This finding keeps that
and fixes the definition, which counts the wrong cards.

**Where.** Part 3 (476-480): "<map> one letter per stored seat of the
successor …: a kept seat's letter as the predecessor shows it, …, <L+> at
the new person's seat @<s>, <s> the predecessor's number of seats". AT21
(1792): "with the new person's seat added in <file> as seat @<s>".

**Why it fails.** A successor "absorbs the predecessor and all its
addenda" (222). An addendum's new seats "take the next card seat numbers
after the chain's highest" (213-214), and no seat is renumbered (1003).
So on a chain whose addendum added @3:
- The successor has seats @0 to @3. The predecessor shows no letter for
  @3, so the map cannot be composed (UR, CH).
- <s> = 3 is the addendum seat's own number. AT21 tells the user to add
  the new person "as seat @3" in <file>. In the old shapes that use @3,
  that puts the new root's child at L+ in place of the addendum holder
  (WB). It is stopped, if at all, only by the refusal FU
  `mr-fold-j-successor-root-seat-map` owes to J2.

AT21 is reached exactly where this happens: a user who already added a
person by an addendum and now tries a second addition with `--root`.

**Literal failing case (cell A2).** Card S (root made B at @1), and an
addendum gave seat @3 to Dan (letter E). Bob runs `create --addendum-to S
--card ADD1 --root - …` for a new person and gets AT21. Option (2)
composes `--seat-map A,C,hot,D … --shapes <file>`, "with the new person's
seat added in <file> as seat @3". Dan's seat and the new person's are
then the same seat.

**Fix (exact text).** In part 3 (476-480), replace "a kept seat's letter
as the predecessor shows it" with "a kept seat's letter as the cards the
run was given show it (the predecessor's, or, for a seat an addendum
added, that addendum's)", and replace "<s> the predecessor's number of
seats" with "<s> one above the highest card seat number on the cards the
run was given (the predecessor and its addenda)". No row edit: AT21 and
AT47 take <map> and <s> from §2.1.

### I-3. Two texts leave the implementer a choice

**Tags.** (a) is from the consensus text. AT21's command moved behind
"make the new root with letters …, then run ", so "before the command"
stopped naming one place. (b) is pre-existing (r4, AT81). The consensus
text spread it to AT18 and to the shared H-K and H-R source lines.

**(a) Where AT21's H-R hot line goes.** AT21 (1792): "When @<h> is not in
<seats>, on a card with a hot seat, AT18's hot line prints before the
command (H-R)." Read literally, the line lands between "then run " and
`mr create …`, which garbles the text ("then run seat @2 is the hot
seat: …"). The other reading puts it before "make the new root". In both
readings, nothing says what punctuation joins it.

Fix (exact text): replace that sentence with "When @<h> is not in
<seats>, on a card with a hot seat, AT18's hot line, then ". ", prints
after "a new key export for every other holder: " and before "make the
new root" (H-R)."

**(b) `<fp>` in H-K's and H-R's source lines (526, 545).** §7.2 (1713-1714)
says "`<x>` is filled by `mr`". `mr` cannot fill <fp> on a card without
the Fingerprints TLV (`--no-fingerprints`). On a card that has the TLV,
the fingerprint it holds may not be the one SPEC:18062-18064 asks for,
which is taken "with the passphrase the child was made with". Today's
code prints the literal `<fp>` as a user placeholder
(`crates/mr-codec/src/hotrecord.rs:399`). H-S, meanwhile, prints "FP". An
implementer must choose between substituting a value and printing `<fp>`
as is.

Fix (exact text): append to §7.2's conventions after "the user fills each,
as KIT_PLATES.": " In H-K's and H-R's source lines, `<fp>` is printed as
is, for the user to fill, as `create`'s `--hot-parent-fp` refusal prints
it today (`crates/mr-codec/src/hotrecord.rs:399`)."

### I-4. A seed that fills two seats: naming one carrier replaces one seat, and the other keeps the thief's seed

**Tags.** Pre-existing (§4.5 "What it computes", review r1). It reaches
the r6 rule through <R> ("every seat AT41 lists", 416-418), and the rule
claims to keep every thief key off the successor (410-413).

**Where.** §4.5 (1488): "the thief's keys: every seat named plain, …".
`create` lets one seed fill two seats: the same-seed guardrail
(SPEC:16632-16643) refuses that only inside one quorum fragment unless
`--same-seed` is given, and decides "same seed" by fingerprint. Under the
path convention, the two seats are two keys of one seed.

**Literal failing case (cell SS).** Seed A fills @0 (shape 1) and @3
(shape 2), with equal fingerprints on the card. Carol's signer for seed A
is stolen. She runs `lost-or-stolen CARD signer@0 …`, which the ITEM table
says is right ("name one per seed it held"). The thief's keys are {@0}, so
<R> = {@0}. The command is G(0) …. @3 is carried with seed A, and the
thief spends shape 2 wherever @3 alone satisfies a path.

**Fix (exact text).** In §4.5 (1488), replace "the thief's keys: every
seat named plain, every seat `root` made," with "the thief's keys: every
seat named plain and every other seat its seed fills (equal master
fingerprints where the cards give both, else the same letter), every seat
`root` made,". In the same section's `--destroyed` bullet (1498), replace
"the seats left with no carrier" with "the seats left with no carrier,
each with every other seat its seed fills,". <R>, AT41 and AT43 follow
with no further edit.

---

## Minors (one line each, with fix text)

- **M-1** (pre-existing, r3/r4; the consensus text pins it as "exactly when"). AT18's hot line and H-R's AT18 condition test the addendum run's `--shapes`, but a room successor's shapes include the old ones. When only an old shape uses @<h>, the printed command lacks `--hot-child` and the run meets AT81. Fix: in AT18 replace "on a card with a hot seat, and `--shapes` uses @<h>" with "on a card with a hot seat that a shape of the chain or the run's `--shapes` uses", and in H-R (500-501) replace "(the template or `--shapes` uses @<h>)" with "(a shape of the chain or the run's `--shapes` uses @<h>)".
- **M-2** (pre-existing; reached through the consensus text's "its template or `--shapes`"). Parts 4 and 5 print card seat numbers, but `--word1` and `--keys` take the typed numbering (`mr create --help`: "`@j=<word>`, typed numbering"). On a room successor given a template typed in another order, they bind other seats (the path check then refuses). Fix: append to "What "…" stands for": "A room successor's template is typed in card seat order (its numbering the identity), so that the command's `@<i>` are card seats."

## Nits (one line each, with fix text)

- **N-1** (from the consensus text, C §5.3 (k), narrowed by the r6 fold `83fb0c5c`). The Status sentence (43-44) says "the consensus text's §6 cells S3, R1b, N3, K1 and K2", but C §6 holds only K1. S3 and N3 are in the round-A Opus draft, R1b and K2 in the round-A Fable draft, and S3 also in round-B Fable. Fix: "(the consensus text's §6 cell K1 and the round-A and round-B drafts' cells S3, R1b, N3 and K2 show the result)".
- **N-2** (from the consensus text). AT47's "Printed in this order" names no separator between parts (a new line, or a space). Fix: append to AT47's lead-in "each part on its own line, its quoted pieces joined as written".

---

## Fold accounting

- From the r6 fold commit `83fb0c5c` (author Opus 5.5, high, transcribing
  C and E1-E11): 0 C, 0 I, 0 M. Its share of N-1 is the narrowing of
  (k)'s citation. The three transcription notes and both FU slugs are
  correct.
- From the consensus text (written by Fable, ratified by Opus, approved by
  the owner): I-1, I-2 and I-3 (a); the spread of I-3 (b); N-1's source;
  N-2.
- Pre-existing: I-1's missing history-card instruction (r3 kept line),
  I-3 (b)'s origin (r4 AT81), I-4 (§4.5, r1), M-1 (r3/r4) and M-2.
- No r6 finding reopens. r6 I-1, I-2, M-3, M-4 and N-3 are closed. r6
  M-1, M-2, N-1 and N-2 are filed as ruled.

C / I / M / N: 0 / 4 / 2 / 2
