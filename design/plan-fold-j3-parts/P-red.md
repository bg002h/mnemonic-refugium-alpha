# Section P: RED blocks (step 1)

Rows of section P, all in `crates/mr-cli/tests/fj3_pages.rs` (row table:
author P, home P), appended by R801: TRACE's twelve rows and the two rows
this section adds (`fj3_proc_ms_encode_runs`, r1 M-8's `ms encode` part;
`fj3_proc_first_steps_live_card`, r3 M-3), each new row also in
`P-planowned.md`. R800 appends the section's helpers to `fj3_common`
(`P_J3_PAGES`, `p_tip_fill`, `p_spec_page`, `p_page_exactly`, `p_fill`,
`p_spec_5c_body`, `p_replacing_a_seat_paras`), each with a `///` line naming its rows.
R802 to R810 rewrite the existing tests J3 changes (TRACE *Rows J3
changes*; Build impact (12)'s page rows): `fj1_proc.rs`'s `LIST`,
`fj1_proc_list` and `fj1_proc_help_appends_pages` (27 lines; the help
ends with J3's seven pages); `fj2_pages.rs`'s `fj2_proc_page_replacing_a_seat`
and `fj2_proc_list_and_help` (the page with §5f item 2's parenthesis; J2's
three pages followed by J3's seven) and `fj2_proc_later_cards_text`
("Later cards" without "Loss and theft are a later version of `mr`'s.",
which J3 removes); and the body of
`fi_help_prints_the_thirteen_procedures_word_for_word` (`fi10_pointer.rs`),
which stays `#[ignore]`d at RED (step P's GREEN edit P12 un-ignores it).
E800 fixes TRACE row `fj3_proc_page_heir_chain`'s H-plate leg (measured).

The five rewritten tests run at RED and fail until step P (they pin J3's
pages): the lead adds each to `rows.md` (home P, author P), with the two
new rows: `fj1_proc_list` and `fj1_proc_help_appends_pages` (file
`fj1_proc.rs`), `fj2_proc_page_replacing_a_seat`, `fj2_proc_list_and_help`
and `fj2_proc_later_cards_text` (file `fj2_pages.rs`),
`fj3_proc_ms_encode_runs` and `fj3_proc_first_steps_live_card` (file
`fj3_pages.rs`).

Every expected text is a literal copied from the TRACE row (or from the
spec, read from the spec file, as J1's and J2's page rows read it: §5f's
pages by `fj2_common::spec_page_of("5f", …)`, §5c's sections by
`p_spec_5c_body`), `<x>` filled from the fixtures; no row reads
`mr_codec::error`'s pages or `lost_text`. At RED every row fails: J3's
seven pages are unknown (`mr procedure <name>` exits 2, and
`fj2_common::procedure_page` asserts exit 0), the "Replacing a seat"
page holds the old parenthesis, and `mr procedure
restoring-from-the-root-plate` and `a-forgotten-passphrase` print the
texts J3 retires (measured: *Machine checks* in `P-green.md`).

#### Edit R800: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust

// ---- section P's helpers (plan step 1, section P) --------------------------

/// Rows `fj3_proc_list_and_help`, `fj3_proc_page_*` (section P): page
/// `title` of spec §5f *`mr procedure`: J3's pages*, read from the spec
/// (`fj2_common::spec_page_of`, never from `mr_codec`), asserted to hold
/// `n` paragraphs.
pub fn p_spec_page(title: &str, n: usize) -> Vec<String> {
    let paras = crate::fj2_common::spec_page_of("5f", title);
    assert_eq!(paras.len(), n, "page {title:?}: {n} paragraphs in §5f");
    paras
}

/// Rows `fj3_proc_page_*` (section P): `mr procedure <name>`'s stdout
/// (exit 0, empty stderr: `fj2_common::procedure_page`), asserted to be
/// exactly `title`, an empty line, then `paras` separated by an empty line.
pub fn p_page_exactly(name: &str, title: &str, paras: &[String]) -> String {
    let p = crate::fj2_common::procedure_page(name);
    assert_eq!(
        p,
        format!("{title}\n\n{}\n", paras.join("\n\n")),
        "`mr procedure {name}`"
    );
    p
}

/// Rows `fj3_proc_*` and `fj3_at66_completed_by_refusals` (section P, run
/// what you print): the words of the printed command `cmd`
/// (`fj1_common::shell_words`), first each flag of `drop` removed with the
/// word after it, then each word that is a placeholder of `fill` replaced,
/// in place, by its values; asserts the first word is "mr" and returns the
/// rest (`mr`'s arguments). A flag of `drop` or a placeholder of `fill`
/// that `cmd` does not hold fails the row.
pub fn p_fill(cmd: &str, fill: &[(&str, Vec<String>)], drop: &[&str]) -> Vec<String> {
    let mut w = crate::fj1_common::shell_words(cmd);
    assert_eq!(w.first().map(String::as_str), Some("mr"), "{cmd}");
    for f in drop {
        let at = w
            .iter()
            .position(|x| x == f)
            .unwrap_or_else(|| panic!("no {f} in {cmd}"));
        w.drain(at..at + 2);
    }
    for (k, _) in fill {
        assert!(w.iter().any(|x| x == k), "no {k} in {cmd}");
    }
    let mut a = Vec::new();
    for x in w.into_iter().skip(1) {
        match fill.iter().find(|(k, _)| *k == x) {
            Some((_, v)) => a.extend(v.iter().cloned()),
            None => a.push(x),
        }
    }
    a
}

/// Rows `fj3_proc_rpi_restoring_when`, `fj3_proc_rpi_forgotten_and_later_cards`
/// (section P): the body of section `name` of spec §5c's copy of the
/// procedures, read from the spec as `fi10_pointer.rs` reads it (the block
/// from the line "  If a seat's key is in doubt" to the line before "  The
/// texts that end with <the seat-key pointer>", its two-space indent
/// removed): the lines after `name`'s heading line and the empty line
/// below it, up to the heading line `next`, trailing empty lines dropped.
pub fn p_spec_5c_body(name: &str, next: &str) -> String {
    let spec = crate::fj2_common::spec_file_text();
    let lines: Vec<&str> = spec.lines().collect();
    let s = lines
        .iter()
        .position(|l| *l == "  If a seat's key is in doubt")
        .expect("the procedures' first heading");
    let e = (s..lines.len())
        .find(|&k| lines[k].starts_with("  The texts that end with <the seat-key pointer>"))
        .expect("the procedures' end");
    let block: Vec<&str> = lines[s..e]
        .iter()
        .map(|l| l.strip_prefix("  ").unwrap_or(l))
        .collect();
    let at = block
        .iter()
        .position(|l| *l == name)
        .unwrap_or_else(|| panic!("no heading line {name:?} in §5c"));
    let end = (at + 1..block.len())
        .find(|&k| block[k] == next)
        .unwrap_or_else(|| panic!("no heading line {next:?} after {name:?} in §5c"));
    assert_eq!(block[at + 1], "", "an empty line after {name:?}");
    let mut body: Vec<&str> = block[at + 2..end].to_vec();
    while body.last().is_some_and(|l| l.trim().is_empty()) {
        body.pop();
    }
    body.join("\n")
}

/// Rows `fj2_proc_page_replacing_a_seat`, `fj2_proc_list_and_help`,
/// `fj1_proc_help_appends_pages`' tail and
/// `fi_help_prints_the_thirteen_procedures_word_for_word` (section P): §5e's
/// page "Replacing a seat" as J3 prints it, read from the spec: its
/// paragraphs (`fj2_common::spec_page_of("5e", …)`) with the first
/// paragraph's parenthesis replaced as spec §5f *What J3 changes in §5c,
/// §5d, §5e, §7 and §7a*, item 2, says: the parenthesis from "(choose word
/// 1" to "used one)" gives way to the one item 2 quotes after "reads
/// instead", with the line breaks §5f gives it (indent removed). Asserts
/// each parenthesis, its whitespace squeezed, is TRACE
/// `fj3_proc_replacing_a_seat_clause`'s.
pub fn p_replacing_a_seat_paras() -> Vec<String> {
    const OLD: &str = "(choose word 1 from a free letter's words; `mr create` lists them when it refuses a used one)";
    const NEW: &str = "(choose word 1 from a free letter's words; `mr lost-or-stolen` prints a fresh letter for each seat it tells you to replace, and `mr create` lists the free letters when it refuses a used one)";
    let spec = crate::fj2_common::spec_file_text();
    let lines: Vec<&str> = spec.lines().collect();
    let a = lines
        .iter()
        .position(|l| {
            l.starts_with("2. §5e, page \"Replacing a seat\", first paragraph: its parenthesis")
        })
        .expect("§5f *What J3 changes*, item 2");
    let b = (a + 1..lines.len())
        .find(|&k| lines[k].starts_with("3. "))
        .expect("§5f *What J3 changes*, item 3");
    let item = lines[a..b]
        .iter()
        .map(|l| l.trim())
        .collect::<Vec<_>>()
        .join("\n");
    let old_at = item
        .find("its parenthesis\n\"(")
        .expect("item 2's first parenthesis")
        + "its parenthesis\n\"".len();
    let old_end = old_at + item[old_at..].find(")\" reads instead").expect("its end") + 1;
    assert_eq!(crate::fj2_common::squeezed(&item[old_at..old_end]), OLD);
    let new_at = item
        .find("reads instead \"(")
        .expect("item 2's second parenthesis")
        + "reads instead \"".len();
    let new_end = new_at
        + item[new_at..]
            .find(")\" (design note AT78")
            .expect("its end")
        + 1;
    let new = &item[new_at..new_end];
    assert_eq!(crate::fj2_common::squeezed(new), NEW);
    let mut paras = crate::fj2_common::spec_page_of("5e", "Replacing a seat");
    let p = paras[0].clone();
    assert_eq!(p.matches("(choose word 1").count(), 1, "{p}");
    let s = p.find("(choose word 1").expect("the parenthesis");
    let e = s + p[s..].find("used one)").expect("its end") + "used one)".len();
    assert_eq!(crate::fj2_common::squeezed(&p[s..e]), OLD);
    paras[0] = format!("{}{new}{}", &p[..s], &p[e..]);
    paras
}

/// Rows `fj3_proc_*` (section P): J3's seven pages (spec §5f *`mr
/// procedure`: J3's pages*), `(name, title)`, in their order.
pub const P_J3_PAGES: [(&str, &str); 7] = [
    (
        "something-is-lost-or-stolen-first-steps",
        "Something is lost or stolen: first steps",
    ),
    (
        "a-seed-plate-or-signer-is-stolen",
        "A seed plate or signer is stolen",
    ),
    ("the-root-plate-is-stolen", "The root plate is stolen"),
    (
        "a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen",
        "A card copy or an mk1 plate copy is lost or stolen",
    ),
    ("a-lost-item-kept-as-lost", "A lost item, kept as lost"),
    (
        "an-heir-finds-a-chain-in-the-kit",
        "An heir finds a chain in the kit",
    ),
    ("the-journal-first-pages", "The journal: first pages"),
];

/// Rows `fj3_proc_*` (section P, run what you print): the tip as a
/// printed command's H and T fills (TRACE: every run passes the tip).
pub fn p_tip_fill() -> Vec<(&'static str, Vec<String>)> {
    vec![("H", vec![H.to_string()]), ("T", vec![T.to_string()])]
}
````

#### Edit R801: `crates/mr-cli/tests/fj3_pages.rs` (append)

````rust

#[test]
fn fj3_proc_list_and_help() {
    // Spec §5f *`mr procedure`: J3's pages*: `mr procedure` lists J3's
    // seven pages after "A new set when letters run out", in this order
    // (27 lines); `mr --help` prints them after it, in the same order, and
    // they end it.
    let o = run(&s(&["procedure"]));
    exit(&o, 0);
    let ls = lines(&out(&o));
    assert_eq!(ls.len(), 27, "{ls:?}");
    assert_eq!(
        ls[19..],
        s(&[
            "a-new-set-when-letters-run-out: A new set when letters run out",
            "something-is-lost-or-stolen-first-steps: Something is lost or stolen: first steps",
            "a-seed-plate-or-signer-is-stolen: A seed plate or signer is stolen",
            "the-root-plate-is-stolen: The root plate is stolen",
            "a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen: A card copy or an mk1 plate copy is lost or stolen",
            "a-lost-item-kept-as-lost: A lost item, kept as lost",
            "an-heir-finds-a-chain-in-the-kit: An heir finds a chain in the kit",
            "the-journal-first-pages: The journal: first pages",
        ])[..]
    );
    // The help: "A new set when letters run out" (§5e), then the seven,
    // each its title, an empty line and its paragraphs as §5f gives them.
    let mut tail = vec![format!(
        "A new set when letters run out\n\n{}",
        spec_page_of("5e", "A new set when letters run out").join("\n\n")
    )];
    for (_, t) in P_J3_PAGES {
        tail.push(format!("{t}\n\n{}", spec_page_of("5f", t).join("\n\n")));
    }
    let help = mr_help();
    assert!(
        help.trim_end()
            .ends_with(&format!("\n\n{}", tail.join("\n\n"))),
        "\"A new set when letters run out\", then J3's seven pages, end `mr --help`:\n{help}"
    );
}

#[test]
fn fj3_proc_page_first_steps() {
    // Spec §5f, "Something is lost or stolen: first steps": its title, an
    // empty line and the body's four paragraphs exactly.
    let (name, title) = P_J3_PAGES[0];
    let paras = p_spec_page(title, 4);
    let p = p_page_exactly(name, title, &paras);
    // Run what you print: its first command.
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD");
    assert_eq!(
        shell_words(&cmd),
        s(&[
            "mr",
            "lost-or-stolen",
            "MR1_CARD",
            "ITEM",
            "--card",
            "OTHER_CARD",
            "--held",
            "SEATS",
            "--network",
            "NET",
            "--height",
            "H",
            "--time",
            "T",
        ])
    );
    // N's kit: MR1_CARD = N's strings, ITEM = `ms1@2`, no `--card`, SEATS
    // = `@0`, NET = testnet: exit 0.
    let n = n();
    let mut fill = vec![
        ("MR1_CARD", n.strings.clone()),
        ("ITEM", s(&["ms1@2"])),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &["--card"]));
    exit(&o, 0);
    // S, the live card, with `--card <N's strings>` (review r2 I-1): exit
    // 0, no stderr line holds "is retired".
    let s_card = s_(&n);
    let mut fill = vec![
        ("MR1_CARD", s_card.strings.clone()),
        ("ITEM", s(&["ms1@2"])),
        ("OTHER_CARD", vec![n.value()]),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &[]));
    exit(&o, 0);
    assert!(
        err_lines(&o).iter().all(|l| !l.contains("is retired")),
        "{}",
        all(&o)
    );
}

#[test]
fn fj3_proc_page_seed_stolen() {
    // Spec §5f, "A seed plate or signer is stolen": its title, an empty
    // line and the body's eight paragraphs exactly.
    let (name, title) = P_J3_PAGES[1];
    let p = p_page_exactly(name, title, &p_spec_page(title, 8));
    holds(
        &squeezed(&p),
        "Everything stored with a stolen item is suspect: name too, plain, every plate or signer that was at the same place. Never load a replacement seed on a signer that was there",
    );
}

#[test]
fn fj3_proc_page_root_stolen() {
    // Spec §5f, "The root plate is stolen": its four paragraphs exactly.
    let (name, title) = P_J3_PAGES[2];
    let p = p_page_exactly(name, title, &p_spec_page(title, 4));
    holds(
        &squeezed(&p),
        "A root plate found again is still treated as stolen: its words may have been copied.",
    );
    // Run what you print: its step 1 command for RN (LETTERS = B,D, no
    // `--card`, SEATS = `@0`): exit 0.
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD root");
    assert_eq!(
        shell_words(&cmd),
        s(&[
            "mr",
            "lost-or-stolen",
            "MR1_CARD",
            "root",
            "--root-letters",
            "LETTERS",
            "--card",
            "OTHER_CARD",
            "--held",
            "SEATS",
            "--network",
            "NET",
            "--height",
            "H",
            "--time",
            "T",
        ])
    );
    let rn = rn();
    let mut fill = vec![
        ("MR1_CARD", rn.strings.clone()),
        ("LETTERS", s(&["B,D"])),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &["--card"]));
    exit(&o, 0);
}

#[test]
fn fj3_proc_page_copy() {
    // Spec §5f, "A card copy or an mk1 plate copy is lost or stolen": its
    // three paragraphs exactly.
    let (name, title) = P_J3_PAGES[3];
    let p = p_page_exactly(name, title, &p_spec_page(title, 3));
    holds(
        &squeezed(&p),
        "A card copy or an mk1 plate copy is lost or stolen: this is privacy only",
    );
}

#[test]
fn fj3_proc_page_kept_as_lost() {
    // Spec §5f, "A lost item, kept as lost": its five paragraphs exactly.
    let (name, title) = P_J3_PAGES[4];
    let p = p_page_exactly(name, title, &p_spec_page(title, 5));
    // Run what you print: its `--destroyed root` command for RN (LETTERS =
    // B,D, no `--card`, SEATS = `@0`): exit 0.
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD --destroyed root");
    assert_eq!(
        shell_words(&cmd),
        s(&[
            "mr",
            "lost-or-stolen",
            "MR1_CARD",
            "--destroyed",
            "root",
            "--root-letters",
            "LETTERS",
            "--card",
            "OTHER_CARD",
            "--held",
            "SEATS",
            "--network",
            "NET",
            "--height",
            "H",
            "--time",
            "T",
        ])
    );
    let rn = rn();
    let mut fill = vec![
        ("MR1_CARD", rn.strings.clone()),
        ("LETTERS", s(&["B,D"])),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &["--card"]));
    exit(&o, 0);
    // "If a signer dies before the sweep, run `mr lost-or-stolen` again
    // with it named `--destroyed signer@I`": N with `--destroyed signer@1
    // --held @0`: exit 0.
    holds(
        &squeezed(&p),
        "If a signer dies before the sweep, run `mr lost-or-stolen` again with it named `--destroyed signer@I`",
    );
    let named = backticked_command(&p, "--destroyed signer@");
    assert_eq!(named, "--destroyed signer@I");
    let mut a = n().strings;
    a.extend(named.replace("@I", "@1").split(' ').map(str::to_owned));
    a.extend(s(&["--held", "@0"]));
    let o = los(&a);
    exit(&o, 0);
}

