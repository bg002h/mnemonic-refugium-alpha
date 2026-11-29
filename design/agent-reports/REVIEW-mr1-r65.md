# REVIEW-mr1-r65 — adversarial review of the E47 fold (uncommitted)

Scope: `git diff` of `design/SPEC_refugium_mr1.md` against master
`96f7e8a` (497 insertions, 22 deletions) and the new
`design/agent-reports/FOLD-e47.md`; source
`origin/claude/project-thread-o0042a:design/SPEC_ERRATA_mr_v0_1.md`
§E47; build head `23b6c35` (`crates/mr-cli/src/create.rs`,
`create/{hotrun,sibling,policy}.rs`, `common.rs`, `verify.rs`,
`export.rs`, `crates/mr-codec/src/export.rs`); build FOLLOWUPS
`mr-spec-errata-e47`, `mr-m13a-allowlist-refusal-texts`,
`mr-m11-passphrase-prompt`, `mr-m13a-forward-seeds-route`. Line
numbers are the working tree's.

**Counts: 0 Critical, 2 Important, 9 Minor, 6 Nit.**

## Checked and found right

- **Every E47 reading is folded** where a reader looks for it: (a) §4
  L4108; (b)/(c) §7 L8563; the allowlist §7 L8143 ff.; (e) §7 label
  bound and pointers at `--role` (L8576) and §5c's device name
  (L6718); (f) L8734; (g) the parser bullet; (h) L8852; (i) §6 L7633;
  (j) §5c L6192 and L6479, synopsis L8293; (k) §5c L6901; (l) §2
  L3014 and §9 Q38; (m) L8888; (n) L7085; (o) L6293; (p) L7091; (q)
  L8948. The texts quoted from the build match its source verbatim
  (`hotrun.rs:116`, `:530`; `sibling.rs:124`, `:177`;
  `create.rs:1221`, `:1285`, `:1815`; `noecho.rs:22`;
  `export.rs:461`).
