# Section V: RED blocks (step 1)

Rows of section V, all in `crates/mr-cli/tests/fj3_los.rs` (row table:
author V), appended in two blocks: R301 the rows homed at V (TRACE's 24
and the 13 rows this section adds, each also in `V-planowned.md`), R302
the four rows homed later (`fj3_refuse_both_forms` O,
`fj3_flag_destroyed_one_value` G, `fj3_addendum_needs_base` S,
`fj3_retired_hot_warning` S), written whole from TRACE. R300 appends the
section's four helpers to `fj3_common` (`v_refused`, `v_spans`,
`v_retired_lines`, `v_rd`), each with a `///` line naming its rows. E300
fixes TRACE row `fj3_refuse_not_linked` (measured: with N positional and
`--card X`, §5d *Not linked* names N, the first card given linked to no
other card, since N and X are both first cards; the row as written names
X, which no build of §5d prints).

New rows (homed V; their TRACE text in `V-planowned.md`):
`fj3_flag_time_required`, `fj3_flag_held_destroyed_need_value`,
`fj3_flag_card_one_value`, `fj3_refuse_step2_order`,
`fj3_refuse_steps_order`, `fj3_refuse_step7_order`,
`fj3_retired_seat_warning`, `fj3_retired_hot_no_line`,
`fj3_refuse_remedies_run`, `fj3_out_at37_ascending_once`,
`fj3_item_letter_either_case`, `fj3_refuse_at87_every_card`,
`fj3_refuse_at33_addendum`. The lead adds each to `rows.md` (file
`fj3_los.rs`, home V, author V).

Every expected text is a literal from its TRACE row (or, for a new row,
from `V-planowned.md`'s row), `<x>` filled from the fixtures; no row
calls `mr_codec::lost_text`. At RED every row fails: `mr lost-or-stolen`
is clap's "unrecognized subcommand" (exit 2), and every row pins a text
(measured: *Machine checks* in `V-green.md`).

#### Edit R300: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust

// ---- section V's helpers (plan step 1, section V) --------------------------

/// Rows `fj3_refuse_*`, `fj3_held_*`, `fj3_flag_*` (section V): asserts `o`
/// exited `code`, its stderr has the line "mr: <text>", and nothing is on
/// stdout (no triage line, no card digest).
pub fn v_refused(o: &Output, code: i32, text: &str) {
    crate::fj1_common::exit(o, code);
    crate::fj1_common::has_line(&err(o), &format!("mr: {text}"));
    assert!(out(o).is_empty(), "stdout is not empty:\n{}", all(o));
}

/// Rows `fj3_refuse_remedies_run` and `fj3_held_takes_item` (section V):
/// the text of every backtick pair of `line`, in order.
pub fn v_spans(line: &str) -> Vec<String> {
    line.split('`')
        .skip(1)
        .step_by(2)
        .map(str::to_owned)
        .collect()
}

/// Rows `fj3_retired_seat_warning`, `fj3_retired_hot_no_line` (section V):
/// stderr's lines that hold "is retired".
pub fn v_retired_lines(o: &Output) -> Vec<String> {
    err_lines(o)
        .into_iter()
        .filter(|l| l.contains("is retired"))
        .collect()
}

/// Row `fj3_retired_seat_warning` (section V): RD, J1's room successor of
/// N that drops seat @2 (`fj1_succ_room_dropped_top_seat`'s command: R's
/// with N's block 1 alone, no F key and no carol role).
pub fn v_rd(n: &Made) -> Made {
    let mut v = crate::fj1_common::with_shapes(
        crate::fj1_common::r_args(n, &[]),
        &[crate::fj1_common::N_BLOCKS[1]],
    );
    v.retain(|x| *x != key('F', 2, 1) && x != "carol=cosigner:F");
    let at = v.iter().rposition(|x| x == "--role").expect("roles");
    v.remove(at);
    create(&v)
}
````

#### Edit R301: `crates/mr-cli/tests/fj3_los.rs` (append)

````rust

// ---- section V's rows: the verb, its flags and its checks -----------------

#[test]
fn fj3_flag_verb_listed() {
    let help = mr_help();
    let ls: Vec<&str> = help.lines().collect();
    let at = |verb: &str| {
        ls.iter()
            .position(|l| l.split_whitespace().next() == Some(verb))
            .unwrap_or_else(|| panic!("no verb line {verb:?} in:\n{help}"))
    };
    let (child, los_at, procedure, help_at) = (
        at("child"),
        at("lost-or-stolen"),
        at("procedure"),
        at("help"),
    );
    // Plan step V, decision V-D1: right after `child`, before `procedure`.
    assert_eq!(
        los_at,
        child + 1,
        "lost-or-stolen right after child:\n{help}"
    );
    assert_eq!(procedure, los_at + 1, "procedure right after it:\n{help}");
    assert!(procedure < help_at, "before help:\n{help}");
    let about = ls[los_at]
        .trim_start()
        .strip_prefix("lost-or-stolen")
        .expect("the verb")
        .trim_start();
    assert_eq!(
        about,
        "Say what to do when a plate, signer, card or root plate is lost, stolen or destroyed, from the cards alone"
    );
    let o = run(&s(&["lost-or-stolen", "--help"]));
    exit(&o, 0);
    let t = out(&o);
    for flag in [
        "--card <mr1>",
        "--destroyed <ITEM>",
        "--root-letters <L,…>",
        "--sibling <mr1>",
        "--held <seats>...",
        "--height <H>",
        "--time <T>",
        "--network <NETWORK>",
    ] {
        assert!(
            t.lines().any(|l| l.trim_start().starts_with(flag)),
            "no {flag:?} in:\n{t}"
        );
    }
}

#[test]
fn fj3_flag_height_time_required() {
    let n = n();
    let mut v = n.strings.clone();
    v.extend(s(&[
        "ms1@2",
        "--held",
        "@0",
        "--network",
        "testnet",
        "--time",
    ]));
    v.push(T.to_string());
    let o = los_raw(&v);
    exit(&o, 2);
    let e = err(&o);
    has_line(
        &e,
        "error: the following required arguments were not provided:",
    );
    has_line(&e, "  --height <H>");
    lacks(&e, "  --time <T>\n");
    assert!(out(&o).is_empty(), "stdout:\n{}", out(&o));
}

#[test]
fn fj3_flag_time_required() {
    let n = n();
    let mut v = n.strings.clone();
    v.extend(s(&[
        "ms1@2",
        "--held",
        "@0",
        "--network",
        "testnet",
        "--height",
    ]));
    v.push(H.to_string());
    let o = los_raw(&v);
    exit(&o, 2);
    let e = err(&o);
    has_line(
        &e,
        "error: the following required arguments were not provided:",
    );
    has_line(&e, "  --time <T>");
    lacks(&e, "  --height <H>\n");
    assert!(out(&o).is_empty(), "stdout:\n{}", out(&o));
}

#[test]
fn fj3_flag_no_accept_tip() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0 --accept-tip");
    exit(&o, 2);
    has_line(&err(&o), "error: unexpected argument '--accept-tip' found");
    assert!(out(&o).is_empty(), "stdout:\n{}", out(&o));
}

