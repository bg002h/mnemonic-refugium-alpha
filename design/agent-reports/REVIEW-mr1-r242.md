# REVIEW-mr1-r242: journeys round 7, the other spec items (third review)

Scope: `git diff d38eff68 ffaba7a3 -- design/SPEC_refugium_mr1.md
design/FOLLOWUPS.md` (branch `claude/spec-thread-4-vlz8ap`, head
`ffaba7a3`, which folds r240 at `032ab579` and r241 at `ffaba7a3`): the
new §4 entry "Journeys round 7: the other spec items" (L6760 to L6962),
the "wrong keys" entry's re-cited lines (L6644 to L6651), the edits in
§3, §4, §5c, §7, §7a and §9, and the new FOLLOWUPS entry
`mr-r7-spec-thread-items`. Checked against `FIXLIST-r7.md` "Spec items
(for the spec thread)" (R7-1 and R7-2 out of scope), the build on
`origin/claude/project-thread-o0042a` at `5a05b450` (errata E54, E56,
E57 there), mk-cli 0.12.1, ms-cli 0.14.0 and bitcoin 0.32.7 from
crates.io (read only). Line numbers are at `ffaba7a3`.

Tally (C / I / M / N): 0 / 2 / 6 / 6

## What was checked and holds

- **r240 and r241.** Every r240 finding stays fixed. r241's I-1
  (`--privacy-preserving` beside `--from-md1`), I-2 (L12973 to L12977),
  M-1 (one unit picked by <M>, <M> up and <N> down: floor(N) < M ≤
  ceil(M), so they never print equal), M-2 (L17286 to L17290), N-1
  ("each device line") and N-2 (tally lines) are all resolved.
- **Citations, scripted.** All 25 ranges in the "wrong keys" entry's
  Cited-by list (L6644 to L6651) were compared with the old ranges at
  `d38eff68`. 24 are identical text; §5c L12552 to L12664 differs only by
  this fold's own six lines at L12600 to L12605. Every L#### in the new
  entry was printed with the line before and after; each points at the
  text it claims.
