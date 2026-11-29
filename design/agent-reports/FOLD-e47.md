# FOLD-e47 — build erratum E47 (M13a `create`) folded into SPEC_refugium_mr1.md

Source: build branch `claude/project-thread-o0042a` (head `23b6c35`),
`design/SPEC_ERRATA_mr_v0_1.md` §E47 (written against `7b44a1d`,
completed at the M13a whole-diff review folds r1–r10), checked against
the build's `crates/mr-cli/src/create.rs`, `create/hotrun.rs`,
`create/sibling.rs`, `create/policy.rs`, `common.rs`, `keys.rs`,
`verify.rs`, `crates/mr-codec/src/export.rs`, `guard.rs`, `error.rs` and
`history.rs` on that ref. Build FOLLOWUPS: `mr-spec-errata-e47`,
`mr-m13a-allowlist-refusal-texts`, `mr-m13a-forward-seeds-route`
(resolved `deb15d8`). Base: master `96f7e8a`. Not committed.

## Owner ruling recorded

- **Output allowlist** (Brian, 2026-09-30 04:19, decision card). In
  every verb, on stdout and stderr, `mr` quotes user-supplied text only
  when it parsed as a bounded public typed value; everything else is
  named by flag and position; exceptions: the seed-print channel, the
  `--word1` nearest words, `repair`'s `'was' -> 'now'`, `verify`'s
  16-hex set id/digest quote. Landed as:
  - §7, new paragraph **"What `mr` quotes: an allowlist"** right after
    E45's "Input and output" (the rule, the typed values, flag-and-
    position naming, files by flag, the exceptions, the report's own
    lines not user text, and a general reading: a spec message text that
    would show any other user value reads as that value named by flag
    and position).
  - Status block: new entry "**Owner ruling: output allowlist**" after
    the E47 entry, and the ruling added to the E47 entry's list of
    owner rulings ("… the hot/cold "keep the flag", and the output
    allowlist below").

## Readings folded (each *default*, E47, under the ruling where it applies)

- (a) Typed `@j` beside stored `@i`: §4 "Placeholders out of
  first-appearance order", after r52 M-4's sentence ("The form
  (*default*, E47): …", the " (typed @j)" suffix, the four left-as-is
  cases, the role table's two columns).
- (b) `--sibling-keys` binds to the preceding card flag; one before any
  card flag refused (exit 1, the build's text); keys mapped by origin
  path, a key at no seat's path refused: §7 `create`, new "**Card values
  and their keys**" after the `--bundle-card` sibling sentences; a
  pointer in the synopsis prose ("`--sibling-keys` binds to the card
  flag before it (below)").
- (c) `--sibling`/`--bundle-card` values `mr1` or md1 only, else exit 2
  never echoed (seed-like values named by kind): same paragraph.
- (d) The allowlist's bounds, adopted as *default*: §7 "Under that
  ruling, …" bullet list: every quoted value bounded (`--next` prefix
  8–16 hex, record path ≤ 255 components, number bounds: bare card
  argument fits 64 bits / ≤ 20 digits, placeholder ≤ 32 bits, parser
  values ≤ 32 bits; range reasons said without the value; `--epochs
  b..a` text; exact hex runs); parser errors never echoing the value
  (kind, name, possible values, position); a flag's values counted "value
  k"; library errors mapped; template parse errors through the vendored
  parsers' vocabulary, "(position N)" dropped beside a named character;
  a value with no `(` never a template; one writer and the panic line.
  Plus the zeroizing own argv copy (end of "Input and output").
- `--next` prefix reconciled: §7 `export` **Grammar** keeps "at least 8
  digits (so it is never an entry's letter)" and adds "and at most 16";
  a longer prefix is refused by the grammar, "an error the argument
  parser finds and so a usage error, exit 2, already in the closed list
  above" (E45's closed list's first item: no new exit-2 check is
  added), with the build's text and the value unquoted; a prefix
  matching no card refused (exit 1). The status entry says the same.
- (e) The label bound (key-shaped refusal; ≤ 40 characters, ≤ 5 words,
  no token > 12; word counting; examples; the residual as E47 states it
  after r8–r10, "a mistake or cut short below 4 letters"): §7 "The
  label bound" bullet; pointers at §7 `--role` ("its name is a free
  label printed on the kits, held to the label bound …, checked before
  any question on stdin …") and §5c's device name ("asked last on stdin
  and held to §7's label bound").
- (f) `--first-hot-child` without `--hot-child` refused (exit 1, the
  build's text), two letters refused; `--hot` without `--hot-child` and
  `--hot-on` without `--hot` parser errors (exit 2): §7 `create`, after
  the `--hot @j` placeholder refusal.
- (g) `--passphrase` never echoed: §7 allowlist bullet on the parser's
  errors.
- (h) Order of the run; every refusal before the report's first line;
  a refused run's stdout (template print, tip line); the "given twice"
  note with the bundle list: §7 `create`, new "**Order of the run**"
  after the kit-notes placement rule.
- (i) Guardrail reading (open-set locks left to the open test at
  `create`; open-consent bit only for a marked row found open with
  `--open-slot`): §6 "Deadlines are checked where a member is produced",
  new "**At `create`**" sentences. Checked against `create/policy.rs`
  (the deadline verdict is called with `open_consented = true` on every
  row; the bit set only when a marked row's open verdict refuses and
  `--open-slot` is given).
- (j) The hot seat's key derived from the child, `--keys @j=` optional,
  a given key must match (the build's refusal text): §5c "Hot seat in
  the template", after the path sentence; a pointer in §7's synopsis
  prose. The search's taken letters: §5c "Hot seed from a BIP-85
  child", after the no-free-letter refusal.
- (k) Questions on stdin (order; only `yes`, any case; no answer or an
  empty name refused, exit 1; passphrase compared by re-derivation,
  never printed; echo off on a terminal with the unix/Windows restore
  behaviour; the cannot-turn-off warning; pipes read as they are; the
  other answers read with echo on): §5c, new "**Questions on stdin**"
  paragraph before "**Cold seed**".
- (l) `00000000` fingerprint warning kept as *default*: §2 "Records and
  surplus plates", after E29's sentence, with the build's text; marked
  *open* and a new **§9 Q38** asks whether to refuse it instead.
- (m) Texts the spec left open, the build's words: §7 `create`, new
  "**Texts the spec leaves open**" list: *Seed prints* (12-word rule
  when no seeds, fingerprint cost and "this card declares fingerprints
  …" on every TLV card, the passphrase's price on every run,
  `--no-fingerprints`' consequences, the seed-change line, the block
  table header, letter lines on the seed-print channel, same-seed
  print as a warning, the `0x00` plate refusal on the second showing),
  *Kits* (layout, non-English word-1 note to stderr,
  `--heir-holds-hot-path` prints), *Bundle list*, *Extra plates*,
  *Siblings* (collision text, undecidable, set-id texts, order of a
  move / other-paths history print, letter reuse for `--bundle-card`
  and its two placements, `--compromised`/`--hot-on` prefixes and the
  shared-prefix refusal), *Hot child* (retired list, hot-child line,
  words on stderr only, cheap hot wallet line, seed count, `--hot-on`
  floor print, the `--first-hot-child` and reserved-index prints first).
- (n) Seed count line and counting rule: §5c "Seed count" (printed with
  `--hot-child`, as the build does: `create.rs` calls it only in the
  hot run).
- (o) Forward cross-card route "with `--seeds`, as the same seed":
  §5c hot/cold guardrail, after the letter-only print.
- (p) Cross-card-impossible print, text and condition (md1 card with
  no seat map, no fingerprint, no `--sibling-keys`; run with no
  seeds): §5c, the existing "With neither letters, fingerprints nor
  seeds …" sentence after "Seed count" now carries it.
- (q) Closing checklist order: §7 `create`, new "**The closing
  checklist**" (§6 "Unengraved sets"' lines but the set id, consent
  lines, signer registration, Jade 16, migrate-on-spend, hot device
  check, and last §6's signer-screen line).

Status block: new entry "**Build errata E47 fold, reviewed at r65**"
(review counts TBD, for the thread) after E46, readings (a)–(q), a
12-item **Build impact** list (all match the build; (12) closes E44's
build follow-up (1)); then the owner-ruling entry.

## Spec texts that quote user values, checked against the allowlist

Changed:

- §7 "Input and output" (E45): "a template's parse error naming a
  secret in it by its kind instead of quoting it" → the template rule
  of the allowlist; "(a bare integer may be quoted, …)" → only one that
  fits 64 bits (≤ 20 digits), else named by its count of digits; "A
  usage error may quote the argument it refuses (a malformed `@i=`
  binding may be quoted)" → named by flag and position, never by its
  text (the build: `keys.rs` `binding`, "`<flag> value k`: a binding is
  `@i=<key>`").
- §7 `export` `--next` grammar: prefix 8–16 digits, grammar refusal
  unquoted (was quoted whole when it matched no card).
- §3 `mr repair`: the old characters marked as an allowlist exception.
- §5c `--word1`: the nearest words marked as an exception, "never the
  word typed" (the build's `Word1NotInList` text has no typed word).
- §7 `verify`: a `--set-id`/`--digest` mismatch quotes the value only
  at 16 hex digits (the build's `given_id`).
- §7 `--role` and §5c's device name: held to the label bound.

Left as they are (consistent with the allowlist):

- "heir <name>'s kit …", "device <name>: …", "`--heir-holds-hot-path`
  hands the hot path to heir <name>", "role carol=helper lists seeds":
  checked labels.
- "`--hot @j`: the template has no placeholder @j" and every `@j`/`@i`
  text: parsed numbers.
- "`--first-hot-child <L>` …", "`--retire-child <L>/<len>/<i>` names
  one", "set <id> …" (`--compromised`, `--hot-on`): parsed letters,
  numbers, 8/16-hex ids (a malformed `--retire-child` is mapped to a
  fixed text by the build).
- "seed <n> is a <language> BIP-39 phrase …", "seed n read as
  <language>: <words>": a parsed language name; the words are the
  seed-print channel.
- "these plates are for <network>; …": computed; "mr: cannot write the
  output: <error>": an OS error, no user text.
- `create`/`upgrade` echoing each row's operations against `mr units`'
  descriptions ("off: unit 3 = `pk(@6)` `after(…)`"): row operations
  and template fragments printed from their parse.
- `export`'s "a prefix that matches the digests of two given cards is
  refused, naming both": the cards' digests are output.
- `upgrade`'s "the refusal names the tag", §4's "naming the path to
  export it at": card content and computed paths.
- The E45 and E46 status entries: records, unchanged.

## Not folded

- The build refuses mainnet minting first (plan D7, while Pr is
  unregistered, §9 Q35); the spec states no such refusal (r66 m-3,
  which withdrew r65 n-6's parenthesis in "Order of the run"). If the
  spec thread wants the refusal, it belongs as a separate *default*
  rule under §9 Q35, not inside an ordering sentence.
- The build's internal names and mechanics beyond what a port must
  match: the single writer's type (`out.rs` `Sink`), `label_secret`,
  `vocab.rs` and its word count (755), `Failure::keep`,
  `KitCard::creator_lines` being off by default in the library, the
  mapping of refusals "once, as `create` ends", the source-scan and
  snapshot tests (`m13a_fold_r5_*`). The spec states the behaviour.
- The byte-for-byte "ordinary run unchanged since `8f00416`" claim and
  its two changed lines: a build regression statement; the spec gives
  the two lines' new texts (files named by flag).
- `mr-m13a-allowlist-refusal-texts`' question (quote again a narrower
  entry, such as a file path or one ASCII word on no BIP-39 list): it
  would amend the owner's ruling, so it is left to the owner; noted in
  the status entry's Build impact (3).

## Open questions

- **§9 Q38**: refuse a `00000000` master-fingerprint record instead of
  warning ("refusing it instead is a question for the spec thread",
  E47). The warning stays the *default*.
- For review: §7 "What `mr` quotes" reads any spec message text that
  would show a user value outside the allowlist as that value named by
  flag and position. This is worded more generally than the build
  states it; none was found in the spec (list above).

No reading contradicted an owner ruling. No reading was tightened
against the build; every Build impact item matches the build. One spec
rule was relaxed to the build's reading (r65 I-2, below): Build impact
(7) now reads "matches the build; the spec text changed".

## Notes for review

- Reading (i) relaxes §6 for `create` only (r65 I-2): before the fold,
  §6 excluded an `open`-set lock from the deadline guardrail only with
  `--open-slot` or a marked row's open-consent bit, so an unmarked row's
  `open` lock within `--min-lead` at the first receivable epoch was
  refused at `create` without `--open-slot`; now `create` leaves it to
  the open test, which re-tests it at every hand-out. The §6 text says
  it replaces the consent condition above for `create`'s own check;
  status item (i) and Build impact (7) record it.
- (before the r65 fold) `git diff` '-' lines: 22, each an in-line insertion point or an
  intended E45 replacement (the three quoted-value sentences above); no
  requirement or vector line dropped (checked by normalising each '-'
  line against the new text and reading the rest).
- No added line over 83 columns except one line of the label examples
  with CJK characters (84 bytes, under 80 display columns).

## r65 fold

Review: `design/agent-reports/REVIEW-mr1-r65.md` (0 Critical /
2 Important / 9 Minor / 6 Nit), all folded with the review's wording,
checked against the build at `23b6c35`. Status entry now "reviewed at
r65 and r66", r65's counts filled, r66's TBD.

- **I-1** §5c "Questions on stdin": the per-seed passphrase prompt (§5c,
  r19 M3) inserted before the listed questions, read as the second
  passphrase is, marked a build gap (E45); "Order of the run": "None of
  these but the seeds' own passphrase prompts depends on an answer on
  stdin …"; Build impact (9) notes `mr-m11-passphrase-prompt`; status
  item (k) notes it.
- **I-2** §6 "At `create`" marked "(*default*, E47; this replaces the
  consent condition above for `create`'s own check)"; status item (i)
  records the relaxation; Build impact (7) "matches the build; the spec
  text changed"; this report's Notes for review record it; the status
  entry's "none … changes what `create` mints" gains "(one, (i),
  changes what it refuses)".
- **m-1** §4 typed-`@j` exception: "anything between backticks (a flag
  value or command …, or a template fragment)", as `Numbering::line`.
- **m-2** §5c cross-card-impossible print: one line naming every such
  card ("… not possible for md1 <policy id prefix>, …"), as
  `crosscard_impossible`; status item (p) says so.
- **m-3** §7 "Card values and their keys": a value must start `mr1` or
  md1, else a parser usage error (exit 2, in the closed list); one with
  that prefix that does not decode is a refusal (exit 1); status item
  (c) matching.
- **m-4** §7 "Input and output": a usage error names the argument by
  flag and position "unless that text is a typed value the allowlist
  below lets `mr` quote (a bare integer as above, a flag name)".
- **m-5** label bound: 40 characters counted as Unicode scalar values,
  spaces, separators and combining marks included; the 12-character
  token limit alone skips combining marks (`label_secret`).
- **m-6** §5c "Seed count": the count line and the >16 advice ("more
  than 16 seeds: an heir holding more runs `export` once per group of
  at most 16 seeds") both printed with `--hot-child` only
  (`seed_count_lines`, called in the hot run). The old unconditional
  "when … exceed 16, prints the per-group advice of §3" is replaced.
- **m-7** §5c "One device, one child": the device's name is asked
  "before the report (the last question on stdin …)", no longer
  "beside the child's words"; "Questions on stdin": a refused name ends
  the run (exit 1) and the rerun asks every question again.
- **m-8** §6 "Unengraved sets": "`create` and `upgrade` print the set id
  and end with a closing checklist (§7 "The closing checklist")
  holding …" (was "end by printing the set id and").
- **m-9** allowlist's typed list gains "a seed letter A … P, a BIP-85
  child `<L>/<len>/<i>` and a bundle entry, printed from their parse";
  addresses and descriptors decided: "a `--funded-address` or
  `--witness-descriptor` value, which the list does not admit, is named
  by its flag" (chosen over admitting them: the owner's ruling lists no
  address or descriptor, and `upgrade` is not built yet, so nothing in
  the build quotes one).
- **n-1** §2: the `00000000` warning "on a card with the Fingerprints
  TLV" (`create.rs` warns only without `--no-fingerprints`).
- **n-2** §7 exceptions and the ruling entry: `verify`'s 16-hex quote
  "already a typed value, listed so no other length is quoted".
- **n-3** §7 `--next`: "before E47 the build parsed a longer prefix …".
- **n-4** status entry: counts filled; "(d) … replaced by bounded forms
  there"; Build impact (3) notes reading (g) is part of it.
- **n-5** library-error bullet: "an unknown network or language name".
- **n-6** "Order of the run" opened "(after §9 Q35's refusal of a
  mainnet card while Pr is unregistered)"; withdrawn at r66 m-3 (below).

`git diff` '-' lines after the r65 fold: 24, checked again by
normalising each against the new text and reading each miss: 15 are
in-line insertion points with every word kept; the other 9 are intended
replacements: the E45 quoted-value sentences (4 lines, bounded forms
kept), m-6's "when the seeds … exceed 16, prints the per-group advice
of §3" (2 lines, now conditional on `--hot-child` with the advice's
text), m-7's "and it asks for the **device's name** (a free label …),
with" (2 lines; the name now asked before the report), and m-8's "end by
printing the set id and". No requirement or vector lost. Added lines
over 83 columns: only the CJK label-examples line (84 bytes).

## r66 fold

Review: `design/agent-reports/REVIEW-mr1-r66.md` (0 Critical /
1 Important / 3 Minor / 3 Nit), all folded with the review's wording.
Status entry now "reviewed at r65 to r67", r66's counts filled, r67's
TBD.

- **I-1** §5c "Questions on stdin": the per-seed prompt parenthesis
  replaced exactly as proposed ("(besides §5c's prompt per seed, r19 M3,
  a build gap, E45: its trigger and answers are §5c's, not fixed here;
  it is asked with the seeds, before every question below, and read
  with the echo off as below, never printed)"), so no trigger or
  empty-answer meaning is invented; "No answer to the second passphrase
  or the name …"; "The second passphrase is compared …". Status (k)
  unchanged, as the review says.
- **m-1** §7 "What `mr` quotes": the two r65 m-9 additions (seed
  letters, children, bundle entries; `--funded-address` and
  `--witness-descriptor` named by flag) tagged "(*default*, r65 m-9,
  under the ruling)"; status item (d) records both.
- **m-2** the per-group advice's narrowing to `--hot-child` runs kept as
  the build's *default*, recorded in status item (n) (a run without
  `--hot-child` that reuses a letter gets no advice; `held`'s own
  advice stands) and in Build impact (11) as a build difference folded
  into the spec.
