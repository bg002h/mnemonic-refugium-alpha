# REVIEW-mr1-r223 — journeys round 6 fix-list items (b787ae25)

Scope: `git diff ccbdfd60 b787ae25 -- design/SPEC_refugium_mr1.md`
(+202/-9): the §4 status entry "Journeys round 6 fix-list items"
(L5953-6066) and the body edits at §3 (L7210-7222, L7393-7398,
L7758-7777), §4 (L8185-8214), §7 *Input and output* (L14703-14714) and
§7 `create` (L15292-15297). I read the build at `2a3ba11` in a scratch
worktree (since removed): `mr-cli/src/{create.rs,common.rs,repair.rs,
create/hotrun.rs,verify.rs}`, `mr-codec/src/{error.rs,kits.rs,
seating.rs,header.rs}`, `mr-cli/tests/jf6_items.rs`, snapshots, the
vector `m6_pay_vec_purpose_truncated_refused`, errata E56 (Minors
batch A, Nits batch B, choices 39-50), E54 R4-13, and
`/mnt/project-files/journeys/FIXLIST-r6.md` plus `reports-r6/J1.md`.

Line numbers are of `design/SPEC_refugium_mr1.md` at `b787ae25`.

Tally: 0 / 5 / 9 / 6

## Verified (no finding)

- Item 1: the six values are plain `String` args (`create.rs` L205-249,
  `verify.rs` L88-99, `upgrade.rs` L187-225) refused by `Failure::fail`
  (`hotrun.rs` L32-33 and beside it), exit 1. The cites to the closed
  list (L14670-14701) and to `--first-hot-child` without `--hot-child`
  (§7 `create`) hold. No other spec place calls these values exit 2
  (L12510-12515, L12830, L15396, L15661-15672 checked).
- Item 2: `REMINT_SHEET_KEYS` at `kits.rs` L767, used at L775, L789, and
  the PR 50 entry (L5066-5072) say what the entry says. The fix list
  files the bag-sheet line under R6-6 (FIXLIST-r6 L165-177), as stated.
- Item 3: `create.rs` L2883-2894 prints "card length: <n> symbols in 1
  string" / "… in <k> chunks", counting `chars()` of each string,
  `mr1` included, before "set id:"; `upgrade` reaches it
  (`run_upgrade` → `run_mapped` → `run_numbered`). `common.rs`
  L231-238 holds the as-built refusal tail quoted in L7769-7773.
- Item 5: `kit_copy_text` (`error.rs` L3441-3445) and the hot form
  (L3524-3527) match L8191-8202 word for word; E54 R4-13 does record the
  unfolded extra-plate clause.
- Item 6: `MixedCase` (`error.rs` L1817-1822) matches L7393-7395.
- Item 7: the vector pins "the card header ends inside its purpose
  number field" for `decode`; `repair.rs` L96-149 appends
  `PRE_RELEASE_REMINT` for that form only.
- Item 8: `typed_j` (`create.rs` L606-610); row
  `jf6_n_j6_hot_without_the_at_reads_as_the_seat` (L4086-4101) asserts
  equal output.
- All file:line cites in the Build impact and the "Cited by § and line"
  list land on the named code or text.
- Style: every added line is at most 74 characters; no line starts with
  a list marker; no gendered pronouns; quotes, backticks and parentheses
  balance in every changed paragraph; rewraps are local; no text lost
  (the old "(§1a): ask for a copy" sentence is replaced by design).

## Important

**I-1. The per-chunk example is an impossible card (L7763-7764,
status entry L5980).** "… in 3 chunks of 96, 96 and 98": §3 (L7447)
caps a string at 93 data-part symbols, so with `mr1` a string is at most
96 characters and 98 cannot occur. The built cards' full chunks are 93
(`pe__create_height8_out.txt`: 93, 93, 93, 93, 93, 85;
`m13a_fold_r5__3of5_create.txt`: 85, 83). An example that a reader can
never see, in text whose whole purpose is counting characters, misleads.
*Fix:* use a real build's numbers, e.g. "card length: 550 symbols in 6
chunks of 93, 93, 93, 93, 93 and 85".

**I-2. The lead's <kind> contradicts the notes in `member` and
`address` (L8203-8208; status L5995-5999).** In those verbs a record
supplies no key: `earlier_notes_by_seat` sets `give_kind` to "plate (a
record only confirms a seed here)" (`seating.rs` L3608-3612), so the
note on an earlier-round record ends "give this set's plate (a record
only confirms a seed here)". The lead would say "give this set's records
of those seats" or "keys", advice the same refusal's note contradicts.
*Fix:* add "in `member` and `address`, where a record supplies no key,
<kind> is "plates" whatever the notes' keys are", with a test there.

