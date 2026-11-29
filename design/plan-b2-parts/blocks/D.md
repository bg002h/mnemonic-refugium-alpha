#### Edit D1: `crates/mr-cli/tests/fj1_add.rs` (replace)

````
        &[n.strings.clone()],
    );
````

````
        &[n.strings.clone()],
        &[0, 3],
    );
````

#### Edit D2: `crates/mr-cli/tests/fj1_add.rs` (replace)

````
                &[n.strings.clone(), a.strings.clone()],
````

````
                &[n.strings.clone(), a.strings.clone()],
                &[0, 1, 2, 3],
````

#### Edit D3: `crates/mr-cli/tests/fj1_add.rs` (replace)

````
    let want = order_of_an_addition(&a.set_id, &a.digest);
````

````
    let want = order_of_an_addition(&a.set_id, &a.digest, "testnet");
````

#### Edit D4: `crates/mr-cli/tests/fj1_succ.rs` (replace)

````
    let want = order_of_a_successor(&s_.set_id, &s_.digest, &n.set_id);
````

````
    let want = order_of_a_successor(&s_.set_id, &s_.digest, &n.set_id, "testnet");
````

#### Edit D5: `crates/mr-cli/tests/fj1_succ.rs` (replace)

````
        .map(|k| at4(&s_.strings, "testnet", Some(k), &s_.digest, None, &given))
````

````
        .map(|k| {
            at4(
                &s_.strings,
                "testnet",
                Some(k),
                &s_.digest,
                None,
                &given,
                &[0, 1, 2],
            )
        })
````

#### Edit D6: `crates/mr-codec/src/app/create.rs` (replace)

````
    let (mut coin_only, mut coin_remedy) = (0usize, "");
````

````
    let (mut coin_only, mut coin_remedy) = (0usize, "");
    // The coin type of the keys `coin_remedy` names: `create`'s coin lead
    // (spec §4 *Admission*, mr-batch-2 item (8)).
    let mut coin_lead = None;
````

#### Edit D7: `crates/mr-codec/src/app/create.rs` (replace)

````
                coin_remedy = plates::coin_remedy(plates::coin_of(&k.path));
````

````
                coin_remedy = plates::coin_remedy(plates::coin_of(&k.path));
                coin_lead = plates::coin_of(&k.path);
````

#### Edit D8: `crates/mr-codec/src/app/create.rs` (replace)

````
            format!("every key is at its seat's path {coin_remedy}; ")
````

````
            plates::create_coin_lead(coin_lead).to_owned()
````

#### Edit D9: `crates/mr-codec/src/app/create.rs` (replace)

````
            r.lines(mr_codec::chain_text::order_of_an_addition(&set_id, &d));
````

````
            r.lines(mr_codec::chain_text::order_of_an_addition(
                &set_id,
                &d,
                &network.to_string(),
            ));
````

#### Edit D10: `crates/mr-codec/src/app/create.rs` (replace)

````
                &old_set_id,
````

````
                &old_set_id,
                &network.to_string(),
````

#### Edit D11: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    let hot = hot_seat_of(card);
    (0..card.shape_count())
````

````
    let hot = hot_seat_of(card);
    // <FP_SEATS> (mr-batch-2 item (4)): the seats whose Fingerprints TLV
    // entry is a fingerprint other than `00000000`, ascending.
    let fp_seats: Vec<u8> = card
        .card_seats()
        .fingerprints
        .iter()
        .enumerate()
        .filter(|(_, f)| f.is_some_and(|f| f != bitcoin::bip32::Fingerprint::default()))
        .map(|(i, _)| i as u8)
        .collect();
    (0..card.shape_count())
````

#### Edit D12: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
                &given,
            )
````

````
                &given,
                &fp_seats,
            )
````

#### Edit D13: `crates/mr-codec/src/app/create/hotrun.rs` (replace)

````
    record.keys = hr::check_paths(&parsed, &required)?;
````

````
    record.keys = hr::check_paths(&parsed, &required, true)?;
````

#### Edit D14: `crates/mr-codec/src/app/verify/parentage.rs` (replace)

````
    let record_keys = hr::check_paths(&parsed, &required)?;
````

````
    let record_keys = hr::check_paths(&parsed, &required, false)?;
````

#### Edit D15: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// clause and the hot child's ms1 plate clause).
````

````
/// clause and the hot child's ms1 plate clause). `fp_seats` is \<FP_SEATS\>
/// (mr-batch-2 item (4)): the new card's seats whose Fingerprints TLV entry
/// is a fingerprint other than `00000000`, ascending.
````

#### Edit D16: `crates/mr-codec/src/chain_text.rs` (replace)

