# REVIEW-mr1-r197: journeys round 6 spec items (fold 6bbfafff)

Counts: 0 / 5 / 11 / 5

Scope: `git diff 3b709c15 HEAD -- design/SPEC_refugium_mr1.md` (the
status entry "Journeys round 6 spec items", L4957-5075, and its body
edits). Source: `/mnt/project-files/journeys/FIXLIST-r6.md`, the
reports in `reports-r6/`. Build: `/home/claude/mr-build` at `df51398`.
Line numbers are HEAD's (6bbfafff). The toolkit manual `45-mr.md` is
not on this machine, so the manual lockstep claims were checked only
against the fix list's citations.

## Per-item table

| Item | Verdict | Findings |
|---|---|---|
| R6-1, main rule (§2, §5c, §7 `verify`) | Partly right. Plates are covered; the keyed case and records are not carried through, and `address` still hands out an address with no tie | I-1, I-2, I-3, M-1, M-2, M-10, N-4 |
| R6-1 `verify` "passed, but … only filled", exit 0 | Acceptable. It matches the "passed for the seeds these lines name" precedent (L15412). `verify`'s failures are a closed list, and the card has nothing that could fail the run. The risk is at hand-out (I-1), not here | — |
| R6-1 doubt (1): a `--keys` record in `verify` | Valid gap: Important | I-2 |
| R6-1 doubt (2): `00000000` in the seat-key record | Safe. Only a `--no-fingerprints` card's line has no fingerprint, so it never applies to a fingerprinted card. The reason is not stated | N-1 |
| R6-1 doubt (3): J5 N4 follows only `differ` | The condition is right (`00000000` against a real fingerprint still tells the plates apart, and two `00000000`s still warn). Its scope is wrong | M-4, N-3 |
| R6-1 doubt (4): template-id plate, keyed card without the Fingerprints TLV | The extension is correct, but it was not carried into §4, §7 `verify`, the `create` warning or the build impact | I-3 |
| R6-5 (a) horizon | OK. The upgrade note's build path has no test | M-8 |
| R6-5 (b) history input, "except" clause | OK | — |
| R6-5 (c) tip, `--accept-tip` | Wrong fact on mainnet | I-5 |
| R6-5 (d) bundle, `--heir-holds-hot-path` | OK | — |
| R6-6 "seat key:" refusal and sheet clause | The record's `@<j>` is in the wrong numbering for `create` | I-4, N-1 |
| R6-8 seat-map clause | OK. The several-seat form repeats itself | M-7 |
| R6-10 BIP-85 path | Path correct (BIP 85 BIP39 app: m/83696968'/39'/{lang}'/{words}'/{index}', English 0'). The wording assumes a passphrase | N-2 |
| R6-14 keep line | OK. Which strings, and `<the cause>` when the bits are equal, are unclear | M-3 |
| R6-15 open heir pair | OK (the bag label's bracketed tail fits an open kit, which holds no own-seat plate) | — |
| J2 N2 | OK | — |
| J7 N-3 | OK (L10048, L15731, L15979; the old status entries are history) | — |
| J5 N1 | OK | — |
| J5 N4 | See doubt (3) | M-4, N-3 |
| J3 N-D | OK | — |
| J7 §4 (a) | The new bag's steps are incomplete | M-11 |
| J7 §4 (b) | Exposes an xpub beside its own seed | M-5 |
| J4 §5 | The trigger and the remedy are worded wrongly | M-6 |
| J6 §4 | OK. The output stream is not stated | N-5 |
| Build impact and E56 | Gaps; E56 does not exist yet | I-2, I-3, M-2, M-8 |
| Manual lockstep | Ambiguous sentence | M-9 |
| "No wire change." | True: Q48 adds no field | — |
| Style | Line widths ≤74 and no gendered pronouns in added lines; quotes and backticks balance; ragged short lines | N-4 |

## Important

**I-1. `address` (and `member`) still hand out an untied seat's
address with nothing the user can act on. The reason given rests on
the premise R6-1 has just disproved.**
L15656-15662 (`member`): "is not refused, as a plate needs no
confirmation here". L4975-4977 (status) and L9897-9908 (§5c line).

The fix list's risk (R6-1, "member/address hand out another wallet's
address") lands at `address`, not at `verify`. Before R6-1, a plate
needed no confirmation because the stub tied it to the wallet, and
R6-1 shows that the stub does not. The fold's only mitigation at
hand-out is the filled line, which says "compare the plate's seat
check with the seat holder's". But `address` prints no seat check:
only `member --as policy` and `verify --keys` print one (L15846-15862).

The signer-screen step (L10046-10052) cannot catch this either. The
signer registers the policy `mr` printed, foreign xpub included, and
checks only its own key.

On an owner-heir card, the J4 scenario is a deposit whose heir path is
another family's key: the inheritance is lost (fix list "Needs Core"
item 6). This is the round-1 Critical's class, kept Important only
because `--no-fingerprints` is opt-in and warned of.

