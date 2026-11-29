### 4.5 The mutations

Each is one line of `crates/*/src` (`path:line: old -> new`), applied alone
on the author's build (C's src, which is the final tree's), the rows that
name it run alone, each seen FAIL, then reverted. Measured by the sections'
authors (`design/plan-b2-parts/S1-report.md` to `S5-report.md`) and, for
the spec-reading tests, by the plan's author.

**S1** (items 1, 2, 3)

- **S1.M1** `crates/mr-codec/src/app/create/sibling.rs:1295`: ``and at each kit run {v} --digest {digest}` `` -> ``and run {v} --digest {digest}` ``
- **S1.M2** `sibling.rs:1295`: `the closing checklist below gives its holder` -> `the closing checklist gives its holder`
- **S1.M3** `sibling.rs:1295`: ``{v} --keys THEIR_KIT_PLATES THEIR_KIT_SEAT_CHECKS`, each`` -> ``{v} --keys THEIR_KIT_PLATES`, each``
- **S1.M4** `crates/mr-codec/src/app/create.rs:3881`: `"; heir {one}, whose card is sealed` -> `"; heir {one} whose card is sealed`
- **S1.M5** `create.rs:3885`: `mr_codec::seeds::and_list(more)` -> `mr_codec::seeds::and_list(&{ let mut m = more.to_vec(); m.sort(); m })` (the `--role` order against sorted order, E3's leg)
- **S1.M6** `crates/mr-codec/src/seating.rs:5934`: `if !seat_lines {` -> `if true {` (a seat held only by closed heirs loses its seat-line command, E4's leg)
- **S1.M7** `crates/mr-codec/src/chain_text.rs:265`: ``run `mr verify MR1_CARD --network {net} --digest {d}`, MR1_CARD the kit's copy of this addendum's`` -> ``run `mr verify --digest {d}`, MR1_CARD the kit's copy of this addendum's``
- **S1.M8** `chain_text.rs:276`: the same change in the successor's line
- No mutation kills `crates/mr-codec/src/kits.rs:3707`'s `if !holders.iter().any(|r| !closed(r)) {` (-> `if false {` survives every row): a seat whose seed only closed heirs hold never reaches `letters.unverified` (`seating.rs:5934` keeps it out, which S1.M6 pins), so the guard is defensive (§7).

**S2** (item 4)

- **S2.M1** `crates/mr-codec/src/chain_text.rs:216`: `format!("@{i}")` -> `format!("{i}")`
- **S2.M2** `chain_text.rs:214`: `"none".to_owned()` -> `"no seat".to_owned()`
- **S2.M3** `chain_text.rs:221`: `out when KIT_SEEDS is empty` -> `out when no seed is given`
- **S2.M4** `chain_text.rs:221`: ``--network {net} {chain}` with this`` -> ``--network {net}` with this`` (SH's step (1) then exits 1, a run)
- **S2.M5** `crates/mr-codec/src/app/create/chainrun.rs:1836`: `f != bitcoin` -> `f == bitcoin`
- **S2.M6** `chain_text.rs:209`: `None => ("", "", String::new()),` -> `None => ("\"HOT_RECORD\" ", "", String::new()),`

**S3** (items 5, 11)

- **S3.M1** `crates/mr-codec/src/chain_text.rs:1323`: `with every mr1 card in this kit as` -> `with every card in this kit as`
- **S3.M2** `chain_text.rs:1323`: `and those kept with a card left out above` -> `and those kept with a card given above`
- **S3.M3** `crates/mr-codec/src/fold_j_pages.in:12`: ``your kit as `--card` except one a move marked`` -> ``your kit as `--card` except one a move named``
- **S3.M4** `crates/mr-codec/src/app/create/hotrun.rs:1562`: `if i.predecessor_unkeepable {` -> `if false {`
- **S3.M5** `crates/mr-codec/src/app/create/chainrun.rs:1495`: `.is_none();` -> `.is_some();` (the predecessor's xpub test)
- **S3.M6** `chain_text.rs:930`: ``give `--replace @{h} --hot-child {p}:{len}` for a new child`` -> ``give `--hot-child {p}:{len}` for a new child``
- **S3.M7** `chain_text.rs:1323`: ``Run `mr verify NEW_CARD --card MR1_CARD`` -> ``Run `mr verify NEW_CARD --cards MR1_CARD`` (kills `fj1_kit_at53_runs`, the re-quoted row, which the table does not hold: its test is unchanged and passes at RED)

**S4** (items 6, 7, 9, 10)

- **S4.M1** `crates/mr-codec/src/error.rs:85`: ``md refuses `mr`'s `main`),`` -> ``md refuses `main`),``
- **S4.M2** `crates/mr-codec/src/app/create/uprun.rs:209`: `` `--origin-fingerprint 00000000` `` -> `` `--origin-fingerprint FP` ``
- **S4.M3** `crates/mr-codec/src/upgrade.rs:904`: `.any(|l| l.starts_with("record ") || l.starts_with("plate "));` -> `.any(|l| l.starts_with("record "));` (the plate leg)
- **S4.M4** `upgrade.rs:930`: `(None, _) if (searched || !bindings) && from_keys => {` -> `(None, _) if (searched || !bindings) && false => {`
- **S4.M5** `upgrade.rs:934`: `(None, _) if from_keys => format!(` -> `(None, _) if false => format!(`
- **S4.M6** `upgrade.rs:904`: `.any(|l| l.starts_with("record ") || l.starts_with("plate "));` -> `.any(|_| true);` (the fully keyed leg, the disagreeing one)
- **S4.M7** `crates/mr-codec/src/handout.rs:1469` (in `literal_simplify`): `k: k - m,` -> `k,`
- r3 I-3 (c): `upgrade.rs:907`'s `crate::error::SEAT_KEY_POINTER` written as its literal fails `fi_every_printed_pointer_names_a_section` (`fi10_pointer.rs:487`, left 3, right 2); not a table row (the test is unchanged).

**S5** (items 8, 12)

- **S5.M1** `crates/mr-codec/src/plates.rs:1989`: `Some(0) =>` -> `Some(7) =>` (in `create_coin_lead`)
- **S5.M2** `plates.rs:1991`: `and a mainnet tip in` -> `and a tip in`
- **S5.M3** `plates.rs:1996`: `and that \` -> `\`
- **S5.M4** `plates.rs:2010`: `Some(0) =>` -> `Some(7) =>` (in `hot_key_coin_remedy`)
- **S5.M5** `plates.rs:2019`: `again on it and rerun` -> `again and rerun`
- **S5.M6** `crates/mr-codec/src/app/create/hotrun.rs:830`: `true)?` -> `false)?`
- **S5.M7** `crates/mr-codec/src/hotrecord.rs:262`: `crate::plates::coin_of(&r.path)` -> `Some(1)`
- **S5.M8** `crates/mr-codec/src/app/create.rs:1262`: `create_coin_lead(coin_lead)` -> `create_coin_lead(Some(1))` (review r2 N-1's argument)
- **S5.M9** `crates/mr-codec/src/kits.rs:60`: `` and in its holder's `--role`` `` removed
