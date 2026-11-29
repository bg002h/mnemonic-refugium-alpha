# REVIEW-mr1-r60: scoped adversarial re-review of the r59 fold (E45)

Scope: the uncommitted `git diff` of `design/SPEC_refugium_mr1.md`,
focused on what the r59 fold introduced (record:
`design/agent-reports/FOLD-e45.md` "r59 fold"; findings:
`design/agent-reports/REVIEW-mr1-r59.md`). Build read at
`origin/claude/project-thread-o0042a` (`9313f4d`): `crates/mr-cli/src/`
`common.rs` (`CardString`, `seed_like`, `secret_kind`,
`redact_secrets`, `scrub_clap_error`, `Sink`), `units.rs`
(`template_failure`, `is_card`), `exit_codes.rs`, `main.rs`,
`current.rs`, `repair.rs`, `keys.rs`, `seat.rs`, `member.rs`,
`address.rs`, `verify.rs`; `crates/mr-codec/src/current.rs` (`answer`),
`eval.rs` (`slot_refusal`, `from_walk`), `seeds.rs` (`match_word`);
`tests/m11_fold.rs` (`m11_fold_card_arg_never_echoed`). md-cli's exit
mapping read at `descriptor-mnemonic` `crates/md-cli/src/main.rs`.

**Totals: 0 Critical / 2 Important / 2 Minor / 4 Nit.**

## What checks out

- **r59 I-1.** No text still says `decode` takes keys, records or plates.
  §2 "Records and surplus plates" (L2731-L2732) now reads "accepted
  only by `create`, `upgrade` and `verify` as keys (`decode` takes no
  keys, E45)"; §2 L2718 ("`decode`, which takes no plates"), §7 intro
  (L7620), §7 `decode`'s synopsis (L8485) agree. The other `decode`
  mentions (L2706 prints the stub, L3654 recovery verbs read a
  policy-breaking card, L7697 no tip check, L3617, L2937) say nothing
  about keys. The reflow of that paragraph changes no word (checked by
  word diff).
- **r59 I-2, the per-verb part.** Matches the build: `CardString`
  refuses a seed-like (`seed_like`: any whitespace/comma token that is a
  BIP-39 word in any list, so one word too), ms1, mk1 or md1 value with
  clap `ValueValidation` (exit 2) for every verb that has a card
  argument; `mr1_only: true` is set on `member`, `address`, `current`
  only, with the generic "not an mr1 string (not echoed)" text and the
  bare integer quoted; `decode`, `verify` (`mr1_only: false`) pass
  anything else to `read_card`, whose `Failure::from` is exit 1;
  `repair` maps any failure to `REPAIR_FAILED` = 2; `units` with one
  non-`mr1` argument parses a template and, with no `(`, fails (exit 1)
  "not a template or an mr1 string: the argument looks like <kind>",
  `secret_kind` or "a bare word (not echoed)". The test
  `m11_fold_card_arg_never_echoed` backs "unquoted" for `decode`,
  `verify` and `repair`.
- **Closed pipe / write error.** `Sink` ignores `BrokenPipe`, records
  any other stdout error; `main` prints "mr: cannot write the output:
  <e>" and maps `SUCCESS | REPAIR_CORRECTED` to `FAILURE`, keeping any
  failing code; `--help`/`--version` follow the same rule. The
  paragraph's "turns an exit 0, or `repair`'s 5, into 1, a failing code
  being kept" and status (d)'s "§3's `mr repair` codes stand, a write
  error turning its 0 or 5 into 1" are exact.
- **Exit scheme vs. the rest of the spec.** The only other exit codes
  in the spec are §3's `repair` 0/5/2 (L3395) and its vector's 5
  (L3413), plus records (L539). None contradicts 0/2/1; a `repair`
  usage error (clap, exit 2) coincides with its failure code 2. (But see
  I-1 on what "usage error" covers, and N-4 on §3.)
- **M-4, `current` several-slot behaviour** (checked line by line
  against `mr-cli/src/current.rs`): without `--slot`, slots asked are 0
  and each `Marked` row; a marked row's refusal is always prefixed
  "wallet at slot <s>: ", another's "slot <s>: " only when `--slot` is
  absent and the text lacks "slot <s> "; refusals are joined and the
  run fails (exit 1); `TimeMembersEnded` is a stdout line "slot <s>:
  …", and with no refusal the run fails only when `answered == 0`;
  `current::answer`'s `Err` (`?`) ends the loop, the `Report` still
  printing the lines gathered so far. The answer line and the "wallet
  at slot s: epoch E" form agree with §6 L7005-L7007; §7 L7666-L7668
  ("`current` says so … and answers only for the slots it can") agrees
  with "a print, not a refusal". §7a step (1) always passes `--slot S`,
  so the several-slot text does not touch it; the I1 line is
  untouched. No owner ruling is contradicted. Two precision gaps
  remain (M-1).