#[test]
fn fj3_proc_page_heir_chain() {
    // Spec §5f, "An heir finds a chain in the kit": its paragraph exactly.
    let (name, title) = P_J3_PAGES[5];
    let p = p_page_exactly(name, title, &p_spec_page(title, 1));
    holds(
        &squeezed(&p),
        "An heir finds a chain in the kit: several cards of one set, one live and others retired.",
    );
    // (review r4 I-3; J3 plan must-decide
    // `mr-fold-j3-r4-heir-page-destination`, option B)
    let sq = squeezed(&p);
    holds(&sq, "sweep it off that card: run");
    holds(
        &sq,
        "or offers one \"if you are an heir spending after the owner\" (this page's reader is), sweep it there with no change, never to a card of this set",
    );
    lacks(&sq, "sweep it to the live card");
    assert!(p.lines().all(|l| !l.contains("sweep it to the live card")));
    // Run what you print: step 1's `mr export` for Bob's kit after S.
    let n = n();
    let s_card = s_(&n);
    let cmd = backticked_command(&p, "mr export MR1_CARD");
    assert_eq!(
        shell_words(&cmd),
        s(&[
            "mr",
            "export",
            "MR1_CARD",
            "--card",
            "OTHER_CARD",
            "--network",
            "NET",
            "--seeds",
            "YOUR_SEED",
            "--keys",
            "KIT_PLATES",
            "--height",
            "H",
            "--time",
            "T",
        ])
    );
    let mut fill = vec![
        ("MR1_CARD", s_card.strings.clone()),
        ("OTHER_CARD", vec![n.value()]),
        ("NET", s(&["testnet"])),
        ("YOUR_SEED", vec![words('C', 1)]),
        ("KIT_PLATES", vec![n.plate(0), n.plate(2), s_card.plate(2)]),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &[]));
    exit(&o, 0);
    // It names S live and N retired, and shape 1 carried.
    let t = out(&o);
    has_line(
        &t,
        &format!("live card: {} (set {})", s_card.digest, s_card.set_id),
    );
    has_line(
        &t,
        &format!(
            "retired card: {} (set {}), replaced by {}",
            n.digest, n.set_id, s_card.digest
        ),
    );
    assert!(
        t.lines()
            .any(|l| l.starts_with("carried shape: shape 1 (id ")
                && l.contains(&format!(
                    "of card {} is shape 1 of card {}",
                    s_card.digest, n.digest
                ))),
        "{t}"
    );
    // Run what you print (review r3 I-3): step 3's `mr member` for Bob's
    // kit, CARD = N's strings, E = 0, S = 0, YOUR_SEED seed C's words,
    // KIT_PLATES the B-plate and the F-plate (one value each), the tip.
    let cmd = backticked_command(&p, "mr member CARD");
    assert_eq!(
        shell_words(&cmd),
        s(&[
            "mr",
            "member",
            "CARD",
            "--network",
            "NET",
            "--shape",
            "K",
            "--epoch",
            "E",
            "--slot",
            "S",
            "--for-spend",
            "--seeds",
            "YOUR_SEED",
            "--keys",
            "KIT_PLATES",
            "--height",
            "H",
            "--time",
            "T",
        ])
    );
    let member =
        |card: &Made, k: &str, plates: Vec<String>, tip: Vec<(&'static str, Vec<String>)>| {
            let mut fill = vec![
                ("CARD", card.strings.clone()),
                ("NET", s(&["testnet"])),
                ("K", s(&[k])),
                ("E", s(&["0"])),
                ("S", s(&["0"])),
                ("YOUR_SEED", vec![words('C', 1)]),
                ("KIT_PLATES", plates),
            ];
            fill.extend(tip);
            run(&p_fill(&cmd, &fill, &[]))
        };
    // K = 1: exit 0, the path list holds the heir's path; its step (3)'s
    // DESTINATION is a wallet of the heir's own.
    let o = member(&n, "1", vec![n.plate(0), n.plate(2)], p_tip_fill());
    exit(&o, 0);
    has_line(
        &err(&o),
        "  path @1: your seeds sign it; opens 328 days after each UTXO confirms",
    );
    holds(
        &err(&o),
        "DESTINATION is an address of a wallet of your own, never this card's",
    );
    // K = 0: exit 0, the quorum's path; DESTINATION is the address `mr
    // address` gave, without the heir's alternative (the disagreeing leg
    // of the RV run below).
    let o = member(&n, "0", vec![n.plate(0), n.plate(2)], p_tip_fill());
    exit(&o, 0);
    has_line(
        &err(&o),
        "  path 2 of @0, @1, @2: your seeds give 1 of the 2 signatures it needs; the rest: @0 or @2; open now",
    );
    holds(&err(&o), "DESTINATION is the address `mr address` gave");
    lacks(
        &err(&o),
        ", or, if you are an heir spending after the owner, an address of a wallet of your own",
    );
    // K = 1 with the H-plate (a plate of S, at a path no seat of N has)
    // added to KIT_PLATES: set aside with a warning, exit 0 (E800).
    let o = member(
        &n,
        "1",
        vec![n.plate(0), n.plate(2), s_card.plate(2)],
        p_tip_fill(),
    );
    exit(&o, 0);
    has_line(
        &err(&o),
        "warning: plate at m/270028'/1'/34': no seat of this card",
    );
    has_line(
        &err(&o),
        "  path @1: your seeds sign it; opens 328 days after each UTXO confirms",
    );
    // K = 1 with RV's @0 plate (another card's, at seat @0's path) in the
    // B-plate's place: `member` refuses it, exit 1 (E800).
    let rv = rv();
    let o = member(&n, "1", vec![rv.plate(0), n.plate(2)], p_tip_fill());
    exit(&o, 1);
    assert!(
        err(&o)
            .lines()
            .any(|l| l.starts_with("mr: the mk1 plates are not bound to this card")),
        "{}",
        all(&o)
    );
    // The page's command on RV (Q1's fixture) with K = 0, KIT_PLATES RV's
    // @0 and @2 plates and `--height 600000000 --time 1900000000`: exit 0,
    // the both-destinations form.
    let o = member(
        &rv,
        "0",
        vec![rv.plate(0), rv.plate(2)],
        vec![("H", s(&["600000000"])), ("T", s(&["1900000000"]))],
    );
    exit(&o, 0);
    holds(
        &err(&o),
        "DESTINATION is the address `mr address` gave, or, if you are an heir spending after the owner, an address of a wallet of your own",
    );
}

