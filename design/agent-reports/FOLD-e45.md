# FOLD-e45 — build erratum E45 (M11 read-side CLI) folded into SPEC_refugium_mr1.md

Source: build branch `claude/project-thread-o0042a`,
`design/SPEC_ERRATA_mr_v0_1.md` §E45 (written against `9c0dc44`), checked
against the build's tests and `crates/mr-cli/src`. Base: master `6b0e7d1`.
Not committed.

## Errata folded

1. §5c keyed-card vector (r34 M-2 sentence): `member --for-spend --seeds
   A,B` now reads `member --for-spend --seeds A,B --keys <seat @2's extra
   plate>`, with a note that seat `@2` (letter C) has no TLV key and no
   seed there. Wording matches §5c's other "`--keys <seat @2's extra
   plate>`" vector; the build test `m11_member_vec_a0_keyed_card` passes
   `fx.plate(2)`. The r34 record in the status block is left as a record.
2. §7 intro `--keys` sentence: `decode` dropped ("for `create`, `upgrade`
   and `verify` only"); `decode`'s synopsis takes no `--keys`.

## Readings folded (each *default*, E45)

- §7 intro bindings: `verify`'s `@i=` is in the stored numbering.
- §7 intro, new "Input and output" paragraph (after the tip-check
  paragraph): non-`mr1` card arguments refused unechoed (exit 2), usage
  errors never echo seeds (grammar names kept), zeroization, argv not
  scrubbable, closed pipe = verb's own code, other stdout write error =
  exit 1, `>&-` not caught.
- §7 `current`: `--lead` syntax; `--min-lead` same syntax and 540 s
  conversion (§6's 600 s stays for hand-out verbs). Checked against E28 §1
  (common rate covers open/reorder/far-lock tests only) and §7a step (1)
  "one threshold for both" — consistent, no ruling contradicted.
- §7 `current`: `older()` warning always in the heir form (card records
  no roles); texts, I1 migration line (consistent with the S' = S owner
  ruling), several-slot refusals and exit.
- §4 seating: md's `#k` ordinal by ascending canonical mk1 bytecode.
- Status block only (texts, no rule change): verify's
  FingerprintOverLetter print, keyed-seat plate print, bundle checklist
  line and md1 item, `address --compromised` "retired" placement,
  stub-mismatch advice, presigned-moves advisory in `mr address --help`;
  already-in-spec items (for-spend tip, M11 recovery route).

Status block: new entry "Build errata E45 fold, not re-reviewed" after the
E44 entry, with an 11-item **Build impact** list.

## Not folded

- "The passphrase prompt is not built": a build gap, not a reading. §5c
  keeps `--passphrase <n>=…` and the prompt (r19 M3); the build has no
  passphrase support at all in `crates/mr-cli/src`. Listed as build impact
  (11), "differs" (FOLLOWUPS `mr-m11-passphrase-prompt`).

No reading contradicted an owner ruling.

## Notes for review

- Exit codes: the spec named none but `mr repair`'s 0/5/2; the new
  write-error exit 1 applies to `repair` too (its output lost).
- §7a step (1) feeds the hand-out `--min-lead` M to `current`, which
  converts it at 540 s (more blocks than 600 s): conservative.
- `git diff` '-' lines: 7, all intentional edits (no reflow losses).

## r59 fold

Source: `design/agent-reports/REVIEW-mr1-r59.md` (0 Critical / 2
Important / 7 Minor / 7 Nit). All 16 folded, each checked against the
build at `origin/claude/project-thread-o0042a` first. Not committed.