- **M-1 (r59) arithmetic.** 30 d = 2,592,000 s; /600 = 4,320,
  /540 = 4,800, so "4,320 … 4,799" is right, and the direction (a lock
  in that band passes `address --min-lead M`, fails `current`) is
  right.
- **M-3 (r59).** With `--lead M --min-lead M`, `answer` refuses in the
  `Some(_)` arm (first meeting epoch beyond `top`, and `lead(top) < M`
  follows) and always in the `None` arm; it answers exactly when the
  first epoch meeting M is ≤ `top` (e_hi, or `last` with
  `--beyond-horizon`). "refuses exactly when no epoch it may answer …
  meets M" is exact.
- **M-2, M-5, N-1 … N-7 (r59)** are folded as recorded; §6 L7104-L7109
  is scoped and points at `current`.
- **Status entry.** Heading "reviewed at r59" and "re-reviewed at r59,
  … 0 Critical / 2 Important / 7 Minor / 7 Nit, all folded" follow the
  E43/E44 convention; the ruling list now has "Q11 with "Also suggest
  it"". All 16 Build impact test names and both FOLLOWUPS ids exist on
  the branch.
- **'-' lines.** 34 removed lines; the word diff's removed runs are all
  replaced phrases or reflows (`decode` from §2 and §7 intro; the §4
  `#k` parenthetical; the §5c run; §6's `--min-lead` sentence;
  `current`'s L syntax and the `older()` condition, the old clause kept
  as a record). No added line exceeds 80 columns.

## Findings

### I-1 (Important): "usage error" is glossed as the parser's only, but the build (and md-cli) exit 2 on post-parse bad arguments too

L7701-L7704: "Every verb but `repair` (§3) exits 0 on success, 2 on a
usage error (one the argument parser finds, the card-argument refusals
below marked exit 2 among them) and 1 on any other refusal or error, as
md-cli does."

The build raises `Failure::usage` (exit 2) after parsing, for argument
values or combinations the verb finds malformed:

- `member`/`address` given neither `--keys`, `--keys-file` nor `--seeds`
  ("member needs the keys: …", `member.rs:76`, `address.rs:61`);
- a malformed or repeated `@i=` binding (`keys.rs:48`, `:53`, `:65`);
- `verify --against` with no md1 card (`verify.rs:62`);
- `--seed-language` / `--accept-seed-language` without `--seeds`
  (`seat.rs:92`, `:97`);
- a bad `--network` read back from a stub verb's arguments
  (`main.rs:73`, `:75`).

`exit_codes.rs` pins this for the Go port: "2 a usage error (clap
errors and bad-argument values)". md-cli does the same: its
`CliError::BadArg` exits 2 (`md-cli/src/main.rs:897-899`). A port reading
"one the argument parser finds" exits 1 for every case above, so "as
md-cli does" and Build impact (6)'s "match the build default" are both
false as written. The fold narrowed the gloss so that `units`' exit-1
template refusal would not read as a usage error; that goal does not
need the narrowing, because the paragraph states `units`' exit 1
explicitly.

Status (d) has a related overstatement: "a usage error never echoes a
seed". The paragraph limits the scrubbing to "a usage error from the
argument parser", and the post-parse ones are not scrubbed (`keys.rs:48`
quotes the whole `@…` token: "`{t}`: a binding is `@i=<key>`").

**Fix (L7702-L7703):** "2 on a usage error (one the argument parser
finds, or a malformed argument value or combination the verb refuses,
such as a bad `@i=` binding or `member` given no keys or seeds; the
card-argument refusals below marked exit 2 among them)". In status
(d), write "exits 0 on success, 2 on a usage error (the parser's or a
malformed argument's) and 1 …" and "a usage error from the argument
parser never echoes a seed".

### I-2 (Important): "Every verb refuses … an md1 string (exit 2)" contradicts `mr upgrade <md1 card>`

