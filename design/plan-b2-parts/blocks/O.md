#### Edit O1: `crates/mr-codec/src/app/create.rs` (replace)

````
        letter_prints[*at] = nb.line(&letters.prints[*at].replacen(printed.as_str(), &check, 1));
````

````
        let mut line = letters.prints[*at].replacen(printed.as_str(), &check, 1);
        // Spec §5c (mr-batch-2 item (2)): a seed an open holder's kit and a
        // closed heir's kit both hold: the line ends naming the heirs, who
        // check the seat with their kit's seat-key lines.
        match mr_codec::kits::closed_heirs_holding(&kc, &roles, &kits.kits, *i).as_slice() {
            [] => {}
            [one] => line.push_str(&format!(
                "; heir {one}, whose card is sealed or with an executor, checks this seat instead with the seat-key lines their kit notes give"
            )),
            more => line.push_str(&format!(
                "; heirs {}, whose cards are sealed or with an executor, check this seat instead with the seat-key lines their kit notes give",
                mr_codec::seeds::and_list(more)
            )),
        }
        letter_prints[*at] = nb.line(&line);
````

#### Edit O2: `crates/mr-codec/src/app/create/sibling.rs` (replace)

````
            "  (2) put the new card and its plates in every kit, with the kit's new set id and digest lines as its current ones, and its extra plates at their places, and run {v} --digest {digest}` and {v} --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS` at each kit, THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments the kit's new notes give"
````

````
            "  (2) put the new card and its plates in every kit, with the kit's new set id and digest lines as its current ones, and its extra plates at their places, and at each kit run {v} --digest {digest}` and, at a kit that holds a seed, the `mr verify` line the closing checklist below gives its holder, or, at a kit that holds none (an executor's or a helper's), {v} --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS`, each with the new card's plates only (never those step (4) keeps for the old set) and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments the kit's new notes give"
````

#### Edit O3: `crates/mr-codec/src/chain_text.rs` (replace)

````
    let _ = net;
    [
        "1. Engrave this addendum and mint its new seats' plates (an ms1 plate for each new seed, mk1 plates as the kit sheets above list).".to_owned(),
        format!("2. Put this addendum and its plates in every kit. At each kit, run `mr verify --digest {d}` and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set, add the kit's lines for set {set_id} (its set id, card digest and `--seat-check {set_id}:@<i>=…` lines, as the kit sheets above give them), and write the date in your journal."),
````

````
    [
        "1. Engrave this addendum and mint its new seats' plates (an ms1 plate for each new seed, mk1 plates as the kit sheets above list).".to_owned(),
        format!("2. Put this addendum and its plates in every kit. At each kit, run `mr verify MR1_CARD --network {net} --digest {d}`, MR1_CARD the kit's copy of this addendum's strings, and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set, add the kit's lines for set {set_id} (its set id, card digest and `--seat-check {set_id}:@<i>=…` lines, as the kit sheets above give them), and write the date in your journal."),
````

#### Edit O4: `crates/mr-codec/src/chain_text.rs` (replace)

````
    let _ = net;
    [
        "1. Engrave this successor. Mint plates only for its changed seats, and the plates a kit new to this set needs, as the kit sheets above list.".to_owned(),
        format!("2. Put this successor and its new plates in every kit. At each kit, run `mr verify --digest {d}` and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set, make the kit's lines for set {set_id} its current ones (its set id, card digest and `--seat-check {set_id}:@<i>=…` lines, as the kit sheets above give them), and write the date in your journal."),
````

````
    [
        "1. Engrave this successor. Mint plates only for its changed seats, and the plates a kit new to this set needs, as the kit sheets above list.".to_owned(),
        format!("2. Put this successor and its new plates in every kit. At each kit, run `mr verify MR1_CARD --network {net} --digest {d}`, MR1_CARD the kit's copy of this successor's strings, and `mr verify` with that kit's seeds and plates and `--card` for every other card of this set, make the kit's lines for set {set_id} its current ones (its set id, card digest and `--seat-check {set_id}:@<i>=…` lines, as the kit sheets above give them), and write the date in your journal."),
````

#### Edit O5: `crates/mr-codec/src/kits.rs` (replace)

````
pub const NOFP_LETTER_NOTE: &str = "this card carries no fingerprints, so `mr` seats your seed by the letter the card gives your seat alone: if `mr verify` with your seed says of your seat \"no seed and no plate given\", of your seed \"fills no seat of this card\", \"derives no seat's key\" or \"give different keys\", or \"no given seed fills a seat of this card\", the card may give your seat a wrong letter: tell the creator, who mints the card again with the right `--seat-map` and replaces it in every kit; until then, recover with your seat's mk1 plate from another kit that holds one";
````

````
pub const NOFP_LETTER_NOTE: &str = "this card carries no fingerprints, so `mr` seats your seed by the letter the card gives your seat alone: if `mr verify` with your seed says of your seat \"no seed and no plate given\", of your seed \"fills no seat of this card\", \"derives no seat's key\" or \"give different keys\", or \"no given seed fills a seat of this card\", the card may give your seat a wrong letter: tell the creator, who mints this set's cards again in order from its first card, with the right letter in `--seat-map` and in its holder's `--role`, each later card from its own inputs with the cards minted before it in place of the old ones, and replaces every card in every kit with its new digest line (the set id, plates and seat checks stay the same); until then, recover with your seat's mk1 plate from another kit that holds one";
````

#### Edit O6: `crates/mr-codec/src/kits.rs` (replace)

````

/// Whether a kit's notes give a `--seat-check` value (one line per seat the
````

````

/// The heirs whose card is sealed or with an executor (`CardMode::closed`)
/// and whose kit holds seat `i`'s seed, by role name in `--role` order,
/// when an open holder's kit (the creator's, a co-signer's or an open
/// heir's) holds that seed too; none otherwise (spec §5c "seat map
/// unverified", mr-batch-2 item (2): such an heir checks the seat with the
/// seat-key lines her kit notes give, and a seat held only by closed heirs
/// keeps its seat-line command).
pub fn closed_heirs_holding(
    card: &KitCard,
    roles: &[RoleDecl],
    kits: &[Kit],
    i: u8,
) -> Vec<String> {
    let closed = |r: &RoleDecl| card.card_mode(r).is_some_and(|m| m.closed());
    let holders: Vec<&RoleDecl> = roles
        .iter()
        .zip(kits)
        .filter(|(_, k)| k.held.contains(&i))
        .map(|(r, _)| r)
        .collect();
    if !holders.iter().any(|r| !closed(r)) {
        return Vec::new();
    }
    holders
        .into_iter()
        .filter(|r| closed(r))
        .map(|r| r.name.clone())
        .collect()
}

/// Whether a kit's notes give a `--seat-check` value (one line per seat the
````