- **mk-cli 0.12.1** (`src/cmd/encode.rs`): `--xpub`,
  `--origin-fingerprint`, `--origin-path`, `--policy-id-stub` and
  `--from-md1` exist. `--privacy-preserving` is refused only beside
  `--origin-fingerprint` (L67 to L71, as FOLLOWUPS cites). Nothing ties
  `--from-md1` to a fingerprint, and no clap `conflicts_with` applies.
  At least one stub is required (L80 to L84), which both spelled
  commands give. `--origin-path` goes through bitcoin 0.32's
  `DerivationPath::from_str`, which takes a path with or without `m/`.
  So the record's bare path works, and so does `'` or `h`.
- **ms-cli 0.14.0** `derive --template`: `Template` is Bip44, Bip49,
  Bip84 and Bip86 only (`src/cmd/derive.rs` L71 to L76). The claim
  holds.
- **As-built claims.** `bag_step` (`kits.rs` L2420, the clause at L2442)
  prints the R7-21 clause only when the md1 keys some seat, "seat"/"seats"
  plus `and_list`, with PATH unquoted. `LEAVE_OUT` (`error.rs` L3861) and
  `apply_seat_checks` (`seating.rs` L1508) are as the fold says. The E56
  bind hint and the numbering lead's four forms (`create.rs` L1189,
  L1320 to L1333) match §4 L9333 to L9369. `create.rs` L1156 still has
  "the xpub at <path>". A bare xpub is refused (`plates.rs` L522, E54
  P2 Nits). `member.rs` L481 has `SEED_1`, and `history.rs` L1878 the
  unconditional "never pass". `mr decode` prints "(0, 0) stub: X (the
  `--policy-id-stub X` of every `mk encode` line)" (`decode.rs` L72), so
  "STUB the (0, 0) stub `mr decode` prints" is right.
- **Owner rulings.** J4 §5 point 1 (`verify: passed, but …`, spec PR 50)
  is listed and not changed. No text it rules was touched.
- **House style.** All added spec lines are 74 characters or fewer,
  counted in characters. No gendered pronoun. No list-marker start.
  Backticks, quotes, parentheses and brackets balance in every changed
  paragraph. No miniscript was added. The tally lines are in the house
  form.
- **Privacy.** The sheet's XPUB placeholder keeps the heir's own seats'
  xpubs out of the bag. The route sends the creator to a signer, a
  helper's or co-signer's kit or an extra plate, and never into another
  sealed bag. No new text puts a secret or an xpub in a bag.

## Important

**I-1. Under `--hot-on`, "the lines beside them" drops lines the spec
still requires, and the Build impact skips the whole function that
prints them.** §5c L13403 to L13406: "`create` prints neither the
child's words and the lines beside them nor a device line". Entry
L6884, Build impact L6945 to L6946: "skips, under `--hot-on`, … the lines beside
the words (`beside_words`, L959)".
In the spec, "beside the child's words" is a defined group. It holds
the hot-child line with path, index and letter, "use child … for
nothing else", the passphrase line and §1a's reservation (L13394 to L13396,
L17052 to L17055, L17074 to L17077). In the build, `hotrun.rs` `beside_words`
(L959 to L1017) prints all of these. It also prints the record run's
"taken from its public record, not checked against seed <L>: run the
closing checklist's parentage check before the first deposit" and,
through `screen_prints` (L1016), the screen's "set <id> shares child
… with set <id′>" line.
Untouched text requires those lines under `--hot-on` too:
- L13436 to L13440 and L13977 to L13978: the "shares child" line, "on
  screen and into the kit notes";
- L13970 to L13972 and L17066 to L17068: the record's "not checked"
  line, printed whenever the child comes from a record;
- L13866 (this fold's own letter line): "beside the hot child's
  report".
Built as written, a `--hot-on --hot-record` run would lose its only
online warning that the record is unchecked against seed L, which is a
funds-safety line.
Fix: narrow the drop to the words and the load line. In §5c L13403 to
L13406, write "prints neither the child's words nor the 'load child …'
line beside them nor a device line, and asks no name". Say that the
new note replaces the as-built `--hot-on` load line ("child <len>/<i>
of seed <L> is already on the device of set <id> (`--hot-on`): this
set uses that device; load it on no other device", `hotrun.rs` L1010
to L1013), which no spec text quotes. Reword the entry at L6884 to
match. Change Build impact (10)(b) to: in `beside_words`, replace that
line with the note and drop the device-merge print of `screen_prints`
(`history.rs`, `device_merge_print`), keeping the other lines; skip
`words` (L1022), the name question (L552, L558) and the device line.
Add a test: a `--hot-on --hot-record` run still prints the "not
checked" line and the "shares child" line on screen.

**I-2. §7 `create` still says, unconditionally, that `create` asks the
device name and prints a device line with the load line.** L17028 to
L17032 (untouched): "It asks for the hot device's name and prints one
line per device into the creator's kit notes, with "load child
<len>/<i> of seed <L> on a device that holds no other `mr` hot child"
(one device, one child, §5c, r28 I-3)." Under `--hot-on`, §5c now
asks no name and prints no device line or load line (L13402 to L13409,
L13620 to L13621). §7's label bound (L16396), the order of questions
(L17464), §7a (L20905 to L20908) and §9 (L21524 to L21526) were
updated, but this sentence was not. The toolkit manual mirrors §7, so
the stale text would reach users.
Fix: "Without `--hot-on`, it asks for the hot device's name and prints
…; with it, it prints §5c's 'child <len>/<i> of seed <L> is already on
a device: …' note in their place (journeys r7 J6 §4)". Add L17028 to
L17032 to the entry's Cited-by list.

## Minor

**M-1. The Build impact leaves out a not-yet-built change that item (2)
names.** Item (2), L6784 to L6787, says that `--privacy-preserving`
replaces `--origin-fingerprint FP` in the `--from-md1` command when the
md1 declares no fingerprint for the seat, "not yet built". Build impact
(2), L6912 to L6916, lists only "(2)'s quoted PATH in `kits.rs`
`bag_step` (L2442), and its pin". The change and its test appear only in
FOLLOWUPS `mr-r7-spec-thread-items`.
Fix: add to Build impact (2): "and, when the md1 declares no
fingerprint for a seat, `--privacy-preserving` in place of
`--origin-fingerprint FP` (`bag_step` reads the md1's fingerprints);
test: an `upgrade` of a keyed md1 with no fingerprints prints the
`--privacy-preserving` form".

**M-2. R7-21's owner choice is cited as if ruled.** Entry L6781 to L6782
says "as built, errata E57 "Minors", R7-21 and
its owner choice 1". In E57 (errata L11872 to L11877), R7-21 is choice 1
under "Choices for the owner", which is still open. The same entry
writes E56's open choices as "owner choices 7, 8, 13 and 14, pending the
owner" (L6855 to L6856, L9362 to L9363). §5c L11297 to L11298 says "as
built, journeys r7 R7-21, errata E57 "Minors"" and may stay.
Fix: "… R7-21, its owner choice 1 pending the owner".

**M-3. The hot-record letter line overclaims in a `--hot-on` run.**
L13861 to L13868: "nothing online ties word 1 to the records …
`create` says so …, "… which no online check can confirm"". The line is
unconditional. In the sharing form, the named card is admitted only if
its child entry, child letter included, equals "the record's in a
record run" (L14169 to L14172). So with `--hot-on` the typed word's
letter is compared online with the named card's entry. The line's
"nothing online ties" and "no online check" are then false. (Item (h)
also refuses some mistyped words; r240 N-1 covered that.)
Fix: print the line only in a record run without `--hot-on`, and say so
at L13865. Or, for `--hot-on`, use "…'s letter <X> comes from the word
given in `--hot-record` and set <id′>'s child entry, which no seed has
checked: …".

**M-4. A `--hot-on` record run's tried children lose their only
record.** L14147 to L14150 (untouched): "`create` also writes the
tried children onto the device line, "device <name>: …; tried, not
used: …", so that §7a step (3) retires them with the device". A
`--hot-on` record run can take tried values: (c) applies in every
record run, and a tried child at or below the floor is listed, L14139
to L14143. Such a run now writes no device line (L13405), and the new
note carries no "tried, not used" list. §7a L21018 relies on that list.
Fix: add "; tried, not used: <L>/<len′>/<j>, …" to the `--hot-on` note
when the run had tried values, with "add … and these children to each
device line …". Otherwise state that a `--hot-on` run refuses tried
values. Update L14147 to L14150 and Build impact (10)(b) to match.

**M-5. Build impact (6) leaves out the tests that pin the old constant.**
`ENDS_WITHIN_SCAN` becomes a text built from <M>, <N> and the flag. At
`5a05b450` it is also pinned in `mr-cli/tests/m11_golden.rs` L129
(`snapshots/m11_golden__pinned_constants.snap` L32) and used as a fixed
string in `mr-cli/tests/m14_regtest.rs` L1134, L1858 and L1868.
Fix: add to Build impact (6): "the pinned-constants snapshot
(`m11_golden.rs` L129) re-pinned, and the three `m14_regtest.rs` uses
(L1134, L1858, L1868) matched on the new text's fixed prefix".

**M-6. §4 cites a `mr units` behaviour that §7 `mr units` does not
state.** L9335 to L9336 and L9349 (as built, "the units gloss as built
for R7-17", entry L6856) say "`mr units` labels each key in both
numberings, stored and typed". §7 `mr units` (L19539 to L19558) says
only that an md1's units are "listed in its stored numbering". The
R7-17 labels (`describe::unit_lines_numbered`) are nowhere in §7. The
spec thus points a user at output it never specifies.
Fix: add to §7 `mr units`: "on a template typed out of order, each unit
and key is labelled in both numberings, stored and typed (as built,
errata E57 R7-17)". Or add R7-17 to FOLLOWUPS
`mr-r7-spec-thread-items`.

## Nit

**N-1.** Entry L6771 to L6772: "and `verify --seat-lines` now says what
the check does not bind" reads as a new printed line. Build impact (1)
is "none", and the change is spec prose (L18536 to L18542). Write "§7
`verify --seat-lines` now states what …".

**N-2.** L19469 to L19473: <N> is rounded down in <M>'s unit, so an e_hi
lead of 5 hours under the default prints "no lead of `--min-lead` 30
days (the default) (the longest is 0 days)". "none" is reserved for 0
or less. Say that <N> under one unit reads "less than 1 <unit>", or
accept "0 days" in the text.

**N-3.** L17292 to L17293: "the path, the convention's, reveal no
address". On an `upgrade` sheet the path is the md1's explicit path
(§3; <j> stored, L17273 to L17274). Write "the path, the convention's
or the md1's".

**N-4.** L17278 to L17279: "one per cold seat the kit's seeds fill, in
seat order". On a `create` sheet <j> is typed, so "seat order" could
mean either numbering. Write "in stored seat order" or "in <j>'s
order".

**N-5.** L20819: the recipe's names follow `export`'s spend lines, and
Build impact (9)(b) names `given_seed_name` (`export.rs` L369 to L377).
That function zero-pads to `GIVEN_SEED_01` when 10 or more seeds are
given. The spec text gives `GIVEN_SEED_1` only. Add "(two digits from
ten seeds, as `export`'s)" or leave it as the build's.

**N-6.** Entry L6903, Cited-by §5c: "L12599 to L12605, L13147
to L13152, L12973 to L12977, …" is out of line order. Put L12973 to
L12977 before L13147.
