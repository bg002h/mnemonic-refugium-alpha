# REVIEW-mr1-r245: journeys round 8 spec items, the 499' tail, the open scan

Scope: `git diff edf39a2e 1f030b1b -- design/SPEC_refugium_mr1.md
design/FOLLOWUPS.md` on branch `claude/spec-thread-4-vlz8ap`. This
covers the new §4 entry "Journeys round 8: the spec items, the 499'
tail, the open scan" (L7000 to L7225) and the edits in §2 to §7a.
Sources were read at these points:

- FIXLIST-r8 "Spec items" and fold-B-plan.
- The build `origin/claude/project-thread-o0042a`: `5a05b450` for the
  cited code lines, and `3d30e1e3` (the fetched head) for the errata
  E54 to E57.
- md-cli 0.20.3: `/home/claude/descriptor-mnemonic` at `1bc2331`, read
  with `git show`.
- From crates.io, in a new scratch dir, read only: mk-cli 0.12.1,
  md-codec 0.34.0, and mk-codec 0.4.2 and 0.5.0.

Tally (C / I / M / N): 0 / 1 / 8 / 6

## Verified (no finding)

- **R8-5 is sound.** A wallet half covers every seat's key at 64 bits.
  A seed's key, or its hot child's, is no key a forger chooses: a
  forger cannot make a value match a wrong passphrase's key without
  knowing that passphrase. The fold adds no confirmer weaker than the
  existing plate or record confirmers, which are forgeable inputs too.
  - Review r234 M-1 (the 64-bit grind by someone who chooses another
    seat's key) is about keys a forger chooses. Plates and records
    still take their own values.
  - Q31 (§9 L22229) fixes the refusal default, not a list of
    confirmers.
  - The r200 M-3 status line is superseded by journeys r7 R7-2. See
    M-3 for the text it leaves behind.
- **R8-11, the reference paths, are well defined.**
  - Only absolute locks shift (§5 L9928ff), and the clamp is at the
    minimum only. Slot 0's path at e > E_0 is therefore the same
    linear function of e as at every earlier epoch.
  - The open, reorder, far-lock and lock-up tests compare exactly as
    they would below E_0. No epoch that would be refused at an
    in-range E_0 passes, and nothing is handed out untested.
  - The one gap is a print outside §6's list: M-2.
- **R8-6's condition is correct.** The condition is "the seats seed
  <M> fills and those of the extra plates stored with it are every
  seat". A wallet half needs every seat's key, and the plate supplies
  its own seat's key. On a two-seed card the condition always holds.
  The overstatement is in M-7.
- **External tool claims are correct.**
  - md-codec 0.34.0 `chunk.rs` L219: `SINGLE_STRING_PAYLOAD_BIT_LIMIT
    = 64 * 5`, which is 320 bits, or 40 bytes.
  - mk-cli 0.12.1 `cmd/mod.rs` `derive_stub_from_md1` decodes one
    string with `decode_md1_string`. It takes WalletPolicyId for a
    keyed md1 and the template id otherwise. `--from-md1` is a
    `Vec<String>` with one md1 per value.
  - mk-codec 0.4.2 and 0.5.0 `consts.rs` L39:
    `CHUNKED_FRAGMENT_LONG_BYTES = 53`. A chunk has an 8-symbol header
    (`pipeline.rs`), 85 data symbols and a 15-symbol long checksum:
    3 + 108 = 111 characters.
  - md-cli 0.20.3 `seat/complete.rs` L87 matches the quoted text
    ("Completeness is total: …").
  - md-cli 0.20.3 `--key` is refused beside the md1 strings: `main.rs`
    L409, `conflicts_with_all`.
  - md-codec `MissingPubkey` reads "missing xpub for @{idx}; …"
    (`error.rs` L439).
  - The mk1 string number <j> counts from 1 (`plates.rs` L668,
    `j + 1`).
- **Author doubt 3: the 499' attribution holds.** E55 Q2's Nits
  (errata L9940) give J7 N-1's drop in `member`, `address`,
  `--for-spend` and `export`, and its "J7 M-1 of E54" keeps the
  set-aside lines in `verify`. E57 B3N (L12531) uses the same
  "E54 J7 M-1". The suppression on a card at another purpose and the
  tail computed over every seat match B3N, its review r1 fold M-1 and
  M-2.
- **Author doubt 2: the partly keyed route is right.** `md descriptor`
  on a partly keyed md1 does refuse: `to_miniscript.rs` L165
  `MissingPubkey`. `upgrade` holds the md1, so its filled-in command
  adds nothing to the creator's kit, whose card keys those seats. For
  the fully keyed case, see M-1.
- **Author doubt 4: R8-19's ms1 claim is fixed.** The plan's text said
  that "PR 58 gave mr1 and ms1 a count". The spec says "the mr1
  refusal a count and the mk1 one none", which matches FIXLIST-r8
  ("PR 58 covers mr1 only"). The spec has no ms1 count text.
- **Author doubt 5: the N1 gate is right.** The R7-19 warning is the
  parentage pass with a given card's seat of letter <L> under another
  fingerprint, `parentage.rs` L368 to L384. Gating "add this line" on
  it is correct. The wording is in N-2.
- **Round-7 citations.** Both "Journeys round 7" entries' renumbered
  L-citations were checked by diff mapping, edf39a2e to 1f030b1b.
  - Every unedited endpoint maps exactly.
  - The edited endpoints (L18994, L11623, L11637, L11639, L11677,
    L13034, L9715, L16472) were read and land on the same text, or on
    the reflowed end of their area.
- **House style on changed lines.**
  - No line is over 74 characters.
  - Changed lines have no gendered pronouns, no list-marker line
    starts and no bare 0/1 miniscript.
  - New placeholders are in capitals.
  - Parentheses and quotes are balanced in every changed item. The
    one unbalanced item, L9318 to L9366, predates this fold
    (L9078 to L9126 at edf39a2e).

## Important

**I-1. R8-12's command is refused by md on every card that keys any
seat.**

Where: §4 L9792 to L9797, "the command is printed only when the plates
given in the run fill every seat the card does not key (a keyed seat is
skipped, as built, `member.rs` L699)". Build impact (8).

Problem:

1. `member --as md1` prints the member's md1 with its Pubkeys TLV.
   - `render::renumber_member` remaps `template.tlv.pubkeys`
     (`render.rs` L286 at 5a05b450).
   - §4 L9771 to L9774 says the md1 is byte-identical to P⁺'s (0, 0)
     md1.
2. md-cli 0.20.3 refuses `--from-mk1` beside any md1 with a populated
   Pubkeys TLV (`seat/mod.rs` L140 to L146, `is_wallet_policy()`): "…
   seats key cards into a KEYLESS policy card, but these md1 phrases
   already carry their keys (Pubkeys TLV). Drop --from-mk1 …".
3. Without `--from-mk1`, a partly keyed md1 fails with `MissingPubkey`.

So on every partly keyed card, which is an `upgrade` card (§5c
L12026), the printed `md descriptor` command is refused as printed.
This is the defect R8-12 exists to remove: J1 M-1's class.

Fix:

- Print the command only when the card keys no seat and the run's
  plates fill every seat.
- On a card that keys some seat, print no command. The stderr note
  then reads "no `md descriptor` command: md seats mk1 plates only into
  an md1 that keys no seat, and this card keys seat @<i> …
  (`mr member --as descriptor` prints this member's descriptor)".
- Drop "a keyed seat is skipped, as built". Build impact (8) adds a
  partly keyed card test: no command, and the note.

## Minor

**M-1. On a card with no fingerprint for the seat, `md descriptor`
prints no `[FP/PATH]`, so the bag step's PATH cannot be read from it.**

Where: §5c L11634 to L11637 ("XPUB, FP and PATH that seat's
`[FP/PATH]XPUB` in what `md descriptor MD1 --network N` prints"), and
the reasons at L11685 to L11686.

md-codec's renderer emits an origin only when the Fingerprints TLV has
an entry (`to_miniscript.rs` `assemble_origin_and_xkey`:
`e.fingerprint.map(|fp| (fp, path))`). Otherwise `md descriptor` prints
a bare xpub and warns that no key origin is printed. The same clause
prints `--privacy-preserving` exactly when the md1 declares no
fingerprint, and then PATH has no source.

Fix: have `upgrade` print the command filled in for every seat the md1
keys, as it already does for a partly keyed md1. It holds the md1, and
this adds no key to the kit. Alternatively, name `mr decode`'s seat
origin paths as PATH's source.

**M-2. R8-11 leaves `address`'s migrating lines on slot 0 at e.**

Where: §6 L14801 to L14809 (the tests R8-11 lists), §7 `address`
L19943 to L19950 ("at slot 0 that path spends"), and Build impact (7).

The build's open refusal at a row other than 0 adds `migrating_lines`.
That function calls `locked_here(ev, e, s, tip)`, which reads
`ev.member_paths(e, 0)?` (`handout.rs` L1306 to L1309, L1389, L1412 at
5a05b450). Neither this site nor its text is in the fold. Once the
open test decides an epoch past E_0, the open refusal of such a member
fails with "member (E, 0) is invalid" in place of its own text. Build
impact (7)'s test, `address --epoch 7613 --slot 1 --beyond-horizon`,
only reaches the handed-out path.

Fix: add `address`'s migrating lines to §6's list, compared with the
reference paths, or drop those lines past E_0, where slot 0 takes no
deposit. Add `handout.rs` `locked_here` to Build impact (7), with a
test of an open-refused member past E_0.

**M-3. R8-5's new confirmer is missing from the unconfirmed-seed
remedies, and an older entry says the opposite.**

Where:

- §7 `verify` L18863 to L18869 ("give their device records or mk1
  plates with `--keys`"; "seeds not confirmed against any key: add
  `--keys RECORDS_OR_PLATES`").
- §5c L12955 to L12965: `member` and `address`'s unconfirmed refusal
  when no seat is untied. Only the combined refusal at L13002 to
  L13010 names the values.
- Build impact (4), which has `SeatsUnconfirmed` "naming the values"
  without spec text.
- The round-6 entry at L5000 to L5001: "a matching value at a seed's
  seat does not confirm the seed, Q31 standing".

Fix:

- Add "or your kit notes' `--seat-check` values" to each remedy, and
  state `SeatsUnconfirmed`'s new text.
- Mark L5000 to L5001 superseded by journeys r8 R8-5, as review r234
  M-3(c) did for L4983 to L4987.

**M-4. J4 §5's values reached the co-signer line only. Its sibling
`verify` lines still end "passed, but … only filled".**

Where: §6 L15818 (the executor's `verify … --keys THEIR_KIT_PLATES`),
§5c L11233 to L11234 (the "seat map unverified" line), §6 L15841 to
L15842 (a passphrased seed's holder), and §7 `create` L18157 (the
move's step (2)). Each runs at a kit whose notes give values for its
plate-filled seats. Without the values, every seat is untied (journeys
r7 R7-1), and the run ends "passed, but".

Also, §7 "Input and output" L16744 to L16750 lists how each printed
placeholder is quoted. It names neither THEIR_KIT_SEAT_CHECKS nor
EXECUTOR_KIT_SEAT_CHECKS.

Fix:

- Append THEIR_KIT_SEAT_CHECKS, glossed as at L15797, to the four
  lines, or say why each is exempt.
- Add the two placeholders to L16744ff, bare, since a value has no
  space or quote.

**M-5. R8-1 leaves the lead unstated for a seeded run with no seat
map.**

Where: §4 L9693 to L9715.

"The lead keeps the one reading every such line names, or both" sits
in the `--seat-map` sentence. In a run with `--seeds` and no seat map,
each such line keeps the re-mint alone. The default lead still says
"if they are the kit plates `mr` printed, …, bind each by the typed
number its line names", and no line names one.

On author doubt 1, the seeds-only residual is acceptable rather than
Important. After a typed rebind, the plate sits at its bound seat's
path. The run is then indistinguishable from a correct one, and no
input can refuse it.

Fix: state that without a seat map the lead gives the re-mint reading
alone for seed-derived plates. Add one clause naming the residual as
accepted: "a rebind typed against this advice is not refused, since
the run then looks correct; a re-mint's digest comparison with the kit
notes catches it there".

**M-6. R8-19's "for <j> below <n>" reads typed order as plate
order.**

Where: §3 L8628 to L8631.

<j> and <n> count the strings as typed (`plates.rs` L686 to L689,
`of: strings.len()`). Intake accepts a plate's strings in any order
(E54 R4-6, "a keys file with string 2 before string 1"). So a plate's
last, shorter string typed first is told "compare them with 111: each
string of an mk1 plate but its last has 111". A string left out
entirely also shrinks <n>.

Fix: one text for every <j>: "…: compare them with the plate: each
string of an mk1 plate but its last has 111".

**M-7. R8-6's exposure argument assumes the card is at seed <M>'s
place, and §1a's storage rule is not updated.**

Where: §5c L11962 to L11964, and §1a L7499 to L7508.

- L11962 to L11964 reads "which the card's fingerprints already give
  on a card with them". An extra plate's place is the creator's copy
  of seed <M>'s ms1 plate, which need not hold the card. Without the
  card, that place had no fingerprint test. The label's 64-bit value
  is new there on any card.
- §1a L7499 to L7508 lists "which plates must not be stored together"
  and the exceptions. A value-bearing label beside seed <M> joins
  neither.
- L11941 ("gives no offline test of its own seed's passphrase")
  should be followed directly by "but its label's value, with seed
  <M>, may give <M>'s (below)".

Fix: reword L11962 to "which the card gives only where it is kept
with seed <M>'s ms1 plate". Add one §1a sentence naming the extra
plate's label, pending the owner.

This is not a ruling conflict. E57 owner choice 1 is about kits, and
the fold flags the choice pending the decision card.

**M-8. R8-7 contradicts the sentence above it in the same
paragraph.**

Where: §7 `verify --against` L18964 to L18968 ("A seat one side keys
that the other neither keys nor declares a fingerprint for is
refused", with no exception) against L18981 to L18994 (the run's
seated key compared at such a seat).

Fix: L18965, "… nor declares a fingerprint for, and at which the run
seats no key, is refused".

## Nits

**N-1. Citations over-run their text.**

- In the new entry:
  - L11611 to L11626 should be L11611 to L11617: L11617 to L11626 is
    round 7's kit note.
  - L14800 to L14825 should end at L14822.
  - L17465 to L17475 should be L17466 to L17474.
  - L13002 to L13011 should end at L13010.
  - L11675 to L11689 should start at L11677.
  - L9664 to L9719 should end at L9715: L9715 to L9719 are M-h and
    M-j.
- §4 L9797: `member.rs` L699 should be L700 (`Filler::PubkeysTlv`
  at 5a05b450).

**N-2. The N1 gate's text reads as a report of an action.**

Where: L19355, ": not added to the kit notes until the warning above
is resolved". `mr` adds nothing to kit notes; the user does. Write
": do not add it to the creator's kit notes until the warning above
is resolved".

**N-3. One `--seat-check` clause is circular.**

Where: L16363 to L16364, "at a seat a given seed fills with the same,
it is a value that matches in both halves;". Write "at a seat a given
seed fills with the same, it confirms that seed, as below;".

**N-4. Two *default*s carry no reason in place.**

Where: L19707 ("(*default*, journeys r8 R8-4)") and L11743 ("the
values, *default*, journeys r8 R8-2;"). Add a few words, for example
"a one-digit typo got no cause", or a § pointer to the reason.

**N-5. The R8-1 lead nests double quotes.**

Where: L9671. The kit line "kit mk1 plate for seat @<i> (typed @<j>):
…" sits inside the double-quoted lead. Use single quotes inside, as
'old set <set id>' does at L21152.

**N-6. The record clause on the checklist line is now wider than
needed.**

Where: L15802 to L15805, "THEIR_DEVICE_RECORD printed only where the
card declares no fingerprint". Under R8-5, a kit with any value
confirms its seed, so the record is also redundant on a
`--no-fingerprints` card whose kit notes give a value. Narrow the
clause to "and the kit's notes give no value", or keep it and give
the reason.
