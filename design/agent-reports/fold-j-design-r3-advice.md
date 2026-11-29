# Fold J design r3: adviser's recommendation on C-1 and I-1, with the hot-seat sweep

For the owner's ruling (2026-10-13, both findings sent to advice). Advice only; the
note is not edited. Input: `fold-j-design-r3.md` (persisted at `d38bd4e7`),
the r2 advice files and stop reports, `design/DESIGN_fold_J.md` at
`d38bd4e7`, `design/SPEC_refugium_mr1.md` (line numbers at this head), and
the build at this head (`cargo build --locked`, `mr 0.1.0-dev`). Every text
below is exact, so a "yes" per item lets the fold run with no further choice.
Placeholders in the hot rows: `<h>` the hot seat, `<p>` its parent's seat,
`<P>` the parent's letter on the predecessor (the hot entry's, SPEC:17650),
`<P'>` the letter of the seed that replaces seat `@<p>` on the successor,
`<j>` the predecessor's child index. `<L>` stays AT47's cold fresh letter
(this fixes N-2).

## Checks run

- SPEC:17136-17211 (history inputs; `--first-hot-child` "for a brand-new
  parent", also SPEC:14333-14335), 17275-17300 (floor, §7a step (3)),
  17438-17448 (search above the floor), 17640-17651 (cold parent: fills a
  cold seat or no seat), 17830-17890 (`--hot-record`, `--hot-key`,
  `--hot-parent-passphrase`, `--hot-parent-fp`), 18056-18066
  (`--hot-parent-fp` required when the parent fills a seat), 18138-18141
  (`--hot-on` with a record), 22670-22676 (`--hot-on` takes the entry's
  child, at the floor), 22762-22790 (usage rules), 21694-21710 (only the
  hot seat's key is derived), 13901-13906 and 14328-14334 (in a `--root`
  run the hot parent is a root child `create` derives).
- Build: `crates/mr-cli/src/create/hotrun.rs:176-190`: `--first-hot-child
  L` is refused only beside a `--retire-child L/…` remedy of the **same**
  letter, so `--first-hot-child <P'>` beside the `--supersedes` card (entry
  naming `<P>`) or `--retire-child <P>/…` is not refused.
  `crates/mr-codec/src/hotrecord.rs:399` is the `--hot-parent-fp` refusal,
  exit 1, after the clap checks: AT47's and AT80's record forms as folded
  reach it whenever the parent fills a seat (the usual case). Runs:
  `--first-hot-child A --retire-child B/24/0` passes the history checks
  (the next refusal is the missing key), as does `--first-hot-child A`
  alone; `--hot-record` without `--hot-child`/`--hot-key`/
  `--hot-parent-passphrase` is clap's usage error (stop 2's run, unchanged).
- `--supersedes`, `--replace`, `--room` are J1's and cannot be run; the
  commands below use only flags that exist today beside them (`mr create
  --help` at this head lists `--hot-child`, `--hot-record`, `--hot-key`,
  `--hot-parent-passphrase`, `--hot-parent-fp`, `--retire-child`,
  `--first-hot-child`, `--compromised`).

---

## C-1. Recommend the reviewer's fix, keyed on the seed, not the seat

**Rule:** the hot seat's new child's parent is **the seed that fills the
hot parent's seat `@<p>` on the successor**. Seat `@<p>` kept, or
privacy-replaced (same seed, new round): the next child of `<P>`. Seat
`@<p>` seed-replaced in the same run: a first child of `<P'>`, with
`--first-hot-child <P'>`. The reviewer's "when the parent's seat is also
replaced" would make a privacy `--replace @<p>` (same seed) a parent
replacement, which has no `<P'>`; keying on the seed closes that.

**Funds safety (can a stolen key still spend?).**

| case | thief holds | new hot child | thief derives it? |
|---|---|---|---|
| `hot` only | child `<P>/<len>/<j>` | `<P>/<len>/<j″>`, `<j″>` above the floor | no: a child cannot reach its parent, so no sibling (SPEC:17440-17448) |
| `signer@<p>`, `@<p>`, `ms1@<p>` | seed `<P>`, every child of it | child of `<P'>`, new entropy (O26) | no |
| `root`, `<P>` root-made, ordinary `<P'>` | the root, `<P>` and every child | child of `<P'>` | no |
| `root`, new root (O22) | the old root and its children | child of `<P'>`, a child of the new root, which `create` derives (SPEC:13901-13906) | no |
| folded text, parent stolen | seed `<P>` | `<P>/<len>/<j″>` | **yes** (the C-1 case) |

