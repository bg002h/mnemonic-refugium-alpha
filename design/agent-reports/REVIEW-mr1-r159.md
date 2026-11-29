# REVIEW-mr1-r159: fold of E54 "Minors review fold r1" M3/M4 (card as a flag's only value; several-keys placeholders)

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md` (status entry "Fix-list errata: a card as a flag's only value, and placeholders for several keys", §5c, §6 "Unengraved sets", §7 "Input and output", §7 closing checklist), checked against `076b2ef:design/SPEC_ERRATA_mr_v0_1.md` E54 (M2-M5, Choices 1-3, R4-4, R4-8, R4-18), `076b2ef:crates/mr-cli/src/main.rs` (`card_out_of_variadics`, `VARIADIC`, `card_prefix`), `076b2ef:crates/mr-cli/src/common.rs` (`card_in_variadic_flag`, `clap_message`), `076b2ef:crates/mr-codec/src/{guard,kits,seating}.rs`, `076b2ef:crates/mr-cli/src/{create/sibling,upgrade}.rs`.

## C / I / M / N

**0 / 5 / 7 / 4**

What checks out: the refusal text matches `common.rs:1472` word for word; exit 2 is right (clap `MissingRequiredArgument`, `e.exit_code()`), and as a parser error it is already in §7's closed usage-error list; "(not echoed)" and quoting only a flag name fit the allowlist. No `RECORDS_OR_PLATES_FOR_EVERY_SEAT` or `EVERY_EXTRA_PLATE` is left outside historical status entries (L3916-3922 PR 41, and the new entry). Every reading in the new entry and in §7 is marked *default*, and none is called "ruling" or "owner's". `--keys` rejoining a plate the shell split is backed by spec text (L10944-10948: "A `--keys` value of groups alone ... continues the plate string before it"). No `ms encode`, `type seed`, `--next 0:A/24` or `--height HEIGHT --time TIME` export command is in the spec, so M2/M5 really do quote no spec text (but see M6).

---

## Important

**I1. §7 L11213-11223: the build's rule is "a flag's *first* value", not "only value".**
Problem: `card_out_of_variadics` (main.rs) leaves a card string in place when the variadic flag has no value yet (`has_value || !needs_value`), whatever follows. `mr verify --seeds MR1CARD "word … word"` keeps MR1CARD as the first of two `--seeds` values, and with no other card it gets the "no card was given" refusal. The spec's "a card string that is a flag's **only** value", with its reason "moving it would leave the flag with no value", does not describe this. A port that follows the spec moves the card here and parses fine, so its behaviour differs from the build's.
Fix: "A card string typed before the flag has any value (its first value) is not moved, since it may be the flag's only value: …". Or record it as a build follow-up if the spec's "only" is what is wanted.

**I2. §7 L11213: `--try-seatings` is excluded from the rule in the build.**
Problem: `needs_value = variadic && !a.starts_with("--try-seatings")`, so a card that is `--try-seatings`'s only value **is** still moved, because its K is optional. The new sentence covers every flag in the list just above, `--try-seatings` included, and its reason ("would leave the flag with no value") does not hold for an optional value.
Fix: add "(not `export`'s `--try-seatings`, whose K is optional, so a card after it is still moved)".

**I3. §7 L11216-11222: `upgrade` does not print "no card was given".**
Problem: the hoisting list names "`upgrade`'s md1", but `clap_message` gives the new text only when the missing argument starts `<mr1>` or `<md1>` (common.rs:1462-1463). `upgrade`'s positional has `value_name = "md1 card"` (upgrade.rs:34), so clap reports `<md1 card>...`, which fails `starts_with("<md1>")`. `mr upgrade … --keys MD1CARD` (or `--sibling-keys`/`--seeds`) with no positional md1 therefore prints clap's generic "the following required arguments were not provided: <md1 card>...". That is exit 2 and echoes nothing, but it is not the spec's text.
Fix: in the spec, either limit the refusal to the `mr1` verbs and give `upgrade`'s generic text, or keep the sentence and list under **Build impact** "match `<md1 card>` in `clap_message` (upgrade)".

**I4. §6 L10514-10518, §7 L11239-11240, status L3954-3956: the KEY_n note's wording is not the build's.**
Problem: the build already prints (guard.rs:2537-2540) "... --keys \"KEY_1\" \"KEY_2\"` passes, MR1_CARD being this card's strings and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each". The spec quotes instead "passes, MR1_CARD being this card's strings (KEY_1, KEY_2 and so on: one quoted value for the record or plate of each seat)". This makes the build change for nothing, against the "the build being the source" premise. In §6 the parenthetical also hangs off "this card's strings", so it reads as if it explains the card. The status hedges with "the KEY_n note's wording if the build's differs", and it does differ. (The EXTRA_PLATE note does match `guard::EXTRA_PLATE_NOTE`.)
Fix: quote the build's text in §6 and in the §7 rule ("…, MR1_CARD being this card's strings and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each"), §5c's descriptive gloss to match. Then the build impact is "none".

