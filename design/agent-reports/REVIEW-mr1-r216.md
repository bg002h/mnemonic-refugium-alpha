# REVIEW-mr1-r216: fold of review r215 (875925ef, after 7acd5096)

Counts: 0 / 1 / 1 / 7

Scope: `git diff 9d820cdd HEAD -- design/SPEC_refugium_mr1.md`, HEAD
875925ef. The review focuses on 875925ef, the fold of r215. The build
was read at `61d2cae` (`crates/mr-codec/src/upgrade.rs` `read_md1`,
`admit`, `payload`, `p_differs`; `crates/mr-codec/src/card.rs`
`convention_path_decl_at`, `resolved_paths`, `convention_form`,
`md1_card`; `crates/mr-cli/src/create.rs` L2572, L2955-2993,
L3169-3182; `crates/mr-codec/src/kits.rs` L2264-2283;
`crates/mr-cli/src/create/policy.rs` `signer_prints`). md-codec was
read at `6cf6599` (`chunk.rs` `split_with`, `reassemble_with_opts`;
`origin_path.rs` `PathDecl::read`) and md-cli at `43ea8ea`
(`cmd/encode.rs` `mint_md1_cards`).

## Facts verified

- **r215 dispositions.**
  - I-1 is folded: §6 L13397-13412, status L5644-5653, Build impact
    (2) L5679-5696. The fold over-narrows "its chunking" (I-1 below).
  - M-1 is folded at §1a L6055-6062 and status L5664-5670.
  - M-2 is folded at §7 L14719-14724 and status L5620-5623.
  - M-3 is folded at L5710-5711.
  - N-1 is folded: L14751-14757 rewrapped. N-2 is folded at
    L9773-9775. N-3 is folded at L13405.
- **The keep line at `61d2cae`, per input class.** `bits_causes`
  (create.rs L2572) is `p_differs(&u.input, &u.md1, false)`.
  `p_differs` pushes the convention cause whenever
  `md1.convention.is_some()` and the non-canonical cause when
  `!input.canonical`. L2981-2989 gives no cause for equal string sets,
  "its chunking" for unequal sets with no other cause, and otherwise
  `bits_causes`. Under the fold's rule:
  - Single string, no convention, canonical: `payload` returns the
    descriptor unchanged, so the strings are identical and the general
    line stands. Correct.
  - Single string, non-canonical bits: the printed strings are
    canonical, so they differ. The cause is the non-canonical one.
    Correct.
  - Single string, path convention, as `md` mints it (no TLV,
    `Divergent` for n > 1, `Shared` for n = 1): `with_convention_paths`
    writes the same declaration (`convention_path_decl_at`), so
    `payload` equals `md1.descriptor`. The strings are identical and
    the general line stands. Correct.
  - Single string, path convention in an OriginPathOverrides TLV:
    `payload` drops the TLV, so it differs, and the path cause is kept.
    Correct.
  - Single string, OriginPathOverrides TLV, no convention: `payload`
    keeps the TLV, so the strings are identical. Correct.
  - Chunk set whose payload fits one string: `md1_card` prints one
    string (`wrap_payload`). "its chunking" is given, beside any other
    cause. Correct.
  - Chunk set too big for one string, sliced as md-codec's `split`
    slices it, no other cause: `split_unadmitted` slices it the same
    way, and the chunk-set id comes from `compute_md1_encoding_id` of
    the same descriptor. So the strings are identical. Correct.
  - Chunk set too big for one string, with another cause: the bytes
    differ, so the strings differ, and that cause is named. Correct.
  - Chunk set too big for one string, sliced otherwise: **no cause**
    (I-1).
  - A single string too big for one string cannot exist. A P⁺ larger
    than the given payload cannot arise either: the TLV form is
    strictly larger than the `Divergent` form it is rewritten to. So
    a given single string is never printed as a chunk set.
  - With fingerprints added, `printed_md1` gives the added-fingerprints
    line whatever the causes. §6 says so (L13384-13387).
- **The narrowing to "a chunk set that the printed md1 gives as one
  string" is right for every input `md` mints.** A large payload is
  sliced identically both ways (`split_with`: ⌈bytes · 8 / 320⌉
  chunks, `bytes_per_chunk` = ⌈len / count⌉), and the chunk-set id is
  derived. So "its chunking" would otherwise be a false cause beside
  a TLV or non-canonical cause. The one exception is I-1.
- **Build impact (2) against the code.** The description is exact for
  what it covers:
  - `bits_causes` is at L2572.
  - The empty-causes fallback is at L2985-2986.
  - `payload(md1, None, network)` against `md1.descriptor` isolates
    the convention rewrite. `payload` changes nothing else when `add`
    is `None`.
  - `input.chunked` is `Md1Input::chunked`.
  - It leaves undefined what the line prints when the strings differ
    and no cause remains. That is the I-1 case.
