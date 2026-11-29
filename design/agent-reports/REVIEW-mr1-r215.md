# REVIEW-mr1-r215: fold of review r214 (7acd5096, after b2b1bb97)

Counts: 0 / 1 / 3 / 3

Scope: `git diff 9d820cdd HEAD -- design/SPEC_refugium_mr1.md`, HEAD
7acd5096. The review focuses on 7acd5096, the fold of r214. The build
was read at `61d2cae` (`crates/mr-codec/src/upgrade.rs`, `card.rs`,
`kits.rs`, `crates/mr-cli/src/create.rs`, errata E56 choices 16 to 32).
md-codec was read at `6cf6599` in descriptor-mnemonic.

## Facts verified

- **r214 dispositions.**
  - I-1 is folded: §1a L6028-6031, status L5658-5662 and Build
    impact (3). The tail of the new form is wrong (M-1).
  - I-2 is folded: §5c L9740-9744 and status L5654-5656.
  - I-3 is folded as r214 proposed, but r214's fix was itself
    incomplete (I-1 below).
  - M-1 is folded, with a new count mismatch (M-2).
  - M-2, M-3, N-2 and N-3 are folded. All the cites at L5663-5665
    check out against the current line numbers.
  - M-4 is folded, except for E56 choice 29 (M-3).
  - N-1 is mostly folded (see N-1). N-4 is folded at L9747.
- **The executor-only claim holds.**
  - The spec says it twice. L9659-9660: "a helper's kit holds an mk1
    plate of every seat". L9715-9716: "a helper's kit already holds
    the card and an mk1 plate for every seat, and no seed".
  - The build agrees. `mk1_seats` (kits.rs L2377-2383) gives every
    kit except an executor-mode heir's every seat it holds no seed
    for, and a helper holds none.
  - `executor_only_plates` needs exactly one holder, and that holder
    must be a helper who is some heir's executor. So a second helper
    makes every seat's holder count at least 2. The executor is the
    only helper, and every line names that helper.
- **The tests can be built.** Take a creator holding the seeds of
  seats @0 and @1, an executor-mode heir on seat @2 and one helper,
  on a `--no-fingerprints` card with no Pubkeys TLV.
  - The creator's kit holds no plate of @0 or @1. The heir's kit
    holds none. The helper holds both.
  - So @0 and @1 are executor-only. Seat @2's plate is in the
    creator's kit too, so @2 is not.
  - The three-seat test (creator on @0 to @2, heir on @3) builds the
    same way.
  - A second helper adds a holder for every seat, so it gives no
    line and no note.
- **The keep line at `61d2cae`.**
  - The causes:
    - `create.rs` L2572 builds `bits_causes` from
      `p_differs(&u.input, &u.md1, false)`.
    - `p_differs` (upgrade.rs L344-360) pushes the convention cause
      whenever `md1.convention.is_some()`, and the non-canonical
      cause when `!input.canonical`.
    - L2974-2990 compares the canonical string sets. Equal sets give
      the general line. Unequal sets give "its chunking" when
      `bits_causes` is empty, and otherwise `bits_causes`.
  - Why an unchunked md1 from `md` takes the general line:
    - `md` mints a path-convention md1 with
      `descriptor_route.rs` L192, which sets
      `origin_path_overrides: None`.
    - P⁺ is `payload()`: `with_convention_paths` writes `Divergent`
      paths for n > 1 and `Shared` for n = 1, and drops the
      overrides TLV.
    - So that md1, unchunked, prints byte-identical to the given one
      and takes the general line. This answers question 2 of the
      brief: the P bits differ, but the strings do not.
  - With the fold's rule, a force-chunked md1, with or without the
    convention, reads "(its chunking)", which is correct.
  - The coin type cannot differ: `admit` refuses a convention coin
    other than the network's (upgrade.rs L252-262).
  - The chunk-set id is derived (`derive_chunk_set_id`), so a payload
    that is chunked both ways prints the same strings.
- **Status entry against b2b1bb97.** No content is lost.
  - Each removed clause is either kept, corrected by an r214 finding,
    or retired on purpose:
    - "A test-plan note only; no spec text changes" is retired, now
      that §6 changes.
    - "with one executor or several" and "with two" are retired by
      I-2.
    - "§1a gives it no other place" is retired by I-1.
  - The manual lockstep now covers (2) too, which is right.
- **Style, every added line.**
  - Length: the longest is 74 characters, counted with Python.
  - No gendered pronoun.
  - No added line starts with a list marker.
  - Backticks and double quotes balance in every edited paragraph.
  - Every new *default* gives a reason.
  - The file ends in a newline.
  - Short lines: see N-1.

## Important

**I-1. With the fold's rule, a hand-made path-convention md1 whose
paths sit in an OriginPathOverrides TLV gets the false cause "(its
chunking)".**
§6 L13365-13374; status L5644-5647; Build impact (2) L5669-5675.

- `card::resolved_paths` reads paths through `expand_per_at_n`, which
  applies the overrides TLV. So `convention_form` is `Some` for an md1
  whose convention paths sit in the TLV, for example a `Shared` decl
  holding @0's path and overrides for the other seats.
- md-codec decodes that md1. It is canonical (its own re-encode is
  identical), and it need not be chunked.
- `payload()` rewrites it as a `Divergent` decl with no TLV. So the
  printed strings differ from the given ones.
- Once `create.rs` drops the convention cause, `bits_causes` is
  empty, and L2985-2986 prints "only in its bits (its chunking)". The
  md1 was never chunked.
- The spec's ground, "P⁺ writes those paths out again, so that cause
  names no difference" (L13366-13367, L5646-5647), is false here:
  P⁺ writes them out in another form.
