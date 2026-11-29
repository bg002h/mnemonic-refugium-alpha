// S3 scratch test (NOT committed into crates/): appended to the end of
// crates/mr-cli/tests/fj3_kits.rs at C's src, run once with
// `S3_REHASH_WRITE=1 cargo nextest run --locked -p mr-cli -E 'test(/s3_kits_rehash$/)'
// --no-capture`, then removed with `git checkout -- crates/mr-cli/tests/fj3_kits.rs`.
// Plan-owned r3 I-3 / spec §12 Build impact (5): for each golden output
// (`k_golden_outputs()`), the guard's stripped text after `g_unstage1`:
// (i) each AT53 line put back to the text `chain_text::at53` printed at
// c2a004aa (same network, helper form where the line has no `--seeds`)
// must hash to the recorded base hash (proves only AT53 changed);
// (ii) the unreplaced text's SHA-256 is the new hash. Only hashes of
// outputs that print AT53 change; with S3_REHASH_WRITE=1 the new
// kits.json is written (same serializer as `fj3_capture_kit_base`).

/// `chain_text::at53` as it was at c2a004aa (identical at 3b84e918 and at
/// D 53b68195), copied verbatim from that commit's source.
fn s3_old_at53(network: &str, helper: bool) -> String {
    let (seeds_flag, seeds_gloss) = if helper {
        ("", "")
    } else {
        (
            " --seeds \"THEIR_SEEDS\"",
            "THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value: those this kit holds and any new seed of yours, or hot child's ms1 plate, that came with the new card, ",
        )
    };
    format!(
        "When a newer card for this set reaches you: 1. Run `mr verify NEW_CARD --card MR1_CARD --network {network}{seeds_flag} --keys THEIR_KIT_MK1_PLATES THEIR_KIT_SEAT_CHECKS`, with every card in this kit as `--card` (one `--card MR1_CARD` each, MR1_CARD one quoted value each, a chunked card's strings together), {seeds_gloss}THEIR_KIT_MK1_PLATES this kit's mk1 plates and those that came with the new card (one quoted value each), and, where the kit sheet that came with the new card gives this kit no `--seat-check` value, the `[fingerprint/path]xpub` record of each of your seats that a shape of the new card uses, at that seat's path on the new card (the \"seat @<i> (letter <L>): origin path\" line of that kit sheet): your signer's for a seat your seed fills, and the hot device's for the hot seat (one quoted value each), leaving `--keys` out when there is none, and THEIR_KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give and those the kit sheet that came with the new card gives, each with its flag: it must say the new card belongs to your set, and whether your seat is still live on it. 2. Put it in this kit, and keep this card too: late deposits can still arrive on it. 3. Tell the sender it is in your kit"
    )
}

#[test]
fn s3_kits_rehash() {
    const P: &str = "When a newer card for this set reaches you: ";
    let text = std::fs::read_to_string(k_base_file()).expect("kits.json");
    let mut base: serde_json::Value = serde_json::from_str(&text).expect("json");
    let (mut changed, mut unchanged, mut at53_lines) = (0usize, 0usize, 0usize);
    for (name, stripped, _) in k_golden_outputs() {
        let t = g_unstage1(&name, &stripped);
        let mut n = 0usize;
        let put_back: Vec<String> = t
            .split('\n')
            .map(|l| {
                let body = l.trim_start_matches(' ');
                if !body.starts_with(P) {
                    return l.to_owned();
                }
                n += 1;
                let indent = &l[..l.len() - body.len()];
                let net = body
                    .split("--network ")
                    .nth(1)
                    .and_then(|r| r.split_whitespace().next())
                    .expect("a network");
                let helper = !body.contains(" --seeds ");
                // The line is today's (C's) AT53, the spec's literal.
                let new = if helper {
                    crate::fj1_kits::at53_helper(net)
                } else {
                    crate::fj1_kits::at53(net)
                };
                assert_eq!(body, new, "{name}: an AT53 line is the new text");
                format!("{indent}{}", s3_old_at53(net, helper))
            })
            .collect();
        let recorded = base[name.as_str()]["sha256"]
            .as_str()
            .expect("sha256")
            .to_owned();
        assert_eq!(
            k_sha(&put_back.join("\n")),
            recorded,
            "{name}: with its {n} AT53 lines put back it is the base"
        );
        let new_sha = k_sha(&t);
        if n == 0 {
            assert_eq!(new_sha, recorded, "{name}: no AT53, no change");
            unchanged += 1;
        } else {
            assert_ne!(new_sha, recorded, "{name}");
            println!("S3 {name}: {n} AT53 lines: {recorded} -> {new_sha}");
            base[name.as_str()]["sha256"] = serde_json::json!(new_sha);
            changed += 1;
            at53_lines += n;
        }
    }
    println!("S3 hashes changed {changed}, unchanged {unchanged}, AT53 lines {at53_lines}");
    if std::env::var("S3_REHASH_WRITE").as_deref() == Ok("1") {
        std::fs::write(
            k_base_file(),
            serde_json::to_string_pretty(&base).expect("json") + "\n",
        )
        .expect("kits.json");
    }
}
