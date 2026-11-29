# Fold J slice J2: the nine J2-OPEN questions, Opus architect

Worktree `mr-fold-j2`, branch `spec/fold-j2`, head `c99c7f17`. Read-only
except this file. The Fable architect answered the same questions
independently; this report did not see its answers.

**What was machine-checked here** (`cargo run --locked -q -p mr-cli --`
on this head, plus `grep` and `sed` on the spec, the design note, the
code and TRACE):
- `create --help` has no `--addendum-to`, `--supersedes`, `--replace`
  or `--card`. J1 is not built, so no J1 or J2 behaviour could be run.
  Every claim about those flags is checked against spec text only.
- `mr child --help` has `--check`, `--network` and `--letters <L,…>`
  (possible values A … P). So AT29's `mr child --network <net>
  --letters <L>` parses today. `child --card` is J1 (spec L27100) and
  is not built.
- `create --help` has `--sibling-keys`.
- The kit's index line is built by `root_index_line`
  (`crates/mr-codec/src/error.rs:605-616`) as "root <n> made letters B
  (BIP-85 BIP-39 application, English, 24 words, index <i>, …), D (…)".
  So the pointer "the line \"root … made letters …\" in your first
  card's kit notes" exists in every fold I first card's kit as built.
  It is not only in the J2 later-card line.
- `verify` prints "set id: <hex>", then "card digest: <hex>", then,
  with `--digest`, "card digest: matches" (`verify.rs:625-626, 683`).
- *Root mode: order of the run* (spec L25050-25059) runs T10 before the
  "has no key" refusal and before T20r/T20c. The letter checks follow
  T20c.
- `create` already refuses equal fingerprints under different letters
  (spec L15114-15116). T11m requires every mask letter to sit on a
  non-hot seat (spec L24781-24786).

---

## Q1. The input that names root-made seats: **A, with a typo refusal added (A1)**

**R-Q1 admits a CLI flag (confirmed).** The rule (design note
L129-134) reads: "every wire bit is decided in J1. If J2 or J3 finds
that it needs a bit, a field or a flag meaning that J1 did not define,
work stops and goes back to design." Four things show that "flag" here
means a card header flag:
- The design note uses "flag" for card header bits: "card flags 8
  bits: horizon, successor, addendum, shape-table, bundle" (L650, L664),
  "successor flag" and "addendum flag" (L203).
- The slice table puts a new `create` CLI flag, `--root-first-card`, in
  J2 (L126, L148; R-Q11).
- O31 (L1924-1932) says "The J2 spec must name the input" and names
  `create --root-letters` as the candidate.
- O30 (L1913-1916) moved `mr procedure` to J1 because a new **verb** is
  outside J2's list. No ruling says that about a flag on an existing
  verb.

So `create --root-letters` is admissible in J2, and it adds no wire
bit.

**User moment.** Alice's first card RB was made with root FX5, which
made letter B at seat @0. Carol (C) and Dan (D) are co-signers. Her root
plate is stolen. She wants a new root FX4 for the set and types:

`mr create --network testnet --supersedes RB --no-other-addenda --root - --root-first-card --seat-map E,C,D --replace @0 --word1 @0=FX4.E1 --keys @0=FX4.E0r1 @1=C1r1 @2=D2r1 …`

`create` must know that @0 is root-made. Neither the card nor the run
holds that fact.

**What each option prints, and how it grades.**
- **A** (the flag, as written): without `--root-letters`, usage exit 2
  with the required-flag text. With it, the O22 check and AT22 run
  exactly. Each printed text comes from the flag.
- **B** (no flag): this run is made, whether or not it replaced every
  seat the old root made. That breaks O22, a frozen ruling that such a
  run is "refused" (design note L1103-1109). A refusal that does not
  refuse is a blocking class (`CLAUDE.md` severity). **Important**, so
  B is out.
- **C** (the flag only with `--supersedes --root -`): O22 is enforced.
  But AT28 then prints in a conditional form on every later card of
  every set, root or not. That is noise for non-root sets, and AT29 and
  the rehearsal line cannot be filled. No wrong card results: **Minor**.
  It is strictly less exact than A.

**A's own gap: a mistyped letter is silently accepted.** §5e L21803-21805
says "A letter of `--root-letters` that no card seat of the live chain
has names no seat; it is not refused".

Moment: the same run, but RB's root made B **and** D (@0 and @2), and
Alice types `--root-letters B,E` for `B,D` (typed from paper). E is on
no card.
- @2 is then not root-made, so AT22 does not fire.
- The successor is made with the new root at @0 and the old (stolen)
  root's child D kept at @2. That is the two-root card O22 forbids, and
  it keeps a stolen root's key on the new card.
- Under the likelihood test this does not fail closed. Clause (1)
  fails, so the usual grade applies: **Important**.

J3's AT87 already refuses exactly this for `lost-or-stolen` (design note
L1478, L1857): "it is a mistyped copy". The author's reason to accept
unknown letters is a root letter whose seat an earlier successor
replaced. That letter is on the retired card, and `create` takes
retired cards with `--card` (§5d L21193-21194, "retired cards
included"). So the refusal can check the chain cards given, not the
live chain, and both cases are served.

A typo that names a letter some seat does have (for example C) makes
that seat root-made. AT22 then refuses and names it: fail-closed.

**Exact spec text (A1).**
1. L21780: delete `<!-- J2-OPEN: Q1 -->`. L21992 and L24887: delete
   their `<!-- J2-OPEN: Q1 -->`.
2. L21803-21805: replace "A letter of `--root-letters` that no card seat
   of the live chain has names no seat; it is not refused (a root letter
   whose seat an earlier successor already replaced)." with:

   "A letter of `--root-letters` that no card seat of the live chain has
   names no seat. A letter that no seat of any chain card given to the
   run has (the `--addendum-to` or `--supersedes` card and each `--card`,
   retired cards included; never a `--sibling`) is refused, exit 1, on
   stderr, in step 6 of *What `create` checks*, after the chain-wide
   checks and before step 7, with no override (**AT87c**, `create`'s
   form of the design note's AT87): "mr: `--root-letters`: letter <L>
   fills no seat of the cards given (their letters: <list>); copy the
   letters again from the line \"root … made letters …\" in your first
   card's kit notes, and give every card of this set with `--card`,
   retired cards included: a root letter whose seat a successor replaced
   is on a retired card", <L> the lowest such letter, <list> every letter
   that a seat of those cards has, ascending, joined as a list. A root
   letter whose seat an earlier successor replaced therefore passes when
   the retired card that holds it is given."
3. *What `create` checks: the J2 steps* (L22289 ff.): insert, after the
   step 1 bullet, "- Step 6, after the chain-wide checks: AT87c
   (*Root-made seats*), when `--root-letters` is given."
4. The page "Adding a person (addendum)", 2nd paragraph, step 3
   (L22211-22213). Replace "3. Run `mr create --addendum-to` with every
   other card of this set as `--card` (or `--no-other-addenda` when
   there is none) and the new person in a role." with:

   "3. Run `mr create --addendum-to` with every other card of this set
   as `--card` (or `--no-other-addenda` when there is none), the new
   person in a role and, if a root made any seed of this set,
   `--root-letters` with the letters from the line \"root … made letters
   …\" in your first card's kit notes: `create` then prints the root's
   move check, which runs before the card is engraved."

   Reason: O24 puts T21 on every addendum. AT28 prints only with the
   flag, and today only the "Replacing a seat" page tells the user to
   give it.
5. Everything else at the Q1 spots stands as written: the flag, its
   help, the required-flag usage text, AT21's "Without `--root-letters`"
   form, part 1b, and the kit line.

**Exact TRACE text.**
- `fj2_flag_root_letters_values`. Rule: replace "RA's with
  `--root-letters b,d,d`, and with `--root-letters B,D,K` (K names no
  seat, not refused): exit 0, the same card as RA" with "RA's with
  `--root-letters b,d,d`: exit 0, the same card as RA (RA's with
  `--root-letters B,D,K` is `fj2_root_letters_no_seat`)". Clear its Gate.
- New row: `| §5e | L21798 | "A letter that no seat of any chain card given to the run has" | (produced by §5e *Root-made seats*, AT87c) RA's command with --root-letters B,D,K: exit 1, stderr exactly "mr: \`--root-letters\`: letter K fills no seat of the cards given (their letters: B and D); copy the letters again from the line \"root … made letters …\" in your first card's kit notes, and give every card of this set with \`--card\`, retired cards included: a root letter whose seat a successor replaced is on a retired card", nothing read from stdin. RSA (\`mr create --network testnet --addendum-to RS --card RN --no-other-addenda --shapes RA.shapes --word1 @2=G1 --keys @0=FX1.B0r0 @2=G2r0 --role alice=creator:B --role bob=heir:H --role gina=cosigner:G --root-letters B,D --no-other-cards-on-these-paths\`): exit 0, its stdout holds AT28 (D is on RN, retired); RSA without \`--card RN\`: exit 1, the same text with "letter D" and "(their letters: B and H)" | P | FJ2 | fj2_root_letters_no_seat | |`
- Every other row whose Gate says "J2-OPEN Q1" (`fj2_flag_root_letters_help`,
  `…_required_with_new_root`, `fj2_at21_text`, `fj2_at21_without_root_letters`,
  `fj2_at21_hot_parent_root_made`, `fj2_at22_kept_root_seat`,
  `fj2_t21_at28_addendum`, `fj2_t21_at28_successor_runs`,
  `fj2_t21_rehearsal_line_successor`, `fj2_kit_later_card_line_and_at31`):
  delete "Q1" from the Gate. Their text is unchanged. The quote gate is
  unaffected: no quoted sentence changes.

