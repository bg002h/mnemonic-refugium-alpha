//! The kit day's binary rows (spec `design/SPEC_sitting_kit_day.md` K13): the three subcommands
//! `kit-write`, `kit-wipe` and `erase-sealed` and `--help`, each driven against the fake
//! picotool (K12a).

use std::path::{Path, PathBuf};

use crate::common::{self, FakeDir, Opts, Run, RuntimeDir, fake_log, fake_region};
use mr_codec::sitting::sealed;

const KIT: &str = include_str!("fixtures/kit-two-cards.txt");
const ALPHABET: &str = "qpzry9x8gf2tvdw0s3jn54khce6mua7l";
const NO_DEVICE: &str = "No accessible RP-series devices in BOOTSEL mode were found.";

/// Runs `mr-sitting args` (no wrapper: these subcommands read no secret and run no host check)
/// with the fake picotool's folder `fake` and `extra` environment.
fn dev(args: &[&str], rt: Option<&Path>, fake: &Path, extra: &[(&'static str, String)]) -> Run {
    let mut env: Vec<(&str, String)> = vec![("FAKE_PICOTOOL_DIR", fake.display().to_string())];
    env.extend(extra.iter().cloned());
    let opts = Opts {
        env,
        runtime: rt,
        wrapped: false,
        memlock_8m: false,
    };
    common::run(&common::sitting_bin(), args, "", &opts)
}

/// The `refugium-device-` entries of a runtime folder.
fn device_files(rt: &Path) -> Vec<String> {
    std::fs::read_dir(rt)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.starts_with("refugium-device-"))
                .collect()
        })
        .unwrap_or_default()
}

fn plan_records(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("record "))
        .map(str::to_owned)
        .collect()
}

fn digest_of(records: &[String]) -> String {
    let refs: Vec<&str> = records.iter().map(String::as_str).collect();
    sealed::format_hash(&sealed::public_data_hash(&refs, false))
}

fn st_kit_07(done: &str, code: u32, last: &str) -> String {
    format!(
        "mr-sitting: the SeedHammer was not {done} (picotool exit {code}: {last}): check that it is the only board plugged into this computer and that it is in BOOTSEL, then run this command again"
    )
}

#[test]
fn ms_kit_write_ok() {
    let rt = RuntimeDir::new();
    let fake = FakeDir::new();
    let plan = common::fixture("kit-two-cards.txt");
    let records = plan_records(KIT);
    let digest = digest_of(&records);
    assert!(
        KIT.contains(&format!("digest {digest}\n")),
        "the fixture's digest line is the computed one"
    );
    let r = dev(
        &["kit-write", "--kit", plan.to_str().unwrap()],
        Some(&rt.0),
        &fake.0,
        &[],
    );
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(
        r.err.trim_end(),
        format!(
            "kit payload 1 of 1 ({} records, Payload Digest {digest}) is written to the SeedHammer and read back the same. Unplug it, connect it to its power supply, and compare the Payload Digest it shows with this one, all 8 groups, before you engrave",
            records.len()
        )
    );
    let log = fake_log(&fake.0);
    assert_eq!(log.len(), 2, "{log:?}");
    assert_eq!(log[0], "version");
    let want_head = format!("load --verify {}/refugium-device-", rt.0.display());
    assert!(log[1].starts_with(&want_head), "{}", log[1]);
    assert!(log[1].ends_with(".bin -t bin -o 0x10D00000"), "{}", log[1]);
    let refs: Vec<&str> = records.iter().map(String::as_str).collect();
    let mut want = sealed::pack_public(&refs).unwrap();
    want.resize(65_536, 0xff);
    assert_eq!(fake_region(&fake.0, "10D00000"), want);
    assert_eq!(
        device_files(&rt.0),
        Vec::<String>::new(),
        "the file is gone"
    );
}

/// The fixture's lines with `edit` applied, as one text.
fn edited(edit: impl FnOnce(&mut Vec<String>)) -> String {
    let mut lines: Vec<String> = KIT.lines().map(str::to_owned).collect();
    edit(&mut lines);
    let mut t = lines.join("\n");
    t.push('\n');
    t
}

#[test]
fn ms_kit_write_refusals() {
    let rt = RuntimeDir::new();
    let fake = FakeDir::new();
    let path: PathBuf = rt.0.join("plan.txt");
    let p = path.display().to_string();
    let reasons = |n: u32, line: usize, reason: &str| {
        let _ = n;
        format!("mr-sitting: kit payload plan {p} line {line}: {reason}")
    };
    let long: String = ALPHABET.chars().cycle().take(127).collect();
    let r13 = {
        let mut t = String::from(
            "refugium-kit-payload 1\nset 0123456789abcdef\npayload 1 of 1\ndigest 6c12 d9f9 77a8 00cb a93b 1c90 deb0 43fa\nrecords 255\ncard 1 mr1\n",
        );
        for _ in 0..255 {
            t.push_str(&format!("record mr1{long}\n"));
        }
        t.push_str("end\n");
        t
    };
    let cases: Vec<(&str, String, String)> = vec![
        (
            "r1",
            edited(|l| l[1].push('\r')),
            reasons(
                1,
                2,
                "the plan is ASCII text, each line ended by one line feed, with no empty line",
            ),
        ),
        (
            "r2",
            edited(|l| l[0] = "refugium-kit-payload 2".into()),
            reasons(2, 1, "line 1 must be refugium-kit-payload 1"),
        ),
        (
            "r3",
            edited(|l| l[1] = "set ABCDEF0123456789".into()),
            reasons(3, 2, "expected set and 16 lower-case hex digits"),
        ),
        (
            "r4",
            edited(|l| l[2] = "payload 2 of 1".into()),
            reasons(4, 3, "expected payload <x> of <y>, with 1 <= x <= y"),
        ),
        (
            "r5",
            edited(|l| l[3] = "digest 6c12 d9f 77a8 00cb a93b 1c90 deb0 43fa".into()),
            reasons(
                5,
                4,
                "expected digest and 8 groups of 4 lower-case hex digits",
            ),
        ),
        (
            "r6",
            edited(|l| l[4] = "records 0".into()),
            reasons(6, 5, "expected records and a number from 1 to 255"),
        ),
        (
            "r7",
            edited(|l| l[5] = "card 2 mr1".into()),
            reasons(7, 6, "expected card 1 mr1, card 1 mk1 or card 1 md1"),
        ),
        (
            "r8",
            edited(|l| {
                l.drain(6..8);
            }),
            reasons(8, 6, "card 1 holds no record"),
        ),
        (
            "r9",
            edited(|l| l[9] = l[9].replacen("record mk1", "record mr1", 1)),
            reasons(
                9,
                10,
                &format!(
                    "a record of an mk1 card starts mk1 and then holds only the characters {ALPHABET}"
                ),
            ),
        ),
        (
            "r10",
            edited(|l| l.insert(11, "foo".into())),
            reasons(10, 12, "expected a record line, the next card or end"),
        ),
        (
            "r11",
            edited(|l| l.push("extra".into())),
            reasons(11, 13, "nothing may follow end"),
        ),
        (
            "r12",
            edited(|l| l[4] = "records 5".into()),
            reasons(12, 5, "records says 5 but the plan holds 4 record lines"),
        ),
        (
            "r13",
            r13.clone(),
            reasons(
                13,
                5,
                &format!(
                    "the records joined by line feeds are {} bytes; a kit payload holds at most 32734",
                    255 * (3 + long.len()) + 254
                ),
            ),
        ),
        (
            "digest",
            edited(|l| l[3] = l[3].replacen("6c12", "6c13", 1)),
            format!(
                "mr-sitting: kit payload plan {p}: its digest line says 6c13 d9f9 77a8 00cb a93b 1c90 deb0 43fa, but its records give {}: the plan changed after mr-gui wrote it; save it again from mr-gui",
                digest_of(&plan_records(KIT))
            ),
        ),
    ];
    for (name, text, want) in cases {
        std::fs::write(&path, text).unwrap();
        let r = dev(&["kit-write", "--kit", &p], Some(&rt.0), &fake.0, &[]);
        assert_eq!(r.code, 2, "{name}: {}", r.err);
        assert_eq!(r.err.trim_end(), want, "{name}");
        assert!(fake_log(&fake.0).is_empty(), "{name}: no picotool call");
    }
    // a missing file: ST-KIT-01
    let _ = std::fs::remove_file(&path);
    let r = dev(&["kit-write", "--kit", &p], Some(&rt.0), &fake.0, &[]);
    assert_eq!(r.code, 2);
    assert_eq!(
        r.err.trim_end(),
        format!(
            "mr-sitting: the kit payload plan {p} cannot be read: No such file or directory (os error 2)"
        )
    );
    assert!(fake_log(&fake.0).is_empty());
}

