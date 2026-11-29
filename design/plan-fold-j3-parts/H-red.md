#### Section H's RED blocks (R900 to R919): AT48, the older-epoch line and "E and S"

R900 appends section H's helpers to `crates/mr-cli/tests/fj3_common/mod.rs`
(each `h_`-prefixed, each with a `///` line naming its rows); R901 to R919
append one row each to `crates/mr-cli/tests/fj3_at47.rs`: the 15 TRACE rows
the row table gives section H (R901 to R915), then four new rows (R916 to
R919: `fj3_at48_time_and_both_forms`, `fj3_at48_chain_cards_order`,
`fj3_at48_older_epoch_once`, `fj3_at48_r_empty_destroyed_rerun`; their
TRACE rows are in `H-planowned.md`). All 19 are homed at step H. No E
block: section H measured no row of its own false (*Deferred minors* in
`H-green.md`: r2 M-4 and r4 N-1 were measured and their rows stand).

Every row fails at RED: each asserts exit 0 on a `mr lost-or-stolen` run
(at RED clap's "unrecognized subcommand", exit 2) before any other leg,
except `fj3_held_hot_seat`'s last leg (exit 2 with the `--held` value
refusal's text, which clap's text is not). Every expected text is a literal
from the row's TRACE text with `<x>` filled from the fixtures (digests,
strings, display ids and plates from `Made`); every printed command is run
from the run's own output (`h_fill`: the one backtick pair, split by
`shell_words`, E, S, H, T, THEIR_SEEDS and KIT_PLATES filled as the row
says, KIT_SEAT_CHECKS left out).

Lines other steps print, pinned here as TRACE quotes them: AT38 (step O) in
`fj3_od_at48_reads_e_s`, `fj3_od_at43_compromised_older_epoch`,
`fj3_om_at43_not_compromised_older_epoch` and
`fj3_compute_renumbered_shape`; AT41 and AT46 (step O) in
`fj3_at48_r_empty`; AT43's lines (step G) in the three `fj3_od_at43_*` /
`fj3_om_*` rows, `fj3_od_e_s_past_slot_end`, `fj3_at48_not_gone` and
`fj3_at48_r_empty_destroyed_rerun`; AT47's `next:` and `seat @0: ` (step S)
in `fj3_at48_text` and `fj3_od_at43_reads_e_s`.

#### Edit R900: `crates/mr-cli/tests/fj3_common/mod.rs` (append)
````rust

// ---- section H's helpers (plan step 1, section H) --------------------------

/// Rows `fj3_at48_*`, `fj3_held_hot_seat`, `fj3_held_binds_by_seed`,
/// `fj3_compute_renumbered_shape` (section H): stdout's AT48 lines (spec
/// §5f *AT48*: each starts "you cannot sweep " or "you can sweep every
/// deposit to ").
pub fn h_at48_lines(o: &Output) -> Vec<String> {
    out_lines(o)
        .into_iter()
        .filter(|l| {
            l.starts_with("you cannot sweep ") || l.starts_with("you can sweep every deposit to ")
        })
        .collect()
}

/// Rows of section H: the index of the stdout line that is exactly `line`
/// (it must occur once).
pub fn h_at(o: &Output, line: &str) -> usize {
    let ls = out_lines(o);
    let at: Vec<usize> = (0..ls.len()).filter(|&i| ls[i] == line).collect();
    assert_eq!(
        at.len(),
        1,
        "the line {line:?} occurs {} times in:\n{}",
        at.len(),
        out(o)
    );
    at[0]
}

/// Rows of section H: the index of the one stdout line that starts with
/// `prefix` (it must occur once).
pub fn h_at_prefix(o: &Output, prefix: &str) -> usize {
    let ls = out_lines(o);
    let at: Vec<usize> = (0..ls.len())
        .filter(|&i| ls[i].starts_with(prefix))
        .collect();
    assert_eq!(
        at.len(),
        1,
        "lines starting {prefix:?}: {} in:\n{}",
        at.len(),
        out(o)
    );
    at[0]
}

/// Rows of section H: how many stdout lines start with `prefix`.
pub fn h_count(o: &Output, prefix: &str) -> usize {
    out_lines(o)
        .iter()
        .filter(|l| l.starts_with(prefix))
        .count()
}

/// Rows of section H: asserts the stdout line indices `at` are ascending
/// (the lines print in that order).
pub fn h_in_order(o: &Output, at: &[usize]) {
    assert!(
        at.windows(2).all(|w| w[0] < w[1]),
        "lines out of order {at:?} in:\n{}",
        out(o)
    );
}

/// Rows of section H ("run what you print"): the `mr member` command
/// inside `line`'s one backtick pair, split by `fj1_common::shell_words`,
/// `mr` dropped, filled as the rows say: `E` and `S` the epoch `e` and slot
/// `s`, `H` the height `h`, `T` the tip's time T, `THEIR_SEEDS` the values
/// `seeds` (one argument each), `KIT_PLATES` the values `plates` (one
/// argument each; `None`: `--keys` and `KIT_PLATES` left out), and
/// `KIT_SEAT_CHECKS` left out (no row of section H gives one).
pub fn h_fill(
    line: &str,
    e: u64,
    s: usize,
    h: i64,
    seeds: &[String],
    plates: Option<&[String]>,
) -> Vec<String> {
    let spans = v_spans(line);
    assert_eq!(spans.len(), 1, "one backtick pair in {line:?}");
    let w = crate::fj1_common::shell_words(&spans[0]);
    assert_eq!(w.first().map(String::as_str), Some("mr"), "{line}");
    let mut a = Vec::new();
    for x in &w[1..] {
        match x.as_str() {
            "E" => a.push(e.to_string()),
            "S" => a.push(s.to_string()),
            "H" => a.push(h.to_string()),
            "T" => a.push(T.to_string()),
            "THEIR_SEEDS" => a.extend(seeds.iter().cloned()),
            "--keys" if plates.is_none() => {}
            "KIT_PLATES" => a.extend(plates.unwrap_or_default().iter().cloned()),
            "KIT_SEAT_CHECKS" => {}
            _ => a.push(x.clone()),
        }
    }
    a
}

