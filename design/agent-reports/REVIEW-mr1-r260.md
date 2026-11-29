# REVIEW-mr1-r260

Scope: the whole fold `git diff ee692025 93989126 --
design/SPEC_refugium_mr1.md design/FOLLOWUPS.md` on branch
`claude/spec-thread-4-vlz8ap`, reviewed fresh: the §4 entry "Journeys
round 8 build: the build's spec items" (L7410 to L7739), its normative
edits, the renumbered citations of older entries and the FOLLOWUPS
changes. The build was read at `origin/claude/project-thread-o0042a`
`9b0460ca`; E58 from the scratchpad copy of the errata. Line numbers are
at `93989126` unless marked otherwise.

Tally: C / I / M / N = 0 / 0 / 7 / 7

## Summary of checks

- **(1) The refusal.** Well specified in §5c *Fingerprints on every card*
  (L13483 to L13499): exact text, <list> form, "in its admission, before
  any line is printed", the owner ruling cited, marked not yet built.
  §7 `upgrade`'s order of admission (L19318 to L19327) places it in the
  md1's admission, before the witness parse and `create`'s order of the
  run, which matches `admit` (`upgrade.rs` L279; the TLV read L319 to
  L327, after the convention's network check and the Pubkeys parse).
  - Leftovers: a grep for "left out", "left-out", "mixed md1", "mixed
    md", "sparse" over the spec outside the two round-8 entries and over
    FOLLOWUPS finds only unrelated uses (passphrase left out, a character
    left out, md-codec's sparse per-`@N` list) and the intended texts
    (L12371 to L12373, L13483 to L13499, L19322 to L19324, the three new
    FOLLOWUPS entries). No "left-out seat" exception survives.
  - Restored texts: §2, §5c seating steps (c)/(d), r34 M-3's keyed-seat
    rule, the shared-letter rule, §7 `upgrade` *Keys* (L19328 onward, and
    "the md1's declared fingerprint, else (the card adds the Fingerprints
    TLV) …", L19344 to L19346), `verify`, *Kit plates*, *Extra plates*,
    the kit notes and the seat checks are byte-identical to `ee692025`
    except for the 26 re-marked markers and the intended changes listed
    under (2). The bag step differs only by items (9), (14), (15) and the
    mixed-md1 parenthesis (L12371 to L12373).
  - Build impact: `admit` L279 and L319 to L327 are exact; `card_fps`
    (`create.rs` L2432 to L2438) is exact. Gaps: the new `Error` variant's
    `m9_guard` fixture (M-2), the rows that issue a mixed md1 (M-3), and
    the seating rule's wording (M-4).
- **(2) The other items.** Every quoted "as built" text I checked matches
  `9b0460ca` exactly: `platelead.rs` `text::lead`/`check`/`as_read`/
  `other_order`/`readings` (L89 to L191), `seating.rs` `CHECK` (L5346),
  `check_tail` (L5350), `map_refusal` (L5359) and `word1_refusal`
  (L5391), including both fallbacks and the `--seat-map` form;
  `create.rs` L1381 to L1390 (the generic refusal's check, out of order
  and a rebind named); `hotrun.rs` `beside_words` (L984 to L991, ST-B1);
  `history.rs` `hot_on_note` (L1927 to L1942, ST-B5); `current.rs`
  `within_scan_refusal` (L54 to L96, ST-B4); `handout.rs` L251 (ST-B9's
  old text); `uprun.rs` L199 to L210 (r1 N-5's old text); `kits.rs`
  `bag_step` (L2468 to L2552), `remint_upgrade_keys` (L839 to L861),
  `remint_note` (L2866 to L2872), the own-seat check line (L2268 to
  L2275); `describe.rs` L669 to L686 (R8-11's marks past E_0).
  - R8-1's final rule holds: every lead naming two readings, every tie
    refusal and the generic off-path refusal end in the check; the tie
    refusals name both causes with no ready value; `--word1 @j` lifts
    nothing at an unkeyed `00000000` seat on a card with the TLV, and the
    `--no-fingerprints` case is a recorded FOLLOWUPS
    (`mr-word1-lifts-typed-letter-consent`).
  - The 26 re-marked markers: the count of "as built, errata E57" in the
    body goes from 3 to 29; each cited E57 section exists ("R7-1" (a)/(b),
    "R7-2", "R7-3", "R7-4", "Spec PR 58 build", "Spec PR 59 build: R7-1
    reconcile" items 1, 3, 4, 5, 7, "Build 3 leftover Nits (B3N)").
  - Coverage: ST-B1 to ST-B10, r1 N-5, r5 N-2/N-3, the R8-1 items (a) to
    (e) of `mr-journeys-rerun-fixlist-r8`, Part A's narrowed spec-thread
    item, r2 fold items 6, 7, 10, 11, 12, I-1, M-1, N-4, re-check r3 M-2,
    N-3 and R8-11's two items are each answered. Part A's first-build
    suggestion (require `--seat-map`) is moot under R8-1 and needs no
    item.
- **(3) Citations.** Outside the entry I mapped `ee692025` to `93989126`
  by a line diff and compared every renumbered citation in the changed
  hunks of older entries: 551 citations ≥ L7000, 0 wrong; the 32 that
  fall in a rewrapped region were checked by text (all land on the same
  words). Inside the entry I checked all 38 spec ranges and 26 build
  ranges against the text they name; all hold (L17764 to L17769 stops two
  lines before its marker ends, harmless). No code, manual or errata
  number changed in older entries.
- **(4) House style.** No new line exceeds 74 characters; parentheses,
  backticks and double quotes balance in the entry and across the spec
  (the spec's one-paren surplus predates the fold). "ruled" is used only
  for the 19:55 and 12:57 owner rulings and older ones. Ragged rewraps
  remain (r258 N-4, recorded). Defects below.

## Findings

### M-1: FOLLOWUPS says r5 N-2 and N-3 are "left as built", while item (8) drops the clause they are about

- **Where:** `design/FOLLOWUPS.md` L1228 (last sentence of
  `mr-jf8-build-spec-items` **What**); spec L7480 to L7487.
- **Problem:** item (8) says the re-mint clause goes, "and r5 N-2 and
  N-3, on that clause, go with it". The same FOLLOWUPS **What** says the
  clause goes with (10), then closes "review r5 N-2 and N-3 (the re-mint
  clause's "record or seed" and its plural) are left as built". Both
  cannot hold; the second is a leftover of an earlier round.
- **Evidence:** `kits.rs` L839 to L861 (`unfingered` clause, "whose
  fingerprint this run took from its record or seed"), which r5 N-2/N-3
  are about.
- **Fix:** replace the last clause of L1228 with "review r5 N-2 and N-3
  (the re-mint clause's "record or seed" and its plural) go with that
  clause (item (8))."

### M-2: Build impact (10) omits the `m9_guard` fixture a new `Error` variant needs

- **Where:** spec L7638 to L7642 (item (10)'s Build impact).
- **Problem:** "a new `Error` variant naming the seats" is listed, but
  `crates/mr-codec/tests/m9_guard.rs` `m9_guard_separators_error_display`
  (L5626) fails unless `every_error()` (L4528) carries one instance of
  every variant `src/error.rs` declares ("no fixture for …"). The build
  impact lists no such test change.
- **Evidence:** `m9_guard.rs` L5638 to L5641 at `9b0460ca`; E57's "Spec
  PR 58 build" notes the same audit ("No new `Error` variant, so
  `m9_guard` `every_error` is unchanged").
- **Fix:** after "a new `Error` variant naming the seats" add ", with its
  instance in `mr-codec/tests/m9_guard.rs` `every_error` (L4528), <list>
  of two seats so the separator audit reads it".

### M-3: Build impact (8) and (10) name one of six rows that issue a mixed md1

- **Where:** spec L7634 to L7635, L7645 to L7648.
- **Problem:** after (10) `upgrade` refuses every mixed md1, each row
  built on `jf8_b_advice.rs`'s `up_mixed()` (L60) breaks, but only
  `jf8_pr63_2_upgrade_mixed_md1_names_each_form` is named ("among them").
  Unnamed: `jf8_pr64_9_mixed_md1_takes_the_cards_fingerprint` (L307),
  `jf8_pr64_9_mixed_md1_declarations_form_is_refused` (L402),
  `jf8_badv_m3_mixed_note_names_the_seat_and_its_plate_remints` (L609;
  item (8)'s "rows that pin the clause"), and the "mixed" case inside
  `jf8_pr64_9_printed_commands_followed_literally_pass_verify` (L375,
  entry L382) and `jf8_pr64_9_no_text_names_from_md1` (L427). Their TRACE
  rows (TRACE L5015, L5019, L5024 at `9b0460ca`) move too.
- **Fix:** in (8), after "the rows that pin the clause" add
  "(`jf8_badv_m3_mixed_note_names_the_seat_and_its_plate_remints`,
  `jf8_b_advice.rs` L609)"; in (10), replace "among them" with
  "`jf8_pr64_9_mixed_md1_takes_the_cards_fingerprint` (L307) and
  `jf8_pr64_9_mixed_md1_declarations_form_is_refused` (L402) in
  `jf8_b_advice.rs` among them, with their TRACE rows, and the `mixed`
  case dropped from that file's `up_mixed()` loops (L382, L427)".

### M-4: "not by the card's TLV" misstates the kept typed-letter rule

- **Where:** spec L7650 to L7653.
- **Problem:** the Build impact says `seating.rs`'s typed-letter form,
  refusal, consents and line go "by whether the card keys the seat or
  declares a fingerprint other than `00000000` for it, not by the card's
  TLV". On a `--no-fingerprints` card every seat no seed or `--word1`
  confirms is still refused, a keyed one included (§5c L11902 to L11909;
  §7 `create` L18048 to L18050, review r259 M-2). So the TLV still
  decides first; the per-seat test applies only on a card with it. Read
  literally, a port would stop refusing keyed seats on a
  `--no-fingerprints` card.
- **Fix:** replace "going by whether the card keys the seat or declares a
  fingerprint other than `00000000` for it, not by the card's TLV" with
  "going, on a card with the TLV, by whether the card keys the seat or
  declares a fingerprint other than `00000000` for it, not by the TLV
  alone (a `--no-fingerprints` card keeps its rule)".

### M-5: Item (10) has no build marker, and its "as built" reads as one

- **Where:** spec L7493 to L7498.
- **Problem:** every other item says "*default*, as built" or "not yet
  built". Item (10) reads "…, in place of keeping its sparse TLV, as
  built (ruled, owner, …)". The "as built" belongs to "keeping its
  sparse TLV", but in that slot it reads as the item's own marker, which
  says the refusal is built. It is not (§5c L13494 "not yet built").
- **Fix:** replace "in place of keeping its sparse TLV, as built (ruled,"
  with "in place of keeping its sparse TLV, which the build does (not
  yet built; ruled,".

### M-6: ST-B10's reason says every other <N> can be given back, but two "less than" forms stay

- **Where:** spec L7539 to L7543 (item (12)); §7 `current` L20917 to
  L20920.
- **Problem:** the reason is "'less than 0.1 years' cannot be given back,
  every other <N> can", and §7 says "as built such an <N> reads 'less
  than 0.1 years' or 'less than 1 day', which cannot be given back". The
  new rule keeps "less than 1 hour" everywhere and "less than 1 day" in
  `address` and `member` (L20913 to L20914). Neither can be given back
  either. The reason is false as written.
- **Fix:** in item (12), replace "every other <N> can" with "an <N> in
  a smaller unit can, and only a lead below the smallest unit `--min-lead`
  takes there stays 'less than …'"; in §7 L20917 to L20919 replace "as
  built such an <N> reads 'less than 0.1 years' or 'less than 1 day',
  which cannot be given back" with "as built such an <N> reads 'less
  than 0.1 years', or 'less than 1 day' in `current`, though a smaller
  unit can give it back".

### M-7: The own-seat check line says it matches §6's checklist, but §6 drops the record where the kit gives a value

- **Where:** spec L13528 to L13540.
- **Problem:** the new line always carries `"THEIR_DEVICE_RECORD"` and
  THEIR_KIT_SEAT_CHECKS, "as §6's closing checklist gives that holder's
  command". §6 (L16548 to L16560) prints `"THEIR_DEVICE_RECORD"` "only
  where … that holder's kit notes give no `--seat-check` value", and
  §5c's typed-letter form says the same (L11891 to L11894). On a
  `--no-fingerprints` card whose co-signer's kit gives values, the two
  commands differ, and the line's "as §6 … gives" is false.
- **Fix:** either state the line's record as §6 does (append
  "\"THEIR_DEVICE_RECORD\" printed only where §6's checklist prints it")
  or replace "as §6's closing checklist gives that holder's command"
  with "§6's closing checklist command with the device record always
  given, since the line follows the note that the device record alone
  confirms the holder's seat".

## Nits

### N-1: "seats <list>" reads "seats @1" for one seat

- **Where:** spec L13485 to L13490 (and its echo at L7494 to L7495,
  FOLLOWUPS L1228).
- **Problem:** the refusal reads "declares no fingerprint for seats
  <list>", <list> "@1" for one. The bag step puts the noun in the list
  ("seat @1", "seats @0, @1 and @2").
- **Fix:** "declares no fingerprint for <list>", <list> "seat @1", or
  "seats @0 and @2" for two.

### N-2: §7 `upgrade`'s order of admission carries no build marker

- **Where:** spec L19321 to L19324.
- **Problem:** the new admission refusal is listed beside built ones
  with no "not yet built"; only §5c says so.
- **Fix:** after "§5c *Fingerprints on every card*" add "; not yet
  built".

### N-3: A negative assertion becomes vacuous under item (11)

- **Where:** spec L7663 to L7667 (item (11) Build impact).
- **Problem:** `jf6_items.rs` L3696 asserts `!e.contains("can be handed
  out")`. After (11) no text contains it, so the row passes whatever
  `address` prints.
- **Fix:** add "and the negative assertion at `jf6_items.rs` L3696
  re-pinned to the new prefix" to (11)'s tests.

### N-4: Two summaries of the withdrawn and listed items disagree

- **Where:** spec L7717 to L7723; FOLLOWUPS L1228.
- **Problem:** the entry's FOLLOWUPS summary lists items (4), (10),
  (11) to (15) for `mr-jf8-build-spec-items` but not (8), which the
  FOLLOWUPS entry carries. FOLLOWUPS says the withdrawn per-seat changes
  came from "reviews r256 I-1 to r258", the entry "r256 I-1 to r259 I-1
  and I-2".
- **Fix:** add "(8)'s dropped clause" beside "item (10)'s refusal" at
  L7722; in FOLLOWUPS write "(reviews r256 I-1 to r259)".

### N-5: Item (9)'s *default* gives no reason

- **Where:** spec L7487 to L7491; §5c L12375 to L12378.
- **Problem:** "(*default*, as built, advice-lens fold I-1)" names the
  source but no reason, as r256 N-4 asked of item (5).
- **Fix:** add ": each seat's command is whole, so it can be run as
  printed, and one clause names every keyed seat once".

### N-6: The build entry's tier understates the refusal

- **Where:** FOLLOWUPS L1231 (`mr-jf8-build-spec-items` **Tier**).
- **Problem:** `v0.1-nice-to-have` covers (10), the refusal that ends the
  sparse-TLV cards four reviews rated Important. `mr-journeys-rerun-
  fixlist-r8` tiers its Importants `v0.1-blocker`.
- **Fix:** "`v0.1-blocker` for (10) and the changes it keeps; the rest
  `v0.1-nice-to-have`".

### N-7: The "as built" text of `upgrade`'s "has no key" holds only with `--seeds`

- **Where:** spec L19200 to L19203.
- **Problem:** "as built, errata E52 R2-53, the text asks for 'seat
  @<i>'s xpub'". As built (`uprun.rs` L201 to L210) only the `--seeds`
  form asks for it; the other ends "`mr` never generates a seed" and
  names no KEY at all.
- **Fix:** "as built, errata E52 R2-53, the `--seeds` form asks for
  'seat @<i>'s xpub' and the other names no KEY".