**Minor, recorded for the spec reviewer, not folded.** After a new-root
successor, the first card's kit line ("give `create` `--root-letters
B,D` on every later card of this set") and the successor's kit line
(`E,F`) disagree. If the user follows the first, T21 does not print for
the new root. This fails safe: AT89 and chain check 6 still hold the
fingerprints. With two roots on one card, the rehearsal line's "the
root that made letters <letters>" names the union of both roots'
letters. That case needs two roots and a later card.

---

## Q2. AT59's no-`mr` branch: **A (drop it), with one wording sharpened**

**User moment.** Alice mails addendum A to Bob (heir, open kit) and
Carol (co-signer). She calls each one.
- Every kit's notes of a chain card carry AT53 (§5d L21362-21382): "When
  a newer card for this set reaches you: 1. Run `mr verify NEW_CARD …`".
  So every holder who receives a card by mail is already told to run
  `mr`.
- A sealed or executor-mode heir's kit gets "AT1 or AT2 and AT54 only"
  (L21400-21402). Alice puts the card in that bag herself, and there is
  no call.

So the no-`mr` branch has no reader. Its value, "the set id on the
card's face", exists nowhere: no rule engraves a set id, and the card
is the mr1 strings (L11992). The comparison cannot pass.

**Option grades.**
- **A:** no wrong outcome.
- **C** (keep): advice that cannot be followed. The holder reads some
  other 8 characters and the comparison fails. That fails closed but
  sends the holder down a dead end. The advice lens grades it
  **Important**: printed advice that cannot be carried out.
- **B:** a J1 page change, for a population that does not exist. A
  string prefix would also confirm only the first string, not the card.

**Sharpening (A).** As written, "the first 8 characters of the first
\"card digest: \" line" reads literally as "card dig". The TRACE row has
the same ambiguity. The fix is a text defect only, so it goes in the
same edit.

**Exact spec text.** L22216-22219: replace from
`<!-- J2-OPEN: Q2 -->"Call each holder.` through `then write
\"confirmed\"."` with:

"Call each holder. They read the first 8 characters of the digest on
the first \"card digest: \" line that `mr verify MR1_CARD --network NET
--digest DIGEST` prints; you compare them with the journal, then write
\"confirmed\"."

**Exact TRACE text.** `fj2_proc_page_adding_a_person`, Rule: replace
"its first "card digest: " line's first 8 characters equal <dA>'s" with
"the first line of its stdout that begins "card digest: " continues with
<dA>'s first 8 characters". Gate: delete "Q2", keep "J2-OPEN Q8" only
if Q8 is not ruled. The row's quote does not change.

---

## Q3. T21 on an addendum: **A (keep, as O24 rules)**

**User moment.** Alice adds Gina, a co-signer at G, to RN (root FX1
made B and D):

`mr create --network testnet --addendum-to RN --no-other-addenda --shapes RA.shapes --word1 @2=G1 --keys @0=FX1.B0r0 @2=G2r0 --role … --root-letters B,D --no-other-cards-on-these-paths`

The run prints AT28: "with the root plate out, run `mr child --check
--network testnet <RA> --card <RN>`".
- RA's seat @1 (D) is a parent seat that RA's shape does not use. It
  takes RN's fingerprint "in every verb" (§5d L20155-20168), and `mr
  child` is a verb. So the check passes.
- AT28's command uses `child --card`, which is J1 and not built. That
  part is checked against spec text only.

**Grades.**
- **A** costs one root-plate-out per addendum. That handling is itself
  an exposure, and it checks nothing that chain check 6 does not
  already hold. On an addendum, every root-made seat is a parent seat
  at its unchanged path, and AT21 refuses a root on an addendum, so no
  new seat is root-made. Its key is held to the parent's Fingerprints
  entry, which T2 and AT30 guarantee on a root chain.
- **B** is technically sound. The same holds on successors through AT89
  (L20369-20375), "either kind of successor", which a room successor
  includes. The one residue is a `00000000` key record, which AT89 does
  not compare.
- But O24 is explicit and frozen. Design note L1148-1150: "This applies
  to every successor and every addendum on a chain where any live seat
  is root-made."
- No option is wrong. B needs the owner to reopen O24, a design
  decision. It is not a J1 text change.

**Exact text.** Spec L22024: delete `<!-- J2-OPEN: Q3 -->`. TRACE
`fj2_t21_at28_addendum` and `fj2_t21_at28_addendum_runs`: delete "Q3"
from the Gate. Nothing else changes.

---

## Q4. J1 Q8's optional AT74 ending: **A (not folded)**

**User moment.** Alice made addendum A1 (Dan at @3), and later A2 (Erin
at @3) with a false `--no-other-addenda`.
1. `mr verify A2 --card N --card A1` refuses with AT74's x < y form,
   ending "a room successor (`--supersedes … --room`) given every card
   moves both" (L20787-20790).
2. She tries it. Chain check 3 refuses, and its text ends "a room
   successor cannot absorb both: start a new seed set, giving every card
   of this set as `--sibling`" (L20797-20801).
3. `create --addendum-to` on that chain stops at step 5 (contiguity),
   before step 7. So AT18 never proposes a room successor on a forked
   chain. J2 adds no new path into this case.

**Grade (the likelihood test).**
- (1) The tool fails closed, and the refusal names the way out.
- (2) The AT74 clause is a pointer with "…", not a full command.
- (3) Two unusual conditions: a false `--no-other-addenda` or a missing
  `--card`, and both addenda adding a seat.

All three hold, so **Minor**. B is a J1 text change for a Minor, which
the J1 freeze and RULES.md ("Minors … not fixed") both argue against.

**Exact text.** Spec L21743: delete `<!-- J2-OPEN: Q4 -->`. Item 7
stands. No TRACE row carries Q4.

---

## Q5. The seats an addendum adds, in AT18 and AT21 (2): **A**

**User moment (AT18).** On N0 (room 0) Alice runs AN0:

`mr create --network testnet --addendum-to N0 --no-other-addenda --shapes A.shapes --word1 @3=G1 --keys @0=B0r0 @3=G3r0 --role … dan=cosigner:G …`

It is refused with no room. AT18's command must carry Dan's seat @3.
- J1's "…" is defined "Exactly" (L21244-21264) as: the tip, the roles,
  the sibling answer, the kept seats' `--keys`, the hot source, and the
  `--seeds` of a new seed whose words the runner holds.
- An added seat's `--keys` and `--word1` are not in that list.
- Under **B**, the printed command, filled as told, lacks @3's key and
  letter. It fails with today's no-key refusal, or with a seat that has
  no letter (step 8). A printed command that fails as printed is
  **Important** under the likelihood test (clause 2), even though it
  fails closed.
- Under **A**, part 4a prints "`--keys @3=KEY --word1 @3=WORD1`". KEY is
  the round-0 key Alice already gave the addendum run: J1 gives a seat a
  room successor adds round 0 (L20385-20387). So AT18 line 2's
  "export its key at m/270028'/1'/3'" names the key she already holds.
- **C** contradicts r8 I-2 (3)'s <file> sentence ("and the shapes this
  addendum was to add"). It also doubles the kit round: two cards
  mailed and confirmed.

**User moment (AT21 (2), a new co-signer).** RBAc: Alice gives `--root
-` on an addendum adding Gina as a **co-signer**.
- A root makes no co-signer's seed (T6, L24773-24775). A command telling
  the new root to fill Gina's seat would be refused by T6 when run.
- A's Letters rule gives Gina an ordinary seed at its new letter, outside
  the new root's mask. The mask must hold exactly the letters the root
  fills, so T11m passes. `fj2_at21_cosigner_seat_ordinary` runs it.
- B has no answer for this case.

**Minor, recorded.** AT21 (2) changes the added seat's letter (G becomes
F in RBR). The "…" says only "`--role`, typed as for any `create`", so a
user who retypes the addendum run's `gina=heir:G` meets today's role
refusal. That fails closed, and the <file> clause names the new letter.

**Exact text.** Spec L21918, L21963 and L22123: delete
`<!-- J2-OPEN: Q5 -->`. The text stands as written. TRACE
`fj2_at21_text`, `fj2_at21_option2_runs`, `fj2_at21_cosigner_seat_ordinary`,
`fj2_at21_hot_parent_root_made`, `fj2_at18_slots_text`, `fj2_at18_slots_runs`
and `fj2_at18_hot_line`: delete "Q5" from the Gate.

---

## Q6. T10's reach: **B narrowed (B′): cards, md1s and `--sibling-keys`; never the run's own `--keys` or `--seeds`**

**Does B's third clause ever catch anything?** I worked every case
against spec text. The clause covers "any `--keys` value or `--seeds`
seed that fills a seat of the new card that this root does not make".
- **A key at another root's mask letter** (the author's row: first card,
  roots FX1 {B, D} and FX4 {E, F}, `--keys @2=FX1.B2r0` at E's seat). Root
  2's T20c already refuses it, because @3 (F) matches (L24710-24720).
- **A key at a non-mask letter that is this root's child M.** M sits on
  a non-hot seat of the card (T11m), so equal fingerprints carry
  different letters. `create` refuses that (L15114-15116). A `00000000`
  record is compared by neither rule.
- **A `--seeds` seed that is this root's child M.** Its word 1 is in M's
  block, so it seats at letter M, a seat the root makes. The clause does
  not apply.
- **On a new-root successor.** A kept seat's fingerprint is on the
  predecessor card, so the cards clause catches it first. A seat the
  successor adds and keys with this root's child M is caught by the
  equal-fingerprint rule.

So the clause adds no coverage.

**It does change which text the user sees.** T10 runs before T20r/T20c
(L25057-25059).

User moment: Alice, at her **first** card, swaps two `--keys` arguments
between her roots. Under B she gets AT25: "root 1 made seat @2 of key
record: a root makes seeds only at its first card; give that seat's key
from its signer, or use a new root".
- Its premise is false: this **is** the first card.
- "Use a new root" means new draws and every seed new.
- T20c's text names the seat, the path and the matching seat, which is
  exactly what tells a swap apart (L24722-24725).

That fails closed, so it is Minor by the likelihood test. But it is a
wrong remedy that B adds for no gain.

**Grades.**
- **A** (literal): unworkable. It refuses every root run, since the run's
  own keys are its children.
- **C:** sound, but it drops `--sibling-keys`. That is the case of an md1
  sibling without the Fingerprints TLV, whose seat fingerprints arrive
  only as records. The design note's "key … given to the run" covers it.
- **B′** keeps that case and drops the clause above.

**Exact spec text.** L21841-21870, from "fingerprint declared for a seat
by:" through "…; then each seed in order.", becomes:

"fingerprint declared for a seat by:
- any card the run is given (`--addendum-to`, `--supersedes`, `--card`,
  `--sibling` and `--bundle-card`, an md1 among them by the fingerprint
  it declares for a seat), every seat of it, its Fingerprints TLV's
  entry (a seat with no fingerprint, or `00000000`, is compared by
  nothing);
- any `--sibling-keys` value (by its record's or plate's fingerprint,
  at the seat of the card it binds to).
The run's own `--keys`, `--seeds` and hot inputs are never compared: a
key or seed of the new card that is a root's child is checked by T20c
and T20r, the mask checks and the seat map's fingerprint rule (equal
fingerprint, equal letter; §7 `create`), whose texts name the seat and
its fix. **AT25**: "root <n> made seat @<i> of <card id or key record>:
a root makes seeds only at its first card; give that seat's key from its
signer, or use a new root", <card id or key record> filled as T5 fills
it ("set <set id>" for an mr1 card, "md1 <policy id prefix>" for an md1,
"key record" for a `--sibling-keys` value); <i> the seat on that card.
Of several matches, AT25 names the first in this order: the cards in the
order of the run (the `--addendum-to` or `--supersedes` card, each
`--card`, each `--sibling`, each `--bundle-card`), seats ascending; then
each `--sibling-keys` value in order."

The rest of the paragraph ("It runs in *Root mode: order of the run* …
the old root given again on a set whose cards are given.") stands.
Delete `<!-- J2-OPEN: Q6 -->`.

**Exact TRACE text.**
- Replace row `fj2_t10_key_at_another_roots_seat` with: `| §5e | L21841 | "The run's own \`--keys\`, \`--seeds\` and hot inputs are never compared" | (produced by §5e *T10*) the same first card with two roots, FX1 {B, D} and FX4 {E, F} (\`--root - --root -\`, stdin FX1 then FX4), \`--shapes\` one block \`template wsh(multi(2,@0,@1,@2,@3))\`, \`--seat-map B,D,E,F\`, \`--keys @0=FX1.B0r0 @1=FX1.D1r0 @2=FX1.B2r0 @3=FX4.F3r0\`, \`--role alice=creator:B,D,E,F\`, \`--root-first-card\`, \`--no-other-cards-on-these-paths\`: exit 1, stderr holds "seat @2 (letter E) is root 2's child E, but the key given is not its key at m/270028'/1'/2'" (T20c) and does not hold "a root makes seeds only at its first card" | P | FJ2 | fj2_t10_own_keys_not_compared | |`.
- `fj2_t10_old_root_on_sibling`: delete "J2-OPEN Q6" from the Gate.
- The quote gate: the old row's quote "any `--keys` value or `--seeds`
  seed that fills …" leaves the spec together with its row, so no
  allowlist entry is needed. The new quote is a whole sentence of the
  new text.

---

## Q7. AT78's "`mr lost-or-stolen` prints them" before J3: **A**

**User moment.** In a J2 build, Bob's seat @1 must be replaced. Alice
opens `mr procedure replacing-a-seat`.
- Under **B**, the page tells her that `mr lost-or-stolen` prints the
  free letters. She runs it and gets clap's "unrecognized subcommand".
  That is a printed command that fails, so **Important**.
- Under **A** ("`mr create` lists them when it refuses a used one"), the
  pointer is true today: AT15 is followed by AT16's list form (L21144-21147).
- **C** drops the only pointer to the free letters. That is a silent
  step, Minor, and worse than A for no gain.

J3 restores the clause (`mr-fold-j3-spec-carried`).

**Exact text.** Spec L22229: delete `<!-- J2-OPEN: Q7 -->`. The text
stands. TRACE `fj2_proc_page_replacing_a_seat`: delete "Q7" from the
Gate.

---

## Q8. The journal's J2 events: **A**

**User moment.** Alice adds Gina by addendum. `create` ends with AT32
("see `mr procedure adding-a-person-addendum`"). That page's last
paragraph says to write "the new seed made (its letter, never its
words); its ms1 plate and each mk1 plate engraved; …". So she writes
the event without opening J1's page.

