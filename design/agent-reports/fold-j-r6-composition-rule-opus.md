# Fold J design note: the successor-command composition rule (r6, Opus draft)

Draft for the owner ruling of 2026-10-13: replace AT47's per-case command
fragments (and the other rows that print a successor command or its hot
flags) with one composition rule stated once in §2.1. Not folded; nothing
committed. Artifact: `design/DESIGN_fold_J.md` at `24fa3143` (branch
`spec/fold-j`). Normative: `design/SPEC_refugium_mr1.md`. Inputs:
`fold-j-design-r4.md`, `-r5.md`, `-r6.md`; FOLLOWUPS
`mr-fold-j-design-r4-deferred-minors`, `-r5-deferred-minors`.

**Machine checks run for this draft.** `cargo build --locked`: finished,
`mr 0.1.0-dev (24fa3143)`. `mr create --help` lists every non-fold-J flag
the rule prints: `--room`, `--root`, `--keys`, `--word1` (`@j=<word>`),
`--seeds`, `--role`, `--shapes`, `--hot-child` (`<letter:12|24>`),
`--hot-record`, `--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp`,
`--retire-child` (`<letter/12|24/i>`), `--first-hot-child` (`<letter>`).
Absent, as expected (fold J adds them): `--supersedes`, `--replace`,
`--root-first-card`, `--addendum-to`, `--no-other-addenda`, and `--card`
(see "Not raised"). Code read: `create_letters`
(`crates/mr-codec/src/seating.rs:5349-5500`) checks a `--word1` against
the given seed that derives the same seat (`check_word1`,
`crates/mr-codec/src/seeds.rs:1632-1660`) and refuses only on
disagreement, so `--word1 @<i>=WORD1` beside that seat's seed in `--seeds`
passes. `HotParentSharedLetter` (`seating.rs:5654-5668`) fires only for a
given seed that derives no seat's key and shares a seat's letter; H-S's
<P'> derives seat @<p>'s key, and H-N's <P'> is a letter no seat takes,
so neither reaches it.

---

## The rule in one paragraph

Every printed successor command is `mr create --supersedes <card strings>
<chain flags>`, then `--room 16` for a room successor, then `--root -
--root-first-card` in the new-root form, then
`--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1` for **every** replaced
seat but the hot seat, then exactly one hot clause chosen by two facts
(is @<h> replaced? is its parent kept, replaced at a seat, or replaced
with no seat?), then `…`, which never stands for any of those flags. The
replaced set <R> is AT41's and AT43's lists joined, and each new seed gets
its own fresh letter, assigned lowest-first in seat order.

---

## 1. The §2.1 rule text (exact)

**Where.** `design/DESIGN_fold_J.md` §2.1, a new last bullet of the
**Successor** list. Insert it after the bullet that ends "The
no-room refusal leads with it (AT18)." (line 390 at `24fa3143`) and before
the blank line and "**Why O1 was needed.**" (line 392).

**Text (insert verbatim).**