- **m-3** "Order of the run": the "(after §9 Q35's refusal …)"
  parenthesis dropped; recorded under "Not folded" above.
- **n-1** typed list: "or a set id's 8-hex-digit prefix
  (`--compromised`, `--hot-on`)".
- **n-2** §7 usage-error sentence: the second "below" dropped ("as the
  allowlist requires").
- **n-3** §6 "Unengraved sets": no longer claims a closing checklist for
  `upgrade` (§7 defines it under `create` only): "`create` and `upgrade`
  print the set id and end with these lines (for `create`, in its
  closing checklist, §7 "The closing checklist")".

`git diff` '-' lines after the r66 fold: 24, the same set as after r65
(15 in-line insertion points with every word kept, 9 intended
replacements), each re-checked against the new text; the r66 edits
touched only added text. No added line over 83 columns but the CJK
label-examples line (84 bytes).

## r67 fold

r67 (`REVIEW-mr1-r67.md`): 0 Critical / 0 Important / 1 Minor / 1 Nit,
both folded with the reviewer's wording, not re-reviewed.

- m-1 (r67): the status entry's closing sentence now says two spec
  rules were changed to the build's reading: (i), and in (n) the
  per-group advice's scope.
- n-1 (r67): Build impact (11) says the per-group advice "now follows
  the build" instead of calling it both a match and a difference.

Status entry: "reviewed at r65 to r67", r67's counts filled.