- §6's own "prints byte-identical to the given one" (L13372) also
  holds only for an md1 whose paths are written as P⁺ writes them.
- How this is reached: no `md` mint gives this md1, since md-cli sets
  the TLV to `None`. It comes only from hand-made bits, the class the
  fold keeps a guard row for at L5676-5678.
- Related: a chunked md1 that also has another cause (for example
  non-canonical bits in a chunk set) names only that cause. That is
  true but incomplete.

*Fix:*

- **§6:** at L13365-13369, read: "<the cause> being the
  P-against-input causes, but the path convention's only when P⁺
  writes those paths in another form than the given md1 (an
  OriginPathOverrides TLV; *default*, build readings of PR 50, item
  2, review r214 I-3, r215 I-1: P⁺ writes those paths out again, so
  that cause otherwise names no difference), with "its chunking" for a
  given chunk set, alone when no other cause remains".
- **Its tail:** at L13372, read "prints byte-identical to the given
  one when its paths are written as P⁺ writes them".
- **Build impact (2):**
  - Have `create.rs` keep the convention cause only when `payload(md1,
    None, network)` differs from `md1.descriptor`. Reword that cause
    for the keep line: "its origin paths are written as P⁺ writes
    them (§3)".
  - Have it push "its chunking" exactly when `input.chunked`, and not
    as the empty-causes fallback.
  - Add a library row on hand-made bits: a convention md1 with its
    paths in an OriginPathOverrides TLV, unchunked, does not read "its
    chunking".
- **Status item (2):** add one clause: "a path-convention md1 whose
  paths sit in an OriginPathOverrides TLV keeps a path cause (review
  r215 I-1)".

## Minor

**M-1. §1a's several-seat note keeps the one-seat tail "beside its
seed", and gives the joining rule only by example.**
L6023-6031, status L5658-5662, Build impact L5681-5688.

- Through its "…", the several-seat quote takes the one-seat tail. It
  then prints "the keys of seats @0 and @1 (their `mk encode` lines)
  beside its seed". `kits.rs` at `61d2cae` prints "beside its seed"
  for the plural too.
- The creator may hold two seeds. With several keys the singular "its
  seed" has no clear antecedent.
- The form gives "@0, @1 and @2" as fixed numbers, not placeholders.
  It leaves the two-seat form and the separators for four or more to
  be inferred. Only the Build impact test quotes the two-seat form.
- The note is consistent with §5c (once, after the last line) and with
  the test list.

*Fix:* at L6028-6031, read: "for two or more seats it reads "this
kit's notes carry the keys of seats @<i> and @<j> (their `mk encode`
lines) beside the seeds that fill them, which lets …", the seats in
seat order, a comma between each two but the last two, which "and"
joins". The full printed sentences are then:

- one seat: "this kit's notes carry seat @0's key (its `mk encode`
  line) beside its seed, which lets a thief of this kit test
  passphrase guesses offline: use a strong passphrase and never store
  it with the kit"
- two seats: "this kit's notes carry the keys of seats @0 and @1
  (their `mk encode` lines) beside the seeds that fill them, which
  lets a thief of this kit test passphrase guesses offline: use a
  strong passphrase and never store it with the kit"
- three seats: "this kit's notes carry the keys of seats @0, @1 and
  @2 (their `mk encode` lines) beside the seeds that fill them, which
  lets a thief of this kit test passphrase guesses offline: use a
  strong passphrase and never store it with the kit"

"the seeds that fill them" also reads correctly when one seed fills
both seats. Add the tail to Build impact (3)'s text and its test
quote (L5683, L5688).

**M-2. §7's reason counts three lines, but its list now names five,
and one of them is no limit.** L14681-14685; status L5620-5623.

- The fold added "the key count, the other signers' caps line" to
  r214's suggested list. The reason still says "each names a
  different limit, and one set may meet all three".
- The key count names no limit.
- The list also still follows "whichever apply," with only a comma,
  which r214 M-1 flagged.

*Fix:* at L14681-14685, read: "the set-wide lines still print (the
key count and the other signers' caps line always, and whichever
apply of Jade's more-than-15-keys line, the bare-NUMS warning and the
tap-leaf warning, since each of those three names a different limit
and one set may meet all three)". Mirror this at L5620-5623. Reflow
to 74 characters.

**M-3. E56 choice 29 is not listed among the build records to
amend.** L5680-5684.

- Build impact (3) changes the text E56 choice 29 records.
- Build impact (1) and (2) list their E56 and TRACE amendments by
  name. Item (3) does not: choice 29 still says "The spec gives the
  one-seat form only".
- Choice 30 ("of a helper that is some heir's executor") stays
  correct, but now reads loosely beside "the card's only helper".

*Fix:* at L5684, after "one seat keeping …", add: "; E56 choice 29
amended to the new form, and choice 30 to read "the run's only helper,
some heir's executor" (review r215 M-3)".

## Nit

**N-1. A short line is left.** L14713 "nothing on the card beyond its
template and" (45 characters). It is r214 N-1's L14681, still ragged
after the rewrap. *Fix:* rewrap L14711-14716.

**N-2. Two parentheticals stand back to back.** L9742-9744: "(the
same executor in every line, the card's only helper: a second
helper's kit would hold a plate of every seat) (*default*, …)". *Fix:*
write the first as a clause: "…, with no merged form, and the same
executor in every line, the card's only helper, since a second
helper's kit would hold a plate of every seat (*default*, …)".

**N-3. "(review r197 M-3)" has moved onto the new example.**
L13368-13370. r197 M-3 is cited after "as for a force-chunked md1 with
or without the path convention", so it seems to cite that example. It
cited the chunking rule. *Fix:* place it after "only the strings
differ", before ", as for a force-chunked md1".
