
#[test]
fn fj3_kit_at52_at73() {
    // TRACE: N's kit notes for carol (co-signer) end AT52 ("tell alice …
    // tell bob") then AT73 ("alice's journal …"); bob's (heir) end with
    // AT73 alone. Both after the block table, which ended them before J3.
    let n = n();
    assert_eq!(
        k_tail(&n, "carol", 3),
        k_lines(&[
            K_BLOCK_END,
            "If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign. If you cannot reach alice, tell bob",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "carol's notes:\n{}",
        n.stdout
    );
    assert_eq!(
        k_tail(&n, "bob", 2),
        k_lines(&[
            K_BLOCK_END,
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "bob's notes:\n{}",
        n.stdout
    );
}

#[test]
fn fj3_kit_at72() {
    // TRACE: N's alice kit ends with AT72 then AT73; N0's alice kit ends
    // with AT73 alone (no AT53 on a room-0 first card); N's command with
    // `--role alice=cosigner:B` in place of `--role alice=creator:B`: exit
    // 1, "mr: no role is the creator: add `--role NAME=creator:LETTERS`"
    // (no kit, so no card).
    let n = n();
    assert_eq!(
        k_tail(&n, "alice", 3),
        k_lines(&[
            K_BLOCK_END,
            "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "N's alice notes:\n{}",
        n.stdout
    );
    let n0 = n0();
    assert_eq!(
        k_tail(&n0, "alice", 2),
        k_lines(&[
            K_BLOCK_END,
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "N0's alice notes:\n{}",
        n0.stdout
    );
    let o = create_output(&swap(n_args(&[]), "alice=creator:B", "alice=cosigner:B"));
    exit(&o, 1);
    has_line(
        &err(&o),
        "mr: no role is the creator: add `--role NAME=creator:LETTERS`",
    );
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj3_kit_at52_heir_list() {
    // (plan step K, lesson (a): AT52's <heir>) two heirs: "tell bob or
    // erin"; three heirs, in `--role` order (dave, bob, erin, not sorted):
    // "tell dave, bob or erin"; each the co-signer's AT52, then AT73.
    let two = create(&k_n_roles_args(
        &[
            "alice=creator:B",
            "bob=heir:C",
            "carol=cosigner:F",
            "erin=heir:C",
        ],
        &[],
    ));
    assert_eq!(
        k_tail(&two, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("bob or erin")),
            k_at73("alice"),
        ],
        "two heirs:\n{}",
        two.stdout
    );
    let three = create(&k_n_roles_args(
        &[
            "alice=creator:B",
            "dave=heir:C",
            "carol=cosigner:F",
            "bob=heir:C",
            "erin=heir:C",
        ],
        &[],
    ));
    assert_eq!(
        k_tail(&three, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("dave, bob or erin")),
            k_at73("alice"),
        ],
        "three heirs:\n{}",
        three.stdout
    );
}

#[test]
fn fj3_kit_at52_no_heir() {
    // (plan step K, lesson (a): AT52 with no `heir` role) the second
    // sentence is left out: the co-signer's AT52 is the first sentence
    // alone, its period kept; no "If you cannot reach" anywhere.
    let m = create(&k_n_roles_args(
        &["alice=creator:B,C", "carol=cosigner:F"],
        &[],
    ));
    assert_eq!(
        k_tail(&m, "carol", 3),
        k_lines(&[
            K_BLOCK_END,
            "If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign.",
            "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page",
        ]),
        "no heir:\n{}",
        m.stdout
    );
    lacks(&m.stdout, "If you cannot reach");
}

#[test]
fn fj3_kit_at52_creator_named() {
    // (plan step K, lesson (a): AT52's and AT73's <creator>, "the first
    // such role in `--role` order") the creator given last in `--role`
    // order: every kit's AT73 and the co-signer's AT52 name alice, not the
    // first role; two creators: `create` refuses (exit 1), so <creator> is
    // never in doubt.
    let m = create(&k_n_roles_args(
        &["bob=heir:C", "carol=cosigner:F", "alice=creator:B"],
        &[],
    ));
    assert_eq!(
        k_tail(&m, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("bob")),
            k_at73("alice"),
        ],
        "{}",
        m.stdout
    );
    assert_eq!(
        k_tail(&m, "bob", 2),
        vec![K_BLOCK_END.to_owned(), k_at73("alice")],
        "{}",
        m.stdout
    );
    assert_eq!(
        k_tail(&m, "alice", 3),
        vec![K_BLOCK_END.to_owned(), k_at72().to_owned(), k_at73("alice")],
        "{}",
        m.stdout
    );
    let o = create_output(&k_n_roles_args(
        &[
            "alice=creator:B",
            "bob=heir:C",
            "carol=cosigner:F",
            "dave=creator:C",
        ],
        &[],
    ));
    exit(&o, 1);
    has_line(
        &err(&o),
        "mr: two creators, alice and dave: one role is the creator",
    );
    lacks(&out(&o), "card digest:");
}

#[test]
fn fj3_kit_at72_upgrade() {
    // (plan step K, lesson (a): AT72's condition on `upgrade`, which builds
    // its kits by the same kit builder) UK (`upgrade --room 4`, AT53
    // printed): alice ends AT72, AT73, carol AT52, AT73, bob AT73; U
    // (`upgrade`, room 0, no AT53): alice ends AT73 alone.
    let uk = uk();
    assert!(
        uk.notes("alice")
            .iter()
            .any(|l| l.starts_with("When a newer card for this set reaches you: ")),
        "UK prints AT53:\n{}",
        uk.stdout
    );
    assert_eq!(
        k_tail(&uk, "alice", 3),
        vec![K_BLOCK_END.to_owned(), k_at72().to_owned(), k_at73("alice")],
        "{}",
        uk.stdout
    );
    assert_eq!(
        k_tail(&uk, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("bob")),
            k_at73("alice"),
        ],
        "{}",
        uk.stdout
    );
    assert_eq!(
        k_tail(&uk, "bob", 2),
        vec![K_BLOCK_END.to_owned(), k_at73("alice")],
        "{}",
        uk.stdout
    );
    let (u, _) = u();
    assert!(
        !u.notes("alice")
            .iter()
            .any(|l| l.starts_with("When a newer card for this set reaches you: ")),
        "U prints no AT53:\n{}",
        u.stdout
    );
    assert_eq!(
        k_tail(&u, "alice", 2),
        vec![K_BLOCK_END.to_owned(), k_at73("alice")],
        "{}",
        u.stdout
    );
}

#[test]
fn fj3_kit_at72_later_card_room0() {
    // (plan step K, lesson (a): AT72's condition is AT53's, "room above 0,
    // or a later card") S0, a carry-over successor of N0: its room is 0
    // (no AT1 or AT2), its kit notes print AT53, and alice's end AT72, AT73.
    let s0 = k_s0(&n0());
    lacks(&s0.stdout, "this set may have");
    assert!(
        s0.notes("alice")
            .iter()
            .any(|l| l.starts_with("When a newer card for this set reaches you: ")),
        "S0 prints AT53:\n{}",
        s0.stdout
    );
    assert_eq!(
        k_tail(&s0, "alice", 3),
        vec![K_BLOCK_END.to_owned(), k_at72().to_owned(), k_at73("alice")],
        "{}",
        s0.stdout
    );
}

#[test]
fn fj3_kit_at73_every_kit() {
    // (plan step K, lesson (a): AT73 "in every kit") a kit of every kind:
    // the creator (AT72, AT73), a sealed heir, a co-signer (AT52, AT73), a
    // helper, an open heir and an executor-mode heir (AT73 alone each).
    let m = k_every();
    assert_eq!(
        k_tail(&m, "alice", 3),
        vec![K_BLOCK_END.to_owned(), k_at72().to_owned(), k_at73("alice")],
        "{}",
        m.stdout
    );
    assert_eq!(
        k_tail(&m, "carol", 3),
        vec![
            K_BLOCK_END.to_owned(),
            k_at52("alice", Some("bob, erin or zed")),
            k_at73("alice"),
        ],
        "{}",
        m.stdout
    );
    for name in ["bob", "dave", "erin", "zed"] {
        assert_eq!(
            k_tail(&m, name, 2),
            vec![K_BLOCK_END.to_owned(), k_at73("alice")],
            "kit {name}:\n{}",
            m.stdout
        );
    }
    for (name, head) in [
        ("bob", "kit bob (heir):"),
        ("dave", "kit dave (helper):"),
        ("erin", "kit erin (heir):"),
        ("zed", "kit zed (heir):"),
    ] {
        assert!(
            m.lines().iter().any(|l| l == head),
            "kit {name}'s header:\n{}",
            m.stdout
        );
    }
}

/// Captures the guard row's base ([`k_golden_outputs`]): run once, at the
/// RED step of `design/PLAN_build_fold-j3.md` (step 1.3), with
/// `FJ3_CAPTURE=1`, before any GREEN step (the RED commit changes no
/// output), and never again.
#[test]
#[ignore = "capture only: the RED step of design/PLAN_build_fold-j3.md, FJ3_CAPTURE=1"]
fn fj3_capture_kit_base() {
    assert_eq!(
        std::env::var("FJ3_CAPTURE").as_deref(),
        Ok("1"),
        "set FJ3_CAPTURE=1 to capture"
    );
    let mut m = serde_json::Map::new();
    for (name, text, kits) in k_golden_outputs() {
        assert!(
            kits.iter().all(|k| k.tail.is_empty()),
            "{name}: the base prints no J3 kit line"
        );
        assert!(!kits.is_empty(), "{name}: a kit-notes output");
        m.insert(
            name,
            serde_json::json!({
                "sha256": k_sha(&text),
                "kits": kits.iter().map(|k| format!("{} ({})", k.name, k.role)).collect::<Vec<_>>(),
            }),
        );
    }
    let f = k_base_file();
    std::fs::create_dir_all(f.parent().expect("tests/fj3_base")).expect("tests/fj3_base");
    std::fs::write(
        &f,
        serde_json::to_string_pretty(&serde_json::Value::Object(m)).expect("json") + "\n",
    )
    .expect("kits.json");
}

#[test]
fn fj3_kit_outputs_gain_only_j3_lines() {
    // TRACE (guard; Build impact (9)): every golden kit-notes output at the
    // J3 build's base (the guard runs' kit notes, the `create` snapshot files
    // and the kit vectors, `tests/fj3_base/kits.json`) differs from HEAD's only by
    // AT72, AT52 and AT73 lines at the end of its kits' notes: HEAD's text
    // without them is the base's (SHA-256), its kits the base's; each kit's
    // J3 lines are AT72 (a creator's, exactly when its notes print AT53),
    // AT52 (a co-signer's, naming the output's creator) and AT73 (every
    // kit's, naming the creator), in that order.
    let text = std::fs::read_to_string(k_base_file())
        .expect("tests/fj3_base/kits.json (the RED step captures it)");
    let base: serde_json::Value = serde_json::from_str(&text).expect("json");
    let base = base.as_object().expect("kits.json");
    let head = k_golden_outputs();
    let mut names: Vec<&str> = head.iter().map(|(n, _, _)| n.as_str()).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        base.keys().map(String::as_str).collect::<Vec<_>>(),
        "the same golden outputs"
    );
    let mut seen = [0usize; 4];
    for (name, stripped, kits) in &head {
        let b = &base[name.as_str()];
        assert_eq!(
            k_sha(stripped),
            b["sha256"].as_str().expect("sha256"),
            "{name}: differs from the base by more than the J3 lines that end its kits' notes"
        );
        assert_eq!(
            serde_json::json!(kits
                .iter()
                .map(|k| format!("{} ({})", k.name, k.role))
                .collect::<Vec<_>>()),
            b["kits"],
            "{name}: the base's kits"
        );
        let creator = kits
            .iter()
            .find(|k| k.role == "creator")
            .unwrap_or_else(|| panic!("{name}: a creator's kit"))
            .name
            .clone();
        for k in kits {
            let mut want = Vec::new();
            if k.role == "creator"
                && k.notes
                    .iter()
                    .any(|l| l.starts_with("When a newer card for this set reaches you: "))
            {
                want.push(k_at72().to_owned());
                seen[0] += 1;
            }
            if k.role == "co-signer" || k.role == "cosigner" {
                assert_eq!(k.tail.len(), 2, "{name}: kit {}: AT52 and AT73", k.name);
                let first = k_at52(&creator, None);
                assert!(
                    k.tail[0] == first
                        || k.tail[0].starts_with(&format!(
                            "{first} If you cannot reach {creator}, tell "
                        )),
                    "{name}: kit {}: AT52 naming {creator}: {}",
                    k.name,
                    k.tail[0]
                );
                seen[if k.tail[0] == first { 2 } else { 1 }] += 1;
                want.push(k.tail[0].clone());
            }
            want.push(k_at73(&creator));
            seen[3] += 1;
            assert_eq!(k.tail, want, "{name}: kit {} ({})", k.name, k.role);
        }
    }
    // Not vacuous: AT72, AT52 with and without its second sentence, AT73.
    assert!(seen.iter().all(|&c| c > 0), "AT72, AT52 (heir), AT52 (none), AT73: {seen:?}");
}

#[test]
fn fj3_destination_rule_lines() {
    // TRACE: Alice's run on HN (her role lists B and D, which fill every
    // seat, the hot seat @2 by B's child; no `--keys`): `mr member <HN's
    // strings> --network testnet --epoch 0 --slot 0 --for-spend
    // --compromised --seeds "<seed B's words>" "<seed D's words>" --height
    // H --time T`: exit 0; its destination rule's (b) and (c) lines are
    // §5f's, its other lines unchanged, the six lines in order, one after
    // another.
    let hn = hn();
    let o = Cmd::new("member")
        .card(&hn)
        .net()
        .with(&["--epoch", "0", "--slot", "0", "--for-spend", "--compromised"])
        .seeds(&[words('B', 0), words('D', 1)])
        .tip()
        .go();
    exit(&o, 0);
    let want = k_lines(&[
        "destination (§7a): never a member of a compromised card; always a place where a path of your own cold keys is open from the moment the funds arrive and no key of the lost device can spend, in this order:",
        "  (a) a member of another card already in every kit on which no child that was ever on the lost device, or on any device or cloud backup synced with it, fills any seat, and such a path is open (take it with `mr address` on that card, every receive guardrail on)",
        "  (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)",
        "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, on a fresh seed made from nothing you hold, as a waypoint: move it into (b) as soon as (b) is in every kit",
        "in a race (a UTXO whose hot path is open now) only (a) or (c) is ready in time: prepare (c)'s address before anything else",
        "never a member whose remaining paths are only an heir's or a co-signer quorum you cannot assemble now: funds sent there are never yours again",
    ]);
    let e = err_lines(&o);
    let at = e
        .iter()
        .position(|l| *l == want[0])
        .unwrap_or_else(|| panic!("no destination line:\n{}", all(&o)));
    assert_eq!(
        e.get(at..at + want.len()),
        Some(&want[..]),
        "the destination rule:\n{}",
        all(&o)
    );
    assert_eq!(
        e.iter().filter(|l| **l == want[0]).count(),
        1,
        "one destination rule:\n{}",
        all(&o)
    );
}
