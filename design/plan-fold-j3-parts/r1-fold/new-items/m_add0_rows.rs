/// Fixture ADD0 (J3 plan review r1 M I-1): an addendum of N whose shape 0,
/// `wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@2),after(999000))))` (stored
/// `multi(2,@0,@1)…pkh(@2)`, mapping [0, 3, 2]), has the slot table `off
/// keep` and `delta-blocks 52560`: A's command otherwise (`--word1 @3=<G>`,
/// `--keys` B0r0 F2r0 G3r0, A's roles), with `--reorder-slot
/// --lockup-slot`. Row `fj3_create_addendum_shape0_lines`.
pub fn m_add0_rows(n: &Made) -> Made {
    let f = crate::root_fixtures::write_shapes_file("off keep\n");
    let b0 = format!(
        "template wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@2),after(999000))))\nslots {f}\ndelta-blocks 52560"
    );
    let mut a = s(&[
        "--addendum-to",
        &n.value(),
        "--no-other-addenda",
        "--shapes",
        &crate::fj1_common::shapes(&[&b0]),
        "--word1",
        &format!("@3={}", crate::fj1_common::word1('G', 3)),
        "--keys",
    ]);
    a.extend([
        crate::fj1_common::key('B', 0, 0),
        crate::fj1_common::key('F', 2, 0),
        crate::fj1_common::key('G', 3, 0),
    ]);
    a.extend(crate::fj1_common::roles(&crate::fj1_common::A_ROLES));
    a.extend(s(&["--reorder-slot", "--lockup-slot"]));
    create(&a)
}

