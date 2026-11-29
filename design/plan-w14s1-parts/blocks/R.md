#### Edit R1: `crates/mr-cli/tests/all.rs` (replace)

````
mod root_fixtures;
````

````
mod root_fixtures;
mod w14s1_common;
````

#### Edit R2: `crates/mr-cli/tests/all.rs` (replace)

````
mod version_stamp;
````

````
mod version_stamp;
#[path = "w14s1_cli.rs"]
mod w14s1_cli;
````

#### Edit R3: `crates/mr-cli/tests/fi3_root_child.rs` (replace)

````
fn fi_mr_child_letters_filter_d_at_b_successor_index() {
    let ls = links(&FX1, Network::Main, "");
    let (b, d) = (link(&ls, 'B'), link(&ls, 'D'));
    assert!(d.index > b.index);
    let o = child_run(&["--letters", "D"], &root_stdin(FX1.words, ""));
    code(&o, 0);
    assert!(err(&o).contains(d.words.as_str()), "{}", err(&o));
    assert!(!err(&o).contains(b.words.as_str()), "{}", err(&o));
    // Against J1's card, D's seat line names its index on the whole chain.
    let o = child_on(j1_card(), &["--letters", "D"], "");
    code(&o, 0);
    assert!(
        out(&o).contains(&format!(
            "seat @1 letter D: child of this root at index {}: matches",
            d.index
        )),
        "{}",
        out(&o)
    );
    assert!(!out(&o).contains("seat @0"), "{}", out(&o));
}

#[test]
````

````
````

#### Edit R4: `crates/mr-cli/tests/fi4_shapes.rs` (replace)

````
/// `7bef1ca8`, copied as a literal, the set id and digest masked.
const VERIFY_J1_STDOUT: &str = r#"set id: <set id>
card digest: <digest>
(0, 0) policy id: e6ccdc6bcc76ddbdb35885782fa5577f
own wallet: none (the card has no own-wallet field)
record 1 → seat @0, sc:1909-8c0b-6ab2-eddb-d9e9-6ce9-601e-d7d5
record 2 → seat @1, sc:7b3f-bf3d-601b-32ee-cf8a-7f3e-69f2-c03e
seat @0: filled by record 1, sc:1909-8c0b-6ab2-eddb-d9e9-6ce9-601e-d7d5 (nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes or bag sheet give for set <set id>, seat @0, or compare this seat check with the seat holder's before any deposit)
seat @1: filled by record 2, sc:7b3f-bf3d-601b-32ee-cf8a-7f3e-69f2-c03e (nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes or bag sheet give for set <set id>, seat @1, or compare this seat check with the seat holder's before any deposit)
````

````
/// `7bef1ca8`, copied as a literal, the set id and digest masked. W-14 stage
/// 1: walk 2b moves FX1's D, so the policy id and both seat checks are the
/// stage 1 code's, measured from this test's own output (the spec prints
/// none of them); every other byte is `7bef1ca8`'s.
const VERIFY_J1_STDOUT: &str = r#"set id: <set id>
card digest: <digest>
(0, 0) policy id: cdffad4f9361bc75c24d33a1bf7a1b22
own wallet: none (the card has no own-wallet field)
record 1 → seat @0, sc:ae90-defc-e8c5-ab96-08b1-993d-43cc-8a29
record 2 → seat @1, sc:9714-c2fd-7ae1-93d3-b524-7871-46dc-edfc
seat @0: filled by record 1, sc:ae90-defc-e8c5-ab96-08b1-993d-43cc-8a29 (nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes or bag sheet give for set <set id>, seat @0, or compare this seat check with the seat holder's before any deposit)
seat @1: filled by record 2, sc:9714-c2fd-7ae1-93d3-b524-7871-46dc-edfc (nothing on this card ties this key to this wallet: give the `--seat-check` value your kit notes or bag sheet give for set <set id>, seat @1, or compare this seat check with the seat holder's before any deposit)
````

#### Edit R5: `crates/mr-cli/tests/fi6_create_root.rs` (replace)

````
    // Spec §7 `create`: the "has no key" refusal in a `--root` run has, for
    // a seat whose letter is in a mask, its tail.
````

````
    // Spec §7 `create` *Root mode: keys*: the "has no key" refusal in a
    // `--root` run has, for a seat whose letter is in a mask, its tail, whose
    // `mr child` names `--letters <L>` (W-14 stage 1).
````

#### Edit R6: `crates/mr-cli/tests/fi6_create_root.rs` (replace)

````
        "@1 has no key: give it as `--keys @1=KEY`, KEY its mk1 plate or the `[fingerprint/path]xpub` record its signer exports at {p1}; `mr` never generates a seed: on the offline computer, `mr child --network {net}`, root 1 typed at its prompt, prints root 1's child D's words; load them on this seat's signer with no passphrase and export the key at {p1}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
    );
    contains(&o, "err", &format!("mr: {want}"));
````

````
        "@1 has no key: give it as `--keys @1=KEY`, KEY its mk1 plate or the `[fingerprint/path]xpub` record its signer exports at {p1}; `mr` never generates a seed: on the offline computer, `mr child --network {net} --letters D`, root 1 typed at its prompt, prints root 1's child D's words; load them on this seat's signer with no passphrase and export the key at {p1}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
    );
    contains(&o, "err", &format!("mr: {want}"));
    // Run what you print (no card), the root typed at its prompt: exit 0,
    // D's words only.
    let e = err(&o);
    let spans: Vec<&str> = e
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr child "))
        .collect();
    assert_eq!(spans.len(), 1, "{e}");
    let mut args = crate::fj1_common::shell_words(spans[0]);
    assert_eq!(args.remove(0), "mr");
    let r = run_with_stdin(&args, &format!("{}\n\n\n\n", FX1.words));
    code(&r, 0);
    let words = |l: char| {
        root_fixtures::child_seed(&FX1, l, Network::Main, "", "")
            .words_text()
            .to_string()
    };
    let all = format!("{}{}", out(&r), err(&r));
    assert!(all.contains(&words('D')), "{all}");
    assert!(!all.contains(&words('B')), "{all}");
````

#### Edit R7: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
/// Spec §7 `create` *Root mode: kits*: the root rehearsal line.
fn root_rehearsal(n: usize, net: &str, p: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {WIPE_LINE}",
````

````
/// Spec §7 `create` *Root mode: kits*: the root rehearsal line, `letters`
/// as T8's for root `n` (W-14 stage 1).
fn root_rehearsal(n: usize, net: &str, letters: &str, p: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} --letters {letters} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {WIPE_LINE}",
````

#### Edit R8: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
/// Spec §7 `create` *Root mode: day-0 checks*: T8, root `n`.
fn t8_line(n: usize, net: &str, p: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
````

````
/// Spec §7 `create` *Root mode: day-0 checks*: T8, root `n`, `letters`
/// root `n`'s letters as `mr child --letters` takes them (W-14 stage 1).
fn t8_line(n: usize, net: &str, letters: &str, p: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
````

#### Edit R9: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
/// Spec §7 `create` *Root mode: kits*: the later-card line, as fold J slice
/// J2 rewords it, \<list\> `list`.
fn later_card_line(p: &str, list: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {p}) or their keys; give `create` `--root-letters {list}` on every later card of this set"
    )
````

````
/// Spec §7 `create` *Root mode: kits*: the later-card line, as W-14 stage
/// 1 gives it (§5e *The later-card line on every card*): `roots` its "<N>
/// <root|roots>", `values` its <root values>.
fn later_card_line(p: &str, roots: &str, values: &str) -> String {
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {p}) or their keys; this set has {roots}: give `create` on every later card of this set these flags, as printed: `{values} --grown none`, and `mr lost-or-stolen` on this set the same flags"
    )
}

/// The one `mr child …` command of a printed line `line` (the text inside
/// its backtick pair that begins "mr child "), split, `mr` left out, and
/// MR1_CARD filled with `card`: run what you print.
fn printed_child(line: &str, card: &[String]) -> Vec<String> {
    let spans: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr child "))
        .collect();
    assert_eq!(spans.len(), 1, "one `mr child …` in:\n{line}");
    let mut w = crate::fj1_common::shell_words(spans[0]);
    assert_eq!(w.remove(0), "mr", "{line}");
    crate::fj1_common::fill(&w, &[("MR1_CARD", card.to_vec())])
}

/// Root `n`'s plate (its ms1 string) as the run printed it on stderr.
fn root_plate_of(o: &Output, n: usize) -> String {
    let head = format!("root {n}'s plate: engrave this ms1 string:");
    err(o)
        .lines()
        .find_map(|l| l.split_once(&head).map(|(_, x)| x.trim().to_owned()))
        .unwrap_or_else(|| panic!("no {head:?} in:\n{}", err(o)))
}

/// The one note of `notes` that begins `head` and holds `part`, as the run
/// printed it.
#[track_caller]
fn printed_note(notes: &[String], head: &str, part: &str) -> String {
    let v: Vec<&String> = notes
        .iter()
        .filter(|l| l.starts_with(head) && l.contains(part))
        .collect();
    assert_eq!(
        v.len(),
        1,
        "one note {head:?} … {part:?}:\n{}",
        notes.join("\n")
    );
    v[0].clone()
}

/// The T8 note of root `n`, as printed.
fn t8_note(notes: &[String], n: usize) -> String {
    printed_note(
        notes,
        &format!("on the offline computer, with root {n} read from its plate"),
        "",
    )
}

/// The rehearsal note of root `n`, as printed.
fn rehearsal_note(notes: &[String], n: usize) -> String {
    printed_note(
        notes,
        "rehearse yearly, on the offline computer:",
        &format!("typing root {n}'s plate"),
    )
}

/// Runs the printed `mr child --check` of `line` on the run `o`'s card,
/// root `n`'s plate typed at its prompt with passphrase `pass`: exit 0.
#[track_caller]
fn run_check(o: &Output, line: &str, n: usize, pass: &str) {
    let args = printed_child(line, &crate::m13a_common::card_strings(o));
    let r = run_with_stdin(
        &args,
        &format!("{}\n\n{pass}\n{pass}\n", root_plate_of(o, n)),
    );
    code(&r, 0);
````

#### Edit R10: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    // Spec §7 `create` *Root mode: kits*: the root rehearsal line, ending
    // with the wipe line after its pointer.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    assert_text(&n.join("\n"), &root_rehearsal(1, "main", &rehearsing));
    has_note(&n, &root_rehearsal(1, "main", &rehearsing));
````

````
    // Spec §7 `create` *Root mode: kits*: the root rehearsal line, its
    // `--letters` T8's for that root (W-14 stage 1), ending with the wipe
    // line after its pointer.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    let one = root_rehearsal(1, "main", "B,D", &rehearsing);
    assert_text(&n.join("\n"), &one);
    has_note(&n, &one);
````

#### Edit R11: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
        assert!(root_rehearsal(1, "main", &rehearsing).contains(w));
    }
    let o = run_main(root_fixtures::j3b(), "");
    let n = notes(&o, "alice");
    has_note(&n, &root_rehearsal(1, "main", &rehearsing));
    has_note(&n, &root_rehearsal(2, "main", &rehearsing));
````

````
        assert!(one.contains(w));
    }
    // Run what you print: MR1_CARD the card's strings, root 1's plate at its
    // prompt: exit 0.
    run_check(&o, &rehearsal_note(&n, 1), 1, "");
    // J3b: root 1 FX3 {B, C, D, G, H}, root 2 FX4 {E, F}.
    let o = run_main(root_fixtures::j3b(), "");
    let n = notes(&o, "alice");
    for (k, letters) in [(1, "B,C,D,G,H"), (2, "E,F")] {
        has_note(&n, &root_rehearsal(k, "main", letters, &rehearsing));
        run_check(&o, &rehearsal_note(&n, k), k, "");
    }
````

#### Edit R12: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
        t8_line(1, "main", &day0),
````

````
        t8_line(1, "main", "B,D", &day0),
````

#### Edit R13: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    // Two roots: one T8 line each.
    let o = run_main(root_fixtures::j3b(), "");
    let n = notes(&o, "alice");
    assert_text(&n.join("\n"), &t8_line(2, "main", &day0));
    has_note(&n, &t8_line(1, "main", &day0));
    has_note(&n, &t8_line(2, "main", &day0));
````

````
    // Run what you print: the notes' T8 command, root 1's plate: exit 0.
    run_check(&o, &t8_note(&n, 1), 1, "");
    // Two roots: one T8 line each, each with its root's letters.
    let o = run_main(root_fixtures::j3b(), "");
    let n = notes(&o, "alice");
    assert_text(&n.join("\n"), &t8_line(2, "main", "E,F", &day0));
    for (k, letters) in [(1, "B,C,D,G,H"), (2, "E,F")] {
        has_note(&n, &t8_line(k, "main", letters, &day0));
        run_check(&o, &t8_note(&n, k), k, "");
    }
````

#### Edit R14: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    // Spec §7 `create` *Root mode: kits* (fold J slice J2): the one
    // later-card line, \<list\> the run's mask letters (J1's FX1 {B, D}:
    // "B,D"), then AT31 (spec §5e *T12*) on the next line.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    let want = later_card_line(&restore, "B,D");
````

````
    // Spec §7 `create` *Root mode: kits* (W-14 stage 1, §5e *The
    // later-card line on every card*): the one later-card line, one root
    // with its mask letters (J1's FX1 {B, D}: `--root-letters B,D --grown
    // none`), then AT31 (spec §5e *T12*) on the next line.
    let o = run_main(root_fixtures::j1(), "");
    let n = notes(&o, "alice");
    let want = later_card_line(&restore, "1 root", "--root-letters B,D");
````

#### Edit R15: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
        root_rehearsal(1, "main", &rehearsing),
````

````
        root_rehearsal(1, "main", "B,D", &rehearsing),
````

#### Edit R16: `crates/mr-cli/tests/fi7_kits.rs` (replace)

````
    }
    for o in [&bare, &with] {
````

````
    }
    // Run what you print: the rehearsal line's command on each run's card,
    // root 1's plate with the run's passphrase: exit 0 on both.
    run_check(&bare, &rehearsal_note(&nb, 1), 1, "");
    run_check(&with, &rehearsal_note(&nw, 1), 1, "pw");
    for o in [&bare, &with] {
````

#### Edit R17: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
/// Spec §7 `create` *Root mode: day-0 checks*: T8, root `n`.
fn t8(n: usize, net: &str, p: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {p}"
````

````
/// Spec §7 `create` *Root mode: day-0 checks*: T8, root `n`, `letters`
/// root `n`'s letters as `mr child --letters` takes them (W-14 stage 1).
fn t8(n: usize, net: &str, letters: &str, p: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {p}"
````

#### Edit R18: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
    // Spec §7 L20944: T8, per root, in the checklist; J1 (one root) and
    // J3b (two roots, one line each in root order).
    let p = ptr("When a day-0 check fails");
    let o = run_main(root_fixtures::j1());
    let c = checklist(&o);
    assert_text(&c.join("\n"), &t8(1, NET, &p));
    assert!(c.contains(&t8(1, NET, &p)), "{c:#?}");
````

````
    // Spec §7 *Root mode: day-0 checks*: T8, per root, in the checklist,
    // naming that root's `--letters` (W-14 stage 1); J1 (one root, FX1 {B,
    // D}) and J3b (two roots, FX3 {B, C, D, G, H} and FX4 {E, F}, one line
    // each in root order).
    let p = ptr("When a day-0 check fails");
    let o = run_main(root_fixtures::j1());
    let c = checklist(&o);
    assert_text(&c.join("\n"), &t8(1, NET, "B,D", &p));
    assert!(c.contains(&t8(1, NET, "B,D", &p)), "{c:#?}");
    // Run what you print: the T8 command, MR1_CARD the card's strings,
    // root 1's plate at its prompt: exit 0.
    let line = &c[at(
        &c,
        "on the offline computer, with root 1 read from its plate",
    )];
    let plate = plate_after(&err(&o), "root 1's plate: engrave this ms1 string:");
    let card_subs = [("MR1_CARD", card_strings(&o))];
    let args = printed_args(line, "mr child --check", &card_subs);
    let r = run_with_stdin(&args, &format!("{plate}\n\n\n\n"));
    code(&r, 0);
````

#### Edit R19: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
        .position(|l| *l == t8(1, NET, &p))
        .expect("T8 of root 1");
    let b = c
        .iter()
        .position(|l| *l == t8(2, NET, &p))
        .expect("T8 of root 2");
    assert!(a < b, "{c:#?}");
    assert_text(&c.join("\n"), &t8(2, NET, &p));
````

````
        .position(|l| *l == t8(1, NET, "B,C,D,G,H", &p))
        .expect("T8 of root 1");
    let b = c
        .iter()
        .position(|l| *l == t8(2, NET, "E,F", &p))
        .expect("T8 of root 2");
    assert!(a < b, "{c:#?}");
    assert_text(&c.join("\n"), &t8(2, NET, "E,F", &p));
    for (k, head) in [
        (1, "root 1's plate: engrave this ms1 string:"),
        (2, "root 2's plate: engrave this ms1 string:"),
    ] {
        let line = &c[at(
            &c,
            &format!("on the offline computer, with root {k} read from its plate"),
        )];
        let plate = plate_after(&err(&o), head);
        let args = printed_args(line, "mr child --check", &[("MR1_CARD", card_strings(&o))]);
        code(&run_with_stdin(&args, &format!("{plate}\n\n\n\n")), 0);
    }
````

#### Edit R20: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
    // Spec §7 L20944: T8 as printed, `mr child --check --network <net>
    // MR1_CARD`, the root plate typed at its prompt as its ms1 string (or
    // its words): exit 0.
````

````
    // Spec §7 *Root mode: day-0 checks*: T8 as printed, `mr child --check
    // --network <net> --letters <letters> MR1_CARD` (W-14 stage 1; J1's
    // FX1 {B, D}: `--letters B,D`), the root plate typed at its prompt as
    // its ms1 string (or its words): exit 0.
````

#### Edit R21: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
    )];
    let plate = plate_after(&err(&r.o), "root 1's plate: engrave this ms1 string:");
````

````
    )];
    assert_eq!(*line, t8(1, NET, "B,D", &ptr("When a day-0 check fails")));
    let plate = plate_after(&err(&r.o), "root 1's plate: engrave this ms1 string:");
````

#### Edit R22: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
        let o = run_with_stdin(&args, &format!("{typed}\n\n\n\n"));
        code(&o, 0);
````

````
        assert_eq!(
            &args[..5],
            ["child", "--check", "--network", NET, "--letters"]
        );
        assert_eq!(args[5], "B,D");
        let o = run_with_stdin(&args, &format!("{typed}\n\n\n\n"));
        code(&o, 0);
        for l in ['B', 'D'] {
            has(&o, &format!("letter {l}: matched"));
        }
````

#### Edit R23: `crates/mr-cli/tests/fi8_checklist.rs` (replace)

````
    )];
    let plate = plate_after(&err(&o2), "root 1's plate: engrave this ms1 string:");
````

````
    )];
    // T8 names root 1's letters (W-14 stage 1; J1c's FX1 {B, D}).
    assert_eq!(
        *t8_line,
        t8(1, NET, "B,D", &ptr("When a day-0 check fails"))
    );
    let plate = plate_after(&err(&o2), "root 1's plate: engrave this ms1 string:");
````

#### Edit R24: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````
    ]
}

/// The six lines the guard allows to differ from the base besides J1's own
````

````
    ]
}

// ---- W-14 stage 1 (spec §11.1 items 3 and 5): the texts it rewords in the
// fold J guards' runs. Each head text is built from the spec's stage-1 text;
// each base text is fold J's, copied from the bases' outputs (re-captured
// under walk 2b, spec §11.1 *Vectors and tests that change*). Used by this
// file, `fj2_guard.rs` and `fj3_kits.rs`.

/// Spec §5c *The procedure pointer*: `<the procedure pointer "NAME">`,
/// printed `see "NAME" in `mr --help``.
pub(crate) fn g_pointer(name: &str) -> String {
    format!("see \"{name}\" in `mr --help`")
}

/// Spec §5c *The history-off line and the wipe line*: the wipe line.
pub(crate) const G_WIPE_LINE: &str = "wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down";

/// T8 for root `n` on network `net` before W-14 stage 1 (no `--letters`),
/// as the bases print it.
pub(crate) fn g_t8_base(n: usize, net: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter the plate's mask lists matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
        g_pointer("When a day-0 check fails")
    )
}

/// T8 for root `n` on `net` at W-14 stage 1 (spec §7 `create` *Root mode:
/// day-0 checks*, T8; errata E59 item 3), `letters` its \<letters\>.
pub(crate) fn g_t8_head(n: usize, net: &str, letters: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network {net} --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
        g_pointer("When a day-0 check fails")
    )
}

/// The root rehearsal line for root `n` on `net` before W-14 stage 1, as
/// the bases print it.
pub(crate) fn g_root_rehearsal_base(n: usize, net: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {G_WIPE_LINE}",
        g_pointer("Rehearsing the root")
    )
}

/// The root rehearsal line for root `n` on `net` at W-14 stage 1 (spec §7
/// `create` *Root mode: kits*), `letters` as T8's.
pub(crate) fn g_root_rehearsal_head(n: usize, net: &str, letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network {net} --letters {letters} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {G_WIPE_LINE}",
        g_pointer("Rehearsing the root")
    )
}

/// The later-card line at W-14 stage 1 (spec §5e *The later-card line on
/// every card*, §7 `create` *Root mode: kits*): `lists` the roots' lists,
/// root 1 first.
pub(crate) fn g_later_card_head(lists: &[&str]) -> String {
    let values = if lists.len() == 1 {
        format!("--root-letters {}", lists[0])
    } else {
        lists
            .iter()
            .enumerate()
            .map(|(i, l)| format!("--root-letters {}:{l}", i + 1))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let (n, word) = (lists.len(), if lists.len() == 1 { "root" } else { "roots" });
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: {}) or their keys; this set has {n} {word}: give `create` on every later card of this set these flags, as printed: `{values} --grown none`, and `mr lost-or-stolen` on this set the same flags",
        g_pointer("Restoring from the root plate")
    )
}

/// The successor's root rehearsal line at W-14 stage 1 (spec §5e *The
/// successor's root rehearsal line*) on `net`: `roots` (root \<n\>, its
/// letters as AT28's), ascending \<n\>.
pub(crate) fn g_successor_rehearsal_head(net: &str, roots: &[(usize, &str)]) -> String {
    let cmds = roots
        .iter()
        .map(|(n, l)| {
            format!(
                "with root {n}'s plate, `mr child --check --network {net} --letters {l} MR1_CARD`"
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    format!(
        "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): {cmds}; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: {G_WIPE_LINE}",
        g_pointer("Rehearsing the root")
    )
}

/// The (base, head) pairs of a first-card `--root` run on `net` whose
/// roots' \<letters\> are `lists` (root 1 first): per root, T8 as a kit note
/// (four spaces in) and in the closing checklist (`  - `), and the root
/// rehearsal line (a kit note).
pub(crate) fn g_root_run_pairs(net: &str, lists: &[&str]) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for (i, l) in lists.iter().enumerate() {
        let n = i + 1;
        for p in ["    ", "  - "] {
            v.push((
                format!("{p}{}", g_t8_base(n, net)),
                format!("{p}{}", g_t8_head(n, net, l)),
            ));
        }
        v.push((
            format!("    {}", g_root_rehearsal_base(n, net)),
            format!("    {}", g_root_rehearsal_head(n, net, l)),
        ));
    }
    v
}

/// The one index of `lines` equal to `line`; fails (naming `what`) unless
/// `line` is there exactly once.
pub(crate) fn g_once<S: AsRef<str>>(lines: &[S], line: &str, what: &str) -> usize {
    let at: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].as_ref() == line)
        .collect();
    assert_eq!(at.len(), 1, "{what}: want exactly one line {line:?}");
    at[0]
}

/// W-14 stage 1: the run's roots' \<letters\> (root 1 first) for each
/// `--root` run of this guard: j1's and j4's root makes B and D, j3's B to H
/// (`root_fixtures` j1, j3, j4: one root each, its mask).
const G_ROOT_RUNS: [(&str, &[&str]); 3] = [
    ("j1/create", &["B,D"]),
    ("j3/create", &["B,C,D,E,F,G,H"]),
    ("j4/create", &["B,D"]),
];

/// The six lines the guard allows to differ from the base besides J1's own
````

#### Edit R25: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````
    // and the slot-table line §5a rewords; the exit code is the base's.
````

````
    // and the slot-table line §5a rewords; the exit code is the base's.
    // W-14 stage 1 (spec §11.1 items 3 and 5): in each `--root` run
    // (`G_ROOT_RUNS`), T8 (kit note and closing checklist) and the root
    // rehearsal line name `--letters`, and the later-card line is stage 1's.
````

#### Edit R26: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````
                            was.insert(at[0] + 1, at31);
````

````
                            was.insert(at[0] + 1, at31);
                        }
                        // W-14 stage 1 (spec §11.1 items 3 and 5): J2's
                        // later-card line becomes stage 1's, and T8 and the
                        // root rehearsal line name `--letters`, per root;
                        // each base line once in the base, each head line
                        // once in the head.
                        let hl: Vec<&str> = hs.lines().collect();
                        for (run, lists) in G_ROOT_RUNS {
                            if run != name {
                                continue;
                            }
                            let [j2, _] = new_later_card_lines(&lists.join(","));
                            let mut pairs = g_root_run_pairs("testnet", lists);
                            pairs.push((j2, format!("    {}", g_later_card_head(lists))));
                            for (from, to) in pairs {
                                let at = g_once(&was, &from, &format!("{name}: base"));
                                g_once(&hl, &to, &format!("{name}: head"));
                                was[at] = to;
                            }
````

#### Edit R27: `crates/mr-cli/tests/fj2_common/mod.rs` (replace)

````
/// AT28 as TRACE `fj2_t21_at28_addendum` writes it (spec §5e *The move
/// check T21 on a later card*): `letters` its "any of letters B and D" (or
/// "letter B", …), `new` the new card (its strings bare, joined by one
/// space) and `chain` the `--card …` flags after them, as the row gives
/// them.
pub fn at28_text(letters: &str, new: &Made, chain: &str) -> String {
    format!(
        "before you engrave this card or deposit anything: with each root plate of this set that made {letters} out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} {chain}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        new.strings.join(" ")
    )
}

````

````
````

#### Edit R28: `crates/mr-cli/tests/fj2_common/mod.rs` (replace)

````

/// The successor's root rehearsal line (spec §5e *The successor's root
/// rehearsal line*; TRACE `fj2_t21_rehearsal_line_successor`'s form, its
/// "…" the spec's text): `letters` its "any of letters B and D" (or
/// "letter B"); the procedure pointer and the wipe line as §5c prints them
/// (literals). Rows `fj2_t21_at28_privacy_only`,
/// `fj2_t21_rehearsal_line_successor`, `fj2_t21_two_roots`,
/// `fj2_t21_unused_root_plate`.
pub fn rehearsal_text(letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made {letters} (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see \"Rehearsing the root\" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down"
    )
}

/// The head every successor rehearsal line opens with (TRACE: "none of
/// this form"; rows `fj2_t21_at28_privacy_only`,
/// `fj2_t21_rehearsal_line_successor`).
pub const REHEARSAL_HEAD: &str = "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate";
````

````
````

#### Edit R29: `crates/mr-cli/tests/fj2_guard.rs` (replace)

````
use crate::fj1_common::*;
````

````
use crate::fj1_common::*;
use crate::fj1_guard::{g_later_card_head, g_once, g_root_run_pairs};
````

#### Edit R30: `crates/mr-cli/tests/fj2_guard.rs` (replace)

````
    // plate check's `--seeds` and `--keys` (`heir_line_q2`). Nothing else.
````

````
    // plate check's `--seeds` and `--keys` (`heir_line_q2`). W-14 stage 1
    // (spec §11.1 items 3 and 5): the later-card line is stage 1's (one
    // value per root and `--grown none`), and each root's T8 (kit note and
    // closing checklist) and root rehearsal line name its `--letters`.
    // Nothing else.
````

#### Edit R31: `crates/mr-cli/tests/fj2_guard.rs` (replace)

````
        bl[old[0]] = new.clone();
````

````
        bl[old[0]] = new;
        // W-14 stage 1 (spec §11.1 items 3 and 5): J2's later-card line
        // becomes stage 1's (one value per root, each root's mask letters),
        // and T8 and the root rehearsal line name each root's `--letters`;
        // each base line once in the base, each head line once in the head.
        let lists: Vec<String> = g
            .roots
            .iter()
            .map(|r| {
                let mut ls: Vec<char> = r.letters.chars().collect();
                ls.sort_unstable();
                ls.iter().map(char::to_string).collect::<Vec<_>>().join(",")
            })
            .collect();
        let lists: Vec<&str> = lists.iter().map(String::as_str).collect();
        let new = format!("{indent}{}", g_later_card_head(&lists));
        let mut pairs = g_root_run_pairs("testnet", &lists);
        pairs.push((bl[old[0]].clone(), new.clone()));
        for (from, to) in pairs {
            let at = g_once(&bl, &from, &format!("{name}: base"));
            g_once(&hl, &to, &format!("{name}: head"));
            bl[at] = to;
        }
````

#### Edit R32: `crates/mr-cli/tests/fj2_guard.rs` (replace)

````
            "{name}: stdout differs from the base by more than AT26, the later-card line, AT31 and the heir plate check's `--keys`"
````

````
            "{name}: stdout differs from the base by more than AT26, the later-card line, AT31, the heir plate check's `--keys` and W-14 stage 1's `--letters`"
````

#### Edit R33: `crates/mr-cli/tests/fj2_pages.rs` (replace)

````
    // cards" paragraph as fold J slice J2 rewords it, word for word as §5c
    // gives it, without its last sentence, "Loss and theft are a later
    // version of `mr`'s.", which fold J slice J3 removes (§5e *Texts J2
    // retires*, §5f *Texts J3 retires*).
    const LATER_CARDS: &str = "**Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` `--root-letters` with your root letters on each. Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used.";
````

````
    // cards" paragraph as W-14 stage 1 rewords it, word for word as §5c
    // gives it; without fold J slice J2's "give `create` `--root-letters`
    // with your root letters on each", and without "Loss and theft are a
    // later version of `mr`'s.", which fold J slice J3 removes (§5e *Texts
    // J2 retires*, §5f *Texts J3 retires*).
    const LATER_CARDS: &str = "**Later cards** are addenda or successors, with ordinary seeds (`mr procedure adding-a-person-addendum`, `mr procedure replacing-a-seat`); give `create` on each the flags of the line \"later cards …\" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`). Root-made seeds are then ordinary seeds, given by their words (steps 1 to 2) or by their keys; wipe as step 5 once the words are used.";
````

#### Edit R34: `crates/mr-cli/tests/fj2_pages.rs` (replace)

````
    lacks(&help, "**Later cards** follow today's rules");
````

````
    lacks(&help, "**Later cards** follow today's rules");
    lacks(&help, "with your root letters on each");
    // Run what you print: each `mr procedure …` command of the paragraph,
    // taken from `mr --help`: exit 0, the page it names.
    let at = help
        .find("**Later cards** are addenda")
        .expect("the paragraph");
    let para = &help[at..at + LATER_CARDS.len()];
    let cmds: Vec<&str> = para
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr procedure "))
        .collect();
    assert_eq!(cmds.len(), 2, "{para}");
    for (c, title) in cmds.iter().zip(["Adding a person", "Replacing a seat"]) {
        let mut w = shell_words(c);
        assert_eq!(w.remove(0), "mr");
        let o = crate::fj1_common::run(&w);
        exit(&o, 0);
        assert!(out(&o).starts_with(title), "{c}:\n{}", out(&o));
    }
````

#### Edit R35: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
        holds(&err(&o), "invalid value for '--root-letters <L,…>'");
````

````
        holds(&err(&o), "invalid value for '--root-letters <[N:]L,…>'");
````

#### Edit R36: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            "mr: `--root-letters`: letter {l} fills no seat of the cards given (their letters: {list}). Copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`): if {l} is not in those lines, give their letters exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out"
````

````
            "mr: `--root-letters`: letter {l} fills no seat of the cards given (their letters: {list}). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If {l} is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out"
````

#### Edit R37: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} {chain}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

````
            "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B {} {chain}`; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

#### Edit R38: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    );
    // Fable whole-diff fold J create I-1: RS replaced RN, so RSA without
````

````
    );
    // Run what you print (W-14 stage 1): RSA's AT28 command, root 1's plate
    // (FX1) at its prompt: exit 0.
    let o = mr_with(&at28_command(&rsa), &fx_stdin(FX_1));
    exit(&o, 0);
    // Fable whole-diff fold J create I-1: RS replaced RN, so RSA without
````

#### Edit R39: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    let at26b = "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card";
````

````
    let at26b = "`--root-letters B`: root-made seats @0; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card";
````

#### Edit R40: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            t.matches("--root-letters <L,…> The letters your set's roots made, as every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) gives them, on a later card of a set made with `--root`: `create` then prints the root's move check (T21), and a new root (`--root -`) must replace every seat they fill").count(),
````

````
            t.matches("--root-letters <[N:]L,…> The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill").count(),
````

#### Edit R41: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
        "mr: `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`)): a new root must replace every seat they fill",