/// Rows of section H: [`h_fill`]'s command run (`mr` with those
/// arguments); the output, unchecked.
pub fn h_run(
    line: &str,
    e: u64,
    s: usize,
    h: i64,
    seeds: &[String],
    plates: Option<&[String]>,
) -> Output {
    mr(&h_fill(line, e, s, h, seeds, plates))
}

/// Rows of section H: asserts some line of `o` (stdout or stderr), its
/// leading spaces dropped, is exactly `line` (`member --for-spend`'s path
/// list indents its lines).
pub fn h_has_trimmed(o: &Output, line: &str) {
    let t = all(o);
    assert!(
        t.lines().any(|l| l.trim_start() == line),
        "no line {line:?} in:\n{t}"
    );
}

/// Rows of section H: asserts some line of `o`, its leading spaces
/// dropped, starts with `prefix`.
pub fn h_has_trimmed_prefix(o: &Output, prefix: &str) {
    let t = all(o);
    assert!(
        t.lines().any(|l| l.trim_start().starts_with(prefix)),
        "no line starting {prefix:?} in:\n{t}"
    );
}

/// Rows of section H: asserts no line of `o`, its leading spaces dropped,
/// starts with `prefix`.
pub fn h_no_trimmed_prefix(o: &Output, prefix: &str) {
    let t = all(o);
    assert!(
        !t.lines().any(|l| l.trim_start().starts_with(prefix)),
        "a line starts {prefix:?} in:\n{t}"
    );
}

/// Rows of section H: the destination rule's first line on stderr, as a
/// `member --for-spend --compromised` run prints it, and no "migrate on
/// spend" line (review r3 I-4).
pub fn h_compromised_member_run(o: &Output) {
    crate::fj1_common::holds(
        &err(o),
        "destination (§7a): never a member of a compromised card",
    );
    h_no_trimmed_prefix(o, "migrate on spend");
}

/// Rows of section H: a plain `member --for-spend` run's "migrate on
/// spend" line, and no destination rule (review r3 I-4; J3-OPEN-R3 Q1,
/// option B).
pub fn h_plain_member_run(o: &Output) {
    h_has_trimmed_prefix(o, "migrate on spend");
    crate::fj1_common::lacks(&all(o), "destination (§7a)");
}

/// Rows `fj3_at48_time_and_both_forms` (section H): fixture TL's two
/// blocks: shape 0 C's path a relative time lock, `older(4211179)` (the
/// time flag and 16,875 units of 512 s: 100 days); shape 1 C's path a
/// height lock and a block lock, member (0, 0)'s lock height 1,001,000.
pub const H_TL_BLOCKS: [&str; 2] = [
    "wsh(or_d(pk(@0),and_v(v:pk(@1),older(4211179))))",
    "template wsh(or_d(pk(@0),and_v(v:pk(@1),and_v(v:after(1001000),older(52560)))))\nslots none\ndelta-blocks 52560",
];

/// Fixture TL (section H; row `fj3_at48_time_and_both_forms`):
/// `--seat-map B,C`, records B0r0 and C1r0, roles alice creator B and
/// bob heir C, over [`H_TL_BLOCKS`].
pub fn h_tl() -> Made {
    let mut a = s(&[
        "--shapes",
        &shapes(&H_TL_BLOCKS),
        "--seat-map",
        "B,C",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0)]);
    a.extend(roles(&N2_ROLES));
    create(&a)
}

/// Row `fj3_at48_chain_cards_order` (section H): card `m` as a printed
/// flag's value (TRACE: "printed as §5d prints a flag's value (one
/// double-quoted value when the card has several strings)").
pub fn h_value(m: &Made) -> String {
    match m.strings.as_slice() {
        [one] => one.clone(),
        v => format!("\"{}\"", v.join(" ")),
    }
}
````

Row `fj3_at48_text`.

#### Edit R901: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_text() {
    let hn = hn();
    let o = los_on(&[&hn], "hot --held @1");
    exit(&o, 0);
    let line = format!(
        "you can sweep every deposit to shape 1 older than 52560 blocks now with the seeds you hold, by its D path, and each younger deposit once it is 52560 blocks old: sweep with `mr member {} --network testnet --shape 1 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`. With B as well (from their holders or the estate), you can sweep all of it now by its B path.",
        hn.strings.join(" ")
    );
    let at = h_at(&o, &line);
    // AT47 prints, then AT48 (spec §5f *The triage*, item 10).
    let next = h_at(&o, "next:");
    let gloss = h_at_prefix(
        &o,
        "E and S: the epoch and slot of a member that holds funds",
    );
    h_in_order(&o, &[next, at, gloss]);
    assert_eq!(
        gloss,
        at + 1,
        "the gloss line follows the AT48 line:\n{}",
        out(&o)
    );
    assert_eq!(h_at48_lines(&o), vec![line], "one AT48 line:\n{}", out(&o));
}
````

