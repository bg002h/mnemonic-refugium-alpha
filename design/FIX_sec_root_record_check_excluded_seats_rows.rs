// RED rows of design/FIX_sec_root_record_check_excluded_seats.md (section 5).
// The build appends this function, unchanged, to
// crates/mr-cli/tests/w1p0_root_record.rs (it uses that file's helpers:
// j1_signet, j1_hb, with_key, rec_run, refusal, st_rr_06, d_fp, s, holds,
// lacks, code, err, out, own_seed, record, net). Authored by Claude Opus 5.5
// (claude-opus-5-5), 2026-11-23.

/// §14.5 as changed by FIX_sec_root_record_check_excluded_seats: a seat that
/// K33's exclusions leave out is record-checked all the same when the seat to
/// root map gave it to a root, but a `--seeds` seed's letter is not.
#[test]
fn ms_rr_record_check_root_made_excluded() {
    const WHY_B: &str = "the fingerprints match, but the path or the xpub differs";
    const EXECUTOR: [&str; 3] = ["alice=creator:B", "bob=heir:D", "ed=executor:D"];
    // Seat @1's key: another seed's path and xpub with D's fingerprint
    // written in (ms_rr_record_check case (b)'s key).
    let forged = || {
        let rec = record(&own_seed('D', 1, ""), 1, net());
        let (_, tail) = rec.split_once('/').expect("a record");
        format!("[{}/{tail}", d_fp(""))
    };
    let journey = |roles: &[&str]| {
        let mut j = j1_signet();
        j.roles = s(roles);
        j
    };
    // Leg 1: an executor's letter (K59 (a)), the forged key: ST-RR-06 (b).
    let j = journey(&EXECUTOR);
    let hb = j1_hb(&j);
    let (o, p) = rec_run(&with_key(&j, 1, forged()), &hb, &[]);
    refusal(&o, 1, &st_rr_06(&p, 1, 'D', 1, WHY_B));
    // Leg 2: a co-signer's letter, G5 overridden: ST-RR-06 (b), before G5's
    // override warning.
    let j = journey(&["alice=creator:B", "bob=cosigner:D"]);
    let hb = j1_hb(&j);
    let (o, p) = rec_run(
        &with_key(&j, 1, forged()),
        &hb,
        &s(&["--accept-grown-cosigner"]),
    );
    refusal(&o, 1, &st_rr_06(&p, 1, 'D', 1, WHY_B));
    lacks(&err(&o), "is grown from root 1 (--accept-grown-cosigner)");
    // Leg 3: a letter no role lists: ST-RR-06 (b), not the kit refusal.
    let j = journey(&["alice=creator:B"]);
    let hb = j1_hb(&j);
    let (o, p) = rec_run(&with_key(&j, 1, forged()), &hb, &[]);
    refusal(&o, 1, &st_rr_06(&p, 1, 'D', 1, WHY_B));
    lacks(&err(&o), "no kit holds seed D");
    // Leg 4: leg 1's set, J1's own key, key D's block without `record @1`:
    // ST-RR-06 (c).
    let j = journey(&EXECUTOR);
    let mut hc = j1_hb(&j);
    hc.keys[1].records.clear();
    let (o, p) = rec_run(&j, &hc, &[]);
    refusal(
        &o,
        1,
        &st_rr_06(
            &p,
            1,
            'D',
            1,
            "key D's block in the hand-back has no record for seat @1",
        ),
    );
    // Leg 5 (unchanged): leg 1's set with J1's own key, which equals the
    // record: the card is made, seat @1 root-made, G6's warning.
    let hb = j1_hb(&j);
    let (o, _) = rec_run(&j, &hb, &[]);
    code(&o, 0);
    holds(&out(&o), "root 1 makes seats @0 and @1");
    holds(
        &err(&o),
        "warning: executor ed's seat @1 (letter D) is grown from root 1: whoever holds root 1's plate can sign as the executor too",
    );
    // Leg 6 (unchanged): leg 1's set with a key that is no child of root 1
    // (its own fingerprint): not root-made, so not record-checked.
    let own = record(&own_seed('D', 1, ""), 1, net());
    let (o, _) = rec_run(&with_key(&j, 1, own), &hb, &[]);
    code(&o, 0);
    lacks(&err(&o), "is root 1's child D by the hand-back");
    lacks(&out(&o), "root 1 makes seats @0 and @1");
    // Leg 7: J1's roles, a `--seeds` seed at letter D that is not root 1's
    // child D, seat @1 its key with child D's fingerprint written in: the
    // seat is the seed's, not root-made (as the `--root -` run).
    let j = j1_signet();
    let hb = j1_hb(&j);
    let other = own_seed('D', 1, "");
    let words = other.words_text().to_string();
    let (o, _) = rec_run(&with_key(&j, 1, forged()), &hb, &["--seeds".to_owned(), words]);
    code(&o, 0);
    lacks(&out(&o), "root 1 makes seats @0 and @1");
    holds(&out(&o), "seat @1 (letter D): ms1 plate D");
}