#[test]
fn fj3_flag_tip_line_no_check() {
    let n = n();
    let mut v = n.strings.clone();
    v.extend(s(&[
        "ms1@2",
        "--held",
        "@0",
        "--network",
        "testnet",
        "--height",
        "600000000",
        "--time",
    ]));
    v.push(T.to_string());
    let o = los_raw(&v);
    exit(&o, 0);
    assert_eq!(
        out_lines(&o).first().map(String::as_str),
        Some(format!("tip = 600,000,000, ≈ {DATE}; this must be the current tip").as_str()),
        "stdout:\n{}",
        out(&o)
    );
    lacks(&err(&o), "mr: ");
}

#[test]
fn fj3_flag_root_letters_values() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0 --root-letters B,Q");
    exit(&o, 2);
    holds(&err(&o), "error: invalid value for '--root-letters <L,…>'");
    holds(&err(&o), "give root letters B to P, comma-separated");
    assert!(out(&o).is_empty(), "stdout:\n{}", out(&o));
    let o = los_on(&[&n], "ms1@2 --held @0 --root-letters b,c,c");
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
}

#[test]
fn fj3_flag_held_destroyed_need_value() {
    let n = n();
    let mut v = n.strings.clone();
    v.extend(s(&["ms1@2", "--network", "testnet"]));
    v.extend(crate::root_fixtures::tip_args("testnet"));
    v.push("--held".to_owned());
    let o = los_raw(&v);
    exit(&o, 2);
    has_line(
        &err(&o),
        "error: a value is required for '--held <seats>...' but none was supplied",
    );
    let mut v = n.strings.clone();
    v.extend(s(&["ms1@2", "--held", "@0", "--network", "testnet"]));
    v.extend(crate::root_fixtures::tip_args("testnet"));
    v.push("--destroyed".to_owned());
    let o = los_raw(&v);
    exit(&o, 2);
    has_line(
        &err(&o),
        "error: a value is required for '--destroyed <ITEM>' but none was supplied",
    );
    assert!(out(&o).is_empty(), "stdout:\n{}", out(&o));
}

#[test]
fn fj3_flag_card_one_value() {
    let n = n();
    let a1 = a(&n);
    let ax = ax(&n);
    let mut v = n.strings.clone();
    v.extend(s(&["ms1@2", "--held", "@0", "--card"]));
    v.push(a1.value());
    v.push(ax.value());
    let o = los(&v);
    exit(&o, 1);
    holds(&err(&o), "mr: card 1: string ");
    holds(&err(&o), "is a single-string card, not a chunk");
    assert!(out(&o).is_empty(), "stdout:\n{}", out(&o));
    exit(&los_on(&[&n, &a1, &ax], "ms1@2 --held @0"), 0);
}

#[test]
fn fj3_refuse_no_card() {
    let o = los(&s(&["ms1@2", "--held", "@0"]));
    v_refused(
        &o,
        2,
        "give the card's strings: `mr lost-or-stolen MR1_CARD … ITEM …`, with every other card of this set as `--card`",
    );
}

#[test]
fn fj3_refuse_bad_item() {
    let n = n();
    let text = |v: &str| {
        format!(
            "`{v}` is not an item: name `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card` or `journal` (<i> a seat number, as `@2`), or the hot seat's parent by its letter as `@<L>`, `ms1@<L>` or `signer@<L>`"
        )
    };
    v_refused(&los_on(&[&n], "stolen --held @0"), 2, &text("stolen"));
    v_refused(
        &los_on(&[&n], "--destroyed SIGNER@1 --held @0"),
        2,
        &text("SIGNER@1"),
    );
}

#[test]
fn fj3_refuse_at35() {
    let n = n();
    v_refused(
        &los_on(&[&n], "--destroyed @1 --held @0"),
        2,
        "`--destroyed @1`: name what was destroyed: `ms1@1` (its seed plate) or `signer@1` (a signer holding it); seat @1 lives on while any plate or signer of it survives",
    );
    let hs = hs();
    v_refused(
        &los_on(&[&hs], "--destroyed @E --held @0"),
        2,
        "`--destroyed @E`: name what was destroyed: `ms1@E` (its seed plate) or `signer@E` (a signer holding it); seed E lives on while any plate or signer of it survives",
    );
}

#[test]
fn fj3_refuse_no_item() {
    let n = n();
    v_refused(
        &los_on(&[&n], "--held @0"),
        2,
        "name what is lost, stolen, compromised or destroyed: one or more of `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card`, `journal`, plain, or with `--destroyed` only if you know it was destroyed",
    );
}

#[test]
fn fj3_refuse_held_value() {
    let n = n();
    v_refused(
        &los_on(&[&n], "ms1@2 --held 0,2"),
        2,
        "`--held 0,2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
    );
}

