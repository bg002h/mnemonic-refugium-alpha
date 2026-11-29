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

/// §5f *Kit notes*, AT52's <heir>: the names joined as a list (§5d) with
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
        "  (b) a member of the new set, once it is in every kit, where such a path is open".into(),
        "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of \
         yours outside every card, as a waypoint: move it into (b) as soon as (b) is in every kit"
            .into(),
````

````rust
        // Spec §5f *The hot-device recipe per shape* (fold J, slice J3,
        // Build impact (10)): the (b) and (c) lines; the others unchanged.
        "  (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its \
         command), once it is in every kit, in a shape that replaces a swept one or a shape it \
         carries over, where such a path is open (take it with `mr address` on the successor)"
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
