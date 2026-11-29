r4: 0C/1I/4M/2N

# Fold J slice J2 spec, review r4 (independent, adversarial; last spec round)

Reviewer: Opus, high effort. Read-only on `spec/fold-j2` at `539c3ab8`. Scope: `git diff a93c86aa..HEAD` of SPEC (status block, §5c/§7/§9 rewordings, §5e whole), TRACE section "Fold J, slice J2" (every `fj2_*` row, fixtures, *Rows J2 changes*) and the J2 FOLLOWUPS entries. `mr-cli` built at head (`mr 0.1.0-dev (539c3ab8)`); `create --help`, `child --help`, `verify --help` and the clap definitions in `crates/mr-cli/src/create.rs` read. J1 is unbuilt, so J1 flags (`--addendum-to`, `--supersedes`, `--replace`, `--card`, `--no-other-addenda`, `child --card`, `mr procedure`) are checked against §5d's text.

**Answer to the one question: almost.** Every J2-OPEN ruling is implemented as ruled, r3's I1 and I2 are closed as specified, and I found no path to a wrong card, a wrong seat binding or a wrong address. One design Important remains: AT21 has no 8-shapes cell. On a root set whose chain already holds 8 shapes, AT21 (2) prints a room successor whose `<file>`, filled as the line says, has 9 shapes and is refused (I1). Under the last-round rule this freezes the spec; I1's fix text is below, ready to paste as a plan must-decide.

**Fold accounting.** From the r3 fold `4b4cd032` (Opus high): none. From the R3 Q1 fold `d0a6d47f` (Opus high): M1 and N1. From the author draft `ca57cac9` (Opus high): I1, M2, M3 and N2. From `e278e217`, `e86d6771`, `3d90cf06` and `92025f32`: none.