#[test]
fn fj3_held_takes_item() {
    let n = n();
    let o = los_on(&[&n], "--held @0 ms1@2");
    v_refused(
        &o,
        2,
        "`--held ms1@2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
    );
    lacks(&err(&o), "name what is lost");
    let mut v = s(&["ms1@2", "--held", "@0"]);
    v.extend(n.strings.iter().cloned());
    let o = los(&v);
    v_refused(
        &o,
        2,
        "`--held mr1…`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
    );
    for x in &n.strings {
        lacks(&err(&o), x);
    }
}

#[test]
fn fj3_held_none_alone() {
    let n = n();
    let text = "`--held none` names no seat: give it alone, or only the seats you hold";
    v_refused(&los_on(&[&n], "ms1@2 --held none @0"), 2, text);
    v_refused(&los_on(&[&n], "ms1@2 --held none none"), 2, text);
}

#[test]
fn fj3_held_repeated_merges() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0 --held @1");
    exit(&o, 0);
    has_line(&out(&o), "you hold seats @0 and @1");
    let values = los_on(&[&n], "ms1@2 --held @0 @1");
    exit(&values, 0);
    assert_eq!(out(&o), out(&values), "stdout as fj3_held_values's run");
    v_refused(
        &los_on(&[&n], "ms1@2 --held none --held @0"),
        2,
        "`--held none` names no seat: give it alone, or only the seats you hold",
    );
}

#[test]
fn fj3_refuse_at33() {
    let n = n();
    v_refused(
        &los_on(&[&n], "ms1@2"),
        2,
        "say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter C and @2 letter F), or `--held none`",
    );
    let hn = hn();
    v_refused(
        &los_on(&[&hn], "ms1@2"),
        2,
        "say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter D and @2 hot (its device, its own ms1 plate, or its parent seed)), or `--held none`",
    );
    exit(&los_on(&[&n], "ms1@2 --held @0"), 0);
}

#[test]
fn fj3_refuse_at34() {
    let rn = rn();
    let text = "`root` needs `--root-letters`: copy the letters from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page, as `--root-letters B,C,D`; without them `mr` cannot tell which seats the root made";
    v_refused(&los_on(&[&rn], "root --held @0"), 2, text);
    v_refused(&los_on(&[&rn], "--destroyed root --held @0"), 2, text);
    exit(&los_on(&[&rn], "root --held @0 --root-letters B,D"), 0);
    exit(
        &los_on(&[&rn], "--destroyed root --held @0 --root-letters B,D"),
        0,
    );
}

#[test]
fn fj3_refuse_not_linked() {
    let n = n();
    let x = x();
    v_refused(
        &los_on(&[&n, &x], "ms1@2 --held @0"),
        1,
        &format!(
            "card {} names no card given: it is not a later card of this set; ask the sender",
            n.digest
        ),
    );
}

#[test]
fn fj3_chain_warnings() {
    let n = n();
    let a1 = a(&n);
    let ax = ax(&n);
    let o = los_on(&[&n, &a1, &ax], "ms1@2 --held @0");
    exit(&o, 0);
    let want = format!(
        "warning: σ_base 2 of card {} is not the chain's next slot 3: its slots overlap card {}'s: ",
        ax.digest, a1.digest
    );
    assert!(
        err_lines(&o).iter().any(|l| l.starts_with(&want)),
        "no line starting {want:?} in:\n{}",
        err(&o)
    );
    assert!(
        out_lines(&o)
            .first()
            .is_some_and(|l| l.starts_with("tip = ")),
        "the triage on stdout:\n{}",
        out(&o)
    );
}

#[test]
fn fj3_refuse_seat_out_of_range() {
    let n = n();
    v_refused(
        &los_on(&[&n], "ms1@5 --held @0"),
        1,
        &format!(
            "`ms1@5`: card {} has no seat @5; its seats are @0, @1 and @2",
            n.digest
        ),
    );
    v_refused(
        &los_on(&[&n], "ms1@2 --held @0,@7"),
        1,
        &format!(
            "`@7`: card {} has no seat @7; its seats are @0, @1 and @2",
            n.digest
        ),
    );
    // J3-PLAN-OPEN Q2, B: an `mk1@<i>` item, plain and with `--destroyed`.
    for items in ["mk1@7 --held @0", "--destroyed mk1@7 --held @0"] {
        v_refused(
            &los_on(&[&n], items),
            1,
            &format!(
                "`mk1@7`: card {} has no seat @7; its seats are @0, @1 and @2",
                n.digest
            ),
        );
    }
}

#[test]
fn fj3_refuse_at79() {
    let text = "`hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`";
    let n = n();
    v_refused(&los_on(&[&n], "hot --held @0"), 1, text);
    v_refused(&los_on(&[&n], "--destroyed hot --held @0"), 1, text);
    let a1 = a(&n);
    v_refused(&los_on(&[&a1, &n], "hot --held @0"), 1, text);
}

#[test]
fn fj3_refuse_hot_seat_item() {
    let hn = hn();
    let text = |item: &str| {
        format!(
            "`{item}`: seat @2 is the hot seat: name the hot device, any device or backup synced with it, or the hot child's own ms1 plate as `hot`, and its parent seed by its parent's carriers"
        )
    };
    v_refused(&los_on(&[&hn], "signer@2 --held @0"), 1, &text("signer@2"));
    v_refused(
        &los_on(&[&hn], "--destroyed ms1@2 --held @0"),
        1,
        &text("ms1@2"),
    );
    exit(&los_on(&[&hn], "mk1@2 --held @0"), 0);
}

