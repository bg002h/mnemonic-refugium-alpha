//! The library generator's session-made files (§T12.6, §T12.7): each case's
//! hand-back (a line-mode run with every pre-fill taken), the card minted
//! from it by `mr_codec::api::create` and the closing files.

use crate::net::Ui;
use crate::practice::{Case, Shape, Spec, values};
use mr_codec::seeds::{Seed, SeedLanguage};
use mr_codec::sitting::{closing, handback};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Line mode over nothing: every ask is an empty line, until the hand-back is
/// on disk (the session then stops at its next ask).
struct GenUi<'a> {
    hb: &'a Path,
    asked: usize,
}

impl Ui for GenUi<'_> {
    fn say(&mut self, _text: &str) {}
    fn ask(&mut self) -> Option<String> {
        self.asked += 1;
        if self.hb.exists() || self.asked > 20_000 {
            None
        } else {
            Some(String::new())
        }
    }
}

fn hex(b: &[u8]) -> String {
    use std::fmt::Write as _;
    b.iter().fold(String::new(), |mut s, x| {
        let _ = write!(s, "{x:02x}");
        s
    })
}

/// §T12.6: the least i in 0 to 15 at 24 words whose child's letter is neither
/// the parent's nor taken, for a `hot ?` case.
pub fn hot_index(sp: &Spec) -> Option<u32> {
    use mr_codec::header::ChildLength;
    if !sp.hot_query {
        return None;
    }
    let b = sp.blocks.iter().find(|b| b.label.starts_with("brought "))?;
    let (n, l) = b.words?;
    let words = values::brought_words(&b.label, n, l);
    let entropy = mr_codec::root::words_entropy(&words).expect("the brought words");
    let pass = if b.passphrase == Some(true) {
        values::passphrase(&b.label)
    } else {
        zeroize::Zeroizing::new(String::new())
    };
    let parent = Seed::from_entropy(SeedLanguage::English, &entropy, &pass).expect("a seed");
    let plan = mr_codec::sitting::plan::parse(sp.plan_text().as_bytes()).expect("the plan");
    let taken = crate::hot::taken(&plan, &[l]);
    (0..16).find(|i| {
        let c = parent
            .bip85_child(ChildLength::Words24, *i)
            .expect("a child");
        c.letter() != parent.letter() && !taken.contains(&c.letter())
    })
}