- **I-1** §2 "Records and surplus plates": `decode` dropped ("accepted
  only by `create`, `upgrade` and `verify` as keys (`decode` takes no
  keys, E45)"); the rest of that paragraph reflowed to 72 cols, no
  words changed. Status (2) names §2's twin sentence.
- **I-2** "Input and output" rewritten per verb, confirmed in
  `common.rs` `CardString` (seed-like, ms1, mk1, md1 refused by every
  verb with clap's exit 2; `mr1_only: true` only on `member`, `address`,
  `current`, generic text, bare integer quoted), `main.rs` (`decode`,
  `verify`, `repair`, `units` use `mr1_only: false`), `repair.rs`
  (`REPAIR_FAILED` = 2) and `units.rs` `template_failure` (no `(`:
  `Failure::fail`, exit 1, `secret_kind` or "a bare word"). Wording as
  suggested, plus "a single such argument" for `units` (several
  arguments are read as a card) and "1 for `decode` and `verify` and
  §3's 2 for `repair`". Status (d) and Build impact (6) now state the
  per-verb codes (Build impact (6) cites `CardString`,
  `template_failure`, `exit_codes.rs`).
- **M-1** appended to §7 `current` as suggested (4,320 … 4,799 at 30
  days checked: 2,592,000 s / 600 and / 540); status (b) clause added.
- **M-2** §6's `--min-lead` sentence scoped to `create`, `upgrade`,
  `member` and `address`, pointing to `current`'s 540 s; the
  over-long line there reflowed. (`create`/`upgrade` are not built yet;
  the scoping follows the spec's synopses at §7.)
- **M-3** "no epoch it may answer (up to e_hi, unless
  `--beyond-horizon`) meets M".
- **M-4** spec made to match the build (`mr-cli/src/current.rs`):
  a marked row's refusal always "wallet at slot <s>: ", others "slot
  <s>: " without `--slot` when the text does not name the slot, and
  `current::answer`'s `Error::InvalidMember` (raised by `?`) ends the
  run, earlier slots printed (the `Report` prints before the error),
  later slots not asked. No owner ruling contradicted: §4's "recovery
  verbs skip ..., hand-out verbs refuse" does not cover `current`, and
  §6's "wallet at slot s: epoch E" label is consistent. No build
  follow-up needed. (A decoder already refuses a card whose (0, s) is
  invalid, §4, so the case is defensive.)
- **M-5** `older()` sentence rewritten as suggested; the pre-E45 clause
  kept as a record in the parenthetical.
- **M-6** status (d): "§3's `mr repair` codes stand, a write error
  turning its 0 or 5 into 1" (confirmed: `main.rs` maps `SUCCESS |
  REPAIR_CORRECTED` to `FAILURE`); the paragraph says "turns an exit 0,
  or `repair`'s 5, into 1, a failing code being kept".
- **M-7** first sentence of "Input and output" states plan D9's scheme
  (`exit_codes.rs`): 0 / 2 usage / 1 other, `repair` apart. "Usage
  error" is glossed as the parser's, the card-argument refusals marked
  exit 2 among them, so `units`' exit-1 template refusal does not read
  as a usage error.
- **N-1** "(not §6's 600 s for `create`, `upgrade`, `member` and
  `address`)" in §7 and status (b).
- **N-2** status ruling list: "Q11 with "Also suggest it"".
- **N-3** §5c stub line reflowed, "(with the twin's own plate)" added.
- **N-4** §4 `#k`: "the colliding cards ranked from 1 …, whatever order
  they are given in"; the following line reflowed.
- **N-5** `current`'s L syntax detached from the height conversion as
  suggested; the "**Relative locks**" lines after it reflowed.
- **N-6** argv sentence as suggested.
- **N-7** "(and the consented hand-out print)" in status (b).

Status entry: heading "Build errata E45 fold, reviewed at r59", with
r59's counts and report name, "all folded"; "This fold has not been
re-reviewed" removed; the entry reflowed to 72 cols.

`git diff --word-diff` removed runs: 18, each an edited phrase or a
reflow; no text lost. No added line exceeds 80 columns.

## r60 fold

Findings: `design/agent-reports/REVIEW-mr1-r60.md` (0 Critical / 2
Important / 2 Minor / 4 Nit). Build read at
`origin/claude/project-thread-o0042a` (`9313f4d`): `mr-cli/src/`
`exit_codes.rs`, `keys.rs`, `common.rs` (`CardString`, `secret_kind`,
`redact_secrets`, `scrub_clap_error`), `units.rs`, `current.rs`,
`verify.rs`, `seat.rs`, `member.rs`, `main.rs`, `repair.rs`;
`mr-codec/src/current.rs` (`answer`), `eval.rs` (`slot_refusal`).

Direction for this round: the "Input and output" paragraph had been
wrong twice by over-specifying, so it was rewritten shorter, keeping
only what is normative and verified.

- **I-1** Usage error redefined as a bad argument, whether the parser
  or a later check finds it, with the build's examples: `member` /
  `address` with no keys or seeds (`member.rs`, `address.rs`), a
  malformed or repeated `@i=` (`keys.rs` `binding`, `one`), `verify
  --against` without an md1 card (`verify.rs` `read_md1`),
  `--seed-language` without `--seeds` (`seat.rs`); matches
  `exit_codes.rs` ("clap errors and bad-argument values") and md-cli's
  `BadArg`. The parser-scrub sentence and status (d)'s "a usage error
  never echoes a seed" dropped (`keys.rs` quotes the `@…` token); the
  paragraph now says a usage error may quote the argument it refuses,
  a malformed `@i=` binding quoted as given.
- **I-2** Scoped to verbs that take an `mr1` card argument, `create`
  (template) and `upgrade` (md1 card by design) named as outside it.
  Seed words / ms1 / mk1 / md1 there: exit 2, never echoed
  (`CardString`, clap `ValueValidation`). Other non-`mr1` values: only
  "never echoed in full", `units` reading a single one as a template,
  other verbs refusing it, a bare integer possibly quoted with the
  named-flags hint; the per-verb codes (1 for `decode`/`verify`, 2 for
  `repair`, 2 for the `mr1_only` verbs, 1 for `units`' no-`(` value)
  are left to the build. Status (d) and Build impact (6) rewritten to
  match (Build impact (6) now cites `Failure::usage` and
  `redact_secrets`).
- **M-1** §7 `current`: a slot whose row leaves no spending path (a
  marked row can; `Evaluator::slot_refusal`, `Error::NoSpendingPath`)
  or whose (0, s) is invalid ends the run; the spec now has the
  earlier slots' answers, prints **and refusals** printed first. The
  build collects refusals in `refusals` and prints them only after the
  loop, so `answer(...)?` loses them: recorded as E45 **Build
  follow-up (1)**, and Build impact (5) now says "except" that. Status
  (c) says "a no-path row or an invalid (0, s)". The r59 note that the
  case "is defensive" is withdrawn: the no-path case is reachable on a
  decoded card.
- **M-2** `units`: one clause, "a template's parse error naming a
  secret in it by its kind instead of quoting it", accurate to
  `redact_secrets` (which redacts what `secret_kind` names); the kind
  list dropped.
- **N-1, N-2** moot: the paragraph no longer quotes the seed-words or
  bare-integer texts.
- **N-3** "(several arguments are a card)".
- **N-4** §3 `repair`: "(1 when its output cannot be written, §7
  "Input and output", E45)".

Also dropped as over-specified: the closed-stdout (`>&-`) known-limit
sentence (still tested by `m11_fold_stdout_closed_known_limit`, Build
impact (7)). Status heading now "reviewed at r59 and r60", with r60's
counts and report name, all folded. One pre-existing over-long status
line (the (e) clause) reflowed. Every '-' line in `git diff` checked:
all are from the r59 fold or earlier E45 work (replaced phrases and
reflows); this round replaced only lines the E45 fold itself added,
plus §3's `repair` line (words kept, a parenthesis appended). No
added line exceeds 80 columns.

## r61 fold (spec thread, inline)
- I-1: usage error is now a closed list (parser errors + named later checks + card-argument rule); other refused arguments exit 1, with the build's examples. Status (d) and Build impact (6) updated.
- M-1: `verify --against` with an empty value. M-2: Build impact (6) names `export` (stub) as the exception. N-1: "may be quoted".
- Heading: reviewed at r59–r61.

## r62 fold (spec thread, inline)
- I-1, I-2: closed list replaced with r62's wording (adds --accept-seed-language; names member/address/current card refusals; 'a card string that does not decode' among exit-1 examples); 'any verb' narrowed to 'any verb taking an mr1 card'. M-1: export/stub --network note in Build impact (6). N-1: 'empty or blank'. N-2 left.
- Heading: reviewed at r59–r62.