- **`--next` prefix.** "at least 8 … and at most 16" is consistent
  with the rest of the spec (no other place bounds it); the longer run
  is refused inside `parse_member` called by clap's `value_parser =
  parse_next`, so it is genuinely "an error the argument parser finds"
  and inside E45's closed list's first item; the CLI wrapper strips the
  echoed `--next <value>` head (`export.rs:148-156`), so the value is
  not quoted. A prefix matching no card is exit 1 and quotes the (≤ 16)
  prefix, as the allowlist admits.
- **`--hot`/`--hot-on`** as parser errors: the synopsis nests them
  (`[--hot-child … [--hot @j [--hot-on …]]`), consistent with exit 2
  in the closed list. `--first-hot-child` and `--sibling-keys`-first are
  post-parse, exit 1: consistent.
- **Hot seat `--keys`** (§5c L6191) and the §7 synopsis sentence
  (L8293) agree; §4's "`create` takes every key as `@j=`" does not
  require a binding per seat, so nothing contradicts it.
- **`verify` quote** matches `verify.rs` `given_id` (value is hex by
  `parse_hex` before the length test).
- **The open-consent bit** half of reading (i) agrees with §3 L3205
  ("written only then").
- **Forward `--seeds` route** matches `history::cross_card_guard_given`
  and FOLLOWUPS `mr-m13a-forward-seeds-route` (resolved `deb15d8`);
  Build impact (12) closing E44's build follow-up (1) is accurate.
- **Regressions.** All 22 '-' lines checked: 19 are reflows at an
  insertion point with every word kept; L312-315 (old E45 sentences)
  are the intended replacement, and their content survives in bounded
  form (template errors naming secrets by kind → the template rule's
  "named by what it looks like"; bare integer quote → ≤ 64 bits); no
  vector, requirement or sentence lost.
- **Owner-ruling consistency.** No reading marked *default* contradicts
  a ruling in the status block or §9 (Q8's heir file is unaffected by
  naming its path by flag; Q25/Q26/Q27 texts unchanged). The ruling
  entry's exception list (seed-print channel, `--word1` words,
  `repair`, `verify`) and the §7 text agree; labels sit in the typed
  list, as the ruling words it.

## Critical

None.

## Important

### I-1: "Questions on stdin" and "Order of the run" drop §5c's per-seed passphrase prompt, which the spec keeps and the build owes

L6901-6924, L8852-8864, status L2602. §5c L5775 (r19 M3) gives every
seed-taking verb "`--passphrase <n>=…` … **or a prompt per seed**", and
the E45 entry (L2330) records that the missing prompt is *a build gap,
not a reading*: "§5c keeps `--passphrase <n>=…` and the prompt". The
build still lacks it for `create` too (FOLLOWUPS
`mr-m11-passphrase-prompt`, `open`, tier `v0.1-blocker`: "no `create`
seed asks for a passphrase"). The fold now says "`create` asks its
questions on stderr … **in this order**: [second passphrase; own-card;
device name]", which reads as the complete list, and "These [template
refusals] depend on no answer on stdin, so they come before the hot
child's questions", which becomes false once the per-seed prompt exists
(it is read at "the seeds" step, before the guardrails). A port
following the fold would build no per-seed prompt; the echo-off rule is
also stated only for the second passphrase. Build impact (9) says
"match the build default" without noting the gap.

Fix: in §5c L6901, after "in this order:", insert: "(besides §5c's
prompt per seed, r19 M3, which asks each given seed's passphrase when
`--passphrase` does not give it, as the seeds are read and before every
question below, read as the second passphrase is: echo off, compared
nowhere, never printed; a build gap, E45)"; in "Order of the run"
L8862 replace "These depend on no answer on stdin, so they come before
the hot child's questions" with "None of these but the seeds' own
passphrase prompts depends on an answer on stdin, so they come before
the hot child's questions"; in Build impact (9) append "; §5c's prompt
per seed stays the build gap E45 recorded (`mr-m11-passphrase-prompt`)".

### I-2: §6 "At `create`" relaxes the sentence just before it without saying so

L7626-7641. The existing rule: `open`-set locks are excluded "only
where their opening has been consented to: by `--open-slot` at this
hand-out, or, for a marked row, by its open-consent bit". The new
sentence: `create`'s deadline test "leaves such locks out on every row"
(the build: `deadline_verdict(…, true)` for every slot,
`create/policy.rs`), with or without `--open-slot`. For an **unmarked**
row at `create` without `--open-slot`, whose `open` lock is within
`--min-lead` at the first receivable epoch, the prior text refuses
(unless `--accept-deadline`) and the new text does not. The reading is
defensible (§6 L7434: "only a marked row is refused there, since an
unmarked row meets the test again at every hand-out"; the hand-out
deadline check still applies), but it is a change to what `create`
refuses, placed as an interpretation, and the status entry and
FOLD-e47 say no reading changed anything ("none … changes what `create`
mints"; "No reading was tightened or changed"). A reader now has two
adjacent normative sentences that disagree for `create`.

Fix: open the new text with the scope and say it overrides:
"**At `create`** (*default*, E47; this replaces the consent condition
above for `create`'s own check) …"; and in the status entry, item (i),
append: "this relaxes, at `create` only, the sentence before it: an
unmarked row's `open` lock is no longer refused there by the deadline
guardrail without `--open-slot`, since the hand-out re-tests it"; and
in FOLD-e47 "Notes for review" record the same.

## Minor

### m-1: the typed-`@j` exception is narrower than the build's ("a flag value between backticks" vs "anything between backticks")

L4115-4117. E47 and `create.rs` `Numbering::line` leave **anything**
between backticks unmapped ("a flag value or command the user types").
Backticked text in `create`'s prints is not always a flag value: the
row echo "off: unit 3 = `pk(@6)` `after(…)`" (§7 L9530) and stored
template fragments are left as is by the build, but the fold's wording
would have a port append " (typed @j)" inside them.

Fix: "anything between backticks (a flag value or command, which the
user types in the typed numbering, `` `--keys @j=<key>` ``, `` `--word1
@j` ``, `` `--accept-typed-letter @j` ``, or a template fragment)".

### m-2: the cross-card-impossible print is one line for all such cards, not one per card

L7091-7096. `create.rs:1796-1819` `crosscard_impossible` collects every
given card with no letters, no fingerprint and no `--sibling-keys` and
prints **one** line, `for {}` = their names joined by ", " ("md1
<8 hex>"). The fold says "for each given md1 card …, "… not possible
for <md1 …>: …"", implying one line per card.

Fix: "…on a run given no seeds, one line naming every such card, "the
cross-card hot/cold check was not possible for md1 <policy id prefix>,
…: no seat letters, …""

### m-3: `--sibling`/`--bundle-card` "any other value is a usage error" over-claims, and does not say which closed-list item it is

L8563-8567. The build's `CardString` parser (`common.rs` ~L430) checks
only the `mr1`/`md1` prefix; a value that starts `mr1` or `md1` and
does not decode is refused later, exit 1 (`sibling.rs`: "`--sibling`
value k: not an md1 card: …"), matching E45's "a card string that does
not decode … exits 1". "A value is one card; any other value is a usage
error" makes a non-decoding card exit 2. It also adds an exit-2 case
without tying it to E45's closed list (it is in the list only because
the argument parser raises it).

Fix: "A `--sibling` or `--bundle-card` value must start `mr1` or md1
(a chunked card's strings in one value, separated by spaces); any other
value is refused by the argument parser (a usage error, exit 2, in the
closed list above) and never echoed, a seed-like value named by its
kind; a value with that prefix that does not decode is a refusal
(exit 1)."

### m-4: "A usage error names the argument … never by its text" contradicts the quotes the allowlist keeps in usage errors

L8132-8135. Two usage errors quote typed text by the fold's own rules:
a bare integer card argument ≤ 20 digits (same paragraph, exit 2 for
`member`/`address`/`current` by the closed list; build
"`` `123` is not an mr1 string ``") and a known flag name given to a
verb that lacks it ("unexpected argument '--epoch' found",
`clap_message`).

Fix: "A usage error names the argument it refuses by its flag and
position, never by its text (a malformed `@i=` binding included),
unless that text is a typed value the allowlist below lets `mr` quote
(a bare integer as above, a flag name)".

### m-5: the label bound's "combining marks not counted" reads as applying to all three limits

L8233-8237. In `label_secret` (`common.rs:869-880`) the 12-character
token limit skips combining marks, but the 40-character limit is
`name.chars().count()`: every Unicode scalar value, combining marks,
spaces and separators included. The parenthetical after the three
limits is ambiguous; a port could exempt combining marks from the 40.

Fix: "…more than **40 characters** (Unicode scalar values, spaces,
separators and combining marks included), more than **5 words**, or a
token of more than **12 characters** (its combining marks not counted;
the longest BIP-39 word has 8 letters)…"

### m-6: the seed-count bullet now reads as printing the per-group advice on every run

L7081-7089. The unchanged first sentence says `create` "prints the
per-group advice of §3" when the heir's seeds exceed 16; the new
sentence gives the count line "With `--hot-child`". In the build both
come from `hotrun::seed_count_lines`, called only in the hot run
(`create.rs:1635`), so without `--hot-child` neither prints. As folded,
a reader cannot tell whether the advice is conditional.

Fix: replace "and, when the seeds … exceed 16, prints the per-group
advice of §3. With `--hot-child` it prints" by "and, with
`--hot-child`, prints", and after the count rule add: "and, when N
exceeds 16, "more than 16 seeds: an heir holding more runs `export`
once per group of at most 16 seeds" (§3's advice; *default*, E47)".

### m-7: §5c's device-name question is placed "beside the child's words", which the new order puts after it

L6714-6718 vs L6908-6911 and L8858-8878. Unchanged text: "Beside the
child's words `create` prints "load child …", and it asks for the
device's name". The fold makes the name the last stdin question,
answered before the report, and the words are printed in the report.
Also "so a refused name repeats the run's questions" (L6911) reads as
`mr` re-asking; the build exits 1 and a rerun asks again.

Fix: at L6716 "…and, before the report (the last question on stdin,
§5c "Questions on stdin"), it asks for the device's name…"; at L6911
"checked … as soon as it is read; a refused name ends the run (exit
1), and the rerun asks every question again."

### m-8: §6 "Unengraved sets" still says `create` ends by printing the set id

L7744 vs L8948-8951. The closing checklist folds §6's lines "but the
set id, which is printed above"; §6 says "`create` and `upgrade` end by
printing the set id and "this set is unrecoverable …"". A port
following §6 prints the set id at the end.

Fix at L7744: "`create` and `upgrade` print the set id and end with a
closing checklist (§7 "The closing checklist") holding "this set is
unrecoverable …"".

### m-9: the typed-value list is closed but omits values the spec's texts quote, and says nothing of addresses and descriptors

L8147-8155. The list has "a number", "an enumerated value", "a
derivation path", but not a **seed letter** (`--seat-map`,
`--first-hot-child L`, "seed <L>"), a **child** `<L>/<len>/<i>`
(`--retire-child`, "named by `--retire-child`"), or a **bundle entry**
(`held:84:0`, merged "`--bundle-account …` is given twice"). FOLD-e47
counts them as "parsed letters, numbers", but under "only when it
parsed as" a reader must guess. `upgrade`'s `--funded-address <addr>`
and `--witness-descriptor` are user-typed public values the list does
not admit, so a witness-mismatch refusal could not show them; that
should be a decision, not an accident.

Fix: add to the list "a seed letter A … P, a BIP-85 child
`<L>/<len>/<i>` and a bundle entry, printed from their parse"; and
either add "an address or descriptor that parsed for the card's
network" or state "a `--funded-address` or `--witness-descriptor`
value is named by its flag".

## Nit

### n-1: the `00000000` warning is only on a card that carries fingerprints

L3014. `create.rs:1282` warns only `if !a.no_fingerprints`. Fix: "and,
on a card with the Fingerprints TLV, `create` warns on it".

### n-2: `verify`'s 16-hex quote is listed as an exception though it is a typed value

L8165-8168 and the ruling entry: a 16-hex set id or digest is already
in the typed list (L8149). Harmless (the ruling words it so); a clause
"(already a typed value; listed so no other length is quoted)" would
stop a reader looking for a difference.

### n-3: the `--next` parenthetical describes the build's old behaviour as if it were the spec's

L9911-9912 "(before E47 a longer prefix parsed and was refused, quoted
whole, …)": the spec never said that; the build did. Fix: "(before
E47 the build parsed a longer prefix and refused it, quoted whole, …)".

### n-4: status-entry accuracy

L2518-2615. "review counts TBD" must be filled; reading (g)
(`--passphrase` never echoed) has no Build impact line of its own
(implicitly (3)); "(d) … the E45 sentences that let … a bare integer be
quoted are replaced" overstates: a bare integer is still quoted, now
bounded. Fix: "…are replaced by bounded forms there".

### n-5: "a network or language name" in the library-error bullet

L8207: network and language names are typed values (L8152); the
mapped ones are the names that failed to parse. Fix: "an unknown
network or language name".

### n-6: the order of the run leaves out the build's first check

L8852. The build refuses a mainnet card before the template
(`network.check_mint_allowed()`, plan D7, Pr provisional; §9 Q35). Not a
spec rule as worded, but "reads and checks in this order: the template
…" is otherwise exhaustive; add "(after §9 Q35's refusal of a mainnet
card while Pr is unregistered)" or leave a note in FOLD-e47.
