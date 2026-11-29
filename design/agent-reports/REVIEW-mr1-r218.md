# REVIEW-mr1-r218: fold of review r217 (6af04e08, after 2a6e90f5)

Counts: 0 / 0 / 1 / 3

Scope: `git diff 2a6e90f5 6af04e08 -- design/SPEC_refugium_mr1.md`, HEAD
6af04e08 (`git pull`: already up to date). md-codec was read at
`/home/claude/descriptor-mnemonic` `chunk.rs` `split_with`.

No Critical and no Important finding.

## Facts verified

- **r217 dispositions.** All six are folded, and none contradicts the
  rest.
  - M-1: the new condition is in §6 L13442-13448, status L5650-5653 and
    Build impact (2) L5693-5697 (`split_framed`). The three agree: a
    chunk set, and either the printed md1 is one string or its strings
    are not those `split` frames from its own bits, beside any other
    cause.
  - M-2: the example now reads "whose payload fits one string"
    (L5706-5709). Two rows are added (L5717-5721). The TLV row cut one
    chunk more than `split` is at L5726-5728.
  - N-1: the parenthetical is at §6 L13443-13446 and status L5651-5653.
  - N-2: "your card declares its origin paths in another form", "your
    card's bits are not md-codec's canonical encoding of its payload"
    and "the chunking", in that order, joined by "; ", in §6
    L13437-13442, status L5659-5662 and Build impact L5700-5706.
  - N-3: "when the given and printed strings differ and ..." at L5696.
  - N-4: §7 L14769-14774 and status L5620-5626, with the r217 N-4 cite.
- **Formula.** "⌈bytes · 8 / 320⌉ chunks of ⌈bytes / count⌉ bytes"
  matches `split_with` (`div_ceil` of the payload bits by
  `SINGLE_STRING_PAYLOAD_BIT_LIMIT`, then `bytes_per_chunk`).
- **Agreement of §6, status and §7.** The condition, the three texts,
  the order, the example and the library rows read the same in §6, the
  status entry and Build impact (2). §7 L14765-14774 and status
  L5620-5626 read the same.
- **Tail.** "; it differs from your md1 card only in its bits (<the
  cause>): either engraving re-mints the same card" is unchanged at
  L13426-13427. The example (L5706-5710) joins the two causes with "; ".
- **Cites at this fold.** All hold: §1a L6085-6098, §3 L6789-6798, §5c
  L9807-9815, §6 L13401-13460, §7 L14765-14774 and L14796-14801. The PR
  50 cites L5086 and L5193-5194 are before the fold's first hunk and
  unchanged. The review line at L5752-5755 reads `0 / 0 / 2 / 4`.
- **Leftovers.** The only "its chunking" left is L5083 (see M-1). No old
  cause text ("its origin paths are declared", "its bits are not
  md-codec's") is left outside the quoted "from" texts of Build impact
  (2). No "md1is" or other joined word anywhere in the file.
- **Text lost.** Compared word by word, removed against added. What goes
  is only the superseded condition ("no other cause remains", "sliced
  other than as", `bits_causes empty`), the old texts, and the old line
  cites. The new sentences keep each reason. Nothing else is lost.
- **Style, over every added line** (Python). No line is over 74
  characters. No gendered pronoun. No line starts with a list marker.
  Backticks, quotes and parentheses balance over the status entry
  (L5610-5756) and §6 (L13370-13479). Each new *default* gives a
  reason. No structure is merged, and the file ends with a newline.

## Minor

**M-1. The merged PR 50 entry still quotes the old text, and the new
entry carries no erratum for it.** L5083 (status entry, L5610-5757).

- L5082-5083 reads "<the cause> reading "its chunking" when only the
  strings differ". The text is now "the chunking" (r217 N-2). The entry
  is merged and left as written, as the entry above does for its items
  (8) and Build impact (8), but the new entry's erratum paragraph
  (L5627-5636) names only those.
- A reader of item (6) alone is told a text the build must not print.

*Fix:* add to the erratum paragraph, after "(review r214 M-3)." at
L5636-5637: "Erratum to the PR 50 entry, above: its item (6) read "<the
cause> reading "its chunking" when only the strings differ", now "the
chunking", the texts of the causes being those of (2) below (review r217
N-2)." Say "now" only if the item is amended in place; else write "to be
read as".

## Nit

**N-1. §7 L14772-14774 adds a clause r217 did not ask for, and the status
entry does not mirror it.** "as they must when its key path spends
nothing".

- The clause is true (a bare NUMS key leaves no key path), and it makes
  "whose keys all sit in its tap leaves" automatic, so it adds a second
  reason inside a *default*'s own reason, with no r217 cite.
- Status L5620-5626 carries the §7 list, not the example, so there is no
  contradiction.

*Fix:* drop the clause, or cite it (r217 N-4) and give the status entry
the same example.

**N-2. The guard row's expected text is still missing for a single
string, and the row list reads as one run.** Status L5714-5721.

- r217 M-2 asked that the non-canonical guard row quote its expected
  text. The fold puts the quoted line on the chunk-set rows only.
- "...is a library row on hand-made bits, kept as a guard (...), a chunk
  set whose payload fits one string ..., and a big chunk set ..." runs
  three rows into a list with no verb.

*Fix:* read "...kept as a guard, a single string reading "(your card's
bits are not md-codec's canonical encoding of its payload)", a chunk set
whose payload fits one string reading the worked example's line above,
and a big chunk set ...". Put the *default* after "guard".

**N-3. "Non-zero padding in a chunk" leaves out a surplus padding symbol.**
§6 L13443-13446; status L5651-5653; Build impact L5694-5695.

- r217 N-1 named both: non-zero bits in a chunk's codex32 padding, and
  one surplus symbol. `read_md1` drops both. A surplus symbol of zero
  bits gives other strings with "zero padding" true.
- `split_framed` is the string-level test, so the build is right if it
  compares strings. Only the prose is narrower than the test.

*Fix:* read "(other slices, or other padding in a chunk: non-zero bits or
a surplus symbol)", and in Build impact "zero padding in each chunk
string" as "each chunk string exactly as `wrap_payload` writes it".
