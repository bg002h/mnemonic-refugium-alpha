//! S3 G4 unit row of the steel set (spec K13 `ms_kit_payload_holds_the_steel_set`), in the
//! session's own scope: it reads the plate records `build_plates` makes.

use super::*;
use mr_codec::sitting::blob;

fn made(letter: char, kind: Kind, brought: bool, fill: u8, len: usize) -> Made {
    Made {
        key_ix: 0,
        brought,
        letter,
        person: "p".to_owned(),
        role: "r".to_owned(),
        name: format!("Seed {letter}"),
        entropy: Zeroizing::new(vec![fill; len]),
        pass: Zeroizing::new(String::new()),
        fingerprint: String::new(),
        records: Vec::new(),
        kind,
        asks: false,
        rolls: None,
    }
}

#[test]
fn ms_kit_payload_holds_the_steel_set() {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-full.txt"),
    )
    .expect("plan-full.txt");
    let plan: &'static Plan = Box::leak(Box::new(
        mr_codec::sitting::plan::parse(&bytes).expect("parse"),
    ));
    let inp = Inputs {
        plan,
        plan_sha256: String::new(),
        hand_back: Path::new("/nonexistent/hb"),
        networked: false,
        retest: None,
        network: plan.network.clone(),
        runtime: None,
        closing_in: None,
        closing_out: None,
        rng: os_rng,
        start_warnings: &[],
        locked: true,
        swaps: Path::new("/proc/swaps"),
        rename: &os_rename,
        hold: None,
    };
    let mut ui = crate::net::LineUi;
    let mut s = Session::new(inp, &mut ui);
    // plan-full.txt: root 1 (B, D), keys B, D, C, a brought key read as K, `hot B 12` with
    // `hot-plate yes`: the made records in `sit`'s order (roots, keys in plan order, the hot seed).
    s.made = vec![
        made(
            '-',
            Kind::Root {
                number: 1,
                children: vec![1, 2],
            },
            false,
            0x55,
            32,
        ),
        made('B', Kind::Grown { root: 0, index: 1 }, false, 0x11, 32),
        made('D', Kind::Grown { root: 0, index: 3 }, false, 0x33, 32),
        made('C', Kind::Own, false, 0x22, 32),
        made('K', Kind::Own, true, 0xaa, 32),
        made(
            'E',
            Kind::Hot {
                parent: 1,
                words: 12,
                index: 0,
            },
            false,
            0x44,
            16,
        ),
    ];
    s.build_plates();
    // ST-PL-12 `y` for the brought key is the default (`own_backup` false).
    let set = s.steel_set();
    let titles: Vec<&str> = set.iter().map(|&i| s.plates[i].title.as_str()).collect();
    assert_eq!(
        titles,
        [
            "SEED B",
            "SEED C",
            "SEED D",
            "SEED K",
            "KEEP; DO NOT LOAD",
            "HOT SEED E"
        ]
    );
    let words = "zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo zoo";
    let salt = [0xdeu8; 16];
    let key = PlatesKey {
        key: mr_codec::sitting::sealed::plates_key(words, &salt, 600_000),
        salt,
    };
    s.pw_drawn = Some(Zeroizing::new(words.to_owned()));
    let image = s.steel_image(&set, &key, &[0xfa; 12]).expect("an image");
    assert_eq!(image.len(), blob::REGION_LEN);
    assert_eq!(image[11], 12, "byte 11 is the pw_form given");
    let o = blob::open(&image, words).expect("opens");
    let want: Vec<String> = set
        .iter()
        .map(|&i| {
            mr_codec::root::entropy_plate_string(&s.made[s.plates[i].key].entropy).expect("ms1")
        })
        .collect();
    assert_eq!(*o.secret, want);
    assert_eq!(
        o.titles,
        Some(titles.iter().map(|t| (*t).to_owned()).collect())
    );
}

/// A `Ui` that collects what is said and answers nothing (the end of input).
struct Quiet(Vec<String>);

impl crate::net::Ui for Quiet {
    fn say(&mut self, text: &str) {
        self.0.push(text.to_owned());
    }
    fn ask(&mut self) -> Option<String> {
        None
    }
}

fn plan_c() -> &'static Plan {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-c.txt"),
    )
    .expect("plan-c.txt");
    Box::leak(Box::new(
        mr_codec::sitting::plan::parse(&bytes).expect("parse"),
    ))
}

