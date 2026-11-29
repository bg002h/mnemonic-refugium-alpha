# REVIEW-mr1-r214: build readings of PR 50, three items (b2b1bb97, after 9d820cdd)

Counts: 0 / 3 / 4 / 4

Scope: `git diff 9d820cdd b2b1bb97 -- design/SPEC_refugium_mr1.md`
(80 insertions, 6 deletions), HEAD b2b1bb97. Build read at
`61d2cae` (`git fetch origin claude/project-thread-o0042a`), errata
E56 "Spec PR 50 build" (choices 16 to 32), md-codec at the pinned rev
`6cf6599` (0.48.4) in descriptor-mnemonic.

## Facts verified

- **Item 1, the Jade return.** At `61d2cae`, `signer_prints`
  (`crates/mr-cli/src/create/policy.rs` L486-600) pushes, in order, the
  key count, the other signers' caps line and "Jade cannot register
  this set (more than 15 keys)" (above 15), the bare-NUMS warning, then
  the tap-leaf warning with its own return, then `if keys > 15
  { return }`, before any per-member line. The return does come after
  the tap-leaf check. Before `61d2cae` the return sat after the
  bare-NUMS warning, so the old build dropped only the tap-leaf warning
  (see N-2).
- **Item 1, the checklist.** `create.rs` L3176-3180 sets `jade = false`
  when any warning starts "Jade cannot register this set", "Jade cannot
  sign this set's tap leaves" or equals "Jade cannot register any
  member of this set". L3262-3264 push `JADE_16` only when `jade`. So a
  `wsh()` set over 15 keys gets no "16 registrations" line. That logic
  was already there before `61d2cae`. The spec's new first exception
  matches it.