/// The hand-back a practice run of `case` writes, every pre-fill taken (line
/// mode), as the session wrote it.
fn run_session(case: Case) -> Vec<u8> {
    let name = case.name.clone();
    let dir = PathBuf::from(format!(
        "/dev/shm/mr-practice-gen-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    let folder = dir.join("practice");
    std::fs::create_dir_all(&folder).expect("make the generator's folder");
    let plan_bytes = case.plan.clone();
    let (run, folder) = crate::practice::start_case(case, Some(&folder))
        .unwrap_or_else(|r| panic!("case {name}: {}", r.0));
    let plan = mr_codec::sitting::plan::parse(&plan_bytes).expect("the plan");
    let hb = folder.join(run.file_name("handback"));
    let cin = folder.join(run.file_name("closing-in"));
    let cout = folder.join(run.file_name("closing-out"));
    let mut gen_ui = GenUi { hb: &hb, asked: 0 };
    let mut pui = crate::practice_ui::PracticeUi::new(&mut gen_ui, &run);
    let inp = crate::session::Inputs {
        plan: &plan,
        plan_sha256: hex(&Sha256::digest(&plan_bytes)),
        hand_back: &hb,
        networked: false,
        retest: None,
        network: plan.network.clone(),
        runtime: Some(dir.clone()),
        closing_in: Some(&cin),
        closing_out: Some(&cout),
        rng: crate::practice::rng,
        start_warnings: &[],
        locked: true,
        swaps: Path::new("/proc/swaps"),
        rename: &crate::session::os_rename,
        #[cfg(test)]
        hold: None,
    };
    let code = crate::session::run(inp, &mut pui);
    drop(pui);
    let bytes = std::fs::read(&hb)
        .unwrap_or_else(|e| panic!("case {name}: no hand-back (session exit {code}): {e}"));
    let _ = std::fs::remove_dir_all(&dir);
    bytes
}

/// `[fp/path]xpub` of the seed's key at seat `j`'s path (signet).
fn record_for(seed: &Seed, j: u32) -> String {
    let path = format!("270028h/1h/{j}h");
    let x = seed
        .xpub_at(
            &format!("m/{path}").parse().expect("a path"),
            mr_codec::Network::Signet,
        )
        .expect("derives");
    format!("[{}/{path}]{x}", seed.master_fingerprint())
}

fn seat_count(shape: Shape) -> u32 {
    match shape {
        Shape::Full => 7,
        Shape::Hotq => 5,
        Shape::C => 2,
    }
}

struct Minted {
    cards: Vec<String>,
    records: Vec<String>,
    args: Vec<String>,
}

/// The card of §T12.6's **Cards** rule for `sp`'s hand-back `h` (at `hb_path`).
fn mint(sp: &Spec, h: &handback::HandBack, hb_path: &Path) -> Minted {
    let n = seat_count(sp.shape);
    let mut seats: Vec<(char, String)> = Vec::new();
    let mut used: BTreeSet<char> = h.keys.iter().map(|k| k.letter).collect();
    if let Some(hot) = &h.hot {
        used.extend(hot.word1.chars());
    }
    let creator_in_plan = !matches!(sp.shape, Shape::Hotq | Shape::C);
    let mut extras: Vec<(u32, char, String)> = Vec::new();
    for j in 0..n {
        let found = h.keys.iter().find_map(|k| {
            k.records.iter().find(|r| r.seat == j).map(|r| {
                (
                    k.letter,
                    format!("[{}/{}]{}", r.fingerprint, r.path, r.xpub),
                )
            })
        });
        if let Some(f) = found {
            seats.push(f);
            continue;
        }
        let mut t = 0u32;
        let (seed, letter) = loop {
            let label = if t == 0 {
                format!("extra {j}")
            } else {
                format!("extra {j} {t}")
            };
            let seed = Seed::from_entropy(SeedLanguage::English, &values::bits(&label), "")
                .expect("a seed");
            let letter = char::from(b'A' + seed.letter());
            if !used.contains(&letter) {
                break (seed, letter);
            }
            t += 1;
        };
        used.insert(letter);
        let rec = record_for(&seed, j);
        extras.push((j, letter, rec.clone()));
        seats.push((letter, rec));
    }
    let template = format!(
        "wsh(sortedmulti(2,{}))",
        (0..n)
            .map(|j| format!("@{j}"))
            .collect::<Vec<_>>()
            .join(",")
    );
    let map: Vec<String> = seats.iter().map(|(l, _)| l.to_string()).collect();
    let mut a: Vec<String> = [
        "create",
        &template,
        "--network",
        "signet",
        "--height",
        "1000000",
        "--time",
        "1900000000",
        "--preset",
        "none",
        "--no-other-cards-on-these-paths",
        "--seat-map",
        &map.join(","),
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();
    a.insert(0, "mr".to_owned());
    if !h.roots.is_empty() {
        for s in [
            "--root-record",
            hb_path.to_str().expect("utf-8"),
            "--root-first-card",
            "--same-seed",
        ] {
            a.push(s.to_owned());
        }
    }
    a.push("--keys".into());
    for (j, (_, r)) in seats.iter().enumerate() {
        a.push(format!("@{j}={r}"));
    }
    // One `--role` per (name, role); the creator's emergency keys join the creator's
    // role, as the base rows' `alice=creator:B,E,F` has it.
    let mut roles: Vec<(String, String, Vec<char>)> = Vec::new();
    // All creator keys share one `--role`, named by the first creator key's person.
    let creator_name = h
        .keys
        .iter()
        .find(|k| k.role == "creator")
        .map(|k| k.person.clone());
    for k in &h.keys {
        let name = if k.role == "creator" {
            creator_name.as_deref().unwrap_or(&k.person)
        } else {
            k.person.as_str()
        };
        // STOP-S34-A as ruled: `create` refuses an heir that lists the hot child's parent.
        let hot_parent = h.hot.as_ref().is_some_and(|x| x.letter == k.letter);
        let krole = if hot_parent && k.role == "heir" {
            "cosigner".to_owned()
        } else {
            k.role.clone()
        };
        match roles.iter_mut().find(|r| r.0 == name && r.1 == krole) {
            Some(r) => r.2.push(k.letter),
            None => roles.push((name.to_owned(), krole, vec![k.letter])),
        }
    }
    for (name, role, letters) in &roles {
        a.push("--role".into());
        let l: Vec<String> = letters.iter().map(char::to_string).collect();
        a.push(format!("{name}={role}:{}", l.join(",")));
    }
    let mut first_extra = !creator_in_plan;
    for (j, l, _) in &extras {
        a.push("--role".into());
        let role = if first_extra { "creator" } else { "cosigner" };
        first_extra = false;
        a.push(format!("extra{j}={role}:{l}"));
    }
    if let Some(hot) = &h.hot {
        let parent = h
            .keys
            .iter()
            .find(|k| k.letter == hot.letter)
            .expect("the hot parent's key");
        for s in [
            "--hot-child".to_owned(),
            format!("{}:{}", hot.letter, hot.words),
            "--first-hot-child".to_owned(),
            hot.letter.to_string(),
            "--hot-record".to_owned(),
            format!("{}/{}/{}={}", hot.letter, hot.words, hot.index, hot.word1),
            "--hot-key".to_owned(),
        ] {
            a.push(s);
        }
        a.extend(hot.keys.iter().map(|k| {
            let (origin, xpub) = k.split_once(']').expect("a record");
            format!("{}]{xpub}", origin.replace('h', "'"))
        }));
        for s in [
            "--hot-parent-passphrase".to_owned(),
            if hot.parent_passphrase { "yes" } else { "no" }.to_owned(),
            "--hot-parent-fp".to_owned(),
            parent.fingerprint.clone(),
        ] {
            a.push(s);
        }
    }
    let stdin = if h.hot.is_some() {
        "Alice's phone\n"
    } else {
        ""
    };
    let name = sp.name.clone();
    let text = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let cli = mr_cli::parse_cli(&a).unwrap_or_else(|e| panic!("case {name}: {e}"));
            let network = cli.network;
            let mr_cli::Command::Create(mut args) = cli.command else {
                panic!("case {name}: not a create")
            };
            let req = args.take_request();
            let mut io = mr_codec::api::ScriptedIo::new(stdin);
            let o = mr_codec::api::create(req, network, &mut io);
            let text = format!("{}\n{}\n{}", o.stdout(), io.stderr(), o.stderr().as_str());
            if o.code() != 0 {
                panic!("case {name}: create refused (exit {}):\n{text}", o.code());
            }
            text
        })
        .expect("spawn")
        .join()
        .unwrap_or_else(|_| panic!("case {}: create panicked", sp.name));
    let cards: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("mr1"))
        .map(str::to_owned)
        .collect();
    let args = if h.hot.is_some() {
        parentage_args(&text, &cards, &seats)
    } else {
        Vec::new()
    };
    Minted {
        cards,
        records: extras.iter().map(|(j, _, r)| format!("@{j}={r}")).collect(),
        args,
    }
}