Fix (minimum): the filled line carries the value to compare, in every
verb that prints it:

> "seat @<i>: filled by plate <k>, sc:<20 hex in groups of 4> (this
> card carries no fingerprints, so nothing on it ties a plate to this
> wallet: compare this seat check with the seat holder's before any
> deposit)"

On a card with such a seat, `create`'s closing checklist also adds:

> "before the first deposit, compare the seat check of every seat a
> plate fills with that seat's holder's (`mr member --as policy`
> prints it)"

Stronger, and recommended for funds safety: `address`, and `member`
without `--for-spend`, refuse a seat that is only filled unless given
`--accept-unconfirmed-seeds`. That mirrors the existing rule for an
unconfirmed seed on the same card (L10032-10040), so the flag's warning
gains "and the plates that fill seats @<list>". `--for-spend` and
`export` keep the line without refusing. Record the choice as
*default* with that reason.

**I-2. Doubt (1): a device record that fills a seat in `verify` is
just as untied, and stays "confirmed".**
L15226-15230 and L9570-9573 (in `verify` a record fills a seat), and
L9897-9908 (the new exception names only plates).

A record carries no stub at all, so on a card without the
Fingerprints TLV it is tied by nothing. The build reports "seat @i:
confirmed by record k" (`seating.rs:1219`,
`Confirmation::Record`). After this fold, a run whose foreign key came
from a record still ends with the bare "verify: passed".

Fix (§5c L9899-9908 and §7 `verify` L15273-15277): read "a seat a
plate or a record fills that nothing ties to this wallet …", with the
line "seat @<i>: filled by <plate k | record k> (…)", and add to
build impact (1): "records too (`Confirmation::Record` on such a
seat); test: a foreign record on a keyless `--no-fingerprints` card
in `verify`, filled and the closing line".

In `member` and `address` a record only confirms a seed. A record that
agrees with a seed is tied by the seed, so nothing changes there.

**I-3. Doubt (4): the keyed-card extension is right but was carried
only into §2, §5c and the status entry.**
- §7 `verify` L15273-15277 names only "a card with neither the
  Fingerprints TLV nor the Pubkeys TLV" as the condition for the
  closing line. On a keyed card without the Fingerprints TLV, a
  template-id plate at an unkeyed seat is reported "filled" (§5c), yet
  the run ends with the bare "verify: passed".
- §4 L6988-6993 ("on a card with neither … the path alone decides")
  and §7 `verify --keys` L15175-15178 ("on a keyless card the template
  id …") leave out the same case.
- The `create` warning's plates clause "is left out on an `upgrade`
  card that carries the Pubkeys TLV, whose plates may carry its
  `WalletPolicyId`" (L9948-9951). On a partially keyed
  `--no-fingerprints` upgrade card, the plates may equally carry the
  template id and then are untied. The clause should stay, narrowed.
- The line's text "this card carries no fingerprints, so nothing on it
  ties a plate to this wallet" (L9905-9907) is false on a keyed card,
  whose `WalletPolicyId` does tie a plate that carries it.
- Build impact (1) does not say that seating must know which stub form
  each plate matched. `plates.rs` `check_stubs` needs to record it.

Fix:
- §7 `verify`: "(…, on a card with neither the Fingerprints TLV nor
  the Pubkeys TLV, or by the template id at an unkeyed seat of a keyed
  card without the Fingerprints TLV)".