A user who reads only J1's page *The journal* still writes "a card is
made" and "an addendum is engraved", but not "new seed G made". No card,
key or address is wrong: **Minor** at worst. B is a J1 text change for
that Minor.

**Exact text.** Spec L22184: delete `<!-- J2-OPEN: Q8 -->`. The text
stands. TRACE `fj2_proc_page_adding_a_person` and
`fj2_proc_page_replacing_a_seat`: delete "Q8" from the Gate.

---

## Q9. Where AT29 prints: **A (with AT76, at the refusal)**

**User moment.** Alice makes a room successor RRm of RN, keeping Bob's
root-made seat D (Bob is a sealed heir; the plate is in his bag). Her dry
run without `--keys`:
1. The run prints the `--room` line, then "seat @0 (letter B): export its
   key at m/270028'/1'/32'" and "seat @1 (letter D): export its key at
   m/270028'/1'/33'", then the no-key refusal.
2. She holds D on no signer. The success-only output (the order of a
   successor, on stdout) is never reached until she has that key.

So under **B** ("with the move order", the design note's literal
placement at L1164), AT29 reaches her only after she has solved the
problem it explains. It is a silent step at the one moment it matters.

**Grades.**
- **B** fails closed. If she exports from a passphrased signer, AT89
  refuses the fingerprint. So by the likelihood test B is Minor, but it
  is the journey-walk class: "missing thing at a moment".