#[test]
fn fj3_refuse_at86() {
    let n = n();
    v_refused(
        &los_on(&[&n], "@K --held @0"),
        1,
        "`@K`: letter K fills no seat of this card and is not the hot seat's parent; name a seat as `@<i>`, `ms1@<i>` or `signer@<i>`, or the hot device as `hot`",
    );
    v_refused(
        &los_on(&[&n], "@B --held @0"),
        1,
        "`@B`: letter B is seat @0's: name it as `@0`, `ms1@0` or `signer@0`",
    );
    let hn = hn();
    v_refused(
        &los_on(&[&hn], "signer@B --held @1"),
        1,
        "`signer@B`: letter B is seat @0's: name it as `@0`, `ms1@0` or `signer@0`",
    );
    let (x0, _, _) = hot_letters();
    v_refused(
        &los_on(&[&hn], &format!("ms1@{x0} --held @0")),
        1,
        &format!(
            "`ms1@{x0}`: letter {x0} is the hot seat @2's child: name the hot device, or any device or backup synced with it, as `hot`"
        ),
    );
    let hs = hs();
    exit(&los_on(&[&hs], "signer@E --held @0"), 0);
}

#[test]
fn fj3_refuse_at87() {
    let rn = rn();
    v_refused(
        &los_on(&[&rn], "root --root-letters B,K --held @0"),
        1,
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B and D); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
    );
    let hs = hs();
    let (_, _, y0) = hot_letters();
    v_refused(
        &los_on(&[&hs], "hot --root-letters E --held @0"),
        1,
        &format!(
            "`--root-letters`: letter E fills no seat of the cards given (their letters: B, D and {y0}); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if E is in them, give every card of this set with `--card`, retired cards included"
        ),
    );
}

#[test]
fn fj3_out_at36() {
    let at36 = "this verdict covers only the cards given; this set may have addenda: give every card with `--card`";
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(
        out_lines(&o).get(1).map(String::as_str),
        Some(at36),
        "stdout:\n{}",
        out(&o)
    );
    lacks(&text(&o), "slots of room are free");
    let n0 = n0();
    let o = los_on(&[&n0], "ms1@2 --held @0");
    exit(&o, 0);
    lacks(&out(&o), at36);
    lacks(&text(&o), "slots of room are free");
}

#[test]
fn fj3_out_at37() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @0,@1");
    exit(&o, 0);
    has_line(&out(&o), "you hold seats @0 and @1");
    let o = los_on(&[&n], "ms1@2 --held none");
    exit(&o, 0);
    has_line(&out(&o), "you hold no seat of this card");
}

#[test]
fn fj3_out_at37_ascending_once() {
    let n = n();
    let o = los_on(&[&n], "ms1@2 --held @1,@0,@1");
    exit(&o, 0);
    has_line(&out(&o), "you hold seats @0 and @1");
    let hn = hn();
    let o = los_on(&[&hn], "ms1@0 --held @2 @0");
    exit(&o, 0);
    has_line(&out(&o), "you hold seats @0 and @2");
}

#[test]
fn fj3_item_letter_either_case() {
    let n = n();
    v_refused(
        &los_on(&[&n], "@k --held @0"),
        1,
        "`@K`: letter K fills no seat of this card and is not the hot seat's parent; name a seat as `@<i>`, `ms1@<i>` or `signer@<i>`, or the hot device as `hot`",
    );
    v_refused(
        &los_on(&[&n], "--destroyed @b --held @0"),
        2,
        "`--destroyed @B`: name what was destroyed: `ms1@B` (its seed plate) or `signer@B` (a signer holding it); seed B lives on while any plate or signer of it survives",
    );
    let hs = hs();
    exit(&los_on(&[&hs], "signer@e --held @0"), 0);
}

#[test]
fn fj3_refuse_step2_order() {
    let held = |v: &str| {
        format!(
            "`--held {v}`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it"
        )
    };
    let none = "`--held none` names no seat: give it alone, or only the seats you hold";
    let no_card = "give the card's strings: `mr lost-or-stolen MR1_CARD … ITEM …`, with every other card of this set as `--card`";
    let item = |v: &str| {
        format!(
            "`{v}` is not an item: name `root`, `@<i>`, `ms1@<i>`, `signer@<i>`, `hot`, `mk1@<i>`, `card` or `journal` (<i> a seat number, as `@2`), or the hot seat's parent by its letter as `@<L>`, `ms1@<L>` or `signer@<L>`"
        )
    };
    // The `--held` value refusal, then the `none` refusal, before "give the
    // card's strings".
    v_refused(&los(&s(&["ms1@2", "--held", "0,2"])), 2, &held("0,2"));
    v_refused(&los(&s(&["ms1@2", "--held", "none", "@0"])), 2, none);
    let n = n();
    v_refused(&los_on(&[&n], "ms1@2 --held none 0,2"), 2, &held("0,2"));
    v_refused(&los_on(&[&n], "ms1@2 --held @B"), 2, &held("@B"));
    // `--held`'s grammar (plan step V, decision V-D3).
    v_refused(&los_on(&[&n], "ms1@2 --held NONE"), 2, &held("NONE"));
    v_refused(&los_on(&[&n], "ms1@2 --held @0,"), 2, &held("@0,"));
    // "give the card's strings" before the not-an-item refusal.
    v_refused(&los(&s(&["stolen", "--held", "@0"])), 2, no_card);
    // Not an item before AT35; plain values before `--destroyed` values
    // (plan step V, decision V-D4).
    v_refused(
        &los_on(&[&n], "stolen --destroyed @1 --held @0"),
        2,
        &item("stolen"),
    );
    v_refused(
        &los_on(&[&n], "--destroyed wrong1 wrong2 --held @0"),
        2,
        &item("wrong2"),
    );
    // AT35 before the both-forms refusal.
    v_refused(
        &los_on(&[&n], "@1 --destroyed @1 --held @0"),
        2,
        "`--destroyed @1`: name what was destroyed: `ms1@1` (its seed plate) or `signer@1` (a signer holding it); seat @1 lives on while any plate or signer of it survives",
    );
}

