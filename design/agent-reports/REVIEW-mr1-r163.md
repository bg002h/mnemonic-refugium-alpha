# REVIEW-mr1-r163: journeys round 5 spec items fold (§5c, §6, §7)

Adversarial review of the uncommitted `git diff` of
`design/SPEC_refugium_mr1.md` (status entry "Journeys round 5 spec items,
§5c, §6, §7"). Sources: `FIXLIST-r5.md` "Spec items", R5-2, R5-4, R5-6,
R5-8, R5-12, ms1 nit; `design/agent-reports/RECON-mr1-journeys-r5.md`;
build `fde4412` (`verify.rs`, `kits.rs`, `export.rs`). Read-only.

**C / I / M / N: 0 / 1 / 6 / 6**

Line numbers are from the working-tree spec.

---

## Important

### I-1. Which md1 is kept: §6 says the printed one, the per-heir lines move the heir's old copy (§6 "Upgrade and old md1 copies", L10642-10678; status (3))

**Problem.** §6 now says that each kit keeps only "the (0, 0) md1 card
`upgrade` printed". It also says that "when `upgrade` added fingerprints,
the printed md1 is not the old engraving, and it is the printed one that
is kept", and that "every other copy is retired, destroyed". This is
correct: per §7 `upgrade` (L12801-12812), P and the `WalletPolicyId`
change when fingerprints are added, so the printed (0, 0) md1 differs
from the user's engraving.

The two per-heir prints say the opposite. They tell the creator to take
"the md1 copy … loose in that heir's kit" (the **old** engraving) and
put it "into the bag beside the re-mint sheet, as its re-mint input" or
"into executor <helper>'s kit beside its re-mint lines". The §6 prose
before them says the same ("from there the md1 beside that kit's
re-mint lines").

When fingerprints were added, or P differs from the input bits, that old
copy is one §6 says to destroy. Neither the per-heir prints nor the
general print ("keep the (0, 0) md1 only beside each kit's re-mint
lines, marked as a re-mint input") says that it must be the printed md1.
None of them says that a kit with no copy of it, or with only the old
engraving, has to engrave the printed one.

`upgrade` is deterministic over its inputs, so re-minting from the old
md1 with the same keys probably reproduces the card. If so, the "printed
one is kept" clause is stricter than needed. Either way, the spec now
gives two answers.

**Fix.** Pick one rule and state it in all four places: the §6 prose,
the general `upgrade` print, both per-heir prints and the bag listing
(L12560-12563).

- (a) **The printed md1.** The per-heir lines read "… into your keeping
  at once; put the (0, 0) md1 card printed above into the bag beside the
  re-mint sheet …, and retire that copy when it differs from it". The
  general print gains "the (0, 0) md1 printed above (engrave it for each
  kit where it differs from your md1 card)". `upgrade` knows when they
  differ, since it already reports when P differs from the input bits.
- (b) **Any md1 that re-mints the same card.** Drop "it is the printed
  one that is kept", after confirming that `upgrade` of the old md1 with
  the noted keys gives the same card.

Add the choice to Build impact (3).

---

## Minor

### M-1. Two pass lines can apply to a keyless pair (§7 `verify --against`, L13238-13247)

**Problem.** "A pass across forms prints '… (the two carry xpubs or
fingerprints at different seats)'" and "A pass between two keyless cards
prints '… each seat's origin path, and its fingerprint where both
declare one'". Two keyless cards that declare fingerprints at different
seats fit both texts. In the build, "across forms" only ever meant a
keyed/keyless mix, because `!keyed` took the id branch.

**Fix.** Say which line wins, for example "A pass between a keyed and a
keyless card, or two keyed cards of different presence, prints …; a pass
between two keyless cards, whatever fingerprints they declare,
prints …".

### M-2. "The first seat that differs is named" does not match the per-seat compare (§7 `verify --against`, L13232-13233)

**Problem.** `against_mixed` (`fde4412:verify.rs:162-215`) checks xpubs
and fingerprints for every seat first, and origin paths only after that.
So with a path mismatch at @0 and a fingerprint mismatch at @1, it names
@1. The new sentence promises the lowest seat. The Build impact (1)
reuses `against_mixed` as it is.

**Fix.** Either say "the first seat found to differ (key and fingerprint
before origin path)", or add a seat-order compare to Build impact (1).

### M-3. The md1 marking is never printed, and the executor's kit gets two copies (§6, L10647-10649; §7 Kits listing)

**Problem.**
- Only §6 prose gives the marking text "(0, 0) md1 of set <id>: a
  re-mint input for the mr1 card, not a backup of this set on its own".
  No print carries it, and <id> is a value `mr` knows. The general print
  only says "marked as a re-mint input".
