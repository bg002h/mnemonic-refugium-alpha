### Step 9: GREEN K, the kit lines AT72, AT52 and AT73, the destination rule and §7a's rows (letter K)

#### Items

- **Build impact (9)** (FOLLOWUPS `mr-fold-j3-build` (9)): AT72, AT52 and
  AT73 appended to the kit notes of `create` and `upgrade` (one kit
  builder, `mr_codec::kits::build_kits`), after every line today's rules
  print, in that order, each when its condition holds (§5f *Kit notes*;
  r1 I-10); every golden kit-notes output they extend re-pinned by name
  (K6 to K17 and the 13 kit vectors; the TRACE note K20), each re-pin
  showing only those lines; the guard row
  `fj3_kit_outputs_gain_only_j3_lines` and its base capture (step 1.3).
- **Build impact (10)** (FOLLOWUPS `mr-fold-j3-build` (10)):
  `handout::destination_rule`'s (b) and (c) lines as §5f *The hot-device
  recipe per shape* gives them, its other four lines and `address
  --compromised`'s refusals unchanged; row `fj3_destination_rule_lines`
  (J3-OPEN-R1 Q5 option B); the rows pinning the destination rule
  re-pinned (`m11_member_compromised_dest_order_text` at RED, R703; the
  two `m11_golden` snapshots here, K18 and K19; `m14_regtest_hot_lost_step4`
  at RED, R710).
- **Build impact (12)**, its parts for this step (FOLLOWUPS
  `mr-fold-j3-build` (12)): every golden kit-notes output AT72, AT52 or
  AT73 extends (above), the rows pinning the destination rule (above),
  and the five rows whose quotes the rewritten §7a strands, each TRACE
  row's quote and Rule rewritten (E700 to E704) with its allowlist line
  dropped (E709 to E713), and its test rewritten where the new text
  changes what it runs (R709 `m14_regtest_hot_lost_step3_new_set`, R710
  `m14_regtest_hot_lost_step4`; the other three run what they ran).
- **Deferred minors** `mr-fold-j3-spec-r2-deferred-minors` M-3, M-6;
  `mr-fold-j3-spec-r3-deferred-minors` I-4 note;
  `mr-fold-j3-spec-r4-deferred-minors` M-3, M-4 (*Deferred minors*, below).

#### What exists (at `c54b294f`)

Each line resolved by `grep -n` on `git show c54b294f:<file>`.

