#### Edit W1: `crates/mr-cli/src/child.rs` (replace)

````
use mr_codec::bip85::{ChainLink, chain};
````

````
use mr_codec::bip85::{ChainLink, grown};
````

#### Edit W2: `crates/mr-cli/src/child.rs` (replace)

````
    let links = chain(&master, c, mask)?;
````

````
    // Walk 2b, one letter at a time (spec §5c *Walk 2b*; §7 `mr child`):
    // every mask letter's child, so the fact "its fingerprint is this root's
    // child <M>" reads the whole mask.
    let links: Vec<ChainLink> = (1..=15u8)
        .filter(|l| mask & (1 << (15 - l)) != 0)
        .map(|l| grown(&master, c, l))
        .collect::<Result<_, _>>()?;
````

#### Edit W3: `crates/mr-cli/tests/fi10_pointer.rs` (replace)

````
    for link in mr_codec::bip85::chain(&x, coin(Network::Main), FX1.mask).expect("chain") {
````

````
    for link in (1..=15u8)
        .filter(|l| FX1.mask & (1 << (15 - l)) != 0)
        .map(|l| mr_codec::bip85::grown(&x, coin(Network::Main), l).expect("walk 2b"))
    {
````

#### Edit W4: `crates/mr-cli/tests/fi3_root_child.rs` (replace)

````
use mr_codec::bip85::{ChainLink, chain};
````

````
use mr_codec::bip85::{ChainLink, grown};
````

#### Edit W5: `crates/mr-cli/tests/fi3_root_child.rs` (replace)

````
/// A fixture root's chain on `network` with `pass`.
fn links(r: &FixtureRoot, network: Network, pass: &str) -> Vec<ChainLink> {
    let e = read_root(1, r.words).expect("fixture root");
    chain(
        &root_master(&e, pass).expect("master"),
        coin(network),
        r.mask,
    )
    .expect("chain")
````

````
/// A fixture root's children on `network` with `pass`: walk 2b, one per
/// mask letter (spec §5c *Walk 2b*).
fn links(r: &FixtureRoot, network: Network, pass: &str) -> Vec<ChainLink> {
    let e = read_root(1, r.words).expect("fixture root");
    let x = root_master(&e, pass).expect("master");
    (1..=15u8)
        .filter(|l| r.mask & (1 << (15 - l)) != 0)
        .map(|l| grown(&x, coin(network), l).expect("walk 2b"))
        .collect()
````

#### Edit W6: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    mr_codec::bip85::chain(&x, coin(net), r.mask)
        .expect("its chain")
        .iter()
        .find(|k| k.letter == l as u8 - b'A')
        .expect("a mask letter")
````

````
    let n = l as u8 - b'A';
    assert!(r.mask & (1 << (15 - n)) != 0, "a mask letter");
    mr_codec::bip85::grown(&x, coin(net), n)
        .expect("walk 2b")
````

#### Edit W7: `crates/mr-cli/tests/fj2_common/mod.rs` (replace)

````
    let links = mr_codec::bip85::chain(&x, mr_codec::root::coin(NET), mask).expect("its chain");
    let link = links
        .iter()
        .find(|k| k.letter == l as u8 - b'A')
        .expect("a mask letter");
````

````
    let n = l as u8 - b'A';
    assert!(mask & (1 << (15 - n)) != 0, "a mask letter");
    let link = mr_codec::bip85::grown(&x, mr_codec::root::coin(NET), n).expect("walk 2b");
````

#### Edit W8: `crates/mr-cli/tests/fj2_common/mod.rs` (replace)

````
    mr_codec::bip85::chain(&x, mr_codec::root::coin(NET), r.mask)
        .expect("its chain")
        .iter()
        .find(|k| k.letter == l as u8 - b'A')
        .expect("a mask letter")
````

````
    let n = l as u8 - b'A';
    assert!(r.mask & (1 << (15 - n)) != 0, "a mask letter");
    mr_codec::bip85::grown(&x, mr_codec::root::coin(NET), n)
        .expect("walk 2b")
````

#### Edit W9: `crates/mr-cli/tests/root_fixtures/mod.rs` (replace)

````
/// Root `r`'s child `letter` on `network`'s chain, the root read with
/// `passphrase`, loaded on a signer with `signer_passphrase`.
````

````
/// Root `r`'s child `letter` on `network` (walk 2b, spec §5c), the root read
/// with `passphrase`, loaded on a signer with `signer_passphrase`.
````

#### Edit W10: `crates/mr-cli/tests/root_fixtures/mod.rs` (replace)

````
    let links =
        mr_codec::bip85::chain(&x, mr_codec::root::coin(network), r.mask).expect("its chain");
    let l = links
        .iter()
        .find(|l| l.letter == letter as u8 - b'A')
        .expect("a mask letter");
````

````
    let n = letter as u8 - b'A';
    assert!(r.mask & (1 << (15 - n)) != 0, "a mask letter");
    let l = mr_codec::bip85::grown(&x, mr_codec::root::coin(network), n).expect("walk 2b");
````

#### Edit W11: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
use mr_codec::bip85::{ChainLink, chain};
````

````
use mr_codec::bip85::grown;
````

#### Edit W12: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    // The chain: each root's children.
    let c = coin(network);
    for r in roots.iter_mut() {
        let master = root_master(&r.entropy, &r.pass)?;
        let links: Vec<ChainLink> =
            chain(&master, c, r.mask).map_err(|e| Failure::from(e.for_root(r.n)))?;
        for l in links {
````

````
    // Walk 2b: each root's children, one mask letter at a time (spec §5c
    // *Walk 2b*).
    let c = coin(network);
    for r in roots.iter_mut() {
        let master = root_master(&r.entropy, &r.pass)?;
        for letter in (1..=15u8).filter(|l| r.mask & (1 << (15 - l)) != 0) {
            let l = grown(&master, c, letter).map_err(|e| Failure::from(e.for_root(r.n)))?;
````

#### Edit W13: `crates/mr-codec/src/bip85.rs` (replace)

````
/// Root mode's chain base (spec §5c *Root mode*, the chain: `BASE(coin) =
/// 270028 + 4096·coin`, *default*): the first index of coin 0's window.
pub const ROOT_CHAIN_BASE: u32 = 270_028;
/// The indexes of one coin's window (`BASE(coin) … BASE(coin) + 4095`).
pub const ROOT_WINDOW: u32 = 4096;

````

````
````

#### Edit W14: `crates/mr-codec/src/bip85.rs` (replace)

````
/// One link of a root's chain: the child for one mask letter.
````

````
/// One root child: the child walk 2b gives for one mask letter.
````

#### Edit W15: `crates/mr-codec/src/bip85.rs` (replace)

````
}

/// A root's chain (spec §5c *Root mode*): one link per letter of `mask`,
/// in order B … P.
pub fn chain(root: &Xpriv, coin: u32, mask: u16) -> Result<Vec<ChainLink>, Error> {
    chain_probe(root, coin, mask, ROOT_WINDOW, &|_| None)
}

/// A miss the chain's loop skips (spec §5c *Root mode*, the chain): an
/// invalid `k` (BIP-32 L81), or a child whose own BIP-39 seed gives an
/// invalid master key (BIP-32 L152).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainMiss {
    /// `k` is not a valid private key.
    KeyInvalid,
    /// The child's master key is invalid.
    MasterInvalid,
}

/// [`chain`] over a window of `window` indexes, with `miss(i)` naming an
/// index whose key or child master is to be read as invalid. Every build
/// calls it with [`ROOT_WINDOW`] and no miss; the probe lets a test reach
/// T3 and the two miss rules, neither of which occurs in practice.
#[doc(hidden)]
pub fn chain_probe(
    root: &Xpriv,
    coin: u32,
    mask: u16,
    window: u32,
    miss: &dyn Fn(u32) -> Option<ChainMiss>,
) -> Result<Vec<ChainLink>, Error> {
    if mask > 0x7fff || window == 0 {
        return Err(Error::Bip85(
            "a letter mask has 15 bits, B to P, and a window at least one index".into(),
        ));
    }
    let base = ROOT_WINDOW
        .checked_mul(coin)
        .and_then(|w| w.checked_add(ROOT_CHAIN_BASE))
        .filter(|b| b.checked_add(window).is_some_and(|e| e <= 1 << 31))
        .ok_or_else(|| Error::Bip85(format!("coin {coin} has no root window")))?;
    let last = base + window - 1;
    // prefix = root / 83696968' / 39' / 0' / 24'. An invalid prefix key
    // refuses the root (T3 class).
    let mut key = root.private_key;
    let mut code = Zeroizing::new(root.chain_code.to_bytes());
    for i in [BIP85_PURPOSE, APP_BIP39, LANGUAGE_ENGLISH, 24] {
        let (k, c) = ckd_hardened(&key, &code, i).ok_or_else(|| {
            Error::Bip85("the root's chain prefix key is invalid (BIP-32)".into())
        })?;
        key.non_secure_erase();
        key = k;
        code = c;
    }
    let mut out = Vec::new();
    let mut i = base;
    for l in 1..=15u8 {
        if mask & (1 << (15 - l)) == 0 {
            continue;
        }
        loop {
            if i > last {
                key.non_secure_erase();
                return Err(Error::RootChainExhausted {
                    root: 1,
                    last,
                    letter: crate::header::letter_char(l),
                });
            }
            let index = i;
            i += 1;
            let injected = miss(index);
            // A miss: k invalid (BIP-32 L81) ...
            if injected == Some(ChainMiss::KeyInvalid) {
                continue;
            }
            let Some((mut k, _)) = ckd_hardened(&key, &code, index) else {
                continue;
            };
            let mut engine = hmac::HmacEngine::<sha512::Hash>::new(HMAC_KEY);
            engine.input(&k.secret_bytes());
            k.non_secure_erase();
            let ent =
                Zeroizing::new(hmac::Hmac::<sha512::Hash>::from_engine(engine).to_byte_array());
            if ent[0] >> 4 != l {
                continue;
            }
            // ... or the child's own BIP-39 seed gives an invalid master
            // key (BIP-32 L152).
            if injected == Some(ChainMiss::MasterInvalid) {
                continue;
            }
            let Ok(child) = Seed::from_entropy(crate::seeds::SeedLanguage::English, &ent[..32], "")
            else {
                continue;
            };
            out.push(ChainLink {
                letter: l,
                index,
                words: child.words_text(),
                fingerprint: child.master_fingerprint(),
            });
            break;
        }
    }
    key.non_secure_erase();
    Ok(out)
````

````
````

#### Edit W16: `crates/mr-codec/src/bip85.rs` (replace)

````
    let _ = (root, coin, letter, window, miss);
    Err(Error::Bip85(
        "walk 2b is not built yet (W-14 stage 1 plan, step W)".into(),
    ))
````

````
    if coin > 1 {
        return Err(Error::GrownCoin(coin));
    }
    if !(1..=15).contains(&letter) || window == 0 {
        return Err(Error::Bip85(
            "a grown letter is B to P (1 to 15), and a window at least one index".into(),
        ));
    }
    let base = GROWN_BASE + GROWN_WINDOW * coin;
    let last = base
        .checked_add(window - 1)
        .filter(|e| *e < 1 << 31)
        .ok_or_else(|| Error::Bip85(format!("a window of {window} indexes passes 2^31")))?;
    // prefix = root / 83696968' / 39' / 0' / 24'. An invalid prefix key
    // refuses the root (T3g's class).
    let mut key = root.private_key;
    let mut code = Zeroizing::new(root.chain_code.to_bytes());
    for i in [BIP85_PURPOSE, APP_BIP39, LANGUAGE_ENGLISH, 24] {
        let (k, c) = ckd_hardened(&key, &code, i).ok_or_else(|| {
            Error::Bip85("the root's grown prefix key is invalid (BIP-32)".into())
        })?;
        key.non_secure_erase();
        key = k;
        code = c;
    }
    // Every letter's search starts at BASE(coin).
    for index in base..=last {
        let injected = miss(index);
        // A miss: k invalid (BIP-32 L81) ...
        if injected == Some(GrownMiss::KeyInvalid) {
            continue;
        }
        let Some((mut k, _)) = ckd_hardened(&key, &code, index) else {
            continue;
        };
        let mut engine = hmac::HmacEngine::<sha512::Hash>::new(HMAC_KEY);
        engine.input(&k.secret_bytes());
        k.non_secure_erase();
        let ent = Zeroizing::new(hmac::Hmac::<sha512::Hash>::from_engine(engine).to_byte_array());
        if ent[0] >> 4 != letter {
            continue;
        }
        // ... or the child's own BIP-39 seed gives an invalid master key
        // (BIP-32 L152).
        if injected == Some(GrownMiss::MasterInvalid) {
            continue;
        }
        let Ok(child) = Seed::from_entropy(crate::seeds::SeedLanguage::English, &ent[..32], "")
        else {
            continue;
        };
        key.non_secure_erase();
        return Ok(ChainLink {
            letter,
            index,
            words: child.words_text(),
            fingerprint: child.master_fingerprint(),
        });
    }
    key.non_secure_erase();
    Err(Error::GrownWindowExhausted {
        root: 1,
        last,
        letter: crate::header::letter_char(letter),
    })
````

#### Edit W17: `crates/mr-codec/src/bip85.rs` (replace)

````
    // Spec §5c, `chain()` unit vector (2): `abandon ×23 art`, mask 0.
    PublishedTail {
        name: "spec chain() vector (2), abandon x23 art",
````

````
    // Spec §5c, walk 2b unit vector (2): `abandon ×23 art`, mask 0.
    PublishedTail {
        name: "spec walk 2b vector (2), abandon x23 art",
````

#### Edit W18: `crates/mr-codec/src/error.rs` (replace)

````
    /// **T3** (spec §5c *Root mode*, the chain): no index of the window
    /// `BASE(coin) … BASE(coin) + 4095` gives the next mask letter.
    #[error("root {root}'s chain passes index {last} without letter {letter}")]
    RootChainExhausted {
        /// The root's position (`create`'s command-line position; 1 for
        /// `mr root` and `mr child`).
        root: usize,
        /// The window's last index, `BASE(coin) + 4095`.
        last: u32,
        /// The letter not found.
        letter: char,
    },

````

````
````

#### Edit W19: `crates/mr-codec/src/error.rs` (replace)

````
            Error::RootChainExhausted { last, letter, .. } => Error::RootChainExhausted {
                root: n,
                last,
                letter,
            },
````

````
````

#### Edit W20: `crates/mr-codec/src/root.rs` (replace)

````
/// The chain's coin for `network` (spec §5c: "coin 0 mainnet, 1
/// signet/test/regtest").
````

````
/// Walk 2b's coin for `network` (spec §5c *Walk 2b*: coin 0 for mainnet,
/// coin 1 for signet, testnet and regtest).
````

#### Edit W21: `crates/mr-codec/src/root.rs` (replace)

````
    crate::bip85::ROOT_CHAIN_BASE + crate::bip85::ROOT_WINDOW * coin
````

````
    crate::bip85::GROWN_BASE + crate::bip85::GROWN_WINDOW * coin
````

#### Edit W22: `crates/mr-codec/tests/m9_guard.rs` (replace)

````
        Error::RootChainExhausted {
            root: 1,
            last: 274_219,
            letter: 'D',
        },
````

````
````

