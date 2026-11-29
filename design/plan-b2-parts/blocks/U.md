#### Edit U1: `crates/mr-codec/src/app/create/uprun.rs` (replace)

````
                    "KEY its mk1 plate or the record its signer exports at {}, written `[00000000/{path}]XPUB` with 00000000 in place of its fingerprint, as the md1 declares",
````

````
                    "KEY its mk1 plate minted with `--origin-fingerprint 00000000`, or the record `[00000000/{path}]XPUB`, XPUB the xpub its signer exports at {} or its mk1 plate carries, written with 00000000 in place of its fingerprint, as the md1 declares",
````

#### Edit U2: `crates/mr-codec/src/error.rs` (replace)

````
     TEMPLATE the template `md inspect MD1_STRINGS` prints with each
     `@i` followed by its origin path without `m/`
````

````
     NETWORK `mainnet`, `testnet`, `signet` or `regtest` (md's names:
     md refuses `mr`'s `main`), TEMPLATE the template
     `md inspect MD1_STRINGS` prints with each `@i` followed by its
     origin path without `m/`
````

#### Edit U3: `crates/mr-codec/src/upgrade.rs` (replace)

````
    );
    let fix = match (&witnessed, w) {
````

````
    );
    // A seat's key from `--keys` (its label "record …" or "plate …"): the
    // export may be another key, such as one made without the wallet's
    // passphrase (spec §7 `upgrade`, mr-batch-2 item (9)).
    let from_keys = labels
        .iter()
        .any(|l| l.starts_with("record ") || l.starts_with("plate "));
    let check_keys = format!(
        "check that `--keys` holds this wallet's keys (an export made without the wallet's passphrase, or with a wrong one, is another key: {})",
        crate::error::SEAT_KEY_POINTER
    );
    let fix = match (&witnessed, w) {
````

#### Edit U4: `crates/mr-codec/src/upgrade.rs` (replace)

````
        (None, _) if searched || !bindings => NEW_ACCOUNT.to_owned(),
````

````
        (None, _) if (searched || !bindings) && from_keys => {
            format!("{check_keys}; if it does, {NEW_ACCOUNT}")
        }
        (None, _) if searched || !bindings => NEW_ACCOUNT.to_owned(),
        (None, _) if from_keys => format!(
            "{unsearched}: {check_keys} and its `@i=` bindings; if they are right, {NEW_ACCOUNT}"
        ),
````