Row `fj3_at48_member_runs`.

#### Edit R902: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_member_runs() {
    let hn = hn();
    let o = los_on(&[&hn], "hot --held @1");
    exit(&o, 0);
    let line = h_at48_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("you can sweep every deposit to shape 1 "))
        .unwrap_or_else(|| panic!("no AT48 line for shape 1 in:\n{}", out(&o)));
    let m = h_run(
        &line,
        0,
        0,
        H,
        &[words('D', 1)],
        Some(&[hn.plate(0), hn.plate(2)]),
    );
    exit(&m, 0);
    h_has_trimmed_prefix(&m, "path @1: your seeds sign it");
    h_compromised_member_run(&m);
}
````

Row `fj3_at48_shortfall`.

#### Edit R903: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_shortfall() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held none");
    exit(&o, 0);
    assert_eq!(
        h_at48_lines(&o),
        vec!["you cannot sweep shape 0 now with the seeds you hold. With B and C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path.".to_owned()],
        "{}",
        out(&o)
    );
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    // F, a thief's key, is never suggested.
    assert_eq!(
        h_at48_lines(&o),
        vec!["you cannot sweep shape 0 now with the seeds you hold. With C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path.".to_owned()],
        "{}",
        out(&o)
    );
}
````

Row `fj3_at48_no_path`.

#### Edit R904: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_no_path() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @2");
    exit(&o, 0);
    assert_eq!(
        h_at48_lines(&o),
        vec!["you cannot sweep shape 0 now with the seeds you hold. With B or C as well (from their holders or the estate), you can sweep it now by its 2 of {B, C, F} path.".to_owned()],
        "{}",
        out(&o)
    );
    let s1p = s1p(&n1p());
    let o = los_on(&[&s1p], "ms1@0 --held none");
    exit(&o, 0);
    assert_eq!(
        h_at48_lines(&o),
        vec!["you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.".to_owned()],
        "{}",
        out(&o)
    );
    // No line printed the `mr member` command, so no "E and S" line (§5f
    // *AT48*: "After the first line that printed the `mr member` command").
    assert_eq!(h_count(&o, "E and S: "), 0, "{}", out(&o));
}
````

Row `fj3_at48_r_empty`.

#### Edit R905: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_r_empty() {
    let n = n();
    let s_card = s_(&n);
    let id_n0 = ids(&n)[0].clone();
    let o = los_on(&[&n, &s_card], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(
        h_count(&o, "next:"),
        0,
        "<R> is empty: no AT47:\n{}",
        out(&o)
    );
    assert_eq!(
        h_at48_lines(&o),
        vec![format!(
            "you cannot sweep shape 0 of card {} now with the seeds you hold. With C as well (from their holders or the estate), you can sweep it now by its 2 of {{B, C, F}} path.",
            n.digest
        )],
        "{}",
        out(&o)
    );
    h_at(
        &o,
        &format!(
            "Treat as stolen (recommended): take no address from shapes {id_n0} and sweep in the order above; no seat of the live chain uses the ms1 plate of F, so no successor is needed"
        ),
    );
    h_at(
        &o,
        &format!(
            "journal: DATE: the ms1 plate of F reported missing or taken; treated as stolen (or: not treated as stolen, because REASON); shapes {id_n0} stopped"
        ),
    );
    let warning = format!(
        "warning: card {} is retired: `ms1@2` names its seat @2's seed, F; the live chain's seat @2 is now H: if what you name is H's, run this again with the live card {} as the card and this one with `--card`",
        n.digest, s_card.digest
    );
    has_line(&err(&o), &warning);
    lacks(&err(&o), "`--held @0`");
    // Run what you print: the live card as the card, this one with `--card`.
    let o = los_on(&[&s_card, &n], "ms1@2 --held @0");
    exit(&o, 0);
    lacks(&err(&o), "is retired");
    let at41 = h_at_prefix(&o, "Treat as stolen (recommended): ");
    assert!(
        out_lines(&o)[at41].ends_with("then make a successor replacing seats @2"),
        "{}",
        out(&o)
    );
    let o = los_on(
        &[&n, &s_card],
        "--destroyed ms1@2 --destroyed signer@2 --held @0",
    );
    exit(&o, 0);
    lacks(&out(&o), "then make a successor");
    let e = err_lines(&o);
    let w2 = warning.replace("`ms1@2`", "`signer@2`");
    let a = e
        .iter()
        .position(|l| *l == warning)
        .unwrap_or_else(|| panic!("no {warning:?} in:\n{}", err(&o)));
    let b = e
        .iter()
        .position(|l| *l == w2)
        .unwrap_or_else(|| panic!("no {w2:?} in:\n{}", err(&o)));
    assert!(a < b, "the `ms1@2` warning first:\n{}", err(&o));
}
````

Row `fj3_at48_not_gone`.

#### Edit R906: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_not_gone() {
    let n = n();
    let o = los_on(
        &[&n],
        "ms1@2 --destroyed ms1@1 --destroyed signer@1 --held @0",
    );
    exit(&o, 0);
    assert_eq!(
        h_at48_lines(&o),
        vec!["you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.".to_owned()],
        "{}",
        out(&o)
    );
    lacks(&out(&o), "C as well");
    h_at(
        &o,
        "seat @1 (letter C): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made C, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds C, on a signer or its own ms1 plate, runs this again adding `--held @1`, and C is not gone",
    );
}
````