#[test]
fn fj3_proc_page_journal_first() {
    // Spec §5f, "The journal: first pages": its five paragraphs exactly.
    let (name, title) = P_J3_PAGES[6];
    let p = p_page_exactly(name, title, &p_spec_page(title, 5));
    holds(&p, "Pre-print three pages at the front of the journal.");
}

#[test]
fn fj3_proc_replacing_a_seat_clause() {
    // Spec §5f *What J3 changes*, item 2: `mr procedure replacing-a-seat`'s
    // first paragraph holds the reworded parenthesis, and no longer the
    // old one.
    let p = procedure_page("replacing-a-seat");
    let first = squeezed(p.split("\n\n").nth(1).expect("the first paragraph"));
    holds(
        &first,
        "(choose word 1 from a free letter's words; `mr lost-or-stolen` prints a fresh letter for each seat it tells you to replace, and `mr create` lists the free letters when it refuses a used one)",
    );
    lacks(
        &squeezed(&p),
        "`mr create` lists them when it refuses a used one",
    );
}

#[test]
fn fj3_at66_completed_by_refusals() {
    // Spec §5c "A forgotten passphrase" (§5f *A forgotten passphrase*,
    // AT66): the page opens with AT66 and holds the two routes.
    let p = procedure_page("a-forgotten-passphrase");
    let paras: Vec<&str> = p.split("\n\n").collect();
    assert_eq!(paras[0], "A forgotten passphrase");
    assert_eq!(
        squeezed(paras[1]),
        "The root's passphrase covers every seed this root makes, together. Forget it and the root plate backs none of them; your signers still spend. If it is forgotten, run `mr lost-or-stolen` with every card in your kit (the live card as the card, each other with `--card`) and `--destroyed root`: a root without its passphrase backs nothing, like a burned one."
    );
    let sq = squeezed(&p);
    holds(
        &sq,
        "(a) engrave an ordinary ms1 plate of each root-made seed from its signer (`ms encode --phrase -`)",
    );
    holds(
        &sq,
        "(b) make a successor replacing each root-made seat (`mr procedure replacing-a-seat`)",
    );
    // Run what you print (r1 N3): AT66's partial command on RN, AT33 and
    // AT34 completing it, in step 4's then step 5's order.
    let destroyed = backticked_command(paras[1], "--destroyed");
    assert_eq!(destroyed, "--destroyed root");
    let rn = rn();
    let mut a = rn.strings.clone();
    a.extend(destroyed.split(' ').map(str::to_owned));
    let o = los(&a);
    exit(&o, 2);
    assert_eq!(
        err(&o),
        "mr: say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B and @1 letter D), or `--held none`\n"
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // AT33's remedy, `--held @<i>,@<j>`, with the seat held (@0).
    let held = backticked_command(&err(&o), "--held @<i>");
    assert_eq!(held, "--held @<i>,@<j>");
    a.extend(s(&["--held", "@0"]));
    let o = los(&a);
    exit(&o, 2);
    assert_eq!(
        err(&o),
        "mr: `root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made\n"
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // AT34's remedy, `--root-letters B,C,D`, with RN's letters B,D.
    let letters = backticked_command(&err(&o), "--root-letters ");
    assert_eq!(letters, "--root-letters B,C,D");
    a.extend(s(&["--root-letters", "B,D"]));
    let o = los(&a);
    exit(&o, 0);
}

#[test]
fn fj3_proc_rpi_restoring_when() {
    // Spec §5c "Restoring from the root plate", its **When** line as J3
    // rewords it (§5f *Texts J3 retires*): the pointer to the J3 page.
    let p = procedure_page("restoring-from-the-root-plate");
    let when = p.split("\n\n").nth(1).expect("the When paragraph");
    assert!(when.starts_with("**When:**"), "{when}");
    holds(
        &squeezed(when),
        "this route: `mr procedure a-seed-plate-or-signer-is-stolen`), your kit intact.",
    );
    lacks(&squeezed(when), "a later version of `mr`");
    // The page is RPI's copy, equal to the spec's §5c text.
    assert_eq!(
        p,
        format!(
            "Restoring from the root plate\n\n{}\n",
            p_spec_5c_body("Restoring from the root plate", "Re-minting a lost card")
        )
    );
    // Run what you print: the pointer names a page `mr procedure` prints.
    let ptr = backticked_command(when, "mr procedure ");
    assert_eq!(ptr, "mr procedure a-seed-plate-or-signer-is-stolen");
    let o = run(&shell_words(&ptr)[1..]);
    exit(&o, 0);
    assert!(
        out(&o).starts_with("A seed plate or signer is stolen\n\n"),
        "{}",
        all(&o)
    );
}

#[test]
fn fj3_proc_rpi_forgotten_and_later_cards() {
    // Spec §5c "A forgotten passphrase" as J3 rewords it (§5f *Texts J3
    // retires*): the root paragraph holds routes (a) and (b) and no "later
    // version"; the seed paragraph holds the successor route.
    let p = procedure_page("a-forgotten-passphrase");
    assert_eq!(
        p,
        format!(
            "A forgotten passphrase\n\n{}\n",
            p_spec_5c_body("A forgotten passphrase", "An heir spending")
        )
    );
    let root = p
        .split("\n\n")
        .find(|x| x.starts_with("**The root's passphrase.**"))
        .expect("the root paragraph");
    let root = squeezed(root);
    holds(
        &root,
        "make a new backup now, before a signer fails, by one of two routes, (a) where a signer shows its seed's words, else (b)",
    );
    holds(
        &root,
        "(a) engrave an ordinary ms1 plate of each root-made seed from its signer (`ms encode --phrase -`)",
    );
    holds(
        &root,
        "(b) make a successor replacing each root-made seat (`mr procedure replacing-a-seat`) and sweep, while the signers still work.",
    );
    lacks(&p, "later version");
    let seed = p
        .split("\n\n")
        .find(|x| x.starts_with("**A seed's own passphrase.**"))
        .expect("the seed paragraph");
    holds(
        &squeezed(seed),
        "a successor replacing this seat: `mr procedure replacing-a-seat`",
    );
    // Run what you print: the seed paragraph's pointer.
    let ptr = backticked_command(seed, "mr procedure ");
    assert_eq!(ptr, "mr procedure replacing-a-seat");
    let o = run(&shell_words(&ptr)[1..]);
    exit(&o, 0);
    assert!(out(&o).starts_with("Replacing a seat\n\n"), "{}", all(&o));
    // `mr --help`'s "Later cards" paragraph ends "wipe as step 5 once the
    // words are used." (its last sentence removed).
    let help = mr_help();
    let later = help
        .split("\n\n")
        .find(|x| x.starts_with("**Later cards**"))
        .expect("the Later cards paragraph");
    assert!(
        squeezed(later).ends_with("wipe as step 5 once the words are used."),
        "{later}"
    );
    lacks(&help, "Loss\nand theft are a later version");
    lacks(
        &squeezed(&help),
        "Loss and theft are a later version of `mr`'s.",
    );
}

#[test]
fn fj3_proc_ms_encode_runs() {
    // r1 M-8 (run what you print): route (a)'s `ms encode --phrase -`, on
    // the pages "A lost item, kept as lost" and "A forgotten passphrase",
    // run as printed with each root-made seed of RN on stdin: its ms1
    // plate is the seed's (computed in process), and `mr verify` restores
    // RN's two seats from the two plates.
    let kept = procedure_page("a-lost-item-kept-as-lost");
    let forgot = procedure_page("a-forgotten-passphrase");
    for p in [&kept, &forgot] {
        holds(
            &squeezed(p),
            "engrave an ordinary ms1 plate of each root-made seed from its signer (`ms encode --phrase -`)",
        );
        assert_eq!(backticked_command(p, "ms encode"), "ms encode --phrase -");
    }
    let rn = rn();
    let fx = &crate::root_fixtures::FX1;
    let net = mr_codec::Network::Testnet;
    let seeds = [
        crate::root_fixtures::child_seed(fx, 'B', net, "", ""),
        crate::root_fixtures::child_seed(fx, 'D', net, "", ""),
    ];
    let mut plates = Vec::new();
    for x in &seeds {
        let want = ms1(x);
        if let Some(bin) =
            crate::jf8_pr64::tool_bin("MR_TEST_MS_BIN", "/scratch/cache/ci-tools/bin/ms", "ms-cli")
        {
            let cmd = format!(
                "printf '%s\\n' '{}' | {}",
                x.words_text().as_str(),
                backticked_command(&kept, "ms encode")
            );
            let (rc, o, e) = crate::jf8_pr64::run_tool(&bin, &cmd);
            assert_eq!(rc, 0, "{e}");
            assert_eq!(o.lines().next(), Some(want.as_str()), "{o}");
        }
        plates.push(want);
    }
    let mut a = s(&["verify"]);
    a.extend(rn.strings.iter().cloned());
    a.extend(s(&["--network", "testnet", "--seeds"]));
    a.extend(plates);
    let o = run(&a);
    exit(&o, 0);
}

#[test]
fn fj3_proc_first_steps_live_card() {
    // r3 M-3 (run what you print): "the live card as MR1_CARD, … the card
    // no other card in your kit replaces, which `mr export` with every card
    // names live". Bob's kit, N given first: `mr export` with every card,
    // completed by its refusals (the keys, then the missing seats' mk1
    // plates), names S live; the first-steps command then runs with S as
    // MR1_CARD and N with `--card`.
    let (name, title) = P_J3_PAGES[0];
    let p = p_page_exactly(name, title, &p_spec_page(title, 4));
    holds(
        &squeezed(&p),
        "which `mr export` with every card names live",
    );
    let n = n();
    let s_card = s_(&n);
    let mut a = s(&["export"]);
    a.extend(n.strings.iter().cloned());
    a.extend(s(&["--card", &s_card.value(), "--network", "testnet"]));
    a.extend(crate::root_fixtures::tip_args("testnet"));
    let o = run(&a);
    exit(&o, 1);
    has_line(
        &err(&o),
        "mr: export needs the keys: --keys MK1_PLATES or --seeds SEEDS",
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // The refusal's `--seeds SEEDS`, SEEDS seed C's words (one value):
    // exit 1, the missing seats named, each with "give its mk1 plate with
    // `--keys`".
    a.extend(s(&["--seeds", &words('C', 1)]));
    let o = run(&a);
    exit(&o, 1);
    assert!(
        err(&o).lines().any(|l| l.starts_with(
            "mr: nothing to export for cards 1, 2: no member of them derives from the keys and seeds given"
        )),
        "{}",
        all(&o)
    );
    for l in [
        "warning: card 1: seat @0 (letter B, ",
        "warning: card 1: seat @2 (letter F, ",
        "warning: card 2: seat @0 (letter B, ",
        "warning: card 2: seat @2 (letter H, ",
    ] {
        assert!(
            err(&o)
                .lines()
                .any(|x| x.starts_with(l) && x.contains("give its mk1 plate with `--keys`")),
            "{l}: {}",
            all(&o)
        );
    }
    // Those plates, from Bob's kit: the B-plate, the F-plate and the
    // H-plate (one value each): exit 0, S named live.
    a.extend(s(&["--keys", &n.plate(0), &n.plate(2), &s_card.plate(2)]));
    let o = run(&a);
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!("live card: {} (set {})", s_card.digest, s_card.set_id),
    );
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD");
    let mut fill = vec![
        ("MR1_CARD", s_card.strings.clone()),
        ("ITEM", s(&["ms1@2"])),
        ("OTHER_CARD", vec![n.value()]),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &[]));
    exit(&o, 0);
    assert!(
        err_lines(&o).iter().all(|l| !l.contains("is retired")),
        "{}",
        all(&o)
    );
}
````

#### Edit R802: `crates/mr-cli/tests/fj1_proc.rs` (replace)

````
/// `mr procedure`'s 20 lines (spec §5d: "If a seat's key is in doubt", the
/// thirteen §5c sections in their order, then the three fold J pages; spec
/// §5e: then J2's three pages; each name the title in lower case, every run
/// of other characters one "-").
const LIST: [&str; 20] = [
````

````
/// `mr procedure`'s 27 lines (spec §5d: "If a seat's key is in doubt", the
/// thirteen §5c sections in their order, then the three fold J pages; spec
/// §5e: then J2's three pages; spec §5f: then J3's seven pages; each name
/// the title in lower case, every run of other characters one "-").
const LIST: [&str; 27] = [
````

#### Edit R803: `crates/mr-cli/tests/fj1_proc.rs` (insert-after)

````
    "a-new-set-when-letters-run-out: A new set when letters run out",
````

````
    "something-is-lost-or-stolen-first-steps: Something is lost or stolen: first steps",
    "a-seed-plate-or-signer-is-stolen: A seed plate or signer is stolen",
    "the-root-plate-is-stolen: The root plate is stolen",
    "a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen: A card copy or an mk1 plate copy is lost or stolen",
    "a-lost-item-kept-as-lost: A lost item, kept as lost",
    "an-heir-finds-a-chain-in-the-kit: An heir finds a chain in the kit",
    "the-journal-first-pages: The journal: first pages",
````

#### Edit R804: `crates/mr-cli/tests/fj1_proc.rs` (replace)

````
    assert_eq!(out(&o).lines().count(), 20);
````

````
    assert_eq!(out(&o).lines().count(), 27);
````

#### Edit R805: `crates/mr-cli/tests/fj1_proc.rs` (replace)

````
    // same order, after its list of verbs; spec §5e: it ends with the three
    // fold J pages J1 adds, then J2's three pages.
````

````
    // same order, after its list of verbs; spec §5e, §5f: it ends with the
    // three fold J pages J1 adds, then J2's three pages, then J3's seven.
````

#### Edit R806: `crates/mr-cli/tests/fj1_proc.rs` (replace)

````
        "adding-a-person-addendum",
        "replacing-a-seat",
        "a-new-set-when-letters-run-out",
    ]
    .iter()
    .map(|n| page(n).trim_end().to_owned())
    .collect();
    assert!(
        help.trim_end().ends_with(&tail.join("\n\n")),
        "J1's three fold J pages, then J2's three, end the help"
````

````
        "adding-a-person-addendum",
        "replacing-a-seat",
        "a-new-set-when-letters-run-out",
        "something-is-lost-or-stolen-first-steps",
        "a-seed-plate-or-signer-is-stolen",
        "the-root-plate-is-stolen",
        "a-card-copy-or-an-mk1-plate-copy-is-lost-or-stolen",
        "a-lost-item-kept-as-lost",
        "an-heir-finds-a-chain-in-the-kit",
        "the-journal-first-pages",
    ]
    .iter()
    .map(|n| page(n).trim_end().to_owned())
    .collect();
    assert!(
        help.trim_end().ends_with(&tail.join("\n\n")),
        "J1's three fold J pages, then J2's three, then J3's seven, end the help"
````

#### Edit R807: `crates/mr-cli/tests/fj2_pages.rs` (replace)

````
    let p = procedure_page("replacing-a-seat");
    let paras = spec_page_of("5e", "Replacing a seat");
    assert_eq!(paras.len(), 4, "four paragraphs in §5e");
    assert_eq!(p, format!("Replacing a seat\n\n{}\n", paras.join("\n\n")));
````

````
    // Fold J slice J3 (§5f *What J3 changes*, item 2): the first
    // paragraph's parenthesis as J3 rewords it.
    let p = procedure_page("replacing-a-seat");
    let paras = crate::fj3_common::p_replacing_a_seat_paras();
    assert_eq!(paras.len(), 4, "four paragraphs in §5e");
    assert_eq!(p, format!("Replacing a seat\n\n{}\n", paras.join("\n\n")));
````

#### Edit R808: `crates/mr-cli/tests/fj2_pages.rs` (replace)

````
    // Spec §5e: `mr procedure` lists J2's three pages after "The journal",
    // in this order, as its last three lines.
    let o = run(&s(&["procedure"]));
    exit(&o, 0);
    let ls = lines(&out(&o));
    assert!(ls.len() >= 4, "{ls:?}");
    assert_eq!(
        ls[ls.len() - 4..],
````

````
    // Spec §5e: `mr procedure` lists J2's three pages after "The journal",
    // in this order (fold J slice J3, §5f: J3's seven pages follow them, its
    // first "Something is lost or stolen: first steps").
    let o = run(&s(&["procedure"]));
    exit(&o, 0);
    let ls = lines(&out(&o));
    assert_eq!(ls.len(), 27, "{ls:?}");
    assert_eq!(
        ls[16..21],
````

#### Edit R809: `crates/mr-cli/tests/fj2_pages.rs` (replace)

````
            "a-new-set-when-letters-run-out: A new set when letters run out",
        ])[..]
    );
    // `mr --help` prints the three pages after "The journal", in that
    // order, word for word as the spec gives them, and they end it.
    let mut tail = vec![format!(
        "The journal\n\n{}",
        spec_page_of("5d", "The journal").join("\n\n")
    )];
    for t in [
        "Adding a person (addendum)",
        "Replacing a seat",
        "A new set when letters run out",
    ] {
        tail.push(format!("{t}\n\n{}", spec_page_of("5e", t).join("\n\n")));
    }
    let help = mr_help();
    assert!(
        help.trim_end()
            .ends_with(&format!("\n\n{}", tail.join("\n\n"))),
        "\"The journal\", then J2's three pages, end `mr --help`:\n{help}"
    );
````

````
            "a-new-set-when-letters-run-out: A new set when letters run out",
            "something-is-lost-or-stolen-first-steps: Something is lost or stolen: first steps",
        ])[..]
    );
    // `mr --help` prints the three pages after "The journal", in that
    // order, word for word as the spec gives them ("Replacing a seat" as
    // J3 rewords it), then J3's first page.
    let mut tail = vec![format!(
        "The journal\n\n{}",
        spec_page_of("5d", "The journal").join("\n\n")
    )];
    for t in [
        "Adding a person (addendum)",
        "Replacing a seat",
        "A new set when letters run out",
    ] {
        let paras = if t == "Replacing a seat" {
            crate::fj3_common::p_replacing_a_seat_paras()
        } else {
            spec_page_of("5e", t)
        };
        tail.push(format!("{t}\n\n{}", paras.join("\n\n")));
    }
    let help = mr_help();
    assert!(
        help.contains(&format!(
            "\n\n{}\n\nSomething is lost or stolen: first steps\n\n",
            tail.join("\n\n")
        )),
        "\"The journal\", then J2's three pages, then J3's first page, in `mr --help`:\n{help}"
    );
