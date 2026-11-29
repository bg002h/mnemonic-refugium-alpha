# REVIEW-mr1-r217: fold of review r216 (20c9825e, after 875925ef)

Counts: 0 / 0 / 2 / 4

Scope: `git diff 9d820cdd HEAD -- design/SPEC_refugium_mr1.md`, HEAD
20c9825e. The review focuses on 20c9825e, the fold of r216. The build
was read at `61d2cae` (`crates/mr-codec/src/upgrade.rs` `Md1Input`,
`read_md1`, `payload`, `p_differs`; `crates/mr-cli/src/create.rs`
L2572, L2955-2993, `printed_md1` L3544-3552, `fps_added` L2358).
md-codec was read at `43ea8ea` (`chunk.rs` `split_with`,
`reassemble_with_opts`; `codex32.rs` `unwrap_string`).

## Facts verified

- **r216 dispositions.** Every item is folded.
  - I-1: §6 L13428-13431, status L5650-5653, Build impact (2)
    L5690-5692, with the library row at L5713-5715.
  - M-1: §6 L13421-13422, status L5648-5649, the second library row
    at L5711-5712.
  - N-1: §1a L6079-6080 and status (3).
  - N-2: §7 L14754-14755.
  - N-3: §7 L14750-14751 and status L5618-5619.
  - N-4: §5c L9796.
  - N-5: L13440-13442 rewrapped.
  - N-6: the texts and order at §6 L13419-13427, status L5657-5663,
    Build impact (2) L5693-5702.
  - N-7: L13420-13421.
- **The keep line under the new rule, per input class.** Here P⁺ is
  `payload(md1, add, network)`. "Path cause" means
  `payload(md1, None, network) ≠ md1.descriptor`. The added-fingerprints
  line wins whenever `fps_added` (`printed_md1`, L3545).
  - Single string, any path form, canonical, no fingerprints added:
    the strings are identical, so the general line. Correct.
  - Single string, non-canonical: "(its bits are not …)". True.
  - Single string, path convention in an OriginPathOverrides TLV, or a
    one-seat path in a `Divergent` declaration: "(its origin paths are
    declared in another form)", with "; its bits are not …" if also
    non-canonical. True.
  - Single string, TLV and no convention: `payload` keeps the TLV, so
    the strings are identical and the general line prints. Correct.
  - Chunk set whose payload fits one string, as `md encode
    --force-chunked` mints it, with or without the convention: "(its
    chunking)". With a hand-made path form or non-canonical bits, the
    cause list is that cause or those causes, then "; its chunking".
    True.
  - Chunk set too big for one string, cut as `split` cuts it, no other
    cause: the bytes and chunk-set id are equal (`reassemble` checks
    the derived id), so the strings are identical and the general line
    prints. Correct.
  - Chunk set too big, cut as `split` cuts it, with a path or
    non-canonical cause: that cause, and no "its chunking". If P⁺
    shrinks to one string (TLV to declaration), "its chunking" is
    added. True.
  - Chunk set too big, cut otherwise, no other cause: "(its
    chunking)". True; this is r216 I-1's row.
  - Chunk set too big, cut otherwise, with another cause: that cause
    only. The causes given are true, but the chunking difference is
    left out (M-1).
  - Chunk set with non-zero bits in a chunk's codex32 padding, or one
    surplus symbol, otherwise as `split` writes it: `read_md1` reads
    `count = (n - 37) / 8` bytes per chunk and drops the rest.
    `unwrap_string` and `reassemble` do not check those bits. So
    `canonical` is true, the bytes are equal and the strings differ.
    The line gives "(its chunking)", which the parenthetical "(a chunk
    set sliced other than as … `split` slices it)" does not describe
    (N-1).
  - No unchunked input with equal causes and unequal strings exists.
    For a single string, `canonical` covers the padding (pad_max 4 over
    the symbol-aligned count). So dropping the catch-all for unchunked
    input loses nothing.
  - With fingerprints added: the added-fingerprints line, whatever the
    causes. Correct, and §6 says so (L13388-13391, L13406-13409).
- **The path cause's text (question 2).** It is true for both
  hand-made forms. `payload` replaces the declaration with
  `convention_path_decl_at` and drops `origin_path_overrides`. The TLV
  form and the one-seat `Divergent` form both get a different
  declaration, and nothing else in the payload changes when `add` is
  `None`. The text leaves out what the form is compared with (N-2).