The at-the-floor search and `--retire-child` matter only in row 1; in rows
2-4 every child of `<P>` is compromised with it (§4.1), so nothing of `<P>`
is retired for a search that `<P>` no longer feeds, and no `--retire-child`
is printed (the reviewer's point; confirmed by the build: a `--retire-child
<P>/…` beside `--first-hot-child <P'>` is not refused, so a user who adds
one anyway is not blocked).

**Spec consistency.** `--first-hot-child` is today's history input for a
brand-new parent (SPEC:14333-14335, 17204-17211), so the `<P'>` form adds
no flag. The parent letter named by `--hot-child` must name one seed on the
card (SPEC:17651-17656); `<P'>` is fresh (O11, AT15), so it does. The
record form needs `--hot-parent-fp` whenever the parent fills a seat
(SPEC:18056-18066; built, exit 1): AT47 and AT80 must say so or they lead
to a second refusal (sweep item 3).

### C-1 texts

**(1) §2.1, replace the bullet "A replaced hot seat" (design 241-247) and
its sub-bullets "The stolen child" and "Its refusal" (248-255, 260-263)
with:**

- **A replaced hot seat** (review r2 I-A and its two stop rulings; owner
  2026-10-13; review r3 C-1). A `--replace` of the hot seat `@<h>` is
  never the same child at a new round: it is a **new hot child** at the
  next free index (SPEC:17438-17448), at the computed round. **Its parent
  is the seed that fills the hot parent's seat on the successor.** The
  predecessor's hot entry names the parent `<P>` (SPEC:17650), which fills
  seat `@<p>` (or no seat, below). When `@<p>` keeps seed `<P>` (not in
  `--replace`, or a privacy replacement), the new child is the next child
  of `<P>` (`hot`: only the phone was taken). When `@<p>` gets a new seed
  `<P'>` in the same run (a seed replacement: `<P>` is compromised, by
  `@<p>`, `ms1@<p>`, `signer@<p>`, or `root` with a root-made `<P>`), the
  new child is a child of `<P'>`, which a thief of `<P>` cannot derive;
  its history input is `--first-hot-child <P'>` (SPEC:14333-14335), and
  with `--root -` seed `<P'>` is the new root's child, which `create`
  derives (SPEC:13901-13906, 14328-14334). So `--replace @<h>` is always
  a new child; there is no privacy replacement of the hot seat, and a
  round-only change of it comes only with a room successor that does not
  `--replace` it (below).
  - **The letter `--hot-child` names.** `--hot-child <X>:<len>` is given
    with `--replace @<h>`; `create` refuses it unless `<X>` is seat
    `@<p>`'s letter on the successor (`<P>` kept, or `<P'>`), with AT82.
    When the hot parent fills no seat (SPEC:17648-17651), `<X>` is `<P>`
    (the next child) or a fresh letter (a new parent, which a role lists
    as today; AT15 refuses a used one).
  - **The parent's seat replaced without the hot seat.** `create` refuses
    a `--replace @<p>` that gives seat `@<p>` a new seed while `@<h>` is
    not in `--replace`, with AT83: the hot seat's child would otherwise be
    carried (carry-over) or re-derived at a new round (room successor)
    from a seed this run replaces. The O22 check (§3.3, "every root-made
    seat") counts `@<h>` as root-made when `@<p>` is.
  - **The stolen child.** The `--supersedes` card is a hot-child history
    input for the parent its child entry names (a J1 spec item, beside
    today's inputs, SPEC:17136-17211), whose child is retired, as a
    `--compromised` card's is (SPEC:17105), when and only when the hot
    seat is in `--replace`; the creator's kit notes then get today's line
    for it, "set <id> is compromised: never pass `--hot-on <id>`"
    (SPEC:17109-17111). With `<P>` kept, the search takes an index
    strictly above it (SPEC:17284-17285), and `--retire-child
    <P>/<len>/<i>` names the stolen device's other children and those on
    the line of each device or backup synced with it (§7a step (3),
    SPEC:17296-17300). With `<P'>`, no `--retire-child` is given: every
    child of `<P>` is compromised with it (§4.1), and `<P>` feeds no
    search. `--hot-record` keeps its spec meaning (SPEC:18166-18170).
  - **Its letter.** (unchanged)
  - **Its refusal.** `create` refuses `--replace` of the hot seat when
    neither the parent seed (`--hot-child <X>:<len>` with seed `<X>` in
    `--seeds`) nor the new child's records (`--hot-child <X>:<len>` with
    `--hot-record`, `--hot-key` and `--hot-parent-passphrase`,
    SPEC:22773-22776, and `--hot-parent-fp` when seed `<X>` fills a seat
    of the card, SPEC:18056-18066) are given, with AT80 in its kept or
    replaced form.