````

````
        "mr: `--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill",
````

#### Edit R42: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
        "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, D, E, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
````

````
        "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, D, E, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command"
````

#### Edit R43: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} --card {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

````
            "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B {} --card {}`; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

#### Edit R44: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    // without `--root-letters`.
````

````
    // without `--root-letters`; that advice followed: exit 1, RBA's AT21.
````

#### Edit R45: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with `--root-letters <L>,<L>…`, the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), and it prints that successor's command"
        )],
    );
````

````
            "mr: a root makes seeds at its first card only, so root 1 cannot back a new seat here. Either (1), recommended for one person, funds stay where they are: give the new seat an ordinary seed at a free letter (A, E, F, G, H, I, J, K, L, M, N, O and P), keep its ms1 plate, write it in the journal, and run `mr create --addendum-to {v} --no-other-addenda --network testnet …` without `--root`; or (2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command"
        )],
    );
    no_root_prompt(&o);
    // Its option (2) followed (W-14 stage 1): RBAn's command with the
    // `--root-letters` values of RB's later-card line, as printed (its
    // creator kit notes): AT21 in its full form, RBA's.
    let line = rb
        .notes("alice")
        .into_iter()
        .find(|l| l.starts_with("later cards are addenda or successors"))
        .expect("RB's later-card line");
    let at = line.find("as printed: `").expect("its flags") + "as printed: `".len();
    let end = line[at..].find('`').expect("a closed span") + at;
    let mut a = rban_args(&rb, &[]);
    for w in line[at..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .windows(2)
    {
        if w[0] == "--root-letters" {
            a.extend(["--root-letters".to_owned(), w[1].to_owned()]);
        }
    }
    let o = run_create(&a, &fx_stdin(FX_5));
    exit(&o, 1);
    stderr_is(&o, &[at21_rba_line(&v)]);
````

#### Edit R46: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    let at26b = "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If any line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`) names a letter not in B,D, stop and run `create` again with every letter of those lines: a letter left out keeps that seat's old-root seed on this card";
````

````
    let at26b = "`--root-letters B,D`: root-made seats none; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card";
````

#### Edit R47: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
        "before you engrave this card or deposit anything: with each root plate of this set that made letter B out in turn (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which), run `mr child --check --network testnet {} --card {}` once per such plate, typing that plate at its prompt; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

````
        "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: with root 1's plate, `mr child --check --network testnet --letters B {} --card {}`; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
````

#### Edit R48: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    let o =
        crate::m13a_common::run_with_stdin(&span_args(&at28, "mr child --check"), &fx_stdin(FX_5));
````

````
    // Run what you print: the command out of the printed line, not the
    // test's own text.
    let o = crate::m13a_common::run_with_stdin(
        &span_args(&ls[at - 1], "mr child --check"),
        &fx_stdin(FX_5),
    );
````

#### Edit R49: `crates/mr-cli/tests/fj2_root.rs` (replace)

````
    holds(&t8, "`mr child --check --network testnet MR1_CARD`");
````

````
    holds(
        &t8,
        "`mr child --check --network testnet --letters E MR1_CARD`",
    );
````

#### Edit R50: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````

/// The later-card line with \<list\> `list` (spec §7 `create` *Root mode:
/// kits*, as fold J slice J2 rewords it), and AT31 (spec §5e *T12*):
/// literals of the spec, the pointer as `mr` prints it.
fn later_card_and_at31(list: &str) -> [String; 2] {
    [
        format!(
            "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys; give `create` `--root-letters {list}` on every later card of this set"
        ),
````

````
use crate::w14s1_cli::{
    K_REHEARSAL_HEAD, k_at28, k_at28_tail, k_child_commands, k_rehearsal, k_root_command,
};

/// The later-card line of a one-root set with \<list\> `list` (spec §5e
/// *The later-card line on every card*, W-14 stage 1:
/// `w14s1_cli::k_later_card_line`), and AT31 (spec §5e *T12*): literals of
/// the spec, the pointer as `mr` prints it.
fn later_card_and_at31(list: &str) -> [String; 2] {
    [
        crate::w14s1_cli::k_later_card_line(1, &format!("--root-letters {list}")),
````

#### Edit R51: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // RN: Alice's kit notes (FX1 {B, D}).
    let rn = rn();
    holds_later_card_and_at31(&rn, "alice", "B,D");
````

````
    // TRACE (W-14 stage 1: spec §5e *The later-card line on every card*):
    // RN: Alice's kit notes hold the later-card line for one root,
    // `--root-letters B,D --grown none`, once, then AT31.
    let rn = rn();
    holds_later_card_and_at31(&rn, "alice", "B,D");
    // Run what you print: the line's `mr lost-or-stolen` on RN with its
    // flags (`fj3_refuse_at34`'s run, `root --held @0`, and the tip): exit 0.
    let line = crate::w14s1_cli::k_note(&rn, "alice", crate::w14s1_cli::K_LATER_CARD_HEAD);
    let cmd = crate::w14s1_cli::k_line_los_command(&line, &rn, &["root", "--held", "@0"]);
    exit(&run(&cmd), 0);
````

#### Edit R52: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // addendum …" is exactly AT28 with "any of letters B and D" and
    // `<RA's strings> --card <RN's strings>`.
    let rn = rn();
    let ra = ra(&rn);
    assert_eq!(
        line_before(&ra, ENGRAVE_ADDENDUM),
        at28_text(
            "any of letters B and D",
            &ra,
            &format!("--card {}", printed_value(&rn))
        )
    );
````

````
    // addendum …" is exactly AT28 (W-14 stage 1: one command per root
    // plate) naming root 1 alone: "with root 1's plate, `mr child --check
    // --network testnet --letters B,D <RA's strings> --card <RN's
    // strings>`". Run what you print: that command with root 1's plate,
    // FX1: exit 0.
    let rn = rn();
    let ra = ra(&rn);
    let at28 = line_before(&ra, ENGRAVE_ADDENDUM);
    assert_eq!(
        at28,
        k_at28(&[k_root_command(1, "B,D", &k_at28_tail(&ra, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    exit(&mr_with(&cmds[0], &fx_stdin(FX_1)), 0);
````

#### Edit R53: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RA's AT28 command, stdin FX1: exit 0, stdout holds both seat
    // lines (seat @1, unused by RA's shape, takes RN's fingerprint) and
    // "letter B: matched", "letter D: matched".
    let rn = rn();
    let ra = ra(&rn);
    let o = mr_with(&at28_command(&ra), &fx_stdin(FX_1));
````

````
    // TRACE: RA's AT28 command is `mr child --check --network testnet
    // --letters B,D <RA's strings> --card <RN's strings>` (W-14 stage 1:
    // `--letters`); stdin FX1: exit 0, stdout holds both seat lines (seat
    // @1, unused by RA's shape, takes RN's fingerprint) and "letter B:
    // matched", "letter D: matched".
    let rn = rn();
    let ra = ra(&rn);
    let cmd = at28_command(&ra);
    let mut want = s(&[
        "child",
        "--check",
        "--network",
        "testnet",
        "--letters",
        "B,D",
    ]);
    want.extend(ra.strings.iter().cloned());
    want.extend(["--card".to_owned(), rn.value()]);
    assert_eq!(cmd, want, "RA's AT28 command");
    let o = mr_with(&cmd, &fx_stdin(FX_1));
````

#### Edit R54: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RS: AT28 with "letter B" (D's seat is seed-replaced), `<RS's
    // strings> --card <RN's strings>`, before "1. Engrave this successor …";
    // run with FX1: exit 0, "letter B: matched", "letter D: replaced on this
    // card". RRm: AT28 with "any of letters B and D"; run: exit 0. RBR, J1's
    // A and J1's S: no line beginning "before you engrave this card".
    let rn = rn();
    let chain = format!("--card {}", printed_value(&rn));
    let rs = rs(&rn);
    assert_eq!(
        line_before(&rs, ENGRAVE_SUCCESSOR),
        at28_text("letter B", &rs, &chain)
    );
    let o = mr_with(&at28_command(&rs), &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter B: matched");
    has_line(&out(&o), "letter D: replaced on this card");
    let rrm = rrm(&rn);
    assert_eq!(
        line_before(&rrm, ENGRAVE_SUCCESSOR),
        at28_text("any of letters B and D", &rrm, &chain)
    );
    let o = mr_with(&at28_command(&rrm), &fx_stdin(FX_1));
    exit(&o, 0);
````

````
    // TRACE: RS: AT28 naming root 1 with `--letters B` (D's seat is
    // seed-replaced, so D is not on the card) and `<RS's strings> --card
    // <RN's strings>`, before "1. Engrave this successor …"; run with FX1:
    // exit 0, "letter B: matched", no "replaced on this card" (AT27 cannot
    // print in it). RRm: AT28 with `--letters B,D`; run: exit 0. RBR, J1's A
    // and J1's S: no line beginning "before you engrave this card".
    let rn = rn();
    let rs = rs(&rn);
    let at28 = line_before(&rs, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28(&[k_root_command(1, "B", &k_at28_tail(&rs, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    let o = mr_with(&cmds[0], &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter B: matched");
    lacks(&out(&o), "replaced on this card");
    let rrm = rrm(&rn);
    let at28 = line_before(&rrm, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28(&[k_root_command(1, "B,D", &k_at28_tail(&rrm, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    exit(&mr_with(&cmds[0], &fx_stdin(FX_1)), 0);
````

#### Edit R55: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // "1. Engrave this successor …", AT28 with "any of letters B and D" and
    // `<RSp's strings> --card <RN's strings>`; that command, stdin FX1: exit
    // 0, "letter B: matched", "letter D: matched"; Alice's kit notes end with
    // the rehearsal line ("… any of letters B and D ("), Bob's has none;
    // run with MR1_CARD = RSp's strings, stdin FX1: exit 0.
````

````
    // "1. Engrave this successor …", AT28 naming root 1 with `--letters
    // B,D` and `<RSp's strings> --card <RN's strings>`; that command, stdin
    // FX1: exit 0, "letter B: matched", "letter D: matched"; Alice's kit
    // notes end with the successor's rehearsal line naming root 1 with
    // `--letters B,D` (then AT72 and AT73), Bob's has none; run with
    // MR1_CARD = RSp's strings, stdin FX1: exit 0.
````

#### Edit R56: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    assert_eq!(
        line_before(&rsp, ENGRAVE_SUCCESSOR),
        at28_text(
            "any of letters B and D",
            &rsp,
            &format!("--card {}", printed_value(&rn))
        )
    );
    let o = mr_with(&at28_command(&rsp), &fx_stdin(FX_1));
````

````
    let at28 = line_before(&rsp, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28(&[k_root_command(1, "B,D", &k_at28_tail(&rsp, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    let o = mr_with(&cmds[0], &fx_stdin(FX_1));
````

#### Edit R57: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters B and D (",
    );
    assert_eq!(last, rehearsal_text("any of letters B and D"));
    assert!(
        !rsp.notes("bob")
            .iter()
            .any(|l| l.starts_with(REHEARSAL_HEAD)),
        "Bob's kit has no rehearsal line:\n{}",
        rsp.stdout
    );
    let o = mr_with(&rehearsal_command(&last, &rsp), &fx_stdin(FX_1));
    exit(&o, 0);
````

````
    assert_eq!(last, k_rehearsal(&[k_root_command(1, "B,D", "MR1_CARD")]));
    assert!(
        !rsp.notes("bob")
            .iter()
            .any(|l| l.starts_with(K_REHEARSAL_HEAD)),
        "Bob's kit has no rehearsal line:\n{}",
        rsp.stdout
    );
    let cmds = k_child_commands(&last);
    assert_eq!(cmds.len(), 1);
    let cmd = fill(&cmds[0], &[("MR1_CARD", rsp.strings.clone())]);
    exit(&mr_with(&cmd, &fx_stdin(FX_1)), 0);
````

#### Edit R58: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RSA's AT28 command `mr child --check --network testnet <RSA's
    // strings> --card <RS's strings> --card <RN's strings>`, stdin FX1: exit
    // 0, "letter B: matched", "letter D: replaced on this card", not "letter
    // D is on no seat of this card"; without the two `--card`: the same;
    // RA's AT28 command unchanged.
````

````
    // TRACE: RSA's AT28 command is `mr child --check --network testnet
    // --letters B <RSA's strings> --card <RS's strings> --card <RN's
    // strings>` (W-14 stage 1: D is on no seat of RSA, so not in
    // `--letters`); stdin FX1: exit 0, "letter B: matched", no "replaced on
    // this card". The addendum clause: that command without `--letters B`:
    // exit 0, "letter B: matched", "letter D: replaced on this card", not
    // "letter D is on no seat of this card"; without the two `--card` too:
    // the same. RA's AT28 command: "letter D: matched", no "replaced".
````

#### Edit R59: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    let mut bare = s(&["child", "--check", "--network", "testnet"]);
    bare.extend(rsa.strings.iter().cloned());
    let mut want = bare.clone();
````

````
    let mut want = s(&["child", "--check", "--network", "testnet", "--letters", "B"]);
    want.extend(rsa.strings.iter().cloned());
````

#### Edit R60: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    for c in [cmd, bare] {
````

````
    let o = mr_with(&cmd, &fx_stdin(FX_1));
    exit(&o, 0);
    has_line(&out(&o), "letter B: matched");
    lacks(&out(&o), "replaced on this card");
    let unfiltered = drop_flag(cmd, "--letters", 1);
    let mut bare = s(&["child", "--check", "--network", "testnet"]);
    bare.extend(rsa.strings.iter().cloned());
    for c in [unfiltered, bare] {
````

#### Edit R61: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RS: Alice's kit notes (creator:B) end with the rehearsal line
    // ("letter B"); Bob's (heir:H) has none; RA's and RBR's kits have none
    // of this form (RBR prints today's first-card line for its root 1); run
    // with MR1_CARD = RS's strings, stdin FX1: exit 0.
````

````
    // TRACE (W-14 stage 1: one command per root plate): RS: Alice's kit
    // notes (creator:B) end with the rehearsal line "rehearse yearly, on
    // the offline computer, each root plate named here in turn, … with root
    // 1's plate, `mr child --check --network testnet --letters B
    // MR1_CARD`; …" (then AT72 and AT73); Bob's (heir:H) has none; RA's and
    // RBR's kits have none of this form (RBR prints today's first-card line
    // for its root 1); run with MR1_CARD = RS's strings, stdin FX1: exit 0.
````

#### Edit R62: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    assert!(
        last.starts_with("rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 "),
        "{last}"
    );
    assert_eq!(last, rehearsal_text("letter B"));
    assert!(
        !rs.notes("bob")
            .iter()
            .any(|l| l.starts_with(REHEARSAL_HEAD)),
````

````
    assert_eq!(last, k_rehearsal(&[k_root_command(1, "B", "MR1_CARD")]));
    assert!(
        !rs.notes("bob")
            .iter()
            .any(|l| l.starts_with(K_REHEARSAL_HEAD)),
````

#### Edit R63: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
                .any(|l| l.trim_start().starts_with(REHEARSAL_HEAD)),
````

````
                .any(|l| l.trim_start().starts_with(K_REHEARSAL_HEAD)),
````

#### Edit R64: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
            "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing root 1's plate (its ms1 string) at its prompt"
````

````
            "rehearse yearly, on the offline computer: `mr child --check --network testnet --letters E,F MR1_CARD`, typing root 1's plate (its ms1 string) at its prompt"
````

#### Edit R65: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    let o = mr_with(&rehearsal_command(&last, &rs), &fx_stdin(FX_1));
    exit(&o, 0);
````

````
    let cmds = k_child_commands(&last);
    assert_eq!(cmds.len(), 1);
    let cmd = fill(&cmds[0], &[("MR1_CARD", rs.strings.clone())]);
    exit(&mr_with(&cmd, &fx_stdin(FX_1)), 0);
````

#### Edit R66: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RJS: AT28 with "any of letters C, D, E, F, G and H" and `<RJS's
    // strings> --card <RJ's strings>`; that command with FX3: exit 0, B
    // replaced, C, D, G, H matched; with FX4: exit 0, E, F matched; Alice's
    // notes end with the rehearsal line ("… any of letters C, D, E, F, G and
    // H ("); run with MR1_CARD RJS's strings, FX3 and FX4: each exit 0.
    let rj = rj();
    let rjs = rjs(&rj);
    let letters = "any of letters C, D, E, F, G and H";
    assert_eq!(
        line_before(&rjs, ENGRAVE_SUCCESSOR),
        at28_text(letters, &rjs, &format!("--card {}", printed_value(&rj)))
    );
    let cmd = at28_command(&rjs);
    let o = mr_with(&cmd, &fx_stdin(FX_3));
    exit(&o, 0);
    let t = out(&o);
    has_line(&t, "letter B: replaced on this card");
    for l in ["C", "D", "G", "H"] {
        has_line(&t, &format!("letter {l}: matched"));
    }
    let o = mr_with(&cmd, &fx_stdin(FX_4));
````

````
    // TRACE (W-14 stage 1): RJS's command with `--root-letters
    // 1:B,C,D,G,H --root-letters 2:E,F` (RJ's later-card line's values) in
    // place of its own: exit 0; AT28 names root 1 with `--letters C,D,G,H`
    // (B's seat is seed-replaced) and root 2 with `--letters E,F`, each
    // `<its strings> --card <RJ's strings>`; (run what you print) root 1's
    // command with FX3: exit 0, C, D, G, H matched, no "replaced on this
    // card"; root 2's with FX4: exit 0, E, F matched; Alice's notes end with
    // the rehearsal line naming both roots (then AT72 and AT73); run each
    // with MR1_CARD its strings and its plate: exit 0.
    let rj = rj();
    let a = crate::w14s1_common::with_root_letters(&rjs_args(&rj, &[]), &["1:B,C,D,G,H", "2:E,F"]);
    let rjs = create_in(&a, "");
    let tail = k_at28_tail(&rjs, &[&rj]);
    let at28 = line_before(&rjs, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28(&[
            k_root_command(1, "C,D,G,H", &tail),
            k_root_command(2, "E,F", &tail),
        ])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 2);
    let o = mr_with(&cmds[0], &fx_stdin(FX_3));
    exit(&o, 0);
    let t = out(&o);
    for l in ["C", "D", "G", "H"] {
        has_line(&t, &format!("letter {l}: matched"));
    }
    lacks(&t, "replaced on this card");
    let o = mr_with(&cmds[1], &fx_stdin(FX_4));
````

#### Edit R67: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters C, D, E, F, G and H (",
    );
    assert_eq!(last, rehearsal_text(letters));
    for r in [FX_3, FX_4] {
        let o = mr_with(&rehearsal_command(&last, &rjs), &fx_stdin(r));
        exit(&o, 0);
````

````
    assert_eq!(
        last,
        k_rehearsal(&[
            k_root_command(1, "C,D,G,H", "MR1_CARD"),
            k_root_command(2, "E,F", "MR1_CARD"),
        ])
    );
    let cmds = k_child_commands(&last);
    assert_eq!(cmds.len(), 2);
    for (c, r) in cmds.iter().zip([FX_3, FX_4]) {
        let cmd = fill(c, &[("MR1_CARD", rjs.strings.clone())]);
        exit(&mr_with(&cmd, &fx_stdin(r)), 0);
````

#### Edit R68: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // TRACE: RJS2: AT28 with "any of letters B, C, D, G and H" (root 2's
    // plate not named) and `<RJS2's strings> --card <RJ's strings>`; with
    // FX3: exit 0, B, C, D, G, H matched; with FX4: exit 1, E and F replaced,
    // no line ending ": matched", no T23, no "is on no seat of this card";
    // Alice's notes end with the rehearsal line ("… any of letters B, C, D,
    // G and H ("); run with MR1_CARD RJS2's strings, FX3: exit 0.
    let rj = rj();
    let rjs2 = rjs2(&rj);
    let letters = "any of letters B, C, D, G and H";
    assert_eq!(
        line_before(&rjs2, ENGRAVE_SUCCESSOR),
        at28_text(letters, &rjs2, &format!("--card {}", printed_value(&rj)))
    );
    let cmd = at28_command(&rjs2);
    let o = mr_with(&cmd, &fx_stdin(FX_3));
    exit(&o, 0);
    for l in ["B", "C", "D", "G", "H"] {
        has_line(&out(&o), &format!("letter {l}: matched"));
    }
    let o = mr_with(&cmd, &fx_stdin(FX_4));
    exit(&o, 1);
    let t = out(&o);
    has_line(&t, "letter E: replaced on this card");
    has_line(&t, "letter F: replaced on this card");
    assert!(
        !t.lines().any(|l| l.ends_with(": matched")),
        "no letter matched:\n{t}"
    );
    lacks(&all(&o), T23);
    lacks(&all(&o), "is on no seat of this card");
    let notes = rjs2.notes("alice");
    // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
    // rehearsal line, last.
    assert_eq!(
        notes[notes.len() - 2..],
        [
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ],
        "Alice's notes end with AT72 and AT73"
    );
    let last = notes[notes.len() - 3].clone();
    holds(
        &last,
        "typing in turn each root plate of this set that made any of letters B, C, D, G and H (",
    );
    assert_eq!(last, rehearsal_text(letters));
    let o = mr_with(&rehearsal_command(&last, &rjs2), &fx_stdin(FX_3));
    exit(&o, 0);
````

````
    // TRACE (W-14 stage 1): RJS2 (its bare `--root-letters B,C,D,E,F,G,H`),
    // and RJS2's command with `--root-letters 1:B,C,D,G,H --root-letters
    // 2:E,F` in place of it: exit 0; each AT28 names root 1 alone, `--letters
    // B,C,D,G,H` (E and F are seed-replaced, so root 2 has no letter on the
    // card and is not named), `<its strings> --card <RJ's strings>`; (run
    // what you print) with FX3: exit 0, B, C, D, G, H matched; (why root 2
    // is not named) the same command with `--letters E,F`, stdin FX4: exit
    // 1, "letter E: replaced on this card" and "letter F: replaced on this
    // card", no line ending ": matched", no T23 and no "is on no seat of this
    // card" (AT27); Alice's notes end with the rehearsal line naming root 1
    // alone, `--letters B,C,D,G,H` (then AT72 and AT73); run with MR1_CARD
    // its strings, stdin FX3: exit 0.
    let rj = rj();
    let per_root =
        crate::w14s1_common::with_root_letters(&rjs2_args(&rj, &[]), &["1:B,C,D,G,H", "2:E,F"]);
    for (name, rjs2) in [
        ("RJS2", rjs2(&rj)),
        ("RJS2 per root", create_in(&per_root, "")),
    ] {
        let at28 = line_before(&rjs2, ENGRAVE_SUCCESSOR);
        assert_eq!(
            at28,
            k_at28(&[k_root_command(1, "B,C,D,G,H", &k_at28_tail(&rjs2, &[&rj]))]),
            "{name}"
        );
        let cmds = k_child_commands(&at28);
        assert_eq!(cmds.len(), 1, "{name}");
        let o = mr_with(&cmds[0], &fx_stdin(FX_3));
        exit(&o, 0);
        for l in ["B", "C", "D", "G", "H"] {
            has_line(&out(&o), &format!("letter {l}: matched"));
        }
        let root2 = swap(cmds[0].clone(), "B,C,D,G,H", "E,F");
        let o = mr_with(&root2, &fx_stdin(FX_4));
        exit(&o, 1);
        let t = out(&o);
        has_line(&t, "letter E: replaced on this card");
        has_line(&t, "letter F: replaced on this card");
        assert!(
            !t.lines().any(|l| l.ends_with(": matched")),
            "{name}: no letter matched:\n{t}"
        );
        lacks(&all(&o), T23);
        lacks(&all(&o), "is on no seat of this card");
        let notes = rjs2.notes("alice");
        // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
        // rehearsal line, last.
        assert_eq!(
            notes[notes.len() - 2..],
            [
                "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
                "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
            ],
            "{name}: Alice's notes end with AT72 and AT73"
        );
        let last = notes[notes.len() - 3].clone();
        assert_eq!(
            last,
            k_rehearsal(&[k_root_command(1, "B,C,D,G,H", "MR1_CARD")]),
            "{name}"
        );
        let cmds = k_child_commands(&last);
        assert_eq!(cmds.len(), 1, "{name}");
        let cmd = fill(&cmds[0], &[("MR1_CARD", rjs2.strings.clone())]);
        exit(&mr_with(&cmd, &fx_stdin(FX_3)), 0);
    }
````

#### Edit R69: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
    // offline computer: `mr child --check --network testnet MR1_CARD`,
    // typing in turn".
````

````
    // offline computer, each root plate named here in turn" (the
    // successor's root rehearsal line, W-14 stage 1).
````

#### Edit R70: `crates/mr-cli/tests/fj2_t21.rs` (replace)

````
            "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn"
````

````
            "rehearse yearly, on the offline computer, each root plate named here in turn"
````

#### Edit R71: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````

// ---- section S's rows: AT47, the successor command -------------------------
````

````
use std::process::Output;

// ---- section S's rows: AT47, the successor command -------------------------

/// `fj3_common::s_is_at47_line` with AT47's stage-1 line 10
/// ([`S_LINE10_LIT`]) counted as AT47's (that helper knows the fold J
/// text only).
fn s_w14_is_at47_line(l: &str) -> bool {
    s_is_at47_line(l) || l == S_LINE10_LIT
}

/// `fj3_common::s_after_next` over [`s_w14_is_at47_line`].
fn s_w14_after_next(o: &Output) -> Vec<String> {
    let ls = out_lines(o);
    let at: Vec<usize> = (0..ls.len()).filter(|&k| ls[k] == "next:").collect();
    assert_eq!(at.len(), 1, "one \"next:\" line in:\n{}", out(o));
    ls[at[0] + 1..]
        .iter()
        .take_while(|l| s_w14_is_at47_line(l))
        .cloned()
        .collect()
}

/// `fj3_common::s_block_is` over [`s_w14_after_next`].
fn s_w14_block_is(o: &Output, want: &[String]) {
    assert_eq!(s_w14_after_next(o), want, "AT47's lines in:\n{}", out(o));
}

use crate::w14s1_cli::S_AT47_LINE10 as S_LINE10_LIT;
````

#### Edit R72: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R73: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&n)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
````

````
                printed_value(&n)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
````

#### Edit R74: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&hn], "hot --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&hn], "hot --held @0,@1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R75: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    // No AT48 (@0 signs shape 1's B path now; step H).
````

````
                printed_value(&hn)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
    // No AT48 (@0 signs shape 1's B path now; step H).
````

#### Edit R76: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&hn], "signer@0 --held @1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R77: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --hot-child A:24 --first-hot-child A …`{S_CONSENT_LIT}",
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
}
````

````
                "{S_RUN_KEYS_LIT}`mr create --supersedes {} --no-other-addenda --network testnet --replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --hot-child A:24 --first-hot-child A …`{S_CONSENT_LIT}",
                printed_value(&hn)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
}
````

#### Edit R78: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&hs], "signer@E --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&hs], "signer@E --held @0,@1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R79: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&hs)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
    // AT40 names E (step O).
````

````
                printed_value(&hs)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
    // AT40 names E (step O).
````

#### Edit R80: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R81: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
            "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned(),
        ],
    );
    lacks(&out(&o), S_HINT_LIT);
````

````
            "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned(),
        ],
    );
    lacks(&out(&o), S_LINE10_LIT);
````

#### Edit R82: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&rn], "@0 --root-letters B,D --held @0");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&rn], "@0 --root-letters B,D --held @0");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R83: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    lacks(&out(&o), S_HINT_LIT);
````

````
    lacks(&out(&o), S_LINE10_LIT);
````

#### Edit R84: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        &at28_text("letter D", &made, &format!("--card {}", printed_value(&rn))),
````

````
        &crate::w14s1_cli::s_at28(
            &[(1, "D")],
            &made,
            &format!("--card {}", printed_value(&rn)),
        ),
````

#### Edit R85: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(
        b[0],
````

````
    exit(&o, 0);
    let b = s_w14_after_next(&o);
    assert_eq!(
        b[0],
````

#### Edit R86: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    );
    s_block_is(
        &o,
        &[
````

````
    );
    s_w14_block_is(
        &o,
        &[
````

#### Edit R87: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&u)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
````

````
                printed_value(&u)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
````

#### Edit R88: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    s_block_is(
        &o,
        &["no letter is free for seat @0: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
````

````
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &["no letter is free for seat @0: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
````

#### Edit R89: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    s_block_is(&o, &[at7]);
````

````
    s_w14_block_is(&o, &[at7]);
````

#### Edit R90: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    );
    s_block_is(
        &o,
````

````
    );
    s_w14_block_is(
        &o,
````

#### Edit R91: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = crate::fj1_common::run(&w);
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = crate::fj1_common::run(&w);
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R92: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&hn)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
}
````

````
                printed_value(&hn)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
}
````

#### Edit R93: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&n], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&n], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R94: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
            cmd("--replace @0 --keys @0=KEY --word1 @0=WORD1"),
            S_HINT_LIT.to_owned(),
        ],
````

````
            cmd("--replace @0 --keys @0=KEY --word1 @0=WORD1"),
            S_LINE10_LIT.to_owned(),
        ],
````

#### Edit R95: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        "ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    s_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
````

````
        "ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
            S_SIBLING_HINT_LIT.to_owned(),
````

#### Edit R96: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                "--replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --keys @2=KEY --word1 @2=WORD1",
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
````

````
                "--replace @0 --keys @0=KEY --word1 @0=WORD1 --replace @2 --keys @2=KEY --word1 @2=WORD1",
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
````

#### Edit R97: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    let b = s_after_next(&o);
    assert!(
        b.iter().any(|l| l.starts_with(
````

````
    exit(&o, 0);
    let b = s_w14_after_next(&o);
    assert!(
        b.iter().any(|l| l.starts_with(
````

#### Edit R98: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(
````

````
    exit(&o, 0);
    let b = s_w14_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(
````

#### Edit R99: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let o = los_on(&[&hs], "hot --held @0,@1");
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    let o = los_on(&[&hs], "hot --held @0,@1");
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R100: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
                printed_value(&hs)
            ),
            S_HINT_LIT.to_owned(),
        ],
    );
````

````
                printed_value(&hs)
            ),
            S_LINE10_LIT.to_owned(),
        ],
    );
````

#### Edit R101: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    );
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    );
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R102: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        .collect();
    s_block_is(
        &o,
````

````
        .collect();
    s_w14_block_is(
        &o,
````

#### Edit R103: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(b[1], s_seat_line(0, 'A', "abandon", "avocado"));
````

````
    exit(&o, 0);
    let b = s_w14_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
    assert_eq!(b[1], s_seat_line(0, 'A', "abandon", "avocado"));
````

#### Edit R104: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let b = s_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
````

````
    let b = s_w14_after_next(&o);
    assert_eq!(b[0], S_SIBLING_HINT_LIT, "line 2a first");
````

#### Edit R105: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        Some(&"Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters H and I, and run the same command with `--root - --root-first-card --seat-map H,I,C,E,F,G` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned()),
````

````
        Some(&"Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters H and I, and run the same command with `--root - --root-first-card --seat-map H,I,C,E,F,G` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children".to_owned()),
````

#### Edit R106: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    s_block_is(
        &o,
        &[
````

````
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[
````

#### Edit R107: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
            S_HINT_LIT.to_owned(),
````

````
            S_LINE10_LIT.to_owned(),
````

#### Edit R108: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    s_block_is(
        &o,
        &["no letter is free for the hot seat's new parent seed and the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
````

````
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &["no letter is free for the hot seat's new parent seed and the hot seat's new child: a set has 16 letters (A to P), and the cards of this set's chain have used A, B, C, D, E, F, G, H, I, J, K, L, M, N, O and P, retired seats included; a used letter stays used while its plates are kept. The way out is a new seed set: see `mr procedure a-new-set-when-letters-run-out`. Never make it at round 0 from these seeds: that repeats this set's keys".to_owned()],
````

#### Edit R109: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    exit(&o, 0);
    s_block_is(
        &o,
        &[format!(
````

````
    exit(&o, 0);
    s_w14_block_is(
        &o,
        &[format!(
````

#### Edit R110: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let b = s_after_next(&o);
    assert!(
````

````
    let b = s_w14_after_next(&o);
    assert!(
````

#### Edit R111: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {p} and {l1}, and run the same command with `--root - --root-first-card --seat-map {p},{l1},hot` added after `--root-letters B,D` (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children; the hot seat's new parent {p} is then the new root's child: `create` derives it; give no seed and no records for it"
````

````
        "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters {p} and {l1}, and run the same command with `--root - --root-first-card --seat-map {p},{l1},hot` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children; the hot seat's new parent {p} is then the new root's child: `create` derives it; give no seed and no records for it"
````

#### Edit R112: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let b = s_after_next(&o);
````

````
    let b = s_w14_after_next(&o);
````

#### Edit R113: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    s_block_is(
````

````
    s_w14_block_is(
````

#### Edit R114: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made C, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone",
````

````
        "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made C, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone",
````

#### Edit R115: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
    let gone = h_at(
        &o,
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
    );
    h_in_order(&o, &[frozen, older, gloss, succ, gone]);
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
````

````
    let gone = h_at(
        &o,
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
    );
    h_in_order(&o, &[frozen, older, gloss, succ, gone]);
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
````

#### Edit R116: `crates/mr-cli/tests/fj3_at47.rs` (replace)

````
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
````

````
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
````

#### Edit R117: `crates/mr-cli/tests/fj3_kits.rs` (replace)

````
use crate::fj1_common::*;
````

````
use crate::fj1_common::*;
use crate::fj1_guard::{
    g_later_card_head, g_once, g_root_rehearsal_base, g_root_rehearsal_head,
    g_successor_rehearsal_head, g_t8_base, g_t8_head,
};
````

#### Edit R118: `crates/mr-cli/tests/fj3_kits.rs` (replace)

````
}

#[test]
fn fj3_kit_outputs_gain_only_j3_lines() {
````

````
}

/// W-14 stage 1: RS's successor root rehearsal line before stage 1 (fold
/// J's), as the base prints it: RS (`fj2_common::rs_args`, `--root-letters
/// B,D`, @1 replaced) keeps RN's root seat B.
const G_RS_REHEARSAL_BASE: &str = "rehearse yearly, on the offline computer: `mr child --check --network testnet MR1_CARD`, typing in turn each root plate of this set that made letter B (the lines \"root … made letters …\" in the kit notes of the first card and of each successor made with `--root -` say which root made which; one run per plate, each its ms1 string at the prompt and that root's passphrase from memory, none if it has none), each run must exit 0 (it prints no words); a letter this card replaced prints \"letter <L>: replaced on this card\". If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see \"Rehearsing the root\" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down";

/// W-14 stage 1 (spec §11.1 items 3 and 5): golden output `name`'s
/// stripped text `text` with stage 1's lines put back to the base's, each
/// head line asserted once. `run/rn` (RN, root 1 making B and D on
/// testnet): T8 and the root rehearsal line name `--letters B,D`, and the
/// later-card line is stage 1's, not J2's. `run/rs` (RS, a later card given
/// `--root-letters B,D`): the later-card line is inserted right after the
/// block table and right before the successor's root rehearsal line, which
/// is stage 1's (root 1's plate, `--letters B`). Every other output as is.
fn g_unstage1(name: &str, text: &str) -> String {
    let mut ls: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let what = format!("{name}: head");
    match name {
        "run/rn" => {
            for (base, head) in [
                (g_t8_base(1, "testnet"), g_t8_head(1, "testnet", "B,D")),
                (
                    g_root_rehearsal_base(1, "testnet"),
                    g_root_rehearsal_head(1, "testnet", "B,D"),
                ),
                (new_later_card_line("B,D"), g_later_card_head(&["B,D"])),
            ] {
                let at = g_once(&ls, &head, &what);
                ls[at] = base;
            }
        }
        "run/rs" => {
            let at = g_once(&ls, &g_later_card_head(&["B,D"]), &what);
            assert!(
                at > 0 && ls[at - 1].starts_with("P: "),
                "{name}: the later-card line right after the block table"
            );
            assert_eq!(
                ls.get(at + 1),
                Some(&g_successor_rehearsal_head("testnet", &[(1, "B")])),
                "{name}: the successor's root rehearsal line right after the later-card line"
            );
            ls.remove(at);
            ls[at] = G_RS_REHEARSAL_BASE.to_owned();
        }
        _ => {}
    }
    ls.join("\n")
}

#[test]
fn fj3_kit_outputs_gain_only_j3_lines() {
````

#### Edit R119: `crates/mr-cli/tests/fj3_kits.rs` (replace)

````
    // kit's, naming the creator), in that order.
````

````
    // kit's, naming the creator), in that order. W-14 stage 1 (spec §11.1
    // items 3 and 5): `run/rn`'s and `run/rs`'s stage-1 lines are put back
    // to the base's before the hash (`g_unstage1`).
````

#### Edit R120: `crates/mr-cli/tests/fj3_kits.rs` (replace)

````
            k_sha(stripped),
````

````
            k_sha(&g_unstage1(name, stripped)),
````

#### Edit R121: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
        "--root-letters <L,…>",
````

````
        "--root-letters <[N:]L,…>",
````

#### Edit R122: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
    holds(&err(&o), "error: invalid value for '--root-letters <L,…>'");
````

````
    holds(
        &err(&o),
        "error: invalid value for '--root-letters <[N:]L,…>'",
    );
````

#### Edit R123: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
    let text = "`root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made";
````

````
    let text = "`root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made";
````

#### Edit R124: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
````

````
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
````

#### Edit R125: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "`--root-letters`: letter E fills no seat of the cards given (their letters: B, D and {y0}); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if E is in them, give every card of this set with `--card`, retired cards included"
````

````
            "`--root-letters`: letter E fills no seat of the cards given (their letters: B, D and {y0}); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if E is in them, give every card of this set with `--card`, retired cards included"
````

#### Edit R126: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B, D, G and J); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
````

````
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B, D, G and J); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
````

#### Edit R127: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
        "`--root-letters`: letter G fills no seat of the cards given (their letters: B, C and F); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if G is in them, give every card of this set with `--card`, retired cards included",
````

````
        "`--root-letters`: letter G fills no seat of the cards given (their letters: B, C and F); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if G is in them, give every card of this set with `--card`, retired cards included",
````

#### Edit R128: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
        ],
````

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
        ],
````

#### Edit R129: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
        ],
````

````
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
        ],
````

#### Edit R130: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
    // Run what you print: the clause's "adding `--root-letters`", filled
    // with RN's root letters, B,D.
    let line = g_line(&o, "seat @1 (letter D): counted as gone: ");
    let flag = g_words_of(&line, "--root-letters", 0);
    assert_eq!(flag, s(&["--root-letters"]), "the clause's flag");
    let mut again = args.clone();
    again.extend(flag);
    again.push("B,D".to_owned());
````

````
    // Run what you print: the clause names the `--root-letters` values of
    // the line "later cards …" in the kit notes of this set's newest card
    // (RN), as printed; added as RN's creator kit prints them (B,D).
    let line = g_line(&o, "seat @1 (letter D): counted as gone: ");
    holds(
        &line,
        "run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed;",
    );
    let flags = crate::w14s1_cli::v_later_root_letters(&rn);
    assert_eq!(flags, s(&["--root-letters", "B,D"]));
    let mut again = args.clone();
    again.extend(flags);
````

#### Edit R131: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
````

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again with `--held @0` in place of `--held none`, and B is not gone",
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
````

#### Edit R132: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "then make a successor replacing seats @0",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
            "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`",
        ],
````

````
            "then make a successor replacing seats @0",
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
            "`--destroyed`: if anyone could have reached the ms1 plate of B and the signer holding B before it was destroyed, run again without `--destroyed`",
        ],
````

#### Edit R133: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
        ],
````

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
        ],
````

#### Edit R134: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @2 (letter F): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made F, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds F, on a signer or its own ms1 plate, runs this again adding `--held @2`, and F is not gone",
````

````
            "seat @2 (letter F): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made F, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds F, on a signer or its own ms1 plate, runs this again adding `--held @2`, and F is not gone",
````

#### Edit R135: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
````

````
            "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
````

#### Edit R136: `crates/mr-cli/tests/fj3_los.rs` (replace)

````
            "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone",
````

````
            "seat @3 (letter G): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made G, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds G, on a signer or its own ms1 plate, runs this again adding `--held @3`, and G is not gone",
````

#### Edit R137: `crates/mr-cli/tests/fj3_pages.rs` (replace)

````
    // Run what you print (r1 N3): AT66's partial command on RN, AT33 and
    // AT34 completing it, in step 4's then step 5's order.
    let destroyed = backticked_command(paras[1], "--destroyed");
    assert_eq!(destroyed, "--destroyed root");
    let rn = rn();
    let mut a = rn.strings.clone();
    a.extend(destroyed.split(' ').map(str::to_owned));
    let o = los(&a);
````

````
    // Run what you print (r1 N3): AT66's partial command, `mr
    // lost-or-stolen` with every card in the kit (RN's strings) and
    // `--destroyed root`, both taken from the page, on testnet at the tip;
    // AT33 and AT34 completing it, in step 4's then step 5's order.
    let stem = backticked_command(paras[1], "mr lost-or-stolen");
    assert_eq!(stem, "mr lost-or-stolen");
    let destroyed = backticked_command(paras[1], "--destroyed");
    assert_eq!(destroyed, "--destroyed root");
    let rn = rn();
    let mut a: Vec<String> = shell_words(&stem).into_iter().skip(1).collect();
    a.extend(rn.strings.iter().cloned());
    a.extend(shell_words(&destroyed));
    a.extend(s(&["--network", "testnet"]));
    a.extend(crate::root_fixtures::tip_args("testnet"));
    let o = run(&a);
````

#### Edit R138: `crates/mr-cli/tests/fj3_pages.rs` (replace)

````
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
````

````
    let o = run(&a);
    exit(&o, 2);
    assert_eq!(
        err(&o),
        "mr: `root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made\n"
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // AT34's remedy: the `--root-letters` values of RN's later-card line
    // (RN is this set's newest card), as printed.
    let letters = crate::w14s1_cli::v_later_root_letters(&rn);
    assert_eq!(letters, s(&["--root-letters", "B,D"]));
    a.extend(letters);
    let o = run(&a);
````

#### Edit R139: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
//! card whose shape 1 ends after shape 0. Signet, FX1's children B and D.
````

````
//! card whose shape 1 ends after shape 0. Signet, FX1's children B and D.
//!
//! The shape ids (`4106fefc`, `543232c7`, `118cb4b1`) and card ids
//! (`da91efef`, `7f7b2c28`) derive from FX1's D, so walk 2b (W-14 stage 1)
//! moved them; the spec prints none of them: each was measured on the stage
//! 1 code from these tests' own `export` output.
````

#### Edit R140: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "member (3, 0): chain 110, receive chain; shape 1 (id 9691750c)",
````

````
        "member (3, 0): chain 110, receive chain; shape 1 (id 4106fefc)",
````

#### Edit R141: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "member (0, 0) [card 384934d3]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; shape 0 (id 7f0a0b98)",
        "member (3, 0) [card 384934d3]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680 (≈ 2037-05-10); shape 1 (id 9691750c)",
        "member (7, 0) [card 384934d3]: chain 254, change chain 255; @0 any time; @1 from height 1,627,920 (≈ 2040-12-14); shape 1 (id 9691750c)",
````

````
        "shape 0 (id 543232c7): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 4106fefc): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "member (0, 0) [card da91efef]: chain 0, change chain 1; @0 any time; @1 each UTXO's confirmation + 52,560 blocks; shape 0 (id 543232c7)",
        "member (3, 0) [card da91efef]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680 (≈ 2037-05-10); shape 1 (id 4106fefc)",
        "member (7, 0) [card da91efef]: chain 254, change chain 255; @0 any time; @1 from height 1,627,920 (≈ 2040-12-14); shape 1 (id 4106fefc)",
````

#### Edit R142: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 7f0a0b98): not scanned: this shape has no epoch axis, so its only epoch is 0",
        "shape 1 (id 9691750c): epochs 3 … 3; deadlines from height 1,417,680 to height 1,417,680",
        "member (3, 0) [card 384934d3]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680; shape 1 (id 9691750c)",
````

````
        "shape 0 (id 543232c7): not scanned: this shape has no epoch axis, so its only epoch is 0",
        "shape 1 (id 4106fefc): epochs 3 … 3; deadlines from height 1,417,680 to height 1,417,680",
        "member (3, 0) [card da91efef]: chain 110, change chain 111; @0 any time; @1 from height 1,417,680; shape 1 (id 4106fefc)",
````

#### Edit R143: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 5; deadlines from height 1,260,000 to height 1,522,800",
````

````
        "shape 0 (id 543232c7): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 4106fefc): epochs 0 … 5; deadlines from height 1,260,000 to height 1,522,800",
````

#### Edit R144: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 9691750c): epochs 0 … 9488; deadlines from height 1,260,000 to height 499,949,280",
````

````
        "shape 0 (id 543232c7): epoch 0 only (this shape has no epoch axis)",
        "shape 1 (id 4106fefc): epochs 0 … 9488; deadlines from height 1,260,000 to height 499,949,280",
````

#### Edit R145: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 9691750c): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "shape 1 (id 7f0a0b98): epoch 0 only (this shape has no epoch axis)",
````

````
        "shape 0 (id 4106fefc): epochs 0 … 7; deadlines from height 1,260,000 (≈ 2034-08-28) to height 1,627,920 (≈ 2040-12-14)",
        "shape 1 (id 543232c7): epoch 0 only (this shape has no epoch axis)",
````

#### Edit R146: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 9691750c): not scanned: its last valid epoch is 9488",
        "shape 1 (id 3b0fe7d7): epochs 9489 … 9489; deadlines from height 250,630,920 to height 250,630,920",
        "member (9489, 0) [card 19236d1b]: chain 341606, change chain 341607; @0 any time; @1 from height 250,630,920; shape 1 (id 3b0fe7d7)",
````

````
        "shape 0 (id 4106fefc): not scanned: its last valid epoch is 9488",
        "shape 1 (id 118cb4b1): epochs 9489 … 9489; deadlines from height 250,630,920 to height 250,630,920",
        "member (9489, 0) [card 7f7b2c28]: chain 341606, change chain 341607; @0 any time; @1 from height 250,630,920; shape 1 (id 118cb4b1)",
````

#### Edit R147: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 0 (id 9691750c): epochs 9486 … 9488; deadlines from height 499,844,160 to height 499,949,280",
        "shape 1 (id 3b0fe7d7): epochs 9486 … 9492; deadlines from height 250,552,080 to height 250,709,760",
````

````
        "shape 0 (id 4106fefc): epochs 9486 … 9488; deadlines from height 499,844,160 to height 499,949,280",
        "shape 1 (id 118cb4b1): epochs 9486 … 9492; deadlines from height 250,552,080 to height 250,709,760",
````

#### Edit R148: `crates/mr-cli/tests/fx_export_epoch_axis.rs` (replace)

````
        "shape 1 (id 7f0a0b98): not scanned: this shape has no epoch axis, so its only epoch is 0",
````

````
        "shape 1 (id 543232c7): not scanned: this shape has no epoch axis, so its only epoch is 0",
````

#### Edit R149: `crates/mr-cli/tests/m12_fold_e45.rs` (replace)

````
        ("create/rootrun.rs", "--sibling"),
````

````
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
````

#### Edit R150: `crates/mr-cli/tests/m13a_create_core.rs` (replace)

````
    let o = oh().with(&["--horizon", "32"]).run();
    code(&o, 1);
    has(&o, "11 … 31 years");
    // 11 prints the heir's scan.
    let o = oh().with(&["--horizon", "11"]).run();
    ok(&o);
    has(&o, "horizon: 11 years: the heir's default scan covers");
````

````
    // W-14 stage 1: the field holds 11 … 63 (spec §7 `create`, §3
    // *Horizon*), so 32 is taken and 64 is refused.
    let o = oh().with(&["--horizon", "64"]).run();
    code(&o, 1);
    has(
        &o,
        "`--horizon 64`: the horizon field holds 11 … 63 years (§3)",
    );
    // 11 and 32 print the heir's scan.
    for y in ["11", "32"] {
        let o = oh().with(&["--horizon", y]).run();
        ok(&o);
        has(
            &o,
            &format!("horizon: {y} years: the heir's default scan covers"),
        );
    }
````

#### Edit R151: `crates/mr-cli/tests/w14s1_cli.rs` (append)

````
//! W-14 stage 1's CLI rows (TRACE section "W-14, stage 1: derivation and
//! record grammar (spec)"; plan `design/PLAN_build_w14-stage1.md`). Each
//! test is named as its TRACE row; fixtures are `w14s1_common`'s,
//! `fj2_common`'s, `fj1_common`'s and `root_fixtures`'.

#![allow(unused_imports)]

use crate::w14s1_common;

// ---- section A ----

/// Words of every line of `t` that is a 24-word phrase, each with the line
/// after it (the words block `mr child` prints for one letter: the words,
/// then their passphrase line).
fn a_word_blocks(t: &str) -> Vec<String> {
    let ls: Vec<&str> = t.lines().collect();
    ls.iter()
        .enumerate()
        .filter(|(_, l)| {
            let w: Vec<&str> = l.split(' ').collect();
            w.len() == 24 && w.iter().all(|x| x.chars().all(|c| c.is_ascii_lowercase()))
        })
        .map(|(i, l)| format!("{l}\n{}", ls.get(i + 1).copied().unwrap_or("")))
        .collect()
}

/// The first index from `BASE(1)` (testnet) whose BIP-85 24-word child of
/// the root `words` (no passphrase) has `letter`, by a scan of BIP-85 L117
/// (`bip85::bip39_entropy`), not through `grown`.
fn a_testnet_index(words: &str, letter: char) -> u32 {
    let e = mr_codec::root::read_root(1, words).expect("a fixture root");
    let x = mr_codec::root::root_master(&e, "").expect("root master");
    let l = letter as u8 - b'A';
    (mr_codec::root::base(1)..)
        .find(|&i| {
            mr_codec::seeds::letter_of(&mr_codec::bip85::bip39_entropy(&x, 24, i).unwrap()) == l
        })
        .unwrap()
}

/// The words of the BIP-85 24-word child at `index` of the root `words`.
fn a_child_words(words: &str, index: u32) -> String {
    let e = mr_codec::root::read_root(1, words).expect("a fixture root");
    let x = mr_codec::root::root_master(&e, "").expect("root master");
    let ent = mr_codec::bip85::bip39_entropy(&x, 24, index).unwrap();
    mr_codec::seeds::Seed::from_entropy(mr_codec::seeds::SeedLanguage::English, &ent, "")
        .unwrap()
        .words_text()
        .to_string()
}

/// Whitespace runs made one space.
fn a_squeeze(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn w14s1_child_walk2b_indexes() {
    // TRACE: R3 with FX3, `mr child --check --network testnet --letters
    // B,C,D,G,H MR1_CARD`: exit 0, each seat's line names its walk 2b
    // index; RN with FX1, `--letters B,D`: D at 274131.
    use crate::fj1_common::{exit, has_line, out, s};
    use crate::fj2_common::{FX_1, FX_3, fx_stdin, mr_with, rn};
    let r3 = w14s1_common::r3();
    let mut a = s(&[
        "child",
        "--check",
        "--network",
        "testnet",
        "--letters",
        "B,C,D,G,H",
    ]);
    a.extend(r3.strings.iter().cloned());
    let o = mr_with(&a, &fx_stdin(FX_3));
    exit(&o, 0);
    for (seat, l, i) in [
        (0, 'B', 274144),
        (1, 'C', 274195),
        (3, 'D', 274127),
        (5, 'H', 274125),
        (6, 'G', 274138),
    ] {
        // Each index the first from BASE(1) with its letter.
        assert_eq!(a_testnet_index(FX_3.words, l), i, "FX3 {l}");
        has_line(
            &out(&o),
            &format!("seat @{seat} letter {l}: child of this root at index {i}: matches"),
        );
    }
    let rn = rn();
    let mut a = s(&[
        "child",
        "--check",
        "--network",
        "testnet",
        "--letters",
        "B,D",
    ]);
    a.extend(rn.strings.iter().cloned());
    let o = mr_with(&a, &fx_stdin(FX_1));
    exit(&o, 0);
    assert_eq!(a_testnet_index(FX_1.words, 'D'), 274131);
    has_line(
        &out(&o),
        "seat @1 letter D: child of this root at index 274131: matches",
    );
}

#[test]
fn w14s1_child_letters_d_alone_same_d() {
    // TRACE: FX1, no card: `mr child --network testnet --letters D` prints
    // exactly the words block that `--letters B,D` prints second, and
    // `--letters B` the one it prints first (spec §5c *Walk 2b*: "so mr
    // child --letters D gives the same D as a run over every mask letter").
    use crate::fj1_common::{err, exit, s};
    use crate::fj2_common::{FX_1, fx_stdin, mr_with};
    let blocks = |letters: &str| {
        let o = mr_with(
            &s(&["child", "--network", "testnet", "--letters", letters]),
            &fx_stdin(FX_1),
        );
        exit(&o, 0);
        a_word_blocks(&err(&o))
    };
    let bd = blocks("B,D");
    assert_eq!(bd.len(), 2, "{bd:?}");
    assert_ne!(bd[0], bd[1]);
    assert_eq!(blocks("D"), vec![bd[1].clone()]);
    assert_eq!(blocks("B"), vec![bd[0].clone()]);
    // D's words are FX1's BIP-85 child at D's first index from BASE(1)
    // (274131), computed here without `grown`.
    let d = a_testnet_index(FX_1.words, 'D');
    assert_eq!(d, 274131);
    assert!(
        bd[1].starts_with(&format!("{}\n", a_child_words(FX_1.words, d))),
        "{}",
        bd[1]
    );
}

#[test]
fn w14s1_create_horizon_range() {
    // TRACE: spec §7 `create` *Horizon*: "the horizon field holds 11 … 63
    // years (§3)".
    use crate::fj1_common::{all, create_output, err, exit, n_args, out};
    use crate::m13a_common::{Cr, OH, minted};
    use crate::m13b_common::{Up, minted_card};
    use mr_codec::Network;
    let oh = || Cr::new(OH).with(&["--delta-blocks", "52560"]);
    let set31 = minted(&oh().with(&["--horizon", "31"]).run(), Network::Testnet).set_id();
    for y in ["32", "63"] {
        let o = oh().with(&["--horizon", y]).run();
        exit(&o, 0);
        assert!(
            out(&o).contains(&format!(
                "horizon: {y} years: the heir's default scan covers"
            )),
            "{}",
            all(&o)
        );
        let c = minted(&o, Network::Testnet);
        assert_eq!(c.header.horizon, Some(y.parse().unwrap()));
        assert_eq!(c.set_id(), set31, "{y}: the set id of `--horizon 31`");
    }
    let range = "mr: `--horizon 64`: the horizon field holds 11 … 63 years (§3)";
    let o = oh().with(&["--horizon", "64"]).run();
    exit(&o, 1);
    assert!(err(&o).contains(range), "{}", err(&o));
    // 10: today's text (`m13a_create_horizon_lt11_refused`'s).
    let o = oh().with(&["--horizon", "10"]).run();
    exit(&o, 1);
    assert!(
        err(&o).contains(
            "the horizon is at least 11 years; 10 is the default and is written by omitting the field"
        ),
        "{}",
        err(&o)
    );
    // N (no epoch axis) with `--horizon 32`.
    let o = create_output(&n_args(&["--horizon", "32"]));
    exit(&o, 1);
    assert!(
        err(&o).contains("mr: `--horizon`: this card has no epoch axis, so no e_hi to move (§3)"),
        "{}",
        err(&o)
    );
    // `upgrade` (`m13b_upgrade_flag_horizon`'s run) with `--horizon 64`.
    let mut u = Up::new(crate::m13b_common::OH);
    u.axis = vec!["--delta-blocks".into(), "52560".into()];
    let ok = u.clone().with(&["--horizon", "12"]).run();
    exit(&ok, 0);
    assert_eq!(minted_card(&ok, Network::Testnet).header.horizon, Some(12));
    let o = u.with(&["--horizon", "64"]).run();
    exit(&o, 1);
    assert!(err(&o).contains(range), "{}", err(&o));
}

#[test]
fn w14s1_flag_horizon_help() {
    // TRACE (flag row): `create --help` and `upgrade --help`, both forms,
    // print §7's help for `--horizon <years>`.
    use crate::fj1_common::{exit, out, run, s};
    let want = "--horizon <years> The heir's default scan horizon in years (11 … 63; 10 is the default, written by omitting the field)";
    for verb in ["create", "upgrade"] {
        for flag in ["--help", "-h"] {
            let o = run(&s(&[verb, flag]));
            exit(&o, 0);
            assert_eq!(
                a_squeeze(&out(&o)).matches(want).count(),
                1,
                "{verb} {flag}:\n{}",
                out(&o)
            );
        }
    }
}

// ---- section C ----
// Every printed `mr child --check` names `--letters`: §7 `create` *Root
// mode: day-0 checks* (T8) and *Root mode: kits* (the rehearsal line), *Root
// mode: keys* (the "has no key" tail), and the four §5c procedures. Expected
// texts are the spec's, its line breaks joined by one space; card strings,
// plates and words are computed by the fixtures.

use crate::fj1_common as c_fj1;
use crate::fj2_common as c_fj2;
use crate::m11_common as c_m11;
use crate::m13a_common as c_m13a;
use crate::root_fixtures as c_rf;
use crate::w14s1_common as c_w14;
use std::process::Output as COutput;

/// Spec §7 `create` *Root mode: day-0 checks*: T8 of root `n` on testnet,
/// `letters` its `--letters` value (the kit notes' T8 line prints the same
/// text).
fn c_t8(n: usize, letters: &str) -> String {
    format!(
        "on the offline computer, with root {n} read from its plate, run `mr child --check --network testnet --letters {letters} MR1_CARD` at this sitting, typing the plate's ms1 string at its prompt; it exits 0 only when every letter of `--letters` matches its seat (it prints the per-seat lines, no words). If it passes: go on to the closing checklist, without wiping the offline computer or destroying anything yet. If it does not: deposit nothing, destroy nothing and keep the paper root; {}",
        c_rf::ptr("When a day-0 check fails")
    )
}

/// Spec §7 `create` *Root mode: kits*: the root rehearsal line of root `n`
/// on testnet, `letters` as T8's, ended by the wipe line (spec §5c, `mr
/// root`).
fn c_rehearsal(n: usize, letters: &str) -> String {
    format!(
        "rehearse yearly, on the offline computer: `mr child --check --network testnet --letters {letters} MR1_CARD`, typing root {n}'s plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none), must exit 0 (it prints no words); it tests root {n}'s passphrase too, if it has one. If it fails, or you cannot recall the passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; {}. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down",
        c_rf::ptr("Rehearsing the root")
    )
}

/// Every backticked text of `t` that begins `start`, its whitespace
/// squeezed (a command a page wraps over lines read as one), each once.
fn c_spans(t: &str, start: &str) -> Vec<String> {
    let mut v: Vec<String> = t
        .split('`')
        .skip(1)
        .step_by(2)
        .map(c_fj2::squeezed)
        .filter(|x| x.starts_with(start))
        .collect();
    v.dedup();
    v
}

/// The one printed command of `t` that begins `start` (asserted one),
/// split as a shell splits it, its leading `mr` left out: run what you
/// print.
fn c_cmd(t: &str, start: &str) -> Vec<String> {
    let v = c_spans(t, start);
    assert_eq!(v.len(), 1, "one `{start}…` in:\n{t}");
    let mut w = c_fj1::shell_words(&v[0]);
    assert_eq!(w.remove(0), "mr", "{t}");
    w
}

/// The value after `flag` in `w`.
fn c_value_of(w: &[String], flag: &str) -> String {
    let at = w
        .iter()
        .position(|x| x == flag)
        .unwrap_or_else(|| panic!("no {flag} in {w:?}"));
    w[at + 1].clone()
}

/// Root `n`'s plate (its ms1 string), as `create` printed it on stderr
/// ("root <n>'s plate: engrave this ms1 string: …").
fn c_plate(m: &c_w14::Made, n: usize) -> String {
    let head = format!("root {n}'s plate: engrave this ms1 string:");
    m.stderr
        .lines()
        .find_map(|l| l.split_once(&head).map(|(_, x)| x.trim().to_owned()))
        .unwrap_or_else(|| panic!("no {head:?} in:\n{}", m.stderr))
}

/// The one line of `ls` that begins `prefix` and holds `part`.
fn c_line(ls: &[String], prefix: &str, part: &str) -> String {
    let v: Vec<&String> = ls
        .iter()
        .filter(|l| l.starts_with(prefix) && l.contains(part))
        .collect();
    assert_eq!(
        v.len(),
        1,
        "one line {prefix:?} … {part:?} in:\n{}",
        ls.join("\n")
    );
    v[0].clone()
}

/// The T8 line of root `n` in `ls` (a checklist or kit notes).
fn c_t8_of(ls: &[String], n: usize) -> String {
    c_line(
        ls,
        &format!("on the offline computer, with root {n} read from its plate"),
        "",
    )
}

/// The rehearsal line of root `n` in `ls` (kit notes).
fn c_rehearsal_of(ls: &[String], n: usize) -> String {
    c_line(
        ls,
        "rehearse yearly, on the offline computer:",
        &format!("typing root {n}'s plate"),
    )
}

/// Runs `mr <args>` with a root typed at its prompt (`root`: its words or
/// its ms1 string; no passphrase).
fn c_run(args: &[String], root: &str) -> COutput {
    c_m13a::run_with_stdin(args, &c_fj2::root_stdin(root))
}

/// The child `l`'s words of root `r` on testnet.
fn c_words(r: &c_rf::FixtureRoot, l: char) -> String {
    c_fj2::fxwords(r, l)
}

/// `mr procedure <name>`'s page.
fn c_page(name: &str) -> String {
    c_fj2::procedure_page(name)
}

/// Asserts the run `o` exits `code`.
#[track_caller]
fn c_exit(o: &COutput, code: i32) {
    assert_eq!(o.status.code(), Some(code), "{}", c_m11::all(o));
}

/// Asserts the run `o` checked each of `letters` ("letter <L>: matched")
/// and printed no words of `root`'s children `letters`.
#[track_caller]
fn c_matched(o: &COutput, root: &c_rf::FixtureRoot, letters: &str) {
    let all = c_m11::all(o);
    for l in letters.split(',') {
        let l = l.chars().next().expect("a letter");
        assert!(all.contains(&format!("letter {l}: matched")), "{l}:\n{all}");
        assert!(!all.contains(&c_words(root, l)), "words of {l}:\n{all}");
    }
}

#[test]
fn w14s1_t8_line_names_letters() {
    // RN: stdout's T8 line (the closing checklist) and the creator kit
    // notes' T8 line.
    let rn = c_fj2::rn();
    let c = c_fj2::checklist_of(&rn.stdout);
    let n = rn.notes("alice");
    for ls in [&c, &n] {
        assert_eq!(c_t8_of(ls, 1), c_t8(1, "B,D"));
    }
    // R3: one T8 line per root, root 1's letters ascending (its seats are
    // @0 B, @1 C, @3 D, @5 H, @6 G), root 2's E,F.
    let r3 = c_w14::r3();
    let c3 = c_fj2::checklist_of(&r3.stdout);
    let n3 = r3.notes("alice");
    for ls in [&c3, &n3] {
        assert_eq!(c_t8_of(ls, 1), c_t8(1, "B,C,D,G,H"));
        assert_eq!(c_t8_of(ls, 2), c_t8(2, "E,F"));
    }
    // Run what you print: each T8 command, MR1_CARD the card's strings, its
    // root's plate typed at its prompt.
    let cases: [(&c_w14::Made, usize, &c_rf::FixtureRoot, &str); 3] = [
        (&rn, 1, &c_rf::FX1, "B,D"),
        (&r3, 1, &c_rf::FX3, "B,C,D,G,H"),
        (&r3, 2, &c_rf::FX4, "E,F"),
    ];
    for (m, k, root, letters) in cases {
        let line = c_t8_of(&c_fj2::checklist_of(&m.stdout), k);
        let w = c_cmd(&line, "mr child --check");
        let args = c_fj1::fill(&w, &[("MR1_CARD", m.strings.clone())]);
        let o = c_run(&args, &c_plate(m, k));
        c_exit(&o, 0);
        c_matched(&o, root, letters);
    }
    // Root 1's command with root 2's (FX4's) plate: exit 2.
    let line = c_t8_of(&c3, 1);
    let args = c_fj1::fill(
        &c_cmd(&line, "mr child --check"),
        &[("MR1_CARD", r3.strings.clone())],
    );
    let o = c_run(&args, &c_plate(&r3, 2));
    c_exit(&o, 2);
    assert!(
        c_m11::err(&o).contains("this root's mask does not list B"),
        "{}",
        c_m11::all(&o)
    );
}

#[test]
fn w14s1_t8_letters_rule() {
    // J4 (FX1 {B, D}; the hot seat @2 on a shape of its own): T8's
    // `--letters` is B,D: every letter of a card seat other than the hot
    // seat that root 1 makes, each once, in capitals, ascending. (No input
    // makes "other than the hot seat" fail: the hot child's letter is fresh
    // of every seat, and a mask letter is a seat's; review r4 S1 M3.)
    let j4 = c_fj2::create_in(
        &c_fj2::journey_args(c_rf::j4()),
        &c_fj2::fx_stdin(&c_rf::FX1),
    );
    let line = c_t8_of(&c_fj2::checklist_of(&j4.stdout), 1);
    assert_eq!(line, c_t8(1, "B,D"));
    let w = c_cmd(&line, "mr child --check");
    let letters = c_value_of(&w, "--letters");
    let ls: Vec<char> = letters
        .split(',')
        .map(|x| x.parse().expect("one letter"))
        .collect();
    let mut sorted = ls.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(ls, sorted, "ascending, each once: {letters}");
    assert!(ls.iter().all(|l| l.is_ascii_uppercase()), "{letters}");
    // Run what you print: J4's T8 command, its root's plate on stdin.
    let args = c_fj1::fill(&w, &[("MR1_CARD", j4.strings.clone())]);
    let o = c_run(&args, &c_plate(&j4, 1));
    c_exit(&o, 0);
    c_matched(&o, &c_rf::FX1, "B,D");
}

#[test]
fn w14s1_root_rehearsal_line_names_letters() {
    // RN's creator kit notes: the rehearsal line names `--letters B,D`;
    // R3's: one line per root with its letters.
    let rn = c_fj2::rn();
    let r3 = c_w14::r3();
    assert_eq!(c_rehearsal_of(&rn.notes("alice"), 1), c_rehearsal(1, "B,D"));
    let n3 = r3.notes("alice");
    assert_eq!(c_rehearsal_of(&n3, 1), c_rehearsal(1, "B,C,D,G,H"));
    assert_eq!(c_rehearsal_of(&n3, 2), c_rehearsal(2, "E,F"));
    // Run what you print: MR1_CARD the card's strings, the root's plate at
    // its prompt: exit 0, no words.
    let cases: [(&c_w14::Made, usize, &c_rf::FixtureRoot, &str); 3] = [
        (&rn, 1, &c_rf::FX1, "B,D"),
        (&r3, 1, &c_rf::FX3, "B,C,D,G,H"),
        (&r3, 2, &c_rf::FX4, "E,F"),
    ];
    for (m, k, root, letters) in cases {
        let line = c_rehearsal_of(&m.notes("alice"), k);
        let args = c_fj1::fill(
            &c_cmd(&line, "mr child --check"),
            &[("MR1_CARD", m.strings.clone())],
        );
        let o = c_run(&args, &c_plate(m, k));
        c_exit(&o, 0);
        c_matched(&o, root, letters);
    }
}

#[test]
fn w14s1_has_no_key_root_tail_letters() {
    // RN's command without @1's key: exit 1, the "has no key" refusal with
    // its root tail (spec §7 `create` *Root mode: keys*), <path> @1's
    // testnet path at round 0.
    let args: Vec<String> = c_fj2::rn_args()
        .into_iter()
        .filter(|x| !x.starts_with("@1="))
        .collect();
    let o = c_fj2::run_create(&args, &c_fj2::fx_stdin(&c_rf::FX1));
    c_exit(&o, 1);
    let p1 = c_fj1::path(1, 0);
    let tail = format!(
        "`mr` never generates a seed: on the offline computer, `mr child --network testnet --letters D`, root 1 typed at its prompt, prints root 1's child D's words; load them on this seat's signer with no passphrase and export the key at {p1}; do not wipe the offline computer yet: at this sitting it is wiped once, at its end, after the closing checklist (the wipe line, its last step)"
    );
    let e = c_m11::err(&o);
    assert!(e.contains(&tail), "{e}");
    // Run what you print (no card), FX1 typed at its prompt: exit 0, D's
    // words only.
    let r = c_run(&c_cmd(&e, "mr child --network"), c_rf::FX1.words);
    c_exit(&r, 0);
    let all = c_m11::all(&r);
    assert!(all.contains(&c_words(&c_rf::FX1, 'D')), "{all}");
    assert!(!all.contains(&c_words(&c_rf::FX1, 'B')), "{all}");
}

#[test]
fn w14s1_proc_first_sitting_step_3() {
    // `mr procedure the-first-sitting` prints step 3 with `--letters`.
    let page = c_page("the-first-sitting");
    assert!(
        c_fj2::squeezed(&page).contains("`mr child --network NET --letters LETTERS`, LETTERS as at step 2, the root's words typed at its prompt, then the same passphrase."),
        "{page}"
    );
    // Run what you print: NET testnet, LETTERS B,D (step 2's for FX1, whose
    // mask is {B, D}), FX1 on stdin: exit 0, B's and D's words.
    let w = c_fj1::fill(
        &c_cmd(&page, "mr child --network NET"),
        &[
            ("NET", c_fj1::s(&["testnet"])),
            ("LETTERS", c_fj1::s(&["B,D"])),
        ],
    );
    let o = c_run(&w, c_rf::FX1.words);
    c_exit(&o, 0);
    let all = c_m11::all(&o);
    for l in ['B', 'D'] {
        assert!(all.contains(&c_words(&c_rf::FX1, l)), "{l}:\n{all}");
    }
}

#[test]
fn w14s1_proc_first_sitting_step_7() {
    // The page prints step 7 and its two-root paragraph so.
    let page = c_page("the-first-sitting");
    let sq = c_fj2::squeezed(&page);
    for want in [
        "`mr child --check --network NET --letters LETTERS MR1_CARD`, MR1_CARD the card's strings from `report.txt` and LETTERS the `--letters` of the root's T8 line there,",
        "with that root's LETTERS (its own T8 line);",
    ] {
        assert!(sq.contains(want), "{want}\n{page}");
    }
    let w = c_cmd(&page, "mr child --check --network NET");
    // Run what you print: RN's card, LETTERS from RN's T8 line; R3's two
    // roots, each with its own T8 line's LETTERS and plate: exit 0.
    let rn = c_fj2::rn();
    let r3 = c_w14::r3();
    let cases: [(&c_w14::Made, usize, &c_rf::FixtureRoot); 3] = [
        (&rn, 1, &c_rf::FX1),
        (&r3, 1, &c_rf::FX3),
        (&r3, 2, &c_rf::FX4),
    ];
    for (m, k, root) in cases {
        let t8 = c_t8_of(&c_fj2::checklist_of(&m.stdout), k);
        let letters = c_value_of(&c_cmd(&t8, "mr child --check"), "--letters");
        let args = c_fj1::fill(
            &w,
            &[
                ("NET", c_fj1::s(&["testnet"])),
                ("LETTERS", vec![letters.clone()]),
                ("MR1_CARD", m.strings.clone()),
            ],
        );
        let o = c_run(&args, &c_plate(m, k));
        c_exit(&o, 0);
        c_matched(&o, root, &letters);
    }
}

#[test]
fn w14s1_proc_refuses_root_step_2_2() {
    // `mr procedure when-create-refuses-a-root` prints step 2.2 so.
    let page = c_page("when-create-refuses-a-root");
    assert!(
        c_fj2::squeezed(&page).contains("run `mr child --network NET --letters LETTERS` (LETTERS as in \"The first sitting\" step 3), load its words, export again, and run `create` again."),
        "{page}"
    );
    // Run what you print as step 3's: NET testnet, LETTERS B,D, FX1: exit 0,
    // B's and D's words.
    let w = c_fj1::fill(
        &c_cmd(&page, "mr child --network NET"),
        &[
            ("NET", c_fj1::s(&["testnet"])),
            ("LETTERS", c_fj1::s(&["B,D"])),
        ],
    );
    let o = c_run(&w, c_rf::FX1.words);
    c_exit(&o, 0);
    let all = c_m11::all(&o);
    for l in ['B', 'D'] {
        assert!(all.contains(&c_words(&c_rf::FX1, l)), "{l}:\n{all}");
    }
}

#[test]
fn w14s1_proc_restoring_two_root_plates() {
    // `mr procedure restoring-from-the-root-plate` prints it.
    let page = c_page("restoring-from-the-root-plate");
    assert!(
        c_fj2::squeezed(&page).contains("To tell the plates apart, run `mr child --check --network NET --letters LETTERS MR1_CARD` with each, LETTERS the `--letters` your notes' rehearsal line gives for the root you want:"),
        "{page}"
    );
    let w = c_cmd(&page, "mr child --check --network NET");
    // Run what you print on R3: each root's LETTERS from its rehearsal line,
    // with each plate.
    let r3 = c_w14::r3();
    let n3 = r3.notes("alice");
    let run = |k: usize, plate: usize| {
        let letters = c_value_of(
            &c_cmd(&c_rehearsal_of(&n3, k), "mr child --check"),
            "--letters",
        );
        let args = c_fj1::fill(
            &w,
            &[
                ("NET", c_fj1::s(&["testnet"])),
                ("LETTERS", vec![letters]),
                ("MR1_CARD", r3.strings.clone()),
            ],
        );
        c_run(&args, &c_plate(&r3, plate))
    };
    // Root 1's LETTERS (B,C,D,G,H) with FX3: exit 0, no words.
    let o = run(1, 1);
    c_exit(&o, 0);
    assert!(
        c_m11::all(&o).contains("this root makes letters B, C, D, G and H"),
        "{}",
        c_m11::all(&o)
    );
    c_matched(&o, &c_rf::FX3, "B,C,D,G,H");
    // With FX4: exit 2.
    let o = run(1, 2);
    c_exit(&o, 2);
    assert!(
        c_m11::err(&o).contains("this root's mask does not list B"),
        "{}",
        c_m11::all(&o)
    );
    // Root 2's (E,F) with FX4: exit 0; with FX3: exit 2.
    let o = run(2, 2);
    c_exit(&o, 0);
    c_matched(&o, &c_rf::FX4, "E,F");
    let o = run(2, 1);
    c_exit(&o, 2);
    assert!(
        c_m11::err(&o).contains("this root's mask does not list E"),
        "{}",
        c_m11::all(&o)
    );
}

#[test]
fn w14s1_proc_restoring_own_letters_only() {
    // The page prints step 2 so.
    let page = c_page("restoring-from-the-root-plate");
    assert!(
        c_fj2::squeezed(&page).contains("YOUR_LETTERS are your own root-made letters only, less every heir's, so no heir's words are printed (`mr child` prints the words of `--letters` alone)."),
        "{page}"
    );
    // RN's J11 line's command, `mr child --network testnet --letters B
    // MR1_CARD`, with FX1's plate: exit 0, B's words, none of D's.
    let rn = c_fj2::rn();
    let j11 = c_line(
        &rn.notes("alice"),
        "if every signer of yours is lost or broken: your restore line is",
        "",
    );
    let w = c_cmd(&j11, "mr child --network");
    assert_eq!(
        w,
        c_fj1::s(&[
            "child",
            "--network",
            "testnet",
            "--letters",
            "B",
            "MR1_CARD"
        ])
    );
    let args = c_fj1::fill(&w, &[("MR1_CARD", rn.strings.clone())]);
    let o = c_run(&args, &c_plate(&rn, 1));
    c_exit(&o, 0);
    let all = c_m11::all(&o);
    assert!(all.contains(&c_words(&c_rf::FX1, 'B')), "{all}");
    assert!(!all.contains(&c_words(&c_rf::FX1, 'D')), "{all}");
}

#[test]
fn w14s1_proc_restoring_later_cards() {
    // The page's "Later cards" paragraph prints so.
    let page = c_page("restoring-from-the-root-plate");
    assert!(
        c_fj2::squeezed(&page).contains("give `create` on each the flags of the line \"later cards …\" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`)."),
        "{page}"
    );
    // Run what you print: RA's command with its `--root-letters B,D`
    // replaced by the flags of RN's later-card line (RN's creator kit
    // notes): exit 0, RA's card strings.
    let rn = c_fj2::rn();
    let later = c_line(
        &rn.notes("alice"),
        "later cards are addenda or successors",
        "",
    );
    let flags = c_fj1::shell_words(&c_spans(&later, "--root-letters")[0]);
    assert_eq!(
        flags,
        c_fj1::s(&["--root-letters", "B,D", "--grown", "none"])
    );
    let mut args = c_w14::without_root_letters(&c_fj2::ra_args(&rn, &[]));
    args.extend(flags);
    let o = c_fj2::run_create(&args, "");
    c_exit(&o, 0);
    assert_eq!(
        c_fj1::card_strings_of(&o),
        c_fj2::ra(&rn).strings,
        "RA's card"
    );
}

#[test]
fn w14s1_proc_rehearsing_root_step_1() {
    // `mr procedure rehearsing-the-root` prints step 1 so.
    let page = c_page("rehearsing-the-root");
    assert!(
        c_fj2::squeezed(&page).contains("`mr child --check --network NET --letters LETTERS MR1_CARD`, LETTERS the `--letters` your kit notes' rehearsal line gives for root N, typing root N's plate (its ms1 string) at its prompt and its passphrase from memory (none if it has none)."),
        "{page}"
    );
    // Run what you print: RN's rehearsal line's letters, FX1's plate: exit 0.
    let rn = c_fj2::rn();
    let letters = c_value_of(
        &c_cmd(&c_rehearsal_of(&rn.notes("alice"), 1), "mr child --check"),
        "--letters",
    );
    let args = c_fj1::fill(
        &c_cmd(&page, "mr child --check --network NET"),
        &[
            ("NET", c_fj1::s(&["testnet"])),
            ("LETTERS", vec![letters]),
            ("MR1_CARD", rn.strings.clone()),
        ],
    );
    let o = c_run(&args, &c_plate(&rn, 1));
    c_exit(&o, 0);
    c_matched(&o, &c_rf::FX1, "B,D");
}

// ---- section P ----
// Spec §5e *Root-made seats: `--root-letters`* and *`--grown none`* (W-14
// stage 1): the parser, the refusals read together, their order, the union
// and the texts. Every expected text is the spec's, `\"` read as `"`.

/// The parser's text for a `--root-letters` value at argv position `p`
/// (spec §5e: "invalid value for '--root-letters <[N:]L,…>' at position
/// <p> (not echoed): <reason>").
fn p_root_letters_parse(p: usize, reason: &str) -> String {
    format!("invalid value for '--root-letters <[N:]L,…>' at position {p} (not echoed): {reason}")
}

/// The spec's <reason> for any value but `none`.
const P_VALUE_REASON: &str = "give root letters B to P, comma-separated; with two or more roots, one `--root-letters <n>:<letters>` per root, <n> from 1";

/// The spec's <reason> for a value whose letters part is `none`.
const P_NONE_REASON: &str = "a root that made no seat is not taken: every root makes at least one seat on its first card, and its value lists its letters, as the line \"later cards …\" in the kit notes of this set's newest card prints them";

/// Refusal 1 (spec §5e *Root-made seats*), without "mr: ".
const P_RULE1: &str = "`--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both";

/// Refusal 2, without "mr: ".
fn p_rule2(n: usize) -> String {
    format!("`--root-letters`: root {n} is given twice: give one value per root")
}

/// Refusal 3, without "mr: ".
fn p_rule3(l: char, n: usize, m: usize) -> String {
    format!(
        "`--root-letters`: letter {l} is in the lists of roots {n} and {m}: one letter is one seed"
    )
}

/// Refusal 4, without "mr: ".
fn p_rule4(n: usize, top: usize) -> String {
    format!("`--root-letters`: root {n} has no value: give one value per root, 1 … {top}")
}

/// `--grown` given twice (spec §5e *`--grown none`*), without "mr: ".
const P_GROWN_TWICE: &str = "`--grown none` names no seed: give it alone";

/// T25 (AT23) for one root on testnet (spec §5e *`--root-first-card`*),
/// without "mr: ", <n> 1 and <network> "testnet".
const P_AT23: &str = "`--root` makes the first card of a new seed set, and only that card. Type `--root-first-card` to confirm that no card has ever been made from root 1 on testnet (a re-run at the first card's sitting is the same first card). `mr` cannot check this: it is your statement. If it is false, `create` makes again every seed root 1 made before, at the same letters: a holder who has left, or a thief who took one of those seeds' plates or signers, then holds a key to the new set, and the new set shares seeds with the old one. To add to an existing set use `mr create --addendum-to` with ordinary seeds; a new root joins a set only on a successor that replaces every seat the old root made (`--supersedes --root - --root-first-card --replace …`)";

/// AT87c (spec §5e *Root-made seats*), with "mr: ".
fn p_at87c(l: char, list: &str) -> String {
    format!(
        "mr: `--root-letters`: letter {l} fills no seat of the cards given (their letters: {list}). Copy the values again: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root). If {l} is not in that line, give its values exactly; if it is, a successor replaced its seat, so give the retired card that has it with `--card`, or leave {l} out"
    )
}

/// The required-`--root-letters` refusal (spec §5e, "Required with
/// `--supersedes` and `--root -`"), without "mr: ".
const P_NEEDED: &str = "`--root` on `--supersedes` needs `--root-letters`, the letters your old roots made (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, or the bare list when the set has one root)): a new root must replace every seat they fill";

/// `--root-letters`' help, both forms (spec §5e), after its value name.
const P_ROOT_LETTERS_HELP: &str = "--root-letters <[N:]L,…> The letters your set's roots made, on a later card of a set made with `--root`: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root): `create` then prints each root's move check (T21), and a new root (`--root -`) must replace every seat they fill";

/// `--grown`'s help, both forms (spec §5e *`--grown none`*), after its
/// value name.
const P_GROWN_HELP: &str = "--grown <none> The seeds of this set grown from another seat's seed, as the line \"later cards …\" in the kit notes of this set's newest card prints them: `none`";

/// The parser's text for a `--grown` value at argv position `p` (spec §5e
/// *`--grown none`*).
fn p_grown_parse(p: usize) -> String {
    format!(
        "invalid value for '--grown <none>' at position {p} (not echoed): give `none`, as the line \"later cards …\" in the kit notes of this set's newest card prints it"
    )
}

/// The argv position `mr` names for `args[i]` when `args` runs through
/// `fj2_common::run_create` (argv `mr create <args> …`; `mr` counts the
/// program as 0, so `args[i]` is at `i + 2`: §7 *Input and output*).
fn p_pos(i: usize) -> usize {
    i + 2
}

/// The index in `args` of the value after the `k`-th (0-based) `flag`.
fn p_value_at(args: &[String], flag: &str, k: usize) -> usize {
    args.iter()
        .enumerate()
        .filter(|(_, x)| *x == flag)
        .nth(k)
        .unwrap_or_else(|| panic!("no {flag} #{k} in {args:?}"))
        .0
        + 1
}

/// The `--root-letters` values of `m`'s later-card line (spec §5e *The
/// later-card line on every card*), as printed in its creator kit notes:
/// the backticked flags after "as printed: ", each value after a
/// `--root-letters`.
fn p_later_card_values(m: &crate::fj1_common::Made) -> Vec<String> {
    let line = m
        .notes("alice")
        .into_iter()
        .find(|l| l.starts_with("later cards are addenda or successors"))
        .unwrap_or_else(|| panic!("no later-card line in:\n{}", m.stdout));
    let at = line.find("as printed: `").expect("the flags span") + "as printed: `".len();
    let end = line[at..].find('`').expect("a closed span") + at;
    let words: Vec<&str> = line[at..end].split_whitespace().collect();
    let vals: Vec<String> = words
        .windows(2)
        .filter(|w| w[0] == "--root-letters")
        .map(|w| w[1].to_owned())
        .collect();
    assert!(!vals.is_empty(), "no --root-letters value in {line:?}");
    vals
}

/// A `--root-letters` value as the parser reads it, for a hand-built
/// `CreateRequest` (a test-side reading of the value: B … P are 1 … 15).
fn p_rl(n: Option<usize>, letters: &str) -> (Option<usize>, std::collections::BTreeSet<u8>) {
    (n, letters.bytes().map(|b| b - b'A').collect())
}

/// R3A's `CreateRequest`, built by hand: each field as R3A's flags give it
/// (`w14s1_common::r3a_args`), the tip `root_fixtures::tip_args("testnet")`.
fn p_r3a_request(r3: &crate::fj1_common::Made) -> mr_codec::api::CreateRequest {
    use crate::fj1_common::key;
    use crate::fj2_common::fxkey;
    use crate::root_fixtures::FX3;
    let mut a = mr_codec::api::CreateRequest::default();
    a.addendum_to = Some(r3.value());
    a.no_other_addenda = true;
    a.shapes = Some(w14s1_common::r3a_shapes().into());
    a.word1 = vec![format!("@7={}", crate::fj1_common::word1('I', 7))];
    a.keys.keys = vec![fxkey(&FX3, 'B', 0, 0), key('I', 7, 0)];
    a.role = [
        "alice=creator:B,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
        "ivy=cosigner:I",
    ]
    .map(str::to_owned)
    .to_vec();
    a.root_letters = vec![p_rl(Some(1), "BCDGH"), p_rl(Some(2), "EF")];
    a.grown = vec![mr_codec::chain_text::GrownValue::None];
    a.no_other_cards_on_these_paths = true;
    p_tip(&mut a);
    a
}

/// RNR's `CreateRequest`, built by hand: each field as RNR's flags give it
/// (`fj2_common::rnr_args`), `--root-first-card` left out.
fn p_rnr_request(rn: &crate::fj1_common::Made) -> mr_codec::api::CreateRequest {
    use crate::fj2_common::{fxkey, fxword1};
    use crate::root_fixtures::FX4;
    let mut a = mr_codec::api::CreateRequest::default();
    a.supersedes = Some(rn.value());
    a.no_other_addenda = true;
    a.root = vec!["-".to_owned()];
    a.root_first_card = false;
    a.root_letters = vec![p_rl(None, "BD")];
    a.seat_map = Some("E,F".to_owned());
    a.replace = vec!["@0".to_owned(), "@1".to_owned()];
    a.word1 = vec![
        format!("@0={}", fxword1(&FX4, 'E')),
        format!("@1={}", fxword1(&FX4, 'F')),
    ];
    a.keys.keys = vec![fxkey(&FX4, 'E', 0, 1), fxkey(&FX4, 'F', 1, 1)];
    a.role = vec!["alice=creator:E,F".to_owned(), "bob=heir:F".to_owned()];
    a.no_other_cards_on_these_paths = true;
    p_tip(&mut a);
    a
}

/// The testnet tip of `root_fixtures::tip_args("testnet")` on `a`.
fn p_tip(a: &mut mr_codec::api::CreateRequest) {
    let t = crate::root_fixtures::tip_args("testnet");
    a.height = Some(t[1].parse().expect("a height"));
    a.time = Some(t[3].parse().expect("a time"));
}

/// Runs `mr_codec::api::create` on `req` (testnet, `ScriptedIo::new("")`),
/// on a thread of `mr_codec::par::STACK_BYTES` as `api_parity.rs` runs the
/// library: its exit code and, for a failure, its message.
fn p_library(req: mr_codec::api::CreateRequest) -> (u8, Option<String>) {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || {
            let mut io = mr_codec::api::ScriptedIo::new("");
            let o = mr_codec::api::create(req, mr_codec::api::Network::Testnet, &mut io);
            let msg = o.result.as_ref().err().map(|f| f.message.clone());
            (o.code(), msg)
        })
        .unwrap()
        .join()
        .unwrap()
}

/// Asserts `o` is a step-1 usage refusal: exit 2, stderr exactly "mr: "
/// and `text`, nothing on stdout.
fn p_usage(o: &std::process::Output, text: &str) {
    use crate::fj1_common::{exit, out, stderr_is};
    exit(o, 2);
    stderr_is(o, &[format!("mr: {text}")]);
    assert_eq!(out(o), "", "nothing on stdout");
}

/// Asserts `o` is the parser's refusal: exit 2, stderr holds `text` (after
/// clap's "error: "), nothing on stdout.
fn p_parser(o: &std::process::Output, text: &str) {
    use crate::fj1_common::{err, exit, out};
    exit(o, 2);
    assert_eq!(
        err(o).lines().next(),
        Some(format!("error: {text}").as_str()),
        "stderr:\n{}",
        err(o)
    );
    assert_eq!(out(o), "", "nothing on stdout");
}

#[test]
fn w14s1_flag_root_letters_values() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `B,D`, `1:B,D`, `b,d`, ` B , D ` and `B,B,D`:
    // exit 0, one card (RA's: the values change no seat of it); R3A's
    // command: exit 0; RN's command with `--root-letters B,D`: exit 2,
    // clap's text naming `--addendum-to` and `--supersedes`.
    let rn = rn();
    let ra = ra(&rn);
    for v in ["B,D", "1:B,D", "b,d", " B , D ", "B,B,D"] {
        let m = create_in(&with_root_letters(&ra_args(&rn, &[]), &[v]), "");
        assert_eq!(m.strings, ra.strings, "{v:?} makes RA's card");
    }
    let r3 = r3();
    let o = create_out(&r3a_args(&r3, &[]), "");
    exit(&o, 0);
    let mut a = rn_args();
    a.extend(s(&["--root-letters", "B,D"]));
    let o = run_create(&a, &fx_stdin(FX_1));
    exit(&o, 2);
    holds(
        &err(&o),
        "the following required arguments were not provided:\n  <--addendum-to <mr1>|--supersedes <mr1>>",
    );
    no_root_prompt(&o);
}

#[test]
fn w14s1_root_letters_value_refused() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with each of these values: exit 2, the parser's
    // text with <p> the value's position; nothing on stdout.
    let rn = rn();
    for bad in [
        "A", "B,Q", "0:B", "01:B", "16:B", "1:", ":B", "1 :B", "x:B", "1:B:D",
    ] {
        let a = with_root_letters(&ra_args(&rn, &[]), &[bad]);
        let p = p_pos(p_value_at(&a, "--root-letters", 0));
        let o = create_out(&a, "");
        p_parser(&o, &p_root_letters_parse(p, P_VALUE_REASON));
    }
}

#[test]
fn w14s1_root_letters_none_refused() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `none`, `NONE` and ` none `; R3A's with
    // `1:none` in place of its `1:` value and `2:None` in place of its `2:`
    // value: exit 2, the parser's text with the cut's reason in full.
    let rn = rn();
    for bad in ["none", "NONE", " none "] {
        let a = with_root_letters(&ra_args(&rn, &[]), &[bad]);
        let p = p_pos(p_value_at(&a, "--root-letters", 0));
        p_parser(&create_out(&a, ""), &p_root_letters_parse(p, P_NONE_REASON));
    }
    let r3 = r3();
    for (vals, k) in [(["1:none", "2:E,F"], 0), (["1:B,C,D,G,H", "2:None"], 1)] {
        let a = with_root_letters(&r3a_args(&r3, &[]), &vals);
        let p = p_pos(p_value_at(&a, "--root-letters", k));
        p_parser(&create_out(&a, ""), &p_root_letters_parse(p, P_NONE_REASON));
    }
}

#[test]
fn w14s1_root_letters_bare_and_per_root_refused() {
    use w14s1_common::*;
    // TRACE: R3A's command with `B,C --root-letters B,C`, and with
    // `B,C,D,G,H --root-letters 2:E,F`: exit 2, rule 1's text.
    let r3 = r3();
    for vals in [["B,C", "B,C"], ["B,C,D,G,H", "2:E,F"]] {
        let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), &vals), "");
        p_usage(&o, P_RULE1);
    }
}

#[test]
fn w14s1_root_letters_root_twice_refused() {
    use w14s1_common::*;
    // TRACE: R3A's command with `1:B --root-letters 1:C` and with `1:B
    // --root-letters 1:B`: exit 2, rule 2's text for root 1.
    let r3 = r3();
    for vals in [["1:B", "1:C"], ["1:B", "1:B"]] {
        let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), &vals), "");
        p_usage(&o, &p_rule2(1));
    }
}

#[test]
fn w14s1_root_letters_letter_in_two_roots_refused() {
    use w14s1_common::*;
    // TRACE: R3A's command with `1:B,C,D,G,H --root-letters 2:E,F,G`: rule
    // 3's text, letter G, roots 1 and 2; with `1:B,E --root-letters 2:E
    // --root-letters 3:C,E`: letter E, roots 1 and 2.
    let r3 = r3();
    let o = create_out(
        &with_root_letters(&r3a_args(&r3, &[]), &["1:B,C,D,G,H", "2:E,F,G"]),
        "",
    );
    p_usage(&o, &p_rule3('G', 1, 2));
    let o = create_out(
        &with_root_letters(&r3a_args(&r3, &[]), &["1:B,E", "2:E", "3:C,E"]),
        "",
    );
    p_usage(&o, &p_rule3('E', 1, 2));
}

#[test]
fn w14s1_root_letters_skipped_root_refused() {
    use w14s1_common::*;
    // TRACE: R3A's command with `1:B,C,D,G,H --root-letters 3:E,F`: rule 4,
    // root 2, 1 … 3; with `2:E,F` alone: root 1, 1 … 2.
    let r3 = r3();
    let o = create_out(
        &with_root_letters(&r3a_args(&r3, &[]), &["1:B,C,D,G,H", "3:E,F"]),
        "",
    );
    p_usage(&o, &p_rule4(2, 3));
    let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), &["2:E,F"]), "");
    p_usage(&o, &p_rule4(1, 2));
}

#[test]
fn w14s1_root_letters_n_fifteen_taken() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // Added (section P, common rule 7: <n>'s range 1 … 15, its top): RA's
    // command with `15:B,D` alone: the parser takes it, and rule 4 refuses
    // it, "root 1 has no value: give one value per root, 1 … 15".
    let rn = rn();
    let o = create_out(&with_root_letters(&ra_args(&rn, &[]), &["15:B,D"]), "");
    p_usage(&o, &p_rule4(1, 15));
}

#[test]
fn w14s1_root_letters_refusal_order() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: the values are checked together, in rule order, the first that
    // applies refusing; T25 comes before them (§5e step 1); and the same
    // through the library (`rootrun::step1`).
    let r3 = r3();
    for (vals, want) in [
        (&["B", "1:C", "1:D"][..], P_RULE1.to_owned()),
        (&["1:B", "1:C", "3:B"][..], p_rule2(1)),
        (&["1:B,C", "2:C", "4:E"][..], p_rule3('C', 1, 2)),
    ] {
        let o = create_out(&with_root_letters(&r3a_args(&r3, &[]), vals), "");
        p_usage(&o, &want);
    }
    let rn = rn();
    let a = crate::fj1_common::drop_flag(rnr_args(&rn, &[]), "--root-first-card", 0);
    let o = create_out(&with_root_letters(&a, &["B", "1:C"]), &fx_stdin(FX_4));
    p_usage(&o, P_AT23);
    // The library: R3A's request with two bare values; RNR's without
    // `root_first_card`, with the same two.
    let mut req = p_r3a_request(&r3);
    req.root_letters = vec![p_rl(None, "BCDGH"), p_rl(None, "EF")];
    assert_eq!(p_library(req), (2, Some(P_RULE1.to_owned())));
    let mut req = p_rnr_request(&rn);
    req.root_letters = vec![p_rl(None, "BCDGH"), p_rl(None, "EF")];
    assert_eq!(p_library(req), (2, Some(P_AT23.to_owned())));
}

#[test]
fn w14s1_root_letters_union() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: R3A's command with its two values and with the bare union
    // `B,C,D,E,F,G,H`: the same card strings, and each prints AT28 (G31's
    // and AT28's texts aside); R3A's command with its `2:` value replaced by
    // `2:E,F,J`, its `1:` value kept: exit 1, AT87c for J (the union holds
    // J, which no seat of R3 has).
    let r3 = r3();
    let two = r3a(&r3);
    let union = create_in(
        &with_root_letters(&r3a_args(&r3, &[]), &["B,C,D,E,F,G,H"]),
        "",
    );
    assert_eq!(union.strings, two.strings, "the union makes R3A's card");
    for m in [&two, &union] {
        assert_eq!(
            m.lines()
                .iter()
                .filter(|l| l.starts_with(AT28_HEAD))
                .count(),
            1,
            "AT28 once in:\n{}",
            m.stdout
        );
    }
    let o = create_out(
        &with_root_letters(&r3a_args(&r3, &[]), &["1:B,C,D,G,H", "2:E,F,J"]),
        "",
    );
    exit(&o, 1);
    stderr_is(&o, &[p_at87c('J', "B, C, D, E, F, G and H")]);
}

#[test]
fn w14s1_at87c_text() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `--root-letters B,D,J`: exit 1, AT87c for J
    // exactly. Its advice followed (FOLLOWUPS `w14s1-runs-owed` (12)): RA's
    // command with the `--root-letters` values of RN's later-card line, as
    // printed, in place of `B,D,J`: exit 0.
    let rn = rn();
    let o = create_out(&with_root_letters(&ra_args(&rn, &[]), &["B,D,J"]), "");
    exit(&o, 1);
    stderr_is(&o, &[p_at87c('J', "B and D")]);
    lacks(&out(&o), "card digest:");
    let vals = p_later_card_values(&rn);
    let refs: Vec<&str> = vals.iter().map(String::as_str).collect();
    let o = create_out(&with_root_letters(&ra_args(&rn, &[]), &refs), "");
    exit(&o, 0);
}

#[test]
fn w14s1_flag_root_letters_help() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // TRACE: `create --help` and `-h`: `--root-letters <[N:]L,…>` with
    // §5e's help in full, once.
    for flag in ["--help", "-h"] {
        let o = run(&s(&["create", flag]));
        exit(&o, 0);
        assert_eq!(
            squeeze(&out(&o)).matches(P_ROOT_LETTERS_HELP).count(),
            1,
            "create {flag}:\n{}",
            out(&o)
        );
    }
}

#[test]
fn w14s1_root_letters_needed_text() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RNR's command without `--root-letters`: exit 2, the text
    // exactly, nothing read from stdin. Its advice followed (FOLLOWUPS
    // `w14s1-runs-owed` (13)): RNR's command with the `--root-letters`
    // values of RN's later-card line, as printed, added: exit 0.
    let rn = rn();
    let bare = without_root_letters(&rnr_args(&rn, &[]));
    let o = create_out(&bare, &fx_stdin(FX_4));
    p_usage(&o, P_NEEDED);
    no_root_prompt(&o);
    let mut a = bare.clone();
    for v in p_later_card_values(&rn) {
        a.extend(["--root-letters".to_owned(), v]);
    }
    let o = create_out(&a, &fx_stdin(FX_4));
    exit(&o, 0);
}

#[test]
fn w14s1_flag_grown_none_create() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `--grown none`, `--grown NONE` and `--grown
    // " none "`: exit 0, stdout equal to RA's without it; RN's command with
    // `--grown none`: exit 2, clap's text naming `--addendum-to` and
    // `--supersedes`; `create --help`, both forms: `--grown <none>` with
    // §5e's help.
    let rn = rn();
    let ra = ra(&rn);
    for v in ["none", "NONE", " none "] {
        let m = create_in(&ra_args(&rn, &["--grown", v]), "");
        assert_eq!(m.stdout, ra.stdout, "--grown {v:?} changes nothing");
    }
    let mut a = rn_args();
    a.extend(s(&["--grown", "none"]));
    let o = run_create(&a, &fx_stdin(FX_1));
    exit(&o, 2);
    holds(
        &err(&o),
        "the following required arguments were not provided:\n  <--addendum-to <mr1>|--supersedes <mr1>>",
    );
    no_root_prompt(&o);
    for flag in ["--help", "-h"] {
        let o = run(&s(&["create", flag]));
        exit(&o, 0);
        assert_eq!(
            squeeze(&out(&o)).matches(P_GROWN_HELP).count(),
            1,
            "create {flag}:\n{}",
            out(&o)
        );
    }
}

#[test]
fn w14s1_grown_value_refused() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `--grown K=D`, `--grown x` and `--grown ""`:
    // exit 2, the parser's text with <p> the value's position.
    let rn = rn();
    for bad in ["K=D", "x", ""] {
        let a = ra_args(&rn, &["--grown", bad]);
        let p = p_pos(p_value_at(&a, "--grown", 0));
        p_parser(&create_out(&a, ""), &p_grown_parse(p));
    }
}

#[test]
fn w14s1_grown_twice_refused() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // TRACE: RA's command with `--grown none --grown none`: exit 2, the
    // repeat's text; with `--root-letters 1:B --root-letters 1:B` as well:
    // rule 2's (the `--root-letters` refusals come first); the library: R3A's
    // request with two `GrownValue::None`: the repeat's text; with two bare
    // values as well: rule 1's; RNR's, `root_first_card` false, with two
    // `GrownValue::None`: T25 (AT23).
    let rn = rn();
    let twice = ra_args(&rn, &["--grown", "none", "--grown", "none"]);
    p_usage(&create_out(&twice, ""), P_GROWN_TWICE);
    let o = create_out(&with_root_letters(&twice, &["1:B", "1:B"]), "");
    p_usage(&o, &p_rule2(1));
    let none2 = || {
        vec![
            mr_codec::chain_text::GrownValue::None,
            mr_codec::chain_text::GrownValue::None,
        ]
    };
    let r3 = r3();
    let mut req = p_r3a_request(&r3);
    req.grown = none2();
    assert_eq!(p_library(req), (2, Some(P_GROWN_TWICE.to_owned())));
    let mut req = p_r3a_request(&r3);
    req.grown = none2();
    req.root_letters = vec![p_rl(None, "BCDGH"), p_rl(None, "EF")];
    assert_eq!(p_library(req), (2, Some(P_RULE1.to_owned())));
    let mut req = p_rnr_request(&rn);
    req.grown = none2();
    assert_eq!(p_library(req), (2, Some(P_AT23.to_owned())));
}

#[test]
fn w14s1_grown_twice_after_root_letters_needed() {
    use crate::fj2_common::*;
    use w14s1_common::*;
    // Added (section P, common rule 7: a stated order): RNR's command
    // without `--root-letters` and with `--grown none --grown none`: exit 2,
    // the required-`--root-letters` text, not the repeat's ("after the
    // `--root-letters` refusals above", spec §5e *`--grown none`*).
    let rn = rn();
    let a = without_root_letters(&rnr_args(&rn, &["--grown", "none", "--grown", "none"]));
    p_usage(&create_out(&a, &fx_stdin(FX_4)), P_NEEDED);
}

// ---- section K ----

/// Section K: the later-card line (spec §5e *The later-card line on every
/// card*) with `roots` roots and \<root values\> `values`, the procedure
/// pointer printed as §5c prints it. Literal of the spec.
pub(crate) fn k_later_card_line(roots: usize, values: &str) -> String {
    let word = if roots == 1 { "root" } else { "roots" };
    format!(
        "later cards are addenda or successors, with ordinary seeds; root-made seeds stay ordinary seeds given by their words (`mr child` on the offline computer prints them from the root plate: see \"Restoring from the root plate\" in `mr --help`) or their keys; this set has {roots} {word}: give `create` on every later card of this set these flags, as printed: `{values} --grown none`, and `mr lost-or-stolen` on this set the same flags"
    )
}

/// Section K: the head every later-card line opens with.
pub(crate) const K_LATER_CARD_HEAD: &str = "later cards are addenda or successors";

/// Section K: G31 given `--root-letters` (spec §5e *Printed back on every
/// later card*), \<flags\> `flags`, \<N\> `roots`. Literal of the spec.
pub(crate) fn k_g31(flags: &str, roots: usize) -> String {
    let word = if roots == 1 { "root" } else { "roots" };
    format!(
        "root values given: `{flags}`; this set has {roots} {word}. If the line \"later cards …\" in the kit notes of this set's newest card gives a root value that is not here, or other letters, stop and run `create` again with its values as printed: a value left out is lost from this card's notes and from every later kit's"
    )
}

/// Section K: G31 without `--root-letters` (spec §5e *Printed back on
/// every later card*). Literal of the spec.
pub(crate) const K_G31_NONE: &str = "root values given: none: this run reads this set as made without a root. If the kit notes of this set's newest card have a line \"later cards …\", stop and run `create` again with its flags as printed: a value left out is lost from this card's notes and from every later kit's";

/// Section K: AT26b (spec §5e *Printed back*), \<values\> `values` (with
/// its `--root-letters`), \<seats\> `seats`. Literal of the spec.
pub(crate) fn k_at26b(values: &str, seats: &str) -> String {
    format!(
        "`{values}`: root-made seats {seats}; every other seat is an ordinary seed to this run. If the line \"later cards …\" in the kit notes of this set's newest card names a letter that is not in its root's value here, or a root that has no value here, stop and run `create` again with its `--root-letters` values as printed: a letter left out keeps that seat's old-root seed on this card"
    )
}

/// Section K: one root command of AT28 or of the successor's rehearsal line
/// (spec §5e), root `n`, \<root n's letters\> `letters`, then `tail` (AT28:
/// the new card's strings and \<chain cards\>; the rehearsal line:
/// `MR1_CARD`), on testnet.
pub(crate) fn k_root_command(n: usize, letters: &str, tail: &str) -> String {
    format!(
        "with root {n}'s plate, `mr child --check --network testnet --letters {letters} {tail}`"
    )
}

/// Section K: AT28's tail: `new`'s strings bare, then `--card <value>` for
/// each of `chain` as §5d prints a flag's value.
pub(crate) fn k_at28_tail(
    new: &crate::fj1_common::Made,
    chain: &[&crate::fj1_common::Made],
) -> String {
    let mut t = new.strings.join(" ");
    for c in chain {
        t.push_str(" --card ");
        t.push_str(&crate::fj2_common::printed_value(c));
    }
    t
}

/// Section K: AT28 (spec §5e *The move check T21 on a later card*), its
/// \<root commands\> `cmds` ([`k_root_command`]s). Literal of the spec.
pub(crate) fn k_at28(cmds: &[String]) -> String {
    format!(
        "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: {}; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        cmds.join("; ")
    )
}

/// Section K: the successor's root rehearsal line (spec §5e), its \<root
/// commands\> `cmds`, the pointer and the wipe line as §5c prints them.
/// Literal of the spec.
pub(crate) fn k_rehearsal(cmds: &[String]) -> String {
    format!(
        "rehearse yearly, on the offline computer, each root plate named here in turn, its ms1 string at the prompt and that root's passphrase from memory (none if it has none): {}; each run must exit 0 (it prints no words). If a run fails, or you cannot recall a passphrase: keep every signer, wipe none of them and deposit nothing more to this card's shapes; see \"Rehearsing the root\" in `mr --help`. Then wipe the offline computer: wipe the offline computer: if its shell was not started with history off, close every shell first and only then delete its history file (bash writes the session back on exit); then delete every file this sitting wrote; a live system with no persistent storage is wiped by shutting it down",
        cmds.join("; ")
    )
}

/// Section K: the head every successor rehearsal line opens with.
pub(crate) const K_REHEARSAL_HEAD: &str =
    "rehearse yearly, on the offline computer, each root plate named here in turn";

/// Section K: the one note of kit `kit` of `m` that begins `head`.
pub(crate) fn k_note(m: &crate::fj1_common::Made, kit: &str, head: &str) -> String {
    let n: Vec<String> = m
        .notes(kit)
        .into_iter()
        .filter(|l| l.starts_with(head))
        .collect();
    assert_eq!(
        n.len(),
        1,
        "kit {kit}: one note beginning {head:?}:\n{}",
        m.stdout
    );
    n[0].clone()
}

/// Section K: kit `kit` of `m` has no note beginning `head`.
pub(crate) fn k_no_note(m: &crate::fj1_common::Made, kit: &str, head: &str) {
    assert!(
        !m.notes(kit).iter().any(|l| l.starts_with(head)),
        "kit {kit}: no note beginning {head:?}:\n{}",
        m.stdout
    );
}

/// Section K (run what you print): the flags a later-card line prints, the
/// backticked span that begins `--root-letters`, split into arguments.
pub(crate) fn k_flags(line: &str) -> Vec<String> {
    let spans: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("--root-letters"))
        .collect();
    assert_eq!(spans.len(), 1, "one flags span in:\n{line}");
    crate::fj1_common::shell_words(spans[0])
}

/// Section K (run what you print): each `mr child …` command of a printed
/// line (AT28 or a rehearsal line), in order, split, `mr` left out.
pub(crate) fn k_child_commands(line: &str) -> Vec<Vec<String>> {
    line.split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr child "))
        .map(|x| {
            let mut w = crate::fj1_common::shell_words(x);
            assert_eq!(w.remove(0), "mr", "{line}");
            w
        })
        .collect()
}

/// Section K (run what you print): the later-card line's `mr lost-or-stolen`
/// on `card` (its strings bare), `items`, then the line's flags, the
/// network and the tip, split, `mr` left out.
pub(crate) fn k_line_los_command(
    line: &str,
    card: &crate::fj1_common::Made,
    items: &[&str],
) -> Vec<String> {
    let spans: Vec<&str> = line
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|x| x.starts_with("mr lost-or-stolen"))
        .collect();
    assert_eq!(spans.len(), 1, "one `mr lost-or-stolen` in:\n{line}");
    let mut w = crate::fj1_common::shell_words(spans[0]);
    assert_eq!(w.remove(0), "mr", "{line}");
    w.extend(card.strings.iter().cloned());
    w.extend(items.iter().map(|x| (*x).to_owned()));
    w.extend(k_flags(line));
    w.extend(["--network".to_owned(), "testnet".to_owned()]);
    w.extend(crate::root_fixtures::tip_args("testnet"));
    w
}

/// Section K: `args` without `--grown` and its value (a fixture that gives
/// `--grown none`, before the later-card line's flags are added).
pub(crate) fn k_without_grown(args: &[String]) -> Vec<String> {
    match args.iter().position(|x| x == "--grown") {
        Some(_) => crate::fj1_common::drop_flag(args.to_vec(), "--grown", 1),
        None => args.to_vec(),
    }
}

/// Section K: `args` with its `--root-letters` (and `--grown`) values
/// replaced by `flags`, the flags of a later-card line.
pub(crate) fn k_with_flags(args: &[String], flags: &[String]) -> Vec<String> {
    let mut a = w14s1_common::without_root_letters(&k_without_grown(args));
    a.extend(flags.iter().cloned());
    a
}

/// Section K: an addendum of RN given RA with `--card` (a second addendum
/// of RN's chain), adding co-signer Jo at @3 with the ordinary seed J,
/// `flags` its root flags (row `w14s1_later_card_line_later_card`).
pub(crate) fn k_ra_addendum_args(
    rn: &crate::fj1_common::Made,
    ra: &crate::fj1_common::Made,
    flags: &[String],
) -> Vec<String> {
    use crate::fj1_common::{key, roles, s, shapes, word1};
    use crate::fj2_common::fxkey;
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &rn.value(),
        "--card",
        &ra.value(),
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@3))"]),
        "--word1",
        &format!("@3={}", word1('J', 3)),
        "--keys",
    ]);
    a.extend([fxkey(&crate::root_fixtures::FX1, 'B', 0, 0), key('J', 3, 0)]);
    a.extend(roles(&[
        "alice=creator:B,D",
        "bob=heir:D",
        "gina=cosigner:G",
        "jo=cosigner:J",
    ]));
    a.extend(flags.iter().cloned());
    a.push("--no-other-cards-on-these-paths".to_owned());
    a
}

/// Section K: an addendum of R3 given R3A with `--card`, adding co-signer
/// Jo at @8 with the ordinary seed J, `flags` its root flags (row
/// `w14s1_later_card_line_later_card`).
pub(crate) fn k_r3a_addendum_args(
    r3: &crate::fj1_common::Made,
    r3a: &crate::fj1_common::Made,
    flags: &[String],
) -> Vec<String> {
    use crate::fj1_common::{key, roles, s, shapes, word1};
    use crate::fj2_common::fxkey;
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &r3.value(),
        "--card",
        &r3a.value(),
        "--shapes",
        &shapes(&["wsh(multi(2,@0,@8))"]),
        "--word1",
        &format!("@8={}", word1('J', 8)),
        "--keys",
    ]);
    a.extend([fxkey(&crate::root_fixtures::FX3, 'B', 0, 0), key('J', 8, 0)]);
    a.extend(roles(&[
        "alice=creator:B,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
        "ivy=cosigner:I",
        "jo=cosigner:J",
    ]));
    a.extend(flags.iter().cloned());
    a.push("--no-other-cards-on-these-paths".to_owned());
    a
}

#[test]
fn w14s1_at26b_values() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use mr_codec::chain_text::{RootLetters, at26b};
    use std::collections::{BTreeMap, BTreeSet};
    let rn = rn();
    // RNR (bare `B,D`): AT26b, its two root-made seats.
    let rnr = rnr(&rn);
    has_line(&rnr.stdout, &k_at26b("--root-letters B,D", "@0 and @1"));
    // An addendum (RA) and a successor without `--root -` (RS): no AT26b.
    for (name, m) in [("RA", ra(&rn)), ("RS", rs(&rn))] {
        assert!(
            !m.lines().iter().any(|l| l.contains("`: root-made seats ")),
            "{name}: no AT26b:\n{}",
            m.stdout
        );
    }
    // RNR with `1:B,D`: the same, printed with its `1:`.
    let a = w14s1_common::with_root_letters(&rnr_args(&rn, &[]), &["1:B,D"]);
    let m = create_in(&a, &fx_stdin(FX_4));
    has_line(&m.stdout, &k_at26b("--root-letters 1:B,D", "@0 and @1"));
    // The codec, two values (letters 1 … 15 are B … P): joined by
    // " --root-letters "; <seats> "none" when empty.
    let v = RootLetters::PerRoot(BTreeMap::from([
        (1, BTreeSet::from([1u8, 3])),
        (2, BTreeSet::from([4u8])),
    ]));
    assert_eq!(
        at26b(&v, &[0, 2]),
        k_at26b("--root-letters 1:B,D --root-letters 2:E", "@0 and @2")
    );
    assert_eq!(
        at26b(&v, &[]),
        k_at26b("--root-letters 1:B,D --root-letters 2:E", "none")
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (14)): RNR's command
    // with its value from RN's later-card line, taken from the line: exit 0,
    // AT26b with that value, RNR's card.
    let flags = k_flags(&k_note(&rn, "alice", K_LATER_CARD_HEAD));
    assert_eq!(flags, s(&["--root-letters", "B,D", "--grown", "none"]));
    let a = k_with_flags(&rnr_args(&rn, &[]), &flags);
    let o = run_create(&a, &fx_stdin(FX_4));
    exit(&o, 0);
    let m = made_from(&a, &o);
    has_line(&m.stdout, &k_at26b("--root-letters B,D", "@0 and @1"));
    assert_eq!(m.strings, rnr.strings, "RNR's card");
}