- §4 and §7 `--keys`: the same parenthesis.
- L9948-9951: "on an `upgrade` card that keys every seat; on one that
  keys some, it reads 'nothing on it ties to this wallet an mk1 plate
  that carries the template id <t>: …'".
- The keyed form of the line: "seat @<i>: filled by plate <k>, which
  carries the template id (no Fingerprints TLV: nothing on this card
  ties it to this wallet; compare …)".
- Build impact (1): "`plates.rs` records which stub each plate
  matched".

**I-4. R6-6: the refusal spells `@<j>` in the stored numbering, while
`create` reads bindings in the typed numbering.**
L12962-12972 ("@<j> the binding given, else the line's seat"),
against L6927-6931 and L12881-12882 (`create` binds `@j=` as typed)
and the re-mint note's "<j> the seat's typed number" (L14336-14338).

The fold's own reason ("the line numbers seats as stored and `create`
binds them as typed") says why the line's stored seat is the wrong
default. A typed-form line ("seat key: seat @<i> (typed @<j>, …)",
L15374) names both numbers, and the refusal must pick the right one
per verb. On an out-of-order template, `create` given
"@<stored i>=…" binds the key to another seat: R6-2's silent swap,
through a remedy the tool itself printed.

Fix: "@<j> the binding given, else, in `create`, the line's typed
number (its "(typed @<j>, …)", or its seat when the line gives none,
the two being equal), and in `upgrade` and `verify` the line's seat".

Also in the re-mint note (L14336): "<j> the seat's number as the run
binds it (typed for `create`, stored for `upgrade`)". An `upgrade`
sheet has no typed numbering.

**I-5. R6-5(c): "with `--accept-tip` where a later release refuses
it as old" is false on mainnet.**
L14366-14369. The build's `tip.rs:101` reads: "A height below the
anchor's is refused with no override on mainnet
([`Error::TipBelowAnchor`])". The spec's own rule (L13151-13153,
"refuse a tip whose height is below the anchor's") names no override.

Each release refreshes mainnet's anchor to a recent block (L13183),
so a later release refuses the original tip outright, and
`--accept-tip` cannot help. A later tip can set other consent bits
(the fold's own reason), so the re-mint promise breaks for every
mainnet card once the anchor moves past its tip.

Fix: either (a) let `create` and `upgrade` take `--accept-tip` for the
below-anchor refusal when the run re-mints, *default*, with the note
reading "with `--accept-tip`, which a later release needs for this
older tip". The test that refuses a tip below the anchor would then
need its override stated at L13151 and in `tip.rs`. Or (b) have the
note name the release: "re-mint at it with `mr` <version> or a release
whose anchor is not above height H". Add the chosen path to build
impact (2) with a test (a re-mint at a tip below a raised anchor,
mainnet parameters).

## Minor

**M-1. The same tie gap exists on a fingerprinted card at a seat that
declares `00000000`.** L9899-9902 and L7000.

An `upgrade` card can carry a Fingerprints TLV with a `00000000` entry
(§9 Q38, L7167-7168). A slot that declares `00000000` "is satisfied
only by a plate that carries `00000000`", so a foreign template-id
plate carrying `00000000` fills it with no tie. Add to the exception
in §2 and §5c: "… or at a seat whose declared fingerprint is
`00000000`".

**M-2. "errata E56's interim" cites an erratum that does not exist.**
L5043-5047. The build's errata at `df51398` end at E55, and no branch
or project file mentions E56. Write "the build thread's interim fix
(fix list R6-1 'Fix now', to be its errata E56)", or name the commit.

**M-3. R6-14 does not say which strings are compared or what fills
`<the cause>`.** L12445-12447 and L12465-12474.
- Strings as typed differ in case and grouping from the same md1. Say
  "its canonical strings (as L16013's 'canonical strings, not the
  arguments as typed')".
- Strings can differ while P equals the input bits (for example a
  chunk-set id that was not derived from the content; the fix list's
  "Not mr" section shows such stamped ids). `<the cause>` came from
  the P-against-input causes and is then empty. Add: "<the cause>
  being 'its chunking' when the bits are equal".

**M-4. J5 N4's "unless" binds only to `decode`'s warning.** L7176-7182.

The sentence's subjects are "`upgrade` … only warns" and "decode …
warns (…), unless …". `verify`'s list still reads "two seats share an
origin path (§4, a warning for a card `upgrade` issued)" (L15208),
unconditionally. The reason given ("in every verb") and the build's
single push site (`card.rs:1160`) cover all verbs.

Fix: move the clause after the sentence: "Every verb's shared-path
warning is left out when the card declares the two seats different
fingerprints …", and at L15208 write "(§4, a warning for a card
`upgrade` issued, none when the card declares the two seats different
fingerprints)".

**M-5. J7 §4(b) puts the owner's seat xpub beside the owner's seed.**
L8986-8999.

The `mk encode` line goes into the creator's kit notes, and that kit
holds seat @<i>'s seed. That gives the offline passphrase test which
the one rule's "no own-seat plate beside the seed" avoids. On a
`--no-fingerprints` card, nothing else on the card gives that test.
"its xpub public" does not address it.

Fix: "(…; on a card with fingerprints the card already gives that
seed's passphrase test, §1a; on a `--no-fingerprints` card the line
adds it, which §1a's kit exception accepts as for seat-key lines,
r112 I-1, and the kit note of §1a names it)". Also, "the line needs no
new plate" reads oddly for a line that mints one. Write "the line
needs no extra plate at `create`".

