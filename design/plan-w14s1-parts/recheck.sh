grep -cF 'pub fn chain(root: &Xpriv, coin: u32, mask: u16) -> Result<Vec<ChainLink>, Error> {' crates/mr-codec/src/bip85.rs
grep -cF '            w.write_bits(0, 1); // the reserved floor flag' crates/mr-codec/src/header.rs
grep -cF 'pub fn t8_line(n: usize, net: &str) -> String {' crates/mr-codec/src/error.rs
grep -cF 'pub fn later_card_line(letters: &str) -> String {' crates/mr-codec/src/error.rs
grep -cF 'pub fn parse_root_letters(text: &str) -> Result<std::collections::BTreeSet<u8>, String> {' crates/mr-codec/src/chain_text.rs
grep -cF '    pub root_letters: Option<std::collections::BTreeSet<u8>>,' crates/mr-codec/src/app/request.rs
grep -cF '    pub successor_rehearsal: Vec<u8>,' crates/mr-codec/src/kits.rs
grep -cF '    let chain = chainrun::prelude(a, network, r)?;' crates/mr-codec/src/app/create.rs
grep -cF '    pub root_letters: Option<BTreeSet<u8>>,' crates/mr-cli/src/lost_or_stolen.rs
grep -cF 'fn fi_help_prints_the_thirteen_procedures_word_for_word() {' crates/mr-cli/tests/fi10_pointer.rs
grep -cF 'FOLD_J_PAGES = [' scripts/fold-i-clean-procedures.py
grep -cF 'fj1_guard.rs: %d values walk 2b' design/w14-tools/stage1rebase.py
