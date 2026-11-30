//! E45 build follow-ups folded with M12 (spec SPEC_ERRATA E45, build
//! impact (5) and (6)): `current` prints the earlier slots' answers and
//! refusals before a later slot ends the run, and the usage errors (exit 2)
//! are the spec's closed list, every other refused argument exiting 1.
//!
//! Every card is built from public test seeds (see `m11_common`); no test
//! prints or snapshots seed words.

use crate::m11_common;
use crate::m12_common;

use m11_common::*;
use mr_codec::eval::EpochAxis;
use mr_codec::header::OwnMark;
use std::process::Output;

const OH_TIME: &str = "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1950000000))))";
const TIME_AXIS: EpochAxis = EpochAxis {
    delta_height: None,
    delta_time: Some(15_778_800),
    anchor_height: None,
    anchor_time: None,
};

fn current(fx: &Fx, rest: &[&str]) -> Output {
    let mut a = args("current", &fx.strings(), &[]);
    a.extend(["--network".to_owned(), fx.network.to_string()]);
    a.extend(tip_args());
    a.extend(rest.iter().map(|s| (*s).to_owned()));
    mr(&a)
}

fn marked(mut fx: Fx) -> Fx {
    let n = fx.rows.len();
    fx.own_wallet = Some(vec![
        OwnMark::Marked {
            open_consent: false,
        };
        n
    ]);
    fx
}

#[test]
fn m12_fold_current_refusals_before_run_end() {
    // Slot 0 answered, marked row 1 refused (it ends within the heir's
    // scan), marked row 2 leaves no spending path and ends the run: slot 0's
    // answer and row 1's refusal both print before the run ends.
    let fx = marked(Fx::new(m12_common::OH).rows(&["keep shift:-24", "off off"]));
    let o = current(&fx, &["--lead", "1y"]);
    code(&o, 1);
    has(&o, "slot 0: epoch ");
    has(
        &o,
        "wallet at slot 1: within the heir's scan this slot gives no lead of `--min-lead` 30d (the default) (the longest is none): move to a new set",
    );
    // The ending refusal of a marked row is labelled like its other
    // refusals (review M12 r2 n-r2-1).
    has(&o, "wallet at slot 2: the row leaves no spending path");
    // Slot 0 refused, marked row 1 leaves no path: slot 0's refusal prints.
    let fx = marked(Fx::new(OH_TIME).axis(TIME_AXIS).rows(&["off off"]));
    let o = current(&fx, &["--lead", "10y"]);
    code(&o, 1);
    // Its text names its slot, so it takes no "slot 0: " label.
    has(&o, "mr: no epoch of slot 0 meets lead 10y");
    has(&o, "wallet at slot 1: the row leaves no spending path");
    // The refusals print in slot order, the ending error last.
    let e = err(&o);
    let (r0, r1) = (
        e.find("no epoch of slot 0").unwrap(),
        e.find("leaves no spending path").unwrap(),
    );
    assert!(r0 < r1, "{e}");
}

/// Every `.rs` file under `dir`, recursively (review M12 r2 n-r2-2), by
/// its path relative to `dir`, sorted.
fn sources(dir: &std::path::Path) -> Vec<(String, String)> {
    let mut out = Vec::new();
    // design/SPEC_mr_codec_api.md P2: the code moved into `mr-codec`'s `app`
    // tree is scanned as the CLI file it came from.
    for root in [dir.to_path_buf(), dir.join("../../mr-codec/src/app")] {
        if !root.is_dir() {
            continue;
        }
        let mut stack = vec![root.clone()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).unwrap() {
                let p = e.unwrap().path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let name = p
                        .strip_prefix(&root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/");
                    let text = std::fs::read_to_string(&p).unwrap().replace("\r\n", "\n");
                    out.push((name, text));
                }
            }
        }
    }
    let mut joined: std::collections::BTreeMap<String, String> = Default::default();
    for (name, text) in out {
        joined.entry(name).or_default().push_str(&text);
    }
    joined.into_iter().collect()
}

/// Every `Failure::usage` site in the CLI's source, by the first string
/// literal after it (the message's opening words).
fn usage_sites() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    for (name, text) in sources(&dir) {
        let mut rest = text.as_str();
        while let Some(i) = rest.find("Failure::usage(") {
            rest = &rest[i + "Failure::usage(".len()..];
            let q = rest.find('"').unwrap();
            let lit = &rest[q + 1..];
            let end = lit.find('"').unwrap();
            out.push((name.clone(), lit[..end].to_owned()));
        }
    }
    out
}

