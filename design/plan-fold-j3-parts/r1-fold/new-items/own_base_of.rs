/// Addendum `c`'s own base card among `cards`: the base card whose set id
/// is its `parent_set_id`, retired or not (spec §5f *Seats and seeds of an
/// ITEM*; J3 plan review r1 L I-1); `None` for a base card or when that
/// card is not given.
pub fn own_base_of(cards: &[Card], c: usize) -> Option<usize> {
    match cards.get(c)?.header.link {
        Some(crate::header::CardLink::Addendum { parent_set_id, .. }) => {
            (0..cards.len()).find(|&j| {
                !cards[j].header.is_addendum() && *cards[j].set_id().as_bytes() == parent_set_id
            })
        }
        _ => None,
    }
}