#[test]
fn w14s1_g31_printed_back() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let rn = rn();
    // RA (an addendum, bare list): one root.
    let ra = ra(&rn);
    has_line(&ra.stdout, &k_g31("--root-letters B,D", 1));
    // RS (a successor without `--root -`): the same.
    has_line(&rs(&rn).stdout, &k_g31("--root-letters B,D", 1));
    // R3A: two values, two roots.
    let r3 = w14s1_common::r3();
    let r3a = w14s1_common::r3a(&r3);
    has_line(
        &r3a.stdout,
        &k_g31("--root-letters 1:B,C,D,G,H --root-letters 2:E,F", 2),
    );
    // R3A with the bare union: one root (the catch for a dropped root).
    let bare =
        w14s1_common::with_root_letters(&w14s1_common::r3a_args(&r3, &[]), &["B,C,D,E,F,G,H"]);
    let m = create_in(&bare, "");
    has_line(&m.stdout, &k_g31("--root-letters B,C,D,E,F,G,H", 1));
    // A (an addendum, no root) and J1's S (a successor, no root): the
    // "none" form.
    let n = n();
    has_line(&a(&n).stdout, K_G31_NONE);
    has_line(&s_(&n).stdout, K_G31_NONE);
    // RNR: right after AT26b.
    let rnr = rnr(&rn);
    assert_eq!(
        line_after(&rnr.stdout, &k_at26b("--root-letters B,D", "@0 and @1")),
        k_g31("--root-letters B,D", 1)
    );
    // A first card prints no G31.
    assert!(
        !rn.lines()
            .iter()
            .any(|l| l.starts_with("root values given: ")),
        "RN: no G31:\n{}",
        rn.stdout
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (15)): RA's and R3A's
    // commands with the flags of RN's and R3's later-card lines: exit 0,
    // their cards, G31 echoing those values.
    for (first, args, card, g31) in [
        (&rn, ra_args(&rn, &[]), &ra, k_g31("--root-letters B,D", 1)),
        (
            &r3,
            w14s1_common::r3a_args(&r3, &[]),
            &r3a,
            k_g31("--root-letters 1:B,C,D,G,H --root-letters 2:E,F", 2),
        ),
    ] {
        let flags = k_flags(&k_note(first, "alice", K_LATER_CARD_HEAD));
        let a = k_with_flags(&args, &flags);
        let o = run_create(&a, "");
        exit(&o, 0);
        let m = made_from(&a, &o);
        has_line(&m.stdout, &g31);
        assert_eq!(m.strings, card.strings);
    }
}