**(2) §3.2, line 761:** "(the hot seat is always a new child of its
parent, §2.1)" → "(the hot seat is always a new child, of the seed that
fills its parent's seat on the successor, §2.1)".

**(3) §4.2 procedure 2, hot bullet (1037-1042), replace with:** "A stolen
hot device or the hot parent: the new phone wallet is the phone's own new
seed for now, never another child of the stolen seed (such as its next
BIP-85 index); after the successor, the hot child the successor made: a
child of the parent's replacement seed when the hot parent was taken, or
the next child of the same parent when only the phone was taken (`hot`)
(walk J-F2, AT61; review r2 I-A; review r3 C-1)."

**(4) §4.2 procedure 3 step 3, after "(§4.1)":** "; the hot seat's new
child comes from the seed that replaces its parent's seat, given as
`--hot-child <P'>:<len> --first-hot-child <P'>` (§2.1)".

**(5) AT47, replace the hot addition (from "When the hot seat is
replaced" to the row's end) with:** When the hot seat is replaced, AT47
adds one of two lines. Parent kept (`@<p>` not among the seats AT41
lists, and, for a parent that fills no seat, `<P>` not among the thief's
seeds): "seat @<h> is the hot seat: the successor takes the next hot child
of <P>, above index <j>, the stolen child's: give `--hot-child <P>:<len>`,
with seed <P> in `--seeds` or with the new child's `--hot-record`,
`--hot-key` and `--hot-parent-passphrase` (and `--hot-parent-fp <fp>`,
<P>'s master fingerprint, when <P> fills a seat), and `--retire-child
<P>/<len>/<i>` for every other child your kit notes list on the stolen
device's line and on the line of each device or backup synced with it";
for a `hot`-only run the command is "`mr create --supersedes <card
strings> <chain flags> --replace @<h> --hot-child <P>:<len> …`". Parent
replaced (otherwise): "seat @<h> is the hot seat and its parent <P> (seat
@<p>) is replaced: the successor takes a first hot child of @<p>'s new
seed, never another child of <P>: give `--hot-child <P'>:<len>
--first-hot-child <P'>`, <P'> the fresh letter you chose for seat @<p>
above, with that seed in `--seeds` or with the new child's
`--hot-record`, `--hot-key`, `--hot-parent-passphrase` and
`--hot-parent-fp`" (for `root` with a new root: "with `--root -`, <P'> is
the letter of the new root's mask that fills seat @<p>; `create` derives
that seed"); the command then reads "`mr create --supersedes <card
strings> <chain flags> --replace @<p> --replace @<h> … --keys @<p>=KEY …
--hot-child <P'>:<len> --first-hot-child <P'> …`". | sources: add "review
r3 C-1, M-7, N-2 (2026-10-13)". **Changed by fold r3: re-approve.**

**(6) AT61, replace with:** "Your new phone wallet: let the phone make its
own new seed for now. After the successor, load the hot child the
successor made (`create` prints it as hot child <len>/<i> of seed <X>). If
only the phone was taken, that is the next child of the same parent seed.
If the parent seed itself may have been taken, it is a first child of the
parent's replacement seed, and no child of the old parent is used again
(such as its next BIP-85 index)". | add "review r3 C-1".

**(7) AT77 third form, replace with:** Or, for the hot seat (§2.1): "seat
@<i> (hot): child <len>/<j> of <P> (letter <X'>) replaces child
<len'>/<j'> of <P> (letter <X>), round <r>: a new child of the same
parent". Or, its parent replaced: "seat @<i> (hot): child <len>/<j> of
<P'> (letter <X'>) replaces child <len'>/<j'> of <P> (letter <X>), round
<r>: a child of seat @<p>'s new seed". | add "review r3 C-1, M-3, N-1".

**(8) AT80, replace with two forms.** Parent kept: "`--replace @<h>`:
seat @<h> is the hot seat, and the successor takes the next hot child of
seed <P>: give `--hot-child <P>:<len>`, with seed <P> in `--seeds` or with
the new child's `--hot-record`, `--hot-key` and `--hot-parent-passphrase`"
(ending ", and `--hot-parent-fp <fp>`, seed <P>'s master fingerprint" when
<P> fills a seat of this card). Or, parent replaced: "`--replace @<h>`:
seat @<h> is the hot seat, and its parent <P> (seat @<p>) is replaced on
this card by <P'>, so the successor takes a first hot child of <P'>: give
`--hot-child <P'>:<len>` and `--first-hot-child <P'>`, with seed <P'> in
`--seeds` or with the new child's `--hot-record`, `--hot-key`,
`--hot-parent-passphrase` and `--hot-parent-fp <fp>`, seed <P'>'s master
fingerprint". | add "review r3 C-1, M-1".

**(9) New row AT82** | create `--supersedes` with `--hot-child` naming
another letter or length than the hot seat's child takes: refusal |
"`--hot-child <X>:<len>`: seat @<h>'s hot child on this card is <reason>:
give `--hot-child <Y>:<len'>`", <reason> one of: with `--replace @<h>` and
@<p> kept, "a child of <P>, its parent, which seat @<p> keeps"; with
`--replace @<h>` and @<p> seed-replaced, "a child of <P'>, which replaces
its parent <P> at seat @<p>"; without `--replace @<h>` (a room successor),
"the same child <P>/<len'>/<j>, as the card it supersedes names it"; <len'>
the given length in the first two forms, the entry's in the third |
review r3 C-1, I-1. **New in fold r3: approve.**

**(10) New row AT83** | create `--supersedes`, `--replace @<p>` with a new
seed (seed replacement) while @<h> is not in `--replace`: refusal |
"`--replace @<p>` gives seat @<p> a new seed, and seed <P> at @<p> is the
hot seat's parent: seat @<h>'s child is a child of <P> too, and a
successor never keeps it. Add `--replace @<h>`, with `--hot-child
<P'>:<len> --first-hot-child <P'>`, <P'> the new seed's letter, and seed
<P'> in `--seeds` or the new child's `--hot-record`, `--hot-key`,
`--hot-parent-passphrase` and `--hot-parent-fp`" | review r3 C-1 (sweep
1). **New in fold r3: approve.**

---

## I-1. Recommend the reviewer's fix, with three refinements

The reviewer's shape (no search; the predecessor's entry's child, as
`--hot-on` would; `--hot-child` required; AT81; AT18's line) is right. It
needs three things decided or it still leaves the implementer a choice:

(a) **Scope it to the room successor.** A carry-over that keeps `@<h>`
carries its key (the fold's own last sentence, R-Q7); only `--room`
re-derives the same child at a new round. M-6 then has to be ruled with
it: `--hot-child` on a carry-over that keeps `@<h>` is **refused**
(AT84), because a carry-over "changes no other field" (O10) and today
`--hot-child` alone would add a cheap-wallet entry (SPEC:22763).

(b) **No at-floor test for the implicit `--hot-on`, but a retired child is
refused with its own text.** Today `--hot-on` "refuses, with no override,
unless that child is the one at the history floor" (SPEC:22670-22676), and
its refusal text says "drop `--hot-on` and let the search take a child"
(SPEC:17021). An implicit `--hot-on` that inherited those texts would
print advice the user cannot follow (there is no `--hot-on` to drop). So
the J1 text says: the §5c `--hot-on` checks run with this run's history
inputs, **except the at-floor test**, which a successor does not take: the
predecessor's entry is the successor's own, and the run issues no child,
so the invariant "the newest card carries the highest index" (SPEC:17282-
17290, keyed on the highest-index card, not the latest, r30 M-1) is
untouched. Funds safety: the child is live on the user's phone already;
sharing it onto the card that replaces its own card changes who can spend
nothing. What must still refuse: a child retired by an input of this run
(`--retire-child` at `<j>` or above, or a `--compromised` card naming it):
that child is a thief's, and the remedy is `--replace @<h>` (AT85). M-8
is entangled here (the `--supersedes` card is always the history input);
one sentence settles it.

(c) **Keep `--hot-child` required.** The record form is clap-bound to it
(SPEC:22773-22776), and one symmetric rule (AT80 for a new child, AT81 for
the same child) is easier to follow than "optional with `--seeds`, required
with a record". Reasoning parallel to Q3's "do not re-type what the entry
carries" does not apply: `--hot-child` is also the hot-seat test's trigger
and the cheap-wallet entry's input today.

M-5 is entangled (a room successor's `--shapes` may drop `@<h>` or fail
the hot-seat test), and is settled below in one bullet.

### I-1 texts

**(1) §2.1, replace the bullet "`--hot` and `--hot-on` are not taken …"
(design 264-275) with:**

- `--hot` and `--hot-on` are not taken with `--supersedes` (the argument
  parser refuses the pair, exit 2, as for `--round`): the successor's hot
  seat is the predecessor's, by card seat number `@<h>`, from its hot
  entry (SPEC:17650). `--hot-child <X>:<len>` is given whenever the
  successor derives the hot seat's key: the hot seat in `--replace` (a new
  child, above, AT80) and every room successor that keeps it (the same
  child at a new round, next); with seed `<X>` in `--seeds`, or with the
  child's `--hot-record`, `--hot-key` and `--hot-parent-passphrase`
  (SPEC:22773-22776; and `--hot-parent-fp` when seed `<X>` fills a seat,
  SPEC:18056-18066), the `--hot-key` records at the new round's hot-seat
  path. A carry-over successor that keeps the hot seat carries its key as
  it carries every other seat's (from the predecessor's Pubkeys TLV or the
  `--keys` given); `--hot-child` given to it is refused with AT84 (review
  r3 M-6).
  - **A room successor's hot seat** (review r3 I-1). With `--room` and
    `@<h>` not in `--replace`, `create` runs no child search: it takes the
    child the predecessor's hot entry names (parent `<P>`, length, index
    `<j>`), as `--hot-on <predecessor set id>` would (SPEC:22670-22676),
    with §5c's `--hot-on` checks run over this run's history inputs,
    except the at-floor test, which a successor does not take: the
    predecessor's entry is the successor's own, and the run issues no
    child. It refuses: no `--hot-child`, AT81; a `--hot-child` whose
    letter or length differs from the entry, AT82; a child an input of
    this run retires (a `--retire-child` of `<P>` at `<j>` or above, or a
    `--compromised` card naming it), AT85, whose remedy is `--replace
    @<h>`. In the record form the record must name the entry's parent,
    length, index and child letter (SPEC:18138-18141). The key is derived
    at the hot seat's path at the computed round (SPEC:21698); the
    successor's child entry repeats the predecessor's; `create` prints
    "seat @<h> (hot): child <len>/<j> of <P> (letter <X>) kept, round <r>:
    a new key from the same child" (AT77's fourth form).
  - **The hot seat in a room successor's `--shapes`** (review r3 M-5).
    The file names card seats. When it uses seat `@<h>`, `@<h>` must pass
    the hot-seat test (SPEC:22764-22768) as `--hot @<h>` would, else
    today's refusal, unchanged. When it does not use `@<h>`, the successor
    has no hot seat and writes no child entry; `--hot-child` given then is
    today's cheap-wallet-only form (SPEC:22763); the predecessor's cheap
    hot wallet stays findable by `export` on the retired card.
  - **History** (review r3 M-8). The `--supersedes` card always satisfies
    the mandatory history input (SPEC:17136-17138), so the "history is
    missing" refusal never fires on a successor. When parent `<P>`'s
    newest child is on another set's card, give that card as `--sibling`
    too, as §7a's move does (SPEC:17293-17296); without it the search of a
    `--replace @<h>` can take an index that set's live device holds. The
    room successor's same child needs no floor and is unaffected.