- **Item 2, the force-chunked path.** md-codec at `6cf6599`:
  `ChunkHeader` accepts count 1 (`chunk.rs` L38, `1..=64`), and
  `reassemble` takes a one-chunk set. `test_vectors.rs` L70 names
  `wsh_multi_chunked` as "a chunk-set-of-one". md-cli's `md encode
  --force-chunked` routes a fitting payload through `split`
  (`cmd/encode.rs` L127, L196). `mr`'s `upgrade::read_md1`
  (`crates/mr-codec/src/upgrade.rs` L122-176) reads a chunk set,
  checks it with `reassemble` and judges canonical bits with
  `pad_max` 7. `card::md1_card` (`card.rs` L847-860) prints one string
  whenever `wrap_payload` fits. `create.rs` L2958-2990 compares the
  canonical string sets, so strings that differ, with no P cause, read
  "its chunking". The path is reachable for an md1 that is fully
  fingerprinted and not path-convention (see I-3 for the
  path-convention case).
- **Item 3 and the build.** `kits.rs` `executor_only_plates`
  (L2390-2423) loops over seats `0..n`, which gives one line per seat
  in seat order, each line with its own executor and command. The §1a
  note is pushed once, after those lines (L2271-2283), and only when
  the kit `holds_seed && !card_note`. The note's plural form is
  "seat @0's and seat @1's keys (their `mk encode` lines)", from E56
  choice 29 (see I-1).
- **The test setup.** `mk1_seats` (L2377-2383) gives every kit, except
  an executor-mode heir's, a plate of each seat it holds no seed for.
  A helper holds no letters (spec L9993, `kits.rs` L249-255), so every
  helper's kit holds every seat's plate. Two seats with one executor
  can be built: a creator holding the seeds of two seats, an
  executor-mode heir and one helper, on a `--no-fingerprints` card.
  Two executors cannot (I-2).
- **Erratum.** L5086 now reads "(§7 Jade)", and no other "§6 Jade"
  remains in the spec. L5193-5194 still read "returns after the 15-key
  line" (see M-3).
- **Lost text.** Every removed line is kept, word for word, in its
  replacement: L5086's label, the §5c sentence end, the §7 parenthetical
  and the checklist exception. No structure is merged. The status entry
  keeps its blank `>` lines (L5609, L5669).
- **Style, every added line.**
  - Length: none is over 74 characters, counted with Python.
    L14668 (111) and L14672 (85) are older lines outside this diff.
  - No gendered pronoun.
  - No added line starts with a list marker.
  - Quotes and backticks balance in every hunk. The single quotes
    nest inside the erratum's double quotes.
  - Every new *default* gives a reason.
  - Short lines: see N-1.

## Important

**I-1. §1a's note has no several-seat form, and the fold calls it
"as written" while the build has invented one (E56 choice 29).**
L5644-5649 (item 3), L5997-6003 (§1a), L9718-9719 (§5c).

- §1a quotes the note only as "this kit's notes carry seat @<i>'s key
  (its `mk encode` line) beside its seed …". It adds "once, naming
  each such seat", but gives no text that names two seats.
- E56 choice 29 records the gap in its own words: "The spec gives the
  one-seat form only". The build prints "seat @0's and seat @1's keys
  (their `mk encode` lines)". For three seats, `named.join(" and ")`
  gives "seat @0's and seat @1's and seat @2's keys".
- The fold's item 3 is the ruling on several executor-only seats. Its
  test (two seats, "then the note once") pins no text. So the plural
  form stays an unratified build choice.

*Fix:* at L6001-6002, after "once, naming each such seat", add: "(two
or more: "seat @<i>'s and seat @<j>'s keys (their `mk encode` lines)",
the seats in seat order, the last joined by "and" and any others by
commas)". In item 3, after "§1a gives it no other place", add: "its
several-seat form, E56 choice 29's, is now §1a's text, with commas
before the last seat". Build impact (3) then adds a `kits.rs` change
(commas for three or more seats) and its test text: "this kit's notes
carry seat @0's and seat @2's keys (their `mk encode` lines) …". If the
owner prefers choice 29 as built ("and" throughout), quote that form
instead.

**I-2. "with one executor or several" cannot happen, and Build impact
(3)'s "with two" test cannot be built.**
L5640-5641, L9712-9713, L5662-5665.

- A seat is executor-only when exactly one kit holds its plate, that
  of a helper who is some heir's executor (§5c L9701-9702; E56 choice
  30; `executor_only_plates`).
- An executor must be a helper (`kits.rs` L424). A helper holds every
  seat's plate (spec L9631-9632, `mk1_seats`).
- So on a card with two helpers, every seat's plate is in at least two
  kits, and no seat is executor-only. Every executor-only line on a
  card names the same, single, helper.

*Fix:* in §5c (L9712-9713) and item 3 (L5640-5641), drop "with one
executor or several". Say instead: "(the same executor, the card's only
helper: a second helper's kit would hold a plate of every seat)". In
Build impact (3), make the tests read: "two seats whose only plate the
executor's kit holds (a creator holding both seats' seeds, an
executor-mode heir and one helper), on a `--no-fingerprints` card: two
lines in seat order, each with its own `mk encode` line, then the note
once; and with a second helper, no such line and no note".

**I-3. A force-chunked path-convention md1 gets a false cause in the
keep line, and the fold's test plan does not separate the two cases.**
L5634-5641 (item 2), L5656-5658 (Build impact (2)); §6 L13330-13336.

- `p_differs` (`upgrade.rs` L344-360) pushes "the path convention's
  flag, purpose number and rounds replace its origin paths (§3)"
  whenever `md1.convention` is `Some`.
- `create.rs` L2572 takes it into `bits_causes`. For a chunk set,
  `given != printed`, so the keep line becomes `BitsOnly` with that
  cause: "… only in its bits (the path convention's flag, …): either
  engraving re-mints the same card".
- But the printed md1 is P⁺, and P⁺ writes the paths out again
  (L13332-13336). Unchunked, the same md1 prints byte-identical and
  takes the general line. So the printed md1 differs from the given
  one only in its chunking, and the cause it names is not a difference
  at all.
- The spec's own rule (L13330-13331: "the P-against-input causes, or
  'its chunking' when the bits are equal") produces the same wrong
  text. P drops the paths, so the bits are not "equal" to the input.
- The fold reaches exactly this line from the CLI. Its "a
  path-convention md1 takes the general line" holds only for the
  unchunked md1.

*Fix:* at L13331, read "<the cause> being the P-against-input causes
but the path convention's (P⁺ writes those paths out again), or "its
chunking" when no other cause remains and only the strings differ".
In item 2, add: "a force-chunked path-convention md1 reads "(its
chunking)" too". In Build impact (2), add: "`create.rs` leaves the
convention cause out of `bits_causes` (`p_differs` keeps it for the
mr1 card's own report); CLI rows: a force-chunked md1 with and without
path-convention paths, both "(its chunking)", both with a Fingerprints
TLV on every seat (else `AddsFingerprints`)".

## Minor

**M-1. §7's edited parenthetical reads badly and names its lines
loosely.** L14647-14653; also L5619-5621.

- "the set-wide lines, the 15-key line, the bare-NUMS warning and the
  tap-leaf warning, still print" reads as a list of four, not a phrase
  and its gloss.
- One sentence uses two names for one line: "the more-than-15-keys
  line" (L14647) and "the 15-key line" (L14649). Above 15 keys, §7
  prints two lines: the other signers' caps line and the Jade line.
- "The set-wide lines (…)" reads as an exhaustive list. The key count
  and the caps line still print too.

*Fix:* replace L14648-14653's text after "of its members;" with:
"*default*, build readings of PR 50, item 1: the set-wide lines still
print, whichever apply, Jade's more-than-15-keys line, the bare-NUMS
warning and the tap-leaf warning among them, since each names a
different limit and one set may meet all three), **for every member**
of every slot at the first receivable epoch …". Reflow to 74
characters. In the status entry (L5619-5620), read "(Jade's
more-than-15-keys line, …)".

**M-2. The checklist edit does not use the citation the entry
promises.** L5612-5613 against L14678-14680.

- The entry says each item is "cited in the text as "build readings
  of PR 50, item <n>"".
- The new checklist exception cites only "journeys r6 J2 N2". It is
  part of item 1's decision.

*Fix:* read "(*default*, E51 fix-list; the first, *default*, journeys
r6 J2 N2, build readings of PR 50, item 1: a set Jade cannot register
needs no registration count)".

**M-3. The Build impact (8) erratum is a reading, not an edit, and its
third test names no template.** L5627-5633, L5193-5194.

- Item (8)'s label was changed in place ("now "(§7 Jade)" there"). Its
  Build impact text "reads" a new text that is not at L5193-5194,
  which still say "returns after the 15-key line". A reader of the PR
  50 entry alone sees the old instruction.
- The third test, "no '16 registrations' line", names no set. A `tr()`
  set over 15 keys already loses the line to the tap-leaf exception.

*Fix:* either edit L5193-5194 in place, or write "its Build impact (8)
… is to be read as …". Name the third test: "a `wsh()` set over 15
keys: no '16 registrations' line".

**M-4. The build-side records the fold contradicts are not listed for
amendment.** L5656-5665.

- E56's Build impact says "item (6) leaves the bits-only keep line with
  no CLI path". The `61d2cae` commit adds a TRACE row on that footing.
- E56 item 8 and choice 32 ("§6 prints that warning") and
  `policy.rs`'s comment "Spec §6 Jade" carry the mislabel the erratum
  fixes.

*Fix:* in Build impact (1), add: "E56 item 8, choice 32 and
`policy.rs`'s comment read §7". In Build impact (2), add: "E56's 'no
CLI path' and its TRACE row amended to the force-chunked row".

## Nit

**N-1. Short lines.**

- L5653-5655: "> *Template presets* (L14648 to L14653, L14675 to
  L14680). **Build" / "> impact** (fix-list" / "> thread, refugium
  build): …". *Fix:* join L5654 and L5655 into "> impact** (fix-list
  thread, refugium build): (1) as the erratum above", then rewrap the
  rest of the entry.
- L9719, "line. The line puts the seat's xpub". *Fix:* rewrap
  L9718-9723.
- L14653, "slot at the first". *Fix:* rewrap with the next line.
- L14681, "template and". *Fix:* rewrap with the next line.

**N-2. L5615-5618.**

- "not after the 15-key line, as built:" can be read as "the return
  after the 15-key line was as built".
- "would drop the bare-NUMS and tap-leaf warnings" holds only for a
  return placed at once after the Jade line. The pre-`61d2cae` build
  returned after the bare-NUMS warning and dropped only the tap-leaf
  warning (E56 choice 32).

*Fix:* "by returning after the tap-leaf check, as `61d2cae` builds
it, not after the 15-key line, as the PR 50 entry said: there it
would drop the tap-leaf warning, and the bare-NUMS warning too if
printed later, of a set over 15 keys".

**N-3. Line cites.**

- §1a's note starts at L5997, not L5998.
- The §7 parenthetical starts at L14647, not L14648.
- §3's cite starts at L6689, "Every md1 card `mr` prints outside
  `create`", whose list does not name `upgrade`. "Which form" is at
  L6694.

*Fix:* cite "§1a (L5997 to L6003)", "§7 *Template presets* (L14647 to
L14653, …)" and "§3 (L6694 to L6703)".

**N-4. L9718, "§1a's note, where the kit carries it (below)".** §1a is
at L5997, above §5c. "(below)" means the sentence later in this item
("the creator's kit notes then carry §1a's note"). *Fix:* "§1a's note,
where the kit carries it (as this item says below), prints once, after
the last such line".
