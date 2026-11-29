#[test]
fn fj3_at47_letters_short_hot_child() {
    // New row (J3 plan review r1 S I-1): with `@<h>` in <R>, the successor's
    // new hot child needs a free letter too: HS with three addenda naming
    // every letter, `hot --held @0,@1` (H-K, no seat but `@<h>` to fill):
    // after "next:", one line, AT17 for "the hot seat's new child"; no
    // command.
    let hs = hs();
    let chain = s_hs_chain(&hs);
    let cards: Vec<&Made> = std::iter::once(&hs).chain(chain.iter()).collect();
    let o = los_on(&cards, "hot --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &["no letter is free for the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
    );
    lacks(&out(&o), "then run this");
}