- **Leaving out "a Fingerprints TLV is added" (question 3).** Right.
  - §6 L13388-13391: where the printed md1 "differs … in what it
    declares (`upgrade` added fingerprints …), each kit engraves the
    printed one".
  - L13406-13409: that case's tail is the added-fingerprints sentence.
  - The bits-only tail (L13409-13413) applies only "when it differs
    only in its bits".
  - The code agrees. `bits_causes` passes `false` (L2572), and
    `printed_md1` returns `AddsFingerprints` before it reads the
    causes.
  - So the cause could never print, and listing it would contradict
    the line it sits in.
- **§6, status and Build impact (2) agree (question 4).**
  - The condition: §6 L13428-13431 and status L5650-5653 read the
    same. Build impact's `input.chunked && (printed one string ||
    bits_causes empty)` is the same test, but it leaves the
    strings-differ guard implicit (N-3).
  - The texts and order: identical in §6 L13423-13428, status
    L5658-5660, and Build impact L5695-5698.
  - The old texts quoted in Build impact (2) match `p_differs`
    character for character.
  - The library rows are the TLV row, the one-seat `Divergent` row,
    and the chunk-set row that cuts one chunk more than `split` (beside
    the earlier non-canonical guard row). Each matches §6.
  - The worked example at L5699-5702 does not hold for every chunk set
    (M-2).
- **§7, §5c and §1a (question 5).**
  - §7 L14750-14751 now scopes the caps line to sets over 15 keys, as
    `signer_prints` does.
  - The added clause, "whose keys all sit in its tap leaves", is true.
    Its antecedent reads awkwardly (N-4).
  - §5c L9796, "the run's only helper", is true. Only a helper can be
    an executor (L9766-9767), and a second helper's kit holds a plate
    of every seat.
  - §1a L6079-6080 reads clearly: "a comma between each pair but the
    last, which "and" joins with no comma".
- **The status entry against 875925ef (question 6).** No content is
  lost.
  - "`p_differs` keeping its own text" became "which keeps its own".
  - "never as the fallback" became "in place of the fallback".
  - The single TLV row became two rows, the second added.
  - The r216 cites and counts are added.
- **Cites, against the current file.** Each one checks out:
  - L5086: "(§7 Jade)".
  - L5193-5194: PR 50 Build impact (8).
  - §1a L6071-6084: the note and its several-seat form.
  - §3 L6775-6784: "Which form".
  - §5c L9793-9801: the several-seats sentences.
  - §6 L13387-13442: from "(destroyed). **The kept md1**" to "an
    identical md1)".
  - §7 L14747-14755 and L14777-14782.
  - `create.rs` L2572, L2985-2986 and L3176-3180 match `61d2cae`.
- **Style.** Each check was run with Python over every line the fold
  added.
  - Length: no added line is longer than 74 characters.
  - No gendered pronoun.
  - No added line starts with a list marker.
  - Backticks, double quotes and parentheses balance in each edited
    paragraph: status L5610-5742, §1a L6021-6094, §5c L9747-9820, §6
    L13370-13479 and §7 L14631-15572.
  - Every new *default* gives a reason.
  - The file ends in a newline.
  - Short lines: L5631, L5689, L5690, L5706 and L13423 run 56 to 63
    characters. Each is followed by a code span or a long word that
    would push the line past 74, so none is ragged.

## Minor

**M-1. A chunk set too big for one string, cut other than as `split`
cuts it, that also has a path or non-canonical cause, gets no "its
chunking". The *default*'s own reason says the chunking is named
"whatever else differs".**
§6 L13428-13435; status L5650-5657; Build impact (2) L5690-5691.

- The causes printed are true, and the action ("either engraving
  re-mints the same card") is right. So the line is incomplete, not
  false.
- But the rule contradicts the reason given for it in two places:
  - §6 L13434-13435: "the chunking is a difference whatever else
    differs";
  - status L5657: "the chunking is a difference whatever else differs".
- The rule names the chunking beside another cause only when the
  printed md1 is one string.
- The same holds for a chunk set with non-zero chunk padding and
  another cause (N-1).
- The "no other cause" disjunct is a stand-in for the real test:
  "the given strings are not the ones `split` would frame from the
  given bits". Once another cause is present, that stand-in no longer
  holds.

*Fix (preferred, exact):*

- **§6 L13428-13431:** read "and last "its chunking", when the given
  md1 is a chunk set and either the printed md1 gives it as one string
  or its strings are not the ones md-codec's `split` frames from its
  own bits (⌈bytes · 8 / 320⌉ chunks of ⌈bytes / count⌉ bytes, each
  chunk's padding zero), beside any other cause".
- **Status L5650-5653:** read the same.
- **Build impact (2) L5690-5692:** read "`read_md1` records whether a
  chunk set's strings are those `split`'s framing gives its own bytes
  (`Md1Input::split_framed`: the count, each chunk's byte length, zero
  padding in each chunk string), and the line pushes "its chunking",
  last, when `input.chunked && (printed one string ||
  !input.split_framed)`".
- **Library row:** a big chunk set cut into one chunk more than
  `split` makes, with its paths in an OriginPathOverrides TLV, reads
  "(its origin paths are declared in another form; its chunking)".
- This subsumes the old "no other cause remains" disjunct. With equal
  bytes and the derived chunk-set id, unequal strings imply
  `!split_framed`.

*Fix (minimal):* keep the rule and make the reason match it.

- **§6 L13434-13435:** read "and the chunking is a difference whatever
  else differs when the printed md1 is one string; a chunk set printed
  as a chunk set is named for its chunking only when nothing else
  explains the difference (*default*: its causes stay true and its
  action the same)".
- **Status L5657:** mirror this.

**M-2. Build impact (2)'s worked example holds only when the payload
fits one string.** L5699-5702.

- The example reads: "so a chunk set of non-canonical bits prints
  "…(its bits are not md-codec's canonical encoding of its payload;
  its chunking): …"".
- Under the rule, a big chunk set of non-canonical bits prints its
  chunks again, and its non-canonical cause is "another cause". So its
  line is "(its bits are not … payload)" alone.
- A CLI or manual row copied from the example would assert a false
  line.
- The non-canonical guard row (L5706-5709) also quotes no expected
  text.

*Fix:*

- Read "so a chunk set of non-canonical bits whose payload fits one
  string prints "; it differs …"".
- Make that the non-canonical guard row's expected text.
- Add a row for a big chunk set of non-canonical bits, cut as `split`
  cuts it, reading "(its bits are not md-codec's canonical encoding of
  its payload)".
- Under M-1's preferred fix, the same big row cut otherwise would also
  read "; its chunking".

## Nit

**N-1. The parenthetical does not cover the whole class that "its
chunking" alone reaches.** §6 L13429-13430; status L5652-5653.

- "(a chunk set sliced other than as md-codec's `split` slices it)"
  covers only the slicing.
- A chunk set with non-zero bits in a chunk's codex32 padding, or one
  surplus padding symbol, reaches the same branch.
  - `read_md1` drops each chunk's trailing bits (`n.saturating_sub(37)
    / 8`).
  - md-codec's `unwrap_string` and `reassemble` never check them.
  - `Md1Input::canonical`'s "0 to 7 for a chunk set" checks only the
    concatenated run, which is whole bytes.
- "its chunking" is defensible there, since the frame is the
  chunking.

*Fix:* read "(a chunk set framed other than as md-codec's `split`
frames it: other slices, or non-zero padding in a chunk)". Optionally,
add a library row with a non-zero padding bit in chunk 0.

**N-2. The new cause texts take "its" from the wrong noun, and "another
form" names no comparand.** §6 L13423, L13427; status L5658-5660; Build
impact L5695-5701.

- The sentence reads "it differs from your md1 card only in its bits
  (its bits are not md-codec's canonical encoding of its payload; …)".
- "it" is the printed md1, so "its bits are not … canonical" reads as
  a claim about the printed card, which is canonical.
- "declared in another form" leaves the reader asking "than what?".

*Fix:* read "your card declares its origin paths in another form",
"your card's bits are not md-codec's canonical encoding of its
payload", and "the chunking". Mirror this in the status entry, Build
impact (2) and the example.

**N-3. Build impact (2)'s condition leaves out the strings-differ
guard.** L5690-5692.

- Read alone, `input.chunked && (printed one string || bits_causes
  empty)` is true for a big chunk set cut as `split` cuts it, which
  must take the general line.
- "in place of the fallback … at L2985-2986" puts it inside the
  `given != printed` branch only by implication.

*Fix:* read "pushes "its chunking", last, when the given and printed
strings differ and `input.chunked && (…)`".

**N-4. The §7 clause attaches to the nearest noun.** L14750-14755.

- "a `tr()` set over 15 keys with a bare NUMS key, whose keys all sit
  in its tap leaves" lets "whose" bind to "a bare NUMS key".
- "every set over 15 keys gets, always, and" also leaves "always"
  hanging between two clauses.

*Fix:* read "(the key count always, and the other signers' caps line
that every set over 15 keys gets, and whichever apply …, a `tr()` set
over 15 keys whose internal key is a bare NUMS key and whose keys all
sit in its tap leaves)". Mirror this in status L5618-5619.