#[test]
fn fj3_refuse_steps_order() {
    // Step 2 before step 3: a string that does not decode and a bad
    // `--held` value: the `--held` refusal (exit 2).
    v_refused(
        &los(&s(&["mr1qqqq", "ms1@2", "--held", "0,2"])),
        2,
        "`--held 0,2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
    );
    // Step 3 before step 4: the card's refusal (exit 1), not AT33.
    let o = los(&s(&["mr1qqqq", "ms1@2"]));
    exit(&o, 1);
    holds(&err(&o), "mr: the string has 4 symbols after mr1");
    lacks(&err(&o), "say which seats");
    // Step 4 before step 5: AT33, not AT34.
    let rn = rn();
    let o = los_on(&[&rn], "root");
    exit(&o, 2);
    holds(&err(&o), "mr: say which seats' seeds you hold now");
    lacks(&err(&o), "needs `--root-letters`");
    // Step 5 before step 6: AT34, not the not-linked refusal.
    let x = x();
    let o = los_on(&[&rn, &x], "root --held @0");
    exit(&o, 2);
    holds(&err(&o), "mr: `root` needs `--root-letters`");
    lacks(&err(&o), "names no card given");
    // Step 6 before step 7: the not-linked refusal, not the seat refusal.
    let n = n();
    let o = los_on(&[&n, &x], "ms1@5 --held @0");
    exit(&o, 1);
    holds(&err(&o), "names no card given");
    lacks(&err(&o), "has no seat @5");
    // Step 6's warnings print, then step 7 refuses.
    let a1 = a(&n);
    let ax = ax(&n);
    let o = los_on(&[&n, &a1, &ax], "ms1@5 --held @0");
    exit(&o, 1);
    let warn = err_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("warning: σ_base 2 of card "))
        .unwrap_or_else(|| panic!("no AT74 warning in:\n{}", err(&o)));
    in_order(
        &err(&o),
        &[
            warn,
            format!(
                "mr: `ms1@5`: card {} has no seat @5; its seats are @0, @1 and @2",
                n.digest
            ),
        ],
    );
    // The chain's warnings, then the retired-card warning, then step 7.
    let s1 = s_(&n);
    let o = los_on(&[&n, &s1, &a1, &ax], "ms1@2 ms1@5 --held @0");
    exit(&o, 1);
    let warn = err_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("warning: σ_base 2 of card "))
        .unwrap_or_else(|| panic!("no AT74 warning in:\n{}", err(&o)));
    in_order(
        &err(&o),
        &[
            warn,
            format!(
                "warning: card {} is retired: `ms1@2` names its seat @2's seed, F; the live chain's seat @2 is now H: if what you name is H's, run this again with the live card {} as the card and this one with `--card`",
                n.digest, s1.digest
            ),
            format!(
                "mr: `ms1@5`: card {} has no seat @5; its seats are @0, @1 and @2",
                n.digest
            ),
        ],
    );
}

#[test]
fn fj3_refuse_step7_order() {
    let at79 = "`hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`";
    let n = n();
    let seat = |i: u8| {
        format!(
            "card {} has no seat @{i}; its seats are @0, @1 and @2",
            n.digest
        )
    };
    // Plain items first, then `--destroyed` items; each kind in the order
    // given (plan step V, decision V-D5).
    v_refused(&los_on(&[&n], "--destroyed ms1@5 hot --held @0"), 1, at79);
    v_refused(
        &los_on(&[&n], "ms1@5 hot --held @0"),
        1,
        &format!("`ms1@5`: {}", seat(5)),
    );
    v_refused(&los_on(&[&n], "hot ms1@5 --held @0"), 1, at79);
    // Items before `--held`, `--held` before `--root-letters`.
    v_refused(
        &los_on(&[&n], "--destroyed ms1@5 --held @0,@7"),
        1,
        &format!("`ms1@5`: {}", seat(5)),
    );
    v_refused(
        &los_on(&[&n], "ms1@2 --held @7 --root-letters K"),
        1,
        &format!("`@7`: {}", seat(7)),
    );
    // The addendum refusal first, before every other bullet; its <item>
    // the first such item in step 7's order.
    let hn = hn();
    let ah = ah(&hn);
    let alone = |item: &str| {
        format!(
            "`{item}`: card {} is an addendum of set {}, and its base card is not given: the base card holds this chain's hot seat, if it has one, and every shape of the seats it shares with this card, so `mr` cannot judge `{item}` from this card alone: give the base card and every other card of this set with `--card`, and run again",
            ah.digest, hn.set_id
        )
    };
    v_refused(&los_on(&[&ah], "hot --held @9"), 1, &alone("hot"));
    v_refused(
        &los_on(&[&ah], "mk1@0 --held @9"),
        1,
        &format!(
            "`@9`: card {} has no seat @9; its seats are @0, @1, @2 and @3",
            ah.digest
        ),
    );
    v_refused(
        &los_on(&[&ah], "ms1@3 signer@0 --held @0"),
        1,
        &alone("signer@0"),
    );
    v_refused(
        &los_on(&[&ah], "--destroyed signer@0 hot --held @0"),
        1,
        &alone("hot"),
    );
    v_refused(
        &los_on(&[&ah], "signer@0 --held @0 --root-letters K"),
        1,
        &alone("signer@0"),
    );
    v_refused(
        &los_on(&[&ah], "ms1@3 --held @0 --root-letters K"),
        1,
        "`--root-letters`: letter K fills no seat of the cards given (their letters: B, D, G and J); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if K is in them, give every card of this set with `--card`, retired cards included",
    );
}