#[test]
fn ms_kit_write_device_failure() {
    let rt = RuntimeDir::new();
    let fake = FakeDir::new();
    let plan = common::fixture("kit-two-cards.txt");
    let r = dev(
        &["kit-write", "--kit", plan.to_str().unwrap()],
        Some(&rt.0),
        &fake.0,
        &[("FAKE_PICOTOOL_FAIL", "2:249".into())],
    );
    assert_eq!(r.code, 1, "{}", r.err);
    assert_eq!(r.err.trim_end(), st_kit_07("written", 249, NO_DEVICE));
    assert_eq!(
        device_files(&rt.0),
        Vec::<String>::new(),
        "the file is gone"
    );
}

#[test]
fn ms_kit_wipe() {
    let rt = RuntimeDir::new();
    let fake = FakeDir::new();
    let mut images = Vec::new();
    for _ in 0..2 {
        let r = dev(&["kit-wipe"], Some(&rt.0), &fake.0, &[]);
        assert_eq!(r.code, 0, "{}", r.err);
        assert_eq!(
            r.err.trim_end(),
            "the SeedHammer's kit payload region is overwritten with random bytes and read back the same: the kit payload is gone from it"
        );
        let img = fake_region(&fake.0, "10D00000");
        assert_eq!(img.len(), 65_536);
        assert!(img.iter().any(|b| *b != 0x00), "not all 0x00");
        assert!(img.iter().any(|b| *b != 0xff), "not all 0xFF");
        images.push(img);
        assert_eq!(device_files(&rt.0), Vec::<String>::new());
    }
    assert_ne!(images[0], images[1], "the two images differ");
}

#[test]
fn ms_kit_erase_sealed() {
    let rt = RuntimeDir::new();
    let empty = RuntimeDir::new(); // a folder with no picotool in it
    // Each run has a fake folder of its own, so its call numbers start at 1.
    let fresh = || {
        let f = FakeDir::new();
        std::fs::write(f.0.join("10E00000.bin"), vec![0x5au8; 65_536]).unwrap();
        f
    };

    // clean
    let fake = fresh();
    let r = dev(&["erase-sealed"], Some(&rt.0), &fake.0, &[]);
    assert_eq!(r.code, 0, "{}", r.err);
    assert_eq!(
        r.err.trim_end(),
        "the SeedHammer's sealed payload region is erased and reads back blank"
    );
    let log = fake_log(&fake.0);
    assert_eq!(log.len(), 3, "{log:?}");
    assert_eq!(log[0], "version");
    assert_eq!(log[1], "erase -r 0x10E00000 0x10E10000");
    assert!(
        log[2].starts_with(&format!(
            "save -r 0x10E00000 0x10E10000 {}/refugium-device-",
            rt.0.display()
        )) && log[2].ends_with(".bin -t bin"),
        "{}",
        log[2]
    );
    assert!(fake_region(&fake.0, "10E00000").iter().all(|b| *b == 0xff));
    assert_eq!(
        device_files(&rt.0),
        Vec::<String>::new(),
        "clean: no device file"
    );

    // a byte left not erased (call 2 is the erase)
    let fake = fresh();
    let r = dev(
        &["erase-sealed"],
        Some(&rt.0),
        &fake.0,
        &[("FAKE_PICOTOOL_DIRTY", "2:0".into())],
    );
    assert_eq!(r.code, 1, "{}", r.err);
    assert_eq!(
        r.err.trim_end(),
        "mr-sitting: the SeedHammer's sealed payload region did not read back blank (1 of 65536 bytes are not erased): run this command again"
    );
    assert_eq!(
        device_files(&rt.0),
        Vec::<String>::new(),
        "dirty: no device file"
    );

    // picotool fails at the erase
    let fake = fresh();
    let r = dev(
        &["erase-sealed"],
        Some(&rt.0),
        &fake.0,
        &[("FAKE_PICOTOOL_FAIL", "2:249".into())],
    );
    assert_eq!(r.code, 1, "{}", r.err);
    assert_eq!(r.err.trim_end(), st_kit_07("erased", 249, NO_DEVICE));
    assert_eq!(
        device_files(&rt.0),
        Vec::<String>::new(),
        "failed: no device file"
    );

    // no RAM folder
    let fake = fresh();
    let r = dev(&["erase-sealed"], None, &fake.0, &[]);
    assert_eq!(r.code, 2, "{}", r.err);
    assert_eq!(
        r.err.trim_end(),
        "mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR is not set): this command needs one for the file picotool reads"
    );

    // no picotool on PATH
    let fake = fresh();
    let r = dev(
        &["erase-sealed"],
        Some(&rt.0),
        &fake.0,
        &[("PATH", empty.0.display().to_string())],
    );
    assert_eq!(r.code, 2, "{}", r.err);
    assert_eq!(
        r.err.trim_end(),
        "mr-sitting: picotool, the program that writes the SeedHammer, cannot be used: no program named picotool is on this computer's PATH"
    );
    assert_eq!(
        device_files(&rt.0),
        Vec::<String>::new(),
        "no picotool: no device file"
    );
}