````

#### Edit R810: `crates/mr-cli/tests/fj2_pages.rs` (replace)

````
    // Spec §5c *Root mode*, "Restoring from the root plate", the "Later
    // cards" paragraph as fold J slice J2 rewords it, word for word: §5c's
    // paragraph with its last sentence, "Loss and theft are a later version
    // of `mr`'s.", which J3 removes (§5e *Texts J2 retires*, §5f *Texts J3
    // retires*).
    const LATER_CARDS: &str = "**Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` `--root-letters` with your root letters on each. Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used. Loss and theft are a later version of `mr`'s.";
    let help = squeezed(&mr_help());
    assert_eq!(help.matches(LATER_CARDS).count(), 1, "{help}");
````

````
    // Spec §5c *Root mode*, "Restoring from the root plate", the "Later
    // cards" paragraph as fold J slice J2 rewords it, word for word as §5c
    // gives it, without its last sentence, "Loss and theft are a later
    // version of `mr`'s.", which fold J slice J3 removes (§5e *Texts J2
    // retires*, §5f *Texts J3 retires*).
    const LATER_CARDS: &str = "**Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` `--root-letters` with your root letters on each. Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used.";
    let help = squeezed(&mr_help());
    assert_eq!(help.matches(LATER_CARDS).count(), 1, "{help}");
    lacks(&help, "Loss and theft are a later version of `mr`'s.");