**r3 closure (checked at head).**
- r3 I1 is closed by option D. Item 9 (SPEC:21837-21871), AT21's clause (SPEC:22131-22136) and AT18 line 4 in both forms (SPEC:22383-22397) carry the same clause word for word.
- The three two-run rows (`fj2_at21_no_live_root_seat`, `fj2_at21_hot_parent_root_made`, `fj2_at18_hot_line`) pin the first refusal as stderr's last line, then the run-again.
- I checked that line's shape against today's `hot_cold_guard_card` text, which the fold report also measured. On each fixture the cause is real: J1_TEMPLATE's `pk(@0)` sits beside an added `multi(2,@0,…)`.
- r3 I2 is closed. The deferral now requires `--replace @<p>` to be a seed replacement (SPEC:22090-22096), which matches §5d's *The parent's fate*.
- `fj2_at80_kept_parent_not_deferred` walks correctly:
  - RHK is valid root mode: a `--seeds` ordinary C as the hot parent, T16 satisfied, no quorum, so no hot/cold check.
  - On the successor, AT87c and AT26b pass at step 6, the kept-seat refusal passes at step 8, and AT22 does not fire (@0 is seed-replaced, and @2's parent C is not root-made).
  - At step 9, AT80's parent-kept form is the first stderr line. Root mode's banner is stdout, so "stderr exactly" holds.
  - The run-again with `--seeds` C reaches exit 0 at rounds 1, 0, 1.
- r3 I3 is in `mr-fold-j2-build` (r3 I3). It is not re-reported.

---

## Important

### I1 [design] [pre-existing ca57cac9, Opus high]: AT21 has no 8-shapes form, so on a root set with a full chain, option (2)'s printed command fails as printed

**Where:**
- §5e *AT21*, the `<file>` clause (SPEC:22127-22136: "<file> holding every shape of this set's chain (the predecessor's and each addendum's, in card seats) with the new person's seat added as seat @<s>, …; a room successor takes every shape from <file>, and one left out is dropped").
- The *Letters* bullet's `<file>` variants (SPEC:22176-22183).
- Step 7 (SPEC:22575-22577: AT21 runs before no room, AT18).
- Compare AT18 line 4's 8-shapes form (SPEC:22388-22397), which J2 wrote for the same chain when no root is given.

**Failure:**
- A root set (first card made with `--root -`) whose live chain holds 8 shapes, or 7 shapes where the addendum adds 2. The user adds a person with `mr create --addendum-to … --root - --root-letters …`, the mistake AT21 exists to catch.
- AT21 fires at step 7, before AT18, so AT18's 8-shapes remedy never prints. Option (2) tells the user to fill `<file>` with "every shape of this set's chain … with the new person's seat added", which is 9 or more blocks.
- The printed successor command, so filled, is refused at step 7: exit 1, "mr: `--shapes`: a card has at most 8 shapes; the file holds 9". This was measured at head (`crates/mr-cli/src/create/shapes.rs:92-94`, `MAX_SHAPES = 8`); §5d chain-wide check 1 gives the same limit.
- The consent-flag clause does not announce this refusal, since it names no flag. Nothing is made, so the failure is closed. But the command fails as printed, and the run-what-you-print rule keeps it at I.
- The same chain without `--root` gets AT18's 8-shapes form, so the gap exists only on root sets. No row covers it. Sonnet must decide whether AT21 borrows AT18's 8-shapes wording, and how it composes with the *Letters* variants.

**Fix text** (paste as the plan must-decide):
- In §5e *AT21*, after the bullet **Letters short** (SPEC:22188-22193), add: "- **Eight shapes.** When this set's chain holds 8 shapes, or its shapes and the shapes this addendum was to add number more than 8 (AT18's 8-shapes case, *No room*), the <file> clause reads ", <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add, with the new person's seat added as seat @<s>, filled by the new root's child at <L+>; a room successor takes every shape from <file>, and one left out is dropped" and then the consent-flag clause, unchanged. Its added-seat words vary as *Letters* gives them ("filled by an ordinary seed at <L+>"; "with the new people's seats added as seats <list>, each filled as part 4a gives it"; left out with no added seat). <map>, <R>, part 4 and part 4a are unchanged."
- Add the TRACE row `fj2_at21_eight_shapes` (§5e *AT21*, Eight shapes):
  - **RB8**: RB's command with `--shapes RB8.shapes`. Its eight blocks are block 0, RB's block, and block k (1 … 7), `template wsh(or_d(multi(2,@0,@1,@2),and_v(v:pk(@1),older(<52560+k>))))`, each `slots none`. The fixture asserts exit 0; if it does not, stop and ask.
  - **RB8A**: RBA with `--addendum-to RB8`. Expected: exit 1, AT21 as `fj2_at21_text`, with RB8's strings for RB's, and its `<file>` clause exactly ", <file> holding at most 8 shapes, in card seats: the shapes of this set's chain you keep (the predecessor's and each addendum's) and the shapes this addendum was to add, with the new person's seat added as seat @3, filled by the new root's child at F; a room successor takes every shape from <file>, and one left out is dropped (… also takes every consent flag, …, and run the command again)". Nothing is read from stdin.
  - (Run what you print) the same command, with `<file>` set to RB8's blocks 0 … 6 then RBA's block, filled as in `fj2_at21_option2_runs`, stdin FX4: exit 0. AT9 prints RB8's shape 7 in its dropped form.
- Add Build impact (2): "AT21's 8-shapes form (r4 I1)".

---

## Minor (one line each)

- **M1 [design] [fold d0a6d47f, Opus high]:** item 9 enumerates twelve consent flags (SPEC:21840-21843), but the printed clause tells the user to copy every flag "as its kit notes list them".
  - The kit notes' "the consent flags (…)" also lists `--accept-tip`, `--accept-stub-mismatch` and `--accept-typed-letter @j` (`kits.rs` `REMINT_CONSENT_FLAGS`, 17 entries; `create.rs:4353-4388`). `kits.rs:3851-3857` lists `--accept-typed-letter @j` even for a run not given it.
  - Copied into a successor, these turn its stub refusal and tip refusal into warnings. Item 9's "never refused, changes no byte" was machine-checked for the twelve only.
  - The tool fails closed (a wrong plate still meets AT89, and `--accept-tip` prints its line), and no printed command fails.
  - Conditions: a card of the set made with one of the three flags, and a wrong plate or a mistyped tip on the successor.
- **M2 [row-text] [pre-existing ca57cac9, Opus high]:** `fj2_at18_hot_line`'s run fill gives "`--keys @0=B0r1 @1=D1r1 @3=G3r0 --word1 @3=G1`", but the printed command already holds `--keys @3=KEY --word1 @3=WORD1` (part 4a).
  - Applied literally (fill KEY and WORD1, then add the fill), @3's key and word 1 are given twice. The intent, that the `@3` items are KEY's and WORD1's fill, needs inference.
  - A wrong reading fails the test (Sonnet stops); no card is wrong. This is r3 M9's class, re-touched by `d0a6d47f`.
- **M3 [design] [pre-existing ca57cac9, Opus high]:** AT21 option (1)'s "…" carries the run's `--seat-map` unchanged, while the user is told to choose "an ordinary seed at a free letter (<free letters>)".
  - If the user picks a free letter other than the one the run's `--seat-map` (or `--role`) gave the new seat, the `--seat-map`/`--word1` disagreement (§7 `create`) refuses the run.
  - It fails closed, and the refusal names the letters. Conditions: `--seat-map` typed on the refused addendum, and a different free letter chosen.
- **M4 [design] [pre-existing ca57cac9, Opus high]:** in a `--supersedes --root -` run without `--hot-child`, or in AT83, the new seed at `@<p>` may be the new root's child. Yet AT80 at step 9 and AT83 print H-S's §5d source line ("with seed <P'> in `--seeds`, or … `--hot-parent-fp FP`"), not the new-root line, since the root is read only at step 10.
  - Followed, both pass: a root child's words in `--seeds` pass the mask checks. But the user is sent to `mr child` for words `create` would derive.
  - Fails closed, with no wrong card. Conditions: a hand-typed new-root successor with a root-made hot parent, and `--hot-child` or `--replace @<h>` left out.

## Nits

- **N1 [fold d0a6d47f]:** item 9's "A card of this set is each card of this set's chain and each card the refused run was given" literally includes `--sibling` and `--bundle-card` cards of other sets. The printed clause rightly says "a card of this set". Write "each card of this set's chain the refused run was given, retired cards included".
- **N2 [pre-existing ca57cac9]:** AT18's "When the cards given do not name one live base card, line 4 prints AT12's not-linked text or AT7 in place of the command" (SPEC:22403-22405) is unreachable: step 3 refuses such an addendum run before step 7. It does not say what happens to "Then run " and the `<file>` clause.

## Deferred minors in touched text (re-graded)

The folds since r3 touched the following:
- the status block, Build impact (2), (3) and (8), and §5e's opening;
- item 9, AT21's line and its *hot source line* and *Option (2)'s "…"* bullets, AT18 line 4 (both forms) and AT18's "…" sentence;
- *H-S's new-root source line*;
- TRACE's header and the rows `fj2_flag_root_letters_values`, `fj2_at21_text`, `_option2_runs`, `_cosigner_seat_ordinary`, `_no_live_root_seat`, `_hot_parent_root_made`, `fj2_at80_kept_parent_not_deferred` (new), and `fj2_at18_slots_text`, `_slots_runs`, `_eight_shapes`, `_hot_line`.

Re-graded:
- **r2 ungraded consent-flag concern:** closed by item 9.
- **r3 M9** (role fills in the hot rows): stays Minor. The first-run pin is the card-wide hot/cold line, which no role choice changes, and a T6-failing role set fails the test closed. The double-`@3` reading is M2 above.
- **r2 M4** (no row for AT21's H-R form or *Letters short*): stays Minor. The clause adds no ambiguity to either form.
- **r3 M5** (AT22 vs AT83 for `@<h>`): stays Minor. The I2 text is about AT80, not AT83.
- **r3 M2, M3, M10 and M11; r1 M8; and F2:** their text is unchanged; they stay Minor.

None is now C or I.

## Mandatory checks

### 1. Create-input table (head clap plus J1/J2-declared flags)

| Printed command (where) | Flags printed or in "…" | Required inputs met? | Flags absent at head | Conflicts and early usage checks | Result |
|---|---|---|---|---|---|
| AT21 (1): `mr create --addendum-to <card strings> <chain flags> [--network] [--root-letters] …` | `--addendum-to`, `--card`, `--no-other-addenda`, `--network`, `--root-letters`; "…" = `--shapes`, `--keys`, `--word1`, `--seat-map`, `--role`, the tip, the sibling answer | `--shapes` (J1) is in "…"; tip and sibling answer are in "…" | `--addendum-to`, `--card`, `--no-other-addenda` (J1); `--root-letters` (J2 Build impact (1)) | No `--root`, so no T25/T16; `--root-letters` with `--addendum-to` is allowed | Runs (`fj2_at21_option1_runs`); M3 for a changed letter |
| AT21 (2) and AT18 line 4: `mr create --supersedes … [--network] [--root-letters] [--room 16] [--root - --root-first-card --seat-map <map>] [--replace @i --keys @i=KEY --word1 @i=WORD1]… [--keys @s=KEY --word1 @s=WORD1]… [hot clause] --shapes <file> …` | as listed; `--keys` and `--word1` repeated (clap `Vec`: repeats append; checked at head) | T25 met by part 3; T16 met by `--seat-map`; `--root-letters` met by part 1b (option (2) prints only with it); a room successor's `--shapes` met by part 6 | `--supersedes`, `--replace` (J1); `--root-first-card` (J2 (1)) | `--root-first-card` requires `--root` (both printed); `--hot` is never printed; `--hot-child` alone has no `requires`; `--first-hot-child` has none | Runs (`fj2_at21_option2_runs`, the three two-run rows, `fj2_at18_*`), except I1 (more than 8 shapes) |
| AT22 empty form: "Leave out `--root -` and `--root-first-card`" | – | – | – | Avoids clap's `--root-first-card`-without-`--root` conflict | Runs (`fj2_at22_privacy_replacement_runs`) |
| AT23 (T25) fragment: `--supersedes --root - --root-first-card --replace …` | fragment | Lacks `--root-letters` (r1 M4, deferred) | J1, J2 | – | Not a whole command |
| AT26b, AT87c | no command; "give … with `--card`" | – | `--card` (J1) | – | `fj2_root_letters_no_seat` runs both remedies |
| AT28: `mr child --check --network <net> <new card strings> <chain cards>` | `--check`, `--network`, positional card, `--card` | `--check` needs a card (given) | `child --card` (J1) | none | Runs (`fj2_t21_*`, `fj2_child_at27_*`) |
| AT29: `mr child --network <net> --letters <L>` | all exist at head (`--letters` takes A … P) | yes | – | none | Runs (`fj2_t21_at29_runs`) |
| Rehearsal: `mr child --check --network <net> MR1_CARD` | at head | yes | – | none | Runs (`fj2_t21_rehearsal_line_successor`) |
| Heir check: `mr verify MR1_CARD --network <net> --set-id <id> --seeds "…" --keys "…" <chain cards>` | `--set-id`, `--seeds`, `--keys` at head; `--card` (J1) | yes | `verify --card` (J1) | none | Runs (`fj2_heir_check_*`); r1 M13 (one `--keys` value) deferred |
| AT80 parent-kept (I2 row): "give `--hot-child C:24`, with seed C in `--seeds` …" | `--hot-child`, `--seeds` | yes | – | none | Runs (exit 0) |
| AT20 and AT32 fragments: `mr create --addendum-to`, `mr procedure …` | – | – | J1 | – | Point to pages; pages run |
| Page "Adding a person": `mr verify MR1_CARD --network NET --digest DIGEST` | at head | yes | – | none | Runs |
| Page "Replacing a seat": `--keys @I=KEY`, `--word1 @I=WORD1`, `--replace @I` | fragments | – | `--replace` (J1) | – | Dry run pinned |
| Page "A new set": `mr create --network NET --shapes FILE --seat-map MAP --round @J=R --keys @J=KEY --role … --sibling OLD_CARD --height H --time T` | all at head (`--round` takes `r\|@j=r`) | Sibling answer met by `--sibling`; the tip is given | – | `--shapes` conflicts only with template and table flags (none printed) | Runs; X holds K at @0 round 0, so the K0r0 collision row is sound |
| Texts J2 amends: `create … --root - --root-first-card --keys …` | J2 | yes | `--root-first-card` | – | `fj2_proc_first_sitting_text` runs it |

Placeholders (`KEY`, `WORD1`, `FP`, `<fp>`, `<file>`, `MR1_CARD`, `NET`, `MAP`, `@I`, `@J`, `…`) are user fills, and none breaks a parse. Printed commands that fail: I1 only.

### 2. Case table (J2 rules; decided unless noted)

- **AT21 trigger:**
  - Addendum with `--root -`, with or without `--root-first-card` or `--seat-map`: AT21 at step 7, no prompt.
  - No fresh letter: AT17.
  - Without `--root-letters`: the *Without* form.
  - <seats> empty; no seat for a new root; added co-signer; several added seats; H-S (`@<h>` in <seats>); H-R (`@<h>` not in <seats>); letters short.
  - **Chain plus added shapes over 8: undecided, I1.**
  - No added seat: r3 M3, deferred.
- **AT22:** kept root-made seat, privacy, mixed privacy and seed, co-signer seed replacement, added seats only, empty form. The `@<h>` clause is r3 M5.
- **T25:** first card; `--supersedes`; `--addendum-to` (AT21 instead); without `--root` (clap); several roots.
- **`--root-letters`:** values, case and repeats; without a later card (clap); required with `--supersedes --root -` (usage, after T25); AT87c (live, retired, sibling-only, absent); AT26b.
- **T10:** each input kind and its order; the run's own inputs are never compared, with the routes that catch them.
- **`--seat-map` on a later card:** kept item; replaced item; added item; `hot` on an addendum (usage); `hot` at `@<h>` on a successor. r3 M10 and M11 are deferred.
- **New-root form:** parts 1b, 3 and 4a; H-S new-root.
  - AT80: deferred when `@<p>` is seed-replaced and <P'> is the `--seat-map` letter.
  - Step 9's parent-kept form when `@<p>` is kept or privacy-replaced (row).
  - <P'> differing from the map letter gives AT82 first (§5d order).
  - Without `--hot-child`, step 9's §5d form (M4).
- **AT28, the rehearsal line and AT29:** addendum; successor; privacy only; two roots; unused plate; new root (none); only `@<h>` kept (no row: build line (10) r1-open `@<h>`).
- **AT27:** successor; addendum; first card.
- **AT18:** slots; 8 shapes; hot line; part 1b; consent clause.
- **Item 9 sources:**
  - Flags the run was given: in hand.
  - Flags a card was made with: the creator's kit notes. A J1 later-card kit may lack the re-mint note; the clause's run-again covers that.
  - Flags the successor's refusal names: in hand at run time.
  - Kit notes list flags outside the twelve: M1.
- **Heir check:** added seat, seed replacement, privacy, room successor, new root. AT32; the three pages.

### 3. Advice lens (followed literally)

- **The consent-flag clause** (AT21 (2), AT18 line 4):
  - The user copies the run's flags and each card's listed flags, then runs.
  - The successor passes, or refuses at step 10 with the guardrail's own line naming its flag (for a `--root -` run, after the root prompt). The user adds the flag and runs again.
  - The clause adds no `--replace`, `--keys`, `--word1` or `--seat-map`, so it cannot give a wrong seat binding. Extra flags are warned. M1 covers the three non-twelve flags.
  - Not announced: the 8-shape limit (I1); combined-card capacity (design concern below).
- **AT80 parent-kept** (the I2 row): adding `--seeds` C passes (exit 0).
- **AT21 (1):**
  - Passes on RBA.
  - Fails closed when the free letter differs from the run's typed `--seat-map` (M3).
  - On a no-room chain it meets AT18, which has its own remedy.
- **AT22 empty form:** passes. Its non-empty remedy is r3 M4, deferred.
- **AT87c, AT26b, AT28, AT29 and the rehearsal line:** pass as pinned.
- **AT17, AT20, AT32 and the pages:** lead to runs the spec decides.

No literal path gives a wrong card, a wrong seat binding or a wrong address.

### 4. Run what you print

- **Runs with a fixture and an exit code:**
  - `fj2_at21_option1_runs`, `_option2_runs`, `_cosigner_seat_ordinary`;
  - `_no_live_root_seat` and `_hot_parent_root_made`, both with the run-again;
  - `fj2_at80_new_root_lacks_hot_parent`, `fj2_at80_kept_parent_not_deferred` (new, with AT80's advice run);
  - `fj2_at22_privacy_replacement_runs`, `fj2_newroot_carry_over_runs`;
  - `fj2_t21_*`, `fj2_child_at27_*`;
  - `fj2_at18_slots_runs`, `_eight_shapes`, `_hot_line` (with the run-again);
  - `fj2_heir_check_*`, `fj2_proc_page_*`, `fj2_proc_first_sitting_text`.
- **Text only:** `fj2_at21_text`, `_without_root_letters`, `_no_seat_for_new_root`; `fj2_at22_kept_root_seat`, `_new_root_added_seats_only`, `_privacy_beside_seed`, `_cosigner_seed_replacement`; `fj2_t25_*`, `fj2_at24_help_text`, `fj2_at26_report_line`; `fj2_root_letters_printed_back`, `fj2_kit_later_card_line_and_at31`; `fj2_at17_text`, `fj2_at32_last_line`, `fj2_child_at20_text`.
- **Not run by any row:** AT21's H-R form and *Letters short* (r2 M4), and AT21 on an 8-shape chain (I1's row).

### 5. Deferred minors in touched text

See above. None is now C or I.

### 6. External facts

- **BIP-39:** 2048 English words in 16 blocks of 128, so a letter is word 1's block, and the pages' "about U times in 16" holds.
- **BIP-32 and SLIP-44:** testnet coin type 1'. The rows' paths `m/270028'/1'/(32·r + i)'` agree: 32', 33' and 34' at round 1; 3' at round 0.
- **The new-set page's carry rule:** a round above every old round keeps 32·R + J above 32·r + i for J, i < 32.
- **Core RPC:** `blocks` and `mediantime` are `getblockchaininfo` fields.
- **J2's folds since r3** add no BIP-85 or BIP-388 fact.

## Design concern (ungraded)

- A room successor that AT18 or AT21 composes puts the whole chain on one card. The chunked capacity (2,880 bytes) or S_total ≤ 256 (with `--room 16`) can then refuse it with a refusal that names no flag, which the clause does not announce. The print-time dry run filed for J3 (`mr-fold-j3-successor-consent-flags`) could cover these too.

C / I / M / N: 0 / 1 / 4 / 2