#[test]
fn w14s1_later_card_line_root_run() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // RN, R3 and RNR: the creator's kit notes, the line then AT31.
    let rn = rn();
    let r3 = w14s1_common::r3();
    let rnr = rnr(&rn);
    for (name, m, line) in [
        ("RN", &rn, k_later_card_line(1, "--root-letters B,D")),
        (
            "R3",
            &r3,
            k_later_card_line(2, "--root-letters 1:B,C,D,G,H --root-letters 2:E,F"),
        ),
        ("RNR", &rnr, k_later_card_line(1, "--root-letters E,F")),
    ] {
        assert_eq!(k_note(m, "alice", K_LATER_CARD_HEAD), line, "{name}");
        assert_eq!(
            line_after(&m.notes("alice").join("\n"), &line),
            AT31_TEXT,
            "{name}: AT31 right after it"
        );
    }
    // Only the creator's kit.
    k_no_note(&rn, "bob", K_LATER_CARD_HEAD);
    k_no_note(&r3, "bob", K_LATER_CARD_HEAD);
    k_no_note(&r3, "carol", K_LATER_CARD_HEAD);
    // Run what you print: R3's flags as R3A's `--root-letters` and
    // `--grown` flags: exit 0, R3A's card.
    let flags = k_flags(&k_note(&r3, "alice", K_LATER_CARD_HEAD));
    let a = k_with_flags(&w14s1_common::r3a_args(&r3, &[]), &flags);
    let o = run_create(&a, "");
    exit(&o, 0);
    assert_eq!(
        made_from(&a, &o).strings,
        w14s1_common::r3a(&r3).strings,
        "R3A's card"
    );
    // RN's flags added to `fj3_refuse_at34`'s run (`mr lost-or-stolen <RN>
    // root --held @0` and the tip), the line's own `mr lost-or-stolen`:
    // exit 0.
    let printed = k_note(&rn, "alice", K_LATER_CARD_HEAD);
    let cmd = k_line_los_command(&printed, &rn, &["root", "--held", "@0"]);
    exit(&crate::fj1_common::run(&cmd), 0);
}

