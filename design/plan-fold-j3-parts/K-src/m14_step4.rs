#[test]
#[ignore = "needs bitcoind: scripts/regtest-spend/run.sh"]
fn m14_regtest_hot_lost_step4() {
    // §7a hot loss step (4), per shape (fold J slice J3): sweep the rest of
    // each compromised shape into the successor, by the destination rule
    // (its (b) names this card's successor), taking each destination from
    // `mr address` on the successor in the shape the successor reports as
    // replacing it (AT9), and keep the old card, still labelled
    // compromised: its `export` still scans X's accounts.
    let Some(core) = Core::start("hot_lost_step4") else {
        return;
    };
    let s1 = mint(&cr_hot(&core, &hot_template(), 2, 0).with(&["--first-hot-child", "A"]));
    let x = s1.child.unwrap();
    let a = s1.card.addr(&core, 0, 0, 0, &[]);
    let b = s1.card.addr(&core, 0, 0, 1, &["--change"]);
    core.fund(&a, 1.0);
    core.fund(&b, 1.0);
    // The successor (H-K, as step (3)'s; no other child was on the device).
    let made_with = cr_hot(&core, &hot_template(), 2, 0);
    let mut c: Vec<String> = [
        "create",
        "--supersedes",
        &s1.card.joined(),
        "--no-other-addenda",
        "--replace",
        "@2",
        "--hot-child",
        "A:24",
        "--no-other-cards-on-these-paths",
        "--network",
        "regtest",
    ]
    .iter()
    .map(|x| (*x).to_owned())
    .collect();
    c.extend(core.tip_args());
    c.push("--keys".into());
    c.push(format!("@0={}", made_with.record(0)));
    c.push(format!("@1={}", made_with.record(1)));
    c.extend(s1.card.seeds_args());
    c.extend(
        [
            "--role",
            "alice=creator:A",
            "--role",
            "bob=heir:B",
            "--small-delta",
        ]
        .iter()
        .map(|x| (*x).to_owned()),
    );
    let o = m13a_common::run_with_stdin(&c, DEVICE);
    code(&o, 0);
    let d1 = line_starting_out(&s1.out, "card digest: ");
    let at9 = out(&o)
        .lines()
        .find(|l| l.starts_with("shape 0 (id "))
        .expect("AT9")
        .to_owned();
    assert!(
        at9.ends_with(&format!(": replaces shape 0 of card {d1}: sweep its funds")),
        "AT9: {at9}"
    );
    let dn = line_starting_out(&o, "card digest: ");
    let n = RtCard::minted(&o, s1.card.seeds.clone());
    // The destination: `mr address` on the successor, in its shape 0 (the
    // shape AT9 says replaces S1's), its kits updated.
    let dest = n.addr(&core, 0, 0, 0, &["--shape", "0", "--kits-updated", &dn]);
    let (m, o) = s1.card.for_spend(&core, 0, 0, &["--compromised"]);
    has(
        &o,
        "  (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)",
    );
    watch(&core, "relict", &[&m]);
    signer(&core, "owner_a", &[&m], &s1.card.seeds[..1]);
    sweep(
        &core,
        "relict",
        &[&m],
        &dest,
        &["owner_a"],
        Locks {
            fee_rate: Some(20.0),
            ..Locks::default()
        },
    )
    .expect("the rest of the compromised shape");
    core.mine(1);
    assert!(core.balance_of(&dest) > 1.9);
    // The old card is kept: its export still scans X's accounts, and finds
    // nothing.
    let ex = s1.card.run(&core, "export", &["--no-child-discovery"]);
    code(&ex, 0);
    has(&ex, &format!("entry A/24/{x}:86:0"));
    assert_eq!(scan(&core, &export_descs(&ex)), 0.0);
}
