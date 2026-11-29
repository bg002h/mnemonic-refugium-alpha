//! `mr-sitting verify` after its start (spec §12): which block a typed plate
//! is (§12.2), the comparison (§12.3) and the verify code (§12.4). Writes
//! nothing (B38).

use crate::net::Ui;
use mr_codec::Network;
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::handback::{HandBack, Record};
use mr_codec::sitting::plan::{Make, Plan};
use zeroize::Zeroizing;

const ST_V_01: &str = "type the plate as recorded, from the steel or the paper: its 12 or 24 words or its ms1 string, then an empty line:";
const ST_V_09: &str = "mr-sitting: stopped: the plate was not checked";
const ROOT_TITLE: &str = "KEEP; DO NOT LOAD";

/// The block a plate may be.
#[derive(Clone, PartialEq, Eq)]
enum Block {
    /// `root <n>`.
    Root(u32),
    /// `key <L>`.
    Key(char),
    /// The phone wallet seed.
    Hot,
}

/// The selector of the arguments.
#[derive(Clone, Copy)]
pub enum Selector {
    /// `--root <n>`.
    Root(u32),
    /// `--key <L>`.
    Key(char),
    /// `--hot`.
    Hot,
}

/// Why `verify` ends: the text printed on stderr and the exit code.
pub struct Stop(pub String, pub u8);

fn letter_char(l: u8) -> char {
    char::from(b'A' + l)
}

/// ST-V-08: the selector names a block the hand-back lacks.
pub fn check_selector(h: &HandBack, sel: Option<Selector>) -> Result<(), Stop> {
    let lacks = |what: &str| Stop(format!("mr-sitting: this plan has no {what}"), 2);
    match sel {
        Some(Selector::Root(n)) if !h.roots.iter().any(|r| r.number == n) => {
            Err(lacks(&format!("root {n}")))
        }
        Some(Selector::Key(l)) if !h.keys.iter().any(|k| k.letter == l) => {
            Err(lacks(&format!("key {l}")))
        }
        Some(Selector::Hot) if h.hot.is_none() => Err(lacks("phone wallet seed")),
        _ => Ok(()),
    }
}

/// A key's plan block, when it is a grown key of root `n` by a creator.
fn grown_of(p: &Plan, l: char) -> Option<(u32, &mr_codec::sitting::plan::Key)> {
    p.keys.iter().find_map(|k| match k.make {
        Make::GrownRoot(n) if k.letter == Some(l) => Some((n, k)),
        _ => None,
    })
}

/// §12.2: a creator's grown key (no plate, §11.1) is no candidate.
fn is_candidate_key(p: &Plan, l: char) -> bool {
    !matches!(grown_of(p, l), Some((_, k)) if k.role == "creator")
}

/// `<block>` in ST-V-02's form.
fn block_name(p: &Plan, h: &HandBack, b: &Block) -> String {
    match b {
        Block::Root(n) => {
            let r = p.roots.iter().find(|r| r.number == *n);
            let (person, role) = r.map_or(("", ""), |r| (r.person.as_str(), r.role.as_str()));
            format!("root {n} ({person}, {role})")
        }
        Block::Key(l) => {
            let k = h.keys.iter().find(|k| k.letter == *l);
            let (person, role) = k.map_or(("", ""), |k| (k.person.as_str(), k.role.as_str()));
            format!("key {l} ({person}, {role})")
        }
        Block::Hot => format!(
            "the phone wallet seed ({})",
            p.hot.as_ref().map_or("", |x| x.holder.as_str())
        ),
    }
}

/// The selector's words, for ST-V-07.
fn selector_words(b: &Block) -> String {
    match b {
        Block::Root(n) => format!("--root {n}"),
        Block::Key(l) => format!("--key {l}"),
        Block::Hot => "--hot".to_owned(),
    }
}