**I-3. The lead is not fully specified (L8203-8213; status L5995-5999;
Build impact (4)).** (a) Number: the template is plural only ("<keys>
are", "seats <seats> are", "those seats", "plates"). One missing seat
with one earlier-round plate meets the trigger as written; the result,
"plate 1 are round 0's, and this card's seats @0 are at round 1", is
wrong, and the lead then repeats the one note in full. (b) <seats> is not
defined in the body (the example in Build impact shows "@0 and @1", but
the refusal names seats "@1 (letter B)"). (c) The trigger says "each of
a key at its own seat index in one other round x" but not whether a
seat with two such keys (a plate and a record) counts once. *Fix:* fire
only when at least two missing seats each have such a note (or give the
singular forms: "<key> is round <x>'s, and this card's seat @<i> is at
round <y>: give this set's <kind> of that seat; "); define <seats> as
"@i" joined by `and_list`; add a singular-or-no-lead test row.

**I-4. §3's `repair` bullet still promises the advice item 7 removes
(L7476-7481).** It reads, for "any other string that passes the checksum",
"warning: the [corrected ]string passes the checksum but is not a card
(<the refusal>): check it character by character against the engraving:
…". The new L7213-7218 says the truncated-purpose form ends instead with
the re-mint sentence; the build also drops the advice for the other two
pre-release forms (`repair.rs` L131-134: no tail, or the caveat alone when
corrected). The two passages now disagree, and the defining one is
stale. *Fix:* in L7476, add "(but a refusal at the purpose number field,
§3 *Purpose number on the card*, which already says to re-mint, takes no
'check it character by character'; the truncated form adds ': ' and the
re-mint sentence; after a correction each keeps the caveat)".

**I-5. The chunked card-length form is not fully specified (L7762-7765;
status L5979-5981).** Only a three-chunk template is given ("of <n0>,
<n1> and <n2>"). Not said: the two-chunk form ("of 85 and 83"); that
the list is given for every k (the stress snapshot is "5,803 symbols in
61 chunks": a 61-number list on the `create` line and on every kit's
digest line); that "in order" is chunk-index order (chunks numbered from
0), while the CLI refusal's "string <i>" is the order the strings were
typed. *Fix:* state "each chunk's length in chunk order, `and_list`
joined ('of 85 and 83'; 'of 93, 93 and 85')", say the list is given for
every k (or compress runs, "93 (×5) and 85"), and that a refusal of
string i is compared with the chunk that string is.

## Minor

**M-1. Two sources are misattributed to the fix list (status
L5987-5989, L6000-6001).** FIXLIST-r6.md has neither "after `mr1`" (it
says only "Add the typed length at `error.rs:1830`", L283) nor "plates 1
and 2 are round 0's: this card is round 1: give round 1's plates"; both
are the J1 report's (`reports-r6/J1.md` L188, L204), as E56 also says
("The report's 'lead with …'"). *Fix:* "the J1 report asked for …" and
"The J1 report's form".

**M-2. "A note on another missing seat after that seat's name" is not
what is built (L8186-8188; status L5993-5995).** `seat_missing_text`
(`error.rs` L3531-3550) prints every other seat's notes after the
joint list: "(seats @1 (letter B) and @2 (letter C) are missing too;
<note>; <note>)". The "as built" claim holds only for one other seat.
*Fix:* "the notes on the other missing seats after their 'missing too'
list, each after '; '".

**M-3. Item 7's as-built `repair` text is incomplete (L7214-7218).** The
build's warning has "the corrected string passes", the plural forms
("the strings pass … are not a card"), and, when characters were
corrected, keeps ": `mr repair` corrects up to 4 substitutions per
string, and a string with more errors can be corrected to another valid
string" after the re-mint sentence (`repair.rs` L97-102, L121-130).
*Fix:* add "([corrected ]; plural forms as below; the caveat kept after
it when characters were corrected)".

**M-4. Item 7's reason is thin and does not cover `decode` (L7217-7221;
status L6021-6025).** "The vector pins it" is no reason: the same batch
regenerated the vectors that carry the mixed-case text. And §3 has every
verb add the re-mint sentence to the other two pre-release forms
(L7187-7197), so a reader asks why `decode` of the truncated form gets
none. Also L7199-7200 still says a pre-release card "reads 0, 1 or a
non-minimal varint here", leaving out the third form the new text names.
*Fix:* give the reason `decode` keeps the bare text (e.g. a truncated
header is also every too-short string's refusal, so a re-mint sentence
there would misdirect; `repair` adds it because the string passed the
checksum, so it was not mistyped), or add the sentence to every verb;
add "or ends inside the field" at L7199-7200.