**M-6. J4 §5's kit note: wrong trigger and wrong remedy.** L9951-9958.
- A wrong character in an engraving fails the checksum. A wrong
  letter that decodes is a *minted* letter (J4's cW was minted with
  "B engraved E" by the seat map).
- "who re-engraves the card" is in fact a re-mint with the corrected
  `--seat-map`: a new card, digest and set id for every kit.
- "if `mr verify` with your seed says your seat has no seed" matches
  no `verify` text. The refusals are "seat @<i>, letter <L>: no seed
  and no plate given" or a seed that fills no seat.

Fix:

> "… if `mr verify` with your seed names your seat as having no seed
> and no plate, or your seed as filling no seat, the card may give
> your seat a wrong letter: tell the creator, who mints the card again
> with the right `--seat-map` and replaces it in every kit; until
> then, recover with your seat's mk1 plate from another kit that holds
> one"

**M-7. R6-8's several-seat form repeats "heir <name>'s" per seat.**
L8660-8666. The joining rule gives "(seat @0 has letter I, heir bob's,
seat @2 has letter J, heir bob's, by `--seat-map …`: …)", which is
ambiguous. Every seat of <keys> is that one heir's kit's.

Fix: "(seat @<i> has letter <L>, heir <name>'s, …)" for one seat, and
"(seats @<i>, @<j> have letters <L>, <M>, heir <name>'s, by
`--seat-map <map>`: …)" for several.

**M-8. Build impact is incomplete.** L5038-5074.
- (1) `export` also prints `confirmation_report` (`export.rs:2149`),
  and so does `member --for-spend`. Add "(and `export`) …; test: the
  filled line in `export`".
- (2) The fix list names `kits.rs:733` (the `upgrade` re-mint note) for
  the horizon. The tests cover only `create`. Add "an `upgrade` card
  with `--horizon 15`, its note".
- (13)(a) The new bag needs the bag's mk1 plates minted again, so the
  creator's kit must carry their `mk encode` lines, or the step must
  name `create`'s printed lines. No build item says which.

**M-9. The manual sentence is ambiguous.** L5070-5074: "in lockstep
for every item but (6), whose texts the manual already gives
(L1869-1882), the re-mint list at L1215-1240 included". This reads as
if L1215-1240 belongs to the exception, but the fix list says that
list lacks the horizon's value (R6-5). Write: "… but (6), whose texts
the manual already gives (L1869-1882); the re-mint list at L1215-1240
is among the items it updates".

