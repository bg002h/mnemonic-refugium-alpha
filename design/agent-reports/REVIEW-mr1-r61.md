# REVIEW mr1 r61: scoped re-review of the E45 fold's r60 changes

Scope: only what the r60 fold (FOLD-e45.md "r60 fold") introduced in the
uncommitted `design/SPEC_refugium_mr1.md`: §7 "Input and output", §7
`current`'s several-slot text and E45 Build follow-up (1), §3's `repair`
pointer, E45 status (c)(d), Build impact (5)(6), and the diff's '-' lines
and widths.

Build: `origin/claude/project-thread-o0042a` at `9313f4d`. Read:
`mr-cli/src/exit_codes.rs`, `main.rs`, `common.rs`, `keys.rs`, `units.rs`,
`current.rs`, `repair.rs`, `member.rs`, `address.rs`, `verify.rs`,
`seat.rs`; `mr-codec/src/current.rs` (`answer`), `eval.rs`
(`slot_refusal`), `template.rs`. The build was also compiled (offline,
vendored, in a temporary worktree since removed) and run against a
signet card from `mr vectors`; the exit codes below are observed, not
inferred.

Counts: 0 Critical / 1 Important / 2 Minor / 1 Nit.

## Important

**I-1. The usage-error definition claims more than the build does.**
§7 "Input and output": "A usage error is a bad argument, whether the
argument parser or a later check of the arguments finds it: …". Status
(d) repeats it ("2 on a usage error (a bad argument, the parser's or a
later check's)"), and Build impact (6) says "a post-parse bad argument
exiting 2 as a usage error … match the build default". The build exits
2 only for clap's errors and the few post-parse checks that call
`Failure::usage` (`member.rs`/`address.rs` no keys or seeds, `keys.rs`
`binding`/`one`, `verify.rs` `read_md1` on an empty value, `seat.rs`
`--seed-language`/`--accept-seed-language` without `--seeds`, `main.rs`
a stub's `--network`). Other arguments a later check refuses exit 1,
observed:

- `member … --for-spend --as md1` → "`--for-spend` refuses `--as md1`
  …", exit 1 (`member.rs` `Failure::fail`, checked before the card is
  read, a pure argument conflict);
- `current … --slot 99` on a 1-slot card → "slot 99 does not exist: the
  card has 1 slot", exit 1 (`Error::SlotOutOfRange` via `From`);
  `member … --slot 5` the same;
- `--keys-file /nonexistent` → exit 1 (`keys.rs` `Failure::fail`);
- `verify <card> --against notmd1` → "--against: not an md1 card: …",
  exit 1;
- `decode zzz` / `verify zzz` → "the string does not start with the
  prefix mr1", exit 1 (a card argument that does not decode).

Under the spec's wording each is "a bad argument … a later check of the
arguments finds", so a Go port following the spec would exit 2 where the
build exits 1, and Build impact (6)'s "match" is false. This is the same
over-specification the r60 direction set out to remove. Suggested fix
(closed list, as `exit_codes.rs` pins md-cli's `BadArg` use): "A usage
error is an argument the parser refuses, or one of these, found by a
later check: `member` or `address` given no keys or seeds, a malformed
or repeated `@i=` binding, `verify --against` with an empty value,
`--seed-language` or `--accept-seed-language` without `--seeds`. Any
other refused argument (a card or key that does not decode, a slot the
card lacks, `--for-spend` with `--as md1`) is a refusal, exit 1." Status
(d) and Build impact (6) to match ("2 on a usage error (the parser's, or
one of §7's listed checks)"; "the listed post-parse checks exiting 2").

## Minor

**M-1. "`verify --against` without an md1 card" reads wider than the
build.** §7 "Input and output" lists it as a usage error. `verify.rs`
`read_md1` returns `Failure::usage("--against needs an md1 card")` only
when the value holds no strings (`--against ' '`, observed exit 2); a
value that is not an md1 card (`--against notmd1`) is "--against: not an
md1 card: …", exit 1 (observed). "Without an md1 card" covers both.
Suggested: "`verify --against` with an empty value" (folds into I-1's
list).

**M-2. Build impact (6) "in every `mr1` card argument" includes
`export`, which is a stub.** The paragraph scopes the exit-2 refusal to
"a verb that takes an `mr1` card argument", excluding only `create` and
`upgrade`; `export <mr1>` (synopsis, `tests/synopses.txt`) is in scope.
The build's `export` is `Stub` (`main.rs`): `mr export 'abandon ability
able'`, `mr export ms10abc`, `mr export md1xyz` all print "export: not
implemented yet", exit 1 (observed; nothing echoed). The spec rule
stands; Build impact (6) should say "(… in every `mr1` card argument of
the verbs M11 implements; `export`, a stub until M12, does not parse its
arguments yet)" or record it as differing.

## Nit

**N-1. "(a malformed `@i=` binding is quoted as given)".** `keys.rs`
`binding` quotes the whole token only when `=` is missing
("`` `{t}`: a binding is `@i=<key>` ``"); a bad seat number quotes only
"`` `@{i}=` ``", dropping the key (observed: `--keys '@0x=mk1abc'` →
"`` `@0x=`: `@i` takes a seat number ``"). Suggested: "(a malformed
`@i=` binding may be quoted)".

## Checked and accurate

- Exit scheme 0/2/1 and `repair`'s 0/5/2: `exit_codes.rs`; `repair.rs`
  maps a failure to `REPAIR_FAILED`; clap errors exit 2 (`main.rs`).
- Listed usage examples: all exit 2 as claimed (`member.rs:76`,
  `address.rs:61`, `keys.rs` `binding`/`one`, `verify.rs:62`,
  `seat.rs:92,97`), with M-1's narrowing.
- Closed pipe: `Sink` swallows `BrokenPipe` without setting
  `WRITE_ERROR`; `mr decode … | head -1` exits 0 (observed). Other
  stdout errors: "mr: cannot write the output: <error>", and only
  `SUCCESS`/`REPAIR_CORRECTED` become 1 (`main.rs`); `decode >/dev/full`
  and `repair >/dev/full` exit 1 (observed). §3's pointer "(1 when its
  output cannot be written, …)" is accurate (a failing repair writes
  nothing and keeps 2).