#[test]
fn w14s1_later_card_line_later_card() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    const AT72_HEAD: &str = "Yearly: run `mr export` with every card of this set";
    let rn = rn();
    // RA: the line in the creator's kit notes, right after the block table
    // (its last row, letter P) and before AT72 and AT73.
    let ra = ra(&rn);
    let line = k_later_card_line(1, "--root-letters B,D");
    let notes = ra.notes("alice");
    let at = notes
        .iter()
        .position(|l| *l == line)
        .unwrap_or_else(|| panic!("RA: the later-card line:\n{}", ra.stdout));
    assert!(
        notes[at - 1].starts_with("P: "),
        "RA: after the block table"
    );
    let at72 = notes
        .iter()
        .position(|l| l.starts_with(AT72_HEAD))
        .expect("AT72");
    let at73 = notes
        .iter()
        .position(|l| l.starts_with("alice's journal is kept"))
        .expect("AT73");
    assert!(at < at72 && at72 < at73, "RA: before AT72 and AT73");
    assert_eq!(k_note(&ra, "alice", K_LATER_CARD_HEAD), line);
    // RS: right before the successor's root rehearsal line.
    let rs = rs(&rn);
    let notes = rs.notes("alice");
    assert_eq!(k_note(&rs, "alice", K_LATER_CARD_HEAD), line);
    let at = notes.iter().position(|l| *l == line).expect("RS's line");
    assert!(
        notes[at + 1].starts_with(K_REHEARSAL_HEAD),
        "RS: the rehearsal line next:\n{}",
        rs.stdout
    );
    // R3A: two roots.
    let r3 = w14s1_common::r3();
    let r3a = w14s1_common::r3a(&r3);
    assert_eq!(
        k_note(&r3a, "alice", K_LATER_CARD_HEAD),
        k_later_card_line(2, "--root-letters 1:B,C,D,G,H --root-letters 2:E,F")
    );
    // A (no `--root-letters`): no line in any kit; the co-signers' and the
    // heirs' kits: none.
    let n = n();
    let a1 = a(&n);
    for kit in ["alice", "bob", "carol", "dan"] {
        k_no_note(&a1, kit, K_LATER_CARD_HEAD);
    }
    k_no_note(&ra, "gina", K_LATER_CARD_HEAD);
    k_no_note(&ra, "bob", K_LATER_CARD_HEAD);
    k_no_note(&r3a, "ivy", K_LATER_CARD_HEAD);
    k_no_note(&r3a, "bob", K_LATER_CARD_HEAD);
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (17)): RS's line on
    // an addendum of RS with `--card <RN>` (RSA's command with those
    // flags); RA's and R3A's lines on an addendum of each: exit 0, G31
    // echoing the line's values.
    let flags = k_flags(&k_note(&rs, "alice", K_LATER_CARD_HEAD));
    let a = k_with_flags(&rsa_args(&rs, &rn, &[]), &flags);
    let o = run_create(&a, "");
    exit(&o, 0);
    has_line(&out(&o), &k_g31("--root-letters B,D", 1));
    assert_eq!(
        made_from(&a, &o).strings,
        rsa(&rs, &rn).strings,
        "RSA's card"
    );
    let flags = k_flags(&k_note(&ra, "alice", K_LATER_CARD_HEAD));
    let o = run_create(&k_ra_addendum_args(&rn, &ra, &flags), "");
    exit(&o, 0);
    has_line(&out(&o), &k_g31("--root-letters B,D", 1));
    let flags = k_flags(&k_note(&r3a, "alice", K_LATER_CARD_HEAD));
    let o = run_create(&k_r3a_addendum_args(&r3, &r3a, &flags), "");
    exit(&o, 0);
    has_line(
        &out(&o),
        &k_g31("--root-letters 1:B,C,D,G,H --root-letters 2:E,F", 2),
    );
}