**I5. Status L3950-3952 and §7 L11247-11250: "`THEIR_KIT_PLATES` … stay bare" is not what the build prints, and build impact says "none".**
Problem: at 076b2ef the build prints `--keys \"THEIR_KIT_PLATES\"` quoted, in seating.rs:3979-3983 (the §5c typed-letter line, spec L7273-7274 bare) and in create/sibling.rs:1128 (the order-of-a-move step (2), spec L12392-12393 bare). That is exactly the R4-4 "several plates in one quoted value" defect M3 fixed for the checklist. `THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD` is also still quoted (guard.rs:2544, 2666; seating.rs:3985), though that one is PR 41's pending build impact. The §7 carve-out credits the bare form to "the build's choice 3 of that fold". E54 choice 3 decided nothing about bareness: it said the kit placeholder "has the same several-keys-in-one-quote problem and is left to the build thread". The bare form comes from PR 41 (status L3916-3922).
Fix: credit the carve-out to PR 41's build question (3) (with E54 choice 3 only as "left open there"). Add to **Build impact**: "unquote `THEIR_KIT_PLATES` in seating.rs and create/sibling.rs (R4-4 refuses it quoted)", next to PR 41's pending `THEIR_KIT_MK1_PLATES "THEIR_DEVICE_RECORD"`.

## Minor

**M1. §7 L11213-11223: the `--seeds=MR1…` / `--keys=MR1…` spelling.**
Problem: a card glued with `=` is one argv word starting `-`, so `card_out_of_variadics` never moves it. `card_in_variadic_flag` sets `current` only on `a == f`, so it never names it either. With no other card the user gets clap's generic "the following required arguments were not provided: <mr1>...", not "no card was given". The new sentence ("a card string that is a flag's only value … the verb refuses …") covers this spelling too.
Fix: say "typed as the next word after the flag", or add the `=` form to build impact (`card_in_variadic_flag` matching `f=`).

**M2. §7 L11221-11223: the R4-8a rationale is misdescribed.**
Problem: "a card glued onto `--seeds` having been read as a seed" is R4-8**b**'s subject ("a card or plate after a seed is not glued onto it as a group"). Per E54 choice 1, the R4-8a defect was that hoisting left the flag with no value and clap said "a value is required".
Fix: "(… journeys r4 R4-8a: moving it left the flag with no value, and the parser's 'a value is required' named no card)".

**M3. §7 L11223-11224: "A chunk set split around the flags reads as typed" is now false in one case.**
Problem: `mr verify --seeds MR1_S1 MR1_S2` keeps string 1 as `--seeds`'s value and moves only string 2. The card is then read as string 2 alone, and `--seeds` refuses string 1 as a card string.
Fix: add "unless its first string is a flag's first value (above)", or state that case's outcome.

