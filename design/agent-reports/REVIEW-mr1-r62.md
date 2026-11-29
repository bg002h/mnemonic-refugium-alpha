# REVIEW mr1 r62: narrow re-check of the E45 fold's r61 changes

Scope: only what the r61 fold (FOLD-e45.md "r61 fold") changed in the
uncommitted `design/SPEC_refugium_mr1.md`: §7 "Input and output"'s
closed list of usage errors (exit 2) against "any other refused
argument exits 1"; the `verify --against` empty-value wording; E45
status (d) and Build impact (6) (the `export` stub exception); added-line
widths.

Build: `origin/claude/project-thread-o0042a` at `9313f4d`. Read:
`mr-cli/src/exit_codes.rs`, `common.rs` (`Failure`, `seed_like`,
`CardString`), `main.rs` (`Stub::network`, `CardArg`, `RepairArgs`,
`UnitsArgs`, `main`), `keys.rs`, `seat.rs`, `member.rs`, `address.rs`,
`verify.rs`. Every `Failure::usage` call site (`git grep`), and every
other route to exit 2 (`exit_codes::USAGE`, `clap::Error::raw`), was
checked. Not re-run; the r61 observations of exit codes are relied on
where cited.

Counts: 0 Critical / 2 Important / 1 Minor / 2 Nit.

## Every exit-2 route in the build

`Failure::usage` call sites (all of them):

| Site | Refusal |
|---|---|
| `member.rs:76` | `member` with no `--keys`, `--keys-file` or `--seeds` |
| `address.rs:61` | `address`, the same |
| `keys.rs:48` | `@…` token with no `=` (`--keys` value or `--keys-file` line) |
| `keys.rs:53` | `@i=` whose `i` is not a seat number |
| `keys.rs:65` | a seat bound twice |
| `verify.rs:62` | `--against` holding no strings (empty or blank) |
| `seat.rs:92` | `--seed-language` without `--seeds` |
| `seat.rs:97` | `--accept-seed-language` without `--seeds` |
| `main.rs:73,75` | a stub's (`create`, `upgrade`, `export`) `--network` with no value or a bad one, read back from its unparsed arguments |

Other exit-2 routes: clap's own errors (`main.rs`, `e.exit_code()`),
which include every `value_parser` (`parse_network`, `parse_hex`,
`parse_duration`, `parse_days`, `parse_seed_language`) and `CardString`
(`InvalidUtf8`, `ValueValidation`); `repair`'s `REPAIR_FAILED`.

## Important