- Card-argument scope: `CardString` on `verify`, `decode`, `repair`,
  `units` (`mr1_only: false`) and `member`, `address`, `current`
  (`mr1_only: true`); seed words, ms1, mk1, md1 refused unechoed with
  clap `ValueValidation`, exit 2 on all seven (observed for decode,
  units, repair, verify, current). `create`/`upgrade` take no card
  argument (stubs) and are rightly excluded.
- Other non-`mr1` values: `units` reads one as a template (`is_card`:
  several arguments are a card); a template's parse error goes through
  `redact_secrets`; a value with no `(` is named by kind only. Observed
  errors for `wsh(foo(bar))`, `sha256(abcd)`, `hello(world` quote a
  fragment, never the whole value. Other verbs refuse it; the bare
  integer hint is `mr1_only` verbs only, which "may" covers.
- Zeroize and Debug: `SeedArgs` `Drop` zeroizes, `Debug` shows a count;
  `Report` holds seed prints in `Zeroizing`, `Debug` redacted; `main.rs`
  copies argv into `Zeroizing` only for the clap-error scrub. The argv
  and `--passphrase` sentence is normative (§5c), not a build claim.
- §7 `current` several-slot text: slots asked without `--slot` are 0
  then each marked row; "wallet at slot <s>: " for a marked row, "slot
  <s>: " when the text lacks "slot <s> "; exit 1 on any refusal;
  `TimeMembersEnded` a print, exit 1 only when `answered == 0`;
  `answer`'s `Err` (`slot_refusal` → `NoSpendingPath`, only from a row,
  so slot 0 never; `last_valid_epoch` `None` → `InvalidMember {epoch: 0}`)
  ends the run via `?` after earlier `r.line`s are kept but `refusals`
  is lost. Text, status (c), Build impact (5) and Build follow-up (1)
  describe this exactly.
- Test names cited in Build impact (6) and (7): all exist on the branch.
- Diff hygiene: every '-' line is a replaced or reflowed line of the
  E45 fold's own edits (§2 records paragraph, §3 `repair`, §4 `#k`, §5c
  vector, §6 `--min-lead`, §7 `--keys`, binding, `current`); no added
  line exceeds 80 columns.
