//! M12 stage 4: `mr export --heir-file` (spec §7 `export`): the file's
//! header, window 0's calls and the window rule, its privacy warning; the
//! batches of at most 1,000,000 scripts and the exhaustive counts; the
//! Core-version and parse-error lines.
//!
//! Every card is built from public test seeds (see `m11_common`); no test
//! prints or snapshots seed words.

use crate::m11_common;
use crate::m12_common;

use m11_common::*;
use m12_common::*;
use mr_codec::eval::EpochAxis;
use mr_codec::export as ex;

/// A fresh path for a heir file, under the test target dir (review n-2).
fn heir_path(name: &str) -> String {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("m12-heir");
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name).to_string_lossy().into_owned()
}

fn read(path: &str) -> String {
    let t = std::fs::read_to_string(path)
        .expect("the heir file")
        .replace("\r\n", "\n");
    let _ = std::fs::remove_file(path);
    t
}

#[test]
fn m12_export_flag_heir_file() {
    let fx = Fx::new(OH);
    let path = heir_path("flag.txt");
    let o = export_plates(&fx, &["--heir-file", &path]);
    code(&o, 0);
    assert!(std::path::Path::new(&path).exists());
    // Named by its flag, not its path (review M13a r5, errata E47).
    has(&o, "heir file written (the `--heir-file` path");
    // A value is required.
    code(&export_plates(&fx, &["--heir-file"]), 2);
    // An unwritable path fails.
    let bad = heir_path("no-such-dir/x/heir.txt");
    let o = export_plates(&fx, &["--heir-file", &bad]);
    code(&o, 1);
    has(&o, "cannot write the heir file");
    // Before any output (review r2-N-1 of the fix-list Minors, E51).
    assert!(out(&o).is_empty(), "{}", out(&o));
}

#[test]
fn m12_export_heir_file() {
    let fx = Fx::new(OH);
    let card = fx.card();
    let path = heir_path("quick.txt");
    // Even with --next 2, the file holds window 0.
    let o = export_plates(&fx, &["--heir-file", &path, "--next", "2"]);
    code(&o, 0);
    let t = read(&path);
    // The header: set id, digest, tip, horizon, epoch range.
    assert!(
        t.contains(&format!("set id {}", card.set_id().to_hex())),
        "{t}"
    );
    assert!(t.contains(&card.digest().to_hex()), "{t}");
    assert!(t.contains("tip: height 1,000,000, time 1900000000"), "{t}");
    assert!(t.contains("horizon: 10 years (the default)"), "{t}");
    assert!(t.contains("epochs 0 … "), "{t}");
    // Window 0's main and probe calls.
    let main = ranges(&t).iter().filter(|r| **r == [0, 999]).count();
    let probe = ranges(&t).iter().filter(|r| **r == [900, 999]).count();
    assert!(main > 0 && main == probe, "{t}");
    assert!(!ranges(&t).contains(&[2000, 2999]));
    // The window rule, in a form that needs no tool.
    assert!(t.contains(&ex::window_rule(false)), "{t}");
    assert!(!t.contains("mr export SAME_ARGUMENTS"), "{t}");
    // With --history: both history outputs, and the rule's history part.
    let path = heir_path("history.txt");
    let o = export_plates(&fx, &["--heir-file", &path, "--history"]);
    code(&o, 0);
    let t = read(&path);
    assert!(t.contains(&ex::window_rule(true)), "{t}");
    assert!(t.contains("address-index window 0: indexes 0 … 19"), "{t}");
    assert_eq!(calls(&t, "importdescriptors").len(), 1, "{t}");
}

#[test]
fn m12_export_heir_file_privacy() {
    let fx = Fx::new(OH);
    let path = heir_path("privacy.txt");
    let o = export_plates(&fx, &["--heir-file", &path]);
    code(&o, 0);
    assert!(err(&o).contains(ex::PRIVACY), "{}", err(&o));
    lacks(&export_plates(&fx, &[]), "privacy: this file holds");
}