#[test]
fn ms_kit_help() {
    let rt = RuntimeDir::new();
    let fake = FakeDir::new();
    let top = dev(&["--help"], Some(&rt.0), &fake.0, &[]);
    assert_eq!(top.code, 0, "{}", top.err);
    assert!(
        top.out.contains(
            "the plan-driven sitting, `verify`, `root`, `child`, `practice`, `glossary`, `kit-write`, `kit-wipe`, `erase-sealed`"
        ),
        "{}",
        top.out
    );
    for line in [
        "Write a kit payload plan from mr-gui to the SeedHammer (in BOOTSEL)",
        "Overwrite the SeedHammer's kit payload with random bytes (in BOOTSEL)",
        "Erase a sitting's sealed payload from the SeedHammer (in BOOTSEL)",
    ] {
        assert!(top.out.contains(line), "{line}: {}", top.out);
    }
    let kw = dev(&["kit-write", "--help"], Some(&rt.0), &fake.0, &[]);
    assert_eq!(kw.code, 0, "{}", kw.err);
    assert!(kw.out.contains("--kit <FILE>"), "{}", kw.out);
    assert!(
        kw.out.contains("The kit payload plan file mr-gui saved"),
        "{}",
        kw.out
    );
}

// ---- G4: the Steel plates row of `sit` (spec K7), the fake picotool in the harness ----

const ST_SH_16: &str = "the SeedHammer's sealed payload region is erased and reads back blank: no payload of this sitting is left on it";
const ST_SH_15_HEAD: &str =
    "erase the sealed payload from the SeedHammer now: connect it to this computer in BOOTSEL";
const ST_SH_15_ESCAPE: &str =
    "type leave the payload on the SeedHammer to go on without erasing it";
const ST_SH_15_NONE: &str = "; the sitting cannot end before this is done";
const ST_SH_02_NONE_FIRST: &str = ", or type none to cut no steel plate in this sitting";
const ST_SH_02_NONE_LATER: &str =
    ", or type none to cut no more steel plates (mr-sitting then erases the SeedHammer)";
/// ST-END-04's `<device>` (K11) and ST-Q-02's, without their first character.
const DEVICE_TAIL: &str = "the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed, then destroy the plates password paper. If the SeedHammer leaves your custody before that, your seeds stand while the plates password paper is in your custody; if that paper may also be lost, treat this sitting's seeds as exposed and run the plan again (new draws make new seeds); a seed you brought and made a new plate for here is exposed too: do not bring it again, bring a different seed, and move any other funds that seed holds; deposit nothing more to this wallet, and once the new plan's wallet exists, move all funds in this wallet to it";

fn c_ms1() -> String {
    mr_codec::root::entropy_plate_string(&common::c_entropy()).expect("ms1")
}

/// A `sit plan-c.txt` run: the C answers to the wallet check, the plates password answers, then
/// `steel`; the runtime folder and the run.
fn sit_c(env: &[(&'static str, String)], steel: &[&str]) -> (RuntimeDir, Run) {
    let rt = RuntimeDir::new();
    let r = sit_c_in(&rt, env, steel);
    (rt, r)
}

fn sit_c_in(rt: &RuntimeDir, env: &[(&'static str, String)], steel: &[&str]) -> Run {
    let mut v: Vec<String> = common::c_to_wallet();
    v.extend(common::plates_answers());
    v.extend(steel.iter().map(|s| (*s).to_owned()));
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let opts = Opts {
        env: env.to_vec(),
        runtime: Some(&rt.0),
        wrapped: true,
        memlock_8m: false,
    };
    common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().expect("utf-8"),
            "--hand-back",
            hb.to_str().expect("utf-8"),
        ],
        &common::script(&refs),
        &opts,
    )
}

fn ram_of(rt: &RuntimeDir) -> PathBuf {
    rt.0.join("refugium-sitting")
}

/// ST-SH-01 for a steel set of `list` in `n` payloads: its head (the rest is the text's tail).
fn st_sh_01_head(list: &str, payloads: &str) -> String {
    format!("steel plates: the SeedHammer can cut {list} on steel from {payloads}.")
}

/// The ST-SH-17 (a) text.
fn st_sh_17(code: u32) -> String {
    format!(
        "the SeedHammer was not erased (picotool exit {code}: {NO_DEVICE}): check that it is the only board plugged into this computer and that it is in BOOTSEL"
    )
}

/// The lines of `r` in order, each held (as a substring) by a later line than the one before.
fn in_order(r: &Run, want: &[String]) {
    assert_eq!(common::in_order(&r.err_lines(), want), Ok(()), "{r:?}");
}

#[test]
fn ms_kit_order_steel_after_wallet_check() {
    let ms1 = c_ms1();
    let (rt, r) = sit_c(&[], &["", &ms1, "", "", "", ""]);
    assert_eq!(r.code, 0, "{r:?}");
    let hb = rt.0.join("hb");
    let want: Vec<String> = vec![
        common::ST_PL_01_C.to_owned(),
        format!("hand-back written: {}", hb.display()),
        "wallet check, before any deposit".to_owned(),
        "plates password. The SeedHammer cuts".to_owned(),
        "plates password set: the sealed payload for the SeedHammer is encrypted with it"
            .to_owned(),
        st_sh_01_head("\"SEED C\"", "one sealed payload"),
        "payload 1 of 1: connect the SeedHammer to this computer in BOOTSEL".to_owned(),
        "payload 1 of 1 is written to the SeedHammer and read back the same.".to_owned(),
        "steel plate 1 of 1, seed C's plate \"SEED C\"".to_owned(),
        "seed C's plate \"SEED C\" on steel is checked: it matches".to_owned(),
        ST_SH_15_HEAD.to_owned(),
        ST_SH_16.to_owned(),
        "steel plates: checked on steel: \"SEED C\"".to_owned(),
        "the sitting is done. It made or read: ".to_owned(),
        common::st_end_02(common::NEXT_SKIPPED),
    ];
    in_order(&r, &want);
    let ram = ram_of(&rt);
    let log = fake_log(&common::default_fake_dir(Some(&rt.0)));
    assert_eq!(
        log,
        vec![
            "version".to_owned(),
            "version".to_owned(),
            format!(
                "load --verify {}/plates -t bin -o 0x10E00000",
                ram.display()
            ),
            "version".to_owned(),
            "erase -r 0x10E00000 0x10E10000".to_owned(),
            format!(
                "save -r 0x10E00000 0x10E10000 {}/erase-check -t bin",
                ram.display()
            ),
        ],
        "{r:?}"
    );
}

#[test]
fn ms_kit_no_payload_at_paper_step() {
    let (rt, _hb, mut l) = common::live_c();
    common::to_plate_screen(&mut l);
    assert!(
        !ram_of(&rt).join("plates").exists(),
        "a plates entry while the words screen shows"
    );
    // SAFETY: a signal to the child this test started.
    let k = unsafe { libc::kill(i32::try_from(l.pid()).expect("pid"), libc::SIGTERM) };
    assert_eq!(k, 0);
    let r = l.finish();
    assert_eq!(r.code, 1, "{r:?}");
    assert_eq!(
        r.err_lines().last().map(String::as_str),
        Some(
            "mr-sitting: the sitting stopped before the hand-back was written: the seeds and passphrases are wiped from this computer's memory, the plates file is deleted, and nothing is kept. The seeds it made are never used (a brought seed stays as it was): destroy any plate or paper copy made of them, then run the plan again (new draws make new seeds)"
        ),
        "{r:?}"
    );
    assert_eq!(
        fake_log(&common::default_fake_dir(Some(&rt.0))),
        vec!["version".to_owned()],
        "only the Start screen's version"
    );
}

#[test]
fn ms_kit_readback() {
    let ms1 = c_ms1();
    // C's ms1 upper-cased in groups of 4.
    let grouped: String = ms1
        .to_ascii_uppercase()
        .as_bytes()
        .chunks(4)
        .map(|c| std::str::from_utf8(c).unwrap())
        .collect::<Vec<_>>()
        .join(" ");
    let mut changed: Vec<u8> = ms1.clone().into_bytes();
    let at = changed.len() - 7;
    changed[at] = if changed[at] == b'q' { b'p' } else { b'q' };
    let changed = String::from_utf8(changed).unwrap();
    // A valid ms1 string of another seed that is not in the steel set: ST-SH-10 (b). (K7.3: one
    // changed character breaks the codex32 checksum, so it is reason (a); the row text of the spec
    // says (b) for it, which no input can produce: logged in the report.)
    let other = mr_codec::root::entropy_plate_string(&[0x77u8; 32]).expect("ms1");
    let words = common::c_words();
    let (_rt, r) = sit_c(
        &[],
        &[
            "", &changed, "", &other, "", "abc", "", &words, "", &grouped, "", "", "", "",
        ],
    );
    assert_eq!(r.code, 0, "{r:?}");
    let ask = "steel plate 1 of 1, seed C's plate \"SEED C\"".to_owned();
    let want: Vec<String> = vec![
        ask.clone(),
        "seed C's plate \"SEED C\" on steel does not match: the ms1 string does not read as a seed: a character is mistyped or mis-cut."
            .to_owned(),
        ask.clone(),
        "seed C's plate \"SEED C\" on steel does not match: a character of the ms1 string is mistyped or mis-cut."
            .to_owned(),
        ask.clone(),
        "seed C's plate \"SEED C\" on steel does not match: the ms1 string does not read as a seed: a character is mistyped or mis-cut."
            .to_owned(),
        ask.clone(),
        "those are words: the steel plate holds the ms1 string, not the words; type the ms1 string"
            .to_owned(),
        ask,
        "seed C's plate \"SEED C\" on steel is checked: it matches".to_owned(),
    ];
    in_order(&r, &want);
    // A second plate's ms1 is ST-SH-12, naming the other plate (plan-root: SEED D and the root).
    let rt = RuntimeDir::new();
    let mut v = crate::sit_roots::root_lines_to_wallet("", "");
    v.extend(common::plates_answers());
    let root_ms1 =
        mr_codec::root::entropy_plate_string(&crate::sit_roots::root_entropy()).expect("ms1");
    v.extend(
        [
            "", &root_ms1, "", "skip", "", "y", "skip", "", "y", "", "", "",
        ]
        .map(String::from),
    );
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    let plan = common::fixture("plan-root.txt");
    let hb = rt.0.join("hb");
    let r2 = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().unwrap(),
            "--hand-back",
            hb.to_str().unwrap(),
        ],
        &common::script(&refs),
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r2.code, 0, "{r2:?}");
    let want2: Vec<String> = vec![
        "steel plate 1 of 2, seed D's plate \"SEED D\"".to_owned(),
        "this is root 1's plate \"KEEP; DO NOT LOAD\", not seed D's plate \"SEED D\": type seed D's plate \"SEED D\""
            .to_owned(),
        "steel plate 1 of 2, seed D's plate \"SEED D\"".to_owned(),
    ];
    in_order(&r2, &want2);
}