````

#### Edit R811: `crates/mr-cli/tests/fi10_pointer.rs` (replace)

````
    // Fold J, slice J2 (spec §5e *`mr procedure`: J2's pages*): J2's three
    // pages, word for word as §5e gives them (read from the spec), follow
    // "The journal" and end the help.
    let j2: Vec<String> = [
        "Adding a person (addendum)",
        "Replacing a seat",
        "A new set when letters run out",
    ]
    .iter()
    .map(|t| {
        format!(
            "{t}\n\n{}",
            crate::fj2_common::spec_page_of("5e", t).join("\n\n")
        )
    })
    .collect();
    assert!(
        help.trim_end().ends_with(&format!(
            "{}\n\n{}",
            crate::fj2_common::spec_page_of("5d", "The journal").join("\n\n"),
            j2.join("\n\n")
        )),
        "\"The journal\", then J2's three pages, end the help:\n{help}"
    );
````

````
    // Fold J, slice J2 (spec §5e *`mr procedure`: J2's pages*): J2's three
    // pages, word for word as §5e gives them (read from the spec; "Replacing
    // a seat" with the parenthesis §5f *What J3 changes*, item 2, rewords),
    // follow "The journal"; fold J, slice J3 (spec §5f *`mr procedure`: J3's
    // pages*): J3's seven pages, word for word as §5f gives them, the heir
    // page's `mr member` command included (review r3 I-3), follow them and
    // end the help.
    let j2: Vec<String> = [
        "Adding a person (addendum)",
        "Replacing a seat",
        "A new set when letters run out",
    ]
    .iter()
    .map(|t| {
        let paras = if *t == "Replacing a seat" {
            crate::fj3_common::p_replacing_a_seat_paras()
        } else {
            crate::fj2_common::spec_page_of("5e", t)
        };
        format!("{t}\n\n{}", paras.join("\n\n"))
    })
    .collect();
    let j3: Vec<String> = [
        "Something is lost or stolen: first steps",
        "A seed plate or signer is stolen",
        "The root plate is stolen",
        "A card copy or an mk1 plate copy is lost or stolen",
        "A lost item, kept as lost",
        "An heir finds a chain in the kit",
        "The journal: first pages",
    ]
    .iter()
    .map(|t| {
        format!(
            "{t}\n\n{}",
            crate::fj2_common::spec_page_of("5f", t).join("\n\n")
        )
    })
    .collect();
    assert!(
        help.trim_end().ends_with(&format!(
            "{}\n\n{}\n\n{}",
            crate::fj2_common::spec_page_of("5d", "The journal").join("\n\n"),
            j2.join("\n\n"),
            j3.join("\n\n")
        )),
        "\"The journal\", then J2's three pages, then J3's seven, end the help:\n{help}"
    );
