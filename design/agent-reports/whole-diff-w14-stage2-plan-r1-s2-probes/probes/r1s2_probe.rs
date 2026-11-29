//! Public-plan behavioral tests. All declarations are synthetic and Signet-only.
//! Independent expected values come from the accepted focused specification.

use mr_codec::api::plan::*;
use mr_codec::api::{self, Network};

const Q: PlanTip = PlanTip {
    id: PlanId(900),
    height: 1_250_000,
    median_time: 1_800_000_000,
};

fn seat(i: u8) -> PlanId {
    PlanId(100 + u64::from(i))
}

fn group(i: u8) -> PlanId {
    PlanId(200 + u64::from(i))
}

fn custom(text: &str, source: u64) -> PlanTemplate {
    PlanTemplate::Custom(PlanText {
        id: PlanId(source),
        text: text.into(),
    })
}

fn refuge(id: u64, template: PlanTemplate) -> PlanRefuge {
    PlanRefuge {
        id: PlanId(id),
        name: PlanInput::Declared(None),
        template: PlanInput::Declared(template),
        slots: PlanInput::Declared(PlanSlots::None),
        axis: PlanInput::Declared(PlanAxis {
            delta_blocks: None,
            delta_seconds: None,
            anchor_height: None,
            anchor_time: None,
            epochs: false,
        }),
        own_wallet: PlanInput::Declared(vec![]),
        fixed: PlanInput::Declared(false),
    }
}

fn request(template: PlanTemplate, seats: u8) -> PlanRequest {
    PlanRequest {
        id: PlanId(0),
        context: PlanInput::Declared(PlanContext::FirstCard),
        tip: PlanInput::Declared(Q),
        policy: PlanInput::Declared(PlanPolicy {
            room: None,
            horizon: None,
            min_lead_days: 30,
            accept_tip: false,
        }),
        refuges: vec![refuge(1_000, template)],
        seats: PlanInput::Declared(
            (0..seats)
                .map(|i| PlanSeat {
                    id: seat(i),
                    typed: i,
                    group: PlanInput::Declared(group(i)),
                })
                .collect(),
        ),
        groups: PlanInput::Declared(
            (0..seats)
                .map(|i| PlanGroup {
                    id: group(i),
                    letter: PlanInput::Declared(Some(char::from(b'A' + i % 16))),
                    origin: PlanInput::Declared(PlanSeedOrigin::Independent),
                })
                .collect(),
        ),
        people: PlanInput::Declared(vec![PlanPerson {
            id: PlanId(300),
            name: "alice".into(),
        }]),
        roles: PlanInput::Declared(vec![PlanRole {
            person: PlanId(300),
            kind: PlanRoleKind::Creator,
            held_groups: PlanInput::Declared((0..seats).map(group).collect()),
        }]),
    }
}

fn entered<T>(input: &mut PlanInput<T>) -> &mut T {
    match input {
        PlanInput::Declared(value) => value,
        PlanInput::Unentered => panic!("fixture expected an entered declaration"),
    }
}

fn known<T: std::fmt::Debug>(fact: &PlanFact<T>) -> &T {
    assert!(
        matches!(fact, PlanFact::KnownUnderPlan(_)),
        "assertion failed: supported public fixture must produce this known fact: {fact:?}"
    );
    match fact {
        PlanFact::KnownUnderPlan(value) => value,
        _ => unreachable!("asserted above"),
    }
}

fn analyze(req: &PlanRequest) -> PlanAnalysis {
    analyze_on(req, Network::Signet)
}

fn analyze_on(req: &PlanRequest, network: Network) -> PlanAnalysis {
    let req = req.clone();
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(move || api::analyze_create_plan(&req, network))
        .unwrap()
        .join()
        .unwrap()
}

fn path_sets(value: &PlanRefugeAnalysis) -> Vec<(Vec<PlanId>, usize)> {
    known(&value.paths)
        .iter()
        .map(|p| (p.seats.clone(), p.quorum))
        .collect()
}

fn invalid<T: std::fmt::Debug>(fact: &PlanFact<T>, code: PlanIssueCode) {
    assert!(
        matches!(fact, PlanFact::Invalid(issues) if !issues.is_empty() && issues.iter().any(|i| i.code == code)),
        "assertion failed: expected invalid {code:?}, got {fact:?}"
    );
}