**(2) §2.1 line 269-270:** the phrase "and every room successor (the same
child at a new round)" is covered by (1); no other change.

**(3) AT18, after "then AT76 per seat but the hot seat, then:" insert:** on
a card with a hot seat, the line "seat @<h> is the hot seat: the successor
derives its key at the new round from the same child, <P>/<len>/<j>: give
`--hot-child <P>:<len>` with seed <P> in `--seeds`, or that child's
`--hot-record`, `--hot-key` (its records at the new round's path <path>)
and `--hot-parent-passphrase`" (and ", and `--hot-parent-fp`" when <P>
fills a seat); and the command reads "`mr create --supersedes <card
strings> <chain flags> --room 16 --hot-child <P>:<len> …`" on such a card.
| add "review r3 I-1". **Changed by fold r3: re-approve.**

**(4) AT77, add a fourth form:** Or, the hot seat kept by a room successor
(§2.1): "seat @<i> (hot): child <len>/<j> of <P> (letter <X>) kept, round
<r>: a new key from the same child".

**(5) New row AT81** | create `--supersedes --room` on a card with a hot
seat, `@<h>` not in `--replace`, without `--hot-child`: refusal | "seat
@<h> is the hot seat: a room successor gives it a new round of the same
child, <P>/<len>/<j>: give `--hot-child <P>:<len>`, with seed <P> in
`--seeds` or with that child's `--hot-record`, `--hot-key` (its records at
the new round's path <path>) and `--hot-parent-passphrase`" (ending ", and
`--hot-parent-fp <fp>`, seed <P>'s master fingerprint" when <P> fills a
seat of this card); then "to give the hot seat a new child instead, add
`--replace @<h>`" | review r3 I-1. **New in fold r3: approve.**

**(6) New row AT84** | create `--supersedes` without `--room` (carry-over),
`@<h>` not in `--replace`, with `--hot-child`: refusal | "`--hot-child`:
this successor keeps seat @<h>'s hot child and its key, as it keeps every
seat not in `--replace`: drop `--hot-child`; or add `--replace @<h>` for a
new child; or `--room` for a room successor, which derives the same child
at a new round" | review r3 M-6. **New in fold r3: approve.**

**(7) New row AT85** | create `--supersedes --room`, `@<h>` not in
`--replace`, the predecessor's child retired by an input of the run:
refusal | "seat @<h>'s hot child <P>/<len>/<j> is retired by <input>: a
room successor keeps the same child, and a retired child goes on no card:
add `--replace @<h>` for a new child" (<input>: "`--retire-child
<P>/<len>/<i>`" or "set <id>, given with `--compromised`") | review r3
I-1. **New in fold r3: approve.**

---

## Sweep: cases the two rulings do not reach

Every place the hot seat appears was read: §2.1 (241-275), §3.2 (750-773),
§3.3 (896-902), §4.1 (973-986), §4.2 procedures 2 and 3, §4.5 (ITEM table,
`--root-letters`, "What it computes", output order), §7.2 rows AT18, AT21,
AT22, AT38, AT40-AT42, AT47, AT50, AT51, AT61, AT76-AT80, §8 J-E, J-F.

**1. The parent's seat seed-replaced without `--replace @<h>` (AT83;
funds).** Reached by: a departed holder of `<P>` replaced by hand (no
`lost-or-stolen` run); J-F with `signer@0` where the user types AT47's
cold command and drops the hot line; AT21 (2) and procedure 3 with a new
root, where `<seats>` is "every seat root <n> made" and the hot seat is not
root-made itself. Today's text carries (carry-over) or re-derives (room)
the hot child of a seed the run replaces. Settled by C-1 text (1) and AT83.
Two rows follow: **AT21 (2)**, replace "(<seats>)" with "(<seats>, the hot
seat @<h> included when root <n> made its parent)" and append to the
command, before `--shapes <file>`, "`--hot-child <P'>:<len>
--first-hot-child <P'>`" with the note "<P'> the new root's mask letter
that fills seat @<p>, printed only when the hot seat is among them";
**AT22**, replace "(<all root seats>)" with "(<all root seats>, the hot
seat included when your old root made its parent)". Adjacent, flagged and
not settled here (outside the hot area): §3.3 does not say how `create
--supersedes --root -` knows which seats the **old** root made (the card
does not record it, O29; the old root is never given); the J2 spec must
name the input (the natural one is `--root-letters`, `lost-or-stolen`'s
flag, taken by `create` in that run) or AT22 cannot be printed. This is an
"implementer must choose" gap: Important for the J2 spec, one sentence in
the note now.