````

#### Edit E800: `design/TRACE_mr_v0_1.md` (replace)

Measured at `c54b294f` (steps M, L and V applied; `member` is not changed
by J3 here): `mr member <N's strings> --network testnet --shape 1 --epoch
0 --slot 0 --for-spend --seeds "<seed C's words>" --keys <B-plate>
<F-plate> <H-plate>` + tip exits 0, its stderr holding "warning: plate at
m/270028'/1'/34': no seat of this card" and the heir's path line: the
H-plate is S's plate for seat @2 at round 1, a path no seat of N has, and
§2's surplus-plate test sets it aside, so no build of §2 prints the
not-bound refusal the row names for it. With RV's @0 plate (another
card's plate at seat @0's path) in the B-plate's place, the same run
exits 1, stderr starting "mr: the mk1 plates are not bound to this card"
(measured): the leg that pins the page's "(`member` refuses a plate of
another card)".

````
| §5f | L23606 | "An heir finds a chain in the kit: several cards of one set, one live and others retired." | `mr procedure an-heir-finds-a-chain-in-the-kit` prints its paragraph exactly; (run what you print) for Bob's kit after S: `mr export <S's strings> --card <N's strings> --network testnet --seeds "<seed C's words>" --keys <B-plate> <F-plate> <H-plate> --height H --time T`: exit 0; stdout names S live and N retired, and shape 1 carried; (run what you print, review r3 I-3) step 3's command for Bob's kit with CARD = N's strings, NET testnet, E = 0, S = 0, YOUR_SEED seed C's words and KIT_PLATES the B-plate and the F-plate (one quoted value each), the tip: with K = 1, exit 0, its path list holds "path @1: your seeds sign it; opens 328 days after each UTXO confirms"; with K = 0, exit 0, "path 2 of @0, @1, @2: your seeds give 1 of the 2 signatures it needs; the rest: @0 or @2; open now"; with K = 1 and the H-plate (a plate of S) added to KIT_PLATES, exit 1, stderr starts "mr: the mk1 plates are not bound to this card"; (review r4 I-3; J3 plan must-decide `mr-fold-j3-r4-heir-page-destination`, option B) the page holds "sweep it off that card: run" and "or offers one \"if you are an heir spending after the owner\" (this page's reader is), sweep it there with no change, never to a card of this set", and no line holds "sweep it to the live card"; (run what you print) the K = 1 run's stderr holds "DESTINATION is an address of a wallet of your own, never this card's", the K = 0 run's "DESTINATION is the address `mr address` gave", and the page's command on RV (Q1's fixture) with K = 0, E = 0, S = 0, YOUR_SEED seed C's words, KIT_PLATES RV's @0 and @2 plates and `--height 600000000 --time 1900000000`: exit 0, stderr holds "DESTINATION is the address `mr address` gave, or, if you are an heir spending after the owner, an address of a wallet of your own" | O | FJ3 | fj3_proc_page_heir_chain | |
````