Row `fj3_at48_member_no_plates`.

#### Edit R907: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_member_no_plates() {
    let n = n();
    let o = los_on(&[&n], "signer@0 ms1@0 --held @1,@2");
    exit(&o, 0);
    let line = h_at48_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("you can sweep every deposit to shape 1 older than 52560 blocks now with the seeds you hold, by its C path, "))
        .unwrap_or_else(|| panic!("no first-form AT48 line for shape 1 in:\n{}", out(&o)));
    let (b, c, f) = (words('B', 0), words('C', 1), words('F', 2));
    let m = h_run(&line, 0, 0, H, &[b, c.clone(), f.clone()], None);
    exit(&m, 0);
    h_has_trimmed(&m, "path @0: your seeds sign it; open now");
    h_compromised_member_run(&m);
    let m = h_run(&line, 0, 0, H, &[c.clone(), f.clone()], Some(&[n.plate(0)]));
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 328 days after each UTXO confirms",
    );
    let m = h_run(&line, 0, 0, H, &[c, f], None);
    exit(&m, 1);
    holds(&err(&m), "seat @0, letter B: no seed and no plate given");
}
````

Row `fj3_held_hot_seat`.

#### Edit R908: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_held_hot_seat() {
    let hs = hs();
    let shape1 = |o: &std::process::Output| {
        h_at48_lines(o)
            .into_iter()
            .filter(|l| {
                l.starts_with("you cannot sweep shape 1 ")
                    || l.starts_with("you can sweep every deposit to shape 1 ")
            })
            .collect::<Vec<String>>()
    };
    // The held hot seat signs shape 1's X path now.
    let o = los_on(&[&hs], "hot --held @2");
    exit(&o, 0);
    assert!(shape1(&o).is_empty(), "{}", out(&o));
    // B signs shape 1's B path now.
    let o = los_on(&[&hs], "hot --held @0,@1");
    exit(&o, 0);
    assert!(shape1(&o).is_empty(), "{}", out(&o));
    let o = los_on(&[&hs], "hot --held E");
    v_refused(
        &o,
        2,
        "`--held E`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
    );
    // `--held @<h>` counts only on a card whose hot entry is the positional
    // card's child (J3 plan review r1 L I-2, row 2): HN with `--card <HN1>`,
    // `ms1@0 --held @2` (HN1's hot child is another).
    let hn = hn();
    let hn1 = hn1(&hn);
    let o = los_on(&[&hn, &hn1], "ms1@0 --held @2");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!(
            "you cannot sweep shape 1 of card {} now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.",
            hn1.digest
        ),
    );
}
````

Row `fj3_held_binds_by_seed`.

#### Edit R909: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_held_binds_by_seed() {
    let n = n();
    let s_card = s_(&n);
    let o = los_on(&[&s_card, &n], "ms1@0 --held @2");
    exit(&o, 0);
    h_at(
        &o,
        &format!(
            "you cannot sweep shape 0 of card {} now with the seeds you hold. With C and F as well (from their holders or the estate), you can sweep it now by its 2 of {{B, C, F}} path.",
            n.digest
        ),
    );
    let s0: Vec<String> = h_at48_lines(&o)
        .into_iter()
        .filter(|l| {
            l.starts_with(&format!(
                "you cannot sweep shape 0 of card {} ",
                s_card.digest
            )) || l.starts_with(&format!(
                "you can sweep every deposit to shape 0 of card {} ",
                s_card.digest
            ))
        })
        .collect();
    assert_eq!(s0.len(), 1, "one AT48 line for S's shape 0:\n{}", out(&o));
    assert!(!s0[0].contains('F'), "S's line names F:\n{}", out(&o));
}
````

Row `fj3_od_at48_reads_e_s`.

#### Edit R910: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_od_at48_reads_e_s() {
    let od = od();
    let strings = od.strings.join(" ");
    let o = los_on(&[&od], "signer@0 --held @1");
    exit(&o, 0);
    h_at(
        &o,
        "EMERGENCY. Whoever holds the signer holding B can spend shape 0 now without anyone else: B alone meets its threshold. Sweep shape 0 first.",
    );
    let line = format!(
        "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member {strings} --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."
    );
    let at = h_at(&o, &line);
    let older = h_at(
        &o,
        &format!(
            "a deposit at another epoch may open sooner or later: run `mr member {strings} --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths"
        ),
    );
    assert_eq!(older, at + 1, "{}", out(&o));
    let gloss = h_at_prefix(&o, "E and S: ");
    assert_eq!(gloss, older + 1, "{}", out(&o));
    assert!(
        out_lines(&o)[gloss].ends_with("never to a card this run names in its sweep order"),
        "{}",
        out(&o)
    );
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
    lacks(&out(&o), "as well");
    lacks(&out(&o), "No path of it opens");
    // Member (1, 0)'s lock equal to the tip is reached: e_0 = 2.
    let mut a = los_args(&[&od], "signer@0 --held @1");
    a.extend(s(&[
        "--network",
        "testnet",
        "--height",
        "1051560",
        "--time",
        &T.to_string(),
    ]));
    let o2 = los_raw(&a);
    exit(&o2, 0);
    let l2 = h_at48_lines(&o2);
    assert_eq!(l2.len(), 1, "{}", out(&o2));
    holds(&l2[0], "Its C path opens to you at height 1,104,120");
    let plate = [od.plate(0)];
    let m = h_run(&line, 1, 0, H, &[words('C', 1)], Some(&plate));
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 2031-02-02 (322 days)",
    );
    h_compromised_member_run(&m);
    let m = h_run(&line, 0, 0, H, &[words('C', 1)], Some(&plate));
    exit(&m, 0);
    h_has_trimmed(&m, "path @1: your seeds sign it; open now");
    h_compromised_member_run(&m);
}
````

