#### Edit N1: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            );
        let inp = super::hotrun::SuccessorHotIn {
````

````
            );
        // AT81's unkeepable form (spec §5d *AT81*, mr-batch-2 item (11)):
        // the predecessor has no fingerprint other than `00000000` and no
        // key at `@<h>`, the test `plan_from_record` makes on a `--hot-on`
        // card.
        let predecessor_unkeepable = base.card_seats().fingerprints[usize::from(h)]
            .is_none_or(|f| f == bitcoin::bip32::Fingerprint::default())
            && base.card_seats().xpubs[usize::from(h)].is_none();
        let inp = super::hotrun::SuccessorHotIn {
````

#### Edit N2: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            compromised: &compromised,
````

````
            compromised: &compromised,
            predecessor_unkeepable,
````

#### Edit N3: `crates/mr-codec/src/app/create/hotrun.rs` (replace)

````
    pub compromised: &'a [(String, Option<ChildRef>)],
````

````
    pub compromised: &'a [(String, Option<ChildRef>)],
    /// The predecessor has no fingerprint other than `00000000` and no key
    /// at `@<h>` (spec §5d *AT81*, mr-batch-2 item (11)): step 6 prints
    /// [`mr_codec::chain_text::at81_unkeepable`] in place of AT81.
    pub predecessor_unkeepable: bool,
````

#### Edit N4: `crates/mr-codec/src/app/create/hotrun.rs` (replace)

````
        let hr = clause(HotClause::Room, String::new(), i.p_seat.is_some());
````

````
        let hr = clause(HotClause::Room, String::new(), i.p_seat.is_some());
        if i.predecessor_unkeepable {
            return Err(Failure::fail(mr_codec::chain_text::at81_unkeepable(
                h,
                hr.parent,
                hr.len,
                i.entry.index,
                i.pred_set_id,
            )));
        }
````

#### Edit N5: `crates/mr-codec/src/chain_text.rs` (replace)

````

/// AT82's \<reason\> (spec §5d L20880-20886).
````

````

/// AT81 on a predecessor without a fingerprint or key at its hot seat (spec
/// §5d *AT81*; mr-batch-2 item (11)): `id` the predecessor's set id, `p`,
/// `len` and `j` its hot entry's parent, length and index, as [`at81`]'s
/// are.
pub fn at81_unkeepable(h: u8, p: char, len: u32, j: u32, id: &str) -> String {
    format!(
        "seat @{h} is the hot seat: set {id}, the card this successor replaces, has no fingerprint or key at seat @{h}, so a room successor cannot keep its child {p}/{len}/{j}: give `--replace @{h} --hot-child {p}:{len}` for a new child, with seed {p} in `--seeds`, and give every card of another set that holds a child of {p} as `--sibling`: the new child must sit above that set's children too"
    )
}

/// AT82's \<reason\> (spec §5d L20880-20886).
````

#### Edit N6: `crates/mr-codec/src/chain_text.rs` (replace)

````
        "When a newer card for this set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD --network {network}{seeds_flag} --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every card in this kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together), {seeds_gloss}THEIR_KIT_MK1_PLATES this kit's mk1 plates and those that came with the new card (one quoted value each), and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the \"seat @<i> (letter <L>): origin path\" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each), leaving `--keys` out when there is none, and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give and those the kit sheet that came with the new card gives, each with its flag: it must say the new card belongs to your set, and whether your seat is still live on it. 2. Put it in this kit, and keep this card too: late deposits can still arrive on it. 3. Tell the sender it is in your kit"
````

````
        "When a newer card for this set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD --network {network}{seeds_flag} --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every mr1 card in this kit as `--card` except one a move marked (its set id and digest lines marked just 'old set <set id>', or the card \"old set <set id>: keep until …\": a set this one replaced, §4) and one marked \"old set …, replaced by D\", on the card or its lines, when card D, the card with that digest, is neither the new card nor given here (an earlier card of a set a move replaced; any other card so marked is this set's, and is given) (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together; never an md1 card), {seeds_gloss}THEIR_KIT_MK1_PLATES this kit's mk1 plates, except those a move marked \"old …: keep until …\" and those kept with a card left out above, and those that came with the new card (one quoted value each), and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the \"seat @<i> (letter <L>): origin path\" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each), leaving `--keys` out when there is none, and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give and those the kit sheet that came with the new card gives, each with its flag: it must say the new card belongs to your set, and whether your seat is still live on it. 2. Put it in this kit, and keep this card too: late deposits can still arrive on it. 3. Tell the sender it is in your kit"
````