```
- **The successor command** (owner 2026-10-13, after review r6). Every
  `mr create --supersedes` command a text prints (AT18, AT21's option
  (2), AT47) is the one command this rule composes, and the hot-seat
  flags a `create` refusal prints for one (AT80, AT83) are this rule's
  hot clauses; those rows give their own lead lines and point here. A
  text prints one such command, never two. The `--replace` set is what
  keeps a thief's key off the successor, and `create` cannot check it:
  no refusal names a compromised seat that is not in `--replace`. So the
  command spells out every flag below, and its closing "…" stands only
  for §7.2's "flags the run's own refusals name", never for a flag this
  rule prints.
  - **Inputs.**
    - **<R>, the replaced seats.** In `mr lost-or-stolen`: every seat
      AT41 lists and every seat AT43 lists, each once (§4.5 "What it
      computes": @<h> is among them when `hot` is named plain, when the
      hot parent is among the thief's seeds, and when a seat left with
      no carrier is the hot parent's); each seat of <R> but @<h> gets a
      new seed. In AT21 (2): <seats>, every seat root <n> made, @<h>
      included when root <n> made its parent; each gets a new root's
      child. In AT18: none.
    - **The kind.** AT47's command is a carry-over successor; AT18's and
      AT21 (2)'s are room successors.
    - **The hot entry.** On a card with a hot seat: @<h>, and, from the
      predecessor's hot entry (SPEC:17650), its parent <P>, length <len>
      and index <j>; @<p> is the seat <P> fills, when it fills one.
    - **The parent's fate.** *Replaced* when <P> fills seat @<p> and
      @<p> is in <R> with a new seed; or when <P> fills no seat and
      either <P> is among the thief's seeds (§4.5 "What it computes") or
      every carrier of seed <P> is named with `--destroyed` (AT43's test
      for a seat's seed, applied to the letter items `@<P>`, `ms1@<P>`
      and `signer@<P>`). *Kept* otherwise. In `create`, AT80 reads the
      fate from the run instead (AT80).
  - **Letters.** Each seat of <R> but @<h>, in ascending seat order,
    takes a fresh letter (§3.2): the lowest letter that no card given to
    the run names and that no earlier seat of <R> took. When the hot
    clause is H-N, <P'> is the next such letter. When it is H-S, <P'> is
    the letter seat @<p> took.
  - **The command.** Its parts, in this order, one space between parts:
    1. "`mr create --supersedes <card strings> <chain flags>`";
    2. for a room successor, "`--room 16`";
    3. in the new-root form (AT21 (2), and AT47's last line),
       "`--root - --root-first-card`";
    4. for each seat @<i> of <R> but @<h>, in ascending seat order,
       "`--replace @<i> --keys @<i>=KEY --word1 @<i>=WORD1`";
    5. the hot clause that applies, if one does:
       - **H-K**, @<h> in <R> and the parent kept: "`--replace @<h>
         --hot-child <P>:<len>`", followed, in AT47 only, by
         "RETIRE_CHILDREN";
       - **H-S**, @<h> in <R> and the parent replaced, filling seat
         @<p>: "`--replace @<h> --hot-child <P'>:<len> --first-hot-child
         <P'>`";
       - **H-N**, @<h> in <R> and the parent replaced, filling no seat:
         "`--replace @<h> --hot-child <P'>:<len> --first-hot-child
         <P'>`";
       - **H-R**, a room successor with @<h> not in <R>, exactly when
         AT18's hot line prints: "`--hot-child <P>:<len>`";
       - none otherwise: a carry-over successor carries a hot seat not
         in <R> as it carries every seat it does not replace (AT84
         refuses `--hot-child` there), and a card with no hot seat has
         no clause;
    6. in AT21 (2) only, "`--shapes <file>`";
    7. "…".
  - **Source lines.** The row's hot line prints its clause's source
    line, which says where the parent seed or the new child comes from:
    - H-K: "with seed <P> in `--seeds`, or with the new child's
      `--hot-record`, `--hot-key` and `--hot-parent-passphrase`",
      followed, when <P> fills a seat, by ", and `--hot-parent-fp
      <fp>`, <P>'s master fingerprint";
    - H-S: "with seed <P'> in `--seeds`, or with the new child's
      `--hot-record`, `--hot-key`, `--hot-parent-passphrase` and
      `--hot-parent-fp FP`, FP seed <P'>'s master fingerprint"; in the
      new-root form `create` derives seed <P'> from the new root, and
      `--seeds` need not give it;
    - H-N: "with seed <P'> in `--seeds`, listed in your creator role, or
      with the new child's `--hot-record`, `--hot-key` and
      `--hot-parent-passphrase`". It never prints `--hot-parent-fp`
      (<P'> fills no seat), and <P'> is never a root's child, in the
      new-root form too (T11m, SPEC:21817-21822: a root makes only
      letters a non-hot seat takes);
    - H-R: AT18's hot line.
  - **Why `--word1` is always printed.** A `--replace` seat whose letter
    nothing names keeps the predecessor's letter, and `create` reads it
    as a privacy replacement (above). Given a new seed's key, AT15
    refuses that on a card with fingerprints; on a card without them,
    this design names no refusal, and the new seed would sit under the
    old letter. `--word1 @<i>=WORD1` names the new letter whatever the
    seed's source. Beside that seat's seed in `--seeds`, or a new root's
    child that derives the seat's key, it agrees and passes.
```

**§7.2 convention additions (two edits, exact).**

(a) In the conventions paragraph, replace

"`<j>` the predecessor's child index; `<k>` the index of the child the
successor takes (review r4 I-2); `<L>` stays the cold fresh letter."

with