Row `fj3_od_at43_reads_e_s`.

#### Edit R911: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_od_at43_reads_e_s() {
    let od = od();
    let strings = od.strings.join(" ");
    let o = los_on(&[&od], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    exit(&o, 0);
    assert_eq!(h_count(&o, "EMERGENCY"), 0, "{}", out(&o));
    assert_eq!(h_count(&o, "Not an emergency"), 0, "{}", out(&o));
    let frozen = h_at(
        &o,
        "shape 0: frozen until height 1,051,560, then spendable by C (its C path)",
    );
    let older_line = format!(
        "a deposit at another epoch may open sooner or later: run `mr member {strings} --network testnet --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths"
    );
    let older = h_at(&o, &older_line);
    let gloss = h_at_prefix(&o, "E and S: ");
    let succ = h_at(&o, "then make a successor replacing seats @0");
    let gone = h_at(
        &o,
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
    );
    h_in_order(&o, &[frozen, older, gloss, succ, gone]);
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
    assert_eq!(h_count(&o, "sweep shape 0"), 0, "{}", out(&o));
    lacks(&out(&o), "still spendable now");
    // AT47 follows with <R> = @0.
    let next = h_at(&o, "next:");
    let seat0 = h_at_prefix(&o, "seat @0: ");
    h_in_order(&o, &[gone, next, seat0]);
    assert_eq!(h_count(&o, "seat @1: "), 0, "{}", out(&o));
    let m = h_run(&older_line, 0, 0, H, &[words('C', 1)], Some(&[od.plate(0)]));
    exit(&m, 0);
    h_has_trimmed(&m, "path @1: your seeds sign it; open now");
    h_has_trimmed_prefix(&m, "migrate on spend");
}
````

Row `fj3_od_at43_compromised_older_epoch`.

#### Edit R912: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_od_at43_compromised_older_epoch() {
    let od = od();
    let strings = od.strings.join(" ");
    let o = los_on(
        &[&od],
        "signer@1 --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    h_at(&o, "you hold seats @1");
    h_at(
        &o,
        "EMERGENCY. Whoever holds the signer holding C can spend shape 0 now without anyone else: C alone meets its threshold. Sweep shape 0 first.",
    );
    let frozen = h_at(
        &o,
        "shape 0: frozen until height 1,051,560, then spendable by C (its C path)",
    );
    let older_line = format!(
        "a deposit at another epoch may open sooner or later: run `mr member {strings} --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths"
    );
    let older = h_at(&o, &older_line);
    let gloss = h_at_prefix(&o, "E and S: ");
    assert!(
        out_lines(&o)[gloss].ends_with("never to a card this run names in its sweep order"),
        "{}",
        out(&o)
    );
    let succ = h_at(&o, "then make a successor replacing seats @0");
    let gone = h_at(
        &o,
        "seat @0 (letter B): counted as gone: its ms1 plate and a signer holding it are destroyed; if a root made B, its root plate still carries it: run this again adding `--root-letters` with the letters from every line \"root … made letters …\" in the kit notes of this set's cards; whoever still holds B, on a signer or its own ms1 plate, runs this again adding `--held @0`, and B is not gone",
    );
    h_in_order(&o, &[frozen, older, gloss, succ, gone]);
    h_at(&o, "sweep order: shape 0");
    h_at(
        &o,
        &format!(
            "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member {strings} --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."
        ),
    );
    assert_eq!(h_count(&o, "E and S: "), 1, "{}", out(&o));
    lacks(&out(&o), "as well");
    lacks(&out(&o), "No path of it opens");
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
    for l in out_lines(&o) {
        let mut rest = l.as_str();
        while let Some(i) = rest.find("mr member ") {
            let cmd = &rest[i..];
            let end = cmd.find('`').unwrap_or(cmd.len());
            assert!(
                cmd[..end].contains("--for-spend --compromised"),
                "a `mr member` command without `--compromised`: {l}"
            );
            rest = &cmd[end..];
        }
    }
    assert_eq!(h_count(&o, "sweep shape 0"), 0, "{}", out(&o));
    let plate = [od.plate(0)];
    assert_eq!(
        plate[0].split_whitespace().count(),
        2,
        "OD's @0 plate has two strings"
    );
    let m = h_run(&older_line, 0, 0, H, &[words('C', 1)], Some(&plate));
    exit(&m, 0);
    h_has_trimmed(&m, "path @1: your seeds sign it; open now");
    h_compromised_member_run(&m);
    let m = h_run(&older_line, 1, 0, H, &[words('C', 1)], Some(&plate));
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 2031-02-02 (322 days)",
    );
    h_compromised_member_run(&m);
}
````

Row `fj3_om_at43_not_compromised_older_epoch`.

