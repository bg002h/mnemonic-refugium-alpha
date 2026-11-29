r1 s4: 0C/0I/2M/3N

# Whole-diff review, fold J slice J2 build, r1, slice s4

Slice: step K (feba8a85): `crates/mr-cli/src/child.rs`, `crates/mr-cli/src/create.rs` and
`create/chainrun.rs` as K changes them, `crates/mr-codec/src/kits.rs` (rehearsal line field),
`tests/m12_fold_e45.rs`; rows T21/AT28, AT27, AT20, the successor's rehearsal line, the heir
plate check on a later card, AT32. Plus toolkit PR #109 (fc420d11..b9693fab,
`docs/manual/src/40-cli-reference/45-mr.md`).
Reviewer: Opus, high. Scratch: `target/review-s4/` (build worktree), mutations in a detached
worktree `review-j2-s4` at e3cfae17, now removed.

## Verdict

No Critical, no Important. Step K implements spec §5e *The move check T21 on a later card*,
*The successor's root rehearsal line*, *`mr child --check` on a successor* (AT27), *`mr child
--letters` outside the mask* (AT20), *The heir plate check on a later card* and AT32 as written.
Every printed command shape I ran works as printed. The rows can fail: 8 of 9 mutations were
killed. The manual's printed texts match the binary, with two Minor defects.

## 1. Create-input table (printed commands, run against `target/debug/mr`)

| Printed by | Command shape | Flags vs clap | Run (fixture, stdin) | Result |
|---|---|---|---|---|
| AT28, addendum | `mr child --check --network <net> <new> --card <parent>` | ok (`--check`, `--network`, positional, `--card` repeatable) | RA, FX1 | exit 0, B and D matched (D at an unused parent seat takes RN's fp) |
| AT28, successor (carry-over) | same + `--card <pred>` | ok | RS, FX1 | exit 0, B matched, "letter D: replaced on this card" |
| AT28, addendum of a successor | `… --card <RS> --card <RN>` | ok | RSA, FX1 | exit 0 |
| AT28, room successor / privacy-only | same | ok | RRm, RSp, FX1 | exit 0, B and D matched |
| AT28, two roots | same | ok | RJS: FX3 and FX4 | each exit 0 |
| AT28, root plate not named | same | ok | RJS2: FX3 exit 0; FX4 exit 1 (E, F replaced): confirms why root 2 is left out |
| AT28, my own case: carry-over over RN + addendum RA (`--card RA`) | `… --card <RN> --card <RA>` | ok | built with `--hot-cold-seed`, FX1 | exit 0 |
| Rehearsal line | `mr child --check --network <net> MR1_CARD` | ok | RS (FX1), RJS2 (FX3) | each exit 0 |
| AT29 | `mr child --network <net> --letters <L>` | ok | RRm's AT29 (D), FX1 | exit 0 (row `fj2_t21_at29_runs`, which also feeds the key back into `create`) |
| AT20 | (no command; points to `mr create --addendum-to`) | n/a | `--letters C`, FX1 | exit 2, before the passphrase prompt (0 prompt lines) |
| Heir check (later card) | `mr verify MR1_CARD --network --set-id --seeds "…" --keys "…" "…" --card …` | ok (multi-value `--keys` ends at `--card`) | run by rows `fj2_heir_check_{successor,addendum,room_successor_added_seat,new_root_successor,two_seats}` (gate green; mutations below show they bite) | exit 0 |
| AT32 | `mr procedure adding-a-person-addendum` | ok | run | exit 0, page = manual |

## 2. Case tables

**AT28 trigger** (spec: "given `--root-letters` and the new card keeps a root-made seat other than `@<h>`"):
- no `--root-letters`: no line (`t21_letters` returns early).
- addendum: kept = every root-made seat on the card; RA prints "any of letters B and D".
- carry-over: seed-replaced root seat left out (RS: "letter B"); privacy replacement kept (RSp: B and D).
- room successor: RRm prints B and D. Dropping the only root seat but `@<h>` (RHBR): no line.
- new-root successor: no line (AT22 means it keeps no root seat; RBR).
- an unused root seat below the top seat: `create` refuses it first ("seat @0 is in no shape of this successor …"; I ran a room successor of RN with shapes `wsh(pk(@1))`). So AT28 never names a seat with no fingerprint.

`<kept root letters>` is every `--root-letters` letter found among the new card's seat letters (`kept_root_letters`), as the spec defines it. AT28 prints right before "1. Engrave this …" (create.rs:4685-4693). `<chain cards>` comes from `ch.cards`, the same source AT4 uses.

**AT27** (child.rs): `later_card = header.link.is_some()`, which is true for an addendum and for a successor (header.rs:447-449, "`None` on a first card"). A letter on no seat prints AT27 and is neither failed nor checked. When every letter is replaced, the exit is 1 with no `mr:` line (RBR, FX5). T17 on a first card is unchanged (`fi_mr_child_t17_letter_on_no_seat`).

**AT20**: exit 2, after the root is read and before the passphrase prompt. `<list>` is the mask, ascending.

**Heir check on a later card** (`heir_check_lines`), as the spec decides:
- addendum: its new seats (`run.changed`).
- room successor: added seats (no live letter) plus seed replacements.
- carry-over: seed replacements only.
- `@<h>` and privacy replacements: never.
- a new-root successor's heir seats with printed words: left out, since the day-0 line with `<chain cards>` stands in.

One line per heir. Printed after AT14 (successor) or after the order of an addition (addendum).

**Rehearsal line**: printed for `--supersedes` without `--root -`, with AT28's letters, as the last note of each `creator` kit. Not printed on an addendum or on a new-root successor (RBR prints today's first-card line instead).

**AT32**: the last `r.line` before `run_numbered`'s only `Ok` (create.rs:4994-5001), addendum only. J1's S has none.

Refusal order: chain checks (with `--card`) come before the root prompt, then AT20, then the passphrase prompt. That matches §5d and AT20's "before any passphrase prompt".

## 3. Advice lens

- AT28: followed literally on every fixture above, each named plate passes. The one plate it must not name (RJS2, root 2) fails as the spec predicts, and AT28 leaves it out.
- Rehearsal line: followed literally on RS and RJS2, exit 0. Its "a letter this card replaced prints …" matches AT27's output.
- AT20: its way out (an ordinary seed plus `--addendum-to`) agrees with the "Adding a person" page.
- AT29: followed literally (row-run), the words' key equals FX1.D1r1.

None of these can give a wrong card, a wrong seat binding or an unrunnable command.

## 4. False-PASS hunt (mutations in my own worktree, each reverted)

| # | Mutation | Rows run | Result |
|---|---|---|---|
| m1 | child.rs `later_card = true` | `fi_mr_child_t17*`, `fj2_child_*` | killed (`fi_mr_child_t17_letter_on_no_seat`) |
| m2 | child.rs ignore `chain_fps` | `fj2_t21_at28_addendum_runs`, `fj2_child_at27_addendum` | killed (both) |
| m4 | heir check: drop room-added seats | `fj2_heir_check_*` | killed (`…room_successor_added_seat`) |
| m5 | heir check: drop the `words_printed` skip | `fj2_heir_check_new_root_successor` | killed |
| m6 | `seed_replaced`: count every `--replace` seat | `fj2_heir_check_*`, `fj2_t21_*` | killed (`fj2_heir_check_addendum`, `fj2_t21_at28_privacy_only`) |
| m9 | AT32 on every later card | `fj2_at32_last_line` | killed |
| m11 | rehearsal line in every kit | `fj2_t21_*` | killed |
| m12 | `later_card = false` | `fj2_child_*`, `fj2_t21_*` | killed |
| m13 | `kept.iter().all(== h)` changed to `kept.is_empty()` | `fj2_t21_hot_seat_only_kept` | **survived**, see N1 |

## 5. External facts

None new in this slice. The BIP-85 child index and fingerprint checks are pre-existing `mr child` code.

## 6. Toolkit #109, word for word

- All 20 `mr procedure <name>` pages: the binary's output is byte-equal to the manual's blocks, the three new pages included. The `mr procedure` list matches too.
- `create --help` against the manual's flag table: only `--root-letters` differs (M1). The other mismatches are just markdown-escaped `|`.
- Every text block under "Later cards and roots (fold J, slice J2)" and the changed "Root-mode texts" lines: I checked them against the code's literals and the rows' TRACE literals. AT28 and the rehearsal line were also checked against dumped stdout. All match, apart from the placeholder forms and M2.
- Prose claims I measured:
  - T25: exit 2, refused before any prompt.
  - AT21: exit 1, one `mr:` line, with or without `--root-first-card`.
  - `--supersedes --root -` without `--root-letters`: exit 2.
  - AT26b: on stdout (line 2).
  - AT21's composed command: `--root-letters` follows `--network`, then the new-root form, as the manual says.

## Minor

**M1 [build, toolkit]** In the manual's `create` flag table (45-mr.md:2741), `--root-letters` shows the value name `<letters>`. Clap prints `--root-letters <L,…>`, and every other row uses clap's value name. Fix: write `` `--root-letters <L,…>` ``. Doc-flag-lint does not check value names.

**M2 [build, toolkit]** In the later-card line (45-mr.md:5988, a blockquote of a printed text), the placeholder is written `` `--root-letters \<list\>` `` inside a code span. Backslash escapes do not apply inside a code span, so the page shows `\<list\>` with the backslashes, which `mr` does not print. Fix: `` `--root-letters <list>` `` (other code spans in the chapter, such as the restore line, use bare `<net>`).

## Nits

**N1 [build]** The guard `kept.iter().all(|&i| Some(i) == h)` in `t21_letters` (chainrun.rs) is untested in practice. m13 survives because RHBR's card has no `--root-letters` letter on any seat. Its hot seat is letter I, and the root made only B. So `kept_root_letters` is already empty and the non-empty check alone stops AT28. The row still pins the outcome (no AT28, no rehearsal line), and I found no input where the guard changes output. It is defensive code whose own row cannot fail on it.

**N2 [build, toolkit]** The manual's triggers for AT28 (45-mr.md:5548, "the card keeps a root-made seat") and for the rehearsal line (45-mr.md:5563) leave out "other than `@<h>`". The rehearsal one also leaves out "whose card keeps one". A reader may expect the line where none prints.

**N3 [build, toolkit]** Two pieces of manual prose do not match the build:
- 45-mr.md:1076 credits the kit notes' root-plate note with "which `create` asks you to confirm with `--root-first-card`; a later card takes no root but a new one …". The printed note (RN kit, line 80) says only "Never give it to `create` after this first card's sitting (a re-run at that sitting … is the same first card)".
- 45-mr.md:3571 keeps "Rotation, replacement and loss are fold J's." right after the new text on replacement. The root page now says "Loss and theft are a later version of `mr`'s."

Design line (ungraded): with a plate from another set whose mask letters are all absent from the card, AT27 prints "replaced on this card" for letters never on the chain. The exit is still 1 and the run fails closed, but the wording blames a replacement. This is as the spec rules.