/// §12.2: the candidates for a plate of `entropy`, in order.
fn candidates(p: &Plan, h: &HandBack, entropy: &[u8]) -> Vec<Block> {
    let letter = mr_codec::seeds::letter_of(entropy);
    let mut v = Vec::new();
    if letter == 0 && entropy.len() == 32 {
        let mask = mr_codec::seeds::mask_of(entropy);
        for r in &h.roots {
            let letters: Vec<String> = r.letters.iter().map(char::to_string).collect();
            if mr_codec::app::root::mask_of_letters(&letters) == mask {
                v.push(Block::Root(r.number));
            }
        }
    }
    let l = letter_char(letter);
    if h.keys.iter().any(|k| k.letter == l) && is_candidate_key(p, l) {
        v.push(Block::Key(l));
    }
    let hot_letter = h
        .hot
        .as_ref()
        .and_then(|x| x.word1.bytes().next())
        .map(|c| c - b'A');
    if hot_letter == Some(letter) {
        v.push(Block::Hot);
    }
    v
}

/// The comparison's passphrase questions and result.
struct Ask<'a> {
    ui: &'a mut dyn Ui,
}

impl Ask<'_> {
    /// ST-PL-15 / ST-PL-16 text answered; `None` at the end of input.
    fn pass(&mut self, text: &str) -> Option<Zeroizing<String>> {
        self.ui.say(text);
        self.ui.ask_hidden()
    }
}

fn seed_of(entropy: &[u8], pass: &str) -> Seed {
    Seed::from_entropy(SeedLanguage::English, entropy, pass).expect("a seed")
}

/// The fingerprint and the records of `entropy` with `pass`, at the paths of
/// `records` (a key block's).
fn records_of(
    entropy: &[u8],
    pass: &str,
    records: &[Record],
    network: Network,
) -> (String, Vec<Record>) {
    let seed = seed_of(entropy, pass);
    let fp = seed.master_fingerprint().to_string();
    let rs = records
        .iter()
        .map(|r| {
            let path = format!("m/{}", r.path);
            let xpub = path
                .parse()
                .ok()
                .and_then(|p| seed.xpub_at(&p, network).ok())
                .map_or_else(String::new, |x| x.to_string());
            Record {
                seat: r.seat,
                fingerprint: fp.clone(),
                path: r.path.clone(),
                xpub,
            }
        })
        .collect();
    (fp, rs)
}

/// Walk 2b for a root with `pass`: the child of `letter` and its index.
fn regrow(entropy: &[u8], pass: &str, letter: char, network: Network) -> (Zeroizing<Vec<u8>>, u32) {
    let e: Zeroizing<[u8; 32]> = Zeroizing::new(entropy.try_into().expect("a root's 32 bytes"));
    let master = mr_codec::root::root_master(&e, pass).expect("a root master");
    let link = mr_codec::bip85::grown(
        &master,
        mr_codec::root::coin(network),
        u8::try_from(u32::from(letter) - u32::from('A')).expect("a letter B to P"),
    )
    .expect("a letter's window holds it (walk 2b)");
    let ent = mr_codec::root::words_entropy(&link.words).expect("a child's words");
    (ent, link.index)
}

/// §12.1: the typed plate (ST-V-01 until it reads); `None` at the end of
/// input.
fn read_plate(ui: &mut dyn Ui) -> Option<Zeroizing<Vec<u8>>> {
    loop {
        ui.say(ST_V_01);
        let mut text = Zeroizing::new(String::new());
        ui.block(true);
        loop {
            let line = ui.ask_z()?;
            if line.trim().is_empty() {
                ui.block(false);
                break;
            }
            text.push_str(&line);
            text.push('\n');
        }
        match crate::brought::parse(&text) {
            Ok(e) => return Some(e),
            Err(r) => ui.say(&r.text()),
        }
    }
}

fn plate_letters_text(h: &HandBack, n: u32) -> String {
    let r = h.roots.iter().find(|r| r.number == n);
    match r {
        Some(r) if !r.letters.is_empty() => {
            let l: Vec<String> = r.letters.iter().map(char::to_string).collect();
            format!("names letters {}", l.join(", "))
        }
        _ => "names no letter".to_owned(),
    }
}