#[test]
fn m12_export_batches_1m() {
    // 601 members: 1,202 descriptors. A main call holds at most 1,000
    // descriptors (1,000,000 scripts), a probe call 10,000. The calls read
    // their JSON from stdin (errata E51 item 4, owner ruling 2026-10-01), so
    // no shell-argument limit splits them further: 1,000 + 202 main, all
    // 1,202 in one probe call.
    let fx = Fx::new(OH);
    let p = plates(&fx);
    let o = export(&fx, &["--keys", &p[0], &p[1], "--epochs", "0..600"]);
    code(&o, 0);
    let t = out(&o);
    let mains: Vec<String> = lines_with(&t, "main call ");
    let probes: Vec<String> = lines_with(&t, "probe call ");
    let sizes: Vec<usize> = calls(&t, "scantxoutset")
        .iter()
        .map(|c| c.as_array().unwrap().len())
        .collect();
    assert_eq!(sizes, vec![1000, 202, 1202], "{mains:?} {probes:?}");
    assert_eq!(mains.len(), 2);
    assert_eq!(probes.len(), 1);
    assert!(
        mains[0].contains("main call 1 of 2: 1,000 descriptors, 1,000,000 scripts"),
        "{}",
        mains[0]
    );
    // The library split by script count.
    let b = ex::batches(2_500, ex::QUICK_WINDOW);
    assert_eq!(b, vec![0..1000, 1000..2000, 2000..2500]);
    assert_eq!(ex::batch_count(1_215_360, ex::QUICK_WINDOW), 1_216);
    assert_eq!(ex::MAX_BATCH_SCRIPTS, 1_000_000);
}

#[test]
fn m12_export_vec_exhaustive_counts() {
    // Spec §7 "Recovery": the example set at Δ = 26,280 has 18,990 epochs
    // and, at S = 32, 1,215,360 descriptors; each batch is far under
    // Core's 32 MiB request cap.
    let fx = Fx::new("wsh(or_d(pk(@0),and_v(v:pkh(@1),after(952560))))").axis(EpochAxis {
        delta_height: Some(26_280),
        ..HEIGHT
    });
    let card = fx.card();
    let last = card.evaluator().set_last_valid_epoch().unwrap();
    assert_eq!(last + 1, 18_990);
    let c = mr_codec::guard::scan_cost(last + 1, 32);
    assert_eq!(c.descriptors, 1_215_360);
    // One batch of 1,000 of the card's own objects (a full-length
    // descriptor) against the cap.
    let p = plates(&fx);
    let o = export(&fx, &["--keys", &p[0], &p[1], "--epochs", "0..0"]);
    code(&o, 0);
    let obj = scan_objects(&out(&o))[0].to_string();
    let batch: Vec<String> = (0..1000).map(|_| obj.clone()).collect();
    let body = ex::call_array(&batch);
    assert!(body.len() < 32 * 1024 * 1024 / 8, "{} bytes", body.len());
}

#[test]
fn m12_export_print_core_versions() {
    let text =
        "needs Core v24 or later for `wsh()` miniscript, v26 or later for `tr()` miniscript leaves";
    let fx = Fx::new(OH);
    let path = heir_path("versions.txt");
    let o = export_plates(&fx, &["--heir-file", &path]);
    code(&o, 0);
    let t = out(&o);
    // Beside the quick-scan calls: before the first call.
    let at = t.find(text).expect("the Core-version line");
    assert!(at < t.find("scantxoutset start").unwrap());
    assert!(read(&path).contains(text));
}

#[test]
fn m12_export_parse_error_upgrade_node() {
    let o = export_plates(&Fx::new(OH), &[]);
    code(&o, 0);
    has(
        &o,
        "a descriptor parse error means the node is on another network than the card (testnet: run the calls as printed, against a testnet node) or too old for the descriptor: rerunning cannot help, so check the node's network (`getblockchaininfo`'s `chain`), then upgrade the node",
    );
}