"`<j>` the predecessor's child index; `<k>` the index of the child the
successor takes (review r4 I-2); `<L>` stays the cold fresh letter. When
the hot parent fills no seat, `<P'>` is the new parent seed's letter
(§2.1 "The successor command", H-N). In a successor command, KEY is a
seat's key exported at the path AT76 gives, WORD1 that seat's new seed's
first word, FP a new parent seed's master fingerprint, and
RETIRE_CHILDREN the `--retire-child` values AT47's H-K line defines; the
user fills each, as KIT_PLATES."

(b) Replace

"A row's "…" stands for flags the run's own refusals name (the tip, a
key per seat), as in today's texts."

with

"A row's "…" stands for flags the run's own refusals name (the tip, a
key per seat), as in today's texts. In a successor command it never
stands for a flag §2.1's "The successor command" prints: a `--replace`,
a replaced seat's `--keys` or `--word1`, a hot flag, `--retire-child`,
`--root` or `--root-first-card`."

**§4.2 procedure 2, step 4 (consistency edit, exact).** Replace

"then the command (AT47; walk J-A2-J-A4; review r1
      I6); for the hot seat, AT47's hot line in their place."

with

"then the one command §2.1's "The successor command" composes (AT47;
      walk J-A2-J-A4; review r1 I6); for the hot seat, its hot line in
      place of AT76."

---

## 2. Replacement row texts (exact)

Each row keeps its id and "where" column, except as stated. Source
columns append "; r6 composition rule (owner 2026-10-13)" and "**Changed
by the r6 composition fold (2026-10-13): re-approve.**".

### AT47 (whole "exact proposed text" cell replaced)

Where column: "lost-or-stolen, runner able to make the successor, when
§2.1's <R> is not empty".

Text:

Per seat @<i> of <R> but @<h>, in seat order: "seat @<i>: " followed by
AT16's one-letter form for the letter §2.1 gives it. When the hot clause
is H-N, then: "the hot seat's new parent seed, which fills no seat: "
followed by AT16's one-letter form for <P'>, then "; list it in your
creator role". Then, when either of those printed: "load each new seed's
words on a clean signer (never one that was at the scene); `mr` never
derives a cold seat's key from words". Then AT76 per seat of <R> but
@<h>. Then, when @<h> is in <R>, its clause's hot line. H-K: "seat @<h>
is the hot seat: the successor takes the next hot child of <P>, above
index <j>, the stolen child's, " followed by H-K's source line, then ";
RETIRE_CHILDREN below is `--retire-child <P>/<len>/I` once for each other
child I your kit notes list on the stolen device's line and on the line
of each device or backup synced with it; leave it out when they list
none". H-S: "seat @<h> is the hot seat and its parent <P> (seat @<p>) is
replaced: the successor takes a first hot child of <P'>, seat @<p>'s new
seed, never another child of <P>, " followed by H-S's source line. H-N:
"seat @<h> is the hot seat and its parent <P>, which fills no seat, is
replaced: the successor takes a first hot child of the new parent seed
<P'>, never another child of <P>, " followed by H-N's source line. Then:
"then run this, KEY each seat's key exported as above and WORD1 its new
seed's first word (a seed you hold may also go in `--seeds`): " followed
by the command §2.1's "The successor command" composes, a carry-over
successor. Last, only when `root` is named plain: "Or, to give seats
<list> a new root's children instead of ordinary seeds (one new root
plate; see \"The root plate is stolen\" in `mr --help`): make the new root
with letters <letters>, and run the same command with `--root -
--root-first-card` after <chain flags>" (<list> the seats of <R> but
@<h> whose letters `--root-letters` gives; <letters> the letters §2.1
gave them, in the same order).

### AT80 (two edits)

(a) Prepend to the text cell: "The hot clause of §2.1's "The successor
command", with its source line, for the parent's fate this run gives:
kept (H-K) when @<p> is not given a new seed, replaced (H-S) when it is;
for a parent that fills no seat `create` cannot tell, and prints both
branches. "

(b) Replace the cell's last sentence

"When `--hot-child` names a fresh letter, print the replaced form without
"(seat @<p>)" and without `--hot-parent-fp`"

with