#[test]
fn ms_kit_readback_skip() {
    let (_rt, r) = sit_c(&[], &["", "skip", "", "x", "y", "", "", "", ""]);
    assert_eq!(r.code, 0, "{r:?}");
    let q = "leave seed C's plate \"SEED C\" without a steel copy from this sitting? It keeps only its paper copy; you can type its words on the SeedHammer later. (y/n)".to_owned();
    let want: Vec<String> = vec![
        q.clone(),
        "answer y or n".to_owned(),
        q,
        ST_SH_15_HEAD.to_owned(),
        ST_SH_16.to_owned(),
        "steel plates: no steel copy: \"SEED C\"".to_owned(),
    ];
    in_order(&r, &want);
}

#[test]
fn ms_kit_decline_before_write() {
    let (rt, r) = sit_c(&[], &["none", "y", "", ""]);
    assert_eq!(r.code, 0, "{r:?}");
    let want: Vec<String> = vec![
        format!("payload 1 of 1: connect the SeedHammer"),
        "cut no more steel plates in this sitting? \"SEED C\" then keep only their paper copy: you can type their words on the SeedHammer later. (y/n)".to_owned(),
        "steel plates: no steel copy: \"SEED C\"".to_owned(),
    ];
    in_order(&r, &want);
    assert!(!r.err.contains(ST_SH_15_HEAD), "{r:?}");
    assert_eq!(
        r.err.matches("payload 1 of 1: connect").count(),
        1,
        "ST-SH-02 once: {r:?}"
    );
    assert!(r.err.contains(&format!(
        "Press Enter when it is connected{ST_SH_02_NONE_FIRST}"
    )));
    assert_eq!(
        fake_log(&common::default_fake_dir(Some(&rt.0))),
        vec!["version".to_owned()],
        "{r:?}"
    );
    // Leg 1: `x` at ST-SH-02 before `none`.
    let (rt, r) = sit_c(&[], &["x", "none", "y", "", ""]);
    assert_eq!(r.code, 0, "{r:?}");
    let fill = format!("Press Enter when it is connected{ST_SH_02_NONE_FIRST}");
    let want: Vec<String> = vec![
        fill.clone(),
        "press Enter, or type none".to_owned(),
        fill,
        "cut no more steel plates in this sitting?".to_owned(),
        "steel plates: no steel copy: \"SEED C\"".to_owned(),
    ];
    in_order(&r, &want);
    assert_eq!(
        fake_log(&common::default_fake_dir(Some(&rt.0))),
        vec!["version".to_owned()]
    );
    // Leg 2: plan-k, the brought words, `n` at ST-PL-12: an empty steel set.
    let rt = RuntimeDir::new();
    let mut v: Vec<String> = [
        "",
        &common::k_words(),
        "",
        "",
        "",
        "n",
        &common::k_words(),
        "",
        "",
        "skip",
    ]
    .map(String::from)
    .to_vec();
    v.extend(common::plates_answers());
    v.extend(["", ""].map(String::from));
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    let plan = common::fixture("plan-k.txt");
    let hb = rt.0.join("hb");
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().unwrap(),
            "--hand-back",
            hb.to_str().unwrap(),
        ],
        &common::script(&refs),
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 0, "{r:?}");
    let want: Vec<String> = vec![
        "steel plates: no plate of this sitting goes to the SeedHammer".to_owned(),
        "the sitting is done. It made or read: ".to_owned(),
    ];
    in_order(&r, &want);
    assert!(!r.err.contains("payload 1 of 1"), "no ST-SH-02: {r:?}");
    assert!(
        !r.err.contains("steel plates: the SeedHammer can cut"),
        "no ST-SH-01: {r:?}"
    );
    assert_eq!(
        fake_log(&common::default_fake_dir(Some(&rt.0))),
        vec!["version".to_owned()]
    );
}