- `crates/mr-codec/src/kits.rs`: `pub fn build_kits(` L1876, which refuses
  a run with no creator role first (`.ok_or(Error::NoCreator)?;` L1887;
  `check_roles` refuses two creators, "two creators, {} and {}: one role
  is the creator" L2299) and calls `kit_notes` once per role in `--role`
  order; `fn kit_notes(` L2733, whose last lines today are the block
  table (`notes.extend(seeds::block_table());` L3121) and, in a creator's
  kit on a J2 successor, the rehearsal line
  (`crate::chain_text::successor_rehearsal_line(` L3125), then `Ok(notes)`;
  `pub newer_card_notes: bool` L822 (the flag that prints AT53 and AT54;
  `KitCard::card_mode` returns `None` for every role but `heir`, so a
  creator's kit is never closed and prints AT53 exactly when the flag is
  set).
- `crates/mr-cli/src/create.rs`: `kc.newer_card_notes =` L4017 (`room > 0
  || link.is_some()`); `upgrade` builds its kits by the same path
  (`crates/mr-cli/src/upgrade.rs` L356, `crate::create::run_upgrade`).
- `crates/mr-codec/src/lost_text.rs`: step V's section ends with `pub const
  AT37_NONE` L174 (no step K section yet; steps O, G, S and H append theirs
  before K in plan order: K1 is an append and names nothing of theirs).
- `crates/mr-codec/src/handout.rs`: `pub fn destination_rule()` L850, its
  (b) line L860 ("  (b) a member of the new set, once it is in every kit,
  where such a path is open") and (c) line L861-863; printed by `member
  --for-spend --compromised` (`crates/mr-cli/src/member.rs` L709, `for l in
  handout::destination_rule()`).
- The guards that compare `create` output with a base: J1's
  `crates/mr-cli/tests/fj1_guard.rs` (`fn j1_line(` L517, the lines it
  lets differ; J2's AT26 clause at L536) and J2's
  `crates/mr-cli/tests/fj2_guard.rs` (the final `assert_eq!(` with `hl,
  bl,` L144).
- The golden kit-notes outputs: the 12 `create` stdout snapshots under
  `crates/mr-cli/tests/snapshots/` that hold a kit's notes
  (`fj3_common::K_GOLDEN_FILES`, R700), read by `gs_items`, `pe_items` and
  `m13a_fold_r5`; the 13 kit vectors of `mr vectors` under
  `crates/mr-codec/tests/vectors/` (`fj3_common::K_GOLDEN_VECTORS`), checked
  by `m1_cli::corpus_drift_gate` (L73) and `m10a_seeds::m10a_corpus_committed`
  (L1647) against `mr vectors`' output, and replayed by `m10a_kits`.

#### What to build

1. **The texts** (K1, appended to `lost_text.rs` under "// ---- step K:
   the kit lines AT72, AT52 and AT73 ----"): `pub const AT72` (§5f's AT72
   exactly); `pub fn at52(creator: &str, heirs: &[&str]) -> String`: the
   first sentence "If any plate or signer of yours is lost or stolen,
   tell <creator> the same day, even if you rarely sign." and, when
   `heirs` is not empty, " If you cannot reach <creator>, tell <heir>",
   <heir> the names joined as §5d joins a list with "or" in place of
   "and" ("bob", "bob or erin", "dave, bob or erin"), by the private `fn
   k_or_list`; `pub fn at73(creator: &str) -> String` (§5f's AT73 with
   <creator> filled twice).
2. **The kit notes** (K2, `kit_notes`'s end, after the rehearsal line and
   before `Ok(notes)`): with `c` the first role whose role is `creator`
   (there is always one: `build_kits` refused the run otherwise), in this
   order: AT72 when this kit's role is `creator` and
   `card.newer_card_notes`; AT52 (`at52(&c.name, heirs)`, `heirs` every
   `heir` role's name in `--role` order) when this kit's role is
   `cosigner`; AT73 (`at73(&c.name)`) in every kit, whatever its role and
   card mode (sealed and executor-mode heirs, helpers included).
3. **The destination rule** (K3): (b) and (c) replaced by §5f's two lines,
   each with its two-space indent; the first line, (a), the race line
   and the heir-only line unchanged.
4. **The guards taught J3's lines** (K4, K5): J1's `j1_line` returns
   `true` for a J3 kit line (`fj3_common::k_j3_kit_line`, R700: a line
   four spaces in whose text is AT72, starts with AT52's first words, or
   has AT73's form); J2's guard drops such lines from HEAD's stdout
   before its last comparison. Each guard then still pins everything it
   pinned; `fj3_kit_outputs_gain_only_j3_lines` pins where the lines
   stand.
5. **The golden files re-pinned** (each shows only J3's lines): K6 to K17
   insert AT72 and AT73 (every one of these runs is a first card with
   room 16 and a creator-only kit list) after the snapshot's one line
   "    P: useless … zoo"; K18 and K19 replace (b) and (c) in the two
   `m11_golden` insta snapshots; the 13 kit vectors are regenerated by
   `mr vectors` (the run block, below: `mr vectors` is the committed
   generator the corpus drift gate checks, and its output's SHA-256 is
   pinned there), each gaining AT73 in every kit and AT52 in each
   co-signer's kit (no AT72: no kit vector's card prints AT53).
6. **The TRACE note** (K20): "**FJ3 re-pins**", after "**FJ2 re-pins**",
   naming each re-pinned file and test with the J3 lines it gains.

#### Rows homed here

Kills: the one-line mutation of the code that the row fails on. Each
mutation marked † was run by this section's author on the GREEN tree
(*Machine checks*, item 6): the rows listed failed under it, every other
row the run filtered passed. M1 to M12 are listed there.

| Row | File | What makes it pass | Kills |
|---|---|---|---|
| `fj3_kit_at52_at73` | `fj3_kits.rs` | K2 (AT52 then AT73 after the block table in a co-signer's kit; AT73 alone in an heir's) | †M3 AT52 in every kit but the creator's; †M9 AT73 skipped in a closed kit; †M10 J3's lines before the block table |
| `fj3_kit_at72` | `fj3_kits.rs` | K2 (AT72 in N's creator kit, none on N0) | †M2 AT72 without its AT53 condition; †M10 |
| `fj3_kit_outputs_gain_only_j3_lines` | `fj3_kits.rs` | K2, K6 to K17 and the regenerated vectors (each golden output's text without J3's lines is the base's; every kit's J3 lines as its role and AT53 give them) | †M1, †M2, †M3, †M8, †M9, †M10 (every K2 mutation run; not M4 to M7, AT52's list, which it checks by AT52's first words only: the rows below kill those) |
| `fj3_destination_rule_lines` | `fj3_kits.rs` | K3 | †M11 (b)'s parenthetical reworded; †M12 (c) without "on a fresh seed made from nothing you hold"; the header's or (a)'s seed-theft words, or (b)'s erratum clause, reverted (J3-PLAN-OPEN Q9; each ran in the answers' fold: only this row fails) |
| `fj3_kit_at52_heir_list` | `fj3_kits.rs` | K1 (`k_or_list`), K2 (heirs in `--role` order) | †M4 "and" in place of "or"; †M5 every item joined by " or "; †M6 the heirs sorted; †M10 |
| `fj3_kit_at52_no_heir` | `fj3_kits.rs` | K1 (the second sentence left out when no heir) | †M7 the second sentence printed with no heir; †M10 |
| `fj3_kit_at52_creator_named` | `fj3_kits.rs` | K2 (`c` the `creator` role, not the first role) | †M8 `roles.first()` for the creator; †M3, †M9, †M10 |
| `fj3_kit_at72_upgrade` | `fj3_kits.rs` | K2 on `upgrade`'s kits (UK prints AT53, U does not) | †M2; †M3, †M9, †M10 |
| `fj3_kit_at72_later_card_room0` | `fj3_kits.rs` | K2 (AT72 on AT53's flag, not on the room line) | †M1 `card.room_line.is_some()` for `card.newer_card_notes`; †M10 |
| `fj3_kit_at73_every_kit` | `fj3_kits.rs` | K2 (AT73 in every kit; AT52 in the co-signer's only) | †M3, †M9; †M4, †M5, †M10 |
| `m13a_create_kitnote_placement_creator_lines` (re-pinned, R702) | `m13a_create_kits.rs` | K2 | †M3, †M9, †M10 |
| `m11_member_compromised_dest_order_text` (re-pinned, R703) | `m11_member.rs` | K3 | (b)'s old line kept (it finds (b) by its new opening; †M11, which keeps that opening, passes it) |
| `fj2_t21_at28_privacy_only`, `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`, `fj2_t21_unused_root_plate` (re-pinned, R704 to R707) | `fj2_t21.rs` | K2 (AT72 and AT73 after the rehearsal line) | †M10 (not M2 or M9: these creators' kits print AT53 and are never closed) |
| `m10a_kitnote_placement_order` (re-pinned, R708; codec) | `crates/mr-codec/tests/m10a_kits.rs` | K2 | †M2, †M3, †M10 |
| `m14_regtest_hot_lost_step3_new_set` (rewritten, R709; Core) | `m14_regtest.rs` | the successor (J1's `create --supersedes`): passes at RED too (it runs no J3 text) | — (§7a's step (3) on Core; no K code) |
| `m14_regtest_hot_lost_step4` (rewritten, R710; Core) | `m14_regtest.rs` | K3 | (b)'s line reworded (pins it literally) |

The golden re-pins of this step (K6 to K19, the vectors) and the two
guards' lessons (K4, K5) are not rows: each existing test they serve
passes at every step (before K their files and the code are both the
base's; at K both change). `m11_address_compromised_hot_off_row_refused`,
`m14_regtest_hot_lost_step1_race` and
`jf6_create_compromised_not_given_names_sibling` keep their tests (the
new §7a text changes what they quote, not what they run: E700, E701,
E704).

#### The edits of step 9 (letter K)

#### Edit K1: `crates/mr-codec/src/lost_text.rs` (append)

````rust

// ---- step K: the kit lines AT72, AT52 and AT73 ----

/// §5f *Kit notes*, AT72: in each kit whose role is `creator`, on a card
/// whose kit notes print AT53.
pub const AT72: &str = "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card";

/// §5f *Kit notes*, AT52: in each kit whose role is `cosigner`; `creator`
/// the first `creator` role's name, `heirs` each `heir` role's name in
/// `--role` order (none: the second sentence is left out).
pub fn at52(creator: &str, heirs: &[&str]) -> String {
    let first = format!(
        "If any plate or signer of yours is lost or stolen, tell {creator} the same day, even if you rarely sign."
    );
    match k_or_list(heirs) {
        None => first,
        Some(h) => format!("{first} If you cannot reach {creator}, tell {h}"),
    }
}

/// §5f *Kit notes*, AT73: in every kit; `creator` as in [`at52`].
pub fn at73(creator: &str) -> String {
    format!(
        "{creator}'s journal is kept with {creator}'s kit notes and a card copy. If something is lost or stolen, read its first page"
    )
}

/// §5f *Kit notes*, AT52's \<heir\>: the names joined as a list (§5d) with
/// "or" in place of "and" ("Bob or Carol", "Bob, Carol or Dan"); `None`
/// when there is none.
fn k_or_list(names: &[&str]) -> Option<String> {
    match names {
        [] => None,
        [one] => Some((*one).to_owned()),
        [init @ .., last] => Some(format!("{} or {last}", init.join(", "))),
    }
}
````

#### Edit K2: `crates/mr-codec/src/kits.rs` (replace)

````rust
            &card.successor_rehearsal,
        ));
    }
    Ok(notes)
}
````

````rust
            &card.successor_rehearsal,
        ));
    }
    // Spec §5f *Kit notes* (fold J, slice J3, Build impact (9)): after every
    // line above, in this order, each when its condition holds: AT72 in a
    // creator's kit on a card whose notes print AT53, AT52 in a co-signer's
    // kit, AT73 in every kit; <creator> the first `creator` role's name in
    // `--role` order (`check_roles` refuses a second).
    if let Some(c) = roles.iter().find(|x| x.role == Role::Creator) {
        if r.role == Role::Creator && card.newer_card_notes {
            notes.push(crate::lost_text::AT72.to_owned());
        }
        if r.role == Role::Cosigner {
            let heirs: Vec<&str> = roles
                .iter()
                .filter(|x| x.role == Role::Heir)
                .map(|x| x.name.as_str())
                .collect();
            notes.push(crate::lost_text::at52(&c.name, &heirs));
        }
        notes.push(crate::lost_text::at73(&c.name));
    }
    Ok(notes)
}
````

#### Edit K3: `crates/mr-codec/src/handout.rs` (replace)

````rust
        "destination (§7a): never a member of a compromised card; always a place where a path of \
         your own cold keys is open from the moment the funds arrive and no key of the lost \
         device can spend, in this order:"
            .into(),
        "  (a) a member of another card already in every kit on which no child that was ever on \
         the lost device, or on any device or cloud backup synced with it, fills any seat, and \
         such a path is open (take it with `mr address` on that card, every receive guardrail on)"
            .into(),
        "  (b) a member of the new set, once it is in every kit, where such a path is open".into(),
        "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of \
         yours outside every card, as a waypoint: move it into (b) as soon as (b) is in every kit"
            .into(),
````

````rust
        // Spec §5f *The hot-device recipe per shape* (fold J, slice J3,
        // Build impact (10), with its erratum J3-PLAN-OPEN Q9, B+): the
        // header, (a), (b) and (c) lines; the others unchanged.
        "destination (§7a): never a member of a compromised card; always a place where a path of \
         your own cold keys is open from the moment the funds arrive and no key of the lost \
         device or of a compromised seed can spend, in this order:"
            .into(),
        "  (a) a member of another card already in every kit on which no compromised seed (a \
         stolen one, or a child that was ever on the lost device, or on any device or cloud \
         backup synced with it) fills any seat, and such a path is open (take it with `mr \
         address` on that card, every receive guardrail on)"
            .into(),
        "  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is \
         lost or stolen, prints its command), once it is in every kit, in a shape that replaces \
         a swept one or a shape it carries over, where such a path is open (take it with `mr \
         address` on the successor)"
            .into(),
        "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of \
         yours outside every card, on a fresh seed made from nothing you hold, as a waypoint: \
         move it into (b) as soon as (b) is in every kit"
            .into(),
````

#### Edit K4: `crates/mr-cli/tests/fj1_guard.rs` (insert-before)

````rust
    // Fold J slice J2 (plan step F, Build impact (17)): AT26, "root <n>: you
````

````rust
    // Fold J slice J3 (plan step K, Build impact (9)): AT72, AT52 and AT73,
    // kit notes four spaces in (`fj3_kit_outputs_gain_only_j3_lines` pins
    // where they stand).
    if crate::fj3_common::k_j3_kit_line(line) {
        return true;
    }
````

#### Edit K5: `crates/mr-cli/tests/fj2_guard.rs` (insert-before)

````rust
        assert_eq!(
            hl, bl,
````

````rust
        // Fold J slice J3 (plan step K, Build impact (9)): AT72, AT52 and
        // AT73 end the kits' notes at HEAD (`fj3_kit_outputs_gain_only_j3_lines`
        // pins where they stand); the base has none.
        hl.retain(|l| !crate::fj3_common::k_j3_kit_line(l));
````

#### Edit K6: `crates/mr-cli/tests/snapshots/gs__create_height31_out.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K7: `crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K8: `crates/mr-cli/tests/snapshots/m13a_fold_r5__block_table_seeds.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K9: `crates/mr-cli/tests/snapshots/m13a_fold_r5__decaying_create.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K10: `crates/mr-cli/tests/snapshots/m13a_fold_r5__nums_create.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K11: `crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_create.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K12: `crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_tr_create.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K13: `crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K14: `crates/mr-cli/tests/snapshots/m13a_fold_r5__role_vault.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    vault's journal is kept with vault's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K15: `crates/mr-cli/tests/snapshots/m13a_fold_r5__stress_create.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K16: `crates/mr-cli/tests/snapshots/m13a_fold_r5__word1_abandon.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K17: `crates/mr-cli/tests/snapshots/pe__create_height8_out.txt` (insert-after)

````
    P: useless … zoo
````

````
    Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card
    alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page
````

#### Edit K18: `crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_hot_compromised_for_spend.snap` (replace)

````
destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device can spend, in this order:
  (a) a member of another card already in every kit on which no child that was ever on the lost device, or on any device or cloud backup synced with it, fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)
  (b) a member of the new set, once it is in every kit, where such a path is open
  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, as a waypoint: move it into (b) as soon as (b) is in every kit
````

````
destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device or of a compromised seed can spend, in this order:
  (a) a member of another card already in every kit on which no compromised seed (a stolen one, or a child that was ever on the lost device, or on any device or cloud backup synced with it) fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)
  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)
  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, on a fresh seed made from nothing you hold, as a waypoint: move it into (b) as soon as (b) is in every kit