#[test]
fn w14s1_at28_per_root() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // R3A: one command per root, right before "1. Engrave this addendum".
    let r3 = w14s1_common::r3();
    let r3a = w14s1_common::r3a(&r3);
    let tail = k_at28_tail(&r3a, &[&r3]);
    let at28 = line_before(&r3a, ENGRAVE_ADDENDUM);
    assert_eq!(
        at28,
        k_at28(&[
            k_root_command(1, "B,C,D,G,H", &tail),
            k_root_command(2, "E,F", &tail),
        ])
    );
    // Run what you print: each command with its plate: exit 0.
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 2);
    for (cmd, root) in cmds.iter().zip([FX_3, FX_4]) {
        let o = mr_with(cmd, &fx_stdin(root));
        exit(&o, 0);
    }
    // RA: root 1 alone, `--letters B,D`.
    let rn = rn();
    let ra = ra(&rn);
    let at28 = line_before(&ra, ENGRAVE_ADDENDUM);
    assert_eq!(
        at28,
        k_at28(&[k_root_command(1, "B,D", &k_at28_tail(&ra, &[&rn]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    exit(&mr_with(&cmds[0], &fx_stdin(FX_1)), 0);
}

#[test]
fn w14s1_at28_root_off_card_not_named() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let r3 = w14s1_common::r3();
    // R3S (root 2's E and F replaced): root 1 alone.
    let r3s = w14s1_common::r3s(&r3);
    let at28 = line_before(&r3s, ENGRAVE_SUCCESSOR);
    assert_eq!(
        at28,
        k_at28(&[k_root_command(1, "B,C,D,G,H", &k_at28_tail(&r3s, &[&r3]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    exit(&mr_with(&cmds[0], &fx_stdin(FX_3)), 0);
    // R3A with the bare union: one command, root 1, every letter; with FX3
    // it exits 2 (the documented limit, which G31's "this set has 1 root"
    // catches).
    let bare =
        w14s1_common::with_root_letters(&w14s1_common::r3a_args(&r3, &[]), &["B,C,D,E,F,G,H"]);
    let m = create_in(&bare, "");
    let at28 = line_before(&m, ENGRAVE_ADDENDUM);
    assert_eq!(
        at28,
        k_at28(&[k_root_command(1, "B,C,D,E,F,G,H", &k_at28_tail(&m, &[&r3]))])
    );
    let cmds = k_child_commands(&at28);
    assert_eq!(cmds.len(), 1);
    let o = mr_with(&cmds[0], &fx_stdin(FX_3));
    exit(&o, 2);
    holds(&err(&o), "this root's mask does not list E");
}

#[test]
fn w14s1_successor_rehearsal_line_per_root() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // R3S: root 1 alone; no "replaced on this card" clause; the creator's
    // notes end with it, then AT72 and AT73.
    let r3 = w14s1_common::r3();
    let r3s = w14s1_common::r3s(&r3);
    let rn = rn();
    let rs = rs(&rn);
    for (name, m, letters, root) in [("R3S", &r3s, "B,C,D,G,H", FX_3), ("RS", &rs, "B", FX_1)] {
        let notes = m.notes("alice");
        let line = notes[notes.len() - 3].clone();
        assert_eq!(
            line,
            k_rehearsal(&[k_root_command(1, letters, "MR1_CARD")]),
            "{name}"
        );
        assert!(!line.contains("replaced on this card"), "{name}");
        assert!(notes[notes.len() - 2].starts_with("Yearly: run `mr export`"));
        // Run what you print, MR1_CARD the successor's strings: exit 0.
        let cmds = k_child_commands(&line);
        assert_eq!(cmds.len(), 1, "{name}");
        let cmd = fill(&cmds[0], &[("MR1_CARD", m.strings.clone())]);
        exit(&mr_with(&cmd, &fx_stdin(root)), 0);
    }
    // Only the creator's kit.
    k_no_note(&r3s, "bob", K_REHEARSAL_HEAD);
    k_no_note(&rs, "bob", K_REHEARSAL_HEAD);
}

#[test]
fn w14s1_at21_per_value() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    // R3A's command with `--root -`: AT21, exit 1; option (1)'s command
    // carries one `--root-letters` per value.
    let r3 = w14s1_common::r3();
    let o = run_create(&w14s1_common::r3a_args(&r3, &["--root", "-"]), "");
    exit(&o, 1);
    let words = printed_create(&o, "addendum-to");
    let mut want = s(&["create", "--addendum-to"]);
    want.push(r3.value());
    want.extend(s(&[
        "--no-other-addenda",
        "--network",
        "testnet",
        "--root-letters",
        "1:B,C,D,G,H",
        "--root-letters",
        "2:E,F",
        "…",
    ]));
    assert_eq!(words, want, "option (1)'s command");
    // Run what you print: option (1)'s command, its "…" filled as
    // `fj2_at21_option1_runs` fills it (R3A's `--shapes`, `--keys`,
    // `--word1`, roles and `--grown none`, the tip,
    // `--no-other-cards-on-these-paths`): exit 0, R3A's card.
    let mut rest = s(&["--shapes", &w14s1_common::r3a_shapes(), "--keys"]);
    rest.extend([fxkey(FX_3, 'B', 0, 0), key('I', 7, 0)]);
    rest.extend(s(&["--word1", &format!("@7={}", word1('I', 7))]));
    rest.extend(s(&["--grown", "none"]));
    rest.extend(dots(&[
        "alice=creator:B,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
        "ivy=cosigner:I",
    ]));
    let run = fill_printed(&words, &[], &rest);
    let o = run_words(&run, "");
    exit(&o, 0);
    assert_eq!(made_from(&run, &o).strings, w14s1_common::r3a(&r3).strings);
    // RA's command with `--root -` and without `--root-letters`: option (2)
    // points at the later-card line's values, and nothing follows it.
    let rn = rn();
    let a = drop_flag(ra_args(&rn, &["--root", "-"]), "--root-letters", 1);
    let o = run_create(&a, "");
    exit(&o, 1);
    let e = err(&o);
    let line = e
        .lines()
        .find(|l| l.starts_with("mr: a root makes seeds"))
        .expect("AT21");
    assert!(
        line.ends_with("(2) a new root for the whole set: a room successor (a full move) that replaces every seat root 1 made with a new root's children, gives every other seat a new round, and sweeps every shape: run this command again with the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, and it prints that successor's command"),
        "{line}"
    );
}

#[test]
fn w14s1_page_adding_a_person_step_3() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let page = procedure_page("adding-a-person-addendum");
    holds(
        &squeezed(&page),
        "3. Run `mr create --addendum-to` with every other card of this set as `--card`, and `--no-other-addenda` when none of them is an addendum of the live card, `--no-other-retired-cards` when the live card replaced an earlier card, the new person in a role and, if a root made any seed of this set, the flags of the line \"later cards …\" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`): `create` then prints each root's move check, which runs before the card is engraved.",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (28)): the page's stem
    // `mr create --addendum-to` with RA's other flags and the flags of RN's
    // later-card line: exit 0, RA's card, AT28 printed.
    let mut run = shell_words(&backticked_command(&page, "mr create --addendum-to"));
    assert_eq!(run.remove(0), "mr");
    let rn = rn();
    let flags = k_flags(&k_note(&rn, "alice", K_LATER_CARD_HEAD));
    let rest = drop_flag(
        w14s1_common::without_root_letters(&ra_args(&rn, &[])),
        "--addendum-to",
        1,
    );
    run.push(rn.value());
    run.extend(rest);
    run.extend(flags);
    run.extend(crate::root_fixtures::tip_args("testnet"));
    let o = run_words(&run, "");
    exit(&o, 0);
    let m = made_from(&run, &o);
    assert_eq!(m.strings, ra(&rn).strings, "RA's card");
    assert!(
        m.lines().iter().any(|l| l.starts_with(AT28_HEAD)),
        "the move check:\n{}",
        m.stdout
    );
}

#[test]
fn w14s1_page_replacing_a_seat_flags() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let page = procedure_page("replacing-a-seat");
    holds(
        &squeezed(&page),
        "If a root made any seed of this set, give the flags of the line \"later cards …\" in the kit notes of this set's newest card, as printed (`--root-letters …` and `--grown none`): `create` then prints each root's move check, which runs before the card is engraved.",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (29)): RS's command
    // with the flags of RN's later-card line, after the page's stem `mr
    // create --supersedes`: exit 0, RS's card, AT28 printed.
    let mut run = shell_words(&backticked_command(&page, "mr create --supersedes"));
    assert_eq!(run.remove(0), "mr");
    let rn = rn();
    let flags = k_flags(&k_note(&rn, "alice", K_LATER_CARD_HEAD));
    let rest = drop_flag(
        w14s1_common::without_root_letters(&rs_args(&rn, &[])),
        "--supersedes",
        1,
    );
    run.push(rn.value());
    run.extend(rest);
    run.extend(flags);
    run.extend(crate::root_fixtures::tip_args("testnet"));
    let o = run_words(&run, "");
    exit(&o, 0);
    let m = made_from(&run, &o);
    assert_eq!(m.strings, rs(&rn).strings, "RS's card");
    assert!(
        m.lines().iter().any(|l| l.starts_with(AT28_HEAD)),
        "the move check:\n{}",
        m.stdout
    );
}

// ---- section S ----

/// AT47's line 10, literal (spec §5f *AT47*, line 10; W-14 stage 1, errata
/// E59 item 4), the spec's line breaks joined by one space.
pub const S_AT47_LINE10: &str = "if a root made any seed of this set, add the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, after `--no-other-addenda` or the last `--card`: `create` then prints each root's move check, which runs before the card is engraved";

/// AT28 (spec §5e *The move check T21 on a later card*, W-14 stage 1: one
/// command per root plate): `roots` each named root's <n> and <root n's
/// letters>, ascending <n>; `new` the new card; `chain` <chain cards>.
pub fn s_at28(roots: &[(u8, &str)], new: &crate::fj1_common::Made, chain: &str) -> String {
    let cmds: Vec<String> = roots
        .iter()
        .map(|(n, ls)| {
            format!(
                "with root {n}'s plate, `mr child --check --network testnet --letters {ls} {} {chain}`",
                new.strings.join(" ")
            )
        })
        .collect();
    format!(
        "before you engrave this card or deposit anything: take out each root plate below in turn and run its command, typing that plate at its prompt: {}; each run must pass. If a run fails, a key was exported with a passphrase or from another seed: export it again with none and run `create` again. Then put each root plate back",
        cmds.join("; ")
    )
}

/// The `--root-letters` values of the later-card line in kit `alice`'s
/// notes of `m` (the set's newest card), in the order printed: the words
/// after each `--root-letters` in the line's first backtick pair.
fn s_later_card_root_letters(m: &crate::fj1_common::Made) -> Vec<String> {
    let line = crate::fj1_common::kit_notes(&m.stdout, "alice")
        .into_iter()
        .find(|l| l.starts_with("later cards are addenda or successors"))
        .expect("the later-card line");
    let flags = line
        .split('`')
        .find(|p| p.starts_with("--root-letters "))
        .expect("its flags' backtick pair")
        .to_owned();
    let w: Vec<&str> = flags.split(' ').collect();
    let mut v = Vec::new();
    for k in 0..w.len() {
        if w[k] == "--root-letters" {
            v.push("--root-letters".to_owned());
            v.push(w[k + 1].to_owned());
        }
    }
    v
}

/// The stdout line right after AT47's command line ("then run this…").
fn s_after_command(o: &std::process::Output) -> String {
    let ls = crate::fj3_common::out_lines(o);
    let at = ls
        .iter()
        .position(|l| l.starts_with("then run this"))
        .expect("AT47's command line");
    ls.get(at + 1).cloned().unwrap_or_default()
}

/// Each seat of AT47's line 3 ("seat @<i>: fresh letter <L>: …"), as
/// (i, L), in the order printed.
fn s_fresh_letters(o: &std::process::Output) -> Vec<(u8, char)> {
    crate::fj3_common::out_lines(o)
        .iter()
        .filter_map(|l| {
            let rest = l.strip_prefix("seat @")?;
            let (i, tail) = rest.split_once(": fresh letter ")?;
            Some((i.parse().ok()?, tail.chars().next()?))
        })
        .collect()
}

#[test]
fn w14s1_part1b_per_value() {
    use crate::fj1_common::{DEVICE, exit, rec, word1};
    use crate::fj2_common::{FX_1, fxkey, rn};
    use crate::fj3_common::{
        arec, aword1, los_on, s_command, s_command_line, s_fill, s_rest, s_run,
    };
    // R3, two roots: part 1b prints one `--root-letters` per value, `<n>:`
    // ascending, after `--network testnet`.
    let r3 = w14s1_common::r3();
    let o = los_on(
        &[&r3],
        "root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F",
    );
    exit(&o, 0);
    let line = s_command_line(&o);
    assert!(
        line.contains(" --network testnet --root-letters 1:B,C,D,G,H --root-letters 2:E,F "),
        "part 1b per value:\n{line}"
    );
    // Run what you print, filled as `fj3_at47_part1b_without_root` fills
    // its own: KEY each replaced seat's new seed's record at its AT76 path
    // (round 1; its letter <L> as AT47 prints it, `fj1_common::rec(<L>, i,
    // 1)`), WORD1 that seed's first word, "…" the roles (R3's, its letters
    // renamed: alice creator of every new letter, bob heir of @3's, carol
    // heir of @6's), `--no-other-cards-on-these-paths` and the tip.
    let fresh = s_fresh_letters(&o);
    assert_eq!(
        fresh.len(),
        7,
        "every seat of R3 replaced:\n{}",
        crate::m11_common::out(&o)
    );
    let l_of = |i: u8| fresh.iter().find(|(s, _)| *s == i).expect("seat").1;
    let all: Vec<String> = fresh.iter().map(|(_, l)| l.to_string()).collect();
    let rs = [
        format!("alice=creator:{}", all.join(",")),
        format!("bob=heir:{}", l_of(3)),
        format!("carol=heir:{}", l_of(6)),
    ];
    let rs: Vec<&str> = rs.iter().map(String::as_str).collect();
    let keys: Vec<(u8, String)> = fresh.iter().map(|&(i, l)| (i, rec(l, i, 1))).collect();
    let w1s: Vec<(u8, String)> = fresh
        .iter()
        .map(|&(i, l)| (i, word1(l, usize::from(i))))
        .collect();
    let made = s_run(
        &s_fill(&s_command(&o), &keys, &w1s, "", &s_rest(&[], &rs, &[])),
        DEVICE,
    );
    exit(&made, 0);
    // One root, a lone `1:` value keeps its `1:`.
    let rn = rn();
    let o = los_on(&[&rn], "@0 --root-letters 1:B,D --held @0");
    exit(&o, 0);
    let line = s_command_line(&o);
    assert!(
        line.contains(" --network testnet --root-letters 1:B,D --replace "),
        "part 1b, a lone 1: value:\n{line}"
    );
    let pre = vec!["--keys".to_owned(), fxkey(FX_1, 'D', 1, 0)];
    let made = s_run(
        &s_fill(
            &s_command(&o),
            &[(0, arec(0, 1))],
            &[(0, aword1(0))],
            "",
            &s_rest(&pre, &["alice=creator:A", "bob=heir:D"], &[]),
        ),
        DEVICE,
    );
    exit(&made, 0);
}

#[test]
fn w14s1_at47_line10_root_letters() {
    use crate::fj1_common::{DEVICE, exit, has_line, made_from, n};
    use crate::fj2_common::{FX_1, fxkey, printed_value, rn};
    use crate::fj3_common::{arec, aword1, los_on, s_command, s_fill, s_rest, s_run};
    // N (no root), `ms1@2 --held @0`: line 10 right after the command line.
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(s_after_command(&o), S_AT47_LINE10);
    // RN, `@0 --held @0` (no `--root-letters`): line 10 the same.
    let rn = rn();
    let o = los_on(&[&rn], "@0 --held @0");
    exit(&o, 0);
    assert_eq!(s_after_command(&o), S_AT47_LINE10);
    // Run what you print: the command with the `--root-letters` values of
    // RN's later-card line (RN is the set's newest card; `--root-letters
    // B,D`) added right after `--no-other-addenda`, filled as
    // `fj3_at47_part1b_without_root` fills its own.
    let values = s_later_card_root_letters(&rn);
    assert_eq!(values, ["--root-letters", "B,D"], "RN's later-card values");
    let mut w = s_command(&o);
    let at = w
        .iter()
        .position(|x| x == "--no-other-addenda")
        .expect("--no-other-addenda");
    w.splice(at + 1..at + 1, values);
    let pre = vec!["--keys".to_owned(), fxkey(FX_1, 'D', 1, 0)];
    let filled = s_fill(
        &w,
        &[(0, arec(0, 1))],
        &[(0, aword1(0))],
        "",
        &s_rest(&pre, &["alice=creator:A", "bob=heir:D"], &[]),
    );
    let ran = s_run(&filled, DEVICE);
    exit(&ran, 0);
    let made = made_from(&filled, &ran);
    has_line(
        &made.stdout,
        &s_at28(
            &[(1, "D")],
            &made,
            &format!("--card {}", printed_value(&rn)),
        ),
    );
}

#[test]
fn w14s1_at47_root_line_last_value() {
    use crate::fj1_common::exit;
    use crate::fj2_common::{backticked, rn, root_stdin, root_with_letters, wrec, wword1};
    use crate::fj3_common::{los_on, out_lines, s_command, s_fill, s_rest, s_run};
    let rn = rn();
    let o = los_on(&[&rn], "root --root-letters B,D --held @0");
    exit(&o, 0);
    let line = out_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("Or, to give seats "))
        .expect("the root line");
    assert_eq!(
        line,
        "Or, to give seats @0 and @1 a new root's children instead of ordinary seeds (one new root plate; see `mr procedure the-root-plate-is-stolen`): make the new root with letters C and E, and run the same command with `--root - --root-first-card --seat-map C,E` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), KEY and WORD1 of seats @0 and @1 then from the new root's children"
    );
    // Run what you print: the root line's flags added after the command's
    // last `--root-letters` value, filled as `fj3_at47_root_line_runs`
    // fills its root form: KEY and WORD1 of @0 and @1 from
    // `root_with_letters("CE")`'s children C and E at round 1, "…" =
    // `--role alice=creator:C,E --role bob=heir:E`,
    // `--no-other-cards-on-these-paths` and the tip, stdin that root.
    let flags = crate::fj1_common::shell_words(&backticked(&line, "--root - "));
    let mut w = s_command(&o);
    let last = w
        .iter()
        .rposition(|x| x == "--root-letters")
        .expect("--root-letters");
    w.splice(last + 2..last + 2, flags);
    let rw = root_with_letters("CE");
    let made = s_run(
        &s_fill(
            &w,
            &[(0, wrec(&rw, 'C', 0, 1)), (1, wrec(&rw, 'E', 1, 1))],
            &[(0, wword1(&rw, 'C')), (1, wword1(&rw, 'E'))],
            "",
            &s_rest(&[], &["alice=creator:C,E", "bob=heir:E"], &[]),
        ),
        &root_stdin(&rw),
    );
    exit(&made, 0);
    // R3, two values: the flags go after the last one (`2:E,F`); the run
    // with every seat from `root_with_letters` of AT47's letters, KEY and
    // WORD1 from its children at round 1, roles as R3's renamed.
    let r3 = w14s1_common::r3();
    let o = los_on(
        &[&r3],
        "root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F",
    );
    exit(&o, 0);
    let line = out_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("Or, to give seats "))
        .expect("R3's root line");
    assert!(
        line.contains("` added after the command's last `--root-letters` value (and after `--room 16` when the command has it), "),
        "R3's root line:\n{line}"
    );
    let flags = crate::fj1_common::shell_words(&backticked(&line, "--root - "));
    let mut w = s_command(&o);
    let last = w
        .iter()
        .rposition(|x| x == "--root-letters")
        .expect("--root-letters");
    assert_eq!(w[last + 1], "2:E,F", "the last value");
    w.splice(last + 2..last + 2, flags);
    let fresh = s_fresh_letters(&o);
    let ls: String = fresh.iter().map(|(_, l)| *l).collect();
    let rw = root_with_letters(&ls);
    let l_of = |i: u8| fresh.iter().find(|(s, _)| *s == i).expect("seat").1;
    let all: Vec<String> = fresh.iter().map(|(_, l)| l.to_string()).collect();
    let rs = [
        format!("alice=creator:{}", all.join(",")),
        format!("bob=heir:{}", l_of(3)),
        format!("carol=heir:{}", l_of(6)),
    ];
    let rs: Vec<&str> = rs.iter().map(String::as_str).collect();
    let keys: Vec<(u8, String)> = fresh
        .iter()
        .map(|&(i, l)| (i, wrec(&rw, l, i, 1)))
        .collect();
    let w1s: Vec<(u8, String)> = fresh.iter().map(|&(i, l)| (i, wword1(&rw, l))).collect();
    let made = s_run(
        &s_fill(&w, &keys, &w1s, "", &s_rest(&[], &rs, &[])),
        &root_stdin(&rw),
    );
    exit(&made, 0);
}

#[test]
fn w14s1_part1b_value_order() {
    use crate::fj1_common::{DEVICE, exit, rec, word1};
    use crate::fj3_common::{los_on, s_command, s_command_line, s_fill, s_rest, s_run};
    let r3 = w14s1_common::r3();
    let o = los_on(
        &[&r3],
        "root --held @0 --root-letters 2:f,e --root-letters 1:h,G,d,C,b,B",
    );
    exit(&o, 0);
    let line = s_command_line(&o);
    assert!(
        line.contains(
            " --network testnet --root-letters 1:B,C,D,G,H --root-letters 2:E,F --replace "
        ),
        "part 1b: ascending <n>, capitals, each once, ascending:\n{line}"
    );
    // Run what you print, filled as `w14s1_part1b_per_value` fills R3's
    // command: KEY each replaced seat's new seed's record (round 1), WORD1
    // its first word, the roles renamed, the tip.
    let fresh = s_fresh_letters(&o);
    let l_of = |i: u8| fresh.iter().find(|(s, _)| *s == i).expect("seat").1;
    let all: Vec<String> = fresh.iter().map(|(_, l)| l.to_string()).collect();
    let rs = [
        format!("alice=creator:{}", all.join(",")),
        format!("bob=heir:{}", l_of(3)),
        format!("carol=heir:{}", l_of(6)),
    ];
    let rs: Vec<&str> = rs.iter().map(String::as_str).collect();
    let keys: Vec<(u8, String)> = fresh.iter().map(|&(i, l)| (i, rec(l, i, 1))).collect();
    let w1s: Vec<(u8, String)> = fresh
        .iter()
        .map(|&(i, l)| (i, word1(l, usize::from(i))))
        .collect();
    let made = s_run(
        &s_fill(&s_command(&o), &keys, &w1s, "", &s_rest(&[], &rs, &[])),
        DEVICE,
    );
    exit(&made, 0);
}

// ---- section V ----

/// Section V: the line "later cards …" in the kit notes of `made`'s
/// creator kit (`alice`, every V fixture's creator), the one line that
/// starts "later cards " and holds a backticked `--root-letters` flag (so
/// not AT31, "later cards of this set keep fingerprints …").
pub fn v_later_card_line(made: &crate::fj1_common::Made) -> String {
    let ls: Vec<String> = made
        .notes("alice")
        .into_iter()
        .filter(|l| l.starts_with("later cards ") && l.contains("`--root-letters "))
        .collect();
    assert_eq!(ls.len(), 1, "one later-card line in:\n{}", made.stdout);
    ls[0].clone()
}

/// Section V: the flags the later-card line gives, as printed: the words
/// of its backtick pair that starts `--root-letters ` (the `--root-letters`
/// values, then `--grown none`).
pub fn v_later_card_flags(made: &crate::fj1_common::Made) -> Vec<String> {
    let line = v_later_card_line(made);
    crate::fj1_common::shell_words(&crate::fj2_common::backticked_command(
        &line,
        "--root-letters ",
    ))
}

/// Section V: the later-card line's `--root-letters` values, as printed:
/// [`v_later_card_flags`] without `--grown` and its value.
pub fn v_later_root_letters(made: &crate::fj1_common::Made) -> Vec<String> {
    let f = v_later_card_flags(made);
    let at = f
        .iter()
        .position(|w| w == "--grown")
        .unwrap_or_else(|| panic!("no --grown in {f:?}"));
    let mut v = f.clone();
    v.drain(at..at + 2);
    assert!(
        v.chunks(2)
            .all(|p| p.len() == 2 && p[0] == "--root-letters"),
        "{f:?}"
    );
    v
}

/// Section V: the values alone of [`v_later_root_letters`] (each word after
/// a `--root-letters`).
pub fn v_values(flags: &[String]) -> Vec<String> {
    flags.iter().skip(1).step_by(2).cloned().collect()
}

/// Section V: the argument parser's refusal line for `flag` (its value
/// name included, as `--grown <none>`) at position `p` with `reason`
/// (spec §5e).
pub fn v_parser_line(flag: &str, p: usize, reason: &str) -> String {
    format!("error: invalid value for '{flag}' at position {p} (not echoed): {reason}")
}

/// Section V: the position `mr` gives a value at index `i` of the
/// arguments `fj3_common::los` is given ("lost-or-stolen" is position 1,
/// `mr` itself 0; measured on the final code: RN's `--root-letters B,Q`
/// value after `ms1@2 --held @0` on N's two strings is position 8).
pub fn v_pos(i: usize) -> usize {
    i + 2
}

/// AT34 (spec §5f step 5), as the spec prints it.
pub const V_AT34: &str = "`root` needs `--root-letters`: give the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value per root, as `--root-letters B,C,D` for one root), or copy them from the journal's setup page; without them `mr` cannot tell which seats the root made";

#[test]
fn w14s1_lost_root_letters_values() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let r3 = w14s1_common::r3();
    // One value per root: every seat of both roots is among the thief's
    // keys (AT47's journal line names the compromised seats).
    let per_root = los_on(
        &[&r3],
        "root --held @0 --root-letters 1:B,C,D,G,H --root-letters 2:E,F",
    );
    exit(&per_root, 0);
    lacks(&err(&per_root), "mr: ");
    holds(
        &out(&per_root),
        "seats @0, @1, @2, @3, @4, @5 and @6 compromised;",
    );
    // The disagreeing leg: root 1's value alone (a lone `1:` value) leaves
    // root 2's seats @2 (E) and @4 (F) out.
    let one = los_on(&[&r3], "root --held @0 --root-letters 1:B,C,D,G,H");
    exit(&one, 0);
    holds(&out(&one), "seats @0, @1, @3, @5 and @6 compromised;");
    // The bare union: the same stdout but for AT47's part 1b.
    let bare = los_on(&[&r3], "root --held @0 --root-letters B,C,D,E,F,G,H");
    exit(&bare, 0);
    let (a, b) = (out_lines(&per_root), out_lines(&bare));
    assert_eq!(a.len(), b.len(), "{}\n----\n{}", out(&per_root), out(&bare));
    let differ: Vec<usize> = (0..a.len()).filter(|&k| a[k] != b[k]).collect();
    assert_eq!(differ.len(), 1, "one line differs: {differ:?}");
    let k = differ[0];
    holds(
        &a[k],
        " --root-letters 1:B,C,D,G,H --root-letters 2:E,F --replace ",
    );
    assert_eq!(
        a[k].replace(
            " --root-letters 1:B,C,D,G,H --root-letters 2:E,F ",
            " --root-letters B,C,D,E,F,G,H "
        ),
        b[k]
    );
    // `none`: the argument parser's refusal (§5e), <p> the value's place.
    let v = los_args(&[&r3], "root --held @0 --root-letters none");
    let o = los(&v);
    exit(&o, 2);
    has_line(
        &err(&o),
        &v_parser_line(
            "--root-letters <[N:]L,…>",
            v_pos(v.len() - 1),
            "a root that made no seat is not taken: every root makes at least one seat on its first card, and its value lists its letters, as the line \"later cards …\" in the kit notes of this set's newest card prints them",
        ),
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // §5e's four refusals of the values read together.
    for (vals, text) in [
        (
            "--root-letters B,C,D,G,H --root-letters 2:E,F",
            "`--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both",
        ),
        (
            "--root-letters 1:B,C,D,G,H --root-letters 1:E,F",
            "`--root-letters`: root 1 is given twice: give one value per root",
        ),
        (
            "--root-letters 1:B,C,D,G,H --root-letters 2:B,E,F",
            "`--root-letters`: letter B is in the lists of roots 1 and 2: one letter is one seed",
        ),
        (
            "--root-letters 1:B,C,D,G,H --root-letters 3:E,F",
            "`--root-letters`: root 2 has no value: give one value per root, 1 … 3",
        ),
    ] {
        v_refused(&los_on(&[&r3], &format!("root --held @0 {vals}")), 2, text);
    }
    // The help, both forms.
    for flag in ["--help", "-h"] {
        let o = run(&s(&["lost-or-stolen", flag]));
        exit(&o, 0);
        let t = squeezed(&out(&o));
        assert_eq!(
            t.matches("--root-letters <[N:]L,…> The letters this set's roots made: the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one value `<n>:<letters>` per root, or the bare list when the set has one root; letters B to P, comma-separated); needed when `root` is named").count(),
            1,
            "lost-or-stolen {flag}:\n{}",
            out(&o)
        );
    }
}

#[test]
fn w14s1_lost_root_letters_refusal_order() {
    use crate::fj1_common::*;
    use crate::fj3_common::*;
    let r3 = w14s1_common::r3();
    let both = "`--grown none` names no seed: give it alone";
    // Step 1's value refusals before the repeated `--grown` and before
    // step 2's `--held` refusal.
    let o = los_on(
        &[&r3],
        "root --held x --root-letters B,C,D,G,H --root-letters 2:E,F --grown none --grown none",
    );
    v_refused(
        &o,
        2,
        "`--root-letters`: give one bare list (a set with one root) or one `<n>:<letters>` per root, not both",
    );
    lacks(&err(&o), both);
    lacks(&err(&o), "`--held x`");
    // The repeated `--grown` before step 2 (`--held x`) and step 4 (AT33).
    let o = los_on(
        &[&r3],
        "root --held x --root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none --grown none",
    );
    v_refused(&o, 2, both);
    lacks(&err(&o), "`--held x`");
    let o = los_on(
        &[&r3],
        "root --root-letters 1:B,C,D,G,H --root-letters 2:E,F --grown none --grown none",
    );
    v_refused(&o, 2, both);
    lacks(&err(&o), "say which seats' seeds you hold now");
}

#[test]
fn w14s1_at34_text() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let rn = rn();
    let args = los_args(&[&rn], "root --held @0");
    v_refused(&los(&args), 2, V_AT34);
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (23)): the run with
    // the `--root-letters` values of RN's later-card line, as printed.
    let mut again = args.clone();
    again.extend(v_later_root_letters(&rn));
    assert_eq!(v_values(&again[args.len()..]), s(&["B,D"]));
    let o = los(&again);
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_at87_text() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let rn = rn();
    let args = los_args(&[&rn], "root --root-letters B,K --held @0");
    v_refused(
        &los(&args),
        1,
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the values again (the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (24)): the values of
    // RN's later-card line in place of the run's own.
    let vals = v_values(&v_later_root_letters(&rn));
    let refs: Vec<&str> = vals.iter().map(String::as_str).collect();
    let o = los(&w14s1_common::with_root_letters(&args, &refs));
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_gone_seat_why_root_letters() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let rn = rn();
    let args = los_args(&[&rn], "--destroyed ms1@1 --destroyed signer@1 --held none");
    let o = los(&args);
    g_in_order(
        &o,
        &[
            "seat @1 (letter D): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made D, its root plate still carries it: run this again adding the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed; whoever still holds D, on a signer or its own ms1 plate, runs this again with `--held @1` in place of `--held none`, and D is not gone",
        ],
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (25)): that run with
    // RN's later-card values added.
    let mut again = args.clone();
    again.extend(v_later_root_letters(&rn));
    let o = los(&again);
    exit(&o, 0);
    lacks(&out(&o), "counted as gone");
}

#[test]
fn w14s1_flag_grown_none_lost() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let rn = rn();
    let base = los_args(&[&rn], "root --held @0 --root-letters B,D");
    let without = los(&base);
    exit(&without, 0);
    let mut g = base.clone();
    g.extend(s(&["--grown", "none"]));
    let with = los(&g);
    exit(&with, 0);
    assert_eq!(out(&with), out(&without), "`--grown none` changes nothing");
    // Any other value: the argument parser's refusal.
    let mut x = base.clone();
    x.extend(s(&["--grown", "x"]));
    let o = los(&x);
    exit(&o, 2);
    has_line(
        &err(&o),
        &v_parser_line(
            "--grown <none>",
            v_pos(x.len() - 1),
            "give `none`, as the line \"later cards …\" in the kit notes of this set's newest card prints it",
        ),
    );
    assert!(out(&o).is_empty(), "{}", all(&o));
    // A repeat: usage.
    let mut r = g.clone();
    r.extend(s(&["--grown", "none"]));
    v_refused(&los(&r), 2, "`--grown none` names no seed: give it alone");
    // The help, both forms.
    for flag in ["--help", "-h"] {
        let o = run(&s(&["lost-or-stolen", flag]));
        exit(&o, 0);
        let t = squeezed(&out(&o));
        assert_eq!(
            t.matches("--grown <none> The seeds of this set grown from another seat's seed, as the line \"later cards …\" in the kit notes of this set's newest card prints them: `none`").count(),
            1,
            "lost-or-stolen {flag}:\n{}",
            out(&o)
        );
    }
}

