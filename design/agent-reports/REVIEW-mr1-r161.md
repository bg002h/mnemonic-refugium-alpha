# REVIEW-mr1-r161: re-review of the E54 M3/M4 fold after r160

Scope: uncommitted `git diff` of `design/SPEC_refugium_mr1.md`. That covers the status entry "Fix-list errata: a card as a flag's first value, and placeholders for several keys" (L3937-3971), §5c L7307-7311, L7782-7788 and L8608-8616, §6 "Unengraved sets" L10529-10537 and L10556-10561, §7 L11228-11321, and the closing checklist L12102-12109. Each was checked against `076b2ef`:
- `crates/mr-codec/src/guard.rs`: L2518-2522 (`EXTRA_PLATE_VALUES`, `EXTRA_PLATE_NOTE`), L2536-2566 and L2666.
- `crates/mr-codec/src/kits.rs`: L1430-1443.
- `crates/mr-codec/src/seating.rs`: L3419 and L3975-3986.
- `crates/mr-cli/src/main.rs`: `card_prefix`, `VARIADIC`, `card_out_of_variadics`.
- `crates/mr-cli/src/common.rs`: `card_in_variadic_flag` and `clap_message` L1466-1478.
- `crates/mr-cli/src/upgrade.rs`: L34.
- `crates/mr-cli/src/create/sibling.rs`: L178 and L1128.
- `crates/mr-codec/src/plates.rs`: L441.
- `crates/mr-cli/src/keys.rs`: `read`.
- `design/SPEC_ERRATA_mr_v0_1.md`: E54 "Minors review fold r1" (M2-M5, choices 1-3) and R4-4/R4-8.

## C / I / M / N

**0 / 0 / 1 / 4**

## How r160 was folded

| r160 | Status | Notes |
|---|---|---|
| I1 EXTRA_PLATE note placement | Fixed | §5c L7784-7786, §6 L10558-10560 and the closing checklist L12105-12107 now read "… `--keys "EXTRA_PLATE_1" "EXTRA_PLATE_2"` before storing them (EXTRA_PLATE_1, EXTRA_PLATE_2 and so on: one quoted value for each extra plate), and check each seat it prints against the plate's label". That matches guard.rs:2564-2565 with `EXTRA_PLATE_VALUES`/`EXTRA_PLATE_NOTE` expanded, word for word, and kits.rs:1436 too. The only differences are the bare `--seeds` placeholder and the `<net>` that §7 permits. |
| M1 "only value" build impact | Fixed | It now reads "the code comments that say 'only value' where the build keeps a first value", so it no longer implies a behaviour change. This matches main.rs L250-253 and common.rs L1348-1350 and L1466-1469. |
| M2 §5c warning over-asks | Fixed | The warning is now scoped to "each seat those seeds fill". The build impact lists "§5c's `--accept-unconfirmed-seeds` warning text", which is correct because seating.rs:3419 still prints bare `RECORDS_OR_PLATES`. |
| M3 reason vs kit carve-outs | Reasonably answered | §7 L11270-11276 now presents the kit placeholders as a deliberate exception that is still open ("E54's choice 3 left them open") and says why bare works for plates. |
| M4 R4-18 unfolded | Partly answered | The entry now says "R4-18's compromised line is not yet in the spec, left for a later fold". No follow-up is recorded (N2). |
| M5 `--sibling-keys` refusal text | **Not addressed** | Carried as M1 below. |
| N1 md1 under `verify` | Not addressed | Carried as N1. |
| N2 "that fold" | Fixed | "E54's choice 3 left them open". |
| N3 "<flag> the flag as typed" | Fixed | "<flag> the flag's name". |
| N4 orphans / tests | Tests fixed ("the tests pinning these texts"). Orphans remain (N4). |

## What I verified and found correct