"Or, printed when the hot parent fills no seat and `--hot-child` names a
fresh letter <P'> (H-N): "`--replace @<h>`: seat @<h> is the hot seat,
and its parent <P>, which fills no seat of this card, is replaced by
<P'>, so the successor takes a first hot child of <P'>: give
`--hot-child <P'>:<len>` and `--first-hot-child <P'>`, with seed <P'> in
`--seeds`, listed in your creator role, or with the new child's
`--hot-record`, `--hot-key` and `--hot-parent-passphrase`". In every
form, <len> is the length the run's `--hot-child` gives, else the
predecessor's child length."

The three existing forms (parent kept, parent replaced, seatless) stay
byte-identical. Absorbs r5 N-4 and r6 N-3.

### AT84 (text cell replaced)

"`--hot-child`: this successor keeps seat @<h>'s hot child and its key,
as it keeps every seat not in `--replace`. If the hot device, or any
device or backup synced with it, was lost or stolen, or its parent seed
may have been taken, add `--replace @<h>` for a new child (`mr
lost-or-stolen` prints the whole command); otherwise drop `--hot-child`,
or give `--room` for a room successor, which derives the same child at a
new round"

Absorbs r6 M-4.

### AT18 (one span replaced)

Replace

"then: "Then run `mr create --supersedes <card strings> <chain flags>
--room 16 …`" (on a card with a hot seat: "`mr create --supersedes <card
strings> <chain flags> --room 16 --hot-child <P>:<len> …`")."

with

"then: "Then run " followed by the command §2.1's "The successor command"
composes (a room successor, <R> empty, with H-R exactly when the hot line
above printed)."

The printed command is byte-identical to today's (case M1). The one
change: the `--hot-child` form now prints exactly when its source line
does, rather than "on a card with a hot seat", so the command never has
a `--hot-child` without the hot line that says where its seed comes from.

### AT21 (one span replaced)

Replace

"a new key export for every other holder: `mr create --supersedes <card
strings> <chain flags> --room 16 --root - --root-first-card --replace
@<i> … --replace @<j> --hot-child <P'>:<len> --first-hot-child <P'>
--shapes <file> …`, with the new person's seat added in <file> and
filled by a child of the new root" (<P'> the new root's mask letter of
the seed that replaces its parent; the two hot flags are printed only
when the hot seat is among them; when it is not, on a card with a hot
seat, AT18's hot line prints before the command and the command carries
`--hot-child <P>:<len>` in their place)"

with

"a new key export for every other holder: make the new root with letters
<letters>, and one more letter that no card of this set names for the
new person's seat, then run " followed by the command §2.1's "The
successor command" composes (a room successor in its new-root form, <R>
= <seats>), then ", with the new person's seat added in <file> and
filled by a child of the new root" (<letters> the letters §2.1 gives
<seats> but @<h>, in seat order; when @<h> is not in <seats>, on a card
with a hot seat, AT18's hot line prints before the command)"

See decision D-8.

### AT83, AT81, AT82, AT85: unchanged

- AT83's printed flags and source are H-S's (`--hot-child <P'>:<len>
  --first-hot-child <P'>`, seed <P'> in `--seeds` or the four record
  flags), checked word by word. Only its source column gains "; = H-S of
  §2.1's successor command".
- AT81's flags are H-R's, and its source is AT18's hot line.
- AT82 prints one flag correction, and AT85 prints one remedy flag
  (`--replace @<h>`); neither prints a command.

---

## 3. Case table

**Cards.** S, a seat parent: @0 = A, @1 = B (the hot parent), @2 hot =
child B/24/3 (letter K). Lowest free letters: C, then D. N, a seatless
parent: @0 = A, @1 = C, @2 hot = child B/24/3 (letter K), and B fills no
seat. Lowest free letters: D, then E. Root variants: on S, a root made A
and B; on N, a root made A only.

**Abbreviations.** C0 = `mr create --supersedes <card strings> <chain
flags>`. G(i) = `--replace @i --keys @i=KEY --word1 @i=WORD1`. RC =
RETIRE_CHILDREN. "…" as §7.2.

**Lost = stolen.** The rule's inputs do not tell lost from stolen
(§4.1: every plain item is urged as stolen), so every plain-item row
covers both. AT42 adds the "certain no one has it" branch beside the
same command.

**Columns.** WC = wrong card; WB = wrong seat binding; Run = runs as
printed against `cargo build --locked`, `mr create --help` and the
design's refusals (fold-J flags taken as present); Thief = a holder of
what was named keeps or derives a successor key.

### A. Seat parent (card S), carry-over successor from `lost-or-stolen`