**I-1. The closed list omits `--accept-seed-language` without
`--seeds`.** §7 "Input and output": "…`verify --against` with an empty
value, `--seed-language` without `--seeds`, and the card arguments
below. Any other refused argument (…) is a refusal and exits 1." The
build refuses `--accept-seed-language <n>` without `--seeds` with
`Failure::usage` (`seat.rs:97`: "--accept-seed-language {n}: no --seeds
given"), exit 2. Now that the list is closed, the spec pins this case at
exit 1, and Build impact (6)'s "match the build default" is false for it.
r61's suggested list had it; the fold dropped it. Fix: "`--seed-language`
or `--accept-seed-language` without `--seeds`".

**I-2. "and the card arguments below" does not say which card-argument
refusals are usage errors, and either reading contradicts the build.**
The paragraph below the list gives an exit code only for seed words or an
ms1, mk1 or md1 string (exit 2); for "any other value there that does not
start `mr1`" it says only "every other verb refuses it". The build's
codes for that second case differ by verb (`CardString`):

- `member`, `address`, `current` (`mr1_only: true`) refuse every non-`mr1`
  value in the parser, clap `ValueValidation`, **exit 2** (`mr current
  5`, `mr member foo …`);
- `decode`, `verify` (`mr1_only: false`) pass it through and
  `read_card` refuses it, **exit 1** (r61 observed `decode zzz`, `verify
  zzz`: "the string does not start with the prefix mr1", exit 1);
- `repair` passes it and exits 2 (`REPAIR_FAILED`, §3's own code).

Reading "the card arguments below" as only the seed/ms1/mk1/md1 rule,
the `mr1_only` verbs' other refusals fall under "any other refused
argument … exits 1", but the build exits 2. Reading it as every refusal
described below, `decode zzz` and `verify zzz` become usage errors, but
the build exits 1. (Calling them "later checks" is also off: in the build
every card-argument refusal that exits 2 is the parser's, `CardString`.)
Build impact (6)'s "(any other refused argument exiting 1) … match the
build default" is false under the first reading. The r60 fold left these
per-verb codes to the build; the closed list now pins them. Suggested
fix, list and the card sentence:

> A usage error is one of a closed list: an error the argument parser
> finds, and these: `member` or `address` given no keys or seeds, a
> malformed or repeated `@i=` binding, `verify --against` with an empty
> value, `--seed-language` or `--accept-seed-language` without
> `--seeds`, and a card argument refused as below by `member`, `address`
> or `current`, or by any verb as seed words or an ms1, mk1 or md1
> string. Any other refused argument (a card string that does not
> decode, a slot the card lacks, an unreadable `--keys-file`, a `verify
> --against` value that is not an md1 card) is a refusal and exits 1.

(`repair` keeps its 2 for a string that does not decode, as the next
sentence already says.) Status (d)'s "(a closed list: the parser's errors
and the named later checks, r61 I-1)" can stand ("named checks" would be
more exact).

## Minor

**M-1. Build impact (6) names the `export` exception only for the card
rule; the stubs' `--network` check is the build's other post-parse exit
2 and is uncited.** `main.rs` `Stub::network` refuses a stub's bad or
missing `--network` value with `Failure::usage` (the stub's catch-all
swallows it, so the parser cannot). The spec is right as written (in a
real verb this is "an error the argument parser finds", the global
`--network`'s `parse_network`), but a reader of Build impact (6)'s
"`Failure::usage`" matching "the closed list of post-parse checks" will
find a `Failure::usage` site the list does not name. Suggested, in
Build impact (6)'s `export` parenthesis: "…except `export`, still a stub
that exits 1 "not implemented yet" and echoes nothing (its `--network`,
and `create`'s and `upgrade`'s, checked after the parse as the parser
would, exit 2), r61 M-2". Otherwise the `export` exception is accurate:
`Command::Export(stub)` runs `stub.network` then `not_implemented`
(`FAILURE`), and no argument is echoed.

## Nit

**N-1. "`verify --against` with an empty value".** `read_md1` splits on
whitespace, so a blank value (`--against ' '`, r61 observed exit 2) is
refused the same way; clap also accepts `--against ''`. "Empty" read as
"holding no strings" covers both; "with an empty or blank value" is
exact.

**N-2. "a malformed or repeated `@i=` binding" also covers
`--keys-file` lines** (`keys::read` runs `one` on each file key, so a
bad `@…` line there is exit 2 while an unreadable file is exit 1). The
wording is already correct; noted only because the example list sets
"an unreadable `--keys-file`" beside it, and a porter could read the
file's contents as outside the list. No change needed; optionally "a
malformed or repeated `@i=` binding (in `--keys` or a `--keys-file`)".

## Checked and accurate

- Exit scheme 0 / 2 / 1, `repair` 0 / 5 / 2: `exit_codes.rs`.
- Listed checks, each a `Failure::usage` site: `member`/`address` no
  keys or seeds; `@i=` malformed (`keys.rs:48,53`) or repeated
  (`keys.rs:65`); `verify --against` empty (`verify.rs:62`, narrowed
  correctly, r61 M-1 folded); `--seed-language` without `--seeds`
  (`seat.rs:92`). Missing: `seat.rs:97` (I-1).
- Examples of exit 1: a slot the card lacks (`Error::SlotOutOfRange`
  via `From<mr_codec::Error>`, `FAILURE`); an unreadable `--keys-file`
  (`keys.rs` `Failure::fail`); `--against` not an md1 card
  (`verify.rs` `Failure::fail`). All exact.
- Card rule's exit 2 for seed words / ms1 / mk1 / md1: `CardString`
  refuses them for both `mr1_only` values with `ValueValidation`,
  unechoed. "A bare integer may be quoted": only the `mr1_only` verbs
  quote it, "may" covers it. "A usage error may quote the argument it
  refuses (a malformed `@i=` binding may be quoted)": r61 N-1 folded,
  accurate.
- Status (d) and Build impact (6) otherwise consistent with §7; the
  `export` exception is true (`main.rs`: stub, `not_implemented`, exit
  1, nothing echoed).
- Widths: no added line in `git diff` exceeds 80 columns.