````

#### Edit K19: `crates/mr-cli/tests/snapshots/cli_tests__m11_golden__pinned_constants.snap` (replace)

````
destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device can spend, in this order:
  (a) a member of another card already in every kit on which no child that was ever on the lost device, or on any device or cloud backup synced with it, fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)
  (b) a member of the new set, once it is in every kit, where such a path is open
  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, as a waypoint: move it into (b) as soon as (b) is in every kit
````

````
destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device or of a compromised seed can spend, in this order:
  (a) a member of another card already in every kit on which no compromised seed (a stolen one, or a child that was ever on the lost device, or on any device or cloud backup synced with it) fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)
  (b) a member of this card's successor (`mr lost-or-stolen`, given every item that is lost or stolen, prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)
  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, on a fresh seed made from nothing you hold, as a waypoint: move it into (b) as soon as (b) is in every kit
````

#### Edit K20: `design/TRACE_mr_v0_1.md` (insert-after)

````
**FJ2 re-pins** (Build impact (17), (19)): the existing test files the J2 build changes, each for a J2 line or flag its tests now pin: `crates/mr-cli/tests/all.rs`; `crates/mr-cli/tests/fi10_pointer.rs`; `crates/mr-cli/tests/fi3_root_child.rs`; `crates/mr-cli/tests/fi6_create_root.rs`; `crates/mr-cli/tests/fi7_kits.rs`; `crates/mr-cli/tests/fi8_checklist.rs`; `crates/mr-cli/tests/fj1_add.rs`; `crates/mr-cli/tests/fj1_guard.rs`; `crates/mr-cli/tests/fj1_hot.rs`; `crates/mr-cli/tests/fj1_proc.rs`; `crates/mr-cli/tests/fj1_succ.rs`; `crates/mr-cli/tests/m12_fold_e45.rs`; `crates/mr-cli/tests/root_fixtures/mod.rs`.
````