/// I8's `arg` words from create's parentage line: the words after `mr
/// verify`, quotes removed, `MR1_CARD` the card's strings and each `KEY_n`
/// the record of seat n-1.
fn parentage_args(text: &str, card: &[String], seats: &[(char, String)]) -> Vec<String> {
    let line = text
        .lines()
        .find(|l| l.contains("'s parentage with seed "))
        .unwrap_or_else(|| panic!("no parentage step:\n{text}"));
    let cmd = line.split('`').nth(1).expect("the command");
    let mut words = Vec::new();
    let (mut w, mut quoted) = (String::new(), false);
    for ch in cmd.chars() {
        match ch {
            '"' => quoted = !quoted,
            ' ' if !quoted => {
                if !w.is_empty() {
                    words.push(std::mem::take(&mut w));
                }
            }
            _ => w.push(ch),
        }
    }
    if !w.is_empty() {
        words.push(w);
    }
    assert_eq!(words[..2], ["mr", "verify"], "{words:?}");
    let mut v = Vec::new();
    for w in &words[2..] {
        if w == "MR1_CARD" {
            v.extend(card.iter().cloned());
        } else if let Some(n) = w.strip_prefix("KEY_") {
            let n: usize = n.parse().expect("a number");
            v.push(seats[n - 1].1.clone());
        } else {
            v.push(w.clone());
        }
    }
    v
}

/// The three session-made files of `sp` (`hand-back.txt`, `closing-in.txt`,
/// `closing-out.txt`), for the case file `case` (§T12.6).
pub fn session_files(sp: &Spec, case: Case) -> [Vec<u8>; 3] {
    let plan_bytes = case.plan.clone();
    let raw = run_session(case);
    let mut h = handback::parse(&raw).unwrap_or_else(|e| panic!("case {}: {e:?}", sp.name));
    // §T12.6: `made-by mr-sitting 0.0.0 (00000000)` and `networked no`.
    h.made_by_version = "0.0.0".to_owned();
    h.made_by_commit = "00000000".to_owned();
    h.networked = false;
    let hb = handback::write(&h);
    let tmp = PathBuf::from(format!(
        "/dev/shm/mr-practice-gen-{}-{}.hb",
        std::process::id(),
        sp.name
    ));
    std::fs::write(&tmp, &hb).expect("write the hand-back");
    let m = mint(sp, &h, &tmp);
    let _ = std::fs::remove_file(&tmp);
    let i8 = closing::ClosingIn {
        network: h.network.clone(),
        plan_id: h.plan_id.clone(),
        plan_sha256: h.plan_sha256.clone(),
        handback_sha256: hex(&Sha256::digest(&hb)),
        cards: m.cards,
        records: m.records,
        args: m.args,
    };
    let cin = closing::write_i8(&i8);
    let i9 = closing::ClosingOut {
        network: h.network,
        plan_id: h.plan_id,
        plan_sha256: hex(&Sha256::digest(&plan_bytes)),
        closing_in_sha256: hex(&Sha256::digest(&cin)),
        pass: true,
    };
    [hb, cin, closing::write_i9(&i9)]
}