fn incomplete<T: std::fmt::Debug>(fact: &PlanFact<T>) {
    assert!(
        matches!(fact, PlanFact::Incomplete(issues) if !issues.is_empty()),
        "assertion failed: expected incomplete fact, got {fact:?}"
    );
}
fn three_people() -> PlanRequest {
    let mut req = request(custom("wsh(sortedmulti(2,@0,@1,@2))", 800), 3);
    req.people = PlanInput::Declared(vec![
        PlanPerson {
            id: PlanId(300),
            name: "alice".into(),
        },
        PlanPerson {
            id: PlanId(301),
            name: "bob".into(),
        },
        PlanPerson {
            id: PlanId(302),
            name: "carol".into(),
        },
    ]);
    req.roles = PlanInput::Declared(vec![
        PlanRole {
            person: PlanId(300),
            kind: PlanRoleKind::Creator,
            held_groups: PlanInput::Declared(vec![group(0)]),
        },
        PlanRole {
            person: PlanId(301),
            kind: PlanRoleKind::Cosigner,
            held_groups: PlanInput::Declared(vec![group(1)]),
        },
        PlanRole {
            person: PlanId(301),
            kind: PlanRoleKind::Executor,
            held_groups: PlanInput::Declared(vec![]),
        },
        PlanRole {
            person: PlanId(302),
            kind: PlanRoleKind::Cosigner,
            held_groups: PlanInput::Declared(vec![group(2)]),
        },
    ]);
    req
}
fn add_person(req: &mut PlanRequest, id: u64, name: &str, kind: PlanRoleKind, held: Vec<PlanId>) {
    entered(&mut req.people).push(PlanPerson {
        id: PlanId(id),
        name: name.into(),
    });
    entered(&mut req.roles).push(PlanRole {
        person: PlanId(id),
        kind,
        held_groups: PlanInput::Declared(held),
    });
}

fn root_group(id: u64) -> PlanGroup {
    PlanGroup {
        id: PlanId(id),
        letter: PlanInput::Declared(None),
        origin: PlanInput::Declared(PlanSeedOrigin::Root {
            origin: PlanOrigin::Current,
        }),
    }
}

fn root_child(req: &mut PlanRequest, seat_index: usize, root: u64, letter: char) {
    let g = &mut entered(&mut req.groups)[seat_index];
    g.letter = PlanInput::Declared(Some(letter));
    g.origin = PlanInput::Declared(PlanSeedOrigin::RootChild {
        root: PlanId(root),
        origin: PlanOrigin::Current,
        index: PlanIndex::Undetermined,
    });
}

fn root_letters(root: u64, letters: &[char]) -> PlanRootLetters {
    PlanRootLetters {
        root: PlanId(root),
        letters: letters.to_vec(),
    }
}

fn root_request(template: &str, count: u8) -> PlanRequest {
    let mut req = request(custom(template, 800), count);
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![]);
    entered(&mut req.groups).push(root_group(700));
    for i in 0..count {
        root_child(&mut req, usize::from(i), 700, char::from(b'B' + i * 2));
    }
    add_person(
        &mut req,
        301,
        "bob",
        PlanRoleKind::Heir,
        (0..count).map(group).collect(),
    );
    req
}

fn root_hot_request() -> PlanRequest {
    let mut req = root_request("wsh(or_i(multi(2,@0,@1),pk(@2)))", 3);
    let hot = &mut entered(&mut req.groups)[2];
    hot.letter = PlanInput::Declared(Some('H'));
    hot.origin = PlanInput::Declared(PlanSeedOrigin::HotChild {
        parent: group(0),
        origin: PlanOrigin::Current,
        words: 12,
        index: PlanIndex::Undetermined,
    });
    entered(&mut req.roles)[1].held_groups = PlanInput::Declared(vec![group(0), group(1)]);
    add_person(
        &mut req,
        302,
        "carol",
        PlanRoleKind::Cosigner,
        vec![group(2)],
    );
    req
}

fn unavailable<T: std::fmt::Debug>(fact: &PlanFact<T>, code: PlanIssueCode) {
    assert!(
        matches!(fact, PlanFact::Unavailable(issues) if !issues.is_empty() && issues.iter().any(|i| i.code == code)),
        "assertion failed: expected unavailable {code:?}, got {fact:?}"
    );
}

// ===== reviewer probes (r1-s2) =====
#[allow(dead_code)]
fn analyze_net(req: &PlanRequest, net: Network) -> PlanAnalysis { analyze_on(req, net) }

fn gift_plan(template: &str, seats: u8, creator: Vec<PlanId>, gift: Vec<PlanId>, heir: Vec<PlanId>) -> PlanRequest {
    let mut req = request(custom(template, 800), seats);
    entered(&mut req.refuges[0].axis).delta_blocks = None;
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(creator);
    add_person(&mut req, 301, "gina", PlanRoleKind::Gift, gift);
    if !heir.is_empty() {
        add_person(&mut req, 302, "hank", PlanRoleKind::Heir, heir);
    }
    req
}

#[test]
fn probe_revocable_gift_positive() {
    // path1 {0} lockless, held by creator; path2 {1} waits 144 blocks, held by gift recipient.
    let req = gift_plan("wsh(or_d(pk(@0),and_v(v:pk(@1),older(144))))", 2, vec![group(0)], vec![group(1)], vec![]);
    let r = analyze(&req);
    assert_eq!(path_sets(&r.refuges[0]), vec![(vec![seat(0)], 1), (vec![seat(1)], 1)]);
    assert_eq!(r.refuges[0].revocable_gift, PlanFact::KnownUnderPlan(true), "{:?}", r.refuges[0].revocable_gift);
}

#[test]
fn probe_revocable_gift_gift_holds_part_of_path() {
    // gift recipient holds only one seat of the waiting 2-of-2 path; heir holds the other.
    let req = gift_plan("wsh(or_d(pk(@0),and_v(v:multi(2,@1,@2),older(144))))", 3, vec![group(0)], vec![group(1)], vec![group(2)]);
    let r = analyze(&req);
    assert_eq!(r.refuges[0].revocable_gift, PlanFact::KnownUnderPlan(true), "{:?}", r.refuges[0].revocable_gift);
}