#[test]
fn w14s1_page_first_steps_root_letters() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let p = procedure_page("something-is-lost-or-stolen-first-steps");
    holds(
        &squeezed(&p),
        "On a set made with a root (its kit notes have a line \"root … made letters …\"), always add the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed, or copy them from the journal's setup page.",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (30)): the page's
    // command filled for RN (ITEM `@0`, never `root`: review r4 S2 M1; no
    // `--card`; SEATS `@1`), with RN's later-card values added.
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD ITEM");
    let rn = rn();
    let mut fill = vec![
        ("MR1_CARD", rn.strings.clone()),
        ("ITEM", s(&["@0"])),
        ("SEATS", s(&["@1"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let mut a = p_fill(&cmd, &fill, &["--card"]);
    a.extend(v_later_root_letters(&rn));
    let o = run(&a);
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_page_root_plate_stolen_step_1() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let p = procedure_page("the-root-plate-is-stolen");
    holds(
        &squeezed(&p),
        "1. Run `mr lost-or-stolen MR1_CARD root --root-letters LETTERS --card OTHER_CARD --held SEATS --network NET --height H --time T`, `--root-letters LETTERS` being the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed (one `--root-letters` per root), the rest as",
    );
    // Run what you print: R3's strings, no `--card`, SEATS `@0`, NET
    // testnet, the tip, `--root-letters LETTERS` R3's later-card values
    // (one `--root-letters` per root).
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD root");
    let r3 = w14s1_common::r3();
    let rl = v_later_root_letters(&r3);
    assert_eq!(v_values(&rl), s(&["1:B,C,D,G,H", "2:E,F"]));
    let mut fill = vec![
        ("MR1_CARD", r3.strings.clone()),
        ("LETTERS", rl[1..].to_vec()),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &["--card"]));
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_page_kept_as_lost_root_letters() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    use crate::fj3_common::*;
    let p = procedure_page("a-lost-item-kept-as-lost");
    holds(
        &squeezed(&p),
        "The root plate: keep it as lost only if you saw it destroyed. Then run `mr lost-or-stolen MR1_CARD --destroyed root --root-letters LETTERS --card OTHER_CARD --held SEATS --network NET --height H --time T` (`--root-letters LETTERS` being the `--root-letters` values of the line \"later cards …\" in the kit notes of this set's newest card, as printed), and act now",
    );
    // Run what you print (FOLLOWUPS `w14s1-runs-owed` (32)): the
    // paragraph's command on R3 with R3's later-card values.
    let cmd = backticked_command(&p, "mr lost-or-stolen MR1_CARD --destroyed root");
    let r3 = w14s1_common::r3();
    let rl = v_later_root_letters(&r3);
    let mut fill = vec![
        ("MR1_CARD", r3.strings.clone()),
        ("LETTERS", rl[1..].to_vec()),
        ("SEATS", s(&["@0"])),
        ("NET", s(&["testnet"])),
    ];
    fill.extend(p_tip_fill());
    let o = run(&p_fill(&cmd, &fill, &["--card"]));
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn w14s1_page_journal_setup_flags() {
    use crate::fj1_common::*;
    use crate::fj2_common::*;
    let p = procedure_page("the-journal-first-pages");
    holds(
        &squeezed(&p),
        "and, for a set made with a root: \"later-card flags FLAGS\", FLAGS the flags of the line \"later cards …\" in the kit notes of this set's newest card, copied as printed (`--root-letters …` and `--grown none`); write it again after a successor made with `--root -`.",
    );
    // The page's "(`--root-letters …` and `--grown none`)" is what the
    // line gives: RN's and R3's flags.
    assert_eq!(
        v_later_card_flags(&rn()),
        s(&["--root-letters", "B,D", "--grown", "none"])
    );
    assert_eq!(
        v_later_card_flags(&w14s1_common::r3()),
        s(&[
            "--root-letters",
            "1:B,C,D,G,H",
            "--root-letters",
            "2:E,F",
            "--grown",
            "none"
        ])
    );
}
````

#### Edit R152: `crates/mr-cli/tests/w14s1_common/mod.rs` (append)

````
//! W-14 stage 1's CLI fixtures: TRACE section "W-14, stage 1: derivation
//! and record grammar (spec)", **Fixtures** (plan
//! `design/PLAN_build_w14-stage1.md`, step 1). RN, RA, RS, RNR are
//! `fj2_common`'s, N and A `fj1_common`'s; this module adds R3 (j3b's card
//! from two roots), its addendum R3A and its carry-over successor R3S, and
//! the helpers that replace a fixture's own `--root-letters` values.

#![allow(dead_code)]

pub use crate::fj1_common::Made;
use crate::fj1_common::{key, roles, s, shapes, word1};
use crate::fj2_common::{create_in, fxkey, journey_args, roots_stdin, run_create};
use crate::root_fixtures::{FX3, FX4, j3b};
use std::process::Output;

/// R3's arguments: `fj2_common::journey_args(root_fixtures::j3b())` on
/// testnet (j3b's card, seats @0 B, @1 C, @2 E, @3 D, @4 F, @5 H, @6 G,
/// from root 1 FX3 {B, C, D, G, H} and root 2 FX4 {E, F}).
pub fn r3_args() -> Vec<String> {
    journey_args(j3b())
}

/// R3's stdin: FX3, then FX4, each with no passphrase, then the hot
/// device's label once (`fj2_common::roots_stdin`; plan decision on review
/// r4 S1 M1).
pub fn r3_stdin() -> String {
    roots_stdin(&[FX3.words, FX4.words])
}

/// Fixture R3.
pub fn r3() -> Made {
    create_in(&r3_args(), &r3_stdin())
}

/// R3A's `--shapes` file: one block `template wsh(multi(2,@0,@7))`, `slots
/// none`.
pub fn r3a_shapes() -> String {
    shapes(&["wsh(multi(2,@0,@7))"])
}

/// R3A's arguments on `r3` (an addendum adding co-signer Ivy at @7 with
/// the ordinary seed I), its two `--root-letters` values and `--grown none`
/// as TRACE gives them, `extra` appended.
pub fn r3a_args(r3: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--addendum-to",
        &r3.value(),
        "--no-other-addenda",
        "--shapes",
        &r3a_shapes(),
        "--word1",
        &format!("@7={}", word1('I', 7)),
        "--keys",
    ]);
    a.extend([fxkey(&FX3, 'B', 0, 0), key('I', 7, 0)]);
    a.extend(roles(&[
        "alice=creator:B,C,D,E,F,G,H",
        "bob=heir:D",
        "carol=heir:G",
        "ivy=cosigner:I",
    ]));
    a.extend(s(&[
        "--root-letters",
        "1:B,C,D,G,H",
        "--root-letters",
        "2:E,F",
        "--grown",
        "none",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture R3A.
pub fn r3a(r3: &Made) -> Made {
    create_in(&r3a_args(r3, &[]), "")
}

/// R3S's arguments on `r3` (a carry-over successor replacing root 2's seats
/// @2 (E) and @4 (F) by the ordinary seeds I and J), `extra` appended.
pub fn r3s_args(r3: &Made, extra: &[&str]) -> Vec<String> {
    let mut a = s(&[
        "--network",
        "testnet",
        "--supersedes",
        &r3.value(),
        "--no-other-addenda",
        "--replace",
        "@2",
        "--replace",
        "@4",
        "--word1",
        &format!("@2={}", word1('I', 2)),
        "--word1",
        &format!("@4={}", word1('J', 4)),
        "--keys",
    ]);
    a.extend([
        fxkey(&FX3, 'B', 0, 0),
        fxkey(&FX3, 'C', 1, 0),
        key('I', 2, 1),
        fxkey(&FX3, 'D', 3, 0),
        key('J', 4, 1),
        fxkey(&FX3, 'H', 5, 0),
        fxkey(&FX3, 'G', 6, 0),
    ]);
    a.extend(roles(&[
        "alice=creator:B,C,D,G,H,I,J",
        "bob=heir:D",
        "carol=heir:G",
    ]));
    a.extend(s(&[
        "--root-letters",
        "1:B,C,D,G,H",
        "--root-letters",
        "2:E,F",
        "--grown",
        "none",
        "--no-other-cards-on-these-paths",
    ]));
    a.extend(s(extra));
    a
}

/// Fixture R3S.
pub fn r3s(r3: &Made) -> Made {
    create_in(&r3s_args(r3, &[]), "")
}

/// `args` with every `--root-letters` flag and its value removed and
/// `values` given in their place, in that order, where the first one stood
/// (TRACE: "<fixture>'s command with X" for a `--root-letters` X: X
/// replaces the fixture's own values; plan decision on review r2 M1).
pub fn with_root_letters(args: &[String], values: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut at: Option<usize> = None;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--root-letters" {
            at.get_or_insert(out.len());
            i += 2;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    let at = at.expect("the fixture gives --root-letters");
    let add: Vec<String> = values
        .iter()
        .flat_map(|v| ["--root-letters".to_owned(), (*v).to_owned()])
        .collect();
    out.splice(at..at, add);
    out
}

/// `args` with `--root-letters` and its value removed wherever given.
pub fn without_root_letters(args: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--root-letters" {
            i += 2;
            continue;
        }
        out.push(args[i].clone());
        i += 1;
    }
    out
}

/// Runs `mr create` with `args` and `stdin` ([`run_create`]), unchecked.
pub fn create_out(args: &[String], stdin: &str) -> Output {
    run_create(args, stdin)
}
````

#### Edit R153: `crates/mr-codec/tests/all.rs` (replace)

````
mod pr52_build;
````

````
mod pr52_build;
#[path = "w14s1_codec.rs"]
mod w14s1_codec;
````

#### Edit R154: `crates/mr-codec/tests/fi1_layout.rs` (replace)

````
    // refused when the later of its two flags is read.
````

````
    // refused when the later of its two flags is read. Since W-14 stage 1
    // rule 1 refuses only both link flags: the bit after the horizon's 5 low
    // bits, fold I's floor flag, is the horizon's high bit (spec §3
    // *Reserved flags*: "No refusal reads it").
````

#### Edit R155: `crates/mr-codec/tests/fi1_layout.rs` (replace)

````
    let mut s = t.spec();
    s.horizon = Some(20);
    s.floor = true;
    refused(t.decode_spec(&s), Error::ReservedFlag("floor"));
````

````
    // This first card has no epoch axis, so its header decodes and the
    // payload's horizon rule refuses it, with the bit set as with it clear.
    let mut s = t.spec();
    s.horizon = Some(20);
    let clear = t.decode_spec(&s).unwrap_err();
    s.floor = true;
    let set = t.decode_spec(&s).unwrap_err();
    assert_eq!(clear, Error::HorizonNoEpochAxis);
    assert_eq!(set, clear);
````

#### Edit R156: `crates/mr-codec/tests/fi1_layout.rs` (replace)

````
        ),
        (
            Error::ReservedFlag("floor"),
            "malformed: reserved flag set on a v1 card",
````

````
````

#### Edit R157: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
//! FI-2, item (4)): root mode's chain, letter mask, sources, published
````

````
//! FI-2, item (4)): root mode's walk 2b (W-14 stage 1, in place of fold I's
//! chain), letter mask, sources, published
````

#### Edit R158: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
use mr_codec::bip85::{self, ChainLink, PUBLISHED_TEST_TAILS, ROOT_CHAIN_BASE, ROOT_WINDOW};
````

````
use mr_codec::bip85::{self, ChainLink, GROWN_BASE, GROWN_WINDOW, PUBLISHED_TEST_TAILS};
````

#### Edit R159: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
/// `mr_codec::root`), so the chain rows test `chain()` alone.
````

````
/// `mr_codec::root`), so the walk 2b rows test `grown()` alone.
````

#### Edit R160: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        .to_string()
````

````
        .to_string()
}

/// Walk 2b over every letter of `mask`, B first: one `grown()` per letter
/// (spec §5c *Walk 2b*: "walk 2b (above) runs once for each letter whose
/// mask bit is set").
fn grown_mask(x: &Xpriv, coin: u32, mask: u16) -> Vec<ChainLink> {
    (1u8..=15)
        .filter(|l| (mask >> (15 - l)) & 1 == 1)
        .map(|l| bip85::grown(x, coin, l).unwrap())
        .collect()
````

#### Edit R161: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
// ---- the chain -------------------------------------------------------------

#[test]
fn fi_chain_bip85_test_xprv_full_mask_mainnet_signet() {
    // Spec §5c L13498–13505: `chain()` unit vector (1).
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let main = bip85::chain(&x, 0, FULL).unwrap();
    let want_main = [
        270052, 270055, 270056, 270062, 270085, 270091, 270093, 270095, 270128, 270129, 270139,
        270176, 270203, 270228, 270230,
    ];
    let signet = bip85::chain(&x, 1, FULL).unwrap();
    let want_signet = [
        274141, 274174, 274209, 274226, 274228, 274234, 274241, 274248, 274251, 274292, 274297,
        274309, 274328, 274355, 274361,
````

````
// ---- walk 2b ---------------------------------------------------------------

#[test]
fn fi_chain_bip85_test_xprv_full_mask_mainnet_signet() {
    // Spec §5c *Walk 2b*: walk 2b unit vector (1), the BIP-85 test xprv,
    // every letter (W-14 stage 1; formerly `chain()`'s full-mask loop).
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let main = grown_mask(&x, 0, FULL);
    let want_main = [
        270052, 270036, 270034, 270032, 270058, 270030, 270033, 270031, 270038, 270076, 270042,
        270028, 270075, 270029, 270041,
    ];
    let signet = grown_mask(&x, 1, FULL);
    let want_signet = [
        274141, 274132, 274127, 274145, 274131, 274149, 274158, 274155, 274126, 274130, 274129,
        274143, 274150, 274128, 274166,
````

#### Edit R162: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(ROOT_CHAIN_BASE, 270_028);
    assert_eq!(ROOT_WINDOW, 4096);
````

````
    assert_eq!(GROWN_BASE, 270_028);
    assert_eq!(GROWN_WINDOW, 4096);
````

#### Edit R163: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13506–13512: `chain()` unit vector (2); mask 0, so `chain()`
    // only (T4m refuses it as a root).
````

````
    // Spec §5c *Walk 2b*: walk 2b unit vector (2), `abandon ×23 art`; mask
    // 0, so walk 2b only (T4m refuses it as a root).
````

#### Edit R164: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let main = bip85::chain(&x, 0, FULL).unwrap();
````

````
    let main = grown_mask(&x, 0, FULL);
````

#### Edit R165: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(link(&main, 'D'), (270053, "2eaf7563".into()));
    assert_eq!(link(&main, 'P'), (270220, "87657ddf".into()));
    let signet = bip85::chain(&x, 1, FULL).unwrap();
    assert_eq!(link(&signet, 'B'), (274135, "9a34e2e5".into()));
    assert_eq!(link(&signet, 'P'), (274355, "c5eca1f8".into()));
````

````
    assert_eq!(link(&main, 'D'), (270035, "8ad1ba40".into()));
    assert_eq!(link(&main, 'P'), (270081, "b4c665be".into()));
    let signet = grown_mask(&x, 1, FULL);
    assert_eq!(link(&signet, 'B'), (274135, "9a34e2e5".into()));
    assert_eq!(link(&signet, 'P'), (274125, "c4cf0002".into()));
````

#### Edit R166: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13478–13481: an invalid k, or a child whose own seed gives
    // an invalid master key, is a miss; both count toward the window (the
    // index is spent, never retried). Neither occurs in practice (< 2^-127),
    // so the miss is injected through the test probe.
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let plain = bip85::chain(&x, 0, mask("B")).unwrap();
    assert_eq!(indexes(&plain), vec![('B', 270052)]);
    for kind in [
        bip85::ChainMiss::KeyInvalid,
        bip85::ChainMiss::MasterInvalid,
    ] {
        let miss = |i: u32| (i == 270052).then_some(kind);
        let moved = bip85::chain_probe(&x, 0, mask("B"), ROOT_WINDOW, &miss).unwrap();
        let next = moved[0].index;
        assert!(next > 270052, "{kind:?}: B moves past the missed index");
        // The missed index is spent: the window that just reaches the next
        // B finds it, one index less refuses T3.
        let w = next - ROOT_CHAIN_BASE + 1;
        assert_eq!(
            bip85::chain_probe(&x, 0, mask("B"), w, &miss).unwrap()[0].index,
            next
        );
        assert!(matches!(
            bip85::chain_probe(&x, 0, mask("B"), w - 1, &miss),
            Err(Error::RootChainExhausted { letter: 'B', .. })
        ));
        // The same index without a miss: B at 270052.
        let none = |_: u32| None;
        assert_eq!(
            bip85::chain_probe(&x, 0, mask("B"), w - 1, &none).unwrap()[0].index,
````

````
    // Spec §5c *Walk 2b*: a miss (k invalid, or the child's own BIP-39 seed
    // gives an invalid master key) "spends its index" (never retried).
    // Neither occurs in practice (< 2^-127), so the miss is injected through
    // the test probe.
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let b = letter('B');
    let plain = bip85::grown(&x, 0, b).unwrap();
    assert_eq!(indexes(&[plain]), vec![('B', 270052)]);
    for kind in [
        bip85::GrownMiss::KeyInvalid,
        bip85::GrownMiss::MasterInvalid,
    ] {
        let miss = |i: u32| (i == 270052).then_some(kind);
        let moved = bip85::grown_probe(&x, 0, b, GROWN_WINDOW, &miss).unwrap();
        let next = moved.index;
        assert!(next > 270052, "{kind:?}: B moves past the missed index");
        // The missed index is spent: the window that just reaches the next
        // B finds it, one index less refuses T3g.
        let w = next - GROWN_BASE + 1;
        assert_eq!(bip85::grown_probe(&x, 0, b, w, &miss).unwrap().index, next);
        assert!(matches!(
            bip85::grown_probe(&x, 0, b, w - 1, &miss),
            Err(Error::GrownWindowExhausted { letter: 'B', .. })
        ));
        // The same window without a miss: B at 270052.
        let none = |_: u32| None;
        assert_eq!(
            bip85::grown_probe(&x, 0, b, w - 1, &none).unwrap().index,
````

#### Edit R167: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let other = |i: u32| (i == 270053).then_some(bip85::ChainMiss::MasterInvalid);
    assert_eq!(
        indexes(&bip85::chain_probe(&x, 0, mask("B"), ROOT_WINDOW, &other).unwrap()),
        vec![('B', 270052)]
````

````
    let other = |i: u32| (i == 270053).then_some(bip85::GrownMiss::MasterInvalid);
    assert_eq!(
        bip85::grown_probe(&x, 0, b, GROWN_WINDOW, &other)
            .unwrap()
            .index,
        270052
````

#### Edit R168: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13493: T3, "root <n>'s chain passes index <b+4095> without
    // letter <L>". The full-mask chain of the BIP-85 test key ends at P
    // 270230 = base + 202: a window of 203 indexes holds it, 202 does not.
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let none = |_: u32| None;
    assert_eq!(
        bip85::chain_probe(&x, 0, FULL, 203, &none).unwrap().len(),
        15
    );
    let e = bip85::chain_probe(&x, 0, FULL, 202, &none).unwrap_err();
    assert!(matches!(
        e,
        Error::RootChainExhausted {
            root: 1,
            last: 270229,
````

````
    // Spec §5c *Walk 2b*: T3g, "root <n>'s grown window passes index
    // <b+4095> without letter <L>". The BIP-85 test key's P is at 270041 =
    // base + 13: a window of 14 indexes holds it, 13 does not.
    let x: Xpriv = BIP85_XPRV.parse().unwrap();
    let none = |_: u32| None;
    let p = letter('P');
    assert_eq!(
        bip85::grown_probe(&x, 0, p, 14, &none).unwrap().index,
        270041
    );
    let e = bip85::grown_probe(&x, 0, p, 13, &none).unwrap_err();
    assert!(matches!(
        e,
        Error::GrownWindowExhausted {
            root: 1,
            last: 270040,
````

#### Edit R169: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        "root 1's chain passes index 270229 without letter P"
    );
    // Signet's window starts at 274124.
    let e = bip85::chain_probe(&x, 1, FULL, 1, &none).unwrap_err();
    assert_eq!(
        e.to_string(),
        "root 1's chain passes index 274124 without letter B"
````

````
        "root 1's grown window passes index 270040 without letter P"
    );
    // Signet's window starts at 274124.
    let e = bip85::grown_probe(&x, 1, letter('B'), 1, &none).unwrap_err();
    assert_eq!(
        e.to_string(),
        "root 1's grown window passes index 274124 without letter B"
````

#### Edit R170: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        "root 3's chain passes index 274124 without letter B"
    );
}

#[test]
fn fi_chain_letters_filter_d_at_b_successor_index() {
    // Spec §5c L13489: "on mask {B, D}, `--letters D` gives D at B's
    // successor index, never D's first index from the base". The zero-tail
    // {B, D} root: B 270081, D 270094.
    let words = format!("anxiety {} actual", ["abandon"; 22].join(" "));
    let x = master(&words, "");
    let links = bip85::chain(&x, 0, mask_of(&entropy_of(&words))).unwrap();
    assert_eq!(indexes(&links), vec![('B', 270081), ('D', 270094)]);
    // D's first index from the base (the chain of mask {D} alone) is
    // another index: the filter is not a search for D alone.
    let d_alone = bip85::chain(&x, 0, mask("D")).unwrap();
    assert_eq!(d_alone.len(), 1);
    assert_ne!(d_alone[0].index, 270094);
    assert!(
        d_alone[0].index < 270081,
        "D's first index from the base precedes B's link"
````

````
        "root 3's grown window passes index 274124 without letter B"
````

#### Edit R171: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13542: mask {B, D} = 0x5000, zero tail.
````

````
    // Spec §5c *The letter mask*: mask {B, D} = 0x5000, zero tail; its
    // children walk 2b's (W-14 stage 1).
````

#### Edit R172: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(fp(&x), "e99e4776");
    let main = bip85::chain(&x, 0, mask_of(&e)).unwrap();
    assert_eq!(
````

````
    assert_eq!(fp(&x), "e99e4776");
    let main = grown_mask(&x, 0, mask_of(&e));
    assert_eq!(
````

#### Edit R173: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
            ('D', 270094, "25cc4bda".into())
        ]
    );
    let signet = bip85::chain(&x, 1, mask_of(&e)).unwrap();
````

````
            ('D', 270045, "aad17b2f".into())
        ]
    );
    let signet = grown_mask(&x, 1, mask_of(&e));
````

#### Edit R174: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
            ('D', 274154, "5cb89c21".into())
````

````
            ('D', 274126, "a019e1fc".into())
````

#### Edit R175: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13546–13551: mask {B … H} = 0x7f00, zero tail.
````

````
    // Spec §5c *The letter mask*: mask {B … H} = 0x7f00, zero tail; its
    // children walk 2b's (W-14 stage 1).
````

#### Edit R176: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let main = bip85::chain(&x, 0, mask_of(&e)).unwrap();
    assert_eq!(
````

````
    let main = grown_mask(&x, 0, mask_of(&e));
    assert_eq!(
````

#### Edit R177: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
            ('D', 270145, "c7dd7c5a".into()),
            ('E', 270149, "aac1cc7e".into()),
            ('F', 270152, "3f9c05b2".into()),
            ('G', 270196, "2eceab76".into()),
            ('H', 270226, "2d7b7d21".into()),
        ]
    );
    let signet = bip85::chain(&x, 1, mask_of(&e)).unwrap();
````

````
            ('D', 270034, "0c439bc3".into()),
            ('E', 270043, "a03b7fac".into()),
            ('F', 270038, "5808d2f6".into()),
            ('G', 270031, "89058b16".into()),
            ('H', 270042, "30683f6d".into()),
        ]
    );
    let signet = grown_mask(&x, 1, mask_of(&e));
````

#### Edit R178: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
            ('D', 274150, "49235581".into()),
            ('E', 274163, "c7e627c4".into()),
            ('F', 274172, "7a6e02c7".into()),
            ('G', 274190, "7c0c23b2".into()),
            ('H', 274231, "b1fa3994".into()),
````

````
            ('D', 274128, "73a13099".into()),
            ('E', 274140, "fd0e2aee".into()),
            ('F', 274124, "def5f257".into()),
            ('G', 274148, "23f8adb9".into()),
            ('H', 274170, "3954c284".into()),
````

#### Edit R179: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13552–13554: mask {B … P} = 0x7fff, zero tail.
````

````
    // Spec §5c *The letter mask*: mask {B … P} = 0x7fff, zero tail; its
    // children walk 2b's (W-14 stage 1).
````

#### Edit R180: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let main = bip85::chain(&x, 0, mask_of(&e)).unwrap();
    assert_eq!(main.len(), 15);
    assert_eq!(link(&main, 'B'), (270058, "3d5b4c4b".into()));
    assert_eq!(link(&main, 'P'), (270510, "8d790e2f".into()));
    let signet = bip85::chain(&x, 1, mask_of(&e)).unwrap();
    assert_eq!(link(&signet, 'B'), (274131, "9deb8263".into()));
    assert_eq!(link(&signet, 'P'), (274392, "bbc08158".into()));
````

````
    let main = grown_mask(&x, 0, mask_of(&e));
    assert_eq!(main.len(), 15);
    assert_eq!(link(&main, 'B'), (270058, "3d5b4c4b".into()));
    assert_eq!(link(&main, 'P'), (270052, "4073cda3".into()));
    let signet = grown_mask(&x, 1, mask_of(&e));
    assert_eq!(link(&signet, 'B'), (274131, "9deb8263".into()));
    assert_eq!(link(&signet, 'P'), (274132, "41468f61".into()));
````

#### Edit R181: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13623–13627.
````

````
    // Spec §5c *Entropy for a root*, `--from coins`; its children walk 2b's
    // (W-14 stage 1).
````

#### Edit R182: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        triples(&bip85::chain(&x, 0, BD).unwrap()),
        vec![
            ('B', 270060, "40e06d27".into()),
            ('D', 270076, "e87d9f4a".into())
        ]
    );
    assert_eq!(
        triples(&bip85::chain(&x, 1, BD).unwrap()),
        vec![
            ('B', 274186, "0cb706c7".into()),
            ('D', 274195, "78c255cb".into())
````

````
        triples(&grown_mask(&x, 0, BD)),
        vec![
            ('B', 270060, "40e06d27".into()),
            ('D', 270032, "42c7e1c0".into())
        ]
    );
    assert_eq!(
        triples(&grown_mask(&x, 1, BD)),
        vec![
            ('B', 274186, "0cb706c7".into()),
            ('D', 274155, "5c29f446".into())
````

#### Edit R183: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13628–13636.
````

````
    // Spec §5c *Entropy for a root*, `--from dice`; its children walk 2b's,
    // equal to fold I's ("no D lies before B's index").
````

#### Edit R184: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(
        triples(&bip85::chain(&x, 0, BD).unwrap()),
        vec![
            ('B', 270035, "61a31759".into()),
````

````
    assert_eq!(
        triples(&grown_mask(&x, 0, BD)),
        vec![
            ('B', 270035, "61a31759".into()),
````

#### Edit R185: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    assert_eq!(
        triples(&bip85::chain(&x, 1, BD).unwrap()),
        vec![
            ('B', 274127, "d5576a9e".into()),
````

````
    assert_eq!(
        triples(&grown_mask(&x, 1, BD)),
        vec![
            ('B', 274127, "d5576a9e".into()),
````

#### Edit R186: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L13637–13649.
````

````
    // Spec §5c *Entropy for a root*, `--from pills`; its children walk 2b's
    // (W-14 stage 1).
````

#### Edit R187: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        triples(&bip85::chain(&x, 0, BD).unwrap()),
        vec![
            ('B', 270037, "5c91eaeb".into()),
            ('D', 270041, "e9e5c2ef".into())
        ]
    );
    assert_eq!(
        triples(&bip85::chain(&x, 1, BD).unwrap()),
        vec![
            ('B', 274132, "bb0aa54e".into()),
            ('D', 274142, "72ced497".into())
````

````
        triples(&grown_mask(&x, 0, BD)),
        vec![
            ('B', 270037, "5c91eaeb".into()),
            ('D', 270028, "a916280f".into())
        ]
    );
    assert_eq!(
        triples(&grown_mask(&x, 1, BD)),
        vec![
            ('B', 274132, "bb0aa54e".into()),
            ('D', 274129, "46a4e342".into())
````

#### Edit R188: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    let main = bip85::chain(&x, 0, mask_of(&e[..])).unwrap();
    assert_eq!(main.len(), 7);
    assert_eq!(link(&main, 'B'), (270043, "8c6cf00c".into()));
    assert_eq!(link(&main, 'H'), (270152, "050250c4".into()));
    let signet = bip85::chain(&x, 1, mask_of(&e[..])).unwrap();
    assert_eq!(link(&signet, 'B'), (274152, "d572f94b".into()));
    assert_eq!(link(&signet, 'H'), (274295, "09756c13".into()));
````

````
    let main = grown_mask(&x, 0, mask_of(&e[..]));
    assert_eq!(main.len(), 7);
    assert_eq!(link(&main, 'B'), (270043, "8c6cf00c".into()));
    assert_eq!(link(&main, 'H'), (270031, "7efcf7b0".into()));
    let signet = grown_mask(&x, 1, mask_of(&e[..]));
    assert_eq!(link(&signet, 'B'), (274152, "d572f94b".into()));
    assert_eq!(link(&signet, 'H'), (274133, "17a6f610".into()));
````

#### Edit R189: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // and `chain()`'s `abandon ×23 art`; plus the five pre-fold letter-A
````

````
    // and walk 2b's `abandon ×23 art`; plus the five pre-fold letter-A
````

#### Edit R190: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
    // Spec §5c L14085: the dice root with passphrase `TREZOR`.
````

````
    // Spec §5c *Passphrases*: the dice root with passphrase `TREZOR`; its
    // children walk 2b's (W-14 stage 1).
````

#### Edit R191: `crates/mr-codec/tests/fi2_root.rs` (replace)

````
        triples(&bip85::chain(&x, 0, BD).unwrap()),
        vec![
            ('B', 270036, "73577dbe".into()),
            ('D', 270041, "5862ffdd".into())
        ]
    );
    assert_eq!(
        triples(&bip85::chain(&x, 1, BD).unwrap()),
        vec![
            ('B', 274145, "c65831a8".into()),
            ('D', 274185, "e8ee5bce".into())
````

````
        triples(&grown_mask(&x, 0, BD)),
        vec![
            ('B', 270036, "73577dbe".into()),
            ('D', 270028, "7516dd09".into())
        ]
    );
    assert_eq!(
        triples(&grown_mask(&x, 1, BD)),
        vec![
            ('B', 274145, "c65831a8".into()),
            ('D', 274129, "f8de7d15".into())
````

#### Edit R192: `crates/mr-codec/tests/fj1_wire.rs` (replace)

````
    let mut s = f::spec("N");
    s.horizon = Some(20);
    s.floor = true;
    f::refused(
        s.decode(&f::payloads("N")),
        Error::ReservedFlag("floor"),
        "malformed: reserved flag set on a v1 card",
    );
````

````
    // W-14 stage 1 (spec §3 *Reserved flags*): the bit after the horizon's 5
    // low bits, fold I's floor flag, is the horizon's high bit, and no
    // refusal reads it. N (a first card, no epoch axis): its header decodes
    // and the payload's horizon rule refuses it, the bit set as clear.
    let mut s = f::spec("N");
    s.horizon = Some(20);
    let clear = s.decode(&f::payloads("N")).unwrap_err();
    s.floor = true;
    assert_eq!(clear, Error::HorizonNoEpochAxis);
    assert_eq!(s.decode(&f::payloads("N")).unwrap_err(), clear);
    // S and A (each carries a horizon without an axis): 5 low bits 20 and
    // the bit set decode as horizon 52.
    for n in ["S", "A"] {
        let mut s = f::spec(n);
        s.horizon = Some(20);
        s.floor = true;
        assert_eq!(
            s.decode(&f::payloads(n))
                .unwrap_or_else(|e| panic!("{n}: {e}"))
                .header
                .horizon,
            Some(52),
            "{n}"
        );
    }
````

#### Edit R193: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    RESERVED_FLAG_REFUSAL, SeatMap, SeatRound, SlotTable, card_flag, shape_flag,
````

````
    SeatMap, SeatRound, SlotTable, card_flag, shape_flag,
````

#### Edit R194: `crates/mr-codec/tests/m4_header.rs` (replace)

````
/// Spec §3 "the **horizon** (5 bits, whole years, 11 … 31, below), then the
/// reserved floor flag (1 bit, 0, below)".
#[test]
fn m4_hdr_horizon_field() {
    for y in 11u8..=31 {
````

````
/// Spec §3 grammar "horizon 6 bits: 5, then the high bit iff horizon flag"
/// (W-14 stage 1): the 5 low bits, then the high bit, in the place of fold
/// I's floor flag; 11 … 63.
#[test]
fn m4_hdr_horizon_field() {
    for y in 11u8..=63 {
````

#### Edit R195: `crates/mr-codec/tests/m4_header.rs` (replace)

````
        };
        let raw = Raw {
            horizon: Some((u64::from(y), false)),
            ..Raw::default()
        };
````

````
        };
        let raw = Raw {
            horizon: Some((u64::from(y & 31), y >> 5 == 1)),
            ..Raw::default()
        };
````

#### Edit R196: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    // Right after the 8 card flags: 11001, then the floor flag 0.
    let s = hb.to_bit_string();
    assert_eq!(&s[VB + 8..VB + 14], "110010");
````

````
    // Right after the 8 card flags: 11001, then the high bit 0.
    let s = hb.to_bit_string();
    assert_eq!(&s[VB + 8..VB + 14], "110010");
    // 52: 5 low bits 20 (10100), then the high bit 1.
    let s = enc(&Header {
        horizon: Some(52),
        ..base()
    })
    .to_bit_string();
    assert_eq!(&s[VB + 8..VB + 14], "101001");
````

#### Edit R197: `crates/mr-codec/tests/m4_header.rs` (replace)

````
/// Spec §3 decode test vector: "a v1 card with a horizon and the floor flag
/// set, each refused as malformed".
````

````
/// Spec §3 *Reserved flags* (W-14 stage 1): the bit after the horizon's 5
/// low bits, fold I's floor flag, is the horizon's high bit; "No refusal
/// reads it". The former floor-flag vector, 5 low bits 20 with that bit set,
/// is a valid header of horizon 52.
````

#### Edit R198: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    let e = raw.decode().unwrap_err();
    assert_eq!(e, Error::ReservedFlag("floor"));
    // Exactly the spec's pinned text (M4 review m-1).
    assert_eq!(e.to_string(), RESERVED_FLAG_REFUSAL);
    // Before any later field: the card ends right after the floor flag (the
    // horizon field follows the 8 card flags), its pad bits set.
    let mut b = Bits::new();
    b.push(u64::from(VERSION), VB);
    for i in 0..8 {
        b.bit(i == card_flag::HORIZON || i == card_flag::SEAT_LETTER);
    }
    b.push(20, 5).bit(true);
    assert_eq!(dec(&b.symbols_pad(true)), Err(Error::ReservedFlag("floor")));
    // The floor flag is read only after a horizon: without the horizon flag
    // the same bit is one of shape block 0's flags.
````

````
    assert_eq!(
        raw.decode().expect("horizon 52 decodes").header.horizon,
        Some(52)
    );
    // The writer writes those bits for horizon 52.
    pin(
        &Header {
            horizon: Some(52),
            ..base()
        },
        &raw,
    );
    // The bit is read only after a horizon: without the horizon flag the
    // same bit is one of shape block 0's flags.
````

#### Edit R199: `crates/mr-codec/tests/m4_header.rs` (replace)

````
        assert!(v.trace_rows.iter().all(|r| r.starts_with("m4_hdr_")));
````

````
        // M4's rows, and W-14 stage 1's header rows (`w14s1_hdr_`).
        assert!(
            v.trace_rows
                .iter()
                .all(|r| r.starts_with("m4_hdr_") || r.starts_with("w14s1_hdr_")),
            "{}",
            v.name
        );
````

#### Edit R200: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    assert_eq!(
        get("m4_hdr_vec_floor_flag_refused")["decode"]["refusal"],
        RESERVED_FLAG_REFUSAL
    );
````

````
    // W-14 stage 1: the floor-flag vector is the horizon-52 vector, and
    // the high bit's two other vectors decode.
    assert!(!vs.iter().any(|v| v.name == "m4_hdr_vec_floor_flag_refused"));
    for (n, y) in [
        ("m4_hdr_vec_horizon_52_high_bit", 52),
        ("m4_hdr_vec_horizon_42_high_bit", 42),
        ("m4_hdr_vec_horizon_63", 63),
    ] {
        assert_eq!(get(n)["decode"]["header"]["horizon"], y, "{n}");
    }
````

#### Edit R201: `crates/mr-codec/tests/m4_header.rs` (replace)

````
        Error::ReservedFlag("successor"),
````

````
````

#### Edit R202: `crates/mr-codec/tests/m4_header.rs` (replace)

````
    flags.sort_unstable();
    assert_eq!(flags, ["floor"]);
````

````
    // W-14 stage 1: no reserved flag is left for the decoder to refuse (the
    // floor flag is the horizon's high bit).
    assert!(flags.is_empty(), "{flags:?}");
````

#### Edit R203: `crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_10_refused.json` (replace)

````
    "refusal": "a horizon of 10 years is refused: absent means 10, so a written horizon is 11 to 31"
````

````
    "refusal": "a horizon of 10 years is refused: absent means 10, so a written horizon is 11 to 63"
````

#### Edit R204: `crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_42_high_bit.json` (append)

````
{
  "decode": {
    "header": {
      "anchor_height": null,
      "anchor_time": null,
      "bundle": null,
      "delta_blocks": null,
      "delta_seconds": null,
      "horizon": 42,
      "own_wallet": null,
      "path_convention": false,
      "purpose_number": null,
      "rounds": null,
      "seat_map": "identity",
      "slots": 1,
      "table": {
        "preset": 0
      },
      "units": 1
    },
    "ok": true,
    "symbols_used": 7
  },
  "header_bits": "00010000001010101000010000010000000",
  "lh": 35,
  "name": "m4_hdr_vec_horizon_42_high_bit",
  "note": "a horizon of 42: 5 low bits 10, then the high bit 1 (W-14 stage 1)",
  "symbols": "zq4ggyq",
  "trace_rows": [
    "w14s1_hdr_horizon_vectors"
  ]
}
````

#### Edit R205: `crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_52_high_bit.json` (append)

````
{
  "decode": {
    "header": {
      "anchor_height": null,
      "anchor_time": null,
      "bundle": null,
      "delta_blocks": null,
      "delta_seconds": null,
      "horizon": 52,
      "own_wallet": null,
      "path_convention": false,
      "purpose_number": null,
      "rounds": null,
      "seat_map": "identity",
      "slots": 1,
      "table": {
        "preset": 0
      },
      "units": 1
    },
    "ok": true,
    "symbols_used": 7
  },
  "header_bits": "00010000001101001000010000010000000",
  "lh": 35,
  "name": "m4_hdr_vec_horizon_52_high_bit",
  "note": "a horizon of 52: 5 low bits 20, then the high bit 1 (W-14 stage 1; before it, the floor-flag vector, refused)",
  "symbols": "zq6ggyq",
  "trace_rows": [
    "m4_hdr_reserved_floor_flag",
    "w14s1_hdr_horizon_vectors"
  ]
}
````

#### Edit R206: `crates/mr-codec/tests/vectors/m4_hdr_vec_horizon_63.json` (append)

````
{
  "decode": {
    "header": {
      "anchor_height": null,
      "anchor_time": null,
      "bundle": null,
      "delta_blocks": null,
      "delta_seconds": null,
      "horizon": 63,
      "own_wallet": null,
      "path_convention": false,
      "purpose_number": null,
      "rounds": null,
      "seat_map": "identity",
      "slots": 1,
      "table": {
        "preset": 0
      },
      "units": 1
    },
    "ok": true,
    "symbols_used": 7
  },
  "header_bits": "00010000001111111000010000010000000",
  "lh": 35,
  "name": "m4_hdr_vec_horizon_63",
  "note": "a horizon of 63: 5 low bits 31, then the high bit 1 (W-14 stage 1)",
  "symbols": "zqlcgyq",
  "trace_rows": [
    "w14s1_hdr_horizon_vectors"
  ]
}
````

#### Edit R207: `crates/mr-codec/tests/vectors/manifest.json` (replace)

````
      "name": "m4_hdr_vec_floor_flag_refused",
      "trace_rows": [
        "m4_hdr_reserved_floor_flag"
````

````
      "name": "m4_hdr_vec_horizon_52_high_bit",
      "trace_rows": [
        "m4_hdr_reserved_floor_flag",
        "w14s1_hdr_horizon_vectors"
      ],
      "provisional": []
    },
    {
      "name": "m4_hdr_vec_horizon_42_high_bit",
      "trace_rows": [
        "w14s1_hdr_horizon_vectors"
      ],
      "provisional": []
    },
    {
      "name": "m4_hdr_vec_horizon_63",
      "trace_rows": [
        "w14s1_hdr_horizon_vectors"
````

#### Edit R208: `crates/mr-codec/tests/w14s1_codec.rs` (append)

````
//! W-14 stage 1's codec rows (TRACE section "W-14, stage 1: derivation and
//! record grammar (spec)"): walk 2b through `mr_codec::bip85` (spec §5c
//! *Root mode*, *Walk 2b*, and its vectors) and the horizon's high bit
//! through `mr_codec::header` and the corpus (spec §3 *Horizon*, *Reserved
//! flags*). Each test is named as its TRACE row; every vector value is the
//! spec's, as §5c prints it.
//!
//! No root is typed here as words: each is built from its published entropy
//! or draws, so the repo's letter-A scan (`fi2_scan.rs` in the CLI tests)
//! finds no phrase in this file.

use crate::fj1_codec as f;
use crate::m4_common::{MaskRows, Raw, base, dec, enc};

use bitcoin::bip32::Xpriv;
use mr_codec::bip85::{self, ChainLink, GROWN_BASE, GROWN_WINDOW, GrownMiss};
use mr_codec::header::{self, Header, PresetOnly, card_flag};
use mr_codec::layout::VERSION_BITS;
use mr_codec::root::{self, Source};
use mr_codec::seeds::{letter_of, mask_of};
use mr_codec::{Error, Network};
use sha2::{Digest, Sha256};
use std::fmt::Write as _;

/// BIP-85's test master key (bitcoin/bips `bip-0085.mediawiki`, "Test
/// vectors").
const A_BIP85_XPRV: &str = "xprv9s21ZrQH143K2LBWUUQRFXhucrQqBpKdRRxNVq2zBqsx8HVqFk2uYo8kmbaLLHRdqtQpUm98uKfu3vca1LqdGhUtyoFnCNkfmXRyPXLjbKb";

const A_VB: usize = VERSION_BITS as usize;

/// Mask {B, D}.
const A_BD: u16 = 0x5000;
/// Mask {B … H}.
const A_BH: u16 = 0x7f00;
/// Mask {B … P}.
const A_FULL: u16 = 0x7fff;

/// A letter's number, `B` = 1 … `P` = 15.
fn a_letter(c: char) -> u8 {
    c as u8 - b'A'
}

fn a_words(entropy: &[u8]) -> String {
    bip39::Mnemonic::from_entropy(entropy).unwrap().to_string()
}

/// The master key of `entropy`'s 24 words with `passphrase`, built here with
/// the `bip39` crate (not through `mr_codec`).
fn a_master(entropy: &[u8], passphrase: &str) -> Xpriv {
    let m = bip39::Mnemonic::from_entropy(entropy).unwrap();
    Xpriv::new_master(bitcoin::NetworkKind::Main, &m.to_seed(passphrase)).unwrap()
}

fn a_fp(x: &Xpriv) -> String {
    x.fingerprint(&bitcoin::secp256k1::Secp256k1::new())
        .to_string()
}

/// A zero-tail root's entropy: letter A, `mask`, 237 zero bits.
fn a_zero_tail(mask: u16) -> Vec<u8> {
    let mut e = vec![0u8; 32];
    let m = u32::from(mask) << 5; // bits 4–18 of the first 3 bytes
    e[0] = (m >> 16) as u8;
    e[1] = (m >> 8) as u8;
    e[2] = m as u8;
    e
}

/// `(letter, index, fingerprint)` of one child.
fn a_triple(l: &ChainLink) -> (char, u32, String) {
    (
        (b'A' + l.letter) as char,
        l.index,
        l.fingerprint.to_string(),
    )
}

/// Walk 2b over every letter of `mask`, B first, one `grown()` per letter.
fn a_grown_mask(x: &Xpriv, coin: u32, mask: u16) -> Vec<(char, u32, String)> {
    (1u8..=15)
        .filter(|l| (mask >> (15 - l)) & 1 == 1)
        .map(|l| a_triple(&bip85::grown(x, coin, l).unwrap()))
        .collect()
}

/// §5c's "letter index child-fingerprint" list as triples.
fn a_list(s: &str) -> Vec<(char, u32, String)> {
    s.split(", ")
        .map(|t| {
            let p: Vec<&str> = t.split(' ').collect();
            assert_eq!(p.len(), 3, "{t}");
            (
                p[0].chars().next().unwrap(),
                p[1].parse().unwrap(),
                p[2].to_owned(),
            )
        })
        .collect()
}

/// The first index from `from` whose BIP-85 24-word child has `letter`,
/// found by a scan written here from BIP-85 L117 (`bip85::bip39_entropy`,
/// the child's entropy; its letter is the top 4 bits), not by `grown`.
fn a_scan(x: &Xpriv, from: u32, letter: u8) -> u32 {
    (from..)
        .find(|&i| letter_of(&bip85::bip39_entropy(x, 24, i).unwrap()) == letter)
        .unwrap()
}

/// 5-bit symbols of a bit string (its length a multiple of 5).
fn a_symbols(bits: &str) -> Vec<u8> {
    assert_eq!(bits.len() % 5, 0);
    bits.as_bytes()
        .chunks(5)
        .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 2).unwrap())
        .collect()
}

const A_TOO_SMALL: &str = "years is refused: absent means 10, so a written horizon is 11 to 63";

// ---- walk 2b ---------------------------------------------------------------

#[test]
fn w14s1_grown_bip85_test_xprv_every_letter() {
    // Spec §5c *Walk 2b* unit vector (1).
    let x: Xpriv = A_BIP85_XPRV.parse().unwrap();
    assert_eq!(a_fp(&x), "627ef3a6");
    assert_eq!(
        a_grown_mask(&x, 0, A_FULL),
        a_list(
            "B 270052 0060911c, C 270036 2ed771e8, D 270034 e72fb294, E 270032 8c958bf0, F 270058 03efafa4, G 270030 7250b3cc, H 270033 38ef66be, I 270031 a0d9bb54, J 270038 3c9f2470, K 270076 a75fa7c0, L 270042 283cda80, M 270028 1c09d0e7, N 270075 c67542a6, O 270029 be49944c, P 270041 7b8eaf94"
        )
    );
    // M at the base itself, the inclusive edge.
    assert_eq!(
        bip85::grown(&x, 0, a_letter('M')).unwrap().index,
        GROWN_BASE
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_FULL),
        a_list(
            "B 274141 e7eabea9, C 274132 892d4063, D 274127 d0f1d045, E 274145 9b2e46b9, F 274131 f7a4008f, G 274149 fe3a3761, H 274158 86369df5, I 274155 ed4e29e2, J 274126 ce5aaa7e, K 274130 5ce290d9, L 274129 df2625b0, M 274143 0b121375, N 274150 1a241143, O 274128 c9083eff, P 274166 93932358"
        )
    );
}

#[test]
fn w14s1_grown_abandon_art_every_letter() {
    // Spec §5c *Walk 2b* unit vector (2): `abandon ×23 art`, the all-zero
    // entropy (word 24, `art`, its checksum); mask 0.
    let e = vec![0u8; 32];
    assert_eq!(a_words(&e), format!("{} art", ["abandon"; 23].join(" ")));
    assert_eq!(mask_of(&e), 0);
    let x = a_master(&e, "");
    assert_eq!(a_fp(&x), "5436d724");
    assert_eq!(
        a_grown_mask(&x, 0, A_FULL),
        a_list(
            "B 270028 df53676e, C 270040 ec4b328e, D 270035 8ad1ba40, E 270045 f3544cdf, F 270031 3e09ad09, G 270041 deff01ef, H 270033 f88023e3, I 270037 755b7b5a, J 270030 48340f78, K 270042 dce1c97a, L 270039 140ef746, M 270034 e1de554e, N 270043 de1b4a46, O 270032 2ebcf2a0, P 270081 b4c665be"
        )
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_FULL),
        a_list(
            "B 274135 9a34e2e5, C 274131 4381fa74, D 274130 15bca149, E 274149 032d9212, F 274128 bf3a994b, G 274171 3703f98a, H 274132 bb6a5a47, I 274150 3ab465be, J 274126 30fae46a, K 274158 f33d7a23, L 274127 97c4d32b, M 274133 d28eb6d0, N 274134 e2506e9a, O 274151 93dcaa30, P 274125 c4cf0002"
        )
    );
}

#[test]
fn w14s1_grown_every_letter_starts_at_base() {
    // Spec §5c *Walk 2b*: "every letter's search starts at BASE(coin)".
    let x = a_master(&a_zero_tail(A_BD), "");
    let d = a_letter('D');
    // D alone, before any B.
    let alone = bip85::grown(&x, 0, d).unwrap();
    assert_eq!(a_triple(&alone), ('D', 270045, "aad17b2f".into()));
    // B first, then D: the same D.
    let b = bip85::grown(&x, 0, a_letter('B')).unwrap();
    assert_eq!(b.index, 270081);
    let after = bip85::grown(&x, 0, d).unwrap();
    assert_eq!(a_triple(&after), a_triple(&alone));
    assert_eq!(*after.words, *alone.words);
    // The first index from the base whose child has letter D, by a scan
    // that does not call `grown`.
    assert_eq!(a_scan(&x, GROWN_BASE, d), 270045);
    // The zero-tail {B … H} root's F on coin 1: the base itself.
    let x = a_master(&a_zero_tail(A_BH), "");
    let fl = bip85::grown(&x, 1, a_letter('F')).unwrap();
    assert_eq!(fl.index, 274124);
    assert_eq!(fl.index, GROWN_BASE + GROWN_WINDOW);
    assert_eq!(fl.index, root::base(1));
}

#[test]
fn w14s1_grown_misses_spend_index() {
    // Spec §5c *Walk 2b*: "a miss spends its index". The zero-tail {B, D}
    // root, coin 0: D at 270045, B at 270081.
    let x = a_master(&a_zero_tail(A_BD), "");
    let d = a_letter('D');
    let none = |_: u32| None;
    assert_eq!(
        bip85::grown_probe(&x, 0, d, GROWN_WINDOW, &none)
            .unwrap()
            .index,
        270045
    );
    // D's next index with letter D after 270045, by the scan.
    let next = a_scan(&x, 270046, d);
    for kind in [GrownMiss::KeyInvalid, GrownMiss::MasterInvalid] {
        let miss = |i: u32| (i == 270045).then_some(kind);
        assert_eq!(
            bip85::grown_probe(&x, 0, d, GROWN_WINDOW, &miss)
                .unwrap()
                .index,
            next,
            "{kind:?}"
        );
        // A window ending at `next` finds it; one index shorter refuses T3g.
        let w = next - GROWN_BASE + 1;
        assert_eq!(
            bip85::grown_probe(&x, 0, d, w, &miss).unwrap().index,
            next,
            "{kind:?}"
        );
        let e = bip85::grown_probe(&x, 0, d, w - 1, &miss).unwrap_err();
        assert_eq!(
            e,
            Error::GrownWindowExhausted {
                root: 1,
                last: next - 1,
                letter: 'D'
            },
            "{kind:?}"
        );
        // A miss at B's index leaves D where it is.
        let at_b = |i: u32| (i == 270081).then_some(kind);
        assert_eq!(
            bip85::grown_probe(&x, 0, d, GROWN_WINDOW, &at_b)
                .unwrap()
                .index,
            270045,
            "{kind:?}"
        );
    }
}

#[test]
fn w14s1_grown_t3g_window_exhausted() {
    // Spec §5c *Walk 2b*: T3g, "root <n>'s grown window passes index
    // <b+4095> without letter <L>". The BIP-85 test xprv, coin 0: K at
    // 270076 = base + 48 is the last letter found.
    let x: Xpriv = A_BIP85_XPRV.parse().unwrap();
    let none = |_: u32| None;
    for l in 1u8..=15 {
        let full = bip85::grown(&x, 0, l).unwrap().index;
        assert_eq!(
            bip85::grown_probe(&x, 0, l, 49, &none).unwrap().index,
            full,
            "window 49, letter {l}"
        );
        let r = bip85::grown_probe(&x, 0, l, 48, &none);
        if l == a_letter('K') {
            let e = r.unwrap_err();
            assert_eq!(
                e,
                Error::GrownWindowExhausted {
                    root: 1,
                    last: 270075,
                    letter: 'K'
                }
            );
            assert_eq!(
                e.to_string(),
                "root 1's grown window passes index 270075 without letter K"
            );
        } else {
            assert_eq!(r.unwrap().index, full, "window 48, letter {l}");
        }
    }
    // Coin 1, a window of 1: B is not at 274124.
    let e = bip85::grown_probe(&x, 1, a_letter('B'), 1, &none).unwrap_err();
    assert_eq!(
        e.to_string(),
        "root 1's grown window passes index 274124 without letter B"
    );
    assert_eq!(
        e.for_root(2).to_string(),
        "root 2's grown window passes index 274124 without letter B"
    );
}

#[test]
fn w14s1_grown_g18_coin_refused() {
    // Spec §5c *Walk 2b*: G18, "coin <c> has no grown window: mr grows seeds
    // for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only".
    let x: Xpriv = A_BIP85_XPRV.parse().unwrap();
    let none = |_: u32| None;
    for c in [2u32, 3] {
        let e = bip85::grown(&x, c, a_letter('B')).unwrap_err();
        assert_eq!(e, Error::GrownCoin(c));
        assert_eq!(
            e.to_string(),
            format!(
                "coin {c} has no grown window: mr grows seeds for coin 0 (mainnet) and coin 1 (signet, testnet, regtest) only"
            )
        );
        assert_eq!(
            bip85::grown_probe(&x, c, a_letter('B'), GROWN_WINDOW, &none).unwrap_err(),
            Error::GrownCoin(c)
        );
    }
    // `Network` gives coin 0 or 1 only, so no verb meets G18.
    for (n, c) in [
        (Network::Main, 0),
        (Network::Signet, 1),
        (Network::Testnet, 1),
        (Network::Regtest, 1),
    ] {
        assert_eq!(root::coin(n), c, "{n:?}");
    }
    // A letter outside 1 … 15, or a window of 0 (plan decision, review r1
    // N4).
    let bad =
        Error::Bip85("a grown letter is B to P (1 to 15), and a window at least one index".into());
    for l in [0u8, 16] {
        assert_eq!(bip85::grown(&x, 0, l).unwrap_err(), bad, "letter {l}");
        assert_eq!(
            bip85::grown_probe(&x, 1, l, GROWN_WINDOW, &none).unwrap_err(),
            bad,
            "letter {l}"
        );
    }
    assert_eq!(
        bip85::grown_probe(&x, 0, a_letter('B'), 0, &none).unwrap_err(),
        bad
    );
}

#[test]
fn w14s1_mask_reading_bd_walk2b() {
    // Spec §5c *The letter mask*: mask {B, D} = 0x5000, entropy 0a00…00.
    let e = a_zero_tail(A_BD);
    assert_eq!(e[0], 0x0a);
    assert!(e[1..].iter().all(|b| *b == 0));
    assert_eq!(
        a_words(&e),
        format!("anxiety {} actual", ["abandon"; 22].join(" "))
    );
    let x = a_master(&e, "");
    assert_eq!(a_fp(&x), "e99e4776");
    assert_eq!(
        a_grown_mask(&x, 0, mask_of(&e)),
        a_list("B 270081 c8ebb7a4, D 270045 aad17b2f")
    );
    assert_eq!(
        a_grown_mask(&x, 1, mask_of(&e)),
        a_list("B 274150 f7df795e, D 274126 a019e1fc")
    );
}

#[test]
fn w14s1_mask_reading_b_to_h_walk2b() {
    // Spec §5c *The letter mask*: mask {B … H} = 0x7f00.
    let e = a_zero_tail(A_BH);
    assert_eq!(mask_of(&e), A_BH);
    assert_eq!(
        a_words(&e),
        format!("avocado {} awful", ["abandon"; 22].join(" "))
    );
    let x = a_master(&e, "");
    assert_eq!(a_fp(&x), "35086045");
    assert_eq!(
        a_grown_mask(&x, 0, A_BH),
        a_list(
            "B 270059 edf4d585, C 270063 3bb9a13d, D 270034 0c439bc3, E 270043 a03b7fac, F 270038 5808d2f6, G 270031 89058b16, H 270042 30683f6d"
        )
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BH),
        a_list(
            "B 274125 f3a6e61a, C 274145 d7db3e82, D 274128 73a13099, E 274140 fd0e2aee, F 274124 def5f257, G 274148 23f8adb9, H 274170 3954c284"
        )
    );
}

#[test]
fn w14s1_mask_reading_b_to_p_walk2b() {
    // Spec §5c *The letter mask*: mask {B … P} = 0x7fff.
    let e = a_zero_tail(A_FULL);
    assert_eq!(mask_of(&e), A_FULL);
    assert_eq!(
        a_words(&e),
        format!("avocado yellow {} apart", ["abandon"; 21].join(" "))
    );
    let x = a_master(&e, "");
    assert_eq!(a_fp(&x), "919d98ca");
    assert_eq!(
        a_grown_mask(&x, 0, A_FULL),
        a_list(
            "B 270058 3d5b4c4b, C 270039 5a106fc8, D 270041 73d7812a, E 270029 9733e67d, F 270037 3c41afef, G 270033 94f46238, H 270036 1ad1868d, I 270038 6e65f2b5, J 270040 b9b773af, K 270055 b5d452db, L 270034 e5f6defb, M 270028 8316751f, N 270035 3fbd5a1e, O 270032 e62342f5, P 270052 4073cda3"
        )
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_FULL),
        a_list(
            "B 274131 9deb8263, C 274158 c40b4ca1, D 274128 80f29fb0, E 274159 21a4f1ce, F 274216 421e1cb8, G 274142 5ab647fe, H 274152 0a2152b3, I 274141 3c463182, J 274147 f9bbf996, K 274130 c8b34a61, L 274138 c0b413d1, M 274126 3435835b, N 274140 923514c1, O 274124 fff7a19b, P 274132 41468f61"
        )
    );
}

/// The spec's coins draws: 237 flips, flip i = i mod 2 (T H T H …).
fn a_coins() -> String {
    (0..237)
        .map(|i| if i % 2 == 1 { 'H' } else { 'T' })
        .collect()
}

/// The spec's dice draws: 99 rolls, `123456 ×16` then `123`.
fn a_dice() -> String {
    format!("{}123", "123456".repeat(16))
}

/// The spec's pills draws: the BIP-39 English list's first 22 words.
fn a_pills() -> String {
    mr_codec::seeds::SeedLanguage::English.words()[..22].join(" ")
}

#[test]
fn w14s1_root_source_coins_walk2b() {
    // Spec §5c *Entropy for a root*, `--from coins`, mask {B, D}.
    let e = root::draws_entropy(Source::Coins, &a_coins(), A_BD).unwrap();
    let x = root::root_master(&e, "").unwrap();
    assert_eq!(a_fp(&x), "67db4865");
    assert_eq!(
        a_grown_mask(&x, 0, A_BD),
        a_list("B 270060 40e06d27, D 270032 42c7e1c0")
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BD),
        a_list("B 274186 0cb706c7, D 274155 5c29f446")
    );
}

#[test]
fn w14s1_root_source_dice_walk2b() {
    // Spec §5c *Entropy for a root*, `--from dice`, mask {B, D}: "each D as
    // fold I's chain gave it: no D lies before B's index".
    let e = root::draws_entropy(Source::Dice, &a_dice(), A_BD).unwrap();
    let x = root::root_master(&e, "").unwrap();
    assert_eq!(a_fp(&x), "432124d8");
    assert_eq!(
        a_grown_mask(&x, 0, A_BD),
        a_list("B 270035 61a31759, D 270052 16d7c917")
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BD),
        a_list("B 274127 d5576a9e, D 274162 07583433")
    );
}

#[test]
fn w14s1_root_source_pills_walk2b() {
    // Spec §5c *Entropy for a root*, `--from pills`: mask {B, D}, then the
    // same 22 draws with `--letters B,C,D,E,F,G,H`.
    let e = root::draws_entropy(Source::Pills, &a_pills(), A_BD).unwrap();
    let x = root::root_master(&e, "").unwrap();
    assert_eq!(a_fp(&x), "7a39df0e");
    assert_eq!(
        a_grown_mask(&x, 0, A_BD),
        a_list("B 270037 5c91eaeb, D 270028 a916280f")
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BD),
        a_list("B 274132 bb0aa54e, D 274129 46a4e342")
    );
    let e = root::draws_entropy(Source::Pills, &a_pills(), A_BH).unwrap();
    let x = root::root_master(&e, "").unwrap();
    assert_eq!(a_fp(&x), "128017c0");
    assert_eq!(
        a_grown_mask(&x, 0, A_BH),
        a_list(
            "B 270043 8c6cf00c, C 270051 68fff2c8, D 270041 d1308582, E 270055 5207b522, F 270039 4dce373d, G 270042 cea85f2b, H 270031 7efcf7b0"
        )
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BH),
        a_list(
            "B 274152 d572f94b, C 274144 0a307de7, D 274137 4e7eb7f3, E 274136 a05cc44f, F 274127 62241dd4, G 274138 ff780f30, H 274133 17a6f610"
        )
    );
}

#[test]
fn w14s1_root_passphrase_trezor_walk2b() {
    // Spec §5c *Passphrases*: the dice root (mask {B, D}) with `TREZOR`.
    let e = root::draws_entropy(Source::Dice, &a_dice(), A_BD).unwrap();
    let x = root::root_master(&e, "TREZOR").unwrap();
    assert_eq!(a_fp(&x), "a80f1dc9");
    assert_eq!(
        a_grown_mask(&x, 0, A_BD),
        a_list("B 270036 73577dbe, D 270028 7516dd09")
    );
    assert_eq!(
        a_grown_mask(&x, 1, A_BD),
        a_list("B 274145 c65831a8, D 274129 f8de7d15")
    );
}

// ---- the horizon's high bit ------------------------------------------------

#[test]
fn w14s1_hdr_horizon_six_bits() {
    // Spec §3 *Horizon*: "its 5 low bits are written first, as before, then
    // its high bit".
    for y in 11u8..=63 {
        let h = Header {
            horizon: Some(y),
            ..base()
        };
        let s = enc(&h).to_bit_string();
        // After the version and the 8 card flags.
        let six = &s[A_VB + 8..A_VB + 14];
        assert_eq!(six, format!("{:05b}{}", y & 31, y >> 5), "{y}");
        assert_eq!(
            dec(&enc(&h).to_symbols()).unwrap().header.horizon,
            Some(y),
            "{y}"
        );
        if y <= 31 {
            // Fold I's 6 bits: y in 5 bits, then the floor flag 0.
            assert_eq!(six, format!("{y:05b}0"), "{y}");
        }
    }
    let e = Header {
        horizon: Some(64),
        ..base()
    }
    .encode(&MaskRows)
    .unwrap_err();
    assert_eq!(
        e,
        Error::HeaderEncode("horizon 64 does not fit 6 bits".into())
    );
    assert!(
        e.to_string().contains("horizon 64 does not fit 6 bits"),
        "{e}"
    );
}

#[test]
fn w14s1_hdr_horizon_too_small_after_high_bit() {
    // Spec §3 *Horizon*: "a value of 0 … 10 is refused, once both parts are
    // read".
    for y in [0u64, 10] {
        let raw = Raw {
            horizon: Some((y, false)),
            ..Raw::default()
        };
        let e = raw.decode().unwrap_err();
        assert_eq!(e, Error::HorizonTooSmall(y as u8));
        assert_eq!(e.to_string(), format!("a horizon of {y} {A_TOO_SMALL}"));
        let raw = Raw {
            horizon: Some((y, true)),
            ..Raw::default()
        };
        assert_eq!(
            raw.decode().unwrap().header.horizon,
            Some(y as u8 + 32),
            "{y} with the high bit"
        );
    }
    // Version 0 and only the horizon flag set.
    let head = format!(
        "{}{}",
        "0".repeat(A_VB),
        (0..8)
            .map(|i| if i == card_flag::HORIZON { '1' } else { '0' })
            .collect::<String>()
    );
    // 3 symbols: cut inside the 5 low bits, whatever its 4 bits of them hold.
    for low4 in 0..16u8 {
        let bits = format!("{head}{low4:04b}");
        assert_eq!(bits.len(), 15);
        let e = dec(&a_symbols(&bits)).unwrap_err();
        assert_eq!(e, Error::HeaderTruncated("horizon"), "{bits}");
        assert_eq!(
            e.to_string(),
            "the card header ends inside its horizon field"
        );
    }
    // 4 symbols: 5 low bits 10 and the 4 bits after them 0 (the first of
    // them the high bit, 0): a horizon of 10.
    let bits = format!("{head}010100000");
    assert_eq!(bits.len(), 20);
    let e = dec(&a_symbols(&bits)).unwrap_err();
    assert_eq!(e, Error::HorizonTooSmall(10));
    assert_eq!(e.to_string(), format!("a horizon of 10 {A_TOO_SMALL}"));
}

#[test]
fn w14s1_hdr_no_floor_refusal() {
    // Spec §3 *Reserved flags*: the bit after the horizon's 5 low bits is
    // the horizon's high bit; "No refusal reads it".
    let raw = Raw {
        horizon: Some((20, true)),
        ..Raw::default()
    };
    assert_eq!(raw.decode().unwrap().header.horizon, Some(52));
    // Canonical rule 1 refuses only both link flags: the bit set on a
    // successor and an addendum decodes as horizon 52; on N, a first card
    // with no epoch axis, the header decodes and the payload's horizon rule
    // refuses it, the bit set as clear.
    let mut s = f::spec("N");
    s.horizon = Some(20);
    let clear = s.decode(&f::payloads("N")).unwrap_err();
    assert_eq!(clear, Error::HorizonNoEpochAxis);
    s.floor = true;
    assert_eq!(s.decode(&f::payloads("N")).unwrap_err(), clear);
    for n in ["S", "A"] {
        let mut s = f::spec(n);
        s.horizon = Some(20);
        s.floor = true;
        assert_eq!(
            s.decode(&f::payloads(n))
                .unwrap_or_else(|e| panic!("{n}: {e}"))
                .header
                .horizon,
            Some(52),
            "{n}"
        );
    }
    let mut s = f::spec("S");
    s.addendum_flag = Some(true);
    s.horizon = Some(20);
    s.floor = true;
    f::refused(
        s.decode(&f::payloads("S")),
        Error::SuccessorAndAddendum,
        "malformed: the successor and addendum flags are both set",
    );
    // The horizon is outside the set id's preimage: horizon 52 and horizon
    // 20 give one set id, two digests.
    let card = |high: bool| {
        let mut s = f::spec("S");
        s.horizon = Some(20);
        s.floor = high;
        s.decode(&f::payloads("S")).unwrap()
    };
    let (c20, c52) = (card(false), card(true));
    assert_eq!(c20.header.horizon, Some(20));
    assert_eq!(c52.header.horizon, Some(52));
    assert_eq!(c52.set_id(), c20.set_id());
    assert_ne!(c52.digest(), c20.digest());
}

#[test]
fn w14s1_hdr_horizon_vectors() {
    // Spec §3 *Horizon*: "a valid card of horizon 52 (before W-14 stage 1
    // the floor-flag vector, refused as malformed)"; 42 and 63 decoded; 10
    // refused.
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vectors");
    let read = |n: &str| -> serde_json::Value {
        serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{n}.json"))).unwrap())
            .unwrap()
    };
    let decode = |n: &str| {
        let syms: Vec<u8> = read(n)["symbols"]
            .as_str()
            .unwrap()
            .chars()
            .map(|c| mr_codec::codex32::ALPHABET.find(c).unwrap() as u8)
            .collect();
        header::decode(&syms, &PresetOnly)
    };
    for (n, y) in [
        ("m4_hdr_vec_horizon_52_high_bit", 52u8),
        ("m4_hdr_vec_horizon_42_high_bit", 42),
        ("m4_hdr_vec_horizon_63", 63),
    ] {
        assert_eq!(decode(n).unwrap().header.horizon, Some(y), "{n}");
        assert_eq!(read(n)["decode"]["ok"], true, "{n}");
        assert_eq!(read(n)["decode"]["header"]["horizon"], y, "{n}");
    }
    let n = "m4_hdr_vec_horizon_10_refused";
    let e = decode(n).unwrap_err();
    assert_eq!(e, Error::HorizonTooSmall(10));
    let text = format!("a horizon of 10 {A_TOO_SMALL}");
    assert_eq!(e.to_string(), text);
    assert_eq!(read(n)["decode"]["refusal"], text.as_str());
    // The manifest names these four and no floor-flag vector; so does the
    // corpus the build writes.
    let manifest = read("manifest");
    let names: Vec<&str> = manifest["vectors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v["name"].as_str().unwrap())
        .collect();
    let built: Vec<&str> = mr_codec::corpus_m4::vectors()
        .iter()
        .map(|v| v.name)
        .collect();
    for n in [
        "m4_hdr_vec_horizon_52_high_bit",
        "m4_hdr_vec_horizon_42_high_bit",
        "m4_hdr_vec_horizon_63",
        "m4_hdr_vec_horizon_10_refused",
    ] {
        assert!(names.contains(&n), "manifest lacks {n}");
        assert!(built.contains(&n), "corpus_m4 lacks {n}");
    }
    assert!(!names.contains(&"m4_hdr_vec_floor_flag_refused"));
    assert!(!built.contains(&"m4_hdr_vec_floor_flag_refused"));
}

#[test]
fn w14s1_hdr_cards_unchanged_at_31_or_less() {
    // Spec §3 *Horizon*: "a value of 31 or less writes the same 6 bits as
    // before W-14 (high bit 0), so no card made before changes". Every file
    // of the corpus but the four horizon vectors, the floor-flag vector, the
    // manifest and the two identity files (walk 2b's) is byte-identical to
    // its file at the base `96fcc847` (spec PR 112).
    const EXCEPT: [&str; 8] = [
        "m4_hdr_vec_horizon_52_high_bit.json",
        "m4_hdr_vec_horizon_42_high_bit.json",
        "m4_hdr_vec_horizon_63.json",
        "m4_hdr_vec_horizon_10_refused.json",
        "m4_hdr_vec_floor_flag_refused.json",
        "manifest.json",
        "fold_i_identity.json",
        "fold_j1_identity.json",
    ];
    // Measured at the base with `git show 96fcc847:<path>` over every file
    // `git ls-tree --name-only 96fcc847 crates/mr-codec/tests/vectors/`
    // lists but EXCEPT (435 files), sorted by name, each hashed as
    // `name + "\n" + bytes` in turn (plan decision, review r1 M6).
    const BASE: &str = "1cf99298a4d45e3d769c4802db383509488255c52ac04f18676ebfb04d23aadb";
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/vectors");
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| !EXCEPT.contains(&n.as_str()))
        .collect();
    names.sort();
    assert_eq!(names.len(), 435);
    let mut h = Sha256::new();
    for n in &names {
        h.update(n.as_bytes());
        h.update(b"\n");
        h.update(std::fs::read(dir.join(n)).unwrap());
    }
    let got = h.finalize().iter().fold(String::new(), |mut t, b| {
        let _ = write!(t, "{b:02x}");
        t
    });
    assert_eq!(got, BASE);
    for n in &EXCEPT[..4] {
        assert!(dir.join(n).is_file(), "{n} is missing");
    }
    assert!(
        !dir.join(EXCEPT[4]).exists(),
        "the floor-flag vector is back"
    );
}
````

#### Edit R209: `design/w14-tools/stage1steps.py` (append)

````
#!/usr/bin/env python3
# W-14 stage 1 build: the GREEN steps' checker (plan
# design/PLAN_build_w14-stage1.md, §5; step 1 writes it).
#
# Usage, from the root of the build's tree, after a step's nextest run:
#   python3 design/w14-tools/stage1steps.py <S> target/gate/<S>.log
# <S> is the step's letter (W, H, C, P or L). It reads the plan's §4.3
# table (one line per test the build writes or changes, its home step) and
# the run's log, and prints, in this order: the rows homed at or before <S>
# that fail; the failing tests the table does not hold; how many rows homed
# after <S> fail; the table's rows that did not run; then "step-ok" when the
# first, second and fourth are "none", else "step-FAIL". A test is matched
# by its function name (the last `::` part of nextest's name).
#
# What it does not cover: whether a row checks its rule (§4.3's Kills
# column, measured by the plan's author, says what each row catches); a
# test that passes by accident at an earlier step than its home is not
# reported (only a failure at or after its home is).
import re
import sys

ORDER = "WHCPL"


def main():
    s, log = sys.argv[1], sys.argv[2]
    if s not in ORDER:
        sys.exit("stage1steps: the step letter is one of " + ", ".join(ORDER))
    t = open("design/PLAN_build_w14-stage1.md", encoding="utf-8").read()
    t = t[t.index("\n| Row | File | Home | Kills |\n|---") + 1:]
    t = t[: t.index("\n\n")]
    home = dict(re.findall(r"^\| `([a-z][a-z0-9_]+)` \| `[A-Za-z0-9_./-]+\.rs` \| ([WHCPL]) \|", t, re.M))
    lines = open(log, encoding="utf-8").read().splitlines()
    name = lambda l: re.sub(r".*\) ", "", l).strip().split("::")[-1]
    fails = {name(l) for l in lines if re.match(r"^ +FAIL \[", l)}
    ran = {name(l) for l in lines if re.match(r"^ +(PASS|FAIL) \[", l)}
    bad_old = sorted(f for f in fails if f in home and ORDER.index(home[f]) <= ORDER.index(s))
    other = sorted(f for f in fails if f not in home)
    later = sorted(f for f in fails if f in home and ORDER.index(home[f]) > ORDER.index(s))
    missing = sorted(r for r in home if r not in ran)
    print("rows homed at or before", s, "that fail:", bad_old or "none")
    print("other failing tests:", other or "none")
    print("later rows failing:", len(later))
    print("rows that did not run:", missing or "none")
    print("step-ok" if not bad_old and not other and not missing else "step-FAIL")


if __name__ == "__main__":
    main()
````