**2. A hot parent that fills no seat (SPEC:17648-17651; funds).** The ITEM
vocabulary names seats, so a stolen signer or plate of a seatless parent
cannot be reported; naming `hot` instead makes the verdict right (the hot
seat compromised) but AT47's hot line wrong ("the next hot child of <P>",
the stolen seed's). "What it computes" (1227-1229) adds the hot seat for a
root only "when its parent is among [the seats]", so a seatless root-made
parent is missed. Texts: **§4.5 ITEM table**, add a row "`@<L>`, `ms1@<L>`,
`signer@<L>` | the `@<i>` forms by letter, for the hot seat's parent when
it fills no seat (the hot entry's letter) | as the seat forms | as the seat
forms"; **new row AT86** | lost-or-stolen, a letter item naming any other
letter: refusal | "`<item>`: letter <L> fills no seat of this card and is
not the hot seat's parent; name a seat as `@<i>`, `ms1@<i>` or
`signer@<i>`, or the hot device as `hot`"; **"What it computes"**, replace
"and the hot seat when its parent is among them" with "and the hot seat
when its parent is among them (its parent's seat named plain or root-made,
or, for a parent that fills no seat, its letter named plain or in
`--root-letters`)"; **AT47**'s parent-replaced form prints "its parent <P>"
without "(seat @<p>)" and "the fresh letter you choose for the new parent,
which your creator role lists" in place of "for seat @<p> above"; the
`create` rule is C-1 text (1)'s sub-bullet (a fresh letter is a new
parent). AT38's `@<i>` "seed <L>" form already fits a letter item.