#[test]
fn probe_revocable_gift_negative_locked_creator_path() {
    // Gift catalogue: both paths carry a height lock at Q, so no path opens now.
    let mut req = request(PlanTemplate::Catalogue(PlanCatalogue::Gift), 2);
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0)]);
    add_person(&mut req, 301, "gina", PlanRoleKind::Gift, vec![group(1)]);
    let r = analyze(&req);
    assert_eq!(r.refuges[0].revocable_gift, PlanFact::KnownUnderPlan(false), "{:?}", r.refuges[0].revocable_gift);
}

#[test]
fn probe_revocable_gift_negative_creator_holds_only_part() {
    // lockless path {0,1} but creator holds only seat 0; gift holds seat 2 of the waiting path.
    let req = gift_plan("wsh(or_d(multi(2,@0,@1),and_v(v:pk(@2),older(144))))", 3, vec![group(0)], vec![group(2)], vec![group(1)]);
    let r = analyze(&req);
    assert_eq!(path_sets(&r.refuges[0]), vec![(vec![seat(0), seat(1)], 2), (vec![seat(2)], 1)]);
    assert_eq!(r.refuges[0].revocable_gift, PlanFact::KnownUnderPlan(false), "{:?}", r.refuges[0].revocable_gift);
}

#[test]
fn probe_revocable_gift_negative_no_gift_seat_on_paths() {
    // creator holds lockless path; nobody has the Gift role seat on any path... gift holds seat 2 (unrelated waiting path)
    // is covered by positive; here the gift role holds a seat not in any lockless-or-gifted pairing: creator holds all
    let req = gift_plan("wsh(or_d(pk(@0),and_v(v:pk(@1),older(144))))", 2, vec![group(0), group(1)], vec![group(1)], vec![]);
    let r = analyze(&req);
    // gift holds seat 1 which is on path 2: gifted=true, lockless path1 subset of creator: true
    assert_eq!(r.refuges[0].revocable_gift, PlanFact::KnownUnderPlan(true));
}

#[test]
fn probe_main_tip_refusal_needs_accept() {
    // Mainnet anchor: height 840000 time 1713571767. A tip 200 days off the 10-min extrapolation is
    // a Refuse verdict that only accept_tip may override.
    let tip = PlanTip { id: PlanId(900), height: 900_000, median_time: 1_766_851_767 };
    let mut req = request(custom("wsh(pk(@0))", 800), 1);
    req.tip = PlanInput::Declared(tip);
    entered(&mut req.policy).accept_tip = false;
    let r = analyze_net(&req, Network::Main);
    invalid(&r.tip, PlanIssueCode::InvalidTip);
    entered(&mut req.policy).accept_tip = true;
    let r = analyze_net(&req, Network::Main);
    assert!(matches!(r.tip, PlanFact::KnownUnderPlan(_)), "{:?}", r.tip);
    assert!(!r.notes.is_empty());
    // And a tip below the mainnet anchor is never overridable.
    let mut low = req.clone();
    low.tip = PlanInput::Declared(PlanTip { id: PlanId(900), height: 100_000, median_time: 1_400_000_000 });
    let r = analyze_net(&low, Network::Main);
    invalid(&r.tip, PlanIssueCode::InvalidTip);
}

#[test]
fn probe_signs_nothing_when_holding_only_other_refuge_seats() {
    // R1 uses seat 0 only; R2 uses seat 1 only. bob (heir) holds group 1 only.
    let mut req = request(custom("wsh(pk(@0))", 800), 2);
    req.refuges.push(refuge(1_001, custom("wsh(pk(@1))", 801)));
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0)]);
    add_person(&mut req, 301, "bob", PlanRoleKind::Heir, vec![group(1)]);
    let r = analyze(&req);
    let a0 = known(&r.refuges[0].alone);
    assert_eq!(a0[1].person, PlanId(301));
    assert!(a0[1].signs_nothing, "bob holds no seat of refuge 1: {:?}", a0[1]);
    assert!(a0[1].cells.is_empty());
    let a1 = known(&r.refuges[1].alone);
    assert!(a1[0].signs_nothing, "alice holds no seat of refuge 2");
    assert!(!a1[1].signs_nothing);
}

#[test]
fn probe_seat_holders_keep_every_role_of_one_person() {
    // bob is both cosigner and executor; both roles list the same group.
    let mut req = request(custom("wsh(pk(@0))", 800), 1);
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![]);
    add_person(&mut req, 301, "bob", PlanRoleKind::Cosigner, vec![group(0)]);
    entered(&mut req.roles).push(PlanRole { person: PlanId(301), kind: PlanRoleKind::Executor, held_groups: PlanInput::Declared(vec![group(0)]) });
    let r = analyze(&req);
    let seats = known(&r.refuges[0].seats);
    assert_eq!(seats[0].holders, vec![PlanHolder { person: PlanId(301), role: 1 }, PlanHolder { person: PlanId(301), role: 2 }]);
}

