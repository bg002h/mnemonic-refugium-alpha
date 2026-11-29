# REVIEW-mr1-r160: re-review of the E54 M3/M4 fold (card as a flag's first value; several-keys placeholders)

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md`: the status entry "Fix-list errata: a card as a flag's first value, and placeholders for several keys" (L3937-3966), §5c L7303-7307, L7778-7784, L8604-8611, §6 "Unengraved sets" L10524-10556, §7 L11219-11268, and the closing checklist L12094-12101. Checked against `076b2ef`: `crates/mr-cli/src/main.rs` (`card_prefix`, `VARIADIC`, `card_out_of_variadics`), `crates/mr-cli/src/common.rs` (`card_in_variadic_flag`, `clap_message`), `crates/mr-codec/src/guard.rs` (L2518-2566), `crates/mr-codec/src/kits.rs` (L1430-1443), `crates/mr-codec/src/seating.rs` (L3419, L3975-3986), `crates/mr-cli/src/create/sibling.rs` (L1128, L169-178), `crates/mr-cli/src/keys.rs`, `crates/mr-codec/src/plates.rs` L441, `crates/mr-cli/src/upgrade.rs`, `crates/mr-cli/tests/jf4_items.rs` (`jf4_8a`), and `design/SPEC_ERRATA_mr_v0_1.md` E54 "Minors review fold r1" (M2-M5, choices 1-3).

## C / I / M / N

**0 / 1 / 5 / 4**

## How r159 was folded

| r159 | Status | Notes |
|---|---|---|
| I1 first value, not only value | Fixed | L11223-11227 "**first** value … whatever follows it" matches `has_value \|\| !needs_value` (it resets on each flag). |
| I2 `--try-seatings` | Fixed | L11234-11235 matches `needs_value = variadic && !a.starts_with("--try-seatings")`. |
| I3 `upgrade` | Fixed by build impact | Build impact (1) names `upgrade`'s `<md1 card>` (`clap_message` tests only `<mr1>`/`<md1>`; upgrade.rs:34 `value_name = "md1 card"`). |
| I4 KEY_n wording | Fixed | §6 L10526-10529 matches guard.rs:2537-2540 word for word. The §5c L7306 gloss is in parentheses and is not offered as a quote. |
| I5 `THEIR_KIT_PLATES` | Fixed by build impact | The unquoting is listed (`seating.rs`, `create/sibling.rs`). The credit wording is still odd (N2). |
| M1 `--seeds=MR1…` | Fixed by build impact | `card_in_variadic_flag` sets `current` only on `a == f`, so the build change is real and it is listed. |
| M2 R4-8a rationale | Fixed | |
| M3 split chunk set | Fixed | L11235-11237. |
| M4 reasons | Partly fixed | See M3 below. |
| M5 `RECORDS_OR_PLATES` warning | Fixed by conversion and build impact | The new text brings a new problem (M2 below). |
| M6 R4-18 unfolded | **Not addressed** | See M4 below. |
| M7 supersedes | Fixed | L3954-3956. |
| N1 `--keys` refusal text | Not addressed | Folded into M5 below. |
| N2 md1 under verify | Not addressed | N1 below. |
| N3 heading | Fixed | |
| N4 orphans | Partly fixed | New orphans (N4). |

What checks out: the refusal text at L3943-3947 and L11228-11232 matches `common.rs:1472` word for word. The exit code is 2 (jf4_8a asserts it). In the build, a card after `--flag=value` is moved (`has_value = a.contains('=')`), and the spec's first-value rule correctly applies only to a card glued with `=`. `upgrade`'s hoisting prefixes are `md1` and `mr1` (`card_prefix`), as L11219 says. The EXTRA_PLATE note text matches `guard::EXTRA_PLATE_NOTE` word for word. The hint "add `--keys RECORDS_OR_PLATES`" (verify.rs:425) matches L11261. No `RECORDS_OR_PLATES_FOR_EVERY_SEAT` or `EVERY_EXTRA_PLATE` is left outside the historical status entries.

---

## Important

**I1. §5c L7780-7783, §6 L10551-10555, closing checklist L12095-12099: the EXTRA_PLATE note is placed differently from the build.**
Problem: the build prints "run `mr verify … --seeds "EVERY_SEED_BUT_L" --keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` before storing them (EXTRA_PLATE_1, EXTRA_PLATE_2 and so on: one quoted value for each extra plate), and check each seat it prints against the plate's label" (guard.rs:2564-2565; the kit-notes twin in kits.rs:1436 likewise puts "before storing them (…)" first). All three spec quotes put the parenthesis *before* "before storing them". These are printed texts in quotation marks, and the status entry presents the fold as "the build's" with no build impact for this line. A port that follows the spec therefore prints a different line, or the build would have to change for nothing. This is the same class of defect as r159 I4.
Fix: in all three places, move the note after "before storing them": "… --keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` before storing them (EXTRA_PLATE_1, EXTRA_PLATE_2 and so on: one quoted value for each extra plate), and check each seat …". In §5c L7780-7783, where the quote ends at "before storing them", end it with "before storing them (EXTRA_PLATE_1, …)".

## Minor

**M1. Status L3962 Build impact (1): "a card as the first value, not only the only value, kept" asks for a change the build already has.**
Problem: `card_out_of_variadics` already keeps a card that is the flag's first value, whatever follows it (`has_value` is false until the flag's first value). jf4_8a covers it. As written, the item reads as a behaviour change that the mirror branch must make. Only doc-comments say "only value": main.rs L250-253, common.rs L1348-1350 and the comment at L1466-1469.
Fix: "(1) … ; the doc-comments' 'only value' read 'first value' (no behaviour change)", or drop the clause.