**3. The record forms omit `--hot-parent-fp` (runnable commands).** AT47,
AT80 and §2.1 "Its refusal" as folded name `--hot-record`, `--hot-key` and
`--hot-parent-passphrase` only. When the parent fills a seat of the card
(the usual case), the build refuses, exit 1, "this card has seat @<j> of
letter <L>, the hot child's parent's letter: give `--hot-parent-fp <fp>`
…" (SPEC:18056-18066; `crates/mr-codec/src/hotrecord.rs:399`). The advice
leads to a second refusal that names its own remedy, so it is not a dead
end, but every printed form should be runnable at once: the C-1 and I-1
texts above carry the clause.

**4. The implicit `--hot-on`'s inherited refusal texts (runnable
advice).** §5c's at-floor and retired-child refusals tell the user to
"drop `--hot-on`" (SPEC:17021), which a room successor cannot do. Settled
by I-1 (b): no at-floor test, and AT85/AT82 as the successor's own texts.

**5. The retired `--supersedes` card's kit line.** The fold says the card's
child is retired "as a `--compromised` card's is" but not that the
creator's kit notes get today's "set <id> is compromised: never pass
`--hot-on <id>`" line (SPEC:17109-17111), which is what stops a later new
set sharing the stolen child. Settled by C-1 text (1), "The stolen child".