#[test]
fn ms_kit_write_failure() {
    let ms1 = c_ms1();
    let (rt, r) = sit_c(
        &[("FAKE_PICOTOOL_FAIL", "3:249".to_owned())],
        &["", "", &ms1, "", "", "", ""],
    );
    assert_eq!(r.code, 0, "{r:?}");
    let want: Vec<String> = vec![
        format!(
            "the SeedHammer was not written (picotool exit 249: {NO_DEVICE}): check that it is the only board plugged into this computer and that it is in BOOTSEL"
        ),
        format!("Press Enter when it is connected{ST_SH_02_NONE_LATER}"),
        "payload 1 of 1 is written to the SeedHammer and read back the same.".to_owned(),
    ];
    in_order(&r, &want);
    // The plates file was written twice: a different iv (bytes 32-43), the same salt (16-31).
    let fake = common::default_fake_dir(Some(&rt.0));
    let (a, b) = (
        std::fs::read(fake.join("load-3.bin")).expect("load-3.bin"),
        std::fs::read(fake.join("load-5.bin")).expect("load-5.bin"),
    );
    assert_eq!(a[16..32], b[16..32], "the same salt");
    assert_ne!(a[32..44], b[32..44], "a fresh iv");
    // Leg 1: the second ST-SH-02 is `none`, then `y`.
    let (rt, r) = sit_c(
        &[("FAKE_PICOTOOL_FAIL", "3:249".to_owned())],
        &["", "none", "y", "", "", ""],
    );
    assert_eq!(r.code, 0, "{r:?}");
    let want: Vec<String> = vec![
        "the SeedHammer was not written (picotool exit 249".to_owned(),
        "cut no more steel plates in this sitting? \"SEED C\"".to_owned(),
        format!(
            "{ST_SH_15_HEAD} (unplug every other board, then hold the SeedHammer's BOOTSEL button while you plug its USB cable into this computer, and let go). Press Enter when it is connected{ST_SH_15_NONE}"
        ),
        ST_SH_16.to_owned(),
        "steel plates: no steel copy: \"SEED C\"".to_owned(),
        common::st_end_02(common::NEXT_SKIPPED),
    ];
    in_order(&r, &want);
    assert!(
        r.err
            .contains("(4) destroy the paper with the plates password"),
        "{r:?}"
    );
    let ram = ram_of(&rt);
    assert_eq!(
        fake_log(&common::default_fake_dir(Some(&rt.0)))[3..].to_vec(),
        vec![
            "version".to_owned(),
            "erase -r 0x10E00000 0x10E10000".to_owned(),
            format!(
                "save -r 0x10E00000 0x10E10000 {}/erase-check -t bin",
                ram.display()
            ),
        ],
        "{r:?}"
    );
}