````

**FJ3 re-pins** (Build impact (9), (10), (12); plan `design/PLAN_build_fold-j3.md` step K; every golden kit-notes output's re-pin is checked by `fj3_kit_outputs_gain_only_j3_lines`): crates/mr-cli/tests/snapshots/gs__create_height31_out.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__3of5_create.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__block_table_seeds.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__decaying_create.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__nums_create.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_create.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__oh_tr_create.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__older12_create.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__role_vault.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__stress_create.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/m13a_fold_r5__word1_abandon.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/pe__create_height8_out.txt: AT72 +1, AT73 +1; crates/mr-cli/tests/snapshots/cli_tests__m11_golden__member_hot_compromised_for_spend.snap and crates/mr-cli/tests/snapshots/cli_tests__m11_golden__pinned_constants.snap: the destination rule's header, (a), (b) and (c) lines (J3-PLAN-OPEN Q9, B+); crates/mr-codec/tests/vectors/m10a_c1_vec_creator_ABH.json (regenerated by `mr vectors`): AT73 +2; crates/mr-codec/tests/vectors/m10a_c1_vec_creator_only_2of3.json (regenerated by `mr vectors`): AT73 +1; crates/mr-codec/tests/vectors/m10a_c1_vec_partial_keyed.json (regenerated by `mr vectors`): AT73 +1; crates/mr-codec/tests/vectors/m10a_c1_vec_same_seed_multi2_not_survivable.json (regenerated by `mr vectors`): AT73 +1; crates/mr-codec/tests/vectors/m10a_hot_vec_no_cold_owner_key.json (regenerated by `mr vectors`): AT52 +2, AT73 +6; crates/mr-codec/tests/vectors/m10a_hot_vec_parent_own_letter.json (regenerated by `mr vectors`): AT73 +2; crates/mr-codec/tests/vectors/m10a_kit_vec_card_length.json (regenerated by `mr vectors`): AT73 +9; crates/mr-codec/tests/vectors/m10a_kit_vec_heir_older2400_passes.json (regenerated by `mr vectors`): AT73 +2; crates/mr-codec/tests/vectors/m10a_kit_vec_hot_branch_after1300000.json (regenerated by `mr vectors`): AT73 +4; crates/mr-codec/tests/vectors/m10a_kit_vec_or_i_older5000.json (regenerated by `mr vectors`): AT73 +2; crates/mr-codec/tests/vectors/m10a_kit_vec_owner_heir_hot_every_seat.json (regenerated by `mr vectors`): AT73 +2; crates/mr-codec/tests/vectors/m10a_kit_vec_r21i3_hot_kit.json (regenerated by `mr vectors`): AT73 +4; crates/mr-codec/tests/vectors/m10a_kit_vec_roles_basic.json (regenerated by `mr vectors`): AT73 +6; inline: `m13a_create_kits::m13a_create_kitnote_placement_creator_lines` (AT72 and AT73 after the block table), `m10a_kits::m10a_kitnote_placement_order` (AT52 and AT73 after it), `m11_member::m11_member_compromised_dest_order_text` ((b)'s new opening), `fj2_t21::fj2_t21_at28_privacy_only`, `fj2_t21::fj2_t21_rehearsal_line_successor`, `fj2_t21::fj2_t21_two_roots` and `fj2_t21::fj2_t21_unused_root_plate` (AT72 and AT73 after the rehearsal line), `m14_regtest::m14_regtest_hot_lost_step4` ((b)'s line); the J1 and J2 guards taught J3's kit lines (`fj1_guard::j1_line`, `fj2_guard::fj2_root_outputs_gain_only_j2_lines`).
````

#### Step 9's run

No new file. The edits, then the 13 kit vectors regenerated by `mr
vectors` (the generator `m1_cli::corpus_drift_gate` checks) and copied
over the committed ones, then the step's eight commands (§5) with `S=K`
and `L=K`, then Core's job, then the commit:

```sh
python3 scripts/plan-edits.py design/PLAN_build_fold-j3.md --step K
cargo build --locked --all-targets > target/gate/K-build0.log 2>&1; echo "build exit $?"
mkdir -p target/gate/vectors-K
./target/debug/mr vectors --out target/gate/vectors-K > target/gate/vectors-K.log 2>&1; echo "vectors exit $?"
for f in m10a_c1_vec_creator_ABH.json m10a_c1_vec_creator_only_2of3.json m10a_c1_vec_partial_keyed.json m10a_c1_vec_same_seed_multi2_not_survivable.json m10a_hot_vec_no_cold_owner_key.json m10a_hot_vec_parent_own_letter.json m10a_kit_vec_card_length.json m10a_kit_vec_heir_older2400_passes.json m10a_kit_vec_hot_branch_after1300000.json m10a_kit_vec_or_i_older5000.json m10a_kit_vec_owner_heir_hot_every_seat.json m10a_kit_vec_r21i3_hot_kit.json m10a_kit_vec_roles_basic.json; do cp "target/gate/vectors-K/$f" "crates/mr-codec/tests/vectors/$f"; done
(cd crates/mr-codec/tests/vectors && sha256sum m10a_c1_vec_creator_ABH.json m10a_c1_vec_creator_only_2of3.json m10a_c1_vec_partial_keyed.json m10a_c1_vec_same_seed_multi2_not_survivable.json m10a_hot_vec_no_cold_owner_key.json m10a_hot_vec_parent_own_letter.json m10a_kit_vec_card_length.json m10a_kit_vec_heir_older2400_passes.json m10a_kit_vec_hot_branch_after1300000.json m10a_kit_vec_or_i_older5000.json m10a_kit_vec_owner_heir_hot_every_seat.json m10a_kit_vec_r21i3_hot_kit.json m10a_kit_vec_roles_basic.json)
for f in target/gate/vectors-K/*; do cmp -s "$f" "crates/mr-codec/tests/vectors/${f##*/}" || echo "drift ${f##*/}"; done
git status --short crates/mr-codec/tests/vectors | wc -l
```

Expected: `plan-edits: applied 20 edit(s) of step K to 20 file(s)`;
`build exit 0`; `vectors exit 0`; these 13 lines (measured):

```text
29d90ce6007a8d8adc59c6f16fea6e8d21a33d38f4bd58ac6275ee940542f5d9  m10a_c1_vec_creator_ABH.json
be49993802ce5df079b66eb645a7d65183cfcb6e382841256f0235ff4e9d9bec  m10a_c1_vec_creator_only_2of3.json
ff1db34a4a8932f0eb4c882ffa5884abff15bf4d366a57690139950b8365cd13  m10a_c1_vec_partial_keyed.json
ce3a8ceba5249a8b95f3fcbc033d9367514d536e97a9213f8e34e2f1dcefc41f  m10a_c1_vec_same_seed_multi2_not_survivable.json
b9a505c8301cf764d1653ce9187c1b7ac3d935ab979f8e7acc2faf7a95e64da3  m10a_hot_vec_no_cold_owner_key.json
0518c08e14768ce42f3c385efeceaf86af105d9f5d6be46d7638765eac3ea90d  m10a_hot_vec_parent_own_letter.json
c6a64292ceeb50d0a69d0a9d5bee1a0cadd45350e65982a28439025db01f16c5  m10a_kit_vec_card_length.json
17c6426b95bfc2f813cc45aa527f76416fb7cdee995e777be22ca870a0d4431c  m10a_kit_vec_heir_older2400_passes.json
d39850126846c3cfc8d26492066adf3cf3c0460c453e511aecdea5177f74e588  m10a_kit_vec_hot_branch_after1300000.json
e1cd6ff92eabf9347554e0ae035758b95cdbd76e5d48e4774f64bee1e7e523f2  m10a_kit_vec_or_i_older5000.json
26980eab6b752f374b627effb113cbc84cb3e969c1bb9ad9348da7b124416f4b  m10a_kit_vec_owner_heir_hot_every_seat.json
8f23cd297b062dcbc7f8760e2c9ea0838b4f09115a07ae6400b0bd78ef2115d1  m10a_kit_vec_r21i3_hot_kit.json
4414f2f371c30fd96c598d2185197a01002372044a4cc695b8333f389b9e311c  m10a_kit_vec_roles_basic.json
```

then no `drift` line (every other file `mr vectors` writes equals the
committed one; `fold_i_identity.json` and `fold_j1_identity.json` are
not `mr vectors`' and are not in `target/gate/vectors-K`), then `13`.
Any other line: stop and ask.

Then the step's eight commands (§5, `S=K`, `L=K`). Expected: `build exit
0`, `fmt exit 0`, `clippy exit 0`, `rustdoc exit 0`, `doctest exit 0`;
`nextest exit 100` and the Summary line the lead measures on the
assembled plan (section K's measurement on `c54b294f` with section K
alone: *Machine checks*, item 4); the quote check's `187 rows with a
quote the spec does not hold (189 pieces: 0 new, 189 allowlisted); 0
stale allowlist entries; 0 unparsed`; the checker ending `step-ok`.

```sh
bash scripts/regtest-spend/run.sh /nix/store/h014588m81wq2q1pw5s81b8hv610ziy3-bitcoind-31.1/bin > target/gate/K-regtest.log 2>&1; echo "regtest exit $?"
grep -E '^ +Summary' target/gate/K-regtest.log
git status --short | grep -c 'snap\.new$'
```

Expected: `regtest exit 0`; `31 tests run: 31 passed` (the Summary line
may add "(1 slow)"; Core v31.1.0; the rewritten rows
`m14_regtest_hot_lost_step3_new_set` and `m14_regtest_hot_lost_step4`
among them); `0` (no insta `.snap.new` file is left: every insta
snapshot this step changes passes). Then commit:

```sh
git add -A crates design scripts
git status --short | grep -vE '^(A|M)  (crates|scripts|design)/' ; echo "unexpected: $?"
git commit -F target/gate/K-msg.txt
```

`unexpected: 1`. `target/gate/K-msg.txt` (written with your
file-editing tool):

```text
GREEN K: kit lines AT72, AT52, AT73; the destination rule; §7a's rows

Plan design/PLAN_build_fold-j3.md, step 9: edits K1-K20 and the 13 kit
vectors regenerated by `mr vectors` (Build impact (9), (10), (12)).

<Summary line of K.log>
checker: step-ok
regtest: <its Summary line>
trace-quote-check: <its one line>
```

#### Stop questions

1. The vectors' 13 hashes, a `drift` line, or a count but `13` differ
   from the expected: stop and ask (never copy another file).
2. `fj3_kit_outputs_gain_only_j3_lines` fails with "differs from the base
   by more than the J3 lines": an earlier step changed a golden output's
   kit notes or one of the 12 snapshot files or 13 vectors; stop and ask
   (never re-capture).
3. A `.snap.new` file under `crates/mr-cli/tests/snapshots/` after the
   run: stop and ask; never commit it.
4. Any regtest row fails, or the regtest Summary is not `31 tests run:
   31 passed`.

#### Decisions

- **K-D1. AT72's condition is `card.newer_card_notes`.** §5f: "on a card
  whose kit notes print AT53 (§5d …: room above 0, or a later card)";
  that flag is what prints AT53, and a creator's kit is never closed, so
  AT72 prints exactly when that kit prints AT53. Consequence: a
  carry-over successor of a room-0 card prints AT72 (row
  `fj3_kit_at72_later_card_room0`).
- **K-D2. <creator> is the first `creator` role in `--role` order.** §5f
  says so; `check_roles` refuses a second creator before any kit is
  built, so the first is the only one (row `fj3_kit_at52_creator_named`
  pins the refusal and that a creator given last is still named).
- **K-D3. AT52 with no heir keeps its first sentence's period.** §5f:
  "with no `heir` role the second sentence is left out"; leaving it out
  leaves the first sentence whole, "… even if you rarely sign." (row
  `fj3_kit_at52_no_heir`). The other J3 kit lines end without a period,
  as §5f's quotes do.
- **K-D4. <heir>'s list** is §5d's ("a, b and c") with "or" for "and":
  "bob or erin", "dave, bob or erin", in `--role` order (row
  `fj3_kit_at52_heir_list`).
- **K-D5. AT73 is in every kit**, sealed and executor-mode heirs' and
  helpers' included (§5f "in every kit"; row `fj3_kit_at73_every_kit`).
- **K-D6. The J2 rehearsal line is no longer the last of a creator's
  notes.** §5e: "the line is the last of the notes of each kit whose role
  is `creator`"; §5f: J3's lines are "appended after every line today's
  rules print". §5f is the later rule and names the order; the four
  `fj2_t21` rows are re-pinned (R704 to R707) and their TRACE rows' "end
  with the rehearsal line" amended (E705 to E708).
- **K-D7. The guard's base** is the kit notes of 18 fixture runs (J1's,
  J2's and this section's `create` and `upgrade` runs, every role and
  card mode, first cards, addenda, successors, roots, `upgrade`), the
  whole text of the 12 `create` snapshot files that hold kit notes, and
  the 13 kit vectors, each kept as a SHA-256 of its text without J3's
  lines. A run's text is its kits' notes only: step M changes an
  addendum's shape-0 lines outside the kits (measured: the whole-stdout
  hashes of runs `a` and `ah` differ between `2abac883` and `c54b294f`;
  the notes do not). Its expected tail per kit is computed from the
  kit's role and whether its notes print AT53, so the guard checks the
  conditions too, not only the forms.
- **K-D8. The golden files are re-pinned at GREEN** (K6 to K19, the
  vectors), the inline test texts at RED (R702 to R708): the guard reads
  the golden files at the base capture (RED) and at K, so they must stay
  the base's until K; an insta snapshot re-pinned at RED would fail
  there and leave `.snap.new` files for the RED commit (measured: the
  RED run wrote two).
- **K-D9. The J1 and J2 guards learn J3's lines** in this step (K4, K5),
  as the J2 build taught J1's guard its lines in its own step.
- **K-D10. The five §7a rows.** `m11_address_compromised_hot_off_row_refused`,
  `m14_regtest_hot_lost_step1_race` and
  `jf6_create_compromised_not_given_names_sibling` run what they ran: only
  their TRACE quotes and Rules change (E700, E701, E704; the jf6 refusal's
  "§7a step (3)" still finds `--sibling` there). Step (3)'s new text
  runs a successor, so `…_step3_new_set` is rewritten to make one on Core
  (§5d's parts written out: `--supersedes`, H-K's `--replace @2
  --hot-child A:24`, `--retire-child` for the device's other child, the
  other set's card as `--sibling`, S1's consent `--small-delta`) and pins
  AT9, the search's index, the `--hot-on` refusals and Core's signers;
  its old new-set legs (`--bundle-card` against `--sibling`) leave it,
  since §7a no longer says them (the two helpers only they used,
  `also_scan` and `bundle_name`, go with them: clippy's dead-code lint).
  Step (4)'s `…_step4` takes its destination from `mr address` on that
  successor (with `--kits-updated` its digest, the AT3 gate) in the
  shape AT9 names, and pins (b)'s new line literally (it compared with
  `destination_rule()`, the code under test, before).
- **K-D11. The (b), (a) and header lines are §5f's erratum texts**
  (J3-PLAN-OPEN Q9, option B+; K-Q1 below): K3 replaces the header, (a),
  (b) and (c) lines in one edit, and K18 and K19 the same four lines of
  each snapshot.

#### Candidate J3-PLAN-OPEN questions (decided)

**K-Q1, decided** (J3-PLAN-OPEN Q9, option B+; §3.2): the plan-owned
erratum in §5f *The hot-device recipe per shape*: (b) reads "(`mr
lost-or-stolen`, given every item that is lost or stolen, prints its
command)", and the rule's header and (a), which had the same hot-only
words (the Opus architect: on a seed theft there is no lost device, so
read literally (a) allowed a card on which the stolen seed fills a
seat), read "no key of the lost device or of a compromised seed can
spend" and "no compromised seed (a stolen one, or a child that was ever
on the lost device, or on any device or cloud backup synced with it)
fills any seat". C's "`--kits-updated` its digest" stays M-6 (fails
closed). Consequence here: no logic change; the literals sit in six
places: K3 (its FIND widened from (b) and (c) to the header, (a), (b)
and (c), one edit: an edit ID is a letter and a number, so no "K3a"),
R701 (`fj3_destination_rule_lines`' header, (a) and (b) entries), K18 and
K19 (each widened the same way), R710 (`m14_regtest_hot_lost_step4`'s
(b) `has` literal) and step T's T10 (the manual, with its header and (a)
blocks). Rows: `fj3_destination_rule_lines` (each of the three literals
pinned exactly: reverting any one fails it, ran in the answers' fold),
`m14_regtest_hot_lost_step4`, `m11_golden_member`,
`m11_golden_pinned_constants`.

#### Deferred minors

- `mr-fold-j3-spec-r2-deferred-minors` **M-3** (§7a's recipe call leaves
  out `--network`): stays Minor. §7a's call is prose the user completes
  ("with every other card of the set as `--card`, `--held` and the tip");
  `mr` prints no such command. Measured: `mr lost-or-stolen <HN's strings>
  hot --held @0 @1 --height H --time T` (no `--network`) exits 0 and reads
  the testnet card as main (V's verb takes the global `--network`, main
  by default, as every verb does). Noted for step T's manual entry.
- **M-6** (destination rule (b)'s "take it with `mr address` on the
  successor" leaves out `--kits-updated`): stays Minor (fails closed:
  `mr address` on a successor without it refuses with AT3, which names
  `--kits-updated <d>` and the digest; (b) says "once it is in every
  kit", AT3's condition). Row `m14_regtest_hot_lost_step4` runs `mr
  address` on the successor with it. K-Q1's option C would add it.
- `mr-fold-j3-spec-r3-deferred-minors` **I-4 note** and
  `mr-fold-j3-spec-r4-deferred-minors` **M-3** (the destination rule's
  hot-loss wording on a seed theft): **⚠ re-graded Important** by the
  advice lens on (b)'s new parenthetical: K-Q1, decided J3-PLAN-OPEN Q9,
  option B+ (the header, (a) and (b) in the seed-theft wording, built
  here).
- `mr-fold-j3-spec-r4-deferred-minors` **M-4** (a plain `mr member` for a
  carried shape against §7a's label): stays Minor; no text this step
  builds reaches it (`address --compromised` refuses, failing closed; the
  carried shape's addresses are the successor's).

Their disposition lines: `K-planowned.md`.

#### New wordings

None: every printed text is §5f's. The test-only literals are copied
from TRACE and §5f.

#### Not covered

- AT47's printed H-K command on Core: the rewritten
  `m14_regtest_hot_lost_step3_new_set` makes the successor from §5d's
  parts written out, not from `mr lost-or-stolen`'s output (step S's
  `fj3_at47_hk_runs` runs the printed command, off Core). Section K's
  worktree holds no step S, so the printed command was not run here.
- A carried shape on Core ("The successor's carried shapes need no
  sweep", AT8): the regtest card has one shape, which uses the hot seat.
- The guard's 18 fixture runs cover first cards (room 16 and 0), an
  addendum (A, AH), carry-over successors (S, S0, HN1), roots (RN, RS),
  hot cards (HN, HS) and `upgrade` (UK, U); not a room successor, a
  `--root` addendum or a successor with `--root -` (each prints its kit
  notes through the same `kit_notes`, whose tail K2 changes once).
- Whether step T's manual texts follow (b) and (c): step T's.
- The steps after K (P) are not in this worktree; the guard fails if
  one of them changes a golden kit-notes output.

#### Machine checks (run by this section's author)

On scratch worktrees of `c54b294f` (`/scratch/code/shibboleth/mr-j3-sec-K2`)
and `2abac883` (`/scratch/code/shibboleth/mr-j3-sec-K0`), toolchain
1.85.0, `clippy 0.1.85 (4d91de4e48 2025-02-17)`, `MR_REQUIRE_TOOLS=1`,
`CARGO_BUILD_JOBS=4`; every block applied with `scripts/plan-edits.py`:

1. **Blocks apply** (clean `c54b294f`, final run, log
   `/scratch/code/shibboleth/mr-j3-parts/K-src/final.log`): `K-red.md`
   `--step R` "applied 11 edit(s) of step R to 7 file(s)", `--step E`
   "applied 14 edit(s) of step E to 2 file(s)"; `K-green.md` `--step K`
   "applied 20 edit(s) of step K to 20 file(s)".
2. **RED** (after R and E): build, fmt, clippy, rustdoc exit 0; quote
   check `187 rows with a quote the spec does not hold (189 pieces: 0 new,
   189 allowlisted); 0 stale allowlist entries; 0 unparsed`; capture exit
   0, `kits.json` 8716 bytes, sha256 `02002d3a8dc18cb562a27e58693a880cdc8cc7064abdcd8aee64f550e37f0a56`
   (the same on `2abac883` with R700 and R701 alone, worktree K0); no
   duplicate `fn fj3_`; `fj3_kits.rs` 11 `fn fj3_`; `4078 tests run: 4057
   passed, 21 failed, 36 skipped`: section K's 10 rows, the 7 re-pinned
   tests (R702 to R708) and wave 1's four later V rows; no `.snap.new`
   left. Core, RED: `m14_regtest_hot_lost_step4` FAIL, `…_step3_new_set`
   PASS.
3. **Vectors** (after K): `mr vectors` exit 0; the 13 hashes above; no
   drift line; `13`.
4. **GREEN K**: build, fmt, clippy, rustdoc, doctest exit 0; `4078 tests
   run: 4074 passed, 4 failed, 36 skipped`, the four failing V's rows
   homed at O, G and S (sections not in this worktree); the quote check
   as at RED; `sec-check.py K`: "other failing tests: none", "later rows
   failing: 0" (its `step-FAIL` is those four rows only); regtest (Core
   v31.1.0) `31 tests run: 31 passed, 0 skipped`; no `.snap.new` left.
5. **Determinism**: the capture made twice on `c54b294f` gave one hash;
   the earlier whole-stdout form of the runs gave different hashes for
   runs `a` and `ah` on `2abac883` and `c54b294f` (step M), the reason
   for K-D7.
6. **Mutations** (one line each on the GREEN tree, then the 10 K rows,
   the re-pinned tests and both guards; `target/gate/mutations.txt` in
   K2): M1 AT72 on `card.room_line.is_some()`: `fj3_kit_at72_later_card_room0`,
   the guard. M2 AT72 in every creator kit: `fj3_kit_at72`,
   `fj3_kit_at72_upgrade`, the guard, `m10a_kitnote_placement_order`. M3
   AT52 in every kit but the creator's: `fj3_kit_at52_at73`,
   `…_creator_named`, `…_at72_upgrade`, `…_at73_every_kit`, the guard,
   `m10a_kitnote_placement_order`, `m13a_create_kitnote_placement_creator_lines`.
   M4 "and" for "or": `…_heir_list`, `…_at73_every_kit`. M5 every heir
   joined by " or ": the same two. M6 heirs sorted: `…_heir_list`. M7 the
   second sentence with no heir: `…_no_heir`. M8 `roles.first()`:
   `…_creator_named`, the guard. M9 AT73 only in open kits:
   `…_at52_at73`, `…_creator_named`, `…_at72_upgrade`, `…_at73_every_kit`,
   the guard, `m13a_create_kitnote_placement_creator_lines`. M10 J3's
   lines before the block table: 15 (every K row but the destination
   rule's, the four `fj2_t21` re-pins, both m10a/m13a re-pins). M11 (b)'s
   parenthetical reworded and M12 (c) without "on a fresh seed …":
   `fj3_destination_rule_lines`. Not run: K4 and K5's mutations (each
   guard's own rows fail without them, measured in the first GREEN run:
   both guards failed before K4 and K5 existed).
7. **Plan-owned** (`K-planowned.md`'s `part_k` on K0's `design/`, with
   `planowned.py`'s `rep`/`rep_in_entry`): applies; FJ3 rows
   `grep -cE '\| FJ3 \| fj3_[a-z0-9_]+ \| \|$'` 112 → 118; quote check
   `0 new … 0 stale` before and after (192 / 194 there, without E700 to
   E713).