**M2. §5c L8607-8609: "the record or plate of each seat" over-asks in the `--accept-unconfirmed-seeds` warning.**
Problem: the old placeholder was `RECORDS_OR_PLATES`, with no scope. The new note, copied from the "unrecoverable until" line, which is about *every* seat, tells a user who could not confirm their seats to supply a key for **each seat**. `verify` needs only every *seed-supplied* seat confirmed (L12974-12976). At a co-signer's or heir's kit, which lacks its own seat's plate (L7286-7287), the run as described cannot be assembled. This is also the one place where the KEY_n note is the spec's own words rather than the build's (the build prints bare `RECORDS_OR_PLATES`, seating.rs:3419).
Fix: scope it, for example ", KEY_1, KEY_2 and so on the record or plate of each seat these seeds fill, one quoted value each". Alternatively, keep the §6 wording but say why the stronger check is wanted. Either way, the build impact "§5c's warning text" covers the change.

**M3. §7 L11250-11268: the stated reason for per-value quoting applies equally to the kit placeholders that stay bare.**
Problem: the rule quotes each value "so that a user who quotes the placeholder they replace gives one value per key, `--keys` refusing several keys inside one pair of quotes". A user who quotes `THEIR_KIT_PLATES` the same way hits the same refusal. `--keys` rejoining a plate the shell split (L11266) was also true of `EVERY_EXTRA_PLATE`, which the fold nonetheless converted. As it stands, the text gives a reason and then two contrary carve-outs, and says nothing on why they differ.
Fix: state the kit placeholders as a deliberate exception that is still open, for example "stay bare for now (spec PR 41; E54 choice 3 leaves the kit placeholders to the build thread), as `--keys` rejoins a plate a shell split; a user who quotes such a placeholder is refused by R4-4", or record a follow-up to convert them like the extra plates.

**M4. Status L3957-3959: "The same fold's cheap-hot-wallet command (M2) … quote no spec text" (r159 M6, not addressed).**
Problem: this is true only because R4-18, which E54 M2 amends, is still unfolded. L9120 and L11796 still read "(deadline: its hot path's opening)", without R4-18's additions. The build prints the cheap-hot-wallet command (`handout::cheap_hot_wallet_scan_command`, used by create/sibling.rs and the `--for-spend --compromised` runbook). As written, a reader can take the entry to mean nothing is outstanding.
Fix: "M2 amends R4-18's texts, which the spec does not yet carry (R4-18 unfolded; tracked as …)", and open the follow-up.

**M5. §7 L11227-11228: "the flag's own refusal of a card string names it" rests on texts the spec does not carry, and for `--sibling-keys` that text names the wrong flag (PLAUSIBLE).**
Problem: only `--seeds`'s refusal is spec text (L10953-10955). `--keys`'s refusal ("this value is an mr1 or md1 card string: a card is given as the verb's card, not in `--keys`", plates.rs:441) is not. `--sibling-keys` values go through `keys::read("--sibling-keys", …)` (create/sibling.rs:178) into the same plates parse. Its refusal would therefore read "… not in `--keys`" under a `--sibling-keys` label, and it does not suggest `--sibling`, which is what a card next to `--sibling-keys` most likely meant. This is not exercised by jf4_8a, which tests only `--seeds` and `--keys`.
Fix: quote the `--keys` text in §7 (or at the `--keys` refusal list near L10945). For `--sibling-keys`, either specify its text ("… not in `--sibling-keys`: a sibling card goes in `--sibling`") and add it to the build impact, or say the `--keys` text is reused.

## Nits

**N1. §7 L11223-11233 (r159 N2, still open):** `card_in_variadic_flag` matches `md1` for every verb, and at any position. `mr verify --seeds S1 MD1X` with no card does not move MD1X (verify's prefix is `mr1` only), so the build prints "no card was given … give it before the flags, or after them with another value". That advice does not work for an md1 under `verify`, and the spec rule, which covers only a *first* value, does not describe the case. Add a sentence ("an md1 string under a flag of a verb whose card is mr1 draws the same refusal") or a build follow-up to limit `card_in_variadic_flag` to `card_prefix(verb)` and the first value.

**N2. §7 L11266-11267:** "(*default*, spec PR 41; the build's choice 3 of that fold left them open)". The phrase "that fold" reads as PR 41's fold, but choice 3 is E54's. E54 choice 3 also left them "as the build thread wrote them", that is, quoted. Write "E54 choice 3 left them to the build thread".

**N3. §7 L11232-11233:** "<flag> the flag as typed, in the `--flag value` and `--flag=value` spellings alike". In the `=` spelling, the flag as typed is `--seeds=MR1…`, which "(not echoed)" forbids. The build names the canonical flag from `VARIADIC`. Write "<flag> the flag's name (`--seeds`, `--keys`, `--sibling-keys`)".

**N4. Reflow orphans:** "the creator's kit-notes\n  twin names the other seeds\n  by letter" (L7783-7785), "the\n  creator's own check covers\n  every seat" (L10556-10558), and "for each seed in a\n  language other than\n  English" (L12100-12102). These are cosmetic. The build impact also omits "with tests" and the re-pins. The `THEIR_KIT_PLATES` unquoting flips pinned assertions in `jf_items.rs` 2951/2978, `pr31_heir_cards.rs` 912/922, `m13a_create_sibling.rs` 339 and `m10a_seating.rs` 2180, and the §5c warning flips `m10a_seating.rs` 1927 and `jf_items.rs` 3000.