#[test]
fn probe_needs_witness_groups_in_seat_order_not_id_order() {
    // seat0 -> group(2), seat1 -> group(1), seat2 -> group(0); IDs descend with seats.
    let mut req = three_people();
    entered(&mut req.seats)[0].group = PlanInput::Declared(group(2));
    entered(&mut req.seats)[1].group = PlanInput::Declared(group(1));
    entered(&mut req.seats)[2].group = PlanInput::Declared(group(0));
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0), group(1)]);
    let r = analyze(&req);
    let needs = known(&r.refuges[0].needs);
    // alice holds seats 2 and 1; witness must be listed in stored seat order: seat1 (group1), seat2 (group0)
    assert_eq!(needs[0].person, PlanId(300));
    assert_eq!(needs[0].held_groups, vec![group(1), group(0)]);
}

#[test]
fn probe_two_waits_use_larger_wait_in_opens() {
    let one = request(custom("wsh(and_v(v:pk(@0),older(288)))", 800), 1);
    let both = request(custom("wsh(and_v(v:pk(@0),and_v(v:older(144),older(288))))", 800), 1);
    let small = request(custom("wsh(and_v(v:pk(@0),older(144)))", 800), 1);
    let (a, b, c) = (analyze(&one), analyze(&both), analyze(&small));
    let pa = &known(&a.refuges[0].paths)[0];
    let pb = &known(&b.refuges[0].paths)[0];
    let pc = &known(&c.refuges[0].paths)[0];
    assert_eq!(pb.conditions, vec![PlanCondition::WaitBlocks(288)]);
    assert_eq!(pb.opens, pa.opens);
    assert_ne!(pb.opens, pc.opens);
}

#[test]
fn probe_time_lock_reached_at_tip_time() {
    use mr_codec::api::typed::Opens;
    // after(1800000000) equals Q.median_time: reached, so Opens omits it.
    let mut req = request(custom("wsh(and_v(v:pk(@0),after(1800000000)))", 800), 1);
    entered(&mut req.refuges[0].axis).delta_seconds = Some(31_536_000);
    entered(&mut req.refuges[0].axis).epochs = true;
    entered(&mut req.policy).min_lead_days = 0;
    let r = analyze(&req);
    let p = &known(&r.refuges[0].paths)[0];
    assert_eq!(p.conditions, vec![PlanCondition::Time { seconds: 1_800_000_000, reached: true }], "{:?}", p);
    assert!(!p.opens.iter().any(|o| matches!(o, Opens::TimeLock(_))), "{:?}", p.opens);
}

#[test]
fn probe_duplicate_deterministic_root_child_other_letters() {
    // Two children of root 700 with different letters and the same legal index.
    let mut req = root_hot_request();
    for pos in [0usize, 1] {
        if let PlanSeedOrigin::RootChild { index, .. } = entered(&mut entered(&mut req.groups)[pos].origin) {
            *index = PlanIndex::Declared(274_124);
        }
    }
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidRoot);
}

#[test]
fn probe_root_masks_overlap_two_roots_same_letter() {
    let mut two = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut two.groups).push(root_group(701));
    root_child(&mut two, 1, 701, 'B'); // both roots claim letter B
    invalid(&analyze(&two).refuges[0].creator, PlanIssueCode::InvalidRoot);
}

#[test]
fn probe_independent_group_cannot_reuse_root_made_letter() {
    let mut req = root_request("wsh(multi(2,@0,@1))", 1 + 1);
    // seat 1 becomes an independent group that takes root-made letter B? root_request letters: B, D
    entered(&mut req.groups)[1].origin = PlanInput::Declared(PlanSeedOrigin::Independent);
    entered(&mut req.groups)[1].letter = PlanInput::Declared(Some('B'));
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(1)]);
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidRoot);
}

#[test]
fn probe_gift_cannot_directly_hold_hot_child() {
    let mut req = root_hot_request();
    // carol (cosigner) holds the hot child; make her a Gift role instead.
    entered(&mut req.roles)[2].kind = PlanRoleKind::Gift;
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidHot);
}

#[test]
fn probe_cosigner_cannot_hold_root_child() {
    let mut req = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut req.roles)[1].kind = PlanRoleKind::Cosigner;
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidRoot);
}

#[test]
fn probe_direct_root_holding_refused() {
    let mut req = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut req.roles)[1].held_groups = PlanInput::Declared(vec![group(0), group(1), PlanId(700)]);
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidRoot);
}

#[test]
fn probe_root_child_letter_a_refused() {
    let mut req = root_request("wsh(pk(@0))", 1);
    entered(&mut req.groups)[0].letter = PlanInput::Declared(Some('A'));
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidRoot);
}

#[test]
fn probe_root_index_window_edges() {
    for (index, ok) in [(274_124u32, true), (278_219, true), (274_123, false), (278_220, false)] {
        let mut req = root_request("wsh(pk(@0))", 1);
        if let PlanSeedOrigin::RootChild { index: i, .. } = entered(&mut entered(&mut req.groups)[0].origin) {
            *i = PlanIndex::Declared(index);
        }
        let r = analyze(&req);
        if ok { assert!(matches!(r.refuges[0].creator, PlanFact::KnownUnderPlan(_)), "{index}: {:?}", r.refuges[0].creator); }
        else { invalid(&r.refuges[0].creator, PlanIssueCode::InvalidRoot); }
    }
}