- The Kits listing names the md1 only in a sealed heir's bag. The
  creator, co-signer, open-heir and helper kits keep one too, but their
  listings do not say so.
- An executor's kit is a helper kit with its own re-mint lines and, by
  §6, its own md1. The executor line then adds the heir's copy, so that
  kit holds two md1s. That reads against "each kit keeps only the (0, 0)
  md1".

**Fix.**
- Have `upgrade` print the marking with <id> filled in, in the general
  line, and name the md1 in every kit's listing on an `upgrade` run.
- In the executor case, say that the heir's copy is retired when the
  executor's kit already keeps one, or say that it is kept as a second
  copy.
- Add these to Build impact (3).

### M-4. Moves and re-mints of an `upgrade` card do not say where the md1 goes (§5c *Moves, re-mints and labels*, L7800-7812; §7a moves; §4 order of a move)

**Problem.** For a sealed kit, the paragraph says the creator "puts the
new card, its plates and its re-mint sheet in a new bag, keeps an old
card … with its own plates and re-mint sheet". For an `upgrade` card the
re-mint input is now the md1 as well, and it is not named:

- on a re-mint, the new bag needs the md1;
- on a move off an upgraded set, the old card's md1 should stay with the
  old card;
- the md1 should be retired with the old card once `mr export` finds
  nothing.

§7a never mentions the md1.

**Fix.** Add "(on an `upgrade` card, with its (0, 0) md1, the re-mint
input, §6)" to both places in that paragraph. In the §4/§7a move text,
say that the md1 goes with the old card and is retired with it.

### M-5. The `export` recovery lines leave placeholders unexplained and leave out passphrase holders (§5c bag label L7700-7710, executor note L7730-7747)