/// ST-V-04's text for a mismatch of `b`.
fn mismatch(p: &Plan, h: &HandBack, b: &Block, letter: char) -> String {
    let tail = "A forgotten passphrase cannot be rebuilt: the seat is lost and needs a new card";
    match b {
        Block::Key(l) => {
            let name = block_name(p, h, b);
            let regrow = match grown_of(p, *l) {
                Some((n, _)) => format!(
                    "if it still fails, the plate may be mis-engraved: the creator regrows seed {l} from root {n}'s plate with mr-sitting child (with seed {l}'s own passphrase, if it has one), engraves and checks a fresh plate, and destroys this one"
                ),
                None => format!(
                    "if it still fails, this plate does not restore seed {l}, and no other plate rebuilds it"
                ),
            };
            format!(
                "this plate has letter {letter}; {name} does not match it: a wrong passphrase, or another set's seed {l}. Next: (1) type the plate again from the steel; (2) check the passphrase; (3) {regrow}. {tail}"
            )
        }
        Block::Root(n) => format!(
            "this plate has letter A and {}; root {n} does not match it: a wrong passphrase (the root's, or a grown seed's own), or another set's root. Next: (1) type the plate again from the steel; (2) check the passphrases; (3) if it still fails, this plate does not restore root {n}'s seeds",
            plate_letters_text(h, *n)
        ),
        Block::Hot => format!(
            "this plate has letter {letter}; the phone wallet seed does not match it: a wrong passphrase, or another set's seed. Next: (1) type the plate again from the steel; (2) check the passphrase"
        ),
    }
}