| # | from | input | <R> | fate | clause | composed command | WC | WB | Run | Thief |
|---|---|---|---|---|---|---|---|---|---|---|
| S1 | r4-1; r5 1-7 (phone) | `hot` | @2 | kept | H-K | C0 `--replace @2 --hot-child B:24` RC … | no | no | yes: AT82 form 1 passes (B kept at @1); source seed B or records + `--hot-parent-fp <fp>` | no: child 3 retired by the `--supersedes` card, RC retires the device line, search above 3 |
| S2 | r4-4, r4-5; r5 1-7 (parent) | `signer@1` (or `ms1@1`, `@1`; ± `hot`) | @1, @2 | replaced | H-S, P' = C | C0 G(1) `--replace @2 --hot-child C:24 --first-hot-child C` … | no | no | yes: AT83 silent (@2 replaced); AT82 form 2 passes; `--word1 @1` agrees with seed C in `--seeds` | no |
| S2r | record form of S2 | as S2, no seed C given | @1, @2 | replaced | H-S | as S2; source `--hot-record`, `--hot-key`, `--hot-parent-passphrase`, `--hot-parent-fp FP` | no: `--word1 @1` gives @1's letter C, which nothing else would | no | yes | no |
| S3 | r4-6; **r6 R1** | `root --root-letters A,B` | @0, @1, @2 | replaced | H-S, P' = D | C0 G(0) G(1) `--replace @2 --hot-child D:24 --first-hot-child D` … | no | no | yes | **no**: @0 is replaced (r6 I-1 seat half closed) |
| S3r | r4-7 | as S3, new-root line | @0, @1, @2 | replaced | H-S | C0 `--root - --root-first-card` G(0) G(1) `--replace @2 --hot-child D:24 --first-hot-child D` …; new root made with letters C, D | no | no | yes: §3.3 allows (every root-made seat, @2 counted, O22); T11m: C and D each taken by a non-hot seat; seed D derived | no |
| S4 | **r6 R1b** | `signer@0 signer@1` | @0, @1, @2 | replaced | H-S, P' = D | as S3 (no root line: `root` not named) | no | no | yes | **no** |
| S5 | r4-8 | `signer@0` | @0 | n/a (@2 not in <R>) | none | C0 G(0) … | no | no | yes: AT84 silent (no `--hot-child`) | no: @2's parent B and the phone are safe |
| S5w | seed via `--word1` only | `signer@0`, heir holds @0's words | @0 | n/a | none | as S5; the heir gives KEY and WORD1 | no | no | yes | no |
| S6 | **r6 K2** | `hot signer@0` | @0, @2 | kept | H-K | C0 G(0) `--replace @2 --hot-child B:24` RC … | no | no | yes | **no**: @0 replaced, @2 a new child (r6 I-2 closed) |
| S7 | r4-21; r5 21 | `--destroyed signer@1 --destroyed ms1@1` | @1, @2 (AT43, r4 M-4) | replaced | H-S, P' = C | C0 G(1) `--replace @2 --hot-child C:24 --first-hot-child C` … | no: never asks for the destroyed B (r5 M-1 absorbed) | no | yes | n/a |
| S8 | forgotten root passphrase | `--destroyed root --root-letters A,B` | none (signers presumed, AT50) | — | — | no command; AT47 does not print (<R> empty) | — | — | — | n/a; matches O15's route (a) first, AT65 |
| S9 | forgotten passphrase + dead signer | `--destroyed root --destroyed signer@1 --root-letters A,B` | @1, @2 | replaced | H-S, P' = C | C0 G(1) `--replace @2 --hot-child C:24 --first-hot-child C` …; no root line (`root` not plain) | no | no | yes: no `--root`, so AT22 is silent | n/a |
| S10 | lost, urge declined | `ms1@0` | @0 | n/a | none | as S5; AT42 adds "engrave a new ms1 plate …" | no | no | yes | no |
| S11 | privacy items | `card`, `mk1@1` | none | — | — | no command (§4.2 procedure 4 is optional, user-made) | — | — | — | n/a |

### B. Seatless parent (card N), carry-over successor from `lost-or-stolen`