#[test]
fn probe_print_hot_refusal_causes() {
    let complete = root_hot_request();
    for (text, count) in [
        ("wsh(multi(2,@0,@1,@2))", 3),
        ("wsh(or_i(pk(@0),multi(2,@1,@2)))", 3),
        ("wsh(and_v(v:pk(@0),or_i(pk(@1),pk(@2))))", 3),
        ("wsh(thresh(2,pk(@0),a:or_d(pk(@2),pk(@1)),s:pk(@3)))", 4),
    ] {
        let mut req = complete.clone();
        req.refuges[0].template = PlanInput::Declared(custom(text, 800));
        if count == 4 {
            entered(&mut req.seats).push(PlanSeat { id: seat(3), typed: 3, group: PlanInput::Declared(group(3)) });
            entered(&mut req.groups).push(PlanGroup { id: group(3), letter: PlanInput::Declared(Some('F')), origin: PlanInput::Declared(PlanSeedOrigin::Independent) });
        }
        let r = analyze(&req);
        if let PlanFact::Invalid(issues) = &r.refuges[0].creator {
            for i in issues { println!("HOT {text}: {:?} {} idx={:?} :: {}", i.code, i.field, i.input_index, i.detail); }
        } else { println!("HOT {text}: NOT INVALID {:?}", r.refuges[0].creator); }
    }
}

#[test]
fn probe_two_hot_children_refused() {
    let mut req = request(custom("wsh(or_i(pk(@0),or_i(pk(@1),pk(@2))))", 800), 3);
    entered(&mut req.groups)[1] = PlanGroup {
        id: group(1),
        letter: PlanInput::Declared(Some('H')),
        origin: PlanInput::Declared(PlanSeedOrigin::HotChild { parent: group(0), origin: PlanOrigin::Current, words: 12, index: PlanIndex::Declared(0) }),
    };
    entered(&mut req.groups)[2] = PlanGroup {
        id: group(2),
        letter: PlanInput::Declared(Some('I')),
        origin: PlanInput::Declared(PlanSeedOrigin::HotChild { parent: group(0), origin: PlanOrigin::Current, words: 24, index: PlanIndex::Declared(0) }),
    };
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0)]);
    // Control: one hot child only is accepted.
    let mut one = req.clone();
    entered(&mut one.groups)[2].origin = PlanInput::Declared(PlanSeedOrigin::Independent);
    entered(&mut one.groups)[2].letter = PlanInput::Declared(Some('C'));
    assert!(matches!(analyze(&one).refuges[0].creator, PlanFact::KnownUnderPlan(_)), "{:?}", analyze(&one).refuges[0].creator);
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidHot);
}

#[test]
fn probe_heir_gift_cosigner_need_nonempty_holdings() {
    for kind in [PlanRoleKind::Heir, PlanRoleKind::Gift, PlanRoleKind::Cosigner] {
        let mut req = request(custom("wsh(multi(2,@0,@1))", 800), 2);
        entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0)]);
        add_person(&mut req, 301, "bob", kind, vec![group(1)]);
        assert!(matches!(analyze(&req).refuges[0].creator, PlanFact::KnownUnderPlan(_)), "control {kind:?}");
        entered(&mut req.roles)[1].held_groups = PlanInput::Declared(vec![]);
        invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidPeople);
    }
}

#[test]
fn probe_missing_creator_alone_is_refused() {
    // One person with a single non-creator role: nobody is orphaned, only the creator is absent.
    let mut req = request(custom("wsh(pk(@0))", 800), 1);
    entered(&mut req.roles)[0].kind = PlanRoleKind::Heir;
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidPeople);
}

#[test]
fn probe_hot_letter_collisions() {
    // Hot child letter equal to ANOTHER (non-parent) occupied letter: D is group(1)'s letter in root_hot_request? (B,D,H)
    let mut req = root_hot_request();
    entered(&mut req.groups)[2].letter = PlanInput::Declared(Some('D'));
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidHot);
    // Hot child letter equal to its UNSEATED independent parent's letter.
    let mut hot_plan = request(PlanTemplate::Catalogue(PlanCatalogue::OwnerHeir), 2);
    entered(&mut hot_plan.groups)[0].letter = PlanInput::Declared(Some('B'));
    entered(&mut hot_plan.groups)[0].origin = PlanInput::Declared(PlanSeedOrigin::HotChild { parent: PlanId(999), origin: PlanOrigin::Current, words: 24, index: PlanIndex::Declared(0) });
    entered(&mut hot_plan.groups)[1].letter = PlanInput::Declared(Some('P'));
    entered(&mut hot_plan.groups).push(PlanGroup { id: PlanId(999), letter: PlanInput::Declared(Some('B')), origin: PlanInput::Declared(PlanSeedOrigin::Independent) });
    entered(&mut hot_plan.roles)[0].held_groups = PlanInput::Declared(vec![PlanId(999)]);
    add_person(&mut hot_plan, 301, "bob", PlanRoleKind::Heir, vec![group(1)]);
    invalid(&analyze(&hot_plan).refuges[0].creator, PlanIssueCode::InvalidHot);
    // Control: letter M is legal.
    entered(&mut hot_plan.groups)[0].letter = PlanInput::Declared(Some('M'));
    assert!(matches!(analyze(&hot_plan).refuges[0].creator, PlanFact::KnownUnderPlan(_)));
}