/// Runs `verify` after its start: the plate, the block, the comparison.
/// `Ok(code)`: the result was printed; `Err`: a refusal to print.
pub fn run(
    p: &Plan,
    h: &HandBack,
    sel: Option<Selector>,
    ui: &mut dyn Ui,
) -> Result<(u8, String), Stop> {
    let network: Network = p.network.parse().expect("the plan's network is valid");
    let Some(typed) = read_plate(ui) else {
        return Err(Stop(ST_V_09.into(), 1));
    };
    let letter = mr_codec::seeds::letter_of(&typed);
    let lc = letter_char(letter);
    let cands = candidates(p, h, &typed);
    if cands.is_empty() {
        return Err(Stop(
            format!("this plate's letter, {lc}, is on no plate of this plan"),
            1,
        ));
    }
    let as_block = |s: Selector| match s {
        Selector::Root(n) => Block::Root(n),
        Selector::Key(l) => Block::Key(l),
        Selector::Hot => Block::Hot,
    };
    let block = match sel.map(as_block) {
        Some(b) if !cands.contains(&b) => {
            return Err(Stop(
                format!(
                    "you named {}; this plate has letter {lc}",
                    block_name(p, h, &b)
                ),
                1,
            ));
        }
        Some(b) => b,
        None if cands.len() > 1 => {
            let names: Vec<String> = cands.iter().map(|b| block_name(p, h, b)).collect();
            let (last, init) = names.split_last().expect("two candidates");
            let list = format!("{} or {last}", init.join(", "));
            let sels: Vec<String> = cands.iter().map(selector_words).collect();
            return Err(Stop(
                format!(
                    "mr-sitting: this plate could be {list}: run again with one of {}; the one that exits 0 is this plate's",
                    sels.join(", ")
                ),
                2,
            ));
        }
        None => cands[0].clone(),
    };
    let mut ask = Ask { ui };
    let stopped = || Stop(ST_V_09.into(), 1);
    let (matched, title, id, fp_field) = match &block {
        Block::Key(l) => {
            let key = h.keys.iter().find(|k| k.letter == *l).expect("a candidate");
            let name = grown_of(p, *l).map_or_else(
                || format!("Seed {l} ({}, {})", key.person, key.role),
                |(n, _)| {
                    format!(
                        "Seed {l} ({}, {}), grown from root {n}",
                        key.person, key.role
                    )
                },
            );
            let asks = match grown_of(p, *l) {
                None => true,
                Some((n, k)) => root_asks(p, n, k),
            };
            let pass = if asks {
                ask.pass(&format!(
                    "{name}: its passphrase, as {} types it to sign (empty for none; not shown):",
                    key.person
                ))
                .ok_or_else(stopped)?
            } else {
                Zeroizing::new(String::new())
            };
            let (fp, rs) = records_of(&typed, &pass, &key.records, network);
            (
                fp == key.fingerprint && rs == key.records,
                format!("SEED {l}"),
                format!("key {l}"),
                key.fingerprint.clone(),
            )
        }
        Block::Root(n) => {
            let root = h
                .roots
                .iter()
                .find(|r| r.number == *n)
                .expect("a candidate");
            let proot = p.roots.iter().find(|r| r.number == *n).expect("plan root");
            let rname = format!("Root {n} ({}, {})", proot.person, proot.role);
            let rpass = ask
                .pass(&format!(
                    "{rname}: its passphrase, as {} types it to sign (empty for none; not shown):",
                    proot.person
                ))
                .ok_or_else(stopped)?;
            let mut ok = true;
            for c in &root.children {
                let (ent, index) = regrow(&typed, &rpass, c.letter, network);
                let plan_key = grown_of(p, c.letter);
                let cpass = match plan_key {
                    Some((_, k)) if root_asks(p, *n, k) => {
                        let name = format!(
                            "Seed {} ({}, {}), grown from root {n}",
                            c.letter, k.person, k.role
                        );
                        ask.pass(&format!(
                            "{name}: its own passphrase, if it was given one (empty for none; not shown):"
                        ))
                        .ok_or_else(stopped)?
                    }
                    _ => Zeroizing::new(String::new()),
                };
                let records = h
                    .keys
                    .iter()
                    .find(|k| k.letter == c.letter)
                    .map(|k| k.records.clone())
                    .unwrap_or_default();
                let (fp, rs) = records_of(&ent, &cpass, &records, network);
                let want = h.keys.iter().find(|k| k.letter == c.letter);
                if index != c.index
                    || fp != c.fingerprint
                    || want.is_none_or(|k| k.fingerprint != fp || k.records != rs)
                {
                    ok = false;
                }
            }
            let fps: Vec<&str> = root
                .children
                .iter()
                .map(|c| c.fingerprint.as_str())
                .collect();
            (
                ok,
                ROOT_TITLE.to_owned(),
                format!("root {n}"),
                fps.join(","),
            )
        }
        Block::Hot => {
            let hot = h.hot.as_ref().expect("a candidate");
            let child = seed_of(&typed, "");
            let fp = child.master_fingerprint().to_string();
            let keys: Vec<String> = p
                .hot
                .as_ref()
                .map(|x| x.paths.as_slice())
                .unwrap_or_default()
                .iter()
                .map(|path| {
                    let x = path
                        .parse()
                        .ok()
                        .and_then(|q| child.xpub_at(&q, network).ok())
                        .map_or_else(String::new, |x| x.to_string());
                    format!("[{fp}/{}]{x}", path.strip_prefix("m/").unwrap_or(path))
                })
                .collect();
            let want_fp = hot
                .keys
                .first()
                .and_then(|k| k.strip_prefix('['))
                .and_then(|k| k.split('/').next())
                .unwrap_or_default()
                .to_owned();
            (
                keys == hot.keys,
                format!("HOT SEED {lc}"),
                "hot".to_owned(),
                want_fp,
            )
        }
    };
    if !matched {
        return Err(Stop(mismatch(p, h, &block, lc), 1));
    }
    // ST-V-02, ST-V-03: stdout, printed by the caller after the TUI is left.
    let out = format!(
        "plate {title} is {}: matches; its title must read \"{title}\"\nverify code {}\n",
        block_name(p, h, &block),
        mr_codec::sitting::verify_code(&h.plan_sha256, &id, &fp_field)
    );
    Ok((0, out))
}

/// §10: a grown key asks a passphrase when its role is `creator` and its
/// person is its root's person (or that person's emergency key).
fn root_asks(p: &Plan, n: u32, k: &mr_codec::sitting::plan::Key) -> bool {
    let root_person = p
        .roots
        .iter()
        .find(|r| r.number == n)
        .map_or("", |r| r.person.as_str());
    k.role == "creator"
        && (k.person == root_person || k.person == format!("{root_person}-emergency"))
}
