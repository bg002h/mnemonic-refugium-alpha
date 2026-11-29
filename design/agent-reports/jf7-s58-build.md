# JF7 spec PR 58 build

Refugium branch `jf7-importants`, built on `origin/master` `9df167e7` (spec PR 58).
Toolkit branch `jf7-importants`. Nothing pushed.

## Shas

Refugium (`/scratch/code/shibboleth/mnemonic-refugium-jf7i`):

| Step | sha |
|---|---|
| Merge of origin/master (no conflict) | `fce45de5` |
| RED (7 CLI rows, 1 codec row) | `69144728` |
| GREEN (code, vector, manifest) | `b5454cde` |
| Docs (TRACE, counts, E57, FOLLOWUPS) | `5d309183` |
| This report | the commit after `5d309183` that adds this file |

Toolkit (`/scratch/code/shibboleth/tk-worktrees/jf7i`): manual `fffd4581`.

## Gate

Merge (before the build), `mr-gate`, once: fmt 0, nextest 0 (3076 run, 3076
passed, 31 skipped; 76s), doctest 0, clippy 0, rustdoc 0, vendor 0.

GREEN `b5454cde`, `mr-gate`, once: fmt 0, nextest 0 (148s wall in the step line,
`Summary 3084 tests run: 3084 passed, 31 skipped`; 3076 + 7 CLI + 1 codec),
doctest 0, clippy 0, rustdoc 0, vendor 0. No existing test was re-pinned.

TRACE exact-name run of the 8 new rows (`test(=name) | ...`): 8 tests run, 8
passed.

Counts per phase, checked by script: every phase row's columns sum to its Rows
and the columns sum to the Total. JF7 59 to 67 (P 59 to 67), Total 2,400 to
2,408 (P 801 to 809).

Manual: `make lint` from `docs/manual` with the given binaries (MR_BIN = the
refugium worktree's debug `mr` at GREEN): exit 0, "[lint] OK".

## RED evidence (`69144728`)

`cargo nextest run -p mr-cli --test jf7_s58`: 7 run, 1 passed, 6 failed, each at
its own assertion:

- the 4 over-93 rows: the refusal read "string 0: the string has 94 symbols
  after mr1; the regular code allows at most 93 (80 data plus 13 checksum)"
  (for `export --card`, "card 2: ..."), with no tail.
- `jf7_s58_a_under_13_names_the_count_in_decode_and_repair`: "the string has 12
  symbols after mr1; it needs at least the 13-symbol checksum", no tail.
- `jf7_s58_a_mr1_and_a_separator_takes_the_under_13_tail`: "the string has 0
  symbols after mr1; it needs at least the 13-symbol checksum", no tail.
- the guard `jf7_s58_a_a_lone_mr1_keeps_its_own_refusal` passes at RED by design.

`m10a_kit_vec_card_length` (mr-codec `m10a_kits`): failed with
`vectors/m10a_kit_vec_card_length.json: No such file or directory`.

Fixture note: a first draft used chunk 0 of the `3of5-2heirs` card as the
96-character string; it is 85. The fixture now takes the first 96-character
string of the 31-slot owner-heir card and asserts it. This was fixed before the
RED was recorded.

## What was built

(a) `common::over_93_tail`, `under_13_tail` and `length_tail`
(`crates/mr-cli/src/common.rs`), used by `read_card_any_network` (every reader)
and `repair.rs`. N is counted by `refused_length` (separators not counted).
`mr1-` gives N 3; a lone `mr1` keeps its refusal. The "`mr repair` cannot
correct it" tail is the same text in `repair`. No new `Error` variant, so
`m9_guard` `every_error` is untouched.

(b) `KitCase` gains `card_lengths` and `heir_cards` (both skipped when empty);
`kits::card_length_words_of` is the lengths form of `card_length_words`;
`with_card` sets `KitCard::card_length` and `heir_modes`. Vector
`m10a_kit_vec_card_length` with the spec's three cases, written with `mr vectors
--out`. `diff -rq` of the regenerated corpus against
`crates/mr-codec/tests/vectors`: the new file and `manifest.json` (7 inserted
lines, the new entry) differ, nothing else. Only those two were copied in.

FOLLOWUPS `mr-over-93-refusal-names-no-count` and
`mr-card-length-in-codec-vectors` are `resolved`, citing RED and GREEN. The R6-9
line is untouched. Errata: "### Spec PR 58 build" at the end of E57 (the file's
convention puts spec-PR builds under the erratum they continue; the JF7 TRACE
section gets "#### Spec PR 58 build").

## Spec lines (design/SPEC_refugium_mr1.md, §3 *Card length*, at 9df167e7)

Over 93: "gains from the CLI, in every verb that reads a card and in `repair`, \"; the
string has <N> characters, `mr1` included: a character added makes a string too
long, and `mr repair` cannot correct it, so count the engraved characters and
compare them with <N>, and with the card length on your kit notes' digest line,
where it has one (the `card length` line `mr create` or `mr upgrade` printed)\",
<N> counted as above, <m> plus 3".

Under 13: "gains, the same way, \"; the string has <N> characters, `mr1` included, fewer
than any card string has: check that the whole string was given, in one argument
or quoted whole, and compare it with\" and the same pointer ... a lone `mr1` keeps
its own refusal, §3 *Chunked form*, but `mr1` with separators only, such as
`mr1-`, is no lone `mr1` to that check, and it takes this tail, with <N> 3".

Vector: "`m10a_kit_vec_card_length`, with the roles `alice=creator:A,B`,
`bob=heir:H` and `carol=helper` ... one string of 96 characters ...; 61 strings,
60 of 96 and 1 of 43 ...; and the one string with `--heir-card bob=executor:carol`
... Cases 1 and 2 give no card modes, so bob's kit is open ... case 3 gives no
`mk encode` lines".

## Not done, and why

- Nothing in the brief was skipped.
- Reading, not an omission: the over-93 refusal's own text in the library
  (`error.rs`) is unchanged, as the spec says, so the CLI appends the tail after
  "(80 data plus 13 checksum)". The assembled line therefore reads "...at most 93
  (80 data plus 13 checksum); the string has 97 characters, ...".
- Spec-vs-code count: the spec's build-impact text cites `repair.rs` "beside
  `Uncorrectable`"; the build puts the tail in the same error handler, after the
  `Uncorrectable` arm, via the shared `length_tail`.
- No independent review was dispatched (not asked for in the brief).