#[test]
fn ms_kit_picotool_unusable() {
    let empty = RuntimeDir::new();
    let cases: [(Vec<(&'static str, String)>, &str); 3] = [
        (
            vec![("PATH", empty.0.display().to_string())],
            "no program named picotool is on this computer's PATH",
        ),
        (
            vec![(
                "FAKE_PICOTOOL_VERSION",
                "picotool v1.1.2 (Linux, GNU-12, Release)".to_owned(),
            )],
            "it is version 1.1.2, and the SeedHammer needs 2.0 or later",
        ),
        (
            vec![("FAKE_PICOTOOL_FAIL", "1:3,2:3".to_owned())],
            &format!("picotool version failed (exit 3: {NO_DEVICE})"),
        ),
    ];
    for (env, why) in cases {
        let (rt, r) = sit_c(&env, &["", "none", "y", "", ""]);
        assert_eq!(r.code, 0, "{why}: {r:?}");
        let want: Vec<String> = vec![
            format!(
                "warning: picotool, the program that writes the SeedHammer, cannot be used: {why}. The steel plates step after the wallet check needs it: install picotool 2.0 or later before then, or make the steel plates by typing their words on the SeedHammer"
            ),
            "press Enter to go on".to_owned(),
            format!(
                "picotool, the program that writes the SeedHammer, cannot be used: {why}. Install picotool 2.0 or later to write the SeedHammer from this computer"
            ),
        ];
        in_order(&r, &want);
        assert!(
            !fake_log(&common::default_fake_dir(Some(&rt.0)))
                .iter()
                .any(|l| l.starts_with("load")),
            "{why}: no load"
        );
    }
}

#[test]
fn ms_kit_erase_not_blank() {
    let ms1 = c_ms1();
    let (rt, r) = sit_c(
        &[("FAKE_PICOTOOL_DIRTY", "5:4096".to_owned())],
        &["", &ms1, "", "", "", "", ""],
    );
    assert_eq!(r.code, 0, "{r:?}");
    let want: Vec<String> = vec![
        "the SeedHammer's sealed payload region did not read back blank (1 of 65536 bytes are not erased): erase it again".to_owned(),
        format!("Press Enter when it is connected. If it cannot be erased (it is lost or broken, or this keeps failing), {ST_SH_15_ESCAPE}"),
        ST_SH_16.to_owned(),
    ];
    in_order(&r, &want);
    assert!(!ram_of(&rt).join("erase-check").exists());
}

/// K9.3 / ST-KIT-12 (FOLLOWUPS kitday-erase-read-seam): the read-back of the
/// erased region comes back short; `erase-sealed` says so and exits 1, never
/// reporting the region erased (the fake's `FAKE_PICOTOOL_SHORT=3:100`: its
/// call 3, the save, writes 100 bytes).
#[test]
fn ms_kit_erase_sealed_short_read() {
    let rt = RuntimeDir::new();
    let fake = FakeDir::new();
    std::fs::write(fake.0.join("10E00000.bin"), vec![0x5au8; 65_536]).unwrap();
    let r = dev(
        &["erase-sealed"],
        Some(&rt.0),
        &fake.0,
        &[("FAKE_PICOTOOL_SHORT", "3:100".into())],
    );
    assert_eq!(r.code, 1, "{}", r.err);
    assert_eq!(
        r.err.trim_end(),
        "mr-sitting: the SeedHammer's sealed payload region could not be read back: it read back 100 bytes, not 65536"
    );
}

/// ST-SH-17 (b) (FOLLOWUPS kitday-sit-erase-read-seam): the same short
/// read-back inside `sit`'s erase: the SeedHammer is not reported erased
/// (call 6, the save, writes 100 bytes).
#[test]
fn ms_kit_erase_short_read() {
    let ms1 = c_ms1();
    let (_rt, r) = sit_c(
        &[("FAKE_PICOTOOL_SHORT", "6:100".to_owned())],
        &["", &ms1, "", "", "", "", ""],
    );
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    let failed = lines
        .iter()
        .position(|l| {
            l.starts_with(
                "the SeedHammer was not erased (its region could not be read back: it read back 100 bytes, not 65536): ",
            )
        })
        .unwrap_or_else(|| panic!("{r:?}"));
    // The erase is tried again (the answers go on); a blank line, if any,
    // comes only from that second erase, after the failure.
    let blank = lines
        .iter()
        .position(|l| l.contains("is erased and reads back blank"));
    assert!(blank.is_none_or(|b| b > failed), "{r:?}");
}

#[test]
fn ms_kit_erase_failure() {
    let ms1 = c_ms1();
    let (_rt, r) = sit_c(
        &[("FAKE_PICOTOOL_FAIL", "5:249".to_owned())],
        &["", &ms1, "", "", "", "", ""],
    );
    assert_eq!(r.code, 0, "{r:?}");
    let want: Vec<String> = vec![
        st_sh_17(249),
        format!(
            "Press Enter when it is connected. If it cannot be erased (it is lost or broken, or this keeps failing), {ST_SH_15_ESCAPE}"
        ),
        ST_SH_16.to_owned(),
    ];
    in_order(&r, &want);
}

#[test]
fn ms_kit_stop_names_erase_sealed() {
    let (rt, r) = sit_c(&[], &[""]);
    assert_eq!(r.code, 1, "{r:?}");
    let last = r.err_lines().last().cloned().expect("a last line");
    assert!(
        last.starts_with(
            "mr-sitting: the sitting stopped after the hand-back was written: the hand-back "
        ),
        "{last}"
    );
    assert!(
        last.ends_with(&format!("; {DEVICE_TAIL}")),
        "ST-END-04's <device>: {last}"
    );
    assert!(!ram_of(&rt).exists(), "the RAM folder is wiped");
    // The printed command, with the same fake.
    let fake = common::default_fake_dir(Some(&rt.0));
    let e = dev(&["erase-sealed"], Some(&rt.0), &fake, &[]);
    assert_eq!(e.code, 0, "{}", e.err);
    assert_eq!(
        e.err.trim_end(),
        "the SeedHammer's sealed payload region is erased and reads back blank"
    );
}

#[test]
fn ms_kit_stop_after_erase_no_device_clause() {
    let ms1 = c_ms1();
    // End of input at ST-SH-19's ST-UI-01 (after ST-SH-16).
    let (_rt, r) = sit_c(&[], &["", &ms1, "", ""]);
    assert_eq!(r.code, 1, "{r:?}");
    let last = r.err_lines().last().cloned().expect("a last line");
    assert!(
        last.starts_with("mr-sitting: the sitting stopped after the hand-back was written"),
        "{last}"
    );
    assert!(
        !last.contains("erase-sealed") && !last.contains("exposed"),
        "{last}"
    );
}

#[test]
fn ms_kit_ram_none_no_steel() {
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-c.txt");
    let o = Opts {
        env: Vec::new(),
        runtime: None,
        wrapped: true,
        memlock_8m: false,
    };
    let mut v = common::c_to_wallet();
    v.push(String::new());
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().unwrap(),
            "--hand-back",
            hb.to_str().unwrap(),
        ],
        &common::script(&refs),
        &o,
    );
    assert_eq!(r.code, 0, "{r:?}");
    let want: Vec<String> = vec![
        "warning: no RAM-only folder was found (XDG_RUNTIME_DIR is not set)".to_owned(),
        "make plate \"SEED C\" now: write these words and the ms1 string on paper, or engrave them on steel by typing them on the SeedHammer, under the title \"SEED C\". This sitting has no steel plates step: this computer has no RAM-only folder for the plates file. Press Enter when the plate is done".to_owned(),
    ];
    in_order(&r, &want);
    assert!(
        !r.err.contains("plates password. The SeedHammer cuts"),
        "{r:?}"
    );
    assert!(
        !r.err.contains("steel plates: the SeedHammer can cut"),
        "{r:?}"
    );
    assert_eq!(
        fake_log(&common::default_fake_dir(None)),
        Vec::<String>::new()
    );
}

#[test]
fn ms_kit_plan_two_payloads() {
    let rt = RuntimeDir::new();
    let hb = rt.0.join("hb");
    let plan = common::fixture("plan-split.txt");
    let root1 = common::root_coins();
    let mut root2 = root1.clone();
    let last = root2.pop().expect("a flip");
    root2.push(if last == 'H' { 'T' } else { 'H' });
    let c = common::c_coins();
    let mut v: Vec<String> = Vec::new();
    // Start, root 1, root 2 (coins, no passphrase), key A (coins, no passphrase).
    for l in [
        "", "3", &root1, "", "", "", "3", &root2, "", "", "", "3", &c, "", "", "",
    ] {
        v.push(l.to_owned());
    }
    // 18 plates, each a paper check skipped: Enter, y, a refused word, `s`, the sentence.
    let titles: Vec<String> = ["KEEP; DO NOT LOAD", "KEEP; DO NOT LOAD"]
        .iter()
        .map(|t| (*t).to_owned())
        .chain("ABCDEFGHIJKLMNOP".chars().map(|l| format!("SEED {l}")))
        .collect();
    for t in &titles {
        for l in [
            "",
            "y",
            "abc",
            "",
            "s",
            &format!("plate {t} is not checked"),
        ] {
            v.push(l.to_owned());
        }
    }
    v.push("skip".to_owned());
    v.extend(common::plates_answers());
    // Payload 1: Enter at ST-SH-02, 17 plates skipped (`skip`, its empty line, `y`).
    v.push(String::new());
    for _ in 0..17 {
        v.extend(["skip", "", "y"].map(String::from));
    }
    // Payload 2: Enter at ST-SH-02, one plate skipped, then the erase, ST-UI-01 and the end.
    v.push(String::new());
    v.extend(["skip", "", "y", "", "", ""].map(String::from));
    let refs: Vec<&str> = v.iter().map(String::as_str).collect();
    let r = common::run(
        &common::sitting_bin(),
        &[
            "sit",
            "--plan",
            plan.to_str().unwrap(),
            "--hand-back",
            hb.to_str().unwrap(),
        ],
        &common::script(&refs),
        &Opts::wrapped(&rt.0),
    );
    assert_eq!(r.code, 0, "{r:?}");
    let all: Vec<String> = "ABCDEFGHIJKLMNOP"
        .chars()
        .map(|l| format!("\"SEED {l}\""))
        .chain(std::iter::repeat_n("\"KEEP; DO NOT LOAD\"".to_owned(), 2))
        .collect();
    let want: Vec<String> = vec![
        st_sh_01_head(&all.join(", "), "2 sealed payloads, one after another"),
        "payload 1 of 2: connect the SeedHammer".to_owned(),
        "payload 1 of 2 is written to the SeedHammer".to_owned(),
        "steel plate 1 of 17".to_owned(),
        "steel plate 17 of 17".to_owned(),
        "payload 1 of 2 is done; payload 2 holds \"KEEP; DO NOT LOAD\".".to_owned(),
        format!("payload 2 of 2: connect the SeedHammer"),
        "payload 2 of 2 is written to the SeedHammer".to_owned(),
        "steel plate 1 of 1".to_owned(),
        ST_SH_15_HEAD.to_owned(),
        ST_SH_16.to_owned(),
        "steel plates: no steel copy: ".to_owned(),
    ];
    in_order(&r, &want);
    assert!(
        r.err.contains(&format!("payload 2 of 2: connect the SeedHammer to this computer in BOOTSEL: unplug every other board from this computer, then hold the SeedHammer's BOOTSEL button while you plug its USB cable into this computer, and let go. Press Enter when it is connected{ST_SH_02_NONE_LATER}")),
        "{r:?}"
    );
    assert!(r.err.matches("steel plate ").count() >= 18, "{r:?}");
    let ram = ram_of(&rt);
    let log = fake_log(&common::default_fake_dir(Some(&rt.0)));
    let kinds: Vec<&str> = log
        .iter()
        .map(|l| l.split(' ').next().unwrap_or(""))
        .collect();
    assert_eq!(
        kinds,
        [
            "version", "version", "load", "version", "load", "version", "erase", "save"
        ],
        "{log:?}"
    );
    assert_eq!(
        log[2],
        format!(
            "load --verify {}/plates -t bin -o 0x10E00000",
            ram.display()
        )
    );
}

