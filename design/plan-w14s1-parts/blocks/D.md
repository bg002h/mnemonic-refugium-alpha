#### Edit D1: `crates/mr-cli/src/create.rs` (replace)

````
            root_letters: take(root_letters),
````

````
            root_letters: take(root_letters)
                .map(|l| vec![(None, l)])
                .unwrap_or_default(),
            grown: Vec::new(),
````

#### Edit D2: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
    let root_made = root_made(a.root_letters.as_ref(), &all, &chain)?;
````

````
    let union: Option<BTreeSet<u8>> = (!a.root_letters.is_empty()).then(|| {
        a.root_letters
            .iter()
            .flat_map(|(_, l)| l.iter().copied())
            .collect()
    });
    let root_made = root_made(union.as_ref(), &all, &chain)?;
````

#### Edit D3: `crates/mr-codec/src/app/create/chainrun.rs` (replace)

````
            &ls.iter().copied().collect::<Vec<u8>>(),
````

````
            &chain_text::RootLetters::One(ls.clone()),
````

#### Edit D4: `crates/mr-codec/src/app/create/rootrun.rs` (replace)

````
    if a.supersedes.is_some() && a.root_letters.is_none() {
````

````
    if a.supersedes.is_some() && a.root_letters.is_empty() {
````

#### Edit D5: `crates/mr-codec/src/app/request.rs` (replace)

````
    /// The letters of the root-made seats on a later card (`--root-letters`): letters B … P, each once.
    pub root_letters: Option<std::collections::BTreeSet<u8>>,
````

````
    /// The values of `--root-letters` on a later card, as parsed, one entry
    /// per value in command-line order: `None` for the bare list, `Some(n)`
    /// for `<n>:`, with its letters B … P (1 … 15), each once; empty when
    /// not given (spec §5e *Root-made seats: `--root-letters`*; W-14 stage
    /// 1).
    pub root_letters: Vec<(Option<usize>, std::collections::BTreeSet<u8>)>,
    /// The values of `--grown` on a later card, one entry per value; empty
    /// when not given (spec §5e *`--grown none`*; W-14 stage 1).
    pub grown: Vec<mr_codec::chain_text::GrownValue>,
````

#### Edit D6: `crates/mr-codec/src/app/request.rs` (replace)

````
            root_letters: Default::default(),
````

````
            root_letters: Default::default(),
            grown: Default::default(),
````

#### Edit D7: `crates/mr-codec/src/bip85.rs` (replace)

````

/// One link of a root's chain: the child for one mask letter.
````

````

/// Walk 2b's base (spec §5c *Root mode*, *Walk 2b*: `GROWN_BASE = 270028`,
/// mr's purpose number): the first index of coin 0's window.
pub const GROWN_BASE: u32 = 270_028;
/// The indexes of one coin's window (`BASE(coin) … BASE(coin) + 4095`,
/// `BASE(coin) = GROWN_BASE + GROWN_WINDOW·coin`).
pub const GROWN_WINDOW: u32 = 4096;

/// One link of a root's chain: the child for one mask letter.
````

#### Edit D8: `crates/mr-codec/src/bip85.rs` (replace)

````

/// BIP-32's hardened private child `i` of (`key`, `code`), or `None` when
````

````

/// Walk 2b (spec §5c *Root mode*, *Walk 2b*): the root's child for one
/// letter `letter` (1 = B … 15 = P) on `coin`, the first index from
/// `BASE(coin)` whose child has that letter. Every letter's search starts at
/// `BASE(coin)`, so the letters of one root share no counter. G18 for a coin
/// above 1; T3g when no index of the window has the letter.
pub fn grown(root: &Xpriv, coin: u32, letter: u8) -> Result<ChainLink, Error> {
    grown_probe(root, coin, letter, GROWN_WINDOW, &|_| None)
}

/// A miss walk 2b's loop skips (spec §5c *Root mode*, *Walk 2b*): an invalid
/// `k` (BIP-32 L81), or a child whose own BIP-39 seed gives an invalid
/// master key (BIP-32 L152). A miss spends its index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrownMiss {
    /// `k` is not a valid private key.
    KeyInvalid,
    /// The child's master key is invalid.
    MasterInvalid,
}

/// [`grown`] over a window of `window` indexes, with `miss(i)` naming an
/// index whose key or child master is to be read as invalid. Every build
/// calls it with [`GROWN_WINDOW`] and no miss; the probe lets a test reach
/// T3g and the two miss rules, neither of which occurs in practice. A letter
/// outside 1 … 15 or a window of 0 is refused (`Error::Bip85`).
#[doc(hidden)]
pub fn grown_probe(
    root: &Xpriv,
    coin: u32,
    letter: u8,
    window: u32,
    miss: &dyn Fn(u32) -> Option<GrownMiss>,
) -> Result<ChainLink, Error> {
    let _ = (root, coin, letter, window, miss);
    Err(Error::Bip85(
        "walk 2b is not built yet (W-14 stage 1 plan, step W)".into(),
    ))
}

/// BIP-32's hardened private child `i` of (`key`, `code`), or `None` when
````

#### Edit D9: `crates/mr-codec/src/chain_text.rs` (replace)

````
/// **AT26b** (spec §5e *Root-made seats*, "Printed back"): `root_letters`
/// the run's `--root-letters` (printed as part 1b prints it), `seats` every
/// root-made seat, ascending ("none" when empty).
pub fn at26b(root_letters: &[u8], seats: &[u8]) -> String {
    let list = letters_csv(root_letters);
````

````
/// **AT26b** (spec §5e *Root-made seats*, "Printed back"): `values` the
/// run's `--root-letters` values (their union printed as part 1b prints
/// it), `seats` every root-made seat, ascending ("none" when empty).
pub fn at26b(values: &RootLetters, seats: &[u8]) -> String {
    let list = letters_csv(&values.union().into_iter().collect::<Vec<u8>>());
````

#### Edit D10: `crates/mr-codec/src/chain_text.rs` (replace)

````

// ---- fold J slice J3: AT47 ----
````

````

/// The run's `--root-letters` values, read together (spec §5e *Root-made
/// seats: `--root-letters`*; W-14 stage 1): one bare list (a set with one
/// root, its root 1), or one value per root, by root number (a lone `1:`
/// value is a one-root set's).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RootLetters {
    /// One bare list.
    One(std::collections::BTreeSet<u8>),
    /// `<n>:` values, by `n`.
    PerRoot(std::collections::BTreeMap<usize, std::collections::BTreeSet<u8>>),
}

impl RootLetters {
    /// Every letter of every value: what fold J's `--root-letters` was, and
    /// what every rule that reads "`--root-letters`" reads (spec §5e).
    pub fn union(&self) -> std::collections::BTreeSet<u8> {
        match self {
            RootLetters::One(l) => l.clone(),
            RootLetters::PerRoot(m) => m.values().flatten().copied().collect(),
        }
    }

    /// Each root and its letters, ascending root number: the bare list is
    /// root 1's (spec §5e: "the bare list's root is root 1").
    pub fn roots(&self) -> Vec<(usize, std::collections::BTreeSet<u8>)> {
        match self {
            RootLetters::One(l) => vec![(1, l.clone())],
            RootLetters::PerRoot(m) => m.iter().map(|(n, l)| (*n, l.clone())).collect(),
        }
    }

    /// Each value as part 1b prints it (spec §5e *The new-root form*, part
    /// 1b): the bare list, or the `<n>:` values in ascending `n`, each as
    /// given (a lone `1:` value keeps its `1:`), its letters as
    /// [`letters_csv`] prints them.
    pub fn values(&self) -> Vec<String> {
        match self {
            RootLetters::One(l) => vec![letters_csv(&l.iter().copied().collect::<Vec<u8>>())],
            RootLetters::PerRoot(m) => m
                .iter()
                .map(|(n, l)| {
                    format!(
                        "{n}:{}",
                        letters_csv(&l.iter().copied().collect::<Vec<u8>>())
                    )
                })
                .collect(),
        }
    }

    /// The values as flags, "--root-letters \<value\>" each, joined by
    /// spaces ("--root-letters 1:B,D --root-letters 2:E"): AT26b's and
    /// G31's \<flags\>.
    pub fn flags(&self) -> String {
        self.values()
            .iter()
            .map(|v| format!("--root-letters {v}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// `--grown`'s value (spec §5e *`--grown none`*; W-14 stage 1): the one
/// value this stage takes, `none` (W-14 stage 5 adds a grown seed's pair).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrownValue {
    /// `none`: no seed of this set is grown from another seat's seed.
    None,
}

// ---- fold J slice J3: AT47 ----
````

#### Edit D11: `crates/mr-codec/src/error.rs` (replace)

````

    /// **T4** (spec §5c *Root mode*, the root): a root whose letter is not
````

````

    /// **T3g** (spec §5c *Root mode*, *Walk 2b*): no index of the window
    /// `BASE(coin) … BASE(coin) + 4095` gives the letter.
    #[error("root {root}'s grown window passes index {last} without letter {letter}")]
    GrownWindowExhausted {
        /// The root's position (`create`'s command-line position; 1 for
        /// `mr root` and `mr child`).
        root: usize,
        /// The window's last index, `BASE(coin) + 4095`.
        last: u32,
        /// The letter not found.
        letter: char,
    },

    /// **G18** (spec §5c *Root mode*, *Walk 2b*; codec only: `Network`
    /// gives coin 0 or 1, so no verb meets it): walk 2b on a coin above 1.
    #[error(
        "coin {0} has no grown window: mr grows seeds for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only"
    )]
    GrownCoin(u32),

    /// **T4** (spec §5c *Root mode*, the root): a root whose letter is not
````

#### Edit D12: `crates/mr-codec/src/error.rs` (replace)

````
            Error::RootChainExhausted { last, letter, .. } => Error::RootChainExhausted {
````

````
            Error::RootChainExhausted { last, letter, .. } => Error::RootChainExhausted {
                root: n,
                last,
                letter,
            },
            Error::GrownWindowExhausted { last, letter, .. } => Error::GrownWindowExhausted {
````

#### Edit D13: `crates/mr-codec/tests/m9_guard.rs` (replace)

````
        },
        Error::RootLetter {
````

````
        },
        Error::GrownWindowExhausted {
            root: 1,
            last: 274_219,
            letter: 'D',
        },
        Error::GrownCoin(2),
        Error::RootLetter {
````