- The §6 "unrecoverable until" line (L10529-10534) matches guard.rs:2536-2540 word for word: "… --keys "KEY_1" "KEY_2"` passes, MR1_CARD being this card's strings and KEY_1, KEY_2 and so on the record or plate of each seat, one quoted value each". The only exception is the `--seeds "SEEDS_YOU_HOLD"` quoting, which §7's bare-`--seeds` sentence covers.
- The refusal text in the status entry (L3946-3950) and in §7 (L11236-11240) matches common.rs:1475 word for word.
- Exit code 2 is correct. The first-value rule matches `has_value || !needs_value`: `has_value` resets at each flag and is true after `--flag=value`. `--try-seatings` keeps the move (`needs_value = false`).
- For `upgrade`, `<md1 card>` (upgrade.rs:34) does not satisfy `starts_with("<md1>")`. For `--seeds=MR1…`, `card_in_variadic_flag` sets `current` only on `a == f`. Both build changes are therefore real, and both are listed.
- `THEIR_KIT_PLATES` is quoted in the build at seating.rs:3983 (inside `\"{}\"`) and at sibling.rs:1128. Build impact (2) names both files.
- `THEIR_KIT_MK1_PLATES_AND_DEVICE_RECORD` (guard.rs:2544, L2666; seating.rs:3985) is already covered by the earlier PR 40 entry's build impact (3).
- `verify.rs:425` "add `--keys RECORDS_OR_PLATES`" is a hint. It keeps its word, as §7 L11266-11267 and the status entry say.
- No `RECORDS_OR_PLATES_FOR_EVERY_SEAT` or `EVERY_EXTRA_PLATE` is left outside the historical status entries. The earlier entry's "(no spec text uses a `"KEY_1" "KEY_2"` form)" (L3920) is historical, and the new entry supersedes it explicitly.
- I found no new false or contradictory statement.

---

## Minor

**M1. §7 L11231-11232: "with another card given the flag's own refusal of a card string names it". This is still unquoted for `--keys`, and for `--sibling-keys` the refusal names the wrong flag (r160 M5, carried; PLAUSIBLE).**
Problem: only `--seeds`' refusal is spec text (L10953-10955). The `--keys` refusal, "this value is an mr1 or md1 card string: a card is given as the verb's card, not in `--keys`" (plates.rs:441), is not in the spec. `--sibling-keys` values go through `keys::read("--sibling-keys", …)` (sibling.rs:178) into the same plates parse, which hard-codes "not in `--keys`". The fold now makes this path reachable on purpose: a card as `--sibling-keys`' first value stays its value. For that case, the spec promises a refusal "naming it" that the build words for a different flag.
Fix: quote the `--keys` text beside the `--seeds` one near L10953. For `--sibling-keys`, either specify its own text ("… not in `--sibling-keys`: a sibling card goes in `--sibling`") and add it to the build impact, or state that the `--keys` text is reused as is.

## Nits

**N1. §7 L11228-11241 (r159 N2 / r160 N1, still open).** `card_in_variadic_flag` matches `md1` for every verb and at any value position. Under `verify` (prefix `mr1` only), `mr verify --seeds S MD1X` with no card moves nothing. The build then prints "no card was given … give it before the flags, or after them with another value", which does not help with an md1. The spec's rule speaks only of a *first* value and does not describe this case. Add one sentence, or a build follow-up to limit the check to `card_prefix(verb)` and the first value.

**N2. Status L3959-3961.** "left for a later fold" names no tracker. The repo has no FOLLOWUPS entry and no other spec mention of R4-18, so the unfolded R4-18 texts can be lost. A one-line follow-up name would close r160 M4.

**N3. §5c L8611-8613 and §7 L11258-11260: the note's grammar, and the §7 rule versus the §5c variant.**
- In "check with `…--keys "KEY_1" "KEY_2"`, KEY_1, KEY_2 and so on a record or plate for each seat those seeds fill, one quoted value each", the clause has no verb. The build's §6 line borrows "being" from "MR1_CARD being …". Because this warning is new text the build must print, "KEY_1, KEY_2 and so on being a record or plate …" would read better.
- §7 states the note form as "the record or plate of each seat". The §5c variant ("a record or plate for each seat those seeds fill") is recorded only in the status entry. A parenthesis in §7, "(§5c's unconfirmed-seeds warning: each seat those seeds fill)", would make the rule complete.

**N4. Reflow orphans (cosmetic, partly carried):**
- "twin names the other seeds\n  by letter" (L7787-7788)
- "the\n  creator's own check covers\n  every seat" (L10560-10562)
- "a\n  language other than\n  English" (L12108-12110)
- "one quoted value\n    each\" (<net> the\n    run's network" (L8612-8614)