#### Edit R913: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_om_at43_not_compromised_older_epoch() {
    let om = om();
    let strings = om.strings.join(" ");
    let o = los_on(
        &[&om],
        "ms1@2 --destroyed ms1@0 --destroyed signer@0 --held @1",
    );
    exit(&o, 0);
    h_at(&o, "you hold seats @1");
    h_at(
        &o,
        "EMERGENCY. Whoever holds the ms1 plate of F can spend shape 1 now without anyone else: F alone meets its threshold. Sweep shape 1 first.",
    );
    let f0 = h_at(
        &o,
        "shape 0: frozen until height 1,051,560, then spendable by C (its C path)",
    );
    let older_line = format!(
        "a deposit at another epoch may open sooner or later: run `mr member {strings} --network testnet --shape 0 --epoch E --slot S --for-spend --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths"
    );
    let older = h_at(&o, &older_line);
    let gloss = h_at_prefix(&o, "E and S: ");
    let f1 = h_at(
        &o,
        "shape 1: frozen until height 1,051,560, then spendable by F (its F path)",
    );
    let succ = h_at(&o, "then make a successor replacing seats @0");
    h_in_order(&o, &[f0, older, gloss, f1, succ]);
    h_at(&o, "sweep order: shape 1");
    assert_eq!(
        h_at48_lines(&o),
        vec!["you cannot sweep shape 1 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.".to_owned()],
        "{}",
        out(&o)
    );
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
    let plates = [om.plate(0), om.plate(2)];
    let m = h_run(&older_line, 0, 0, H, &[words('C', 1)], Some(&plates));
    exit(&m, 0);
    h_has_trimmed(&m, "path @1: your seeds sign it; open now");
    h_plain_member_run(&m);
    let m = h_run(&older_line, 1, 0, H, &[words('C', 1)], Some(&plates));
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 2031-02-02 (322 days)",
    );
    h_plain_member_run(&m);
}
````

Row `fj3_od_e_s_past_slot_end`.

#### Edit R914: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_od_e_s_past_slot_end() {
    let od = od();
    let mut a = los_args(&[&od], "--destroyed ms1@0 --destroyed signer@0 --held @1");
    a.extend(s(&[
        "--network",
        "testnet",
        "--height",
        "499951080",
        "--time",
        &T.to_string(),
    ]));
    let o = los_raw(&a);
    exit(&o, 0);
    let still = h_at(&o, "shape 0: still spendable now by C (its C path)");
    let sweep = h_at(&o, "sweep shape 0 now by its C path");
    h_in_order(&o, &[still, sweep]);
    assert_eq!(h_count(&o, "shape 0: frozen"), 0, "{}", out(&o));
    assert_eq!(h_count(&o, "a deposit at another epoch"), 0, "{}", out(&o));
    let member = |epoch: &str| {
        let mut v = vec!["member".to_owned()];
        v.extend(od.strings.iter().cloned());
        v.extend(s(&[
            "--network",
            "testnet",
            "--epoch",
            epoch,
            "--slot",
            "0",
            "--for-spend",
            "--height",
            "499951080",
            "--time",
            &T.to_string(),
            "--seeds",
        ]));
        v.push(words('C', 1));
        v.push("--keys".to_owned());
        v.push(od.plate(0));
        mr(&v)
    };
    let m = member("9493");
    exit(&m, 0);
    h_has_trimmed(&m, "path @1: your seeds sign it; open now");
    let m = member("9494");
    exit(&m, 1);
    has_line(
        &err(&m),
        "mr: epoch 9494 does not exist on this card: the last valid epoch is 9,493 (spec §5)",
    );
}
````

Row `fj3_compute_renumbered_shape`.

#### Edit R915: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_compute_renumbered_shape() {
    let rv = rv();
    let o = los_on(&[&rv], "signer@1 --held @0");
    exit(&o, 0);
    let e = h_at(
        &o,
        "EMERGENCY. Whoever holds the signer holding C can spend shape 0 now without anyone else: C alone meets its threshold. Sweep shape 0 first.",
    );
    let also = h_at(
        &o,
        "Whoever holds the signer holding C can also spend shape 1 now: C alone meets its threshold.",
    );
    assert_eq!(also, e + 1, "{}", out(&o));
    h_at(&o, "sweep order: shape 0 and shape 1");
    assert_eq!(
        h_at48_lines(&o),
        vec!["you cannot sweep shape 1 now with the seeds you hold. With F as well (from their holders or the estate), you can sweep it now by its 2 of {B, F} path.".to_owned()],
        "no AT48 line for shape 0:\n{}",
        out(&o)
    );
    lacks(&out(&o), "With C");
    // Codec leg: shape 1's own `@2` is card seat @1 (C), which alone spends
    // now (`pkh` after a reached lock); card seat @0 alone signs nothing.
    use mr_codec::lost::{At, Form, openings};
    let tip = mr_codec::eval::Tip { height: H, time: T };
    let card = rv.card();
    let c = openings(
        &card,
        1,
        &std::collections::BTreeSet::from([1u8]),
        At::Zero,
        tip,
    )
    .expect("card seat @1 opens shape 1");
    assert_eq!(c.form, Form::Now);
    assert!(
        openings(
            &card,
            1,
            &std::collections::BTreeSet::from([0u8]),
            At::Zero,
            tip
        )
        .is_none()
    );
    // AT48's <path> is AT43's walk (`lost::path_key_words`): a `thresh` with
    // a lock child reads its remaining quorum (review r2 HK-tail I-1).
    // `two_seats`' arguments (fj3_common), over one thresh block.
    let mut a = s(&[
        "--shapes",
        &shapes(&[
            "template wsh(thresh(2,pk(@0),s:pk(@1),sln:after(1001000)))\nslots none\ndelta-blocks 52560",
        ]),
        "--seat-map",
        "B,C",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0)]);
    a.extend(roles(&N2_ROLES));
    let th = create(&a);
    let o = los_on(&[&th], "ms1@1 --held @0");
    exit(&o, 0);
    assert_eq!(
        h_at48_lines(&o),
        vec![format!(
            "you cannot sweep shape 0 now with the seeds you hold. Its 1 of {{B, C}} path opens to you at height 1,001,000; then sweep it with `mr member {} --network testnet --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`.",
            th.strings.join(" ")
        )],
        "{}",
        out(&o)
    );
}
````