**M4. §7 L11238-11250: the placeholder rule's reasons do not hang together.**
Problem: the reason given for quoting each value, "since `--keys` refuses several keys inside one pair of quotes", argues against a *quoted* list placeholder (the build's old `"RECORDS_OR_PLATES_FOR_EVERY_SEAT"`). The spec's old forms were **bare**, and two sentences later bareness is defended for kit plates because "`--keys` rejoins a plate a shell split". That defence fits `EVERY_EXTRA_PLATE` (all mk1 plates) just as well. So the text does not explain why extra plates changed and kit plates did not. The real reasons are records (the `'` in a path) for KEY_n, and following the build for EXTRA_PLATE_n.
Fix: give one reason per case. KEY_n: "can be a record, which must be quoted". EXTRA_PLATE_n: "as the build prints it (one value per plate, which also reads per plate)". Kit plates: bare, since all mk1 plates and `--keys` rejoins a split plate.

**M5. §5c L8597-8598: `--keys RECORDS_OR_PLATES` is now left out of the §7 rule.**
Problem: the `--accept-unconfirmed-seeds` warning is a printed, backquoted `mr verify` command whose placeholder stands for several keys and can mix records and plates. The new §7 rule says such a placeholder "is printed once per value, each in double quotes, with a note". PR 41's sentence that covered bare mixed lists is superseded, and the carve-out names only the kit placeholders. The build still prints it bare (seating.rs:3419).
Fix: either add it to the carve-out ("and `RECORDS_OR_PLATES` in `--accept-unconfirmed-seeds`'s warning, as the build prints it") or convert it to `"KEY_1" "KEY_2"` with build impact. (verify's hint L12967 is a flag fragment, not a command, so it is fine.)

**M6. Status L3952-3954: "M2 … quote[s] no spec text, so need no erratum".**
Problem: this holds only because R4-18, which M2 amends, is itself unfolded. The spec's compromised history line (L9108-9109, "… (deadline: its hot path's opening)") lacks R4-18's ", or now when that path is open already" and the cheap-hot-wallet clause, and §7a/`--for-spend --compromised` lacks the wallet line. The build prints both (create/sibling.rs:1174-1180, handout.rs:738-749).
Fix: say "M2 amends R4-18's texts, which the spec does not yet carry (R4-18 unfolded)", and open or track that fold so the claim cannot be read as "nothing outstanding".

**M7. Status L3949-3951: it supersedes more of PR 41 than it says.**
Problem: PR 41 (3) (L3918-3920) also kept `EVERY_EXTRA_PLATE` bare "as `--keys` rejoins a plate a shell split". The new entry says only that it supersedes "PR 41's sentence that kept `RECORDS_OR_PLATES_FOR_EVERY_SEAT` bare".
Fix: "superseding PR 41 (3)'s bare `EVERY_EXTRA_PLATE` and `RECORDS_OR_PLATES_FOR_EVERY_SEAT`".

## Nits

**N1. §7 L11214-11215:** "the flag's own refusal of a card string" is spec text only for `--seeds` (L10939-10941). The build's `--keys` refusal ("this value is an mr1 or md1 card string: a card is given as the verb's card, not in `--keys`", plates.rs:441) and any `--sibling-keys` one are not in the spec. Quote them or cite them.

**N2.** `card_in_variadic_flag` matches `md1` for every verb. `mr verify --seeds MD1…` with no card gets "give it before the flags", and verify would then refuse it as md1. The spec's "an mr1 or md1 card string" mirrors this; consider a note, or a build follow-up.

**N3. Status heading L3937-3938:** it names "§6, §7", but §5c (L7297, L7772) changed too.

**N4. Reflow orphans:** L10519-10520 ("…keeps mk1 plates, … is the only\n  check\n  that…") and L12082-12083 ("…(§5c, §6, r31\n  M-5"). Cosmetic.
