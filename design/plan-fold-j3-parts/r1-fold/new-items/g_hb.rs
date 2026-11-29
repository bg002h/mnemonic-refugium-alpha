/// Fixture HB (J3 plan review r1 OG I-1): the hot seat @0 below its parent
/// B's seat @2: `--seat-map hot,D,B --hot @0 --hot-child B:24
/// --first-hot-child B`, one shape
/// `wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))`, HN's
/// roles. Row `fj3_at50_hot_seat_below_parent`.
pub fn g_hb() -> Made {
    let mut v = s(&[
        "--shapes",
        &crate::fj1_common::shapes(&[
            "wsh(or_d(pk(@0),or_i(and_v(v:pkh(@1),older(52560)),pk(@2))))",
        ]),
        "--seat-map",
        "hot,D,B",
        "--hot-child",
        "B:24",
        "--hot",
        "@0",
        "--first-hot-child",
        "B",
        "--seeds",
        &crate::fj1_common::words('B', 2),
        "--keys",
    ]);
    v.extend([
        crate::fj1_common::key('D', 1, 0),
        crate::fj1_common::key('B', 2, 0),
    ]);
    v.extend(crate::fj1_common::roles(&crate::fj1_common::HN_ROLES));
    create(&v)
}