````
| §5f | L23606 | "An heir finds a chain in the kit: several cards of one set, one live and others retired." | `mr procedure an-heir-finds-a-chain-in-the-kit` prints its paragraph exactly; (run what you print) for Bob's kit after S: `mr export <S's strings> --card <N's strings> --network testnet --seeds "<seed C's words>" --keys <B-plate> <F-plate> <H-plate> --height H --time T`: exit 0; stdout names S live and N retired, and shape 1 carried; (run what you print, review r3 I-3) step 3's command for Bob's kit with CARD = N's strings, NET testnet, E = 0, S = 0, YOUR_SEED seed C's words and KIT_PLATES the B-plate and the F-plate (one quoted value each), the tip: with K = 1, exit 0, its path list holds "path @1: your seeds sign it; opens 328 days after each UTXO confirms"; with K = 0, exit 0, "path 2 of @0, @1, @2: your seeds give 1 of the 2 signatures it needs; the rest: @0 or @2; open now"; with K = 1 and the H-plate (a plate of S, at a path no seat of N has) added to KIT_PLATES, exit 0, stderr holds "warning: plate at m/270028'/1'/34': no seat of this card" and the K = 1 path line (§2's surplus-plate test sets it aside; J3 plan E800); with K = 1 and RV's @0 plate (another card's plate at seat @0's path) in the B-plate's place, exit 1, stderr starts "mr: the mk1 plates are not bound to this card"; (review r4 I-3; J3 plan must-decide `mr-fold-j3-r4-heir-page-destination`, option B) the page holds "sweep it off that card: run" and "or offers one \"if you are an heir spending after the owner\" (this page's reader is), sweep it there with no change, never to a card of this set", and no line holds "sweep it to the live card"; (run what you print) the K = 1 run's stderr holds "DESTINATION is an address of a wallet of your own, never this card's", the K = 0 run's "DESTINATION is the address `mr address` gave", and the page's command on RV (Q1's fixture) with K = 0, E = 0, S = 0, YOUR_SEED seed C's words, KIT_PLATES RV's @0 and @2 plates and `--height 600000000 --time 1900000000`: exit 0, stderr holds "DESTINATION is the address `mr address` gave, or, if you are an heir spending after the owner, an address of a wallet of your own" | O | FJ3 | fj3_proc_page_heir_chain | |
````