/// ST-SH-22 (K11): the escape's text.
const ST_SH_22: &str = "the SeedHammer was not erased and may still hold this sitting's sealed payload; mr-sitting goes on without erasing it. Keep the SeedHammer in your custody: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed until it says the region reads back blank, then destroy the plates password paper. If the SeedHammer is already out of your custody, your seeds stand while the plates password paper is in your custody: destroy it when this sitting ends. If that paper may also be lost, treat this sitting's seeds as exposed and run the plan again (new draws make new seeds); a seed you brought and made a new plate for here is exposed too: do not bring it again, bring a different seed, and move any other funds that seed holds; deposit nothing more to this wallet, and once the new plan's wallet exists, move all funds in this wallet to it. Your paper plates and the steel plates checked here stay good while the plates password paper is in your custody.";

/// ST-END-02's `<left>` (K11) with `(4) ` before it and the paper clause after it.
const END_02_LEFT: &str = "(4) the SeedHammer may still hold this sitting's sealed payload: before it leaves your custody, connect it in BOOTSEL and run mr-sitting erase-sealed (if it leaves your custody before that, your seeds stand while the plates password paper is in your custody; if that paper may also be lost, treat this sitting's seeds as exposed and run the plan again (new draws make new seeds); a seed you brought and made a new plate for here is exposed too: do not bring it again, bring a different seed, and move any other funds that seed holds; deposit nothing more to this wallet, and once the new plan's wallet exists, move all funds in this wallet to it), then destroy the paper with the plates password";

const ST_SH_19_LEFT: &str = "steel plates: checked on steel: \"SEED C\"; the SeedHammer was not erased: run mr-sitting erase-sealed before it leaves your custody";

/// The ST-SH-15 line with the escape fill, whole.
fn st_sh_15_escape() -> String {
    format!(
        "{ST_SH_15_HEAD} (unplug every other board, then hold the SeedHammer's BOOTSEL button while you plug its USB cable into this computer, and let go). Press Enter when it is connected. If it cannot be erased (it is lost or broken, or this keeps failing), {ST_SH_15_ESCAPE}"
    )
}

/// The ST-SH-15 line with the ordinary fill, whole.
fn st_sh_15_plain() -> String {
    format!(
        "{ST_SH_15_HEAD} (unplug every other board, then hold the SeedHammer's BOOTSEL button while you plug its USB cable into this computer, and let go). Press Enter when it is connected{ST_SH_15_NONE}"
    )
}

#[test]
fn ms_kit_stuck_escape_end() {
    let ms1 = c_ms1();
    let phrase = "leave the payload on the SeedHammer";
    // The row's answers: the phrase before any try is refused, an empty line tries (call 5 fails),
    // `leave it` is refused, the spaced and capitalised phrase is taken.
    let (rt, r) = sit_c(
        &[("FAKE_PICOTOOL_FAIL", "5:249".to_owned())],
        &[
            "",
            &ms1,
            "",
            phrase,
            "",
            "leave it",
            "  Leave  the payload ON the SeedHammer ",
            "",
            "",
            "",
        ],
    );
    assert_eq!(r.code, 0, "{r:?}");
    let want: Vec<String> = vec![
        st_sh_15_plain(),
        st_sh_15_plain(),
        st_sh_17(249),
        st_sh_15_escape(),
        st_sh_15_escape(),
        ST_SH_22.to_owned(),
        "press Enter to go on".to_owned(),
        ST_SH_19_LEFT.to_owned(),
        END_02_LEFT.to_owned(),
    ];
    in_order(&r, &want);
    assert_eq!(
        r.err_lines()
            .iter()
            .filter(|l| l.contains(ST_SH_16))
            .count(),
        0,
        "no erase read back blank: {r:?}"
    );
    let fake = common::default_fake_dir(Some(&rt.0));
    assert_eq!(fake_log(&fake).len(), 5, "{:?}", fake_log(&fake));
    assert!(!ram_of(&rt).join("erase-check").exists());
    // Plan leg 1: `none` and `skip` at the first ST-SH-15 are refused (ST-SH-15 again).
    let (_rt, r) = sit_c(
        &[("FAKE_PICOTOOL_FAIL", "5:249".to_owned())],
        &["", &ms1, "", "none", "skip", "", "", "", "", ""],
    );
    assert_eq!(r.code, 0, "{r:?}");
    let lines = r.err_lines();
    let first = lines
        .iter()
        .position(|l| *l == st_sh_15_plain())
        .expect("ST-SH-15");
    let again = lines
        .iter()
        .skip(first + 1)
        .take_while(|l| !l.contains("the SeedHammer was not erased"))
        .filter(|l| **l == st_sh_15_plain())
        .count();
    assert_eq!(
        again, 2,
        "ST-SH-15 shown again after `none` and `skip`: {r:?}"
    );
    assert!(
        !r.err.contains("cut no more steel plates in this sitting?"),
        "no ST-SH-03: {r:?}"
    );
}