- **C** prints AT29 after success too. By then the key is in the card,
  so the line is noise.
- **A** prints it beside the AT76 line that asks for that key, which is
  F3 step (1)'s purpose.

A departs from the note's literal placement, not from a decision. O24
rules that `create` prints AT29 for such seats, and A does. Flag this to
the owner as a placement call.

**Exact text.** Spec L22043: delete `<!-- J2-OPEN: Q9 -->`. The text
stands. TRACE `fj2_t21_at29_text`: delete "J2-OPEN Q9" from the Gate.
The `mr child --network testnet --letters D` form in the row parses on
this head's `mr child --help`.

---

## Aside: the backticks in the composed successor command (`mr-fold-j-composed-command-backticks`)

**Confirmed.** §5d *The successor command*, "The command" (L21218-21243),
prints each part as its own backticked piece, with "one space between
parts": "`mr create --supersedes <card strings> <chain flags>`", then "
`--network <net>`", then "`--room 16`", and so on. TRACE
`fj2_at21_text` pins exactly that form. The pasted command fails:
- **In bash**, an inner "` `" is a command substitution of a space. It
  glues the parts together, for example `--no-other-addenda--network`,
  so clap refuses the argument. A paste that includes the outer
  backticks runs the first piece alone, which is refused (no
  `--replace`, or no `--shapes`).