**M-5. The R6-9 guard does not test `--bundle-account` (Build impact
(1), L6035-6038).** `jf6_r6_9_malformed_hot_family_values_exit_one`
(`jf6_items.rs` L3495-3535) tests `--first-hot-child Z`, `--retire-child
A/18/0`, `--hot-on 12345`, `--compromised xyz` and `--hot-child Z:24`. It
has no `--bundle-account` case, so one of the six values the spec now
files under exit 1 has no guard. *Fix:* Build impact (1): "the row gains
`--bundle-account C:85:0`, exit 1".

**M-6. Which lines carry the card length is ambiguous (L7765-7768).**
"Every kit's digest line, in both forms above" sits right after the two
card-length forms. It can be read as those forms instead of the
every-kit and executor-mode digest lines. "The line goes wherever the
digest goes" could also take in the sealed bag label and `export`'s card
labels (§7). The status entry's "in both its forms" is clearer. *Fix:*
"Every kit's digest line, the every-kit form and the executor-mode form
alike, current or marked 'old set', ends …", and say whether the sealed
heir's bag label carries it.

**M-7. Build impact (3) is incomplete (L6041-6047).** `KitCard`
(`kits.rs` L583-610) holds no string lengths, so `digest_line` needs a
new field fed by `create` and `upgrade`. The per-chunk list re-pins every
chunked `create` snapshot (`m13a_fold_r5__3of5_create`,
`__older12_create`, `__decaying_create`, `__stress_create`,
`pe__create_height8_out`), and the kit suffix re-pins every kit-notes
snapshot and vector that carries a digest line. No test is named for the
executor-mode form or for an `upgrade` run's kit and line. *Fix:* list
these.

**M-8. The heading claims "E56 choices 39 to 50", but four are folded
(L5953-5954).** Choices 39, 45, 46 and 48 are folded. Choices 40-44, 47,
49 and 50 are build wordings the spec does not hold. None of these
appears in the spec: "keep `--network` as it is", "no epoch of slot <s>
can be handed out", "build its PSBT here and have the other signers sign
it in step (4)", "the --sibling value k", "nothing on this card checks
these seeds". *Fix:* say they stay the build's wording where the spec is
silent (E56 lists them as no spec-thread items), or narrow the heading to
the choices folded.

**M-9. The toolkit commit `b29a7ab` is not what E56 records
(L6060-6064).** E56 at `2a3ba11` says only "Toolkit manual: `45-mr.md`
mirrors every changed text" for both batches, with no commit; `b29a7ab`
appears nowhere in the build tree. *Fix:* name the source of the hash
(the fix-list thread's report) or drop it; keep "as E56 records it" for
the content only.

## Nit

**N-1.** Status items (6) and (7) give "(*default*, as built)" with no
reason in the entry (L6017, L6025); the reasons are only in the body.
Add a clause each, as items (1), (3), (5) and (8) do.

**N-2.** Item (3) changes the built "`mr create` printed" to "or `mr
upgrade`" because `upgrade` prints the line too (L7775-7777). Item (6)
keeps "as `mr create` prints it" though its own reason says `create` and
`upgrade` print lower case (L7397-7398). Either is fine, but say why the
two differ. The ms1 plate's mixed-case refusal (L10658-10660) also still
has no next step, the J7 N-5 complaint.

**N-3.** §7 `create`'s print list (L15711-15716) and `upgrade`'s
(L16380) do not mention the card-length line §3 now pins; add "the card
length (§3)".

**N-4.** The kit line says "symbols" and the refusal says "characters,
`mr1` included", for one count. Since the kit suffix is new text, "<n>
characters" would match the refusal the user compares it with. The CLI
line can stay as built.

**N-5.** `repair`'s own refusal (L7462-7465, "count its characters and
check each against the engraving") gives no length to compare with,
though it is the case J1 N-2 is about. Consider the same "card length
on your kit notes' digest line" pointer (choice 46 left `repair`'s
refusals unchanged; the spec may still say so).

**N-6.** L14709-14710 says the closed list "names a malformed
`--hot-record`, `--hot-key` and `--hot-parent-fp`". It names only
`--hot-parent-fp` explicitly (L14684). The other two are the parser's own
errors, named in §7 `create` (L15664-15667). *Fix:* "the closed list
and §7 `create` name …".
