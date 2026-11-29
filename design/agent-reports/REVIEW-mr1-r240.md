# REVIEW-mr1-r240: journeys round 7, the other spec items

Scope: `git diff d38eff68 d381f541 -- design/SPEC_refugium_mr1.md`
(fold `d381f541`, parent `d38eff68`, branch
`claude/spec-thread-4-vlz8ap`): the new §4 entry "Journeys round 7: the
other spec items" (L6760 to L6918), the "wrong keys" entry's re-cited
lines (L6644 to L6650), and the edits in §3, §4, §5c, §7 and §7a.
Checked against `FIXLIST-r7.md` "Spec items (for the spec thread)"
(R7-1 and R7-2 out of scope), the build on
`origin/claude/project-thread-o0042a` at `5a05b450` (errata E54, E56,
E57 there), mk-cli 0.12.1 and ms-cli 0.14.0 from crates.io (the toolkit
repo was not reachable from this session: 404 on raw, 403 on the API).
Line numbers are at `d381f541`.

Tally (C / I / M / N): 0 / 3 / 7 / 7

## What was checked and holds

- Every L#### the new entry cites points at the text it claims (scripted:
  each range printed and read). The "wrong keys" entry's 21 re-cited
  ranges were compared line by line with the old ranges at `d38eff68`:
  20 are identical, and the 21st (§5c, L12484 to L12596) differs only by
  this fold's own six-line insert at L12531 to L12537.
- J4 §5 point 1 (`verify: passed, but …`, exit 0) is left unchanged: no
  hunk touches it, and the entry lists it for the owner only.
- R7-21: the bag step's `--from-md1` clause matches `kits.rs` `bag_step`
  (L2440 to L2448) word for word, with the condition built ("upgrade &&
  !keyed.is_empty()"). The pins at `jf7_items.rs` L774 to L797 match.
- J2 §4: `create`'s qualified hint and the four forms of the numbering
  lead match `create.rs` L1189 and L1309 to L1331 word for word.
- mk flags: mk-cli 0.12.1 `cmd/encode.rs` has `--xpub`,
  `--origin-fingerprint`, `--origin-path`, `--policy-id-stub`,
  `--from-md1` (repeatable) and `--privacy-preserving`, the last two of
  which are mutually exclusive. So the `--from-md1` command's flag names
  are right. ms-cli 0.14.0 `derive --template` is `bip44|49|84|86` only,
  as the entry says.
- `mr decode` prints the (0, 0) stub: spec §2 L7417 to L7419, and
  `decode.rs` L72 prints "(0, 0) stub: … (the `--policy-id-stub …` of
  every `mk encode` line)".
- §3's new sentence: J4's cNF and cW are both `--no-fingerprints` cards
  that differ in their letters only (r5 J4 L10 to L12), so "differ in
  their seat maps alone" is accurate.
- The build impact's file and line references were opened and match
  (`REMINT_SHEET_KEYS` L781, `bag_step` L2420, `create.rs` L1156,
  `ENDS_WITHIN_SCAN` L36 and its uses at L283 and L304, `seating.rs`
  L4122, `plates.rs` L1805, `seat.rs` L687, `member.rs` L481,
  `export.rs` L369 to L377, `history.rs` L1798 and L1878). N-3 below
  notes one loose reference.
- House style: all 363 added lines are 74 characters or fewer (counted
  in characters). No gendered pronoun. Backticks, double quotes,
  parentheses and brackets balance in every changed paragraph. No added
  line starts with a list marker. Miniscript is untouched.

## Important