No other gap found: `--destroyed hot` ("re-derived from its parent"), AT42
`hot` ("<L>'s same child"), AT40, AT76 ("Never for the hot seat"), AT18's
"per seat but the hot seat", §3.2 "The hot seat's key is derived from its
new child, never given" and procedure 2 step 4 ("AT47's hot line in their
place") all read correctly under the new rule.

---

## Which r3 Minors and Nits to fold with these

Entangled (the sentence or row is rewritten by C-1 or I-1 anyway; deferring
them would re-open the same text in a later fold): **M-1** (AT80's forms,
C-1 text (8) and §2.1 "Its refusal"), **M-2** (synced devices, in "The
stolen child"), **M-3** (`<len'>`, AT77), **M-5** (`--shapes` and the hot
seat, I-1 text (1)), **M-6** (AT84), **M-7** ("above index <j>", AT47),
**M-8** ("History", I-1 text (1)); **N-1** (AT77's "stolen phone" clause
dropped), **N-2** (`<L>` vs `<P>`, every hot row).

Not entangled, stay deferred: **M-4** (AT21 (2)'s `<file>` wording; the row
is touched by sweep 1, but the phrase is independent and the owner's rule
says leave it), **N-3** (wraps).

---

## Summary for the owner

- **C-1:** the reviewer's fix, keyed on the seed filling seat `@<p>` on the
  successor (not on the seat being in `--replace`): same parent when `<P>`
  stays, a first child of `<P'>` with `--first-hot-child <P'>` when `<P>`
  is replaced; AT47/AT77/AT80 in two forms; new AT82 (`--hot-child` letter)
  and AT83 (parent replaced without `@<h>`).
- **I-1:** the reviewer's fix, scoped to the room successor, with no
  at-floor test for the implicit `--hot-on` and a retired child refused
  with `--replace @<h>` as its remedy (AT85); `--hot-child` required (AT81);
  AT18's hot line; carry-over `--hot-child` refused (AT84).
- **Sweep:** 5 further cases (above), one adjacent J2 gap flagged.
- **Fold with them:** M-1, M-2, M-3, M-5, M-6, M-7, M-8, N-1, N-2.
  Deferred: M-4, N-3.

C / I / M / N: n/a (advice; no new findings graded)