#[test]
fn fj3_retired_seat_warning() {
    let n = n();
    let s1 = s_(&n);
    let line = |item: &str| {
        format!(
            "warning: card {} is retired: `{item}` names its seat @2's seed, F; the live chain's seat @2 is now H: if what you name is H's, run this again with the live card {} as the card and this one with `--card`",
            n.digest, s1.digest
        )
    };
    // A seat ITEM and a `--held` seat whose letter differs; none for @0.
    let o = los_on(&[&n, &s1], "ms1@2 --held @0,@2");
    exit(&o, 0);
    in_order(&err(&o), &[line("ms1@2"), line("--held @2")]);
    assert_eq!(v_retired_lines(&o).len(), 2, "stderr:\n{}", err(&o));
    // Step 7's order (plain, then `--destroyed`, then `--held`); an item
    // given twice once.
    let o = los_on(&[&n, &s1], "--destroyed signer@2 ms1@2 ms1@2 --held @2");
    exit(&o, 0);
    in_order(
        &err(&o),
        &[line("ms1@2"), line("signer@2"), line("--held @2")],
    );
    assert_eq!(count_line(&err(&o), &line("ms1@2")), 1, "{}", err(&o));
    assert_eq!(v_retired_lines(&o).len(), 3, "stderr:\n{}", err(&o));
    // Run what you print: the live card as the card, this one with
    // `--card`.
    let o = los_on(&[&s1, &n], "ms1@2 --held @0,@2");
    exit(&o, 0);
    assert!(v_retired_lines(&o).is_empty(), "stderr:\n{}", err(&o));
    // The letters agree (R keeps every letter): no line.
    let r1 = r(&n);
    let o = los_on(&[&n, &r1], "ms1@2 --held @0,@2");
    exit(&o, 0);
    assert!(v_retired_lines(&o).is_empty(), "stderr:\n{}", err(&o));
    // A seat the live chain does not have (RD drops @2): no line.
    let rd = v_rd(&n);
    let o = los_on(&[&n, &rd], "ms1@2 --held @0,@2");
    exit(&o, 0);
    assert!(v_retired_lines(&o).is_empty(), "stderr:\n{}", err(&o));
    // A seat only the live chain has (SA adds @3): no line, and step 7's
    // seat refusal (plan step V, decision V-D7).
    let a1 = a(&n);
    let sa1 = sa(&n, &a1);
    let o = los_on(&[&n, &a1, &sa1], "ms1@3 --held @0");
    v_refused(
        &o,
        1,
        &format!(
            "`ms1@3`: card {} has no seat @3; its seats are @0, @1 and @2",
            n.digest
        ),
    );
    assert!(v_retired_lines(&o).is_empty(), "stderr:\n{}", err(&o));
}

#[test]
fn fj3_retired_hot_no_line() {
    // A retired card with no hot seat: no `hot` line, and AT79.
    let n = n();
    let s1 = s_(&n);
    let o = los_on(&[&n, &s1], "hot --held @0");
    v_refused(
        &o,
        1,
        "`hot`: this card has no hot seat; name the signer by the seat whose seed it held, as `signer@<i>`",
    );
    assert!(v_retired_lines(&o).is_empty(), "stderr:\n{}", err(&o));
    // The live successor keeps the hot child (fj1_kits.rs's kept-hot-seat
    // card: HN's successor replacing @1 with K): no `hot` line.
    let hn = hn();
    let k1 = crate::root_fixtures::own_seed('K', 1, "");
    let (x0, _, _) = hot_children();
    let mut v = s(&["--supersedes", &hn.value(), "--no-other-addenda"]);
    v.extend(roles(&["alice=creator:B,K", "bob=heir:K"]));
    v.extend(s(&[
        "--replace",
        "@1",
        "--word1",
        &format!("@1={}", k1.word1()),
        "--keys",
    ]));
    v.extend([
        key('B', 0, 0),
        key('K', 1, 1),
        format!("@2={}", record_of(&x0, "m/270028'/1'/2'", NET)),
    ]);
    let kept = create(&v);
    let o = los_on(&[&hn, &kept], "hot --held @0");
    exit(&o, 0);
    assert!(v_retired_lines(&o).is_empty(), "stderr:\n{}", err(&o));
}

#[test]
fn fj3_refuse_remedies_run() {
    let n = n();
    // "give the card's strings": its command, MR1_CARD N's strings, ITEM
    // `ms1@2`, each "…" left out, with `--held @0`.
    let o = los(&s(&["ms1@2", "--held", "@0"]));
    exit(&o, 2);
    let line = err_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("mr: give the card's strings"))
        .expect("the refusal");
    let cmd = v_spans(&line)
        .into_iter()
        .find(|x| x.starts_with("mr lost-or-stolen "))
        .expect("its command");
    let mut v: Vec<String> = Vec::new();
    for w in shell_words(&cmd).into_iter().skip(2) {
        match w.as_str() {
            "MR1_CARD" => v.extend(n.strings.iter().cloned()),
            "ITEM" => v.push("ms1@2".to_owned()),
            "…" => {}
            _ => v.push(w),
        }
    }
    v.extend(s(&["--held", "@0"]));
    exit(&los(&v), 0);
    // Step 2's `--held` text: the items before `--held`.
    v_refused(
        &los_on(&[&n], "--held @0 ms1@2"),
        2,
        "`--held ms1@2`: give the seats whose seeds you hold, as `--held @0,@2`, or `--held none`; `--held` reads every value up to the next flag, so give the card's strings and the items before it",
    );
    exit(&los_on(&[&n], "ms1@2 --held @0"), 0);
    // AT35: each carrier it names, with `--destroyed`.
    let o = los_on(&[&n], "--destroyed @1 --held @0");
    exit(&o, 2);
    let spans = v_spans(&err(&o));
    assert_eq!(spans[1..3], ["ms1@1", "signer@1"], "{spans:?}");
    for x in &spans[1..3] {
        exit(&los_on(&[&n], &format!("--destroyed {x} --held @0")), 0);
    }
    // AT86's cold-seat form: each form it names.
    let o = los_on(&[&n], "@B --held @0");
    exit(&o, 1);
    let spans = v_spans(&err(&o));
    assert_eq!(spans[1..], ["@0", "ms1@0", "signer@0"], "{spans:?}");
    for x in &spans[1..] {
        exit(&los_on(&[&n], &format!("{x} --held @0")), 0);
    }
    // AT86's hot-child form and the hot-seat refusal: `hot`.
    let hn = hn();
    let (x0, _, _) = hot_letters();
    for refused in [format!("ms1@{x0}"), "signer@2".to_owned()] {
        let o = los_on(&[&hn], &format!("{refused} --held @0"));
        exit(&o, 1);
        let spans = v_spans(&err(&o));
        assert_eq!(spans.last().map(String::as_str), Some("hot"), "{spans:?}");
        exit(&los_on(&[&hn], "hot --held @0"), 0);
    }
    // AT79: `signer@<i>`, <i> a seat of the card.
    let o = los_on(&[&n], "hot --held @0");
    exit(&o, 1);
    let spans = v_spans(&err(&o));
    assert_eq!(
        spans.last().map(String::as_str),
        Some("signer@<i>"),
        "{spans:?}"
    );
    exit(&los_on(&[&n], "signer@0 --held @0"), 0);
    // The seat refusal: each seat it lists.
    let o = los_on(&[&n], "ms1@5 --held @0");
    exit(&o, 1);
    holds(&err(&o), "its seats are @0, @1 and @2");
    for i in 0..3 {
        exit(&los_on(&[&n], &format!("ms1@{i} --held @0")), 0);
    }
}