/// ST-KIT-05's second branch: a folder that exists but is not tmpfs or ramfs
/// (`/proc`) is refused by all three subcommands, exit 2, no picotool call.
#[test]
fn ms_kit_ram_folder_not_tmpfs() {
    let plan = common::fixture("kit-two-cards.txt");
    for args in [
        vec!["kit-write", "--kit", plan.to_str().unwrap()],
        vec!["kit-wipe"],
        vec!["erase-sealed"],
    ] {
        let fake = FakeDir::new();
        let r = dev(&args, Some(Path::new("/proc")), &fake.0, &[]);
        assert_eq!(r.code, 2, "{args:?}: {}", r.err);
        assert_eq!(
            r.err.trim_end(),
            "mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR is not on tmpfs or ramfs): this command needs one for the file picotool reads",
            "{args:?}"
        );
        assert!(fake_log(&fake.0).is_empty(), "{args:?}: no picotool call");
    }
}

/// K9.1's last sentence: the file picotool read is overwritten with zeros, then
/// unlinked. A wrapper picotool keeps a hard link to it; the link must read all
/// zero after the command (a plain unlink would leave the ciphertext there).
#[test]
fn ms_kit_device_file_zeroed() {
    use std::os::unix::fs::PermissionsExt;
    let rt = RuntimeDir::new();
    let fake = FakeDir::new();
    let wrap = FakeDir::new();
    let keep = wrap.0.join("kept.bin");
    let real = common::fake_picotool_dir().join("picotool");
    assert!(real.is_file(), "the fake picotool script exists");
    let script = wrap.0.join("picotool");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nfor a in \"$@\"; do case $a in */refugium-device-*.bin) ln \"$a\" '{}' ;; esac; done\nexec '{}' \"$@\"\n",
            keep.display(),
            real.display()
        ),
    )
    .expect("write the wrapper");
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).expect("chmod");
    let path = format!(
        "{}:{}:{}",
        wrap.0.display(),
        common::fake_picotool_dir().display(),
        std::env::var("PATH").expect("PATH")
    );
    let plan = common::fixture("kit-two-cards.txt");
    let r = dev(
        &["kit-write", "--kit", plan.to_str().unwrap()],
        Some(&rt.0),
        &fake.0,
        &[("PATH", path)],
    );
    assert_eq!(r.code, 0, "{}", r.err);
    let kept = std::fs::read(&keep).expect("the wrapper kept a link");
    assert!(kept.len() > 100, "the link is the payload file's inode");
    assert!(
        kept.iter().all(|b| *b == 0),
        "overwritten with zeros before the unlink"
    );
}

/// K9 (R5): a signal does not leave the device file behind. A signal before the first device
/// step: ST-KIT-14, exit 1, no device step. One during a device step that picotool survives
/// (SIGTERM to mr-sitting alone): the step's own result; the file is unlinked either way.
#[test]
fn ms_kit_signal_unlinks_device_file() {
    let rt = RuntimeDir::new();
    // erase-sealed, SIGTERM during the erase (call 2): the erase and its check finish.
    for sig in ["TERM", "INT", "HUP"] {
        let fake = FakeDir::new();
        std::fs::write(fake.0.join("10E00000.bin"), vec![0x5au8; 65_536]).unwrap();
        let r = dev(
            &["erase-sealed"],
            Some(&rt.0),
            &fake.0,
            &[("FAKE_PICOTOOL_SIGNAL", format!("2:{sig}"))],
        );
        assert_eq!(r.code, 0, "{sig}: {}", r.err);
        assert_eq!(
            r.err.trim_end(),
            "the SeedHammer's sealed payload region is erased and reads back blank",
            "{sig}"
        );
        assert_eq!(fake_log(&fake.0).len(), 3, "{sig}");
        assert_eq!(
            device_files(&rt.0),
            Vec::<String>::new(),
            "{sig}: no device file"
        );
    }
    // A signal during `picotool version` (call 1), before any device step: ST-KIT-14.
    for (args, done) in [
        (vec!["erase-sealed"], "erased"),
        (vec!["kit-wipe"], "written"),
    ] {
        let fake = FakeDir::new();
        let r = dev(
            &args,
            Some(&rt.0),
            &fake.0,
            &[("FAKE_PICOTOOL_SIGNAL", "1:TERM".into())],
        );
        assert_eq!(r.code, 1, "{args:?}: {}", r.err);
        assert_eq!(
            r.err.trim_end(),
            format!(
                "mr-sitting: stopped by a signal before picotool ran: the SeedHammer was not {done}"
            ),
            "{args:?}"
        );
        assert_eq!(
            fake_log(&fake.0),
            vec!["version".to_owned()],
            "{args:?}: no device step"
        );
        assert_eq!(device_files(&rt.0), Vec::<String>::new(), "{args:?}");
    }
}

/// K9 (R6): the kit commands need only a tmpfs or ramfs `$XDG_RUNTIME_DIR`; a
/// `refugium-sitting` folder of another user in it (E-SIT-45's check, a folder these
/// commands never use) does not stop them. The folder is another user's inside
/// `unshare -rm`: a bind mount of `/usr` (root's, unmapped there) at that name.
#[test]
fn ms_kit_foreign_folder_does_not_block() {
    let rt = RuntimeDir::new();
    let fake = FakeDir::new();
    let mut path = std::ffi::OsString::from(common::fake_picotool_dir());
    path.push(":");
    path.push(std::env::var_os("PATH").unwrap_or_default());
    let out = std::process::Command::new("unshare")
        .args([
            "-rm",
            "sh",
            "-c",
            "mkdir \"$XDG_RUNTIME_DIR/refugium-sitting\" && mount --bind /usr \"$XDG_RUNTIME_DIR/refugium-sitting\" && [ \"$(stat -c %u \"$XDG_RUNTIME_DIR/refugium-sitting\")\" != \"$(id -u)\" ] && exec \"$0\" erase-sealed",
        ])
        .arg(common::sitting_bin())
        .env("XDG_RUNTIME_DIR", &rt.0)
        .env("FAKE_PICOTOOL_DIR", &fake.0)
        .env("PATH", &path)
        .output()
        .expect("unshare");
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(0), "{err}");
    assert_eq!(
        err.trim_end(),
        "the SeedHammer's sealed payload region is erased and reads back blank"
    );
    assert_eq!(device_files(&rt.0), Vec::<String>::new());
}

/// ST-KIT-05 (R7 item 4): an empty `XDG_RUNTIME_DIR` is `not set` (XDG: empty is unset).
#[test]
fn ms_kit_empty_runtime_is_not_set() {
    let fake = FakeDir::new();
    let r = dev(
        &["kit-wipe"],
        None,
        &fake.0,
        &[("XDG_RUNTIME_DIR", String::new())],
    );
    assert_eq!(r.code, 2, "{}", r.err);
    assert_eq!(
        r.err.trim_end(),
        "mr-sitting: no RAM-only folder was found (XDG_RUNTIME_DIR is not set): this command needs one for the file picotool reads"
    );
}