- **§7 Jade at `61d2cae`.** `signer_prints` pushes, in order:
  - the key count, always;
  - the caps line and "Jade cannot register this set", both only
    above 15 keys;
  - the bare-NUMS warning;
  - the tap-leaf warning, then returns;
  - then returns above 15 keys.

  So a `tr()` set over 15 keys with a bare NUMS key and a tap leaf
  prints all three. A bare-NUMS `tr()` with no tap leaf never reaches
  the check. Its only key would be the internal NUMS point, which
  gives it no spending path, and "Rows must yield valid members"
  refuses it (L8369-8370). A bare-NUMS set over 15 keys therefore
  holds its keys in tap leaves, so the example meets all three
  limits, but only implicitly (N-2).
- **The closing checklist.** create.rs L3176-3180 drops the Jade
  registration line on any of the three warnings, as §7 L14746-14751
  says.
- **§1a against kits.rs.**
  - `kits.rs` L2274-2283 prints today "seat @0's and seat @1's keys
    (their `mk encode` lines) beside its seed". Build impact (3)
    quotes this correctly as the text to change.
  - The one-, two- and three-seat sentences in Build impact (3) match
    §1a's quoted form word for word, once §1a's "…" is filled from its
    one-seat tail.
  - Executor-only seats are exactly the creator's own seed seats. The
    creator's kit holds a plate of every seat it holds no seed for, so
    no other seat is executor-only. So "the seeds that fill them" has
    its referent.
- **§5c single-helper clause (L9773-9775).** True. With two helpers
  every seat has at least two holders, since `mk1_seats` gives each
  helper a plate of every seat. The wording differs from E56's
  amendment (N-4).
- **Status entry against 7acd5096.** No content is lost. Each changed
  clause is either replaced by r215's fix or extended:
  - (1) now carries r215 M-2's list form.
  - (2) replaces "leaves out the path convention's cause" with the
    TLV rule and the chunking rule.
  - (3) adds the full note texts, the one-seat test, and the E56
    choice 29 and 30 amendments.
  - The review counts add r215's "0 / 1 / 3 / 3".
- **Cites (L5664-5667), against the current file.** Each one checks
  out:
  - L5086: "(§7 Jade)".
  - L5193-5194: PR 50 Build impact (8).
  - §1a L6049-6062: the note and its several-seat form.
  - §3 L6753-6762: "Which form".
  - §5c L9771-9779: the several-seats sentences.
  - §6 L13365-13412: from "The kept md1" to the end of the edited
    sentence.
  - §7 L14717-14724 and L14746-14751.
  - `create.rs` L3176-3180, L2572 and L2985-2986 match `61d2cae`.
- **Style, every added line.** Each check was run with Python.
  - Length: no added line is longer than 74 characters. Lines 13345,
    13350, 14739 and 14743 are longer, but they are older and outside
    the fold.
  - No gendered pronoun.
  - No added line starts with a list marker.
  - Backticks, double quotes and parentheses balance in each edited
    paragraph.
  - Every new *default* gives a reason.
  - The file ends in a newline.
  - Short lines: see N-5.

## Important

**I-1. With the fold's rule, a chunk set too big for one string that
is sliced other than as `split` slices it gets no cause at all. The
old fallback named it correctly.**
§6 L13403-13405; status L5650-5651; Build impact (2) L5683-5685.

- `chunk::reassemble` checks the per-chunk BCH and the header
  consistency (version, id, count, contiguous indices), and it checks
  the derived chunk-set id. It does not check that `count` is
  ⌈bytes · 8 / 320⌉, or that the chunks are byte-sliced evenly
  (`reassemble_with_opts` concatenates whatever bytes each chunk
  holds).
- So consider a chunk set of a large, canonical payload with three
  chunks where `split` writes two, or with uneven slices. md-codec and
  `read_md1` read it, `canonical` is true, and the bytes are equal.
  But `md1_card` prints `split_unadmitted`'s slicing, so the strings
  differ.
- With no other cause and the printed md1 not one string, §6 gives no
  cause. The new code, which drops "its chunking" as the fallback for
  no causes (L5684-5685), reaches `printed_md1("")` with an empty cause.
  That is `PrintedMd1::Same`: the general line, "keep only the (0, 0)
  md1 card printed above". It tells every kit to engrave anew,
  although either engraving re-mints the same card. That is the very
  case the fold's own guard *default* (L5691-5692) forbids.
- At `61d2cae`, L2985-2986 named this "its chunking", which is
  correct. The fold regresses it.
- How this is reached: no current `md` mint gives it, since md-cli's
  `mint_md1_cards` always slices through `split`. It needs hand-made
  bits, or an encoder that sliced otherwise. That is the same class as
  r215 I-1 and the fold's guard rows.