#[test]
fn fj3_refuse_at87_every_card() {
    let n = n();
    let a1 = a(&n);
    // G fills seat @3 of A, a card given with `--card`: not refused.
    let o = los_on(&[&n, &a1], "ms1@2 --held @0 --root-letters G");
    exit(&o, 0);
    lacks(&err(&o), "mr: ");
    // N alone has no G.
    v_refused(
        &los_on(&[&n], "ms1@2 --held @0 --root-letters G"),
        1,
        "`--root-letters`: letter G fills no seat of the cards given (their letters: B, C and F); copy the letters again from every line \"root … made letters …\" in the kit notes of this set's cards (the first card's, and each successor's made with `--root -`), or from the journal's setup page; if G is in them, give every card of this set with `--card`, retired cards included",
    );
}

#[test]
fn fj3_refuse_at33_addendum() {
    let hn = hn();
    let ah = ah(&hn);
    v_refused(
        &los_on(&[&ah, &hn], "mk1@0"),
        2,
        "say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter D, @2 hot (its device, its own ms1 plate, or its parent seed) and @3 letter G), or `--held none`",
    );
    let (x0, _, _) = hot_letters();
    v_refused(
        &los_on(&[&ah], "mk1@0"),
        2,
        &format!(
            "say which seats' seeds you hold now, as a plate or on a signer of yours: `--held @<i>,@<j>` (this card's seats: @0 letter B, @1 letter D, @2 letter {x0} and @3 letter G), or `--held none`"
        ),
    );
}
````

#### Edit R302: `crates/mr-cli/tests/fj3_los.rs` (append)

````rust

// ---- section V's rows homed later (they pass once the later step prints) --

#[test]
fn fj3_refuse_both_forms() {
    let n = n();
    v_refused(
        &los_on(&[&n], "ms1@2 --destroyed ms1@2 --held @0"),
        2,
        "`ms1@2` is named both plain and with `--destroyed`: name it once, plain unless you know it was destroyed",
    );
    let o = los_on(&[&n], "ms1@2 ms1@2 --held @0");
    exit(&o, 0);
    let count = |prefix: &str| {
        out_lines(&o)
            .iter()
            .filter(|l| l.starts_with(prefix))
            .count()
    };
    assert_eq!(
        count("Treat as stolen (recommended): "),
        1,
        "AT41 once:\n{}",
        out(&o)
    );
    assert_eq!(
        count("COMPROMISED SEAT @2 (letter F) "),
        1,
        "AT45 once:\n{}",
        out(&o)
    );
}

#[test]
fn fj3_flag_destroyed_one_value() {
    let n = n();
    let mut v = n.strings.clone();
    v.extend(s(&["--destroyed", "ms1@2", "card", "--held", "@0"]));
    let o = los(&v);
    exit(&o, 0);
    assert!(
        out_lines(&o)
            .iter()
            .any(|l| l.starts_with("This is privacy only: whoever holds a card copy sees ")),
        "the privacy form naming a card copy:\n{}",
        out(&o)
    );
    has_line(
        &out(&o),
        "`--destroyed`: if anyone could have reached the ms1 plate of F before it was destroyed, run again without `--destroyed`",
    );
}

#[test]
fn fj3_addendum_needs_base() {
    let hn = hn();
    let ah = ah(&hn);
    let alone = |item: &str| {
        format!(
            "`{item}`: card {} is an addendum of set {}, and its base card is not given: the base card holds this chain's hot seat, if it has one, and every shape of the seats it shares with this card, so `mr` cannot judge `{item}` from this card alone: give the base card and every other card of this set with `--card`, and run again",
            ah.digest, hn.set_id
        )
    };
    let (x0, _, _) = hot_letters();
    v_refused(&los_on(&[&ah], "hot --held @0"), 1, &alone("hot"));
    v_refused(&los_on(&[&ah], "signer@2 --held @0"), 1, &alone("signer@2"));
    v_refused(
        &los_on(&[&ah], &format!("@{x0} --held @0")),
        1,
        &alone(&format!("@{x0}")),
    );
    v_refused(
        &los_on(&[&ah], "--destroyed signer@0 --held @0"),
        1,
        &alone("signer@0"),
    );
    let o = los_on(&[&ah], "ms1@3 --held @0");
    exit(&o, 0);
    let t = out(&o);
    assert!(
        out_lines(&o)
            .iter()
            .any(|l| l.starts_with("Treat as stolen (recommended): ")
                && l.ends_with(" then make a successor replacing seats @3")),
        "AT41:\n{t}"
    );
    let idah = ids(&ah);
    has_line(
        &t,
        &format!(
            "COMPROMISED SEAT @3 (letter G) {DATE}: take no address from shapes {}",
            idah[0]
        ),
    );
    assert_eq!(count_line(&t, "next:"), 1, "AT47 once:\n{t}");
    assert_eq!(
        line_after(&t, "next:"),
        format!(
            "card {} is an addendum of set {}: a successor replaces its base card's seats too: give the base card and every other card of this set with `--card`, and run again for the successor's command",
            ah.digest, hn.set_id
        )
    );
    lacks(&t, "then run this");
    exit(&los_on(&[&ah], "mk1@2 --held @0"), 0);
    let o = los_on(&[&ah, &hn], "hot --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        "your hot wallet's seed is a child of B: sweep it first; it needs no other key",
    );
    // The live chain leaves out a retired addendum (J3 plan review r1 L I-2,
    // row 3): AH positional with `--card <HN> --card <HN1>`, `ms1@3 --held
    // @0`: AH's new seat @3 is on no live card, so no successor.
    let hn1 = hn1(&hn);
    let o = los_on(&[&ah, &hn, &hn1], "ms1@3 --held @0");
    exit(&o, 0);
    assert!(
        out_lines(&o)
            .iter()
            .any(|l| l.starts_with("Treat as stolen (recommended): ")
                && l.ends_with(
                    "; no seat of the live chain uses the ms1 plate of G, so no successor is needed"
                )),
        "AT41's empty-<list> form:\n{}",
        out(&o)
    );
}