**M-10. Q48 does not cross-reference the closed stub-form decision.**
L18471-18481. A per-wallet value "that a plate … repeats" changes the
plate's content that §9 Q19 pinned ("Stub form is pinned", L5673-5685).
`DRAFT_refugium_rotation.md` relies on that pinned form, and md-codec's
`stub-keyed-wallet-binding-at-mint` was set aside for it.

Add: "(a plate-side value reopens Q19's pinned template-id stub and
the rotation draft's reliance on it; a card-only value, compared with
a kit note, would not)".

**M-11. J7 §4(a)'s new bag misses steps.** L8931-8936.
- The original bag is sealed "after your `mr verify` runs", but the
  new one has no `verify`.
- On an `upgrade` run the bag also holds the (0, 0) md1 (L8880-8881),
  which the list leaves out.

Fix: "(the card from your kit, the mk1 plates minted again as at
`create`, a new re-mint sheet, and on an `upgrade` set the (0, 0) md1;
run `mr verify` on them before sealing)".

## Nit

**N-1. Doubt (2): give the reason.** L12968 and L14336-14338. Add
"(only a `--no-fingerprints` card's line gives none, §5c, and that card
carries no fingerprint, so `00000000` changes no byte)".

**N-2. "with its passphrase" assumes one.** L10582 and L16239. Write
"with its passphrase, if it has one", as L6004 does.

**N-3. J5 N4's body says *default* only.** L7180-7181. The status
says "as built's `differ`". Add "as built, `card.rs` `differ`".

**N-4. Ragged short lines in added or edited text.** L6994 ("equals
no"), L9189 ("those plates"), L9904 ("per-seat report"), L10635
("refuses"), L13725 ("the first"), L15733 ("line"), L8667-8668,
L10628, L14278, L14373. Reflow each paragraph's edited tail.

**N-5. J6 §4: the skip line's stream is not stated.** L10451-10456.
Add "on stdout, beside the child's words" (or stderr, as built).

## One line per finding

- I-1 `address` and `member` hand out an untied seat's address with no seat check printed and no refusal; add sc: to the line and a checklist step, and preferably refuse without `--accept-unconfirmed-seeds`.
- I-2 a record filling a seat in `verify` on a card without fingerprints stays "confirmed"; extend the rule to records.
- I-3 the keyed-card extension is missing from §7 `verify`'s closing condition, §4, `verify --keys`, the `create` warning's omission rule, the line's wording, and the build impact.
- I-4 the R6-6 refusal's `@<j>` uses the stored seat, but `create` binds as typed; this risks R6-2's swap.
- I-5 R6-5(c): `--accept-tip` cannot override the mainnet below-anchor refusal (`tip.rs:101`), so the re-mint note's tip promise breaks.
- M-1 a `00000000`-declared seat on a fingerprinted upgrade card has the same tie gap.
- M-2 E56 is cited but does not exist.
- M-3 R6-14 should compare canonical strings, and `<the cause>` is undefined when the bits are equal.
- M-4 J5 N4's exemption binds only to `decode`; `upgrade` and `verify` (L15208) are unchanged.
- M-5 J7 §4(b)'s `mk encode` line puts the owner's xpub beside its seed; cite §1a; the "no new plate" wording.
- M-6 J4 §5 note: the letter is minted wrong, not engraved; the remedy is a re-mint for every kit; the trigger should match `verify`'s texts.
- M-7 R6-8 several-seat clause repeats the heir's name.
- M-8 build impact misses `export`'s report, the `upgrade` horizon test, and the bag plates' `mk encode` source.
- M-9 the manual lockstep sentence misreads the L1215-1240 list as already done.
- M-10 Q48 should name Q19's pinned stub and the rotation draft.
- M-11 the new bag lacks `verify` before sealing and the upgrade md1.
- N-1 state why `00000000` is safe in the seat-key record.
- N-2 "with its passphrase, if it has one".
- N-3 J5 N4's body should say "as built".
- N-4 ragged short lines.
- N-5 J6 §4 skip line's stream.