- Wherever the strings differ and no cause remains, the bytes are
  equal and the chunk-set id is derived. So the difference can only
  be the chunking.

*Fix:*

- **§6:** at L13403-13404, read: "its chunking" when the given md1 is
  a chunk set and either the printed md1 gives it as one string or no
  other cause remains (a chunk set sliced other than as md-codec's
  `split` slices it), beside any other cause".
- **Status (2):** at L5650-5651, read the same.
- **Build impact (2):** at L5683-5685, read: "pushes "its chunking"
  exactly when `input.chunked` and either the printed md1 is one
  string or no other cause remains". Add a library row on hand-made
  bits: a chunk set of a payload too big for one string, sliced into
  one chunk more than `split` writes, reads "(its chunking)", not the
  general line.

## Minor

**M-1. §6's form test names only the OriginPathOverrides TLV, but the
code compares the whole payload.**
§6 L13397-13399; status L5647-5648; Build impact (2) L5679-5682 and
L5692-5695.

- One more hand-made form is rewritten: a one-seat md1 whose
  convention path sits in a `Divergent` declaration.
  - md-codec reads it: `PathDecl::read` gives `Divergent(vec![p])`
    when the divergent bit is set, and re-encodes it the same way, so
    `canonical` is true.
  - `convention_path_decl_at` writes `Shared` for n = 1. So `payload`
    differs from the descriptor, and the code keeps the path cause.
- That is correct: the strings differ, and the cause is true. But §6's
  parenthetical "(an OriginPathOverrides TLV)" reads as the only such
  form. The library row tests only the TLV.

*Fix:*

- **§6:** at L13398-13399, read "(an OriginPathOverrides TLV, or a
  one-seat path in a divergent declaration)".
- **Status (2):** mirror this at L5647-5648.
- **Build impact (2):** add the one-seat `Divergent` form as a second
  library row beside the TLV row.

## Nit

**N-1. §1a's joining rule reads awkwardly.** L6058-6059. "a comma
between each two but the last two, which "and" joins" makes the
reader work out that "each two" means each adjacent pair. It is also
silent on a comma before "and". *Fix:* read "the seats in seat order,
a comma between each pair but the last, which "and" joins with no
comma, as in "the keys of seats @0, @1 and @2"". Mirror this in status
L5666-5667 ("a comma between each two seats but the last two, which
"and" joins").

**N-2. The §7 example leaves its tap leaf implicit.** L14723-14724.
"a `tr()` set over 15 keys with a bare NUMS key" meets the tap-leaf
limit only because its keys must sit in leaves. A key-path-only
tr(NUMS) has no spending path and is refused (L8369-8370). *Fix:*
read "a `tr()` set over 15 keys with a bare NUMS key, whose keys all
sit in its tap leaves". The status erratum's test text (L5636) already
names "a tap leaf".

**N-3. "always" holds only inside its scope.** L14720-14721; status
L5620-5621. The caps line prints only above 15 keys (`signer_prints`:
`if keys > 15`). In both places the parenthetical sits under the
more-than-15-keys case, so "always" is true there. Read alone, it
claims more than the code does. *Fix:* read "the key count, and the
other signers' caps line that every set over 15 keys gets, always".

**N-4. "the card's only helper" does not match E56's amendment.**
§5c L9774 and status L5661 read "the card's only helper". Build
impact (3) L5711 amends E56 choice 30 to "the run's only helper". §5c
itself scopes helpers to the run: "<helper> must be a helper role of
the same run" (L9745). *Fix:* read "the run's only helper" at L9774
and L5661.

**N-5. A ragged line was added.** L13412, "its bits" was printed for
an identical md1). For an" (53 characters). The unchanged line after
it is full. *Fix:* rewrap L13411-13413.

**N-6. The keep line's cause texts.** Build impact (2), L5679-5685.
These are adjacent to the fold, partly older.

- The kept non-canonical cause is `p_differs`'s text, "its bits are
  not md-codec's canonical encoding of its payload (e.g. a
  non-minimal varint), and P is". Inside the keep line it prints
  "only in its bits (its bits are not … , and P is)". The trailing
  "and P is" has no sense there.
- The new path cause nests "(§3)" inside the line's parentheses and
  shows "P⁺" to the user.
- Neither §6 nor Build impact (2) orders "its chunking" against the
  other causes, and a CLI row and the manual will quote that order.

*Fix:* in Build impact (2), give the keep line its own non-canonical
text, "its bits are not md-codec's canonical encoding of its payload".
Say that "its chunking" comes last, after "; ". Optionally, word the
path cause without "P⁺": "its origin paths are written out in full
(§3)".

**N-7. "those paths" has no antecedent.** L13398. In "the path
convention's only when P⁺ writes those paths in another form", the
nearest noun is "the path convention's [cause]". *Fix:* read "the
path convention's only when P⁺ writes the seats' origin paths in
another form than the given md1 does".
