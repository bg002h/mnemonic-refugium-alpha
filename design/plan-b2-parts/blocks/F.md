#### Edit F1: `crates/mr-codec/src/chain_text.rs` (replace)

````
    let _ = fp_seats;
````

````
````

#### Edit F2: `crates/mr-codec/src/chain_text.rs` (replace)

````
    format!(
        "no address is printed for this card yet. Once every holder has told you that `mr verify --digest {d}` passed at their kit (mailing the card is not enough), take addresses with `mr address {} --network {net} {}--epoch E --slot S --index I --seeds \"KIT_SEEDS\" --keys KIT_PLATES {record}KIT_SEAT_CHECKS --kits-updated {d} --height H --time T {}`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each{hot_ms1}), KIT_PLATES this kit's mk1 plates, {hot_clause}and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--keys` out when this kit holds no plate and no record, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)",
        card_strings.join(" "),
        shape_flag(shape),
        chain_cards(chain_cards_given),
````

````
    // <FP_SEATS> (mr-batch-2 item (4)): "@0", "@0 and @2", "@0, @1 and @2",
    // or "none".
    let fp_seats = if fp_seats.is_empty() {
        "none".to_owned()
    } else {
        crate::seeds::and_list(&fp_seats.iter().map(|i| format!("@{i}")).collect::<Vec<_>>())
    };
    let card = card_strings.join(" ");
    let chain = chain_cards(chain_cards_given);
    format!(
        "no address is printed for this card yet. Once every holder has told you that `mr verify --digest {d}` passed at their kit (mailing the card is not enough), take addresses with `mr address {card} --network {net} {}--epoch E --slot S --index I --seeds \"KIT_SEEDS\" --keys KIT_PLATES {record}KIT_SEAT_CHECKS --kits-updated {d} --height H --time T {chain}`, E and S from `mr current`, I the next unused index, KIT_SEEDS this kit's seeds (words or ms1 plates, one quoted value each{hot_ms1}), KIT_PLATES this kit's mk1 plates, {hot_clause}and KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag, leaving `--seeds \"KIT_SEEDS\"` out when KIT_SEEDS is empty (this kit holds no seed, or only seeds with a passphrase, below) and `--keys` out when it holds no plate and no record; a seed with a passphrase cannot be given here (`mr address` takes no passphrase yet): leave it out of KIT_SEEDS; the seats whose master fingerprint this card declares, where a record's passphrase is checked, are {fp_seats}; for each seat with that seed's letter and, where that seed is the hot child's parent and this kit holds no hot child's ms1 plate, for the hot seat: if it is not among them, take no address here with that seed, since nothing checks its passphrase and `mr address` takes none yet; otherwise add \"SEAT=RECORD\" to `--keys`, SEAT the seat (`@0`, `@1`, …) and RECORD the `[fingerprint/path]xpub` record its signer, or for the hot seat the hot device, exports at the seat's origin path (for the hot seat in place of \"HOT_RECORD\"), then run `mr verify {card} --network {net} {chain}` with this command's `--seeds` and `--keys`, which must say \"verify: passed\" (a record it refuses for its fingerprint was exported with a wrong passphrase or from another wallet: export it again), and add `--seat-check SEAT=sc:X` for each such seat, X from that run's \"record K → seat SEAT, sc:X\" line; this command then refuses, exit 1, naming one such seat and printing the `mk encode` command that mints its mk1 plate: run that, give the plate in place of that seat's \"SEAT=RECORD\", and run this command again until it prints the address; keep none of these with this kit's seeds once the addresses are taken, where H and T are the tip's block height and median time past when you run it (`blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)",
        shape_flag(shape),
````