#[test]
fn m12_fold_usage_error_closed_list() {
    // Spec §7 "Input and output": the closed list of post-parse usage
    // errors. Each site is one of: member/address given no keys or seeds;
    // a malformed or repeated `@i=`; `verify --against` empty or blank;
    // and `--seed-language`/`--accept-seed-language` without `--seeds`.
    // (E45 (6)'s post-parse `--network` check for a verb whose arguments
    // the parser did not yet read went with M13b's `upgrade`, the last
    // such verb.) Card
    // arguments (non-mr1 values, seed words, ms1/mk1/md1 strings) are
    // refused by the parser (`CardString`), so exit 2 without a site here.
    let want: Vec<(&str, &str)> = vec![
        (
            "address.rs",
            "address needs the keys: --keys MK1_PLATES or --seeds -",
        ),
        // Fold I (spec §7 `mr child`, §5c *Root mode*): a root's
        // passphrase given as an argument, and a `--letters` letter outside
        // the root's mask, read from stdin after the parser ran.
        (
            "child.rs",
            "a root's passphrase is typed at the prompt, never on the command line",
        ),
        // W-14 stage 3 (spec 3.2): a plate naming no letter, read with no
        // card and no `--letters`, replaces Fold J's AT20 usage site.
        (
            "child.rs",
            "this plate names no letter: give a card of this set (MR1_CARD), or `--letters` from the kit notes' index line, or `--letters B,C,D,E,F,G,H,I,J,K,L,M,N,O,P` to grow every letter and keep those a card names",
        ),
        // Errata E91 (§5c, §7 Input and output): a `--passphrase` value
        // that is not `N=-` or `L=-` (exit 2).
        (
            "common.rs",
            "`--passphrase` value {k}: type the passphrase at its prompt, never on the command line: give `--passphrase N=-` (N the seed's position in `--seeds`, from 1) or `--passphrase L=-` (L its letter)",
        ),
        // Errata E92 (§7 Input and output): a `--seeds` value on the
        // command line (exit 2).
        (
            "common.rs",
            "`--seeds` value {k}: type the seeds at their prompt, never on the command line: give `--seeds -`",
        ),
        // Spec PR 50 (§7 `--seat-check`): a value's usage error found once
        // the run's values are read together (a repeat, a missing set id),
        // in the parser's form with the value's argv position.
        (
            "common.rs",
            "invalid value for '--seat-check <[SET_ID:]@I=sc:HEX>' at position {at} (not echoed): {reason}",
        ),
        // Fold I (spec §3 *Shapes*): T14, a `--shape` past the card's last
        // shape, read once the card is (usage), each shape listed after it.
        ("common.rs", "{e}\\n{}"),
        // Fold I FI-6 (spec §5c *Root mode*: "`create` accepts `hot`, in any
        // case, as a `--seat-map` item … only at the `--hot` seat's
        // position (elsewhere, or in a run with no hot seat, usage"): read
        // with the seat map, after the keys.
        (
            "create.rs",
            "`--seat-map`: item {} is `hot`, but that seat is not this run's hot seat",
        ),
        // Fold I FI-4 (spec §3 *Shapes*: "`--room` with `--shapes` on an md1
        // without the path convention is refused"; FOLLOWUPS
        // `mr-upgrade-room-text`): `upgrade --room` on such an md1, read
        // once the md1 is.
        (
            "create.rs",
            "`--room` needs the path convention: this md1 card's origin paths are not the Refugium path convention, so `upgrade` cannot reserve room for later shapes on it",
        ),
        // Errata E51 "fix-list Minors and Nits": a missing tip in `create`
        // and `upgrade`, as the parser makes it elsewhere.
        (
            "create.rs",
            "{verb} needs the tip: --height H --time T (the tool never reads the machine's clock; they are `blocks` and `mediantime` in your node's `bitcoin-cli getblockchaininfo`)",
        ),
        // Fold J slice J1 (spec §5d *What `create` checks, in order*, step
        // 4): the addenda answer's two usage texts, `chain_text`'s, each
        // site found by the first literal after it (the next `--supersedes`
        // of the run's flag test).
        ("create/chainrun.rs", "--supersedes"),
        ("create/chainrun.rs", "--supersedes"),
        // Step 4b (plan-owned erratum, Fable whole-diff fold J create I-1):
        // no `--no-other-retired-cards` on a successor chain,
        // `chain_text::retired_cards_answer_needed`, found by the first
        // literal after it (step 5's `--supersedes`).
        ("create/chainrun.rs", "--supersedes"),
        // Fold J slice J1 (spec §5d *What `create` checks, in order*, step
        // 7; plan D12): a successor's six usage texts, `chain_text`'s (a
        // carry-over's shape or field flag, a room successor's template, a
        // room successor without `--shapes`, a carry-over without
        // `--replace`, a `--replace` seat no card has, a seat given twice),
        // each found by the first literal after it.
        ("create/chainrun.rs", "template"),
        ("create/chainrun.rs", "--replace"),
        ("create/chainrun.rs", "--replace"),
        ("create/chainrun.rs", "--replace"),
        (
            "create/chainrun.rs",
            "a room successor without `--shapes` was refused above",
        ),
        (
            "create/chainrun.rs",
            "a room successor without `--shapes` was refused above",
        ),
        // Spec PR 45 and 47 (§7 *Input and output*: the syntax of the
        // record flags): a `--hot-record` value read again after the
        // parser checked it, so never reached on a parsed line.
        ("create/hotrun.rs", "{}: {why}"),
        // Fold J slice J2 (spec §5e *What `create` checks: the J2 steps*,
        // step 1): T25 (AT23, `mr_codec::chain_text::at23`), found by the
        // first literal after it (the `--root` value test's "-").
        ("create/rootrun.rs", "-"),
        // Fold I FI-6 (spec §7 `create` *Shapes and root mode*; §5c *Root
        // mode*): `--root`'s value, `--root-label-set-id` without `--root -`,
        // a root's passphrase on the command line, and T16 (a `--root` run
        // takes `--seat-map`), all read after the parser.
        (
            "create/rootrun.rs",
            "`--root` value {}: type the root at its prompt, never on the command line",
        ),
        (
            "create/rootrun.rs",
            "`--root-label-set-id` labels a root plate: give it with `--root -`",
        ),
        (
            "create/rootrun.rs",
            "a root's passphrase is typed at the prompt, never on the command line",
        ),
        (
            "create/rootrun.rs",
            "a `--root` run takes `--seat-map` with every cold seat's letter (`hot` for the hot seat: `create` prints the letter the search took)",
        ),
        // Fold J slice J2 (spec §5e *Root-made seats: `--root-letters`*):
        // `--supersedes` with `--root -` and no `--root-letters`
        // (`mr_codec::chain_text::ROOT_LETTERS_NEEDED`), found by the first
        // literal after it (T10's "--sibling").
        ("create/rootrun.rs", "--sibling"),
        // W-14 stage 1 (spec §5e *Root-made seats: `--root-letters`*,
        // refusals 1 to 4 of the values read together,
        // `mr_codec::chain_text::root_letters`): found by the first literal
        // after it (T10's "--sibling").
        ("create/rootrun.rs", "--sibling"),
        // W-14 stage 1 (spec §5e *`--grown none`*: "Given twice or more:
        // usage", `mr_codec::chain_text::GROWN_TWICE`): found by the first
        // literal after it (T10's "--sibling").
        ("create/rootrun.rs", "--sibling"),
        // W-14 stage 3 (spec 3.3, G11): `--accept-grown-cosigner` with no
        // co-signer's seat grown, found by the first literal after it
        // (G10b's doc comment "seed <n>").
        ("create/rootrun.rs", "seed <n>"),
        ("keys.rs", "{what}: a binding is `@i=KEY`"),
        ("keys.rs", "{what}: `@i` takes a seat number"),
        ("keys.rs", "`@{seat}=` is given twice: bind each seat once"),
        // Fold J slice J3 (spec §5f *What `mr lost-or-stolen` checks, in
        // order*, steps 2, 4 and 5): the verb's usage refusals, through its
        // one site (`lost_or_stolen::usage`), found by the first literal
        // after it (`is_mr1`'s "mr1").
        ("lost_or_stolen.rs", "mr1"),
        (
            "member.rs",
            "member needs the keys: --keys MK1_PLATES or --seeds -",
        ),
        // Spec §18 item 3 (a), (b): a `--passphrase-stdin` or
        // `--passphrase-file` value that is no key, refused (exit 2) before
        // any question.
        (
            "passphrase.rs",
            "`{STDIN}` value {}: give the seed's position in `--seeds` (from 1) or its letter (A to P), never the passphrase itself",
        ),
        (
            "passphrase.rs",
            "`{FILE}` value {}: give KEY=PATH, KEY the seed's position in `--seeds` (from 1) or its letter (A to P) and PATH the file that holds its passphrase, never the passphrase itself",
        ),
        // Fold I (spec §7 `mr root`): a flip count other than 237, read
        // from stdin ("usage, \"coins: give exactly 237 flips …\"").
        // Fold J, slice J1 (spec §7 `mr procedure`): an unknown page name,
        // `mr_codec::chain_text::unknown_procedure`, built outside the call.
        ("procedure.rs", ""),
        // W-14 stage 3 (spec 3.2): `mr root --letters none` beside other
        // letters.
        ("root.rs", "`--letters none` names no letter: give it alone"),
        ("root.rs", "coins: {}"),
        ("seat.rs", "--seed-language {n}=…: no --seeds given"),
        ("seat.rs", "--accept-seed-language {n}: no --seeds given"),
        // Fold I FI-4 (spec §7 `units`, §3 *Shapes*: `units` takes `--shape
        // k`): `--shape` beside a template or an md1 card, which have no
        // shapes, read once the input is.
        (
            "units.rs",
            "`--shape` picks a shape of an mr1 card: a template or an md1 card has no shapes, so give an mr1 card or leave `--shape` out",
        ),
        // Errata E91: `verify` given any `--passphrase` (exit 2).
        (
            "verify.rs",
            "`verify` takes no `--passphrase`: give seed {l}'s passphrase with `--passphrase-stdin {l}` or `--passphrase-file {l}=PATH`, or type it at the prompt `--hot-parent-passphrase yes` asks with when neither is given; a passphrase is never typed on the command line",
        ),
        ("verify.rs", "--against needs an md1 card"),
        // The parentage form's `--hot-record` and `--hot-parent-fp`, read
        // again after the parser checked them (spec PR 45 and 47).
        ("verify/parentage.rs", "`--hot-record`: {why}"),
        ("verify/parentage.rs", "`--hot-parent-fp`: {why}"),
    ];
    let got = usage_sites();
    let got: Vec<(&str, &str)> = got.iter().map(|(f, m)| (f.as_str(), m.as_str())).collect();
    assert_eq!(got, want, "a Failure::usage site outside the closed list");
    // Exit 2 is reached only through `Failure::usage` and the parser: the
    // code itself is named nowhere else (review M12 r2 n-r2-2).
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let named: Vec<String> = sources(&dir)
        .into_iter()
        .filter(|(_, t)| t.contains("exit_codes::USAGE") || t.contains("USAGE:"))
        .map(|(n, _)| n)
        .collect();
    assert_eq!(
        named,
        ["common.rs", "exit_codes.rs", "lib.rs", "main.rs"],
        "exit code 2 named outside the parser path"
    );
    // Nor passed as a bare literal 2 to an exit constructor (review M12 r3
    // n-r3-2): `code: 2`, `ExitCode::from(2)`, `exit(2)`, `Ok(2)`.
    let literal: Vec<String> = sources(&dir)
        .into_iter()
        .filter(|(_, t)| {
            let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
            ["code:2", "ExitCode::from(2", "exit(2", "Ok(2"]
                .iter()
                .any(|p| {
                    t.match_indices(p).any(|(at, m)| {
                        !t[at + m.len()..].starts_with(|c: char| c.is_ascii_digit() || c == '.')
                    })
                })
        })
        .map(|(n, _)| n)
        .collect();
    assert!(
        literal.is_empty(),
        "exit code 2 as a bare literal in {literal:?}"
    );

    // `export`'s refused arguments are not on the list: exit 1.
    let fx = m12_common::r21_fx(false);
    let o = m12_common::export_tip(&fx, &[]);
    code(&o, 1);
    has(&o, "export needs the keys: --keys MK1_PLATES or --seeds -");
    let fx = Fx::new(m12_common::OH);
    let p = m12_common::plates(&fx);
    let o = m12_common::export(&fx, &["--keys", &p[0], &p[1]]);
    code(&o, 1);
    has(&o, "this card has an epoch axis: give the tip");
    // Listed ones stay 2 (member with no keys; a repeated binding).
    let fx = Fx::new(m12_common::OH);
    let mut a = args("member", &fx.strings(), &["--epoch", "0", "--slot", "0"]);
    a.extend(["--network".to_owned(), fx.network.to_string()]);
    a.extend(tip_args());
    let o = mr(&a);
    code(&o, 2);
    has(&o, "member needs the keys");
}
