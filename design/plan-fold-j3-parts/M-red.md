### Step 1 (RED), section M's edits: `member --for-spend` in card seats and the cross-verb audit

Section M's share of the RED commit: seven edit blocks, R100 to R106, in
three files. R100 and R105 append section M's fixtures to `fj3_common`
(each item prefixed `m_`/`M_` and naming its rows); R101 and R106 append
the 14 rows to `fj3_member.rs` (the TRACE row `fj3_member_renumbered_shape_paths`
and 13 rows the plan adds: M-planowned's TRACE rows); R102 to R104 rewrite
the J1 guard row `fj1_first_card_outputs_gain_only_j1_lines` to re-pin, line
by line, the four lines Build impact (14) changes in its runs `j3/decode`
and `j3/export` (stdout of `decode` kept as text, of `export` as a hash).
No TRACE row text needs an E block: every literal of
`fj3_member_renumbered_shape_paths` was measured true at step M.

At RED (the lead's skeleton `2abac883` + these blocks, measured by section
M): `cargo nextest run --locked --no-fail-fast`: `4026 tests run: 4011
passed, 15 failed, 35 skipped`; the 15 are the 14 rows and
`fj1_first_card_outputs_gain_only_j1_lines`, each on its first literal
("no line …" / "head line absent: …"), none on a fixture.

#### Edit R100: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust

// ---- section M: `member --for-spend` in card seats, the cross-verb audit ----

/// `mr member <RV's strings> --network testnet --shape 1 --epoch 0 --slot 0
/// --for-spend [--compromised] --seeds "<seeds>" --keys <plates> --height H
/// --time T`, as the rows write it (each plate one argument); the output,
/// unchecked. Rows `fj3_member_renumbered_shape_paths`,
/// `fj3_member_renumbered_recipe_lines`.
pub fn m_rv_spend(rv: &Made, compromised: bool, seeds: &str, plates: &[String]) -> Output {
    let mut a = vec!["member".to_owned()];
    a.extend(rv.strings.iter().cloned());
    a.extend(s(&[
        "--network",
        "testnet",
        "--shape",
        "1",
        "--epoch",
        "0",
        "--slot",
        "0",
        "--for-spend",
    ]));
    if compromised {
        a.push("--compromised".to_owned());
    }
    a.push("--seeds".to_owned());
    a.push(seeds.to_owned());
    a.push("--keys".to_owned());
    a.extend(plates.iter().cloned());
    a.extend(tip_args("testnet"));
    mr(&a)
}

/// `mr <verb> <m's strings> --network testnet --shape 1 --epoch 1 --slot 0
/// [--index 0] --seeds "<seed B's words>" --keys <m's @1 plate> <m's @2
/// plate> <alice's seat checks> --height H --time T` (`--index 0` for
/// `address`): Alice's run of her own kit at RV's or SK's first receivable
/// member; the output, unchecked. Rows `fj3_member_renumbered_cost_lines`,
/// `fj3_member_renumbered_single_key_line`,
/// `fj3_address_renumbered_single_key_line`.
pub fn m_alice_run(verb: &str, m: &Made) -> Output {
    let mut a = vec![verb.to_owned()];
    a.extend(m.strings.iter().cloned());
    a.extend(s(&[
        "--network",
        "testnet",
        "--shape",
        "1",
        "--epoch",
        "1",
        "--slot",
        "0",
    ]));
    if verb == "address" {
        a.extend(s(&["--index", "0"]));
    }
    a.push("--seeds".to_owned());
    a.push(crate::fj1_common::words('B', 0));
    a.push("--keys".to_owned());
    a.push(m.plate(1));
    a.push(m.plate(2));
    a.extend(m.seat_check_args("alice"));
    a.extend(tip_args("testnet"));
    mr(&a)
}

/// SK's shape 1 block (the cross-verb audit): card seat @2 (F) alone spends
/// now, and is the shape's own `@0`.
pub const M_SK_BLOCK_1: &str =
    "template wsh(or_d(pk(@2),and_v(v:pkh(@0),after(999000))))\nslots none\ndelta-blocks 52560";

/// Fixture SK (the cross-verb audit, FOLLOWUPS
/// `mr-fold-j3-cross-verb-local-seat-audit`): RV's command with RV's shape
/// 0 and [`M_SK_BLOCK_1`] as shape 1 (shape 1's own `@0` is card seat @2,
/// its `@1` card seat @0). Asserts that `create` names shape 1's lone F
/// path by its card seat ("shape 1:   the @2 path: …", `create`'s cost
/// line). Rows `fj3_member_renumbered_single_key_line`,
/// `fj3_address_renumbered_single_key_line`.
pub fn m_sk() -> Made {
    let m = create(&three_seats(&[RV_BLOCKS[0], M_SK_BLOCK_1]));
    assert!(
        m.lines()
            .iter()
            .any(|l| l.starts_with("shape 1:   the @2 path: ")),
        "SK: no shape 1 line for the @2 path in:\n{}",
        m.stdout
    );
    m
}
````

#### Edit R101: `crates/mr-cli/tests/fj3_member.rs` (append)

````rust

/// TRACE `fj3_member_renumbered_shape_paths` (review r4 I-2; J3 plan
/// must-decide `mr-fold-j3-r4-member-renumbered-paths`, option A+; plan step
/// M). Mutations it kills: `spend_path_lines` printing the evaluator's own
/// path (B: "path @0, @1"); `share_text` over the shape's own sets (B: "the
/// rest: @1"); `path_verdict` comparing own sets with card signers (C: "give
/// 1 of the 2"); `single_key_lines_of` filtering or printing by the shape's
/// own seat (C: no key line; F: "key @2 alone spends now"); `heir_shape`
/// comparing own sets with card seeds (C: `mr address`'s destination; F:
/// the heir's).
#[test]
fn fj3_member_renumbered_shape_paths() {
    let rv = rv();
    let b = m_rv_spend(&rv, true, &words('B', 0), &[rv.plate(1), rv.plate(2)]);
    exit(&b, 0);
    let t = err(&b);
    has_line(
        &t,
        "  path @0, @2: your seeds give 1 of the 2 signatures it needs; the rest: @2; open now",
    );
    has_line(
        &t,
        "  path @1: nothing you gave signs it: it needs @1; open now",
    );
    lacks(&t, "the rest: @1");
    let c = m_rv_spend(&rv, true, &words('C', 1), &[rv.plate(0), rv.plate(2)]);
    exit(&c, 0);
    let t = err(&c);
    has_line(
        &t,
        "  path @0, @2: nothing you gave signs it: it needs @0, @2; open now",
    );
    has_line(&t, "  path @1: your seeds sign it; open now");
    has_line(&t, "warning: key @1 alone spends now");
    lacks(&t, "the rest: @1");
    let f = m_rv_spend(&rv, true, &words('F', 2), &[rv.plate(0), rv.plate(1)]);
    exit(&f, 0);
    let t = err(&f);
    lacks(&t, "your seeds sign it");
    lacks(&t, "alone spends");
    lacks(&t, "the rest: @1");
    // The heir test, on plain `--for-spend` runs (the `--compromised` runs
    // skip it).
    let c = m_rv_spend(&rv, false, &words('C', 1), &[rv.plate(0), rv.plate(2)]);
    exit(&c, 0);
    let t = err(&c);
    holds(
        &t,
        "DESTINATION is an address of a wallet of your own, never this card's",
    );
    assert!(
        t.lines()
            .any(|l| l.starts_with("if you are an heir spending after the owner")),
        "no heir line in:\n{t}"
    );
    let f = m_rv_spend(&rv, false, &words('F', 2), &[rv.plate(0), rv.plate(1)]);
    exit(&f, 0);
    let t = err(&f);
    holds(&t, "DESTINATION is the address `mr address` gave");
    assert!(
        !t.lines().any(|l| l.starts_with("if you are an heir")),
        "an heir line in:\n{t}"
    );
}

/// TRACE `fj3_member_renumbered_recipe_lines` (Build impact (13), the spend
/// recipe's per-path lines; plan step M). Mutations it kills:
/// `spend_recipe` printing the evaluator's own path (B: "the @0, @1
/// path"); its `path_verdict` over the shape's own sets (C: the @1 path not
/// listed first, and "give 1 of the 2" on it).
#[test]
fn fj3_member_renumbered_recipe_lines() {
    let rv = rv();
    let b = m_rv_spend(&rv, true, &words('B', 0), &[rv.plate(1), rv.plate(2)]);
    exit(&b, 0);
    let t = err(&b);
    in_order(
        &t,
        &[
            "  the @0, @2 path: no lock: the defaults work (your seeds give 1 of the 2 signatures it needs; the rest: @2; build its PSBT here and have the other signers sign it in step (4))".to_owned(),
            "  the @1 path: `locktime` 999000 (final at the next block once the tip's height is at least it), every input's `sequence` below 0xffffffff (nothing you gave signs it: it needs @1; skip it, or add the keys it needs)".to_owned(),
        ],
    );
    let c = m_rv_spend(&rv, true, &words('C', 1), &[rv.plate(0), rv.plate(2)]);
    exit(&c, 0);
    let t = err(&c);
    in_order(
        &t,
        &[
            "  the @1 path: `locktime` 999000 (final at the next block once the tip's height is at least it), every input's `sequence` below 0xffffffff (your seeds sign it)".to_owned(),
            "  the @0, @2 path: no lock: the defaults work (nothing you gave signs it: it needs @0, @2; skip it, or add the keys it needs)".to_owned(),
        ],
    );
}

/// TRACE `fj3_member_renumbered_cost_lines` (Build impact (14), `member`'s
/// cost lines; plan step M). Mutation it kills: `member` printing
/// `cost::cost_lines` of the evaluator's own paths ("the @0, @1 path" and
/// "the @2 path").
#[test]
fn fj3_member_renumbered_cost_lines() {
    let rv = rv();
    let o = m_alice_run("member", &rv);
    exit(&o, 0);
    let t = out(&o);
    has_line(
        &t,
        "shape 1: the @0, @2 path: 104.25 vB; fee at 5 / 20 / 100 sat/vB: 522 / 2,085 / 10,425 sat; sweep of 1 / 5 / 20 UTXOs: 157.75 / 574.75 / 2,138.5 vB",
    );
    has_line(
        &t,
        "shape 1: the @1 path: 95.0 vB; fee at 5 / 20 / 100 sat/vB: 475 / 1,900 / 9,500 sat; sweep of 1 / 5 / 20 UTXOs: 148.5 / 528.5 / 1,953.5 vB",
    );
    lacks(&t, "the @0, @1 path");
}

/// TRACE `fj3_member_renumbered_single_key_line` (Build impact (13),
/// `single_key_lines_of` with no `--for-spend`; plan step M). Mutation it
/// kills: `single_key_lines_of` printing the shape's own seat ("key @0
/// alone spends now").
#[test]
fn fj3_member_renumbered_single_key_line() {
    let sk = m_sk();
    let o = m_alice_run("member", &sk);
    exit(&o, 0);
    let t = err(&o);
    has_line(&t, "warning: key @2 alone spends now");
    lacks(&t, "key @0 alone spends");
}

/// TRACE `fj3_address_renumbered_single_key_line` (Build impact (14),
/// `address`'s single-key line; plan step M). Mutation it kills: `address`
/// calling `single_key_lines` without the shape's mapping ("key @0 alone
/// spends now").
#[test]
fn fj3_address_renumbered_single_key_line() {
    let sk = m_sk();
    let o = m_alice_run("address", &sk);
    exit(&o, 0);
    let t = err(&o);
    has_line(&t, "warning: key @2 alone spends now");
    lacks(&t, "key @0 alone spends");
}

/// TRACE `fj3_export_renumbered_member_labels` (Build impact (14),
/// `export::member_unlocks`; FOLLOWUPS
/// `mr-fold-j3-cross-verb-local-seat-audit`; plan step M). Mutation it
/// kills: `member_unlocks` labelling the evaluator's own paths ("@0, @1 any
/// time; @2 from height …").
#[test]
fn fj3_export_renumbered_member_labels() {
    let rv = rv();
    let mut a = vec!["export".to_owned()];
    a.extend(rv.strings.iter().cloned());
    a.extend(s(&["--network", "testnet", "--seeds"]));
    a.push(words('C', 1));
    a.push("--keys".to_owned());
    a.push(rv.plate(0));
    a.push(rv.plate(2));
    a.extend(crate::root_fixtures::tip_args("testnet"));
    let o = mr(&a);
    exit(&o, 0);
    let t = out(&o);
    let d8 = &rv.digest[..8];
    let id1 = &ids(&rv)[1];
    has_line(
        &t,
        &format!(
            "member (0, 0) [card {d8}]: chain 2, change chain 3; @0, @2 any time; @1 from height 999,000 (reached); shape 1 (id {id1})"
        ),
    );
    lacks(&t, "@0, @1 any time");
}
````

#### Edit R102: `crates/mr-cli/tests/fj1_guard.rs` (insert-before)

````rust
const SEAT_CHECK_LINES: [(&str, &str, &str); 6] = [
````

````rust
/// The base's stdout lines that the J3 plan's step M re-pins (J3 Build
/// impact (14): `decode`'s deadline lines name a later shape's paths by
/// their card seats): (run, base line, head line). Fixture J3's shape 1
/// maps its own `@5` to card seat @6, its shape 2 its own `@2` to card seat
/// @3.
const J3_CARD_SEAT_LINES: [(&str, &str, &str); 2] = [
    (
        "j3/decode",
        "  slot 0 at epoch 0: the @5 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)",
        "  slot 0 at epoch 0: the @6 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)",
    ),
    (
        "j3/decode",
        "  slot 0 at epoch 0: the @2 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)",
        "  slot 0 at epoch 0: the @3 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)",
    ),
];

/// The base's stdout lines of a run the base keeps only as a hash that the
/// J3 plan's step M re-pins (J3 Build impact (14): `export`'s member labels
/// name a later shape's seats by their card seats): (run, base line, head
/// line). Each head line is put back to its base line before the hash is
/// compared.
const J3_CARD_SEAT_HASHED_LINES: [(&str, &str, &str); 2] = [
    (
        "j3/export",
        "member (0, 0) [card 51b62c5e]: chain 2, change chain 3; 3 of @0, @1, @2, @3, @4 any time; @5 each UTXO's confirmation + 52,560 blocks; shape 1 (id f73e2a07)",
        "member (0, 0) [card 51b62c5e]: chain 2, change chain 3; 3 of @0, @1, @2, @4, @5 any time; @6 each UTXO's confirmation + 52,560 blocks; shape 1 (id f73e2a07)",
    ),
    (
        "j3/export",
        "member (0, 0) [card 51b62c5e]: chain 4, change chain 5; @0, @1 any time; @2 each UTXO's confirmation + 52,560 blocks; shape 2 (id 4bf89142)",
        "member (0, 0) [card 51b62c5e]: chain 4, change chain 5; @4, @5 any time; @3 each UTXO's confirmation + 52,560 blocks; shape 2 (id 4bf89142)",
    ),
];

````

#### Edit R103: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````rust
                    if what == "stdout" {
                        for (run, list) in LATER_CARD_LINES {
````

````rust
                    if what == "stdout" {
                        for (run, base_line, head_line) in J3_CARD_SEAT_LINES {
                            if run != name {
                                continue;
                            }
                            let at: Vec<usize> = was
                                .iter()
                                .enumerate()
                                .filter(|(_, l)| l.as_str() == base_line)
                                .map(|(i, _)| i)
                                .collect();
                            assert_eq!(at.len(), 1, "{name}: base line absent: {base_line}");
                            assert!(
                                hs.lines().any(|l| l == head_line),
                                "{name}: head line absent: {head_line}"
                            );
                            was[at[0]] = head_line.to_owned();
                        }
                        for (run, list) in LATER_CARD_LINES {
````

#### Edit R104: `crates/mr-cli/tests/fj1_guard.rs` (replace)

````rust
                None => {
                    assert_eq!(
                        kept.len() as u64,
                        b["stdout_lines"].as_u64().expect("stdout_lines"),
                        "{name}: {what}: line count without J1's lines"
                    );
                    assert_eq!(
                        sha(&canon(&kept)),
````

````rust
                None => {
                    let mut kept = kept;
                    if what == "stdout" {
                        for (run, base_line, head_line) in J3_CARD_SEAT_HASHED_LINES {
                            if run != name {
                                continue;
                            }
                            let at: Vec<usize> = kept
                                .iter()
                                .enumerate()
                                .filter(|(_, l)| **l == head_line)
                                .map(|(i, _)| i)
                                .collect();
                            assert_eq!(at.len(), 1, "{name}: head line absent: {head_line}");
                            kept[at[0]] = base_line;
                        }
                    }
                    assert_eq!(
                        kept.len() as u64,
                        b["stdout_lines"].as_u64().expect("stdout_lines"),
                        "{name}: {what}: line count without J1's lines"
                    );
                    assert_eq!(
                        sha(&canon(&kept)),
````

#### Edit R105: `crates/mr-cli/tests/fj3_common/mod.rs` (append)

````rust

/// RV's shape 1 template (review r4 I-1), whose own `@0, @1, @2` are card
/// seats @0, @2, @1.
pub const M_RV_SHAPE_1: &str = "wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),after(999000))))";

/// Fixture RVR (the cross-verb audit): RV's command with RV's shape 0 and,
/// as shape 1, [`M_RV_SHAPE_1`] over the slot table `rows` (one rows file,
/// slot 0 then slot 1), the block's `extra` lines (each ended by a newline)
/// and `delta-blocks 52560`, then `flags` (create's consents). Rows
/// `fj3_member_renumbered_guard_texts`, `fj3_address_renumbered_guard_texts`,
/// `fj3_member_renumbered_member_lines`,
/// `fj3_address_renumbered_member_lines`, `fj3_decode_renumbered_shape_lines`,
/// `fj3_current_renumbered_lines`.
pub fn m_rvr(rows: &str, extra: &str, flags: &[&str]) -> Made {
    let f = crate::root_fixtures::write_shapes_file(&format!("{rows}\n"));
    let b1 = format!("template {M_RV_SHAPE_1}\nslots {f}\n{extra}delta-blocks 52560");
    let mut a = three_seats(&[RV_BLOCKS[0], &b1]);
    a.extend(s(flags));
    create(&a)
}

/// Fixture OL (the cross-verb audit): RV's command with RV's shape 0 and,
/// as shape 1, `wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),older(52560))))`,
/// `slots none` (C's path a relative lock). Rows
/// `fj3_member_renumbered_member_lines`, `fj3_decode_renumbered_shape_lines`,
/// `fj3_current_renumbered_lines`.
pub fn m_ol() -> Made {
    create(&three_seats(&[
        RV_BLOCKS[0],
        "template wsh(or_d(multi(2,@0,@2),and_v(v:pkh(@1),older(52560))))\nslots none",
    ]))
}

/// `mr <verb> <m's strings> --network testnet <args> --seeds "<seed B's
/// words>" "<seed C's words>" "<seed F's words>" --height H --time T` (every
/// seat a seed); the output, unchecked. Rows
/// `fj3_member_renumbered_guard_texts`, `fj3_address_renumbered_guard_texts`,
/// `fj3_member_renumbered_member_lines`,
/// `fj3_address_renumbered_member_lines`.
pub fn m_seeded(verb: &str, m: &Made, args: &[&str]) -> Output {
    let mut a = vec![verb.to_owned()];
    a.extend(m.strings.iter().cloned());
    a.extend(s(&["--network", "testnet"]));
    a.extend(s(args));
    a.push("--seeds".to_owned());
    a.push(crate::fj1_common::words('B', 0));
    a.push(crate::fj1_common::words('C', 1));
    a.push(crate::fj1_common::words('F', 2));
    a.extend(tip_args("testnet"));
    mr(&a)
}

/// `mr <verb> <m's strings> --network testnet <args>`, with the tip unless
/// `verb` is `decode` (which takes none); the output, unchecked. Rows
/// `fj3_decode_renumbered_shape_lines`, `fj3_decode_addendum_seat_lines`,
/// `fj3_current_renumbered_lines`.
pub fn m_plain(verb: &str, m: &Made, args: &[&str]) -> Output {
    let mut a = vec![verb.to_owned()];
    a.extend(m.strings.iter().cloned());
    a.extend(s(&["--network", "testnet"]));
    a.extend(s(args));
    if verb != "decode" {
        a.extend(tip_args("testnet"));
    }
    mr(&a)
}

/// Fixture ADD0 (J3 plan review r1 M I-1): an addendum of N whose shape 0,
/// `wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@2),after(999000))))` (stored
/// `multi(2,@0,@1)…pkh(@2)`, mapping [0, 3, 2]), has the slot table `off
/// keep` and `delta-blocks 52560`: A's command otherwise (`--word1 @3=<G>`,
/// `--keys` B0r0 F2r0 G3r0, A's roles), with `--reorder-slot
/// --lockup-slot`. Row `fj3_create_addendum_shape0_lines`.
pub fn m_add0_rows(n: &Made) -> Made {
    let f = crate::root_fixtures::write_shapes_file("off keep\n");
    let b0 = format!(
        "template wsh(or_d(multi(2,@0,@3),and_v(v:pkh(@2),after(999000))))\nslots {f}\ndelta-blocks 52560"
    );
    let mut a = s(&[
        "--addendum-to",
        &n.value(),
        "--no-other-addenda",
        "--shapes",
        &crate::fj1_common::shapes(&[&b0]),
        "--word1",
        &format!("@3={}", crate::fj1_common::word1('G', 3)),
        "--keys",
    ]);
    a.extend([
        crate::fj1_common::key('B', 0, 0),
        crate::fj1_common::key('F', 2, 0),
        crate::fj1_common::key('G', 3, 0),
    ]);
    a.extend(crate::fj1_common::roles(&crate::fj1_common::A_ROLES));
    a.extend(s(&["--reorder-slot", "--lockup-slot"]));
    create(&a)
}
````

#### Edit R106: `crates/mr-cli/tests/fj3_member.rs` (append)

````rust

/// TRACE `fj3_member_renumbered_guard_texts` (Build impact (14), `member`'s
/// hand-out guardrail texts; plan step M). Mutations it kills: `member`
/// printing `handout::checks`' refusal (legs 1, 3, 4, 5) or warnings (legs
/// 2, 6) of the evaluator's own paths.
#[test]
fn fj3_member_renumbered_guard_texts() {
    let at = ["--shape", "1", "--epoch", "1", "--slot", "1"];
    // (1) The reorder refusal and the lock-up's opening lines.
    let ok = m_rvr("off keep", "", &["--reorder-slot", "--lockup-slot"]);
    let o = m_seeded("member", &ok, &at);
    exit(&o, 1);
    let t = err(&o);
    holds(
        &t,
        "the row removes every path opening before the @1 path at slot 0 (the @0, @2 path): epoch 1, deposit-to-deadline gaps 4,320 to 51,560 blocks",
    );
    holds(&t, "the @1 path opens at height 1,051,560 (≈ 2031-02-02)");
    lacks(&t, "the @0, @1 path");
    // (2) The same with the consents: the warnings.
    let mut consented = at.to_vec();
    consented.extend(["--lockup-slot", "--reorder-slot"]);
    let o = m_seeded("member", &ok, &consented);
    exit(&o, 0);
    let t = err(&o);
    has_line(
        &t,
        "warning: the order of paths is already inverted for a deposit now: the @1 path opens before the @0, @2 path",
    );
    has_line(
        &t,
        "warning: the @1 path opens at height 1,051,560 (≈ 2031-02-02)",
    );
    // (3) The clamped refusal.
    let sm = m_rvr("keep shift:-30", "", &["--accept-deadline"]);
    let o = m_seeded("member", &sm, &at);
    exit(&o, 1);
    holds(
        &err(&o),
        "slot 1, epoch 1: the @1 path has a lock clamped at its minimum",
    );
    // (4) The lock-up window refusal.
    let a0 = m_rvr(
        "add-deadline-height:0 keep",
        "",
        &["--lockup-slot", "--lockup-no-window", "--reorder-slot"],
    );
    let o = m_seeded("member", &a0, &at);
    exit(&o, 1);
    let t = err(&o);
    holds(
        &t,
        "slot 1, epoch 1: the @0, @2 path does not open --min-lead before the @1 path for a deposit at the tip",
    );
    holds(
        &t,
        "the @0, @2 path opens at height 1,051,560 (≈ 2031-02-02)",
    );
    // (5) The open refusal.
    let op = m_rvr("keep open", "", &[]);
    let o = m_seeded("member", &op, &at);
    exit(&o, 1);
    holds(
        &err(&o),
        "the @1 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1",
    );
    // (6) The open warning on a marked row with its consent.
    let ow = m_rvr("keep open", "own-wallet 1\n", &["--open-slot"]);
    let o = m_seeded("member", &ow, &at);
    exit(&o, 0);
    has_line(
        &err(&o),
        "warning: the @1 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1",
    );
}

/// TRACE `fj3_address_renumbered_guard_texts` (Build impact (14),
/// `address`'s hand-out guardrail texts and its migrating lines; plan step
/// M). Mutations it kills: `address` printing a refusal (leg 1), the
/// migrating lines (leg 1) or a warning (leg 2) of the evaluator's own
/// paths.
#[test]
fn fj3_address_renumbered_guard_texts() {
    let at = [
        "--shape", "1", "--epoch", "1", "--slot", "1", "--index", "0",
    ];
    let ao = m_rvr(
        "add-deadline-height:0 open",
        "",
        &["--lockup-slot", "--lockup-no-window", "--reorder-slot"],
    );
    let o = m_seeded("address", &ao, &at);
    exit(&o, 1);
    let t = err(&o);
    holds(
        &t,
        "the @1 path opens before the @0, @2 path, which opens first at slot 0: epoch 1, deposit-to-deadline gaps 4,320 to 51,560 blocks",
    );
    holds(
        &t,
        "if you are migrating: this row locked or switched off the path of @0, @2; at slot 0 that path spends: keep these funds off slot 0 by moving them to a row that is not open and keeps the path of @0, @2 locked or `off`",
    );
    lacks(&t, "path of @0, @1");
    let ow = m_rvr("keep open", "own-wallet 1\n", &["--open-slot"]);
    let o = m_seeded("address", &ow, &at);
    exit(&o, 0);
    has_line(
        &err(&o),
        "warning: the @1 path opens within the short-delay threshold of the deposit, ≈ 2030-03-17: epoch 1",
    );
}

/// TRACE `fj3_member_renumbered_member_lines` (Build impact (14), `member`'s
/// member lines, deadline lines, far-lock lines and unlocked-here line, the
/// `script:` line in card seats too (J3-PLAN-OPEN Q3, B); plan step M).
/// Mutations it kills: `member` printing `describe::member_lines`' `drops:`
/// (leg 1), leaving its `script:` line unmapped (leg 1: "pkh(@2)"), and printing
/// `describe::deadline_lines` (leg 2), `handout::path_opens_lines` (leg 3)
/// or `guard::unlocked_here_lines` (leg 4) of the evaluator's own seats.
#[test]
fn fj3_member_renumbered_member_lines() {
    let ok = m_rvr("off keep", "", &["--reorder-slot", "--lockup-slot"]);
    let o = m_seeded(
        "member",
        &ok,
        &[
            "--shape",
            "1",
            "--epoch",
            "1",
            "--slot",
            "1",
            "--lockup-slot",
            "--reorder-slot",
        ],
    );
    exit(&o, 0);
    let t = out(&o);
    has_line(&t, "shape 1: drops: @0, @2");
    has_line(&t, "shape 1: script: wsh(and_v(v:pkh(@1),after(1051560)))");
    let ol = m_ol();
    let o = m_seeded(
        "member",
        &ol,
        &["--shape", "1", "--epoch", "0", "--slot", "0"],
    );
    exit(&o, 0);
    has_line(
        &out(&o),
        "shape 1: slot 0 at epoch 0: the @1 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)",
    );
    let s1 = m_rvr("keep shift:+1", "", &[]);
    let o = m_seeded(
        "member",
        &s1,
        &["--shape", "1", "--epoch", "1", "--slot", "1"],
    );
    exit(&o, 0);
    has_line(&out(&o), "shape 1: @1 path opens 2031-12-28 (1.8 years)");
    let a0 = m_rvr(
        "add-deadline-height:0 keep",
        "",
        &["--lockup-slot", "--lockup-no-window", "--reorder-slot"],
    );
    let o = m_seeded(
        "member",
        &a0,
        &["--shape", "1", "--epoch", "1", "--slot", "0"],
    );
    exit(&o, 0);
    has_line(&out(&o), "shape 1: unlocked here: @0, @2; locked at slot 1");
}

/// TRACE `fj3_address_renumbered_member_lines` (Build impact (14),
/// `address`'s far-lock lines and unlocked-here line; plan step M).
/// Mutations it kills: `address` printing `handout::path_opens_lines` (leg
/// 1) or `guard::unlocked_here_lines` (leg 2) of the evaluator's own seats.
#[test]
fn fj3_address_renumbered_member_lines() {
    let s1 = m_rvr("keep shift:+1", "", &[]);
    let o = m_seeded(
        "address",
        &s1,
        &[
            "--shape", "1", "--epoch", "1", "--slot", "1", "--index", "0",
        ],
    );
    exit(&o, 0);
    has_line(&out(&o), "shape 1: @1 path opens 2031-12-28 (1.8 years)");
    let a0 = m_rvr(
        "add-deadline-height:0 keep",
        "",
        &["--lockup-slot", "--lockup-no-window", "--reorder-slot"],
    );
    let o = m_seeded(
        "address",
        &a0,
        &[
            "--shape", "1", "--epoch", "1", "--slot", "0", "--index", "0",
        ],
    );
    exit(&o, 0);
    has_line(&out(&o), "shape 1: unlocked here: @0, @2; locked at slot 1");
}

/// TRACE `fj3_decode_renumbered_shape_lines` (Build impact (14), `decode`'s
/// slot table and deadline lines; plan step M). Mutations it kills:
/// `decode` printing `describe::slot_lines` (leg 1) or
/// `describe::deadline_lines` (leg 2) of the evaluator's own seats.
#[test]
fn fj3_decode_renumbered_shape_lines() {
    let ok = m_rvr("off keep", "", &["--reorder-slot", "--lockup-slot"]);
    let o = m_plain("decode", &ok, &[]);
    exit(&o, 0);
    let t = out(&o);
    has_line(&t, "    drops: @0, @2");
    lacks(&t, "drops: @0, @1");
    let ol = m_ol();
    let o = m_plain("decode", &ol, &[]);
    exit(&o, 0);
    let t = out(&o);
    has_line(
        &t,
        "  slot 0 at epoch 0: the @1 path: deadline = each UTXO's confirmation + 52,560 blocks (≈ 328 days)",
    );
    lacks(&t, "the @2 path: deadline");
}

/// TRACE `fj3_decode_addendum_seat_lines` (Build impact (14), `decode` of an
/// addendum, whose shape 0 writes its mapping; plan step M). Mutations it
/// kills: `decode` reading an addendum's TLVs by its shape 0's own `@j`
/// (G's fingerprint at @1, and G's origin path at @1), and `decode`'s
/// one-shape origin-path branch still taken on an addendum (M37 reverted;
/// J3 plan review r1 M I-2).
#[test]
fn fj3_decode_addendum_seat_lines() {
    let n = n();
    let a = a(&n);
    let o = m_plain("decode", &a, &["--card", &n.value()]);
    exit(&o, 0);
    let t = out(&o);
    let fb = fp(&seed('B', 0));
    let fg = fp(&seed('G', 3));
    has_line(
        &t,
        &format!("seat fingerprints (the Fingerprints TLV): @0 {fb}, @1 none, @2 none, @3 {fg}"),
    );
    has_line(
        &t,
        "seat origin paths: @0 m/270028'/1'/0', @1 m/270028'/1'/1', @2 m/270028'/1'/2', @3 m/270028'/1'/3'",
    );
    assert_eq!(
        t.lines()
            .filter(|l| l.starts_with("seat origin paths: "))
            .count(),
        1,
        "one origin-path line in:\n{t}"
    );
    lacks(&t, "@1 m/270028'/1'/3'");
    lacks(&t, &format!("@1 {fg}"));
}

/// TRACE `fj3_current_renumbered_lines` (Build impact (14), `current`'s
/// path lines, its lead warning and its migrating lines; plan step M).
/// Mutations it kills: `current` printing its answer's lines (leg 1), its
/// warnings (leg 2) or `handout::migrating_lines` (leg 3) of the
/// evaluator's own seats.
#[test]
fn fj3_current_renumbered_lines() {
    let ol = m_ol();
    let o = m_plain("current", &ol, &["--shape", "1", "--lead", "30"]);
    exit(&o, 0);
    has_line(
        &out(&o),
        "shape 1: path @1 opens about 328 days after each deposit confirms: spend or refresh each UTXO before then (§7a)",
    );
    let o = m_plain("current", &ol, &["--shape", "1", "--lead", "400"]);
    exit(&o, 0);
    has_line(
        &err(&o),
        "warning: if this is an heir's path: at slot 0, path @1 opens 328 days after each deposit, before your lead of 400 days: use a to-deadline row (§10) or refresh each UTXO within 328 days",
    );
    let ao = m_rvr(
        "add-deadline-height:0 open",
        "",
        &["--lockup-slot", "--lockup-no-window", "--reorder-slot"],
    );
    let o = m_plain(
        "current",
        &ao,
        &["--shape", "1", "--lead", "30", "--slot", "1"],
    );
    exit(&o, 0);
    let t = out(&o);
    holds(
        &t,
        "shape 1: if you are migrating: this row locked or switched off the path of @0, @2; at slot 0 that path spends:",
    );
    lacks(&t, "path of @0, @1");
}

/// TRACE `fj3_create_addendum_shape0_lines` (Build impact (14), `create` of
/// an addendum, whose shape 0 writes its mapping: its guardrail lines, role
/// table and cost lines; plan step M; and its slot table and row echo, J3
/// plan review r1 M I-1). Mutations it kills: `create` printing shape 0's
/// `policy::guards` lines (leg 1), its role table (leg 2), its cost lines
/// (leg 3) or its slot table and row echo (leg 4, fixture ADD0) in shape 0's
/// own `@j`.
#[test]
fn fj3_create_addendum_shape0_lines() {
    let n = n();
    let a = a(&n);
    let t = &a.stdout;
    has_line(
        t,
        "slot 0: the @0, @3 path opens at height 1,000,000 (≈ 2030-03-17)",
    );
    let row = |i: u8, l: char| -> String {
        a.lines()
            .into_iter()
            .find(|x| x.starts_with(&format!("  @{i} (typed @{i}): letter {l}, ")))
            .unwrap_or_else(|| panic!("no role-table line for @{i} in:\n{t}"))
    };
    assert!(
        row(1, 'C').ends_with(": on no spending path"),
        "{}",
        row(1, 'C')
    );
    assert!(row(3, 'G').ends_with(": with @0"), "{}", row(3, 'G'));
    assert!(row(0, 'B').ends_with(": with @3"), "{}", row(0, 'B'));
    has_line(
        t,
        "  the @0, @3 path: 96.0 vB; fee at 5 / 20 / 100 sat/vB: 480 / 1,920 / 9,600 sat; sweep of 1 / 5 / 20 UTXOs: 149.5 / 533.5 / 1,973.5 vB",
    );
    // Leg 4: the slot table and the row echo of an addendum's shape 0.
    let add0 = m_add0_rows(&n);
    let t = &add0.stdout;
    has_line(t, "  drops: @0, @3");
    has_line(t, "slot 1: off: unit 0 = `multi(2,@0,@3)`");
    lacks(t, "drops: @0, @1");
}
````
