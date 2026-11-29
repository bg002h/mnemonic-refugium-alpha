
// ---- step H: AT48's reads at one member (spec §5f *Paths*, *AT48*) ----

/// Step H: the [`Shortfall`] of \<U\> `u` on shape `k` of `card`, drawing
/// on the card seats `draw`, over member (e, s) alone, by [`shortfall`]'s
/// rule (the paths whose opening is now, the one needing the fewest seats
/// of `draw`, ties by the path's order). The older-epoch line's test
/// (spec §5f *Paths*: "a valid member (e, s), e ≠ e_s, could change a line
/// when that line, computed with (e, s) in place of (e_s, s), would read
/// otherwise or not print") reads AT48's "With \<letters\>" clause member by
/// member with it. `None` when member (e, s) is not valid, or no path of
/// it whose opening is now can be signed with `u` and `draw`.
pub fn shortfall_at(
    card: &Card,
    k: usize,
    u: &BTreeSet<u8>,
    draw: &BTreeSet<u8>,
    e: u64,
    s: usize,
    tip: Tip,
) -> Option<Shortfall> {
    let shape = card.shape(k).ok()?;
    let ev = shape.evaluator();
    let map = shape.card_seat_map();
    if !ev.member_valid(e, s) {
        return None;
    }
    let sets = ev.member_key_sets(e, s).ok()?;
    let mut best: Option<Shortfall> = None;
    for (path_index, (path, quorum)) in map.key_sets_to_card(&sets).into_iter().enumerate() {
        if form_of(&path.locks, tip).0 != Form::Now {
            continue;
        }
        let Some(alternatives) = fewest_with(ev, &map, s, &path, &quorum, u, draw) else {
            continue;
        };
        let d = alternatives.first().map_or(0, BTreeSet::len);
        if best
            .as_ref()
            .is_none_or(|b| d < b.alternatives.first().map_or(0, BTreeSet::len))
        {
            best = Some(Shortfall {
                alternatives,
                epoch: e,
                slot: s,
                path_index,
                path,
                quorum,
            });
        }
    }
    best
}