#[test]
fn fj3_retired_hot_warning() {
    let hn = hn();
    let hn1 = hn1(&hn);
    let (x0, x1, _) = hot_letters();
    let o = los_on(&[&hn, &hn1], "hot --held @0,@1");
    exit(&o, 0);
    has_line(
        &err(&o),
        &format!(
            "warning: card {} is retired: `hot` names its hot child B/24/0 (letter {x0}); the live chain's hot child is now B/24/1 (letter {x1}): if the device held {x1}, run this again with the live card {} as the card and this one with `--card`",
            hn.digest, hn1.digest
        ),
    );
    assert_eq!(v_retired_lines(&o).len(), 1, "stderr:\n{}", err(&o));
    let o = los_on(&[&hn1, &hn], "hot --held @0,@1");
    exit(&o, 0);
    assert!(v_retired_lines(&o).is_empty(), "stderr:\n{}", err(&o));
    assert!(
        out_lines(&o).iter().any(|l| l.starts_with(
            "seat @2 is the hot seat: the successor takes the next hot child of B, above index 1, the stolen child's, "
        )),
        "AT47's hot line:\n{}",
        out(&o)
    );
    // A retired addendum given positionally takes its own base card's hot
    // entry (HN's B/24/0, J; J3 plan review r1 L I-1), not its live base
    // card HN1's: the line, and the verdict on HN's shape 1.
    let ah = ah(&hn);
    let o = los_on(&[&ah, &hn, &hn1], "hot --held @0");
    exit(&o, 0);
    has_line(
        &err(&o),
        &format!(
            "warning: card {} is retired: `hot` names its hot child B/24/0 (letter {x0}); the live chain's hot child is now B/24/1 (letter {x1}): if the device held {x1}, run this again with the live card {} as the card and this one with `--card`",
            ah.digest, hn1.digest
        ),
    );
    assert_eq!(v_retired_lines(&o).len(), 1, "stderr:\n{}", err(&o));
    has_line(
        &out(&o),
        &format!(
            "EMERGENCY. Whoever holds the hot device can spend shape 1 of card {d} now without anyone else: {x0} alone meets its threshold. Sweep shape 1 of card {d} first.",
            d = hn.digest
        ),
    );
    has_line(
        &out(&o),
        &format!("sweep order: shape 1 of card {}", hn.digest),
    );
}
````

#### Edit R303: `crates/mr-cli/tests/fj3_los.rs` (append)

````rust

/// TRACE `fj3_flag_sibling_values` (spec §5f *What it checks*, steps 1 and
/// 3, `--sibling`; J3-PLAN-OPEN Q7, C+; plan step V). Mutations it kills:
/// `--sibling` without its `value_parser` (`foo` exits 1, not 2) and the
/// "sibling <k>: " prefix dropped (or `--sibling` values not decoded).
#[test]
fn fj3_flag_sibling_values() {
    let n = n();
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&["--sibling", "foo"]));
    let o = los(&a);
    exit(&o, 2);
    holds(&err(&o), "a card argument is not an mr1 string");
    // An md1 card is refused, as line 2a says (J3 plan review r1 `front`
    // I-1): a public md1 string (`pr41_build.rs`'s).
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&[
        "--sibling",
        "md15z874anyywql6hkvs3cel40veprj5qqcyntjsd9y4qhe3apzkk799hnktfndfg9c7jststeh4rff28",
    ]));
    let o = los(&a);
    exit(&o, 2);
    holds(
        &err(&o),
        "a card argument is an md1 string (not echoed), not an mr1 string; a card is its mr1 strings",
    );
    let mut a = los_args(&[&n], "ms1@2 --held @0");
    a.extend(s(&["--sibling", "mr1xyz"]));
    let o = los(&a);
    exit(&o, 1);
    assert!(
        err(&o).lines().any(|l| l.starts_with("mr: sibling 1: ")),
        "sibling 1:\n{}",
        err(&o)
    );
    assert!(out(&o).is_empty(), "no triage:\n{}", out(&o));
}
````

#### Edit E300: `design/TRACE_mr_v0_1.md` (replace)

````
| §5f | L22919 | "the not-linked refusal (AT12's texts) refuses, exit 1" | N with `--card <X's strings>`, `ms1@2 --held @0`: exit 1, AT12's not-linked text naming X ("card <dX> names no card given: it is not a later card of this set; ask the sender") | P | FJ3 | fj3_refuse_not_linked | |
````

````
| §5f | L22919 | "the not-linked refusal (AT12's texts) refuses, exit 1" | N with `--card <X's strings>`, `ms1@2 --held @0`: exit 1, AT12's not-linked text naming N, the first card given linked to no other (§5d *Not linked*: N and X are both first cards; measured by the J3 plan) ("card <dN> names no card given: it is not a later card of this set; ask the sender"); nothing on stdout | P | FJ3 | fj3_refuse_not_linked | |
````