**I-1. J7 N-3: the sheet's filled-in records put the heir's own xpubs
in the sealed bag. A bag lost alone then finds every member.**
L17204 to L17218 (§7 kit notes); entry (3) L6781 to L6792.
Before this fold, the bag held the card and the plates of every seat
except the heir's own (L11148 to L11151, "one for every other seat").
The heir's own keys sat outside the bag, on the seat-key lines (L11346
to L11348, "the kit notes, outside the bag"; owner, 2026-10-04,
"Seed-only check" over "Verify then seal"). So a bag found without its
kit lacked the heir's xpubs and could find no address, whenever the
card does not key the heir's seat (L6981 to L6983: "an address needs
every xpub"). With the records filled in, the bag holds every xpub, so
a finder sees every address and balance.
The fold's reason for this does not hold up. It says the lost-bag step
"already treats [a lost bag] as showing every address" (L11205 to
L11207). That wording was the cautious reading of a bag lost alone, and
the fold uses it to justify making it literally true.
Nothing is gained in return. The same kit holds the records outside the
bag on its seat-key lines, and the heir's seeds give them again, so a
re-mint never needs a copy inside the bag. The `<…>` complaint (J7
N-3) is only about values `mr` knows but did not print. The
fingerprint and path are low-sensitivity: the card already carries the
fingerprint, and the path is the convention's.
Fix: fill `<j>`, `<fp>` and `<path>`, and leave the xpub as a capitals
placeholder that points outside the bag, e.g.
`"@1=[d34db33f/m/270028'/0'/1']XPUB"`, "XPUB the xpub of this kit's
seat-key line for seat @0 (outside this bag)". Keep the `00000000`
parenthesis. Then reword the reason at L17212 to L17218 and L6789 to
L6792 to say that the bag still holds no xpub of the heir's own seats.
If the author prefers full records, this is a privacy trade the owner
should rule on (the sealed-bag ruling is the owner's), not a *default*.

**I-2. J6 §4 (b): the `--hot-on` device line "device of set <id′>'s hot
child: …" is a second line for one device, which is the problem the
fold says it fixes. It also contradicts four untouched texts.**
L13333 to L13344; entry L6855 to L6862.
- §5c L13330 to L13332: "one line per device: "device <name>: …"".
- §5c L13348 to L13352: a `create`'s line "**replaces** any earlier line
  for that device name", with "device <name>: if an earlier line names
  this device, copy …". Under `--hot-on` there is now no <name>, so the
  new line replaces nothing and the merge prompt has no name to print.
- §9 L21427 to L21429: "`create` records each child's device name in
  the kit notes, each line replacing the device's earlier one".
- §7a L20811 to L20813: the lost-device recipe starts by finding "the
  device's line ("device <name>: child <len>/<i> of seed <L>; sets …")".
  An owner who has lost "Alice's phone" finds the old line, which does
  not list the new set, unless they followed the "add set <id>"
  instruction. The new line, named by a set, is easy to miss.

Fix (simplest): under `--hot-on`, print no device line at all. Print only
the instruction, naming the line by its child, which both forms carry:
"child <len>/<i> of seed <L> is already on a device: load nothing; add
set <id> to the device line in your kit notes that lists child
<len>/<i> of seed <L>". Drop "its device line reads …" from L13339 to
L13341 and the `device_line_tried` change from Build impact (10)(b).
Otherwise, keep the line, but update L13348 to L13352, L21427 to L21429
and §7a L20811 to L20813 to say that a "device of set <id′>'s hot
child" line belongs to the earlier line's device and is merged into it.

**I-3. J5 N1: the new refusal's "<M> as given" is undefined when
`--min-lead` was not given. Its remedy "or give the `--min-lead` you
meant" also points the user at lowering a guardrail in the common case
the spec names.**
L19385 to L19388 and L19394 to L19398; entry L6817 to L6820.
The spec says this refusal arises "on a row whose `after()`s move earlier
far enough … at an ordinary `--min-lead` such as 30 days" (L19394 to
L19396), usually the default, which the user never typed. That run
prints "`--min-lead` <M>" with nothing given, and then invites the user
to give a smaller value until the refusal stops. The guardrail exists to
keep that lead. One text for two causes (author's doubt) is exactly
where this goes wrong.
Fix: print the tail ", or give the `--min-lead` you meant" only when
`--min-lead` was given. Print <M> as the value in force, with its unit
and origin: "`--min-lead` 30 days (the default)", or "`--min-lead` 3,700
days" for a bare `3700` (as `current` echoes `--lead`, `lead_unit`).
Mirror this in §7a's quote (L20557 to L20558) if the quoted head
changes.

## Minor

**M-1. J5 N1 units.** L19388 to L19389. <N> is "in days ("N hours"
under a day)". But `current`'s `--min-lead` takes `--lead`'s syntax
(L2294 to L2296), so `--min-lead 10y` prints "10y (the longest is 3,612
days)", and the cap line beside it speaks in years ("lead N years: the
most the heir's default scan covers", `current.rs` L289). Nothing covers
under one hour, or a lead of 0 or below at e_hi.
Fix: print <N> in the unit <M> was given in (days for a bare number).
Under one hour, print "less than 1 hour", as §7's `older()` family
does (L19333 to L19335).

**M-2. J4 N2's reason contradicts §7.** L12533 to L12537; entry L6812
to L6816. The reason given is "these verbs move no funds, and a key that
is not this wallet's finds nothing in a scan and signs nothing, so the
tail costs nothing". But §7 L15846 to L15847 says a watch-only wallet
imports `export`'s descriptors "and hands out from" them. §7 L15013 to
L15015 says other coordinators will hand out `member --for-spend`'s
addresses. A foreign plate seated after the value is dropped therefore
can reach a handed-out address.
Fix: keep the tail (r198's reason holds), but give r198's reason in its
own words: "a recovery run is never blocked for want of a value no kit
can prove (review r198 I-3); the refusal's first half has already named
the plate". Drop "so the tail costs nothing".

**M-3. J7 §4 (a): the route names no command, while the same step spells
the `--from-md1` command whole. That command also has two spelling
gaps.** L11209 to L11218; entry L6793 to L6798.
`mk encode` takes no record. It takes `--xpub`, `--origin-fingerprint`
and `--origin-path` separately (mk-cli `encode.rs` L18 to L40), so "from
the record" leaves the user to split the record unaided.
In the `--from-md1` command (as built, E57):
- `--origin-path PATH` is unquoted, while every kit-plate line quotes it
  (`--origin-path "P"`, L17506 to L17508), since a hardened path's
  apostrophes break an unquoted shell word;
- there is no `--privacy-preserving` alternative for an md1 without
  fingerprints, where `md decode` shows no FP.

Fix: route (a) prints `mk encode --xpub XPUB --origin-fingerprint
FP|--privacy-preserving --origin-path "PATH" --policy-id-stub STUB`,
"XPUB, FP and PATH from the record …, STUB the (0, 0) stub `mr decode`
prints". `mr` knows the card, so it can print only the alternative that
applies. Quote "PATH" in the `--from-md1` command too, and record this
as a build follow-up against E57.

**M-4. J8 §4: "such as a stale bag's" names a source that holds no
seat-key line.** L18460 to L18461. Seat-key lines are kept outside the
bag (L11347, L11405). A record on a bag sheet is refused by
`--seat-lines` as "not a seat-key line" (L18400). The likely mix-up is a
line kept from an earlier set's kit notes after a move (L11405 to
L11407: every seat-key line changes).
Fix: "such as a line kept from an earlier set".