| # | from | input | <R> | fate | clause | composed command | WC | WB | Run | Thief |
|---|---|---|---|---|---|---|---|---|---|---|
| N1 | r4-11; r5 11; r6 11 | `hot` | @2 | kept | H-K | C0 `--replace @2 --hot-child B:24` RC … | no | no | yes: AT15 exempts <P> = B (r5 I-1) | no |
| N1r | r5 11b; r6 11b | `hot`, record form | @2 | kept | H-K | as N1; source records, no `--hot-parent-fp` | no | no | yes | no |
| N2 | r4-12; r5 12; r6 12 | `signer@B` | @2 | replaced | H-N, P' = D | C0 `--replace @2 --hot-child D:24 --first-hot-child D` … | no | no | yes: D fresh, AT15 silent; creator role lists D | no |
| N3 | r5 12b; **r6 12b** | `signer@0 signer@B` | @0, @2 | replaced | H-N; @0 = D, P' = E | C0 G(0) `--replace @2 --hot-child E:24 --first-hot-child E` … | no: D ≠ E by the letters step (r5 I-2 step 5) | no | yes | **no**: one command naming @0 and @2 (r6 I-1 seatless half closed) |
| N4 | **r6 K1** | `hot signer@0` | @0, @2 | kept | H-K | C0 G(0) `--replace @2 --hot-child B:24` RC … | no | no | yes | **no** (r6 I-2 closed) |
| N4' | r6 K1' | user drops `--replace @2` from N4's command, keeps `--hot-child` | — | — | — | not composed; AT84 now leads with "add `--replace @<h>`" | — | — | refusal | no, if she follows AT84's first branch (r6 M-4 absorbed) |
| N5 | **r6 D1** | `hot --destroyed signer@B --destroyed ms1@B` | @2 | replaced (every carrier of B destroyed) | H-N, P' = D | C0 `--replace @2 --hot-child D:24 --first-hot-child D` … | no: never asks for the destroyed B (r6 M-3 absorbed) | no | yes | no |
| N5b | — | `hot --destroyed signer@B` (B's plate survives) | @2 | kept | H-K | as N1; seed B from its plate | no | no | yes | no |
| N6 | — | `--destroyed signer@B --destroyed ms1@B`, no `hot` | none (AT43 adds @h only for a seat parent) | replaced | none | no command | — | — | — | n/a; **open question O-1** |
| N7 | r5 12d | `root --root-letters A,B` (B mistyped; the root made A) | @0, @2 | replaced (B in `--root-letters`) | H-N; @0 = D, P' = E | C0 G(0) `--replace @2 --hot-child E:24 --first-hot-child E` … | no | no | yes | no |
| N7r | r5 12d, root line | as N7 | @0, @2 | replaced | H-N | C0 `--root - --root-first-card` G(0) `--replace @2 --hot-child E:24 --first-hot-child E` …; root letters D only | no: E stays an ordinary seed in `--seeds` (r5 M-5 absorbed) | no | yes: T11m mask {D}, taken by @0; E is outside the mask | no |
| N8 | r4-13; r5 13 | parent compromised, hot kept | — | — | — | unreachable: §4.5 adds @2 whenever B is among the thief's seeds; see N2 | — | — | — | — |

### C. Room successors printed by `create` refusals

| # | from | text | <R> | clause | composed command | WC | WB | Run | Thief |
|---|---|---|---|---|---|---|---|---|---|
| M1 | r4-14 | AT18, card S | none | H-R | C0 `--room 16 --hot-child B:24` … (byte-identical to today's AT18) | no | no | yes | n/a |
| M2 | r5 14s, r6 14s | AT18, card N | none | H-R | C0 `--room 16 --hot-child B:24` … | no | no | yes: AT15 exempts B; AT82's third form passes | n/a |
| M3 | r4-17 | AT21 (2), card S root-made A, B | @0, @1, @2 | H-S, P' = D | C0 `--room 16 --root - --root-first-card` G(0) G(1) `--replace @2 --hot-child D:24 --first-hot-child D --shapes <file>` …; root letters C, D, plus one for the new seat | no | no | yes (decision D-8) | n/a |
| M4 | r4-18; r5 18s | AT21 (2), the root did not make the parent (S with the root making A only, or N) | @0 | H-R | C0 `--room 16 --root - --root-first-card` G(0) `--hot-child B:24 --shapes <file>` …; AT18's hot line before it | no | no | yes | n/a |
| M5 | r4-20 | AT18 or AT21 (2), user's `<file>` drops @h | per row | H-R (`mr` cannot see the file) | as M1 / M4 | no | no | yes: §2.1 M-5 bullet takes `--hot-child` as the cheap-wallet-only form; r5 M-2 (template) stays deferred | n/a |
| M6 | r4-15, r4-19 | user-typed room successor with a retire input | — | — | not composed; AT85 says "add `--replace @<h>`", then H-K or H-S applies | — | — | refusal, then yes | no |

### D. User-typed `create` runs (voluntary, retired or departed holder): refusals only

| # | from | user typed | text | flags it prints | WC | WB | Run | Thief |
|---|---|---|---|---|---|---|---|---|
| V1 | r4-2 | C0 `--replace @2`, no source (card S) | AT80, parent kept | H-K + source | no | no | after one refusal | no |
| V2 | r4-9, r4-16 | C0 `--replace @1` with a new seed, no @2 | AT83 | H-S + source | no | no | after one refusal | no |
| V3 | r4-3 | privacy `--replace @1` + `--replace @2 --hot-child B:24` | none (AT82 form 1 passes) | — | no | no | yes | no |
| V4 | r5 12c, r6 12c | card N, `--replace @2`, no `--hot-child` | AT80 seatless (both branches) | H-K and H-N, LETTER and AT16's list | no | no | after one refusal | no on branch 2; branch 1 is the owner-ruled residual |
| V5 | new (AT80 (b)) | card N, `--replace @2 --hot-child D:24`, no source | AT80's new H-N form | H-N + source, with no dangling `--hot-parent-passphrase and` (r5 N-4 absorbed) | no | no | after one refusal | no |
| V6 | r6 12c-u | card N, `--hot-child A:24`, no source | AT15 or AT80: the order is r6 M-2 (not absorbed) | — | no | no | refusal either way | no |
| V7 | r6 14s-u | room, `--hot-child A:24` | r6 M-1 (not absorbed) | — | no | no | after two refusals | n/a |
| V8 | r6 S2w | card N, @0's new seed by `--word1` at a letter the user also picks from AT80's list | `HotParentSharedLetter` | — | no | no | refusal | no. AT47's command never reaches it, since its letters step gives distinct letters; through AT80's list it stays S-2 (deferred) |
| V9 | r4-8 (M-11) | keyless card, carry-over keeps @h | today's no-key text | — | — | — | r4 M-11 (deferred) | — |
| V10 | r4-23; r5 23 | H-S or H-N run without `--first-hot-child` | not reachable from a composed command, which always prints it | — | no | no | yes | no |

### E. Other cells

| # | from | case | result |
|---|---|---|---|
| X1 | — | card with no hot seat, `signer@0` | C0 G(0) …, no hot clause; `hot` there is AT79 |
| X2 | r4-24, r4-25 | addendum | no successor command; the rule does not apply |
| X3 | r4-22; r5 22 | AT77's per-seat print | not a command; unchanged |
| X4 | r5 "—" | letter item for the hot child's letter | AT86; r5 M-3 (deferred); not a composition |
| X5 | — | fewer free letters than the letters step needs | **open question O-2** |
| X6 | — | `hot` named alongside `--destroyed hot` | the `--destroyed` item adds nothing to <R>; the plain `hot` gives S1/N1 |

**Count: 48 cells** (14 in A, 12 in B, 6 in C, 10 in D, 6 in E). Every
composed command has no wrong card, no wrong seat binding and no thief
key, and runs as printed. **2 cells are open (N6, X5).** One more open
question (O-3) concerns an input the rule passes through.

---

## 4. Texts that become dead (delete when folding)

1. **AT47, all of today's command text.** That is: the cold text's
   command "`mr create --supersedes <card strings> <chain flags>
   --replace @<i> … --keys @<i>=KEY …`" and its parenthetical "(this
   text prints only when a seat other than the hot seat is replaced)";
   "When the hot seat is replaced, AT47 adds one of two lines."; the
   kept line's "for a `hot`-only run the command is …"; the
   parent-replaced line's "the command then reads …"; the root
   parenthetical "(for `root` with a new root: …)"; the seatless
   substitution list ("its parent <P>" without "(seat @<p>)", …); the
   seatless two-form sentence ("the command reads … when @<h> is the
   only replaced seat, else …"); "the fresh letter you chose for seat
   @<p> above"; and "The replaced seats are AT41's or AT43's list, @<h>
   included …" (now §2.1's <R>). The AT47 replacement in §2 above
   replaces the whole cell.
2. **AT80's last sentence**, "When `--hot-child` names a fresh letter,
   print the replaced form without "(seat @<p>)" and without
   `--hot-parent-fp`". It is replaced by the spelled-out H-N form.
3. **AT84's remedy order** ("drop `--hot-child`" first).
4. **AT18's two command quotes**, and **AT21's command and its
   parenthetical** "(<P'> the new root's mask letter … in their place)".
5. **The r6 fix texts**: I-1 (a), I-1 (b) and I-2. They are superseded
   and must not be folded. The r5 I-2 text folded at `aff50afd` is
   removed with item 1.
6. **§7.2's "…" sentence**: replaced as in §1 (b), not deleted.

**Deferred minors this rule absorbs** (mark closed when folding):
- r5 M-1: the kept test now reads <R>, which includes AT43's list (S7).
- r5 M-5: H-N's <P'> is never a root's child (N7r).
- r5 N-4: AT80's H-N form is spelled out (V5).
- r5 N-5: H-N's source line has no `--hot-parent-fp`, and says "or with
  the new child's" records.
- From r6 (not yet filed): M-3 (N5), M-4 (AT84), N-3 (<len> in AT80).

S-2 is absorbed only on the `lost-or-stolen` path (V8), so it stays
deferred. These stay deferred: r4 M-7, M-9, M-11, M-12 and N-3; r5 M-2,
M-3, M-4, N-1, N-2 and N-3; r6 M-1 and M-2.

---

## 5. Open questions (the rule does not decide these)

- **O-1 (cell N6).** A seatless hot parent loses every carrier to
  `--destroyed`, and the phone is fine. AT43 adds @<h> only when the
  carrierless seat is the hot parent's, and a seatless parent is no
  seat. So <R> has no @<h>, and nothing is printed for the hot seat.
  There is no thief, but the hot child then lives on the phone alone.
  Should @<h> join <R> here, which would add H-N? Not a key-safety
  question.
- **O-2 (cell X5).** The letters step needs |<R> \ @<h>| fresh letters,
  plus one for H-N. When fewer are free, what does AT47 print?
  Candidate: AT17's text, in place of the AT16 lines and the command.
- **O-3 (pre-existing, r5 "Not raised").** `--role` stays in "…"
  (`create` refuses an empty `--role`). A cold seat that changes letter
  may leave a role listing the old letter, and no text decides whether
  `create` refuses that or what the role must say. The rule names H-N's
  role listing only. Should the successor command spell `--role`?

## 6. Decisions this draft makes (stated, for the owner to overrule)

- **D-1.** `--word1 @<i>=WORD1` is always printed for a replaced cold
  seat, not "`--seeds` or `--word1`". The reason is the rule's last
  bullet. It is checked to pass beside the same seed.
- **D-2.** Letters are assigned lowest-first in seat order, with H-N's
  <P'> last, so no two new seeds of one run share a letter. This is
  r5 I-2's step 5, made structural.
- **D-3.** RETIRE_CHILDREN is a user-filled capital in the command,
  following the precedent of AT4's KIT_SEAT_CHECKS, rather than prose
  beside the command.
- **D-4.** AT80 prints no RETIRE_CHILDREN, because `create` cannot know
  whether a device was taken. AT47 prints it, because there H-K arises
  only from a plain `hot`.
- **D-5.** "Replaced" includes "every carrier destroyed" for a parent
  that fills no seat. For a seat parent, AT43 already includes it.
- **D-6.** The new-root route is one delta line in AT47 ("the same
  command with `--root - --root-first-card` after <chain flags>"),
  printed only when `root` is named plain. It is not a second command:
  <R>, every `--keys` and every `--word1` are unchanged.
- **D-7.** AT84 leads with "add `--replace @<h>`", following r6 M-4.
- **D-8.** AT21 (2) now prints the new root's letters. Today its <P'>
  has no value `mr` can fill before the root exists, and the command
  needs one.

## Not raised

- §7.2's list of the flags fold J adds names `--card` for `decode`,
  `verify`, `member`, `address`, `current` and `child --check`, but not
  for `create`. `mr create --help` has no `--card`. §2.1 and every
  successor command rely on it, through <chain flags> and "given to the
  run with `--card`". This is a one-word gap, pre-existing and outside
  this rule.