#[test]
fn probe_root_child_must_be_listed_by_some_role() {
    let mut req = root_request("wsh(multi(2,@0,@1))", 2);
    // bob becomes an executor holding nothing: root-made seats are held by nobody.
    entered(&mut req.roles)[1].kind = PlanRoleKind::Executor;
    entered(&mut req.roles)[1].held_groups = PlanInput::Declared(vec![]);
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidRoot);
}

#[test]
fn probe_catalogue_wrapper_identity() {
    use PlanCatalogue::*;
    for (preset, seats, tr) in [(OwnerHeir, 2, false), (OwnerHeirTr, 2, true), (TwoOfThreeHeir, 4, false), (TwoOfThreeHeirTr, 4, true),
        (ThreeOfFiveTwoHeirs, 7, false), (ThreeOfFiveTwoHeirsTr, 7, true), (Gift, 2, false), (GiftTr, 2, true), (GiftSolo, 1, false), (GiftSoloTr, 1, true)] {
        let result = analyze(&request(PlanTemplate::Catalogue(preset), seats));
        let text = known(&result.refuges[0].normalized).template.clone();
        assert_eq!(text.starts_with("tr("), tr, "{preset:?} -> {text}");
        assert_eq!(text.starts_with("wsh("), !tr, "{preset:?} -> {text}");
    }
}

#[test]
fn probe_catalogue_owner_heir_vs_gift_locks() {
    // Independent pin: owner-heir's two paths differ in their locks; gift's two paths both carry a height lock at Q.
    let gift = analyze(&request(PlanTemplate::Catalogue(PlanCatalogue::Gift), 2));
    assert!(known(&gift.refuges[0].paths).iter().all(|p| matches!(p.conditions.as_slice(), [PlanCondition::Height { .. }])));
    let oh = analyze(&request(PlanTemplate::Catalogue(PlanCatalogue::OwnerHeir), 2));
    assert!(known(&oh.refuges[0].paths).iter().any(|p| p.conditions.is_empty()), "owner-heir has an immediately-open owner path");
}

#[test]
fn probe_counts_paths_never_omits_an_unavailable_refuge() {
    // refuge 1 has a qualifying epoch; refuge 2's absolute lock never qualifies (NoQualifyingEpoch at this tip).
    let mut req = request(custom("wsh(pk(@0))", 800), 1);
    let mut second = refuge(1_001, custom("wsh(and_v(v:pk(@0),after(499999999)))", 801));
    second.axis = PlanInput::Declared(PlanAxis { delta_blocks: Some(52_560), delta_seconds: None, anchor_height: None, anchor_time: None, epochs: false });
    req.refuges.push(second);
    entered(&mut req.tip).height = 499_999_999;
    let r = analyze(&req);
    unavailable(&r.refuges[1].paths, PlanIssueCode::NoQualifyingEpoch);
    unavailable(&r.counts.paths, PlanIssueCode::NoQualifyingEpoch);
}

#[test]
fn probe_path_seat_order_is_ascending_stored_under_permuted_mapping() {
    // typed @1 appears first (stored 0), typed @0 second (stored 1), typed @2 third (stored 2).
    // The single path needs all three; its seat list must be ascending STORED seat = typed 1, 0, 2.
    let req = request(custom("wsh(multi(3,@1,@0,@2))", 800), 3);
    let r = analyze(&req);
    assert_eq!(known(&r.mappings).iter().map(|m| (m.typed, m.stored)).collect::<Vec<_>>(), vec![(1, 0), (0, 1), (2, 2)]);
    assert_eq!(path_sets(&r.refuges[0]), vec![(vec![seat(1), seat(0), seat(2)], 3)]);
}