````
) -> String {
    let (record, hot_ms1, hot_clause) = match hot_path {
````

````
    fp_seats: &[u8],
) -> String {
    let _ = fp_seats;
    let (record, hot_ms1, hot_clause) = match hot_path {
````

#### Edit D17: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// and \<d\> the new addendum's.
pub fn order_of_an_addition(set_id: &str, d: &str) -> [String; 3] {
````

````
/// and \<d\> the new addendum's, \<net\> the run's network.
pub fn order_of_an_addition(set_id: &str, d: &str, net: &str) -> [String; 3] {
    let _ = net;
````

#### Edit D18: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// and \<d\> the new successor's, \<old set id\> its predecessor's.
pub fn order_of_a_successor(set_id: &str, d: &str, old_set_id: &str) -> [String; 5] {
````

````
/// and \<d\> the new successor's, \<old set id\> its predecessor's, \<net\>
/// the run's network.
pub fn order_of_a_successor(set_id: &str, d: &str, old_set_id: &str, net: &str) -> [String; 5] {
    let _ = net;
````

#### Edit D19: `crates/mr-codec/src/handout.rs` (replace)

````
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let mut w = count_words(c, letters, tip);
            if matches!(c, Count::Key(_)) {
                w.push_str(" alone");
            }
            format!("path {}: {w}", i + 1)
        })
````

````
        .into_iter()
        .enumerate()
        .map(|(i, c)| format!("path {}: {}", i + 1, row_path_words(c, letters, tip)))
````

#### Edit D20: `crates/mr-codec/src/handout.rs` (replace)

````
        parts.join("; ")
    ))
}
````

````
        parts.join("; ")
    ))
}

/// The words of one path of [`row_paths_line`] (spec §7 `address` *Its
/// words*; mr-batch-2 item (10)): the path in `count_words`' words, a
/// path that is one key reading "\<L\> alone".
pub fn row_path_words(c: crate::paths::Count, letters: &[u8], tip: Tip) -> String {
    use crate::paths::Count;
    let mut w = count_words(&c, letters, tip);
    if matches!(c, Count::Key(_)) {
        w.push_str(" alone");
    }
    w
}
````

#### Edit D21: `crates/mr-codec/src/hotrecord.rs` (replace)

````
/// path must have one. Returns the keys by path.
pub fn check_paths(
    records: &[KeyInput],
    required: &[(DerivationPath, PathNeed)],
````

````
/// path must have one. Returns the keys by path. `create`: the run is
/// `create`'s, whose text for a record at the other coin type takes
/// [`crate::plates::hot_key_coin_remedy`] (mr-batch-2 item (8), must-decide
/// B2-MD1); `verify`'s parentage check passes `false` and keeps
/// [`crate::plates::coin_remedy`].
pub fn check_paths(
    records: &[KeyInput],
    required: &[(DerivationPath, PathNeed)],
    create: bool,
````

#### Edit D22: `crates/mr-codec/src/hotrecord.rs` (replace)

````
                    format!(
                        ": {} is this record's path {}",
                        show_path(&r.path),
                        crate::plates::coin_remedy(crate::plates::coin_of(&r.path))
````

````
                    let coin = crate::plates::coin_of(&r.path);
                    format!(
                        ": {} is this record's path {}",
                        show_path(&r.path),
                        if create {
                            crate::plates::hot_key_coin_remedy(coin)
                        } else {
                            crate::plates::coin_remedy(coin)
                        }
````

#### Edit D23: `crates/mr-codec/src/plates.rs` (replace)

````

/// `text` without the rerun tail of each [`coin_remedy`] it carries: "on a
````

````

/// `create`'s lead when every key it refuses for its path is at its seat's
/// path under the other coin type (spec §4 *Admission*, mr-batch-2 item
/// (8)): `Some(0)` the mainnet lead and every other value the test-network
/// one, as [`coin_remedy`] decides; each ends "; ", the keys' lines
/// following it on the same line.
pub fn create_coin_lead(coin: Option<u32>) -> &'static str {
    match coin {
        Some(0) => "every key is at its seat's path on mainnet: rerun with `--network main`; ",
        _ => {
            "every key is at its seat's path on a test network: rerun with `--network signet`, \
             `--network testnet` or `--network regtest`; "
        }
    }
}

/// `create`'s text after "this record's path " for a `--hot-key` record at
/// the other coin type (spec §5c (d), mr-batch-2 item (8), must-decide
/// B2-MD1): `Some(0)` the mainnet text and every other value the
/// test-network text, as [`coin_remedy`] decides. `verify`'s parentage
/// check, which takes no tip, keeps [`coin_remedy`]'s.
pub fn hot_key_coin_remedy(coin: Option<u32>) -> &'static str {
    coin_remedy(coin)
}

/// `text` without the rerun tail of each [`coin_remedy`] it carries: "on a
````

#### Edit D24: `crates/mr-codec/tests/jf8_pr64_codec.rs` (replace)

````
    let e = check_paths(&recs, &required(0)).unwrap_err();
````

````
    let e = check_paths(&recs, &required(0), false).unwrap_err();
````

#### Edit D25: `crates/mr-codec/tests/jf8_pr64_codec.rs` (replace)

````
    let e = check_paths(&recs, &required(1)).unwrap_err().to_string();
    assert!(
````

````
    let e = check_paths(&recs, &required(1), false)
        .unwrap_err()
        .to_string();
    assert!(
````

#### Edit D26: `crates/mr-codec/tests/jf8_pr64_codec.rs` (replace)

````
    let e = check_paths(&recs, &required(1)).unwrap_err().to_string();
````

````
    let e = check_paths(&recs, &required(1), false)
        .unwrap_err()
        .to_string();
````

#### Edit D27: `crates/mr-codec/tests/pr51_build.rs` (replace)

````
    let e = hr::check_paths(&recs, &required).unwrap_err();
````

````
    let e = hr::check_paths(&recs, &required, false).unwrap_err();
````