Row `fj3_at48_time_and_both_forms`.

#### Edit R916: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_time_and_both_forms() {
    let tl = h_tl();
    let strings = tl.strings.join(" ");
    let o = los_on(&[&tl], "signer@0 --held @1");
    exit(&o, 0);
    let first = format!(
        "you can sweep every deposit to shape 0 older than 100 days now with the seeds you hold, by its C path, and each younger deposit once it is 100 days old: sweep with `mr member {strings} --network testnet --shape 0 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."
    );
    let second = format!(
        "you cannot sweep shape 1 now with the seeds you hold. Its C path opens to you at height 1,001,000, and 52560 blocks after each deposit; then sweep it with `mr member {strings} --network testnet --shape 1 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."
    );
    let older_line = format!(
        "a deposit at another epoch may open sooner or later: run `mr member {strings} --network testnet --shape 1 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths"
    );
    let gloss_line = "E and S: the epoch and slot of a member that holds funds (`mr export` with every card of this set finds them); THEIR_SEEDS your seeds, each its words or its ms1 plate in one quoted value (for the hot seat: its parent's, or the hot child's own ms1 plate); KIT_PLATES an mk1 plate (one quoted value each) for every seat whose seed is not in THEIR_SEEDS: your kit holds one for each seat whose seed your role does not list, and for a seat whose seed you no longer hold, any kit whose role does not list its letter holds one; leave `--keys` out when THEIR_SEEDS fill every seat; KIT_SEAT_CHECKS the `--seat-check` arguments this kit's notes give, each with its flag; H and T the tip's `blocks` and `mediantime` from your node's `bitcoin-cli getblockchaininfo` when you run it; sweep what is in a shape of the sweep order only to a destination `mr procedure a-seed-plate-or-signer-is-stolen` step 3 names, never to a card this run names in its sweep order";
    let a = h_at(&o, &first);
    let g = h_at(&o, gloss_line);
    let b = h_at(&o, &second);
    let older = h_at(&o, &older_line);
    // "E and S" follows the first line that printed the command; the
    // older-epoch line follows the first line a member at another epoch
    // could change (shape 0 has no other epoch; shape 1's lock moves).
    assert_eq!((g, b, older), (a + 1, a + 2, a + 3), "{}", out(&o));
    assert_eq!(h_count(&o, "E and S: "), 1, "{}", out(&o));
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
    let plate = [tl.plate(0)];
    let m = h_run(&first, 0, 0, H, &[words('C', 1)], Some(&plate));
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 100 days after each UTXO confirms",
    );
    h_compromised_member_run(&m);
    let m = h_run(&second, 0, 0, H, &[words('C', 1)], Some(&plate));
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 2030-03-23 (6 days), then 328 days after each UTXO confirms",
    );
    h_compromised_member_run(&m);
}
````

Row `fj3_at48_chain_cards_order`.

#### Edit R917: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_chain_cards_order() {
    let n = n();
    let a = a(&n);
    let sa = sa(&n, &a);
    let o = los_on(&[&n, &a, &sa], "signer@0 --held @1");
    exit(&o, 0);
    let cmd = |c: &Made, chain: &str| {
        format!(
            "`mr member {} --network testnet --shape 1 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS {chain}`.",
            c.strings.join(" ")
        )
    };
    let on_n = format!(
        "you can sweep every deposit to shape 1 of card {} older than 52560 blocks now with the seeds you hold, by its C path, and each younger deposit once it is 52560 blocks old: sweep with {}",
        n.digest,
        cmd(
            &n,
            &format!("--card {} --card {}", h_value(&a), h_value(&sa))
        )
    );
    let on_sa = format!(
        "you can sweep every deposit to shape 1 of card {} older than 52560 blocks now with the seeds you hold, by its C path, and each younger deposit once it is 52560 blocks old: sweep with {}",
        sa.digest,
        cmd(
            &sa,
            &format!("--card {} --card {}", h_value(&n), h_value(&a))
        )
    );
    h_at(&o, &on_n);
    h_at(&o, &on_sa);
    // AT48 in the sweep order: the shapes `T_c` opens now first (N's
    // shape 1, then SA's: card order), then those it has no opening on, by
    // card, then shape; never card by card.
    let order: Vec<String> = [
        format!(
            "you can sweep every deposit to shape 1 of card {} ",
            n.digest
        ),
        format!(
            "you can sweep every deposit to shape 1 of card {} ",
            sa.digest
        ),
        format!("you cannot sweep shape 0 of card {} ", n.digest),
        format!("you cannot sweep shape 0 of card {} ", a.digest),
        format!("you cannot sweep shape 0 of card {} ", sa.digest),
        format!("you cannot sweep shape 2 of card {} ", sa.digest),
    ]
    .into();
    let got = h_at48_lines(&o);
    assert_eq!(got.len(), order.len(), "{}", out(&o));
    for (l, p) in got.iter().zip(&order) {
        assert!(
            l.starts_with(p.as_str()),
            "AT48 out of the sweep order:\n{}",
            out(&o)
        );
    }
    let m = h_run(
        &on_sa,
        0,
        0,
        H,
        &[words('C', 1)],
        // A successor prints plates for its changed seats only: B's and
        // G's round-0 plates are N's and A's (this set's).
        Some(&[n.plate(0), sa.plate(2), a.plate(3)]),
    );
    exit(&m, 0);
    h_has_trimmed(
        &m,
        "path @1: your seeds sign it; opens 328 days after each UTXO confirms",
    );
    h_compromised_member_run(&m);
    // A card given twice prints its AT48 line once (J3 plan review r1 L I-2,
    // row 4's AT48 half): N with `--card <N's strings>`, `ms1@2 --held @0`.
    let o = los_on(&[&n, &n], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(
        out_lines(&o)
            .iter()
            .filter(|l| l.starts_with("you cannot sweep shape 0"))
            .count(),
        1,
        "one AT48 line:\n{}",
        out(&o)
    );
}
````

