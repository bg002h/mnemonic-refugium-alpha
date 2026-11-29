#[test]
#[ignore = "needs bitcoind: scripts/regtest-spend/run.sh"]
fn m14_regtest_hot_lost_step3_new_set() {
    // §7a hot loss step (3), per shape (fold J slice J3): a successor of the
    // compromised card (`--supersedes`) replaces the hot seat with the next
    // child of the same parent (H-K: `--replace @2 --hot-child A:24`),
    // giving `--retire-child` for every other child on the lost device's
    // line and every card of another set that holds a child of the parent
    // as `--sibling`; the search takes an index strictly above each and
    // never takes X; a successor takes no `--hot-on`, and `create` refuses
    // `--hot-on` to a compromised card. (The command `mr lost-or-stolen`
    // prints for this, AT47, is run by `fj3_at47_hk_runs`; here the
    // successor's parts are §5d's, written out.)
    let Some(core) = Core::start("hot_lost_step3_new_set") else {
        return;
    };
    // The device held two children: 24/0 (S1's hot seat, X) and 24/1 (S3's
    // cheap wallet; S3, another set, is not compromised).
    let s1 = mint(&cr_hot(&core, &hot_template(), 2, 0).with(&["--first-hot-child", "A"]));
    let mut c3 = siblings(cr(&core, &oh_template()), &[&s1]);
    c3.seat_map_off = true;
    for j in 0..2 {
        c3.rounds.insert(j, 2);
    }
    let s3 = mint(&c3.seeds_of(&[0, 1]).with(&["--hot-child", "A:24"]));
    let (x0, x1) = (s1.child.unwrap(), s3.child.unwrap());
    assert_eq!((x0, x1), (0, 1));
    // The successor: S1's seats @0 and @1 carried at round 0 (their keys as
    // S1 was made with them), S1's consent flag `--small-delta`.
    let keys = cr_hot(&core, &hot_template(), 2, 0);
    let successor = |extra: &[&str]| {
        let mut a: Vec<String> = [
            "create",
            "--supersedes",
            &s1.card.joined(),
            "--no-other-addenda",
            "--replace",
            "@2",
            "--hot-child",
            "A:24",
            "--retire-child",
            &format!("A/24/{x1}"),
            "--sibling",
            &s3.card.joined(),
            "--network",
            "regtest",
        ]
        .iter()
        .map(|x| (*x).to_owned())
        .collect();
        a.extend(core.tip_args());
        a.push("--keys".into());
        a.push(format!("@0={}", keys.record(0)));
        a.push(format!("@1={}", keys.record(1)));
        a.extend(s1.card.seeds_args());
        a.extend(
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
        a.extend(extra.iter().map(|x| (*x).to_owned()));
        a
    };
    // `create` asks whether S3, whose child fills no seat, is the owner's
    // own card: yes.
    let own = format!("yes\n{DEVICE}");
    let o = m13a_common::run_with_stdin(&successor(&[]), &own);
    code(&o, 0);
    let d1 = line_starting_out(&s1.out, "card digest: ");
    assert!(
        out(&o).lines().any(|l| l.starts_with("shape 0 (id ")
            && l.ends_with(&format!(": replaces shape 0 of card {d1}: sweep its funds"))),
        "AT9: the successor's shape 0 replaces S1's:\n{}",
        out(&o)
    );
    let xn: u32 = out(&o)
        .lines()
        .find_map(|l| {
            l.strip_prefix("hot child: child 24/")
                .and_then(|r| r.split(' ').next())
                .and_then(|n| n.parse().ok())
        })
        .expect("the successor's hot child");
    assert!(xn > x1 && xn != x0, "an index above every retired child, never X: {xn}");
    let dn = line_starting_out(&o, "card digest: ");
    let n = RtCard::minted(&o, s1.card.seeds.clone());
    // A successor takes no `--hot-on`.
    let o = m13a_common::run_with_stdin(&successor(&["--hot-on", &s3.id]), &own);
    code(&o, 2);
    has(
        &o,
        "error: the argument '--supersedes <mr1>' cannot be used with '--hot-on <set-id>'",
    );
    lacks(&o, "card digest:");
    // `create` refuses `--hot-on` to a compromised card.
    let o = siblings(cr_hot(&core, &hot_template(), 2, 3), &[&s1, &s3])
        .with(&["--compromised", &s1.id, "--hot-on", &s1.id])
        .run_in(&own);
    code(&o, 1);
    has(
        &o,
        &format!(
            "set {} is compromised: its hot child is the thief's key",
            s1.id
        ),
    );
    // On Core the successor's hot key is neither child of the device: they
    // fill no seat there, its own child fills the hot seat.
    let a = n.addr(&core, 0, 0, 0, &["--kits-updated", &dn]);
    core.fund(&a, 1.0);
    let (m, _) = n.for_spend(&core, 0, 0, &[]);
    watch(&core, "new", &[&m]);
    assert_eq!(
        signer(&core, "x", &[&m], &[child_of_a(x0), child_of_a(x1)]),
        0,
        "no child of the device fills a seat"
    );
    assert_eq!(
        signer(&core, "xn", &[&m], &[child_of_a(xn)]),
        2,
        "X′ fills the hot seat"
    );
}