L7705-L7706: "A card argument that does not start `mr1` is never echoed.
Every verb refuses one that is seed words (a single word too), an ms1,
an mk1 or an md1 string (exit 2)". `upgrade`'s positional argument is an
md1 card (synopsis L8325, `mr upgrade <md1 card> …`), so read literally
the rule refuses `upgrade`'s only input. `create`'s positional is a
template, not a card argument, and is not covered either way. The build
is silent here only because `create` and `upgrade` are stubs (`Stub`,
no `CardString`); the rule the build applies is to the `mr1` card
argument of the verbs that have one. Status (d) ("every verb refuses a
seed-, ms1-, mk1- or md1-like one with exit 2") and Build impact (6)
("2 for a seed-, ms1-, mk1- or md1-like one everywhere") inherit it.

**Fix (L7705-L7706):** "An argument where an `mr1` card goes that does
not start `mr1` is never echoed. Every verb that takes a card that way
(`verify`, `decode`, `repair`, `member`, `address`, `current`, `units`,
`export`) refuses one that is seed words …". Status (d): "(every verb taking an `mr1` card
argument refuses …)"; Build impact (6): "everywhere" → "for every `mr1`
card argument".

### M-1 (Minor): the several-slot `current` text overstates what is printed before an early end, and names only one run-ending case

L8841-L8848: "… a slot whose member (0, s) is invalid ends the run there
with the invalid-member refusal, the slots before it printed and those
after it not asked."

1. The refusals of earlier slots are **not** printed. `current.rs`
   collects them in `refusals` and prints them only after the loop
   (`Failure::fail(refusals.join("\n"))`); the `?` on
   `current::answer` returns first, so a marked row refused before the
   failing slot is lost. Only the earlier answers and "time members
   ended" lines (in the `Report`) print.
2. `answer` ends the run on two further errors before the lead is
   measured: `ev.slot_refusal(s)` (`Error::NoSpendingPath`, a row that
   leaves no spending path, which `Evaluator::from_walk` keeps on a
   decoded card, so a decoded card can carry one) and, with `--slot`,
   `SlotOutOfRange`. The first is reachable without `--slot` on a
   marked row; the FOLD-e45 note that the case "is defensive" because
   "a decoder already refuses a card whose (0, s) is invalid" does not
   cover it.

**Fix (L8846-L8848):** "a slot whose row leaves no spending path (§5a),
or whose member (0, s) is invalid, ends the run there with that
refusal: the answers and prints of the slots before it are printed,
their refusals are not, and the slots after it are not asked." Adjust
status (c) ("an invalid (0, s) ending the run") to "a no-path row or an
invalid (0, s) ending the run".

### M-2 (Minor): `units`' "those kinds" for a template's parse error lists kinds the build does not redact and omits one it does

L7714-L7718: "… naming its kind, "an extended private key", "a WIF or
base58 key", "hex of <n> chars", seed words or "a bare word", each "not
echoed", and a template's parse error replaces any part of those kinds
by its kind."

`redact_secrets` replaces only what `secret_kind` names: an ms1 string,
an extended private key, a WIF or base58 key, hex of **32 chars or
more**, and **two or more** BIP-39 words. So "those kinds" wrongly
includes "a bare word" (never redacted; ordinary template text is made
of bare words) and a single seed word, and omits ms1, which a template
can carry past `CardString` (`wsh(ms1…)`: no whitespace/comma token
starts `ms1`) and which is redacted. The no-`(` naming is also
conditional: hex under 32 chars is "a bare word".

**Fix:** "… and a template's parse error replaces any part that is an
ms1 string, an extended private key, a WIF or base58 key, hex of 32
chars or more or two or more seed words by its kind (a bare word is
kept)."

### N-1 (Nit): the seed-words example is plural only

L7707-L7708 quotes "(<n> words, not echoed)"; the build prints "(1 word,
not echoed)" for one word, which the same sentence says is refused ("a
single word too"). **Fix:** "(<n> words, or "1 word", not echoed)".

### N-2 (Nit): the bare-integer quote is cut short

L7710-L7711 closes the quote after "named flags"; the build text goes on
"(--epoch E --slot S)". Either quote it whole ("`5` is not an mr1
string; epoch and slot are named flags (--epoch E --slot S)") or end
the quote with "…".

### N-3 (Nit): `units` with several arguments is not covered

The paragraph says what `units` does with "a single such argument".
With several, `is_card` reads them as a card, and a non-`mr1` one is
refused as `decode` refuses it (exit 1, unquoted). **Fix:** add
"(several arguments are read as a card, as by `decode`)".

### N-4 (Nit): §3's `repair` exit sentence has no pointer to the write-error rule

§3 L3394-L3396 still says flatly "exits 0 when nothing was corrected, 5
when something was and 2 when it fails". The §7 paragraph now turns 0
or 5 into 1 on a stdout write error. A reader of §3 alone cannot know.
**Fix:** append "(1 when its output cannot be written, §7 "Input and
output", E45)".

## Verdict

Not GREEN until I-1 and I-2 are folded. Both are text-only, and the
build is right in both. The r59 fold otherwise holds: r59 I-1 is
complete, the per-verb codes of r59 I-2 match `CardString`,
`template_failure` and `repair.rs`, M-4's text matches `current.rs`
except M-1's two points, and no owner ruling or other exit-code text is
contradicted.
