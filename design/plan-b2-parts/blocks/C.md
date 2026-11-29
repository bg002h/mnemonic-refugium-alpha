#### Edit C1: `crates/mr-codec/src/handout.rs` (replace)

````
/// words*; mr-batch-2 item (10)): the path in `count_words`' words, a
/// path that is one key reading "\<L\> alone".
pub fn row_path_words(c: crate::paths::Count, letters: &[u8], tip: Tip) -> String {
    use crate::paths::Count;
    let mut w = count_words(&c, letters, tip);
    if matches!(c, Count::Key(_)) {
        w.push_str(" alone");
    }
    w
````

````
/// words*; mr-batch-2 item (10), must-decide B2-MD3): the path simplified
/// first (`literal_simplify`), then a path that is one key reads
/// "\<L\> alone", one that needs nothing "anyone", and any other its
/// `count_words` (a `0` "nobody").
pub fn row_path_words(c: crate::paths::Count, letters: &[u8], tip: Tip) -> String {
    use crate::paths::Count;
    match literal_simplify(c) {
        Count::Key(k) => format!("{} alone", seat_letter(letters, k)),
        Count::Const(true) => "anyone".to_owned(),
        other => count_words(&other, letters, tip),
    }
}

/// [`summary_simplify`] without its first arm (a lock that `open` set is
/// kept: the row-paths line states locks in its own words), recursing into
/// itself (mr-batch-2 item (10)): a `1` folds as the summary folds it.
fn literal_simplify(c: crate::paths::Count) -> crate::paths::Count {
    use crate::paths::Count;
    match c {
        Count::And(subs) => {
            let mut rest: Vec<Count> = subs
                .into_iter()
                .map(literal_simplify)
                .filter(|x| !matches!(x, Count::Const(true)))
                .collect();
            match rest.len() {
                0 => Count::Const(true),
                1 => rest.remove(0),
                _ => Count::And(rest),
            }
        }
        Count::Or(subs) => {
            let subs: Vec<Count> = subs.into_iter().map(literal_simplify).collect();
            if subs.iter().any(|x| matches!(x, Count::Const(true))) {
                Count::Const(true)
            } else {
                Count::Or(subs)
            }
        }
        Count::Thresh { k, subs } => {
            let subs: Vec<Count> = subs.into_iter().map(literal_simplify).collect();
            let m = subs
                .iter()
                .filter(|x| matches!(x, Count::Const(true)))
                .count();
            if m >= k {
                return Count::Const(true);
            }
            let mut rest: Vec<Count> = subs
                .into_iter()
                .filter(|x| !matches!(x, Count::Const(true)))
                .collect();
            if rest.len() == 1 {
                rest.remove(0)
            } else {
                Count::Thresh {
                    k: k - m,
                    subs: rest,
                }
            }
        }
        other => other,
    }
````

#### Edit C2: `crates/mr-codec/src/plates.rs` (replace)

````
        Some(0) => "every key is at its seat's path on mainnet: rerun with `--network main`; ",
        _ => {
            "every key is at its seat's path on a test network: rerun with `--network signet`, \
             `--network testnet` or `--network regtest`; "
````

````
        Some(0) => {
            "every key is at its seat's path on mainnet: if this card is for mainnet, rerun with \
             `--network main` and a mainnet tip in `--height` and `--time`; if not, export each key \
             again at the seat's path this line names for it; "
        }
        _ => {
            "every key is at its seat's path on a test network: if this card is for one, rerun \
             with `--network signet`, `--network testnet` or `--network regtest` and that \
             network's tip in `--height` and `--time`; if not, export each key again at the \
             seat's path this line names for it; "
````

#### Edit C3: `crates/mr-codec/src/plates.rs` (replace)

````
    coin_remedy(coin)
````

````
    match coin {
        Some(0) => {
            "on mainnet: export the hot child's records again at the paths this line names for \
             them; if this card is for mainnet instead, export every key and every `--hot-key` \
             record again on mainnet and rerun with `--network main` and a mainnet tip in \
             `--height` and `--time`"
        }
        _ => {
            "on a test network: export the hot child's records again at the paths this line \
             names for them; if this card is for a test network instead, export every key and \
             every `--hot-key` record again on it and rerun with `--network signet`, `--network \
             testnet` or `--network regtest` and that network's tip in `--height` and `--time`"
        }
    }
````

