r2 s2: 0C/3I/3M/2N

# W-14 stage 2 spec, review r2, slice S2 (refuges and timelocks)

Reviewer: Opus xhigh, adversarial, read-only, on `spec/w14-stage2` at `8a433df8` (base `dd7cf5c7`). Brief:
coordinator `briefs/w14-stage2-spec-r2.md`. Slice: §11.2 items 5-9, their TRACE rows and WORDING_REVIEW lines.
Built tree: `/scratch/cache/w14-stage2-spec-target/debug/mr` (`mr 0.1.0-dev (b08d6c64-dirty)`, code = `dd7cf5c7`'s).
Scratch `/scratch/cache/w14s2-r2-s2/` was removed when done. No worktree was made.

**Fold accounting:** none of the 3 I comes from fold r1. M-1 and M-3 are [fold-r1] (`25145c4b`, Opus xhigh,
transcribing the architect's w14s2-r1 F1 and F12). M-2, N-1 and N-2 are [author].

## Important

### I-1 [author] The refuges block's "<m> of …" form misstates a path whose signing sets are not uniform
- **Where:** spec §5c *The refuges in the kit notes*, L16261-16265. The text gives three <who> forms: one seat "…
  alone"; every seat needed "… together"; "else "<m> of @<i> (<holders>), … and @<l> (<holders>)", <m> the fewest of
  its seats that sign it by §6's counting reading".
- **Failure:** §6 *Paths* makes a conjunction one path whose keys are the union of its parts. Take a template such as
  `wsh(and_v(v:pk(@0),multi(2,@1,@2,@3)))` ("the owner plus 2 of 3 co-signers"). It has one path over four seats,
  and the fewest seats that sign it is 3. The block then prints "spending path 1: 3 of @0 (alice), @1 (bob), @2
  (carol) and @3 (dave), any time". That says bob, carol and dave can spend without alice, which is false: @0 is in
  every signing set.
  - The line prints in every kit of such a card, on a run that succeeds, so the likelihood test does not apply.
  - A creator who reads it as redundancy for @0 plans on a backup that does not exist. That breaks the CLARITY RULE
    (RF L106-L107) the block exists to serve.
  - The same false "m of" form prints for `and_v(v:pk(@0),multi(1,@1,@2))` and for any `and` of two thresholds of
    different sizes.
  - No source rules these forms (MD10 covers the alone-spend cells only). No TRACE row reaches a non-uniform path.
- **Fix (spec L16263-16265):** replace "else "<m> of @<i> (<holders>), … and @<l> (<holders>)", <m> the fewest of its
  seats that sign it by §6's counting reading." with:
  "else, when every set of <m> of its seats signs it, "<m> of @<i> (<holders>), … and @<l> (<holders>)", <m> the
  fewest of its seats that sign it by §6's counting reading; else, when every set of <r> of the other seats signs it
  together with the seats every signing set holds (its **required** seats), "@<i> (<holders>)[ and @<j>
  (<holders>)] with <r> of @<k> (<holders>), … and @<l> (<holders>)", the required seats first, <r> the fewest
  others that sign it with them; else "@<i> (<holders>), … and @<l> (<holders>), at least <m> of them as its script
  requires (the alone-spend table below gives who signs it with whom)"."
  - Add WORDING_REVIEW lines for the two new forms.
  - Add a TRACE row `w14s2_refuges_block_required_seats` (Kind O). Fixture: X's command with the template
    `wsh(and_v(v:pk(@0),multi(2,@1,@2,@3)))`, `--seeds <A> <H> <I> <P>`, keys rec(A@…0') rec(H@…1') rec(I@…2')
    rec(P@…3'), the roles `alice=creator:A --role bob=cosigner:H --role carol=cosigner:I --role dave=cosigner:P`,
    and no `--heir-card`. Expected: exit 0, and every kit's block holds "  spending path 1: @0 (alice) with 2 of @1
    (bob), @2 (carol) and @3 (dave), any time" and no line holding "3 of @0".

### I-2 [author] TRACE `w14s2_iat_table`'s RA leg expects a row for seat @1, which RA's shape does not use
- **Where:** TRACE L7641: "RA's rows for @0 and @1 read "(grown from root 1 on an earlier card)" and gina's "G (own)"".
- **Failure:** RA is `fj2_common::ra(&rn)`, an addendum whose one shape is `wsh(multi(2,@0,@2))` (`ra_shapes()`,
  fj2_common/mod.rs:229-232). The @i table has "one row per seat its shape uses (card seats, ascending)" (spec L16282),
  so RA's table has rows for @0 (alice's B) and @2 (gina's G) only. Seat @1 (bob's D) is RN's, and RA's shape does not
  use it. The RED row expects a row the rule can never print. Sonnet either asserts a row that does not exist (the
  row stays red) or stops. This is the class the architect re-graded I in r1 ("a RED row whose … expected output fails
  on every run").
- **Fix (TRACE L7641):** replace "RA's rows for @0 and @1 read "(grown from root 1 on an earlier card)" and gina's "G
  (own)"" with: "RA's (its one shape `wsh(multi(2,@0,@2))`): "    alice | creator | B (grown from root 1 on an
  earlier card) | @0 | 1" and "    gina | cosigner | G (own) | @2 | 1", and no row for @1 (the shape does not use it)".

### I-3 [author] TRACE `w14s2_shapes_name_refusals`'s "taken" legs cannot pass as written
- **Where:** TRACE L7636: "QMS's file with block 0's name line replaced, one run each: … a 40-character name and
  "Bob's gift" are taken".
- **Failure:** two problems.
  - QMS is the fixture W-LOUD refuses. Block 1 uses only seat @1 (bob's H), and alice holds no seat of it.
    `w14s2_wloud_refused` pins exactly that: "QMS: exit 1 … override: --accept-creator-cannot-spend". So no run of
    QMS's command is "taken": with a valid name it still exits 1.
  - With block 0's name replaced by "Bob's gift", block 1's name `Bob's gift` repeats it. The run is refused at line 6,
    "refuge name "Bob's gift" is also block 0's" (spec L27653-27654).
  - Sonnet has to choose what "taken" asserts (exit 0, which fails; or "no name refusal", which is not what the row
    says), or it stops.
- **Fix (TRACE L7636):** replace "; a 40-character name and "Bob's gift" are taken" with: "; QMSF's command with
  block 0's name line `name` and 40 × "x": exit 0, every kit's block holds "refuge 0
  \"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\" (shape 0, id c34ab4d0): 2 spending paths"; QMSF as given (block 1's
  name `Bob's gift`, an apostrophe) exits 0 (row `w14s2_refuges_block_multi`)".

## Minor

- **M-1 [fold-r1] §4 P's suggestion-line rule speaks of the card, but the build reads shape 0 only.**
  - L12679-12684 say the line prints "on every run whose card carries a delta that differs from the suggestion …
    (as built, `off_suggestion`)".
  - `off_suggestion` (app/create.rs:3967-3972) reads shape 0's `axis` only. The later shapes' blocks
    (app/create.rs:4030-4036) print `delta_line` and `delta_duration`, never the suggestion.
  - So a `--shapes` card whose shape 0 is at 52,560 and whose shape 1 is at 26,280 prints no line, while the rule's
    words say it does. Sonnet must choose between the words and "as built".
  - It is an information line only: nothing refuses and no command fails. The one condition is a multi-shape card
    whose later shape is off the suggestion.
  - Fix: "… on every run whose card's shape 0 carries a delta that differs from the suggestion (as built:
    `off_suggestion` reads shape 0's deltas; a later shape's block prints none) …".
- **M-2 [author] `w14s2_carry_over_no_names`'s successor command lacks a required input.**
  - It lists `--supersedes <QMSF> --replace @1`, the word 1, "its key", the roles and the flag.
  - QMSF has the default room 16, so `--no-other-addenda` is required. Measured on QMS's card (85a1f858a1609aec)
    without it: exit 2, "mr: `--supersedes` needs every addendum of card b52e3de99162f8a2 with `--card`, or
    `--no-other-addenda` when it has none".
  - The row also gives only bob's new key. `fj2_common::rs_args` gives the kept seat's key as well.
  - This is an omission, which Sonnet fills from the refusal and from `rs_args`. It is the class of S1 N-5 (deferred):
    the tool fails closed and names the flag.
  - Fix: add "with Q's network and tip, `--no-other-addenda`, `--no-other-cards-on-these-paths`, `--keys` K0 and the
    new seat's key at its computed round".
- **M-3 [fold-r1] The privacy note's remedy leaves a gift preset's second mark.**
  - F12's note ends "for no shared mark, write the same template with another deadline in place of the preset".
  - A gift template has two marked locks, `after(1260000)` and `after(1312560)`. Followed literally ("another
    deadline", singular), a holder who changes the recipient's keeps the executor's `after(1312560)`, which the note's
    own text names as a mark.
  - Nothing refuses and no command fails. The cost is the privacy the note promises (not secret material).
  - Fix: "… for no shared mark, write the same template with other lock values in place of the preset's (a gift
    preset: both)".

## Nits

- **N-1 [author]** `w14s2_gift_presets`' leg "a `--shapes` block `preset gift-solo` prints G16 with its block's number"
  names no file, block or roles. Fix: "QMSF's file with block 1's template replaced by `preset gift-solo` (roles
  `alice=creator:A --role bob=gift:H`): stderr holds once "warning: refuge 1 \"Bob's gift\" is a single-key gift with
  no executor path: if bob's seed is lost before the date, nobody can spend it"".
- **N-2 [author]** L27640-27642: "<text> is what follows `name` and its first space". The parser splits a key on any
  whitespace (`split_once(char::is_whitespace)`, shapes.rs:116), so `name<TAB>Family` gives either "Family" or a
  control-character refusal, and the spec does not say which. Both fail safe. Fix: "what follows `name` and its first
  whitespace character".

## Review r1's S2 Importants and the re-graded S2 M2-M6: each closed (followed through the case each named)

| r1 item | Fold r1 text | Closed? |
|---|---|---|
| I1 G16's <q> | spec L28145-28151; F8 L27662-27664 ("A name prints … (W-REGROW, W-LOUD, G16) only, and FIXED in the kit notes only"); W46; TRACE `w14s2_gift_presets`' `Dana's gift` leg | yes |
| I2 G16's <recipient> | L28150-28154 (the first role in `--role` order that lists the seat and is not the creator, else the creator); TRACE leg QSG with `alice=creator:A` | yes. Its advice side is S1 M-4, re-graded below |
| I3 privacy note and menu texts | L28221-28229 (one constant note); L28159-28167 (descriptions, order); TRACE `w14s2_preset_menu` | yes. The row's expected line equals today's refusal (measured) with the four names, the four entries and the new note substituted (checked by script: equal) |
| I4 needs-line reason | L16317-16326 | yes. RG2's two root clauses follow, with Q = {C, E} (j3b: B, C by FX3; E by FX4) |
| I5 suggestion line | §4 P L12679-12684; TRACE `w14s2_delta_default`; *Tests that change*' `m13a_create_suggest_delta_default` | yes (see M-1). `upgrade` goes through the same `run_numbered`, so "create and upgrade" holds |
| I6 the preset run's first line | TRACE `w14s2_gift_presets` "template preset gift, in the stored numbering: …" | yes, as built (the owner-heir run prints "template preset owner-heir, …") |
| M2 QMS's `--preset none` | TRACE L7537 "Q less `--preset none`" | yes. QMS's card without names: exit 0, 85a1f858a1609aec / b52e3de99162f8a2, ids c34ab4d0 and 5e0831ee (measured) |
| M3 line numbers | lines 6 and 7 | yes (block 1 starts at line 6 after the blank line 5) |
| M4 carry-over roles | `bob=gift:<L′>` | yes for the roles; the inputs it still lacks are M-2 |
| M5 block placement | "right before the first of AT72, AT52 and AT73 the kit prints" | yes (QOH's creator kit: the letter table, then AT72, then AT73) |
| M6 decode leg | the signet card's band 2043-06-05 … 2045-10-27 | yes (recomputed: 1,598,918,400 + 1,260,000 × 570 s and × 630 s) |

## Mandatory checks

### 1. Create-input table
S2 prints no new holder command: help lines, warnings, tables and dates only. The flags S2 adds are the file keys
`name` and `fixed` and the four preset names, with no new CLI flag (`--accept-creator-cannot-spend` is S1's). Fixture
commands of S2's rows, checked against `mr create --help`, `mr upgrade --help` and runs:

| Fixture / command | Result at `dd7cf5c7` code | Note |
|---|---|---|
| QOH with `--delta-blocks 52560` | exit 0, 991a8997f190336a / 14a7d95cd151ff3e; prints "the suggested delta is 65,536 …" | matches TRACE |
| QGF's template typed, `--delta-blocks 52560` (today's roles) | exit 0, 93948954d41b850e / 41b5a225627f2f92; two deadlines printed | matches |
| QMS's card, Q less `--preset none`, no name/fixed lines, `bob=cosigner:H` | exit 0, 85a1f858a1609aec / b52e3de99162f8a2 | matches. As QMS, refused by W-LOUD (I-3) |
| QT (typed `after(1900000000)`, `--delta-seconds 31536000`) | exit 0, 2122fba3374957bd / 7fe89ca120773666; "@1 from 2030-03-17" | matches |
| `create --template-preset nope` with Q, K0, K1 | exit 1, the six-entry menu | the new line is the exact substitution |
| `--shapes` block `preset owner-heir`, `slots none`, no `delta-blocks` | exit 0, takes the preset Δ ("from the preset") | so G16's `--shapes` leg gets 52,560 |
| `--shapes` block with a `name` line, today | exit 1, "`name` is not a block key: …" | the stage adds it |
| carry-over successor of QMS's card without `--no-other-addenda` | exit 2 | M-2 |
| `mr upgrade --help` | no `--shapes`; `--delta-blocks` "The height delta Δ in blocks" | as §7 `upgrade` and *Help lines* say |
| `mr units` on the gift templates | 2 units (`gift`), 1 unit (`gift-solo`, both forms) | §7's table and the `p` tag agree |

### 2. Case tables (decided unless cited)
- **Names (item 5):**
  - valid: taken.
  - empty, or `name` alone: the 0-character refusal.
  - 41 characters: refused.
  - a control character: refused.
  - a leading or trailing space: refused (the builder must stop `shapes.rs`' `trim` here: decided).
  - another block's name: refused at the later block.
  - `name` twice in a block: "given twice".
  - an addendum or room successor: taken. A carry-over successor or `upgrade` has no `--shapes`, so no name.
  - a tab after `name`: N-2.
- **FIXED (item 5):** alone prints the line. With a value: refused. Twice: refused. A carry-over successor: no line
  (MD8). stdout: none.
- **The refuges block (item 6):**
  - K = 1 or K ≥ 2.
  - named or not; fixed or not; G17 or not.
  - <who>: one seat; every seat; a uniform m-of; a non-uniform path: **wrong form (I-1)**.
  - holders: listed; the hot seat; "no role lists it".
  - <when>: a band; a time lock (QT); a relative lock (RN, "328 days"); combined; reached (not named); any time.
  - E: receivable, or none (epoch 0).
- **The @i table:** own; grown this run (RN); grown on an earlier card (RA); hot (HC); no role. RA's expected rows are
  wrong (I-2).
- **The alone-spend table:**
  - alone; with (the `--role` tie-break); never; signs nothing (dave).
  - two-role union (TS); the creator through roots (RG2).
  - no satisfying set: S2 M10, deferred.
- **Needs lines:** seeds held (TS); one root clause per root (RG2); a root-made letter the creator lists, which takes
  the root clause only (I4).
- **G17:**
  - fires on QOHG and QMSF refuge 0.
  - fires on RG2 refuges 1 and 2 (their lockless paths are in S(creator) and hold erin's H; no row pins these, and
    none contradicts them).
  - silent on QOH (no gift) and QGF (no lockless path).
- **Default Δ (item 7):**
  - a preset without the flag gives 52,560; a `--shapes` preset block gives it too (create.rs:2208, chainrun.rs:465).
  - with the flag: that value.
  - a typed template and `upgrade`: unchanged.
  - suggestion line: printed off the suggestion, absent at it; a later shape off the suggestion is M-1.
  - re-mint of a pre-stage-2 preset kit: its item names `--delta-blocks 65536` (r1 measured), so it makes the same card.
- **The band (item 8):**
  - H > tip: band. H ≤ tip: today's text (QOH's "@0 … at height 973,352 (≈ 2026-10-26)").
  - the time axis: today's text.
  - both edges past 9999: "estimated after the year 9999"; one edge past 9999: the mixed form.
  - decode: the anchor is the tip; regtest: no date.
  - Δ: heights band, times "≈ N.n", both.
  - Every value was recomputed: 1,000,000, 1,260,000, 1,312,560 and 2,812,952; m11's 2034-11-27 … 2035-05-26; the
    signet decode; 52,560 → 347 … 383; 16,384 → 108 … 119.
  - The 20 sites were re-read against every `height_date`, `height_when`, `axis_date` and `height_time_i128` caller:
    no new gap beyond S2 M1 (deferred).
- **The gift presets (item 9):**
  - the four names in menu order.
  - G16 at `--template-preset` (k = 0) or a block (k = the block, which is also the addendum's own shape number).
  - <recipient>: the gift role; the first non-creator role when the creator lists the seat too; the creator when no
    other role lists it.
  - the lag is 52,560 at any Δ (26,280 measured exit 0 by MD5).
  - no G16 for a typed template, a carry-over successor or `upgrade`.

### 3. Advice lens
- **G16:** see the re-grade of S1 M-4 below.
- **G17:** true wherever it fires, the bare-creator root case (RG2) included.
- **The FIXED line:** sits beside AT72's "move any late deposit to the live card" (a design line, r1's).
- **The privacy note:** M-3.
- **Kits made before this stage:** they keep their 9-minute single dates (§6 says so). Their re-mint items name their Δ.
  S2 adds no command to them.

### 4. Run what you print
- No S2 text prints a command, and every S2 row is classed "not printed" or pins text only. That is correct, and
  `w14s2-runs-owed` holds none of them.
- The fixture commands S2's rows run were checked in table 1. M-2 is the one that fails as written. I-2 and I-3 are
  rows whose expected output cannot occur.

### 5. Deferred minors in touched text (fold r1 touched F1, F7-F12 and WORDING_REVIEW)
- **S1 M-4** (G16 is false when W-REGROW applies). F10 rewrote G16, so I re-graded it. It stays **Minor**, though its
  reach grew.
  - RG1 still prints "if dana's seed is lost before the date, nobody can spend it" while alice regrows B.
  - F10's I2 leg (QSG with `alice=creator:A`) now prints the same while alice's kit holds seed A.
  - Why Minor: it over-warns toward caution, prints no wrong card, binding or command, and is true when "the seed" is
    read as every copy and source of it.
  - Fix if taken up: "…, nobody can spend it" becomes "…, nobody can spend it but by a seed or root plate this run
    lists (the refuges block's alone-spend table)".
- **S2 M11** (WORDING_REVIEW gaps). F18 added W55-W60; the rest is still missing. Minor.
- **S2 M8 and M9:** F8 changed the sentence after them, not their text. M9 is secret-handling (never C or I).
- **S2 M10:** F7 changed the needs line, not the cell sentence. Unchanged.
- **create-advice M10:** closed by F10.
- **S1 M-2** (S(creator) on a new-root successor): its text is unchanged, so it is not re-graded (see the design line).

### 6. External protocol facts
- `after(1260000)` and `after(1312560)` are below LOCKTIME_THRESHOLD 500,000,000, so they are heights (BIP 65;
  tip.rs:66).
- `older(65535)` is BIP 68's 16-bit block maximum.
- A time `older()` is v · 512 s (BIP 68).
- `--time` is the median time past (BIP 113), the band's base.
- 31,536,000 s = 365.0 days.
- The gift templates' `or_i` has a signed side on both branches (non-malleable). Typed, they run exit 0 (QGF
  measured; QSG by r1).

## Design concern (ungraded)
S1 M-2's root (S(creator) names a later card's seats only through `--root-letters`) also reaches S2. On a new-root
successor (§5e "A new root at a successor"), the @i table prints a new-root seat as "(grown from root 1, index …)",
while the alone-spend table counts it out of S(creator) and prints the creator's row "never".