fn inputs(plan: &'static Plan) -> Inputs<'static> {
    Inputs {
        plan,
        plan_sha256: String::new(),
        hand_back: Path::new("/nonexistent/hb"),
        networked: false,
        retest: None,
        network: plan.network.clone(),
        runtime: None,
        closing_in: None,
        closing_out: None,
        rng: os_rng,
        start_warnings: &[],
        locked: true,
        swaps: Path::new("/proc/swaps"),
        rename: &os_rename,
        hold: None,
    }
}

/// K7.5: a write since the last blank erase is erased at the row's end, also when no plate is
/// owed (a re-entry with the device holding the payload): ST-SH-15 comes before ST-SH-19.
#[test]
fn ms_kit_steel_end_erases_a_device_that_may_hold_the_payload() {
    let mut ui = Quiet(Vec::new());
    let mut s = Session::new(inputs(plan_c()), &mut ui);
    s.made = vec![made('C', Kind::Own, false, 0x22, 32)];
    s.build_plates();
    for p in &mut s.plates {
        p.steel = Steel::Checked;
    }
    s.device_set(Device::May);
    assert!(s.steel_plates().is_err(), "the end of input is a stop");
    drop(s);
    let said = ui.0.join("\n");
    assert!(
        said.contains("erase the sealed payload from the SeedHammer now"),
        "{said}"
    );
    assert!(!said.contains("steel plates: checked on steel"), "{said}");
}

/// K7.6: a change to a plate's entropy makes its steel copy not current and voids "no steel
/// copy"; a passphrase alone (the same entropy) changes nothing.
#[test]
fn ms_kit_set_made_voids_the_steel_copy_of_a_changed_seed() {
    let mut ui = Quiet(Vec::new());
    let mut s = Session::new(inputs(plan_c()), &mut ui);
    s.made = vec![made('C', Kind::Own, false, 0x22, 32)];
    s.build_plates();
    s.plates[0].steel = Steel::Checked;
    s.set_made(0, made('C', Kind::Own, false, 0x22, 32));
    s.build_plates();
    assert_eq!(s.plates[0].steel, Steel::Checked, "the same entropy");
    s.set_made(0, made('C', Kind::Own, false, 0x23, 32));
    s.build_plates();
    assert_eq!(s.plates[0].steel, Steel::Owed, "new entropy: owed");
    s.plates[0].steel = Steel::NoCopy;
    s.set_made(0, made('C', Kind::Own, false, 0x24, 32));
    s.build_plates();
    assert_eq!(
        s.plates[0].steel,
        Steel::Owed,
        "a `no steel copy` mark is void"
    );
}

/// A `Ui` that answers from a script, then the end of input.
struct Script(Vec<String>, std::collections::VecDeque<String>);

impl crate::net::Ui for Script {
    fn say(&mut self, text: &str) {
        self.0.push(text.to_owned());
    }
    fn ask(&mut self) -> Option<String> {
        self.1.pop_front()
    }
}

/// K7.6: an ST-PL-12 answer changed `n` to `y` after `Steel plates` is done adds an owed
/// plate to the steel set and marks `Steel plates` `!`.
#[test]
fn ms_kit_pl12_n_to_y_marks_steel() {
    let bytes = std::fs::read(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/plan-full.txt"),
    )
    .expect("plan-full.txt");
    let plan: &'static Plan = Box::leak(Box::new(
        mr_codec::sitting::plan::parse(&bytes).expect("parse"),
    ));
    let mut inp = inputs(plan);
    inp.runtime = Some(std::path::PathBuf::from("/nonexistent/rt"));
    let mut ui = Script(Vec::new(), ["y".to_owned()].into());
    let mut s = Session::new(inp, &mut ui);
    s.made = vec![made('K', Kind::Own, true, 0xaa, 32)];
    s.build_plates();
    let k = (0..s.plates.len())
        .find(|&i| s.plates[i].title == "SEED K")
        .expect("SEED K");
    // ST-PL-12 was answered `n`: the brought key's own backup, not in the steel set.
    s.plates[k].own_backup = true;
    assert!(!s.steel_set().contains(&k));
    for p in &mut s.plates {
        if !p.own_backup {
            p.steel = Steel::Checked;
        }
    }
    s.steps.at(crate::steps::Id::SteelPlates);
    s.steps.taken();
    assert!(!s.steps.is_stale(crate::steps::Id::SteelPlates));
    // Going back to the plate, the holder answers `y`.
    let _ = s.plate(k);
    assert!(s.steel_set().contains(&k), "SEED K is in the steel set");
    assert_eq!(s.plates[k].steel, Steel::Owed);
    assert!(
        s.steps.is_stale(crate::steps::Id::SteelPlates),
        "Steel plates is marked `!`"
    );
}