- **In fish**, the backticks reach `mr` as literal characters.

**Grade: Important** (J1 text, so the owner decides). Every case fails
closed, but likelihood-test clause (2) fails: a printed command fails as
printed, after the documented fill-ins, because the backticks are not
among the things the text says to fill. The fix is one J1 sentence: a
whole command prints inside one backtick pair, its parts joined by one
space. AT80, AT81 and AT83's partial hot flags keep their own pairs.

---

## Summary

| Q | pick | needs J1 change | confidence |
|---|---|---|---|
| Q1 | A1: `--root-letters`, plus AT87c (refuse a letter on no chain card given) and the addendum page's sentence | n | high (R-Q1 reading); medium-high (AT87c) |
| Q2 | A: drop the branch; "the first 8 characters of the digest on the first \"card digest: \" line" | n | high |
| Q3 | A: keep T21 on addenda (O24 binds); B is sound only if the owner reopens O24 | n | high |
| Q4 | A: not folded (Minor, fails closed) | n | high |
| Q5 | A: part 4a, as written | n | high |
| Q6 | B′: cards, md1s and `--sibling-keys`; drop the run's own `--keys`/`--seeds` clause | n | medium-high |
| Q7 | A | n | high |
| Q8 | A | n | high |
| Q9 | A: AT29 beside AT76 (owner to confirm the placement against the note's "with the move order") | n | high |
| aside | confirmed; Important; fails closed | y (J1 composition sentence) | high |