**M-5. J7 N-3's "the only ones in any printed backticked form" is
false inside the spec itself.** L17208 to L17209; entry L6787 to L6788.
The bag step, a few lines from this fold's own edit, prints
`--seat-check <id>:@<i>=sc:<x>` (L11220), with <x> a value `mr` does not
know. The build prints that form in capitals, `--seat-check
{id}:@I=sc:X` (`kits.rs` bag_step; pinned at `jf6_items.rs` L2670),
which also breaks the §7 capitals rule at L11220 and L12334.
Fix: drop the "only ones" clause, or narrow it to "for values the run
knows". Align L11220 (and L12334 and L14982 if they print the same) to
`<id>:@I=sc:X`, "X as `mr verify --keys` prints it".

**M-6. J7 §4 (a): "copied from another kit that holds that seat's
plate" includes another heir's sealed bag, and the hot seat has no
route.** L11212 to L11213.
Opening another heir's bag to copy one of its plates breaks that bag's
seal and forces a second new bag. The spec elsewhere steers away from
that source ("another heir's bag being sealed", L11182).
The hot seat's key is the hot child's. Some signers export no derived
child's keys (Jade, SeedSigner, BitBox02, L14083 to L14085), so "the
record each seed's signer exports" may not exist for it.
Fix: "or copied from a helper's or co-signer's kit or an extra plate,
never from another heir's sealed bag". For the hot seat, name the
`--hot-key` record of that path (the app's `hot_public_record`).

**M-7. J2 §4: deferring R7-18 leaves the plates case only half
covered, and nothing in this repo tracks it.** L9321 to L9324; entry
L6832 to L6833. When every such key is an mk1 plate, the build replaces
more than the lead. Each key's line also drops "export the key at …"
and ends with an unqualified "; bind it `@<j>=`" (`create.rs` L1274 to
L1282). That contradicts the qualified hint the spec now gives as
`create`'s text (L9289 to L9292). E57 lists R7-18 as a spec-thread
item, but no FOLLOWUPS entry or §9 pointer in this repo holds it.
Fix: "journeys r7 R7-18's lead and per-key text (E57), a later spec
item, replace them", and add a `design/FOLLOWUPS.md` entry for R7-18
(with R7-11, R7-12, R7-14, R7-20 and R7-8, E57's other spec-thread
items, if they are not tracked elsewhere).

## Nit

**N-1.** L13795 to L13796: "which no online check can test" overclaims.
The online letter checks refuse a mistyped word whose letter collides
with a seat or a given card. Use "which no online check can confirm".

**N-2.** L13549 to L13553: "(one device, one child, above)" now appears
twice in one sentence. Drop the second one.

**N-3.** The entry's Cited-by list leaves out the edit at L19366 to
L19367 ("the scan refusal below", which replaced a quote of the old
text). Build impact (10)(b) cites `hotrun.rs` L552 and L558, which is
the name question only: the words are printed through `beside_words`
(L959) and `words` (L1020). Cite those too.

**N-4.** L6917: "REVIEW-mr1-r240.md: pending" is not in the house form.
Use "Review `design/agent-reports/REVIEW-mr1-r240.md`: C / I / M / N,
folded." on one line when folded, as at L6757.

**N-5.** L8619 to L8620: the §3 sentence's *default* gives a source
(cNF and cW) but no reason. Add one, e.g. "a user comparing set ids
alone took the two engravings for one".

**N-6.** L16324 ("the device's name, the run's last question") and
L17387 (the run's order lists "the device's name") still read as
unconditional. Add "unless `--hot-on`" to match L13549 to L13550.

**N-7.** L11210 to L11211: the printed bag step carries
"(`--privacy-preserving` for the fingerprint on a card without
fingerprints)", but `mr` knows whether the card has fingerprints. Print
only the flag that applies (folds into M-3's fix).
