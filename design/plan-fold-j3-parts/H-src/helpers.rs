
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
