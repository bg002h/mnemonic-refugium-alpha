# Fold J design r2 fold: STOPPED before folding (author report)

Branch `spec/fold-j`, head `cd0d2087` (unchanged). Inputs:
`fold-j-design-r2.md` (0C/3I/8M/2N), `fold-j-design-r2-advice.md`, owner
rulings 2026-10-13 ("Yes" to the advice). Build: fresh `cargo build
--locked`, `mr 0.1.0-dev (cd0d2087)`.

**Outcome: no edit, no commit.** The I-A ruling conflicts with the
normative spec in two places, so per the brief ("If a ruling is ambiguous
or conflicts …, STOP and report the question") nothing is folded.
`DESIGN_fold_J.md` and `FOLLOWUPS.md` are untouched. I-B and I-C were
checked and raise no question; they fold as ruled once I-A is answered
(below).

## Stop question 1 (I-A): how the stolen child is listed

**The ruling:** "a replaced hot seat = the next free BIP-85 child of the
same parent (old child listed via `--hot-record`)". The r2 Fix's command
for it: "`--hot-child <L>:<len>` with <L> in `--seeds` … and list the
stolen child with `--hot-record <L>/<len>/<i>=<word>`".

**The spec:**
- `--hot-record` replaces seed L and is refused beside it: "**The
  record** (§7 `create`) replaces seed L, and a run given both is
  refused, "`--hot-record` takes the place of seed <L>: give seed <L> in
  `--seeds` or its hot child's public record, not both"" (SPEC:17832-17834;
  `create --help`: "The hot child's public record in place of its parent
  seed"). So the command the r2 Fix prints is refused by `create`: under
  the advice lens it is an unrunnable command.
- Its extra values are children *tried and not used*: "the value at the
  highest index, at `--hot-child`'s length, is the hot child … every other
  value is a child tried and not used" (SPEC:18166-18170). A stolen child
  listed there is recorded as a tried child, which it is not.
- The spec's mechanism for a stolen child is the hot-child **history**:
  the card whose child entry names it (the search takes an index
  "strictly above the floor", SPEC:17284-17285), or `--retire-child
  <L>/<len>/<i>` (SPEC:17206-17207, 17269-17279); after a lost device,
  "§7a step (3) gives every compromised card with `--compromised`, and
  `--retire-child` for every child on the lost device's line and on the
  line of each device or backup synced with it" (SPEC:17296-17300).

**Recommended answer:** replace "(old child listed via `--hot-record`)"
with: the `--supersedes` card is a hot-child history input (a J1 spec
item: today's inputs are `--sibling`, `--bundle-card`, `--retire-child`,
`--first-hot-child`), so its child entry puts the stolen child at or
below the floor and the search takes a higher index; the stolen child is
retired as a `--compromised` card's is; and, as §7a step (3) does,
`--retire-child <L>/<len>/<i>` names every other child on the stolen
device's line and on each synced device's or backup's line. `--hot-record`
keeps its spec meaning: in a run without seed L it gives the **new**
child's record (plus any child tried and not used), with `--hot-key`.
AT47 then prints, for the hot seat: "give `--hot-child <L>:<len>` with
<L> in `--seeds`, or the new child's `--hot-record` and `--hot-key`
records, and `--retire-child <L>/<len>/<i>` for every other child your
kit notes list on the stolen device's line".

## Stop question 2 (I-A): the hot seat's letter

**The r2 report and the advice assume** the hot seat's letter is its
parent's: "The hot seat's letter is B (its parent's, SPEC:17650)"; "The
hot seat keeps its number and its parent's letter".

**The spec:** the hot seat's letter on the seat map is the **child's own
letter**: "every guardrail above compares **the child's own letter**,
which is the hot seat's letter on the seat map" (SPEC:17692-17693); the
search takes "the first index i in 0 … 15 whose child's letter (word 1)
is free on the card" (SPEC:17030); "the hot seat's letter is then the one
the search takes" (SPEC:14163). SPEC:17650's "the hot entry names its
letter" is the parent's letter in the hot (child) entry, not the seat
map's. So a new child gives the hot seat a **new letter**.

(I-A's failure still stands with the correct letter: with no letter
source, §2.1 keeps the old child's letter, reads a privacy replacement,
and re-uses the stolen child at a new round.)

**Recommended answer:** the hot seat's letter on the successor is the new
child's letter; in a successor run the search counts as taken every
letter any card given to the run names (O11 fresh, R-Q10), so the stolen
child's letter is never reused; §2.1's letter rule does not apply to the
hot seat (its letter comes from the child, so `--seeds`/`--word1` are
never asked for it). AT77's third form names both letters: "seat @<i>
(hot): child <len>/<j> of <L> (letter <X'>) replaces child <len>/<j'>
(letter <X>), round <r>: the stolen phone's seed spends nothing here".

## Ready to fold once answered (no question)

- **I-B:** §2.1 rounds bullet gains "a seat on no card given to the run
  (a seat a room successor adds) gets round 0"; §2.3 addendum semantics
  gains "the addendum's new seats get round 0". One choice beyond the
  ruling text, which I would make and list: `--round` is also not taken
  with `--addendum-to` (clap conflict, exit 2), since parent seats repeat
  the parent's rounds (§2.3, a differing value is refused) and new seats
  are round 0, so the flag has no value it could set.
- **I-C:** AT21 (2) becomes a room successor: "`mr create --supersedes
  <card strings> <chain flags> --room 16 --root - --root-first-card
  --replace @<i> … --replace @<j> --shapes <file> …`, with the new
  person's seat added in <file> and filled by a child of the new root";
  §3.1's "after which the new person is added by an addendum" text
  replaced to match. Choices within the advice: "a child of the new root"
  in place of the advice's "root <n+1>" (`<n>` is the root's position in
  its own run's `--root -` list, SPEC:21720-21722, so the successor's new
  root is not "<n+1>"); a trailing "…" because a `--root` run requires
  `--seat-map` (T16, SPEC:14153; the build refuses "a `--root` run takes
  `--seat-map` …"), which the row convention lets "…" stand for.
- **FOLLOWUPS:** entry `mr-fold-j-design-r2-deferred-minors` (M-A … M-H,
  N-A, N-B; deferred-minor; owning phase J1 spec) and r1 M9/M10 marked
  closed, as a separate commit after the fold.

## Checks run

- Fresh `cargo build --locked`: finished, `mr --version` = `mr 0.1.0-dev
  (cd0d2087)`.
- `mr create --help` re-read for `--hot-child`, `--hot-record`,
  `--hot-key`, `--retire-child`, `--compromised`, `--round`, `--room`,
  `--root`, `--shapes`, `--word1`.
- `mr create --network signet --root -` (no stdin): refuses naming
  `--seat-map` (T16).
- Every SPEC line quoted above re-read at this head.
- Not run (nothing was edited): AT id regex count, per-row command check.

C / I / M / N: n/a (author report; stopped before folding)
