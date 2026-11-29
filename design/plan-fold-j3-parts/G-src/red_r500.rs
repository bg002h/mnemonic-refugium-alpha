
// ---- section G's helpers (plan step 1, section G) --------------------------

/// Rows of section G (`fj3_destroyed_*`, `fj3_carriers_*`, `fj3_at50_*`,
/// `fj3_at46_*`, `fj3_hot_*`, `fj3_held_hot_seat_not_parent`,
/// `fj3_addendum_alone_gone_seat`): asserts `o` exited 0 and that stdout
/// has each line of `want`, exactly, in that order (each after the line
/// before it; other lines may come between).
pub fn g_in_order(o: &Output, want: &[&str]) {
    crate::fj1_common::exit(o, 0);
    let ls = out_lines(o);
    let mut at = 0usize;
    for w in want {
        match ls[at..].iter().position(|l| l == w) {
            Some(p) => at += p + 1,
            None => panic!("no line {w:?} after line {at} in:\n{}", ls.join("\n")),
        }
    }
}

/// Rows of section G: how many stdout lines of `o` are exactly `line`.
pub fn g_count(o: &Output, line: &str) -> usize {
    out_lines(o).iter().filter(|l| *l == line).count()
}

/// Rows of section G: asserts no stdout line of `o` starts with `prefix`.
pub fn g_no_line_starting(o: &Output, prefix: &str) {
    let ls = out_lines(o);
    assert!(
        !ls.iter().any(|l| l.starts_with(prefix)),
        "a line starts with {prefix:?} in:\n{}",
        ls.join("\n")
    );
}

/// Rows of section G (run what you print): asserts `o` exited 0 and
/// returns its one stdout line that starts with `prefix`.
pub fn g_line(o: &Output, prefix: &str) -> String {
    crate::fj1_common::exit(o, 0);
    let ls: Vec<String> = out_lines(o)
        .into_iter()
        .filter(|l| l.starts_with(prefix))
        .collect();
    assert_eq!(ls.len(), 1, "one line starting {prefix:?} in:\n{}", out(o));
    ls[0].clone()
}

/// Rows of section G (run what you print): the text of every backtick pair
/// of `line`, in order.
pub fn g_spans(line: &str) -> Vec<String> {
    line.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Rows of section G (run what you print): the words of the backtick pair
/// of `line` at `index` among those whose text starts with `prefix`,
/// split by `fj1_common::shell_words`.
pub fn g_words_of(line: &str, prefix: &str, index: usize) -> Vec<String> {
    let v: Vec<String> = g_spans(line)
        .into_iter()
        .filter(|x| x.starts_with(prefix))
        .collect();
    assert!(
        index < v.len(),
        "no backtick pair {index} starting {prefix:?} in {line:?}"
    );
    crate::fj1_common::shell_words(&v[index])
}

/// Rows of section G (run what you print): `args` with the run of words
/// `old` (it occurs exactly once) replaced by `new`.
pub fn g_replace(args: &[String], old: &[String], new: &[String]) -> Vec<String> {
    let at: Vec<usize> = (0..=args.len().saturating_sub(old.len()))
        .filter(|&i| args[i..].starts_with(old))
        .collect();
    assert_eq!(at.len(), 1, "{old:?} once in {args:?}");
    let mut v = args[..at[0]].to_vec();
    v.extend(new.iter().cloned());
    v.extend(args[at[0] + old.len()..].iter().cloned());
    v
}

/// Fixture GT's three blocks (rows `fj3_destroyed_at43_time_forms`): the C
/// path frozen until a time (shape 0), after a relative time lock of 60,750
/// units, 360 days (shape 1), and frozen until a height, then a relative
/// lock in blocks (shape 2).
pub const G_GT_BLOCKS: [&str; 3] = [
    "template wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1950000000))))\nslots none\ndelta-seconds 31536000",
    "wsh(or_d(pk(@0),and_v(v:pkh(@1),older(4255054))))",
    "template wsh(or_d(pk(@0),and_v(v:pkh(@1),and_v(v:after(1001000),older(52560)))))\nslots none\ndelta-blocks 52560",
];

/// Fixture GT (row `fj3_destroyed_at43_time_forms`): `mr create --network
/// testnet --shapes GT.shapes --seat-map B,C --keys @0=B0r0 @1=C1r0 --role
/// alice=creator:B --role bob=heir:C --accept-set-end
/// --no-other-cards-on-these-paths` with the tip, `GT.shapes`
/// [`G_GT_BLOCKS`] (`--accept-set-end`: shape 0's time delta ends before
/// the tip plus the horizon). Asserts that `create` prints "slot 0: the @1
/// path opens at time 1,950,000,000 (≈ 2031-10-17)".
pub fn g_gt() -> Made {
    let mut a = s(&[
        "--shapes",
        &shapes(&G_GT_BLOCKS),
        "--seat-map",
        "B,C",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0)]);
    a.extend(roles(&N2_ROLES));
    a.push("--accept-set-end".to_owned());
    let m = create(&a);
    let want = "slot 0: the @1 path opens at time 1,950,000,000 (≈ 2031-10-17)";
    assert!(
        m.lines().iter().any(|l| l.trim() == want),
        "GT: no line {want:?} in:\n{}",
        m.stdout
    );
    m
}
/// Fixture GW's four blocks (row `fj3_destroyed_at43_path_words`): an
/// `and` of two keys or F after a relative lock (shape 0), a `thresh` of
/// three keys (shape 1), a key and a `multi` (shape 2), and a `thresh` of
/// two keys and a relative lock (shape 3).
pub const G_GW_BLOCKS: [&str; 4] = [
    "wsh(or_i(and_v(v:pk(@0),pk(@1)),and_v(v:pkh(@2),older(52560))))",
    "wsh(thresh(2,pk(@0),s:pk(@1),s:pk(@2)))",
    "wsh(and_v(v:pk(@0),multi(1,@1,@2)))",
    "wsh(thresh(2,pk(@0),s:pk(@1),sln:older(52560)))",
];

/// Fixture GW (row `fj3_destroyed_at43_path_words`): `mr create --network
/// testnet --shapes GW.shapes --seat-map B,C,F --keys @0=B0r0 @1=C1r0
/// @2=F2r0 --role alice=creator:B --role bob=heir:C --role
/// carol=cosigner:F --no-other-cards-on-these-paths` with the tip,
/// `GW.shapes` [`G_GW_BLOCKS`].
pub fn g_gw() -> Made {
    let mut a = s(&[
        "--shapes",
        &shapes(&G_GW_BLOCKS),
        "--seat-map",
        "B,C,F",
        "--keys",
    ]);
    a.extend([key('B', 0, 0), key('C', 1, 0), key('F', 2, 0)]);
    a.extend(roles(&N3_ROLES));
    create(&a)
}