**Problem.**
- The printed bag label, the executor-mode heir's note and the
  executor's line add `--seeds "THEIR_OWN_SEED" --keys
  THEIR_KIT_MK1_PLATES --height HEIGHT --time TIME`. No printed text
  says what HEIGHT and TIME are. "the chain tip's at recovery, which the
  heir supplies" is only spec rationale. §6's checklist lines and the
  new compromised line do gloss their placeholders. A bag label read
  years later should too.
- `export` takes no passphrase. The `verify` texts next to these lines
  give passphrase holders a device-record route, but the new `export`
  step gives none. A sealed heir's own seats are filled only by their
  seed (the bag holds plates "for every other seat"), so a passphrase
  holder has no working command.
- For an executor-mode heir, the executor's plates fill every seat. Seeds
  add only the bundle accounts, child discovery and spend lines, and the
  spend lines depend on the R5-1 build fix (recon E(4)).
- In the heir's own note, `THEIR_KIT_MK1_PLATES` names the executor's
  plates, not the heir's kit's.

**Fix.**
- Add a printed gloss: "HEIGHT and TIME the chain tip's height and time
  when you run it".
- Add a passphrase clause, for example "a seed with a passphrase: give
  its device record in `--keys` in its place, §6".
- Note the R5-1 dependency in Build impact (6).
- Optionally, in the heir's note, write "that kit's plates" and use the
  placeholder `EXECUTOR_KIT_PLATES`.

### M-6. The compromised line: HEIGHT and TIME the run knows, and a repeated sweep (§5c L9254-9268; §7 `create` L11973-11980)

**Problem.**
- R5-6(b) asked that values the run knows be filled in. The fold fills
  the network and explains MR1_CARD. It leaves `--height HEIGHT --time
  TIME` as placeholders, although `create`/`upgrade` were just given
  `--height`/`--time` and the line is for immediate use. The status
  entry does not record this as a choice.
- In the cheap-wallet-only form, the head already says "sweep its cheap
  hot wallet (§7a steps (2) and (3))". The tail then repeats "… and
  sweep it first (§7a step (2))", and on that card there is nothing for
  "first" to come before.
- HOT_CHILD_WORDS does not repeat §7a's rule that the words are
  re-derived from seed L by BIP 85 and never taken from the lost
  device's backup.

**Fix.**
- Either print the run's tip (`--height <h> --time <t>`, filled in by
  `mr`) or record "(*default*: capitals, so the scan runs at a fresh
  tip)" in the status entry.
- In the cheap-wallet-only form, drop " first", or shorten its head
  clause.
- Optionally, gloss HOT_CHILD_WORDS as "re-derived from seed <L> (BIP
  85), never from the lost device's backup".

---

## Nits

### N-1. L6094 still calls `verify --against` a policy-id check

"every policy-id check (mk1 stubs, `verify --against`, `upgrade`) still
holds". Between keyless cards, `--against` is now a per-seat compare.
The claim stays true in effect: the byte-identical md1 passes. Consider
"every check against the md1 (…)".

### N-2. "retired, destroyed" (L10649)

Write "every other copy is retired (destroyed)", or keep only one of the
two words.

### N-3. Status entry wording and Build impact gaps

- Item (4) says "a `create` re-mint note prints … and the heir card
  modes". The heir-card-modes clause sits in the list shared by both
  verbs, so `upgrade`'s note prints it too. Write "the re-mint note …
  and, on both verbs, the heir card modes".
- Build impact (2) leaves out the `seatkey.rs:10` doc comment, which
  recon B(4) lists.

### N-4. Mixed `--seeds` placeholder style within §5c

The `verify` seat-line texts write `--seeds THEIR_OWN_SEED` bare, under
the §7 "printed so" rule. The new `export` texts a few lines away write
`"THEIR_OWN_SEED"` quoted. Both are valid under §7. Pick one form within
§5c.

### N-5. The bag label does not mention the md1 (L7697-7699)

The label lists "the mr1 card … and <m> mk1 plates". On an `upgrade` run
the bag also holds the md1, and the label already leaves out the sheet,
so this is consistent. Mention the md1 if the label is meant to be an
inventory.

### N-6. ms1 note: the `--language` tokens are unchecked

Recon F(4) asked for the fold to confirm that `ms decode --language`
takes the language tokens the kit notes print (`japanese`,
`chinese-simplified`, …). Nothing records that it was checked. Add the
check to FOLLOWUPS or the toolkit manual item.

---

## Checked and found sound

- **(A)** All four keyed/keyless combinations of `--against` are
  defined.
  - Two keyed cards of equal presence compare `WalletPolicyId`s.
  - Every other pair compares the template ids, then per seat the
    xpubs, else the fingerprints both declare, then the origin paths.
  - The "cannot be compared" refusal needs a keyed seat, so it never
    fires between two keyless cards.
  - An upgraded card with added fingerprints passes against its
    fingerprint-less md1. This agrees with §2 "mk1 binding" and §7
    `upgrade`.
  - The reasoning against a byte comparison is correct.
- **(B)** §7 `verify --seat-lines` takes "a file, or the text itself
  when no file of that name exists". The quoted placeholder is right.
  Inside double quotes, `'`, `(` and spaces are literal, and the line
  text holds none of `$`, `` ` ``, `\` or `!`. No bare
  `THEIR_KIT_SEAT_LINES` is left anywhere.
- **(C)** No remaining text says "until it is retired" or keeps an md1
  copy as a backup. Changelog L3448 stays true. I-1, M-3 and M-4 are the
  remaining problems.
- **(D)** `--template-preset NAME` and `--heir-card` match the `create`
  synopsis and form (L11635; §5c). The 300-character rule mirrors the
  slot-rows rule. The keep clause and the "the rest" list agree.
- **(E)** The `verify MR1_CARD --network <net> --keys THEIR_KIT_PLATES`
  line matches the synopsis (L13090) and the move's step (2). `export`
  accepts `--seeds` and `--keys` together (§5c L8388 and L8441; build
  `ExportArgs` flattens both despite the `(… | …)` synopsis). The
  tip/epoch group is required on a card with an epoch axis (L14047), so
  the tip flags are right. `DIGEST` filled in follows the existing bag
  label's precedent.
- **(F)** The ms1 note now follows the capitals rule. The parenthetical
  after the quote is correct: `mr` fills nothing in that fixed text.
- **(G)** The hot-child warning in every mode, with the sealed form's
  ending, matches L3449 and the `--heir-holds-hot-path` prints, and the
  two do not conflict.
- **(H)**
  - The three forms match §7a's three cases (L14975-14981 and
    L15030-15033).
  - `--child 1=<L>/<len>/<i>` with `--seeds` matches §7 `export`: the
    child is checked by letter and fingerprint, and the cheap-wallet-only
    form is labelled unconfirmed.
  - `--next 0:<entry>` with `<entry>` = `L/WORDS/I:86:0` matches the
    target grammar.
  - The tail goes only on cards with a child entry, which `--child`
    needs.
  - `<L>/<len>/<i>`, `<entry>` and `<net>` are filled in by `mr` (the §7
    exception for `<…>`). MR1_CARD, HOT_CHILD_WORDS, HEIGHT and TIME are
    the user's and are explained in the printed text.
  - `export` takes no passphrase, as stated.
- Every new reading is marked *default*. The Build impact covers items
  (1) to (9) and the manual, apart from the gaps in I-1, M-3, M-5 and
  N-3.
- Wrapping is at most 74 columns. The blockquote is continuous, and the
  backtick spans that cross lines close.