Row `fj3_at48_older_epoch_once`.

#### Edit R918: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_older_epoch_once() {
    let om = om();
    let strings = om.strings.join(" ");
    let o = los_on(&[&om], "signer@0 --held @1");
    exit(&o, 0);
    let s0 = h_at(
        &o,
        &format!(
            "you cannot sweep shape 0 now with the seeds you hold. Its C path opens to you at height 1,051,560; then sweep it with `mr member {strings} --network testnet --shape 0 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS`."
        ),
    );
    let older = h_at(
        &o,
        &format!(
            "a deposit at another epoch may open sooner or later: run `mr member {strings} --network testnet --shape 0 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths"
        ),
    );
    let gloss = h_at_prefix(&o, "E and S: ");
    let s1 = h_at(
        &o,
        "you cannot sweep shape 1 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.",
    );
    assert_eq!((older, gloss, s1), (s0 + 1, s0 + 2, s0 + 3), "{}", out(&o));
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
    // Only an earlier epoch changes this line (at member (0, 0) C's path is
    // open and C could sign it), and the line prints no command: the
    // older-epoch line follows it, then "E and S" (the older-epoch line
    // included).
    let o = los_on(&[&om], "signer@0 --held none");
    exit(&o, 0);
    let s0 = h_at(
        &o,
        "you cannot sweep shape 0 now with the seeds you hold. No path of it opens to the seeds you hold: tell the holders of its seats.",
    );
    let older = h_at(
        &o,
        &format!(
            "a deposit at another epoch may open sooner or later: run `mr member {strings} --network testnet --shape 0 --epoch E --slot S --for-spend --compromised --height H --time T --seeds THEIR_SEEDS --keys KIT_PLATES KIT_SEAT_CHECKS` on its member for its paths"
        ),
    );
    let gloss = h_at_prefix(&o, "E and S: ");
    assert_eq!((older, gloss), (s0 + 1, s0 + 2), "{}", out(&o));
    assert_eq!(h_count(&o, "a deposit at another epoch"), 1, "{}", out(&o));
}
````

Row `fj3_at48_r_empty_destroyed_rerun`.

#### Edit R919: `crates/mr-cli/tests/fj3_at47.rs` (append)
````rust

#[test]
fn fj3_at48_r_empty_destroyed_rerun() {
    let n = n();
    let s_card = s_(&n);
    // The run `fj3_at48_r_empty`'s `--destroyed` warnings name, as they
    // print it: the live card S as the card, N with `--card`.
    let o = los_on(
        &[&s_card, &n],
        "--destroyed ms1@2 --destroyed signer@2 --held @0",
    );
    exit(&o, 0);
    lacks(&err(&o), "is retired");
    h_at(&o, "then make a successor replacing seats @2");
}
````

#### Edit R920: `crates/mr-codec/src/lost_text.rs` (append)

````rust

// ---- step 1 (RED): the stub step H replaces (edit H4) ----

/// §5f *AT48*, \<letters\> (J3-PLAN-OPEN Q8): a stub at RED, so that the
/// row `fj3_at48_letters_alternatives` compiles and fails; step H's edit H4
/// replaces it.
pub fn h_letters(alternatives: &[std::collections::BTreeSet<u8>], letters: &[u8]) -> String {
    let _ = (alternatives, letters);
    String::new()
}
````

#### Edit R921: `crates/mr-cli/tests/fj3_lost.rs` (append)

````rust

/// TRACE `fj3_at48_letters_alternatives` (spec §5f *AT48*, <letters>: "each
/// set's letters joined as a list", several sets of the fewest size "joined
/// by \" or \""; J3-PLAN-OPEN Q8, A; plan decision D8: a codec row; step
/// H). Mutations it kills: the joiner " or " changed, a set joined other
/// than by `seeds::and_list`, and `member`'s "any 2 of" form.
#[test]
fn fj3_at48_letters_alternatives() {
    use std::collections::BTreeSet;
    assert_eq!(
        mr_codec::lost_text::h_letters(
            &[BTreeSet::from([1u8, 2]), BTreeSet::from([1, 3])],
            &[1, 2, 3, 5]
        ),
        "C and D or C and F"
    );
    assert_eq!(
        mr_codec::lost_text::h_letters(
            &[BTreeSet::from([0u8, 1, 2]), BTreeSet::from([0, 1, 3])],
            &[1, 2, 3, 5]
        ),
        "B, C and D or B, C and F"
    );
}
````