#[test]
fn probe_issue_locations() {
    // 1: unentered holdings of the SECOND role.
    let mut req = three_people();
    entered(&mut req.roles)[3].held_groups = PlanInput::Unentered;
    let r = analyze(&req);
    match &r.refuges[0].creator {
        PlanFact::Incomplete(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::Missing && i.field == "roles.held_groups" && i.input_index == Some(3)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    // 2: unentered seat group binding of seat index 1.
    let mut req = three_people();
    entered(&mut req.seats)[1].group = PlanInput::Unentered;
    match &analyze(&req).refuges[0].creator {
        PlanFact::Incomplete(issues) => assert!(issues.iter().any(|i| i.field == "seats.group" && i.input_index == Some(1)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    // 3: undeclared group on seat 2.
    let mut req = three_people();
    entered(&mut req.seats)[2].group = PlanInput::Declared(PlanId(999));
    match &analyze(&req).refuges[0].creator {
        PlanFact::Invalid(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::InvalidGroups && i.field == "seats.group" && i.input_index == Some(2)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    // 4: a bad template in refuge index 1 carries refuge id, list index, source id and one-based line.
    let mut req = three_people();
    req.refuges.push(refuge(1_001, custom("not a template", 801)));
    match &analyze(&req).refuges[1].normalized {
        PlanFact::Invalid(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::InvalidTemplate && i.refuge == Some(PlanId(1_001)) && i.field == "refuges.template" && i.input_index == Some(1) && i.source == Some(PlanId(801)) && i.line == Some(1)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    // 5: duplicate refuge ids: index-qualified and with no (ambiguous) refuge id.
    let mut req = three_people();
    let dup = req.refuges[0].clone();
    req.refuges.push(dup);
    match &analyze(&req).counts.refuges {
        PlanFact::Invalid(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::DuplicateId && i.input_index == Some(1) && i.field == "refuges.id" && i.refuge.is_none()), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    // 5b: with duplicate refuge ids the refuge id is ambiguous and must not be attached to a template issue.
    let mut req = three_people();
    req.refuges[0].template = PlanInput::Declared(custom("not a template", 800));
    let dup = req.refuges[0].clone();
    req.refuges.push(dup);
    match &analyze(&req).refuges[0].normalized {
        PlanFact::Invalid(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::InvalidTemplate && i.refuge.is_none() && i.input_index == Some(0)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    // 6: unsupported dependency on group index 1.
    let mut req = three_people();
    entered(&mut req.groups)[1].origin = PlanInput::Declared(PlanSeedOrigin::Unsupported(PlanDependency::SeatGrown));
    match &analyze(&req).refuges[0].creator {
        PlanFact::Unavailable(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::UnsupportedDependency && i.field == "groups.origin" && i.input_index == Some(1)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    // 6b: unentered group list is reported under its own field.
    let mut req = three_people();
    req.groups = PlanInput::Unentered;
    match &analyze(&req).counts.groups {
        PlanFact::Incomplete(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::Missing && i.field == "groups" && i.input_index.is_none()), "{issues:?}"),
        other => panic!("{other:?}"),
    }
    // 7: undeclared first-shape refuge name duplicates carry the second refuge's index.
    let mut req = three_people();
    req.refuges[0].name = PlanInput::Declared(Some("Family".into()));
    let mut other = req.refuges[0].clone();
    other.id = PlanId(1_001);
    req.refuges.push(other);
    match &analyze(&req).refuges[1].normalized {
        PlanFact::Invalid(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::DuplicateName && i.refuge == Some(PlanId(1_001)) && i.input_index == Some(1)), "{issues:?}"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn probe_role_name_grammar_each_forbidden_character() {
    for bad in ["a,b", "a:b", "a#b", "a=b", "a b", ""] {
        let mut req = request(custom("wsh(pk(@0))", 800), 1);
        entered(&mut req.people)[0].name = bad.into();
        invalid(&analyze(&req).counts.people, PlanIssueCode::InvalidPeople);
    }
}

#[test]
fn probe_total_slots_cap_with_two_shapes() {
    // two one-slot shapes + room 255 = 257 > 256 although room alone is legal.
    let mut req = request(custom("wsh(pk(@0))", 800), 1);
    req.refuges.push(refuge(1_001, custom("wsh(pk(@0))", 800)));
    entered(&mut req.policy).room = Some(254);
    assert_eq!(known(&analyze(&req).layout).total_slots, 256);
    entered(&mut req.policy).room = Some(255);
    invalid(&analyze(&req).layout, PlanIssueCode::InvalidPolicy);
}

#[test]
fn probe_issue_order_follows_request_field_order_then_index() {
    // Discovery order inside the analyzer is refuges, policy, tip; request declaration order is tip, policy, refuges.
    let mut req = request(custom("not a template", 800), 1);
    entered(&mut req.policy).horizon = Some(10);
    entered(&mut req.tip).height = 500_000_000;
    match &analyze(&req).refuges[0].creator {
        PlanFact::Invalid(issues) => {
            let mut fields: Vec<&str> = Vec::new();
            for i in issues { let head = i.field.split('.').next().unwrap(); if fields.last() != Some(&head) { fields.push(head); } }
            assert_eq!(fields, vec!["tip", "policy", "refuges"], "{issues:?}");
        }
        other => panic!("{other:?}"),
    }
    // Field order outranks list index: groups[1] (field 7) before roles[0] (field 9) even though 0 < 1.
    let mut req = three_people();
    entered(&mut req.groups)[1].letter = PlanInput::Declared(Some('Q'));
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0), group(0)]);
    match &analyze(&req).refuges[0].creator {
        PlanFact::Invalid(issues) => {
            let g = issues.iter().position(|i| i.field == "groups.letter" && i.input_index == Some(1)).expect("group issue");
            let r = issues.iter().position(|i| i.field == "roles.held_groups" && i.input_index == Some(0)).expect("role issue");
            assert!(g < r, "{issues:?}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn probe_role_for_undeclared_person_is_refused() {
    let mut req = request(custom("wsh(multi(2,@0,@1))", 800), 2);
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0)]);
    entered(&mut req.roles).push(PlanRole { person: PlanId(999), kind: PlanRoleKind::Heir, held_groups: PlanInput::Declared(vec![group(1)]) });
    invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidPeople);
    // and no phantom person row appears in a computed table
    assert!(!matches!(analyze(&req).refuges[0].alone, PlanFact::KnownUnderPlan(_)));
}

#[test]
fn probe_revocable_gift_uses_creator_root_closure() {
    // Creator holds no seat directly; root R made seat 0, which is the lockless path. A gift recipient holds seat 1 (waiting path).
    let mut req = root_request("wsh(or_d(pk(@0),and_v(v:pk(@1),older(144))))", 2);
    entered(&mut req.groups)[1].origin = PlanInput::Declared(PlanSeedOrigin::Independent);
    entered(&mut req.groups)[1].letter = PlanInput::Declared(Some('E'));
    entered(&mut req.roles)[1].kind = PlanRoleKind::Gift;
    entered(&mut req.roles)[1].held_groups = PlanInput::Declared(vec![group(1)]);
    // seat 0 (root-made) is held by nobody directly: add an executor to keep a role listing for the root child
    add_person(&mut req, 302, "ed", PlanRoleKind::Executor, vec![group(0)]);
    let r = analyze(&req);
    assert_eq!(r.refuges[0].revocable_gift, PlanFact::KnownUnderPlan(true), "{:?}", r.refuges[0].revocable_gift);
}

#[test]
fn probe_later_shape_multikey_path_seats_ascending_stored() {
    let mut req = request(custom("wsh(pk(@0))", 800), 3);
    req.refuges.push(refuge(1_001, custom("wsh(multi(2,@2,@1))", 801)));
    let r = analyze(&req);
    assert_eq!(known(&r.refuges[1].normalized).local_to_stored, vec![2, 1]);
    assert_eq!(path_sets(&r.refuges[1]), vec![(vec![seat(1), seat(2)], 2)]);
}

#[test]
fn probe_time_wait_opens_display_uses_decoded_seconds() {
    use mr_codec::api::typed::Opens;
    // older(4194304 + 20): 20 units of 512 seconds = 10240 seconds, not 20 seconds.
    let req = request(custom("wsh(and_v(v:pk(@0),older(4194324)))", 800), 1);
    let r = analyze(&req);
    let p = &known(&r.refuges[0].paths)[0];
    assert_eq!(p.conditions, vec![PlanCondition::WaitSeconds(10_240)]);
    assert_eq!(p.opens.len(), 1);
    match &p.opens[0] { Opens::AfterEachDeposit(text) => assert!(text.contains("2 hours") || text.contains("3 hours") || text.contains("2.8"), "{text}"), other => panic!("{other:?}") }
}

// Public-API check of the DEFAULT collaborator budget (PLAN_COLLABORATOR_STEPS = 65,536 candidate subsets per cell).
// 18 people, a 10-of-10 multisig; person 0 (creator) holds key 0 and needs the nine other key holders.
fn budget_fixture(holders_last: bool) -> PlanRequest {
    let mut req = request(custom(&format!("wsh(multi(10,{}))", (0..10).map(|i| format!("@{i}")).collect::<Vec<_>>().join(",")), 800), 10);
    req.people = PlanInput::Declared((0..18u64).map(|i| PlanPerson { id: PlanId(300 + i), name: format!("person{i}") }).collect());
    // person ids 300 (creator), then either [9 key holders, 8 helpers] or [8 helpers, 9 key holders]
    let mut roles = Vec::new();
    roles.push(PlanRole { person: PlanId(300), kind: PlanRoleKind::Creator, held_groups: PlanInput::Declared(vec![group(0)]) });
    let holder_ids: Vec<u64> = if holders_last { (9..18).collect() } else { (1..10).collect() };
    for i in 1..18u64 {
        if let Some(k) = holder_ids.iter().position(|h| *h == i) {
            roles.push(PlanRole { person: PlanId(300 + i), kind: PlanRoleKind::Cosigner, held_groups: PlanInput::Declared(vec![group(1 + k as u8)]) });
        } else {
            roles.push(PlanRole { person: PlanId(300 + i), kind: PlanRoleKind::Helper, held_groups: PlanInput::Declared(vec![]) });
        }
    }
    req.roles = PlanInput::Declared(roles);
    req
}

#[test]
fn probe_default_collaborator_budget_exact_at_65536_and_exhausted_beyond() {
    // Answer is candidate 65,536 (sizes 1..8 fail: sum C(17,k) = 65,535): exact, not exhausted.
    let r = analyze(&budget_fixture(false));
    let row = &known(&r.refuges[0].alone)[0];
    assert_eq!(row.cells, vec![PlanFact::KnownUnderPlan(PlanAloneCell::With((301..310).map(PlanId).collect()))]);
    // Answer is the LAST size-9 subset (candidate 65,535 + C(17,9) = 89,845): default budget is exhausted.
    let r = analyze(&budget_fixture(true));
    let row = &known(&r.refuges[0].alone)[0];
    match &row.cells[0] {
        PlanFact::Unavailable(issues) => assert!(issues.iter().any(|i| i.code == PlanIssueCode::CollaboratorLimit), "{issues:?}"),
        other => panic!("{other:?}"),
    }
}
