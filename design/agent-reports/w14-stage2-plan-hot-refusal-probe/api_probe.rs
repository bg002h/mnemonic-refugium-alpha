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

#[test]
fn w14s2_plan_catalogue() {
    use PlanCatalogue::*;
    // Explicit seat sets/quorums, not values derived from production reporting.
    let cases: &[(PlanCatalogue, u8, &[(&[u8], usize)])] = &[
        (OwnerHeir, 2, &[(&[0], 1), (&[1], 1)]),
        (OwnerHeirTr, 2, &[(&[0], 1), (&[1], 1)]),
        (TwoOfThreeHeir, 4, &[(&[0, 1, 2], 2), (&[3], 1)]),
        (TwoOfThreeHeirTr, 4, &[(&[0, 1, 2], 2), (&[3], 1)]),
        (
            ThreeOfFiveTwoHeirs,
            7,
            &[(&[0, 1, 2, 3, 4], 3), (&[5], 1), (&[6], 1)],
        ),
        (
            ThreeOfFiveTwoHeirsTr,
            7,
            &[(&[0, 1, 2, 3, 4], 3), (&[5], 1), (&[6], 1)],
        ),
        (Gift, 2, &[(&[0], 1), (&[1], 1)]),
        (GiftTr, 2, &[(&[0], 1), (&[1], 1)]),
        (GiftSolo, 1, &[(&[0], 1)]),
        (GiftSoloTr, 1, &[(&[0], 1)]),
    ];
    for &(preset, seats, expected) in cases {
        let req = request(PlanTemplate::Catalogue(preset), seats);
        let result = analyze(&req);
        let wanted: Vec<(Vec<PlanId>, usize)> = expected
            .iter()
            .map(|(keys, quorum)| (keys.iter().copied().map(seat).collect(), *quorum))
            .collect();
        assert_eq!(path_sets(&result.refuges[0]), wanted, "{preset:?}");
        assert_eq!(result.counts.refuges, PlanFact::KnownUnderPlan(1));
        assert_eq!(known(&result.layout).total_slots, 17);
        assert_eq!(
            known(&result.refuges[0].timing).epoch,
            PlanEpoch::Selected(0)
        );
        assert_eq!(
            known(&result.refuges[0].normalized).delta_blocks,
            PlanValue {
                value: Some(52_560),
                source: PlanValueSource::CatalogueDefault,
            }
        );
        let mut raw = req.clone();
        raw.refuges[0].template =
            PlanInput::Declared(custom(&known(&result.refuges[0].normalized).template, 800));
        invalid(
            &analyze(&raw).refuges[0].normalized,
            PlanIssueCode::InvalidAxis,
        );
    }
}

#[test]
fn w14s2_plan_mapping() {
    let mut req = request(
        custom("wsh(or_d(pk(@1),and_v(v:pkh(@0),after(1260000))))", 800),
        3,
    );
    entered(&mut req.refuges[0].axis).delta_blocks = Some(52_560);
    req.refuges
        .push(refuge(1_001, custom("wsh(sortedmulti(1,@2,@1))", 801)));
    req.refuges.push(refuge(
        1_002,
        custom("tr(@0,{pk(@2),and_v(v:pk(@1),older(52560))})", 802),
    ));
    let result = analyze(&req);
    let expected = vec![
        PlanMapping {
            id: seat(1),
            typed: 1,
            stored: 0,
        },
        PlanMapping {
            id: seat(0),
            typed: 0,
            stored: 1,
        },
        PlanMapping {
            id: seat(2),
            typed: 2,
            stored: 2,
        },
    ];
    assert_eq!(result.mappings, PlanFact::KnownUnderPlan(expected.clone()));
    let local: Vec<_> = result
        .refuges
        .iter()
        .map(|r| known(&r.normalized).local_to_stored.clone())
        .collect();
    assert_eq!(local, [vec![0, 1], vec![0, 2], vec![1, 0, 2]]);
    assert_eq!(result.counts.paths, PlanFact::KnownUnderPlan(6));
    assert_eq!(known(&result.layout).total_slots, 19);
    entered(&mut req.seats).reverse();
    assert_eq!(analyze(&req).mappings, PlanFact::KnownUnderPlan(expected));

    let before = req.clone();
    req.refuges.swap(0, 2);
    let reordered = analyze(&req);
    assert_ne!(reordered.basis, analyze(&before).basis);
    assert_ne!(reordered.mappings, analyze(&before).mappings);
    assert_eq!(known(&reordered.mappings).len(), 3);

    // The second shape's otherwise-unmapped literal @0 already names the
    // first shape's stored seat 0. Its effective typed binding remains @2.
    let mut alias = request(custom("wsh(pk(@2))", 800), 1);
    entered(&mut alias.seats)[0].typed = 2;
    alias
        .refuges
        .push(refuge(1_001, custom("wsh(pk(@0))", 801)));
    let result = analyze(&alias);
    assert_eq!(
        result.mappings,
        PlanFact::KnownUnderPlan(vec![PlanMapping {
            id: seat(0),
            typed: 2,
            stored: 0
        },])
    );
    assert_eq!(path_sets(&result.refuges[0]), path_sets(&result.refuges[1]));

    // Zero is legal in every separate identity namespace.
    let mut zero = request(custom("wsh(pk(@0))", 0), 1);
    zero.refuges[0].id = PlanId(0);
    entered(&mut zero.tip).id = PlanId(0);
    entered(&mut zero.seats)[0].id = PlanId(0);
    entered(&mut zero.seats)[0].group = PlanInput::Declared(PlanId(0));
    entered(&mut zero.groups)[0].id = PlanId(0);
    entered(&mut zero.people)[0].id = PlanId(0);
    entered(&mut zero.roles)[0].person = PlanId(0);
    entered(&mut zero.roles)[0].held_groups = PlanInput::Declared(vec![PlanId(0)]);
    assert_eq!(
        analyze(&zero).mappings,
        PlanFact::KnownUnderPlan(vec![PlanMapping {
            id: PlanId(0),
            typed: 0,
            stored: 0,
        }])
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

#[test]
fn w14s2_plan_people_groups() {
    let mut req = three_people();
    let result = analyze(&req);
    assert_eq!(result.counts.people, PlanFact::KnownUnderPlan(3));
    assert_eq!(result.counts.groups, PlanFact::KnownUnderPlan(3));
    assert_eq!(known(&result.refuges[0].alone).len(), 3);
    assert_eq!(entered(&mut req.roles).len(), 4);
    entered(&mut req.groups).push(PlanGroup {
        id: PlanId(999),
        letter: PlanInput::Declared(Some('F')),
        origin: PlanInput::Declared(PlanSeedOrigin::Independent),
    });
    assert_eq!(analyze(&req).counts.groups, PlanFact::KnownUnderPlan(4));
    entered(&mut req.groups)[0].origin = PlanInput::Unentered;
    assert_eq!(analyze(&req).counts.groups, PlanFact::KnownUnderPlan(4));
    req.groups = PlanInput::Declared(vec![]);
    req.people = PlanInput::Declared(vec![]);
    let empty = analyze(&req);
    assert_eq!(empty.counts.groups, PlanFact::KnownUnderPlan(0));
    assert_eq!(empty.counts.people, PlanFact::KnownUnderPlan(0));
    req.groups = PlanInput::Unentered;
    req.people = PlanInput::Unentered;
    let missing = analyze(&req);
    incomplete(&missing.counts.groups);
    incomplete(&missing.counts.people);

    let mut shared = request(custom("wsh(multi(2,@0,@1,@2))", 800), 3);
    for binding in entered(&mut shared.seats) {
        binding.group = PlanInput::Declared(group(0));
    }
    entered(&mut shared.groups).truncate(1);
    entered(&mut shared.groups)[0].letter = PlanInput::Declared(Some('B'));
    entered(&mut shared.roles)[0].held_groups = PlanInput::Declared(vec![group(0)]);
    shared
        .refuges
        .push(refuge(1_001, custom("wsh(pk(@0))", 801)));
    let result = analyze(&shared);
    assert_eq!(result.counts.groups, PlanFact::KnownUnderPlan(1));
    assert_eq!(result.counts.refuges, PlanFact::KnownUnderPlan(2));
    assert_eq!(known(&result.refuges[0].seats).len(), 3);
    let mut distinct = request(custom("wsh(multi(2,@0,@1))", 800), 2);
    for g in entered(&mut distinct.groups) {
        g.letter = PlanInput::Declared(Some('B'));
    }
    assert_eq!(
        analyze(&distinct).counts.groups,
        PlanFact::KnownUnderPlan(2)
    );
    let mut rooted = root_hot_request();
    assert_eq!(analyze(&rooted).counts.groups, PlanFact::KnownUnderPlan(4));
    entered(&mut rooted.groups).push(PlanGroup {
        id: PlanId(999),
        letter: PlanInput::Declared(Some('F')),
        origin: PlanInput::Declared(PlanSeedOrigin::Independent),
    });
    let result = analyze(&rooted);
    assert_eq!(result.counts.groups, PlanFact::KnownUnderPlan(5));
    known(&result.refuges[0].creator);
}

#[test]
fn w14s2_plan_partial() {
    let complete = request(PlanTemplate::Catalogue(PlanCatalogue::OwnerHeir), 2);
    let control = analyze(&complete);
    assert_eq!(
        control.context,
        PlanFact::KnownUnderPlan(PlanContext::FirstCard)
    );
    assert_eq!(
        path_sets(&control.refuges[0]),
        vec![(vec![seat(0)], 1), (vec![seat(1)], 1)]
    );
    for field in 0..9 {
        let mut req = complete.clone();
        match field {
            0 => req.context = PlanInput::Unentered,
            1 => req.tip = PlanInput::Unentered,
            2 => req.policy = PlanInput::Unentered,
            3 => req.refuges[0].template = PlanInput::Unentered,
            4 => req.refuges[0].slots = PlanInput::Unentered,
            5 => entered(&mut req.seats)[0].group = PlanInput::Unentered,
            6 => entered(&mut req.groups)[0].origin = PlanInput::Unentered,
            7 => entered(&mut req.roles)[0].held_groups = PlanInput::Unentered,
            8 => req.groups = PlanInput::Unentered,
            _ => unreachable!(),
        }
        let result = analyze(&req);
        assert_eq!(result.counts.people, PlanFact::KnownUnderPlan(1));
        if field <= 4 {
            incomplete(&result.refuges[0].paths);
        } else {
            assert_eq!(
                path_sets(&result.refuges[0]),
                vec![(vec![seat(0)], 1), (vec![seat(1)], 1)]
            );
            incomplete(&result.refuges[0].alone);
            incomplete(&result.refuges[0].needs);
            incomplete(&result.refuges[0].creator);
        }
    }
    for context in [
        PlanContext::Addendum,
        PlanContext::Successor,
        PlanContext::Upgrade,
    ] {
        let mut req = complete.clone();
        req.context = PlanInput::Declared(context);
        let result = analyze(&req);
        assert!(
            matches!(result.context, PlanFact::Unavailable(ref issues) if issues.iter().any(|i| i.code == PlanIssueCode::UnsupportedContext))
        );
        assert_eq!(result.counts.groups, PlanFact::KnownUnderPlan(2));
    }
    for field in 0..7 {
        let mut req = complete.clone();
        match field {
            0 => req.refuges[0].axis = PlanInput::Unentered,
            1 => req.refuges[0].own_wallet = PlanInput::Unentered,
            2 => req.refuges[0].name = PlanInput::Unentered,
            3 => req.refuges[0].fixed = PlanInput::Unentered,
            4 => req.seats = PlanInput::Unentered,
            5 => req.people = PlanInput::Unentered,
            6 => req.roles = PlanInput::Unentered,
            _ => unreachable!(),
        }
        let result = analyze(&req);
        incomplete(&result.refuges[0].creator);
        if field >= 5 {
            assert_eq!(
                path_sets(&result.refuges[0]),
                path_sets(&control.refuges[0])
            );
        }
    }
    let mut mixed = complete;
    mixed.refuges[0].template = PlanInput::Declared(custom("bad template", 800));
    entered(&mut mixed.groups)[0].origin =
        PlanInput::Declared(PlanSeedOrigin::Unsupported(PlanDependency::OwnRoot));
    entered(&mut mixed.roles)[0].held_groups = PlanInput::Unentered;
    let result = analyze(&mixed);
    invalid(&result.refuges[0].creator, PlanIssueCode::InvalidTemplate);
    if let PlanFact::Invalid(issues) = &result.refuges[0].creator {
        let positions: Vec<_> = [
            PlanIssueCode::InvalidTemplate,
            PlanIssueCode::UnsupportedDependency,
            PlanIssueCode::Missing,
        ]
        .iter()
        .map(|code| {
            issues
                .iter()
                .position(|i| i.code == *code)
                .expect("all blocking categories retained")
        })
        .collect();
        assert!(
            positions.windows(2).all(|p| p[0] < p[1]),
            "request declaration order"
        );
        for (i, issue) in issues.iter().enumerate() {
            assert!(!issues[..i].contains(issue), "deduplicated issues");
        }
    }
}

#[test]
fn w14s2_plan_invalid() {
    let complete = request(custom("wsh(pk(@0))", 800), 1);
    let control = analyze(&complete);
    assert_eq!(path_sets(&control.refuges[0]), vec![(vec![seat(0)], 1)]);
    let mut req = complete.clone();
    entered(&mut req.people).push(PlanPerson {
        id: PlanId(300),
        name: "second".into(),
    });
    invalid(&analyze(&req).counts.people, PlanIssueCode::DuplicateId);
    let mut req = complete.clone();
    entered(&mut req.people).push(PlanPerson {
        id: PlanId(301),
        name: "alice".into(),
    });
    invalid(&analyze(&req).counts.people, PlanIssueCode::DuplicateName);
    let mut req = complete.clone();
    let duplicate = entered(&mut req.groups)[0].clone();
    entered(&mut req.groups).push(duplicate);
    invalid(&analyze(&req).counts.groups, PlanIssueCode::DuplicateId);
    let mut req = complete.clone();
    entered(&mut req.seats)[0].typed = 1;
    invalid(&analyze(&req).mappings, PlanIssueCode::InvalidMapping);
    let mut req = complete.clone();
    req.refuges[0].template = PlanInput::Declared(custom("not a template", 800));
    invalid(
        &analyze(&req).refuges[0].normalized,
        PlanIssueCode::InvalidTemplate,
    );
    let mut req = complete.clone();
    req.refuges.clear();
    let result = analyze(&req);
    assert!(result.refuges.is_empty());
    assert_eq!(result.counts.refuges, PlanFact::KnownUnderPlan(0));
    incomplete(&result.layout);

    let mut repeated = complete.clone();
    repeated
        .refuges
        .push(refuge(1_001, custom("wsh(pk(@0))", 800)));
    assert_eq!(analyze(&repeated).counts.paths, PlanFact::KnownUnderPlan(2));
    repeated.refuges[1].template =
        PlanInput::Declared(custom("wsh(and_v(v:pk(@0),older(144)))", 800));
    let result = analyze(&repeated);
    assert_eq!(result.refuges.len(), 2, "do not prune an invalid refuge");
    invalid(
        &result.refuges[1].normalized,
        PlanIssueCode::InvalidTemplate,
    );

    for case in 0..8 {
        let mut req = complete.clone();
        match case {
            0 => {
                let copy = entered(&mut req.roles)[0].clone();
                entered(&mut req.roles).push(copy);
            }
            1 => entered(&mut req.roles)[0].person = PlanId(999),
            2 => entered(&mut req.roles).clear(),
            3 => add_person(&mut req, 301, "bob", PlanRoleKind::Creator, vec![]),
            4 => entered(&mut req.roles).push(PlanRole {
                person: PlanId(300),
                kind: PlanRoleKind::Executor,
                held_groups: PlanInput::Declared(vec![]),
            }),
            5 => add_person(&mut req, 301, "bob", PlanRoleKind::Helper, vec![group(0)]),
            6 => entered(&mut req.people)[0].name = "bad name".into(),
            7 => entered(&mut req.people).push(PlanPerson {
                id: PlanId(301),
                name: "orphan".into(),
            }),
            _ => unreachable!(),
        }
        invalid(
            &analyze(&req).refuges[0].creator,
            PlanIssueCode::InvalidPeople,
        );
    }
    for case in 0..5 {
        let mut req = complete.clone();
        match case {
            0 => entered(&mut req.seats)[0].group = PlanInput::Declared(PlanId(999)),
            1 => entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![PlanId(999)]),
            2 => {
                entered(&mut req.roles)[0].held_groups =
                    PlanInput::Declared(vec![group(0), group(0)])
            }
            3 => entered(&mut req.groups)[0].letter = PlanInput::Declared(None),
            4 => entered(&mut req.groups)[0].letter = PlanInput::Declared(Some('Q')),
            _ => unreachable!(),
        }
        invalid(
            &analyze(&req).refuges[0].creator,
            PlanIssueCode::InvalidGroups,
        );
    }
    let mut many = complete.clone();
    many.refuges = (0..8)
        .map(|id| refuge(1_000 + id, custom("wsh(pk(@0))", 800)))
        .collect();
    assert_eq!(analyze(&many).counts.paths, PlanFact::KnownUnderPlan(8));
    many.refuges.push(refuge(1_008, custom("wsh(pk(@0))", 800)));
    let result = analyze(&many);
    assert_eq!(result.refuges.len(), 9);
    assert!(matches!(result.layout, PlanFact::Invalid(_)));
    let mut duplicate = complete.clone();
    duplicate.refuges.push(duplicate.refuges[0].clone());
    invalid(
        &analyze(&duplicate).counts.refuges,
        PlanIssueCode::DuplicateId,
    );
    let mut mapping = complete.clone();
    entered(&mut mapping.seats).push(PlanSeat {
        id: seat(1),
        typed: 0,
        group: PlanInput::Declared(group(0)),
    });
    invalid(&analyze(&mapping).mappings, PlanIssueCode::InvalidMapping);
    entered(&mut mapping.seats)[1].typed = 32;
    invalid(&analyze(&mapping).mappings, PlanIssueCode::InvalidMapping);

    // Test the full stored-seat limit across individually valid shapes.
    // A single 33-key multisig would instead fail its own template limit.
    let multi = |start: u8, end: u8| {
        format!(
            "wsh(multi(1,{}))",
            (start..end)
                .map(|i| format!("@{i}"))
                .collect::<Vec<_>>()
                .join(",")
        )
    };
    let mut seats32 = request(custom(&multi(0, 16), 800), 32);
    seats32
        .refuges
        .push(refuge(1_001, custom(&multi(16, 32), 801)));
    let result = analyze(&seats32);
    assert_eq!(known(&result.mappings).len(), 32);
    assert_eq!(
        path_sets(&result.refuges[0]),
        vec![((0..16).map(seat).collect(), 1)]
    );
    assert_eq!(
        path_sets(&result.refuges[1]),
        vec![((16..32).map(seat).collect(), 1)]
    );
    let mut seats33 = seats32.clone();
    seats33
        .refuges
        .push(refuge(1_002, custom("wsh(pk(@32))", 802)));
    entered(&mut seats33.seats).push(PlanSeat {
        id: seat(32),
        typed: 32,
        group: PlanInput::Declared(group(0)),
    });
    invalid(&analyze(&seats33).mappings, PlanIssueCode::InvalidMapping);

    let branches = |n: u8| {
        let mut text = format!("pk(@{})", n - 1);
        for i in (0..n - 1).rev() {
            text = format!("or_i(pk(@{i}),{text})");
        }
        format!("wsh({text})")
    };
    let units16 = request(custom(&branches(16), 800), 16);
    assert_eq!(
        path_sets(&analyze(&units16).refuges[0]),
        (0..16).map(|i| (vec![seat(i)], 1)).collect::<Vec<_>>()
    );
    let units17 = request(custom(&branches(17), 800), 17);
    invalid(
        &analyze(&units17).refuges[0].normalized,
        PlanIssueCode::InvalidTemplate,
    );

    // Refuge names are unique by exact preserved text; different case is valid.
    let mut names = complete.clone();
    names.refuges[0].name = PlanInput::Declared(Some("Family".into()));
    let mut other = names.refuges[0].clone();
    other.id = PlanId(1_001);
    other.name = PlanInput::Declared(Some("family".into()));
    names.refuges.push(other);
    assert_eq!(analyze(&names).counts.refuges, PlanFact::KnownUnderPlan(2));
    names.refuges[1].name = names.refuges[0].name.clone();
    invalid(
        &analyze(&names).counts.refuges,
        PlanIssueCode::DuplicateName,
    );
    for origin in [
        PlanSeedOrigin::Root {
            origin: PlanOrigin::Current,
        },
        PlanSeedOrigin::RootChild {
            root: PlanId(700),
            origin: PlanOrigin::Current,
            index: PlanIndex::Undetermined,
        },
        PlanSeedOrigin::HotChild {
            parent: group(0),
            origin: PlanOrigin::Current,
            words: 12,
            index: PlanIndex::Undetermined,
        },
    ] {
        let mut req = root_request("wsh(pk(@0))", 1);
        entered(&mut req.groups).push(PlanGroup {
            id: PlanId(999),
            letter: PlanInput::Declared(Some('D')),
            origin: PlanInput::Declared(origin),
        });
        assert!(matches!(
            analyze(&req).refuges[0].creator,
            PlanFact::Invalid(_)
        ));
    }
}

#[test]
fn w14s2_plan_holds_not_alone() {
    let req = three_people();
    let result = analyze(&req);
    assert_eq!(
        result.refuges[0].creator,
        PlanFact::KnownUnderPlan(PlanCreator::Holds)
    );
    let alone = known(&result.refuges[0].alone);
    assert_eq!(alone[0].person, PlanId(300));
    assert!(!alone[0].signs_nothing);
    assert_eq!(
        alone[0].cells,
        vec![PlanFact::KnownUnderPlan(PlanAloneCell::With(vec![PlanId(
            301
        )]))]
    );
    assert_eq!(alone[1].person, PlanId(301));
    assert_eq!(
        alone[1].cells,
        vec![PlanFact::KnownUnderPlan(PlanAloneCell::With(vec![PlanId(
            300
        )]))]
    );
}

fn unavailable<T: std::fmt::Debug>(fact: &PlanFact<T>, code: PlanIssueCode) {
    assert!(
        matches!(fact, PlanFact::Unavailable(issues) if !issues.is_empty() && issues.iter().any(|i| i.code == code)),
        "assertion failed: expected unavailable {code:?}, got {fact:?}"
    );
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

#[test]
fn w14s2_plan_gift_never() {
    let mut req = request(PlanTemplate::Catalogue(PlanCatalogue::GiftSolo), 1);
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![]);
    add_person(&mut req, 301, "bob", PlanRoleKind::Gift, vec![group(0)]);
    let result = analyze(&req);
    assert_eq!(
        result.refuges[0].creator,
        PlanFact::KnownUnderPlan(PlanCreator::NoHeldSeatOrRegrowPath)
    );
    assert_eq!(
        known(&result.refuges[0].alone),
        &vec![
            PlanAloneRow {
                person: PlanId(300),
                signs_nothing: true,
                cells: vec![]
            },
            PlanAloneRow {
                person: PlanId(301),
                signs_nothing: false,
                cells: vec![PlanFact::KnownUnderPlan(PlanAloneCell::Alone)]
            },
        ]
    );
    assert_eq!(
        result.refuges[0].revocable_gift,
        PlanFact::KnownUnderPlan(false)
    );
    let mut second = req.refuges[0].clone();
    second.id = PlanId(1_001);
    req.refuges.push(second);
    let two = analyze(&req);
    assert_eq!(
        two.refuges.iter().map(|r| r.id).collect::<Vec<_>>(),
        vec![PlanId(1_000), PlanId(1_001)]
    );
    for refuge in &two.refuges {
        assert_eq!(
            refuge.creator,
            PlanFact::KnownUnderPlan(PlanCreator::NoHeldSeatOrRegrowPath)
        );
    }
    entered(&mut req.roles)[0].held_groups = PlanInput::Unentered;
    for refuge in &analyze(&req).refuges {
        incomplete(&refuge.creator);
        incomplete(&refuge.revocable_gift);
        assert_eq!(path_sets(refuge), vec![(vec![seat(0)], 1)]);
    }
}

#[test]
fn w14s2_plan_regrow() {
    let one = root_request("wsh(pk(@0))", 1);
    let result = analyze(&one);
    assert_eq!(
        result.refuges[0].creator,
        PlanFact::KnownUnderPlan(PlanCreator::Regrow {
            path: 1,
            roots: vec![root_letters(700, &['B'])],
        })
    );
    assert_eq!(
        known(&result.refuges[0].alone)[0].cells,
        vec![PlanFact::KnownUnderPlan(PlanAloneCell::Alone)]
    );
    assert_eq!(known(&result.refuges[0].seats)[0].group, group(0));

    let mut two = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut two.groups).push(root_group(701));
    root_child(&mut two, 1, 701, 'D');
    assert_eq!(
        analyze(&two).refuges[0].creator,
        PlanFact::KnownUnderPlan(PlanCreator::Regrow {
            path: 1,
            roots: vec![root_letters(700, &['B']), root_letters(701, &['D'])],
        })
    );

    let mut threshold = root_request("wsh(multi(2,@0,@1,@2))", 3);
    entered(&mut threshold.groups)[2].origin = PlanInput::Declared(PlanSeedOrigin::Independent);
    entered(&mut threshold.roles)[1].held_groups = PlanInput::Declared(vec![group(0), group(1)]);
    add_person(
        &mut threshold,
        302,
        "carol",
        PlanRoleKind::Cosigner,
        vec![group(2)],
    );
    let result = analyze(&threshold);
    assert_eq!(
        known(&result.refuges[0].alone)[0].cells,
        vec![PlanFact::KnownUnderPlan(PlanAloneCell::Alone)]
    );
    assert_eq!(
        result.refuges[0].creator,
        PlanFact::KnownUnderPlan(PlanCreator::NoHeldSeatOrRegrowPath)
    );

    let mut later = root_request("wsh(or_i(pk(@0),and_v(v:pk(@1),after(1260000))))", 2);
    entered(&mut later.refuges[0].axis).delta_blocks = Some(52_560);
    entered(&mut later.groups)[0].letter = PlanInput::Declared(Some('A'));
    entered(&mut later.groups)[0].origin = PlanInput::Declared(PlanSeedOrigin::Independent);
    entered(&mut later.groups)[1].letter = PlanInput::Declared(Some('B'));
    entered(&mut later.roles)[1].held_groups = PlanInput::Declared(vec![group(1)]);
    add_person(
        &mut later,
        302,
        "carol",
        PlanRoleKind::Cosigner,
        vec![group(0)],
    );
    let result = analyze(&later);
    assert_eq!(
        path_sets(&result.refuges[0]),
        vec![(vec![seat(0)], 1), (vec![seat(1)], 1)]
    );
    assert_eq!(
        result.refuges[0].creator,
        PlanFact::KnownUnderPlan(PlanCreator::Regrow {
            path: 2,
            roots: vec![root_letters(700, &['B'])],
        })
    );
}

#[test]
fn w14s2_plan_root_hot() {
    let complete = root_hot_request();
    let result = analyze(&complete);
    assert_eq!(result.counts.groups, PlanFact::KnownUnderPlan(4));
    assert_eq!(
        result.refuges[0].creator,
        PlanFact::KnownUnderPlan(PlanCreator::Regrow {
            path: 1,
            roots: vec![root_letters(700, &['B', 'D'])],
        })
    );
    let alone = known(&result.refuges[0].alone);
    assert_eq!(
        alone[0].cells,
        vec![
            PlanFact::KnownUnderPlan(PlanAloneCell::Alone),
            PlanFact::KnownUnderPlan(PlanAloneCell::Never),
        ]
    );
    assert_eq!(
        alone[2].cells,
        vec![
            PlanFact::KnownUnderPlan(PlanAloneCell::Never),
            PlanFact::KnownUnderPlan(PlanAloneCell::Alone),
        ]
    );
    // The creator's root-derived B,D satisfy the cold path, but do not supply H.
    assert_eq!(
        known(&result.refuges[0].needs)[0].from_roots,
        vec![root_letters(700, &['B', 'D'])]
    );
    for (held, expected) in [
        (vec![group(0)], PlanAloneCell::With(vec![PlanId(300)])),
        (vec![group(2)], PlanAloneCell::Never),
    ] {
        let mut req = complete.clone();
        entered(&mut req.roles)[1].held_groups = PlanInput::Declared(held);
        add_person(
            &mut req,
            303,
            "dana",
            PlanRoleKind::Heir,
            vec![group(0), group(1)],
        );
        assert_eq!(
            known(&analyze(&req).refuges[0].alone)[1].cells,
            vec![
                PlanFact::KnownUnderPlan(expected),
                PlanFact::KnownUnderPlan(PlanAloneCell::Alone),
            ]
        );
    }
    for group_index in [0, 2, 3] {
        let mut req = complete.clone();
        entered(&mut req.groups)[group_index].origin = PlanInput::Unentered;
        let result = analyze(&req);
        incomplete(&result.refuges[0].alone);
        incomplete(&result.refuges[0].creator);
        assert_eq!(
            path_sets(&result.refuges[0]),
            vec![(vec![seat(0), seat(1)], 2), (vec![seat(2)], 1)]
        );
    }
    for dependency in [
        PlanDependency::SeatGrown,
        PlanDependency::Grandchild,
        PlanDependency::OwnRoot,
    ] {
        let mut req = complete.clone();
        entered(&mut req.groups)[0].origin =
            PlanInput::Declared(PlanSeedOrigin::Unsupported(dependency));
        unavailable(
            &analyze(&req).refuges[0].creator,
            PlanIssueCode::UnsupportedDependency,
        );
    }
    let mut unused = complete.clone();
    entered(&mut unused.groups).push(root_group(701));
    invalid(
        &analyze(&unused).refuges[0].creator,
        PlanIssueCode::InvalidRoot,
    );

    // The public graph preserves the same structural hot boundary as create.
    // These are valid scripts, so holder refusal must not erase their paths.
    for (text, count) in [
        ("wsh(multi(2,@0,@1,@2))", 3),
        ("wsh(or_i(pk(@0),multi(2,@1,@2)))", 3),
        ("wsh(and_v(v:pk(@0),or_i(pk(@1),pk(@2))))", 3),
        ("wsh(thresh(2,pk(@0),a:or_d(pk(@2),pk(@1)),s:pk(@3)))", 4),
    ] {
        for pending_letter in [false, true] {
            let mut req = complete.clone();
            req.refuges[0].template = PlanInput::Declared(custom(text, 800));
            if count == 4 {
                entered(&mut req.seats).push(PlanSeat {
                    id: seat(3),
                    typed: 3,
                    group: PlanInput::Declared(group(3)),
                });
                entered(&mut req.groups).push(PlanGroup {
                    id: group(3),
                    letter: PlanInput::Declared(Some('F')),
                    origin: PlanInput::Declared(PlanSeedOrigin::Independent),
                });
            }
            if pending_letter {
                entered(&mut req.groups)[2].letter = PlanInput::Declared(None);
            } else if let PlanSeedOrigin::HotChild { index, .. } =
                entered(&mut entered(&mut req.groups)[2].origin)
            {
                *index = PlanIndex::Declared(0);
            }
            let result = analyze(&req);
            known(&result.refuges[0].normalized);
            assert!(!known(&result.refuges[0].paths).is_empty());
            assert_eq!(result.counts.groups, PlanFact::KnownUnderPlan(count + 1));
            invalid(&result.refuges[0].seats, PlanIssueCode::InvalidHot);
            invalid(&result.refuges[0].alone, PlanIssueCode::InvalidHot);
            invalid(&result.refuges[0].needs, PlanIssueCode::InvalidHot);
            invalid(&result.refuges[0].creator, PlanIssueCode::InvalidHot);
            invalid(&result.refuges[0].revocable_gift, PlanIssueCode::InvalidHot);
            if let PlanFact::Invalid(issues) = &result.refuges[0].creator {
                assert!(issues.iter().any(|i| i.code == PlanIssueCode::InvalidHot
                    && i.field == "groups.origin"
                    && i.input_index == Some(2)
                    && i.refuge == Some(PlanId(1_000))));
            }
        }
    }
    let mut repeated_hot = complete.clone();
    repeated_hot
        .refuges
        .push(refuge(1_001, custom("wsh(pk(@2))", 801)));
    let result = analyze(&repeated_hot);
    assert_eq!(result.counts.paths, PlanFact::KnownUnderPlan(3));
    for r in &result.refuges {
        invalid(&r.creator, PlanIssueCode::InvalidHot);
    }
    let mut unseated = complete;
    unseated.refuges[0].template = PlanInput::Declared(custom("wsh(multi(2,@0,@1))", 800));
    entered(&mut unseated.seats).remove(0);
    entered(&mut unseated.seats)[0].typed = 0;
    entered(&mut unseated.seats)[1].typed = 1;
    invalid(
        &analyze(&unseated).refuges[0].creator,
        PlanIssueCode::InvalidRoot,
    );
}

#[test]
fn w14s2_plan_pending_indices() {
    let complete = root_hot_request();
    let pending = analyze(&complete);
    assert_eq!(
        path_sets(&pending.refuges[0]),
        vec![(vec![seat(0), seat(1)], 2), (vec![seat(2)], 1)]
    );
    assert_eq!(pending.counts.groups, PlanFact::KnownUnderPlan(4));
    let mut selected = complete.clone();
    for (position, index) in [(0, 274_124), (1, 274_125)] {
        if let PlanSeedOrigin::RootChild { index: value, .. } =
            entered(&mut entered(&mut selected.groups)[position].origin)
        {
            *value = PlanIndex::Declared(index);
        }
    }
    if let PlanSeedOrigin::HotChild { index, .. } =
        entered(&mut entered(&mut selected.groups)[2].origin)
    {
        *index = PlanIndex::Declared(15);
    }
    let chosen = analyze(&selected);
    assert_eq!(chosen.refuges[0].alone, pending.refuges[0].alone);
    assert_ne!(chosen.basis, pending.basis);
    let mut earlier = complete.clone();
    if let PlanSeedOrigin::RootChild { origin, .. } =
        entered(&mut entered(&mut earlier.groups)[0].origin)
    {
        *origin = PlanOrigin::Earlier;
    }
    assert_ne!(analyze(&earlier).basis, pending.basis);
    assert_eq!(analyze(&earlier).refuges[0].alone, pending.refuges[0].alone);

    for (first, second, origin) in [
        (
            PlanIndex::Undetermined,
            PlanIndex::Undetermined,
            PlanOrigin::Current,
        ),
        (
            PlanIndex::Declared(274_124),
            PlanIndex::Undetermined,
            PlanOrigin::Current,
        ),
        (
            PlanIndex::Declared(274_124),
            PlanIndex::Declared(274_125),
            PlanOrigin::Current,
        ),
        (
            PlanIndex::Undetermined,
            PlanIndex::Undetermined,
            PlanOrigin::Earlier,
        ),
    ] {
        let mut req = complete.clone();
        let groups = entered(&mut req.groups);
        groups[0].origin = PlanInput::Declared(PlanSeedOrigin::RootChild {
            root: PlanId(700),
            origin: PlanOrigin::Current,
            index: first,
        });
        groups[1].letter = PlanInput::Declared(Some('B'));
        groups[1].origin = PlanInput::Declared(PlanSeedOrigin::RootChild {
            root: PlanId(700),
            origin,
            index: second,
        });
        let result = analyze(&req);
        invalid(&result.refuges[0].creator, PlanIssueCode::InvalidRoot);
        if let PlanFact::Invalid(issues) = &result.refuges[0].creator {
            assert!(
                issues
                    .iter()
                    .any(|i| i.code == PlanIssueCode::InvalidRoot && i.input_index == Some(1))
            );
        }
        assert_eq!(result.counts.groups, PlanFact::KnownUnderPlan(4));
    }
    for bad_index in [274_123, 278_220] {
        let mut req = complete.clone();
        if let PlanSeedOrigin::RootChild { index, .. } =
            entered(&mut entered(&mut req.groups)[0].origin)
        {
            *index = PlanIndex::Declared(bad_index);
        }
        invalid(
            &analyze(&req).refuges[0].creator,
            PlanIssueCode::InvalidRoot,
        );
    }
    for (words, index, letter) in [(13, 0, Some('H')), (12, 16, Some('H')), (12, 0, Some('B'))] {
        let mut req = complete.clone();
        let hot = &mut entered(&mut req.groups)[2];
        hot.letter = PlanInput::Declared(letter);
        hot.origin = PlanInput::Declared(PlanSeedOrigin::HotChild {
            parent: group(0),
            origin: PlanOrigin::Current,
            words,
            index: PlanIndex::Declared(index),
        });
        invalid(&analyze(&req).refuges[0].creator, PlanIssueCode::InvalidHot);
    }
    let mut req = complete.clone();
    entered(&mut req.groups)[2].letter = PlanInput::Declared(None);
    assert_eq!(analyze(&req).refuges[0].alone, pending.refuges[0].alone);

    let mut shared = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut shared.seats)[1].group = PlanInput::Declared(group(0));
    entered(&mut shared.groups).remove(1);
    entered(&mut shared.roles)[1].held_groups = PlanInput::Declared(vec![group(0)]);
    let result = analyze(&shared);
    assert_eq!(result.counts.groups, PlanFact::KnownUnderPlan(2));
    assert_eq!(
        known(&result.refuges[0].alone)[1].cells,
        vec![PlanFact::KnownUnderPlan(PlanAloneCell::Alone)]
    );
    assert_eq!(
        known(&result.refuges[0].needs)[1].held_groups,
        vec![group(0)]
    );
}

#[test]
fn w14s2_plan_timing() {
    use mr_codec::api::typed::Opens;
    let mut gift = request(PlanTemplate::Catalogue(PlanCatalogue::Gift), 2);
    let result = analyze(&gift);
    assert_eq!(
        known(&result.refuges[0].timing).epoch,
        PlanEpoch::Selected(0)
    );
    for (path, block) in known(&result.refuges[0].paths)
        .iter()
        .zip([1_260_000, 1_312_560])
    {
        assert_eq!(
            path.conditions,
            vec![PlanCondition::Height {
                block,
                reached: false
            }]
        );
    }
    entered(&mut gift.tip).height = 1_260_000;
    let result = analyze(&gift);
    assert_eq!(
        known(&result.refuges[0].timing).epoch,
        PlanEpoch::Selected(1)
    );
    for (path, block) in known(&result.refuges[0].paths)
        .iter()
        .zip([1_312_560, 1_365_120])
    {
        assert_eq!(
            path.conditions,
            vec![PlanCondition::Height {
                block,
                reached: false
            }]
        );
    }
    let mut req = request(custom("wsh(and_v(v:pk(@0),after(1250100)))", 800), 1);
    entered(&mut req.refuges[0].axis).delta_blocks = Some(52_560);
    entered(&mut req.policy).min_lead_days = 0;
    let result = analyze(&req);
    let paths = known(&result.refuges[0].paths);
    assert_eq!(
        paths[0].conditions,
        vec![PlanCondition::Height {
            block: 1_250_100,
            reached: false
        }]
    );
    assert_eq!(
        paths[0].opens,
        vec![Opens::Band {
            block: 1_250_100,
            early: "2027-01-15".into(),
            late: "2027-01-16".into(),
        }]
    );
    entered(&mut req.tip).height = 1_250_100;
    let result = analyze(&req);
    assert_eq!(
        known(&result.refuges[0].paths)[0].conditions,
        vec![PlanCondition::Height {
            block: 1_250_100,
            reached: true
        }]
    );
    assert!(known(&result.refuges[0].paths)[0].opens.is_empty());
    for (encoded, condition, display) in [
        (144, PlanCondition::WaitBlocks(144), "21 hours"),
        (
            4_194_305,
            PlanCondition::WaitSeconds(512),
            "less than 1 hour",
        ),
    ] {
        let req = request(
            custom(&format!("wsh(and_v(v:pk(@0),older({encoded})))"), 800),
            1,
        );
        let result = analyze(&req);
        assert_eq!(
            known(&result.refuges[0].paths)[0].conditions,
            vec![condition]
        );
        assert_eq!(
            known(&result.refuges[0].paths)[0].opens,
            vec![Opens::AfterEachDeposit(display.into())]
        );
        assert_eq!(known(&result.refuges[0].timing).delta_blocks_duration, None);
        assert_eq!(
            known(&result.refuges[0].timing).delta_seconds_duration,
            None
        );
    }
    let mut no_axis = request(custom("wsh(pk(@0))", 800), 1);
    entered(&mut no_axis.policy).min_lead_days = u32::MAX;
    let result = analyze(&no_axis);
    assert_eq!(
        known(&result.refuges[0].timing).epoch,
        PlanEpoch::Selected(0)
    );
    assert_eq!(known(&result.layout).lead_blocks, i64::from(u32::MAX) * 144);
    assert_eq!(
        known(&result.layout).lead_seconds,
        i64::from(u32::MAX) * 86_400
    );

    let mut combined = request(
        custom(
            "wsh(or_i(and_v(v:pk(@0),and_v(v:after(1250100),older(144))),and_v(v:pk(@1),and_v(v:after(1800000100),older(4194305)))))",
            800,
        ),
        2,
    );
    entered(&mut combined.policy).min_lead_days = 0;
    entered(&mut combined.refuges[0].axis).delta_blocks = Some(52_560);
    entered(&mut combined.refuges[0].axis).delta_seconds = Some(31_536_000);
    let result = analyze(&combined);
    let paths = known(&result.refuges[0].paths);
    assert_eq!(paths.len(), 2);
    assert_eq!(
        paths[0].conditions,
        vec![
            PlanCondition::Height {
                block: 1_250_100,
                reached: false
            },
            PlanCondition::WaitBlocks(144)
        ]
    );
    assert_eq!(
        paths[1].conditions,
        vec![
            PlanCondition::Time {
                seconds: 1_800_000_100,
                reached: false
            },
            PlanCondition::WaitSeconds(512)
        ]
    );
    assert_eq!(
        paths[0].opens.last(),
        Some(&Opens::AfterEachDeposit("21 hours".into()))
    );
    assert_eq!(
        paths[1].opens,
        vec![
            Opens::TimeLock("2027-01-15".into()),
            Opens::AfterEachDeposit("less than 1 hour".into())
        ]
    );
    let timing = known(&result.refuges[0].timing);
    assert_eq!(
        timing.delta_blocks_duration,
        Some("1 epoch ≈ 347 … 383 days".into())
    );
    assert_eq!(
        timing.delta_seconds_duration,
        Some("1 epoch ≈ 365.0 days".into())
    );

    // Signet's discrepancy is a warning; consent never admits an impossible tip.
    let expected = mr_codec::tip::check_tip(
        Network::Signet,
        mr_codec::eval::Tip {
            height: i64::from(Q.height),
            time: i64::from(Q.median_time),
        },
        mr_codec::tip::TipMode::Refuse,
    )
    .unwrap();
    assert_eq!(result.notes, expected.lines);
    for accept in [false, true] {
        let mut req = combined.clone();
        entered(&mut req.policy).accept_tip = accept;
        assert_eq!(analyze(&req).notes, result.notes);
        entered(&mut req.tip).median_time = 1_598_918_399;
        invalid(&analyze(&req).tip, PlanIssueCode::InvalidTip);
        entered(&mut req.tip).median_time = Q.median_time;
        entered(&mut req.tip).height = 500_000_000;
        invalid(&analyze(&req).tip, PlanIssueCode::InvalidTip);
    }
}

#[test]
fn w14s2_plan_no_epoch() {
    let mut req = request(custom("wsh(and_v(v:pk(@0),after(499999999)))", 800), 1);
    entered(&mut req.refuges[0].axis).delta_blocks = Some(52_560);
    entered(&mut req.tip).height = 499_999_999;
    let result = analyze(&req);
    assert_eq!(
        known(&result.refuges[0].timing).epoch,
        PlanEpoch::NoQualifyingEpoch
    );
    unavailable(&result.refuges[0].paths, PlanIssueCode::NoQualifyingEpoch);
    unavailable(&result.refuges[0].creator, PlanIssueCode::NoQualifyingEpoch);
    assert_eq!(result.counts.people, PlanFact::KnownUnderPlan(1));
    req.tip = PlanInput::Unentered;
    incomplete(&analyze(&req).refuges[0].timing);
    req.tip = PlanInput::Declared(PlanTip {
        height: 500_000_000,
        ..Q
    });
    invalid(&analyze(&req).tip, PlanIssueCode::InvalidTip);
    req.tip = PlanInput::Declared(Q);
    req.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(801),
        text: "shift:-1".into(),
    }));
    let control = analyze(&req);
    let normalized = known(&control.refuges[0].normalized);
    assert_eq!(normalized.slot_count, 2);
    assert_eq!(normalized.rows, vec!["shift:-1"]);
    // One unit: valid width reaches the member's height-range check.
    req.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(801),
        text: "shift:1".into(),
    }));
    let result = analyze(&req);
    invalid(&result.refuges[0].normalized, PlanIssueCode::InvalidRows);
    if let PlanFact::Invalid(issues) = &result.refuges[0].normalized {
        assert!(issues.iter().any(|issue| {
            issue.code == PlanIssueCode::InvalidRows
                && issue.source == Some(PlanId(801))
                && issue.line == Some(1)
        }));
    }
}

#[test]
fn w14s2_plan_limits() {
    let keys = (1..16)
        .map(|i| format!("s:pk(@{i})"))
        .collect::<Vec<_>>()
        .join(",");
    let req = request(custom(&format!("wsh(thresh(8,pk(@0),{keys}))"), 800), 16);
    let result = analyze(&req);
    assert_eq!(
        path_sets(&result.refuges[0]),
        vec![((0..16).map(seat).collect(), 8)]
    );
    assert_eq!(
        known(&result.refuges[0].alone)[0].cells,
        vec![PlanFact::KnownUnderPlan(PlanAloneCell::Alone)]
    );
    let keys = (1..15)
        .map(|i| format!("s:pk(@{i})"))
        .collect::<Vec<_>>()
        .join(",");
    let req = request(
        custom(&format!("wsh(thresh(8,pk(@0),{keys},sln:older(144)))"), 800),
        15,
    );
    let result = analyze(&req);
    let paths = known(&result.refuges[0].paths);
    assert_eq!(paths.len(), 2);
    let lockless = paths.iter().find(|p| p.conditions.is_empty()).unwrap();
    let waiting = paths.iter().find(|p| !p.conditions.is_empty()).unwrap();
    assert_eq!(lockless.quorum, 8);
    assert_eq!(waiting.quorum, 7);
    assert_eq!(waiting.conditions, vec![PlanCondition::WaitBlocks(144)]);
    assert_eq!(lockless.seats, (0..15).map(seat).collect::<Vec<_>>());
    assert_eq!(waiting.seats, lockless.seats);
}

#[test]
fn w14s2_plan_invariants() {
    let req = request(custom("wsh(or_i(pk(@1),pk(@0)))", 800), 2);
    let result = analyze(&req);
    assert_eq!(
        result.mappings,
        PlanFact::KnownUnderPlan(vec![
            PlanMapping {
                id: seat(1),
                typed: 1,
                stored: 0
            },
            PlanMapping {
                id: seat(0),
                typed: 0,
                stored: 1
            },
        ])
    );
    assert_eq!(
        path_sets(&result.refuges[0]),
        vec![(vec![seat(1)], 1), (vec![seat(0)], 1)]
    );
    let repeated = analyze(&req);
    assert_eq!(
        repeated, result,
        "same immutable public input yields same facts"
    );
    for mapping in known(&result.mappings) {
        assert!(
            known(&result.refuges[0].normalized)
                .local_to_stored
                .contains(&mapping.stored)
        );
    }
    let mut missing = req.clone();
    entered(&mut missing.seats).pop();
    invalid(&analyze(&missing).mappings, PlanIssueCode::InvalidMapping);
    let mut alias = req;
    entered(&mut alias.seats)[1].id = seat(0);
    invalid(&analyze(&alias).mappings, PlanIssueCode::DuplicateId);
    // Caller-tree rejection is a real compile-fail client in the signature gate;
    // runtime fault injection belongs to the three private seam tests.
}

// Independent finite-set oracle: no production quorum or closure helper is used.
fn collaborator_oracle(
    holdings: &[u8],
    person: usize,
    quorum: u32,
    path: u8,
) -> Option<PlanAloneCell> {
    let mine = holdings[person] & path;
    if mine == 0 {
        return None;
    }
    if mine.count_ones() >= quorum {
        return Some(PlanAloneCell::Alone);
    }
    let others: Vec<_> = (0..holdings.len()).filter(|i| *i != person).collect();
    let mut candidates = Vec::new();
    for bits in 1usize..(1usize << others.len()) {
        let chosen: Vec<_> = others
            .iter()
            .enumerate()
            .filter_map(|(bit, &i)| (bits & (1 << bit) != 0).then_some(i))
            .collect();
        let union = chosen
            .iter()
            .fold(mine, |all, &i| all | (holdings[i] & path));
        if union.count_ones() >= quorum {
            candidates.push(chosen);
        }
    }
    candidates.sort_by(|a, b| (a.len(), a).cmp(&(b.len(), b)));
    Some(candidates.first().map_or(PlanAloneCell::Never, |ids| {
        PlanAloneCell::With(ids.iter().map(|&i| PlanId(300 + i as u64)).collect())
    }))
}

#[test]
fn w14s2_plan_collaborators() {
    let control = analyze(&three_people());
    assert_eq!(
        known(&control.refuges[0].alone)[0].cells,
        vec![PlanFact::KnownUnderPlan(PlanAloneCell::With(vec![PlanId(
            301
        )]))]
    );
    // Every assignment of three seats to three people, including overlap,
    // nobody holding a seat, complete unions, and ties in first-role order.
    for a in 0u8..8 {
        for b in 0u8..8 {
            for c in 0u8..8 {
                let holdings = [a, b, c];
                let mut req = three_people();
                entered(&mut req.roles).remove(2);
                for (role, bits) in entered(&mut req.roles).iter_mut().zip(holdings) {
                    // Executor permits explicit empty holdings, unlike Cosigner.
                    if role.kind != PlanRoleKind::Creator {
                        role.kind = PlanRoleKind::Executor;
                    }
                    role.held_groups = PlanInput::Declared(
                        (0..3).filter(|i| bits & (1 << i) != 0).map(group).collect(),
                    );
                }
                let result = analyze(&req);
                for (i, row) in known(&result.refuges[0].alone).iter().enumerate() {
                    assert_eq!(row.person, PlanId(300 + i as u64));
                    match collaborator_oracle(&holdings, i, 2, 7) {
                        None => {
                            assert!(row.signs_nothing);
                            assert!(row.cells.is_empty());
                        }
                        Some(cell) => {
                            assert!(!row.signs_nothing);
                            assert_eq!(row.cells, vec![PlanFact::KnownUnderPlan(cell)]);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn w14s2_plan_needs() {
    let mut req = three_people();
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0), group(1)]);
    entered(&mut req.groups)[0].letter = PlanInput::Declared(Some('D'));
    entered(&mut req.groups)[1].letter = PlanInput::Declared(Some('B'));
    entered(&mut req.groups)[2].letter = PlanInput::Declared(Some('F'));
    let result = analyze(&req);
    assert_eq!(
        known(&result.refuges[0].needs),
        &vec![PlanNeeds {
            path: 1,
            quorum: 2,
            person: PlanId(300),
            held_groups: vec![group(0), group(1)],
            from_roots: vec![],
        }]
    );
    let mut same_letter = req.clone();
    entered(&mut same_letter.groups)[0].letter = PlanInput::Declared(Some('B'));
    assert_eq!(
        known(&analyze(&same_letter).refuges[0].needs)[0].held_groups,
        vec![group(0), group(1)]
    );

    entered(&mut req.roles)[0].held_groups =
        PlanInput::Declared(vec![group(0), group(1), group(2)]);
    let result = analyze(&req);
    assert_eq!(
        known(&result.refuges[0].needs)[0].held_groups,
        vec![group(1), group(2)],
        "delete redundant seats in ascending stored order"
    );
    entered(&mut req.roles)[1].held_groups = PlanInput::Declared(vec![group(0)]);
    entered(&mut req.roles)[2].held_groups = PlanInput::Declared(vec![group(1)]);
    let result = analyze(&req);
    assert_eq!(
        known(&result.refuges[0].needs)
            .iter()
            .map(|n| n.person)
            .collect::<Vec<_>>(),
        vec![PlanId(300), PlanId(301)]
    );
    assert_eq!(
        known(&result.refuges[0].needs)[1].held_groups,
        vec![group(0), group(1)]
    );

    req.refuges[0].template = PlanInput::Declared(custom(
        "wsh(and_v(v:multi(2,@0,@1,@2),or_i(older(144),older(288))))",
        800,
    ));
    entered(&mut req.roles).swap(0, 1);
    let result = analyze(&req);
    assert_eq!(
        known(&result.refuges[0].needs)
            .iter()
            .map(|n| (n.path, n.person))
            .collect::<Vec<_>>(),
        vec![
            (1, PlanId(301)),
            (1, PlanId(300)),
            (2, PlanId(301)),
            (2, PlanId(300))
        ]
    );

    let root = root_request("wsh(multi(2,@0,@1))", 2);
    let result = analyze(&root);
    assert_eq!(
        known(&result.refuges[0].needs),
        &vec![
            PlanNeeds {
                path: 1,
                quorum: 2,
                person: PlanId(300),
                held_groups: vec![],
                from_roots: vec![root_letters(700, &['B', 'D'])]
            },
            PlanNeeds {
                path: 1,
                quorum: 2,
                person: PlanId(301),
                held_groups: vec![group(0), group(1)],
                from_roots: vec![]
            },
        ]
    );

    let mut mixed = root.clone();
    entered(&mut mixed.groups)[1].origin = PlanInput::Declared(PlanSeedOrigin::Independent);
    entered(&mut mixed.roles)[0].held_groups = PlanInput::Declared(vec![group(1)]);
    assert_eq!(
        known(&analyze(&mixed).refuges[0].needs)[0],
        PlanNeeds {
            path: 1,
            quorum: 2,
            person: PlanId(300),
            held_groups: vec![group(1)],
            from_roots: vec![root_letters(700, &['B'])],
        }
    );
    let mut ordered_roots = root;
    entered(&mut ordered_roots.groups).push(root_group(701));
    root_child(&mut ordered_roots, 1, 701, 'D');
    entered(&mut ordered_roots.groups).swap(2, 3);
    assert_eq!(
        known(&analyze(&ordered_roots).refuges[0].needs)[0].from_roots,
        vec![root_letters(701, &['D']), root_letters(700, &['B'])]
    );

    let mut hot = request(custom("wsh(or_i(pk(@0),pk(@1)))", 800), 2);
    entered(&mut hot.groups)[0].letter = PlanInput::Declared(Some('H'));
    entered(&mut hot.groups)[0].origin = PlanInput::Declared(PlanSeedOrigin::HotChild {
        parent: PlanId(999),
        origin: PlanOrigin::Current,
        words: 12,
        index: PlanIndex::Undetermined,
    });
    entered(&mut hot.groups).push(PlanGroup {
        id: PlanId(999),
        letter: PlanInput::Declared(Some('D')),
        origin: PlanInput::Declared(PlanSeedOrigin::Independent),
    });
    entered(&mut hot.roles)[0].held_groups = PlanInput::Declared(vec![PlanId(999), group(1)]);
    let result = analyze(&hot);
    assert!(known(&result.refuges[0].needs).is_empty());
    assert_eq!(
        path_sets(&result.refuges[0]),
        vec![(vec![seat(0)], 1), (vec![seat(1)], 1)]
    );
    hot.refuges[0].template = PlanInput::Declared(custom("wsh(multi(2,@0,@1))", 800));
    let invalid_hot = analyze(&hot);
    invalid(&invalid_hot.refuges[0].needs, PlanIssueCode::InvalidHot);
    assert_eq!(
        path_sets(&invalid_hot.refuges[0]),
        vec![(vec![seat(0), seat(1)], 2)]
    );
    // The child-vs-parent witness assertion belongs to the private neutral
    // projection seam; no admitted hot/quorum2 fixture can reach Needs.
}

#[test]
fn w14s2_plan_comparison_basis() {
    let original = request(PlanTemplate::Catalogue(PlanCatalogue::OwnerHeir), 2);
    let result = analyze(&original);
    assert_eq!(
        known(&result.refuges[0].normalized).local_to_stored,
        vec![0, 1]
    );
    assert_eq!(result.basis, original);
    assert_eq!(result.network, Network::Signet);
    // No keys/seeds are involved in this explicit-network snapshot check.
    let other_network = analyze_on(&original, Network::Testnet);
    assert_eq!(other_network.basis, original);
    assert_eq!(other_network.network, Network::Testnet);
    assert_ne!(other_network.network, result.network);
    for field in 0..19 {
        let mut changed = original.clone();
        match field {
            0 => changed.id = PlanId(1),
            1 => entered(&mut changed.tip).id = PlanId(901),
            2 => entered(&mut changed.tip).height += 1,
            3 => entered(&mut changed.tip).median_time += 1,
            4 => entered(&mut changed.policy).room = Some(0),
            5 => entered(&mut changed.policy).horizon = Some(11),
            6 => entered(&mut changed.policy).min_lead_days = 0,
            7 => changed.refuges[0].fixed = PlanInput::Declared(true),
            8 => changed.refuges[0].name = PlanInput::Declared(Some("Family".into())),
            9 => changed.refuges[0].slots = PlanInput::Declared(PlanSlots::Classic),
            10 => {
                changed.refuges[0].template =
                    PlanInput::Declared(custom("wsh(multi(2,@1,@0))", 800))
            }
            11 => entered(&mut changed.roles)[0].held_groups = PlanInput::Declared(vec![group(0)]),
            12 => entered(&mut changed.people)[0].name = "Alice".into(),
            13 => changed.context = PlanInput::Declared(PlanContext::Successor),
            14 => entered(&mut changed.policy).accept_tip = true,
            15 => entered(&mut changed.refuges[0].axis).delta_blocks = Some(60_000),
            16 => changed.refuges[0].own_wallet = PlanInput::Declared(vec![1]),
            17 => entered(&mut changed.seats)[0].id = PlanId(700),
            18 => entered(&mut changed.groups)[0].letter = PlanInput::Declared(Some('D')),
            _ => unreachable!(),
        }
        let next = analyze(&changed);
        assert_eq!(next.basis, changed);
        assert_ne!(next.basis, result.basis);
        assert_eq!(
            result.basis, original,
            "later edits cannot mutate earlier output"
        );
    }
    let mut text = request(custom("wsh(pk(@0))", 800), 1);
    let saved = analyze(&text);
    if let PlanTemplate::Custom(source) = entered(&mut text.refuges[0].template) {
        source.text = "wsh(and_v(v:pk(@0),older(144)))".into();
    }
    let same_id_new_text = analyze(&text);
    assert_ne!(saved.basis, same_id_new_text.basis);
    if let PlanTemplate::Custom(source) = entered(&mut text.refuges[0].template) {
        source.id = PlanId(801);
    }
    let new_id = analyze(&text);
    assert_ne!(new_id.basis, same_id_new_text.basis);
    assert_eq!(new_id.refuges, same_id_new_text.refuges);

    let mut rows = request(custom("wsh(and_v(v:pk(@0),older(144)))", 800), 1);
    rows.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810),
        text: "set-wait:1".into(),
    }));
    let before = analyze(&rows);
    assert_eq!(
        known(&before.refuges[0].normalized).rows,
        vec!["set-wait:1"]
    );
    rows.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810),
        text: "set-wait:2".into(),
    }));
    let after = analyze(&rows);
    assert_eq!(after.basis, rows);
    assert_ne!(after.basis, before.basis);
    assert_eq!(known(&after.refuges[0].normalized).rows, vec!["set-wait:2"]);
    assert_eq!(
        known(&before.refuges[0].normalized).rows,
        vec!["set-wait:1"]
    );

    let mut people = three_people();
    let before = analyze(&people);
    entered(&mut people.roles).swap(0, 1);
    let after = analyze(&people);
    assert_ne!(after.basis, before.basis);
    assert_eq!(known(&after.refuges[0].alone)[0].person, PlanId(301));
    assert_eq!(known(&before.refuges[0].alone)[0].person, PlanId(300));
}

#[test]
fn w14s2_plan_policy() {
    let control = request(PlanTemplate::Catalogue(PlanCatalogue::OwnerHeir), 2);
    let result = analyze(&control);
    assert_eq!(
        known(&result.layout),
        &PlanLayout {
            base: 0,
            room: PlanValue {
                value: 16,
                source: PlanValueSource::CreateDefault
            },
            total_slots: 17,
            horizon: PlanValue {
                value: 10,
                source: PlanValueSource::CreateDefault
            },
            min_lead_days: 30,
            lead_blocks: 4_320,
            lead_seconds: 2_592_000,
        }
    );
    let mut req = control.clone();
    entered(&mut req.policy).room = Some(0);
    assert_eq!(
        known(&analyze(&req).layout).room,
        PlanValue {
            value: 0,
            source: PlanValueSource::Explicit
        }
    );
    for (room, total) in [(0, 1), (255, 256)] {
        entered(&mut req.policy).room = Some(room);
        assert_eq!(known(&analyze(&req).layout).total_slots, total);
    }
    entered(&mut req.policy).room = Some(256);
    invalid(&analyze(&req).layout, PlanIssueCode::InvalidPolicy);
    for horizon in [11, 63] {
        let mut req = control.clone();
        entered(&mut req.policy).horizon = Some(horizon);
        assert_eq!(
            known(&analyze(&req).layout).horizon,
            PlanValue {
                value: horizon,
                source: PlanValueSource::Explicit
            }
        );
        req.refuges.push(refuge(1_001, custom("wsh(pk(@0))", 801)));
        assert_eq!(known(&analyze(&req).layout).total_slots, 18);
    }
    for horizon in [0, 10, 64, u32::MAX] {
        let mut req = control.clone();
        entered(&mut req.policy).horizon = Some(horizon);
        invalid(&analyze(&req).layout, PlanIssueCode::InvalidPolicy);
    }
    let mut req = request(custom("wsh(pk(@0))", 800), 1);
    entered(&mut req.policy).horizon = Some(11);
    invalid(&analyze(&req).layout, PlanIssueCode::InvalidPolicy);
    for days in [0, 30, u32::MAX] {
        let mut req = control.clone();
        entered(&mut req.policy).min_lead_days = days;
        let result = analyze(&req);
        assert_eq!(known(&result.layout).lead_blocks, i64::from(days) * 144);
        assert_eq!(known(&result.layout).lead_seconds, i64::from(days) * 86_400);
    }

    let mut rows = request(custom("wsh(and_v(v:pk(@0),older(144)))", 800), 1);
    rows.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810),
        text: "# resolved public rows\r\n\r\nscale:-1\r\nopen\r\n".into(),
    }));
    rows.refuges[0].own_wallet = PlanInput::Declared(vec![2, 1, 2]);
    let result = analyze(&rows);
    let normalized = known(&result.refuges[0].normalized);
    assert_eq!(normalized.slot_count, 3);
    assert_eq!(normalized.rows, vec!["scale:-1", "open"]);
    assert_eq!(normalized.own_wallet, vec![1, 2]);
    assert_eq!(normalized.slot_base, 0);
    rows.refuges.push(refuge(1_001, custom("wsh(pk(@0))", 801)));
    let result = analyze(&rows);
    assert_eq!(known(&result.refuges[1].normalized).slot_base, 3);
    assert_eq!(known(&result.layout).total_slots, 20);
    for text in [
        "# comment\n\nbogus\n",
        "# comment\n\nkeep keep\n",
        "# comment\n\nset-wait:0\n",
    ] {
        let mut req = rows.clone();
        req.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
            id: PlanId(810),
            text: text.into(),
        }));
        let result = analyze(&req);
        invalid(&result.refuges[0].normalized, PlanIssueCode::InvalidRows);
        if let PlanFact::Invalid(issues) = &result.refuges[0].normalized {
            assert!(
                issues
                    .iter()
                    .any(|i| i.source == Some(PlanId(810)) && i.line == Some(3))
            );
        }
    }
    for own in [vec![0], vec![3]] {
        let mut req = rows.clone();
        req.refuges[0].own_wallet = PlanInput::Declared(own);
        assert!(matches!(
            analyze(&req).refuges[0].normalized,
            PlanFact::Invalid(_)
        ));
    }
    let mut classic = rows.clone();
    classic.refuges[0].slots = PlanInput::Declared(PlanSlots::Classic);
    assert_eq!(
        known(&analyze(&classic).refuges[0].normalized).slot_count,
        17
    );

    let mut slots32 = request(custom("wsh(and_v(v:pk(@0),older(144)))", 800), 1);
    let slot_text = (1..=31)
        .map(|n| format!("set-wait:{n}\n"))
        .collect::<String>();
    slots32.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810),
        text: slot_text.clone(),
    }));
    assert_eq!(
        known(&analyze(&slots32).refuges[0].normalized).slot_count,
        32
    );
    let mut slots33 = slots32.clone();
    slots33.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810),
        text: format!("{slot_text}set-wait:32\n"),
    }));
    invalid(
        &analyze(&slots33).refuges[0].normalized,
        PlanIssueCode::InvalidRows,
    );

    // Text IDs compare exact content, including when two refuges reuse rows.
    let mut sources = request(custom("wsh(and_v(v:pk(@0),older(144)))", 800), 1);
    sources.refuges[0].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810),
        text: "set-wait:1".into(),
    }));
    let mut second = sources.refuges[0].clone();
    second.id = PlanId(1_001);
    sources.refuges.push(second);
    assert_eq!(analyze(&sources).counts.paths, PlanFact::KnownUnderPlan(2));
    sources.refuges[1].slots = PlanInput::Declared(PlanSlots::Rows(PlanText {
        id: PlanId(810),
        text: "set-wait:2".into(),
    }));
    invalid(
        &analyze(&sources).refuges[1].normalized,
        PlanIssueCode::InvalidRows,
    );

    for (height, time) in [
        (Some(1), None),
        (Some(499_999_999), None),
        (None, Some(500_000_000)),
        (None, Some(2_147_483_647)),
    ] {
        let mut req = request(custom("wsh(pk(@0))", 800), 1);
        req.refuges[0].axis = PlanInput::Declared(PlanAxis {
            delta_blocks: height.map(|_| 52_560),
            delta_seconds: time.map(|_| 31_536_000),
            anchor_height: height,
            anchor_time: time,
            epochs: true,
        });
        let result = analyze(&req);
        assert_eq!(known(&result.refuges[0].normalized).anchor_height, height);
        assert_eq!(known(&result.refuges[0].normalized).anchor_time, time);
    }
    for (height, time) in [
        (Some(0), None),
        (Some(500_000_000), None),
        (None, Some(499_999_999)),
        (None, Some(2_147_483_648)),
    ] {
        let mut req = request(custom("wsh(pk(@0))", 800), 1);
        req.refuges[0].axis = PlanInput::Declared(PlanAxis {
            delta_blocks: height.map(|_| 52_560),
            delta_seconds: time.map(|_| 31_536_000),
            anchor_height: height,
            anchor_time: time,
            epochs: true,
        });
        invalid(
            &analyze(&req).refuges[0].normalized,
            PlanIssueCode::InvalidAxis,
        );
    }

    // Both axes have positive controls before presence/zero/unused mutations.
    let mut axis_control = request(custom("wsh(pk(@0))", 800), 1);
    axis_control.refuges[0].axis = PlanInput::Declared(PlanAxis {
        delta_blocks: Some(52_560),
        delta_seconds: Some(31_536_000),
        anchor_height: Some(1_260_000),
        anchor_time: Some(1_800_000_100),
        epochs: true,
    });
    known(&analyze(&axis_control).refuges[0].normalized);
    for case in 0..7 {
        let mut req = axis_control.clone();
        let axis = entered(&mut req.refuges[0].axis);
        match case {
            0 => axis.delta_blocks = Some(0),
            1 => axis.delta_seconds = Some(0),
            2 => axis.anchor_height = None,
            3 => axis.anchor_time = None,
            4 => axis.delta_blocks = None,
            5 => axis.delta_seconds = None,
            6 => axis.epochs = false,
            _ => unreachable!(),
        }
        invalid(
            &analyze(&req).refuges[0].normalized,
            PlanIssueCode::InvalidAxis,
        );
    }
    let mut redundant = control.clone();
    entered(&mut redundant.refuges[0].axis).anchor_height = Some(1_260_000);
    invalid(
        &analyze(&redundant).refuges[0].normalized,
        PlanIssueCode::InvalidAxis,
    );

    let mut seconds_catalogue = control.clone();
    entered(&mut seconds_catalogue.refuges[0].axis).delta_seconds = Some(31_536_000);
    entered(&mut seconds_catalogue.refuges[0].axis).anchor_time = Some(1_800_000_100);
    entered(&mut seconds_catalogue.refuges[0].axis).epochs = true;
    let result = analyze(&seconds_catalogue);
    assert_eq!(
        known(&result.refuges[0].normalized).delta_blocks,
        PlanValue {
            value: Some(52_560),
            source: PlanValueSource::CatalogueDefault,
        }
    );
    let mut seconds_custom = seconds_catalogue;
    seconds_custom.refuges[0].template =
        PlanInput::Declared(custom(&known(&result.refuges[0].normalized).template, 800));
    invalid(
        &analyze(&seconds_custom).refuges[0].normalized,
        PlanIssueCode::InvalidAxis,
    );
    for name in [
        "é".to_string(),
        "界".repeat(40),
        "Family".to_string(),
        "family".to_string(),
    ] {
        let mut req = control.clone();
        req.refuges[0].name = PlanInput::Declared(Some(name.clone()));
        req.refuges[0].fixed = PlanInput::Declared(true);
        let result = analyze(&req);
        assert_eq!(known(&result.refuges[0].normalized).name, Some(name));
        assert!(known(&result.refuges[0].normalized).fixed);
        assert_eq!(result.refuges[0].paths, analyze(&control).refuges[0].paths);
    }
    for name in [
        "".to_string(),
        "界".repeat(41),
        "bad\nname".to_string(),
        " bad".to_string(),
        "bad ".to_string(),
    ] {
        let mut req = control.clone();
        req.refuges[0].name = PlanInput::Declared(Some(name));
        assert!(matches!(
            analyze(&req).refuges[0].normalized,
            PlanFact::Invalid(_)
        ));
    }
}

// Published, synthetic signet public keys already used by the API parity suite.
const PLAN_KEY_B: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const PLAN_KEY_P: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";

fn actual_request() -> api::CreateRequest {
    let mut req = api::CreateRequest::default();
    req.template_preset = Some("owner-heir".into());
    req.preset = Some("none".into());
    req.height = Some(Q.height);
    req.time = Some(Q.median_time);
    req.keys.keys = vec![PLAN_KEY_B.into(), PLAN_KEY_P.into()];
    req.seat_map = Some("B,P".into());
    req.role = vec!["alice=creator:B".into(), "bob=heir:P".into()];
    req.no_other_cards_on_these_paths = true;
    req
}

fn actual_needs_request(same_letter: bool) -> api::CreateRequest {
    let mut req = actual_request();
    req.template_preset = None;
    req.template = Some("wsh(multi(2,@0,@1))".into());
    req.accept_typed_letter = vec!["@0".into(), "@1".into()];
    if same_letter {
        // Match the preserved typed_qualified fixture: the zero qualifier is
        // explicitly unknown, not proof of two verified independent secrets.
        req.keys.keys[0] = PLAN_KEY_B.replace("9a6a2580", "00000000");
        req.seat_map = Some("B,B".into());
        req.same_seed = true;
        req.role = vec![
            "alice=creator:B#00000000,B#5d388376".into(),
            "bob=cosigner:B#5d388376".into(),
        ];
    } else {
        req.seat_map = Some("D,B".into());
        req.role = vec!["alice=creator:D,B".into(), "bob=cosigner:B".into()];
    }
    req
}

fn actual_hot_request() -> api::CreateRequest {
    let mut req = actual_request();
    req.seat_map = None;
    req.keys.keys = vec![PLAN_KEY_P.into()];
    req.hot = Some("@0".into());
    req.hot_child = Some("B:24".into());
    req.first_hot_child = vec!["B".into()];
    // Published synthetic signet inputs, identical to the preserved hot fixture.
    req.seeds.seeds = ["bacon", "zebra"]
        .iter()
        .map(|word| vec![*word; 24].join(" "))
        .collect();
    req
}

#[test]
fn w14s2_plan_actual_parity() {
    use mr_codec::api::typed::{CreatorVerdict, Who};
    let mut req = request(PlanTemplate::Catalogue(PlanCatalogue::OwnerHeir), 2);
    entered(&mut req.groups)[0].letter = PlanInput::Declared(Some('B'));
    entered(&mut req.groups)[1].letter = PlanInput::Declared(Some('P'));
    entered(&mut req.roles)[0].held_groups = PlanInput::Declared(vec![group(0)]);
    add_person(&mut req, 301, "bob", PlanRoleKind::Heir, vec![group(1)]);
    let draft = analyze(&req);
    assert_eq!(
        path_sets(&draft.refuges[0]),
        vec![(vec![seat(0)], 1), (vec![seat(1)], 1)]
    );
    assert_eq!(
        draft.refuges[0].creator,
        PlanFact::KnownUnderPlan(PlanCreator::Holds)
    );
    let (raw, raw_said, typed, typed_said, refusal) = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            let mut raw_io = api::ScriptedIo::new("");
            let raw = api::create(actual_request(), Network::Signet, &mut raw_io);
            let mut typed_io = api::ScriptedIo::new("");
            let typed = api::create_typed(actual_request(), Network::Signet, &mut typed_io);
            let mut no_keys = actual_request();
            no_keys.keys.keys.clear();
            let refusal =
                api::create_typed(no_keys, Network::Signet, &mut api::ScriptedIo::new(""));
            (
                raw,
                raw_io.stderr().to_owned(),
                typed,
                typed_io.stderr().to_owned(),
                refusal,
            )
        })
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(
        raw.code(),
        0,
        "actual positive control: {}",
        raw.stderr().as_str()
    );
    assert_eq!(
        typed.outcome.code(),
        0,
        "actual typed positive control: {}",
        typed.outcome.stderr().as_str()
    );
    assert_eq!(raw.stdout(), typed.outcome.stdout());
    assert_eq!(
        format!("{raw_said}{}", raw.stderr().as_str()),
        format!("{typed_said}{}", typed.outcome.stderr().as_str())
    );
    assert_eq!(typed.kits.len(), 2);
    assert!(matches!(&typed.outcome.result, Ok((0, Some(_)))));
    for kit in &typed.kits {
        assert_eq!(kit.refuges.len(), 1);
        let actual = &kit.refuges[0];
        assert_eq!(actual.epoch, 0);
        assert_eq!(actual.creator, CreatorVerdict::Holds);
        assert_eq!(actual.shape, 0);
        assert_eq!(actual.name, None);
        assert!(!actual.fixed);
        assert!(!actual.revocable_gift);
        assert_eq!(
            draft.refuges[0].revocable_gift,
            PlanFact::KnownUnderPlan(false)
        );
        assert!(actual.needs.is_empty());
        assert!(known(&draft.refuges[0].needs).is_empty());
        assert_eq!(actual.seats.len(), 2);
        let planned_seats = known(&draft.refuges[0].seats);
        assert_eq!(planned_seats.len(), 2);
        for (i, (name, role, letter)) in [
            ("alice", api::typed::RoleKind::Creator, 'B'),
            ("bob", api::typed::RoleKind::Heir, 'P'),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(actual.seats[i].seat, i as u8);
            assert_eq!(actual.seats[i].holder, Some((name.into(), role)));
            assert_eq!(actual.seats[i].seed, api::typed::SeedForm::Own(letter));
            assert_eq!(actual.seats[i].paths, vec![i + 1]);
            assert_eq!(
                planned_seats[i],
                PlanSeatView {
                    seat: seat(i as u8),
                    stored: i as u8,
                    group: group(i as u8),
                    holders: vec![PlanHolder {
                        person: PlanId(300 + i as u64),
                        role: i
                    }],
                    paths: vec![i + 1],
                }
            );
            let cells = if i == 0 {
                vec![api::typed::AloneCell::Alone, api::typed::AloneCell::Never]
            } else {
                vec![api::typed::AloneCell::Never, api::typed::AloneCell::Alone]
            };
            assert_eq!(
                actual.alone[i],
                api::typed::AloneRow {
                    person: name.into(),
                    cells
                }
            );
            let planned = known(&draft.refuges[0].alone);
            assert_eq!(planned[i].person, PlanId(300 + i as u64));
            assert!(!planned[i].signs_nothing);
            assert_eq!(
                planned[i].cells,
                if i == 0 {
                    vec![
                        PlanFact::KnownUnderPlan(PlanAloneCell::Alone),
                        PlanFact::KnownUnderPlan(PlanAloneCell::Never),
                    ]
                } else {
                    vec![
                        PlanFact::KnownUnderPlan(PlanAloneCell::Never),
                        PlanFact::KnownUnderPlan(PlanAloneCell::Alone),
                    ]
                }
            );
        }
        assert_eq!(actual.paths.len(), 2);
        for (i, (actual, planned)) in actual
            .paths
            .iter()
            .zip(known(&draft.refuges[0].paths))
            .enumerate()
        {
            assert_eq!(actual.number, i + 1);
            assert_eq!(actual.quorum, 1);
            assert_eq!(actual.who, Who::Alone);
            assert_eq!(
                actual.seats.iter().map(|s| s.0).collect::<Vec<_>>(),
                vec![i as u8]
            );
            assert_eq!(planned.quorum, actual.quorum);
            assert_eq!(planned.who, actual.who);
            assert_eq!(planned.opens, actual.opens);
        }
        assert_eq!(actual, &typed.kits[0].refuges[0], "all kit copies agree");
    }
    assert_ne!(refusal.outcome.code(), 0);
    assert!(refusal.kits.is_empty());
    assert!(refusal.outcome.result.is_err());

    for same_letter in [false, true] {
        let mut plan = request(custom("wsh(multi(2,@0,@1))", 800), 2);
        entered(&mut plan.groups)[0].letter =
            PlanInput::Declared(Some(if same_letter { 'B' } else { 'D' }));
        entered(&mut plan.groups)[1].letter = PlanInput::Declared(Some('B'));
        add_person(
            &mut plan,
            301,
            "bob",
            PlanRoleKind::Cosigner,
            vec![group(1)],
        );
        let draft = analyze(&plan);
        assert_eq!(
            path_sets(&draft.refuges[0]),
            vec![(vec![seat(0), seat(1)], 2)]
        );
        let expected = PlanNeeds {
            path: 1,
            quorum: 2,
            person: PlanId(300),
            held_groups: vec![group(0), group(1)],
            from_roots: vec![],
        };
        assert_eq!(known(&draft.refuges[0].needs), &vec![expected]);
        let typed = std::thread::Builder::new()
            .stack_size(mr_codec::par::STACK_BYTES)
            .spawn(move || {
                api::create_typed(
                    actual_needs_request(same_letter),
                    Network::Signet,
                    &mut api::ScriptedIo::new(""),
                )
            })
            .unwrap()
            .join()
            .unwrap();
        assert_eq!(
            typed.outcome.code(),
            0,
            "admitted needs fixture: {}",
            typed.outcome.stderr().as_str()
        );
        assert_eq!(typed.kits.len(), 2);
        for kit in &typed.kits {
            let actual = &kit.refuges[0];
            assert_eq!(actual.needs.len(), 1);
            let needs = &actual.needs[0];
            assert_eq!(needs.path, 1);
            assert_eq!(needs.keys, 2);
            assert_eq!(needs.person, "alice");
            assert_eq!(
                needs.held,
                if same_letter {
                    vec!['B']
                } else {
                    vec!['B', 'D']
                }
            );
            assert!(needs.from_roots.is_empty());
            assert_eq!(
                actual, &typed.kits[0].refuges[0],
                "every kit repeats identical facts"
            );
        }
    }

    let mut hot_plan = request(PlanTemplate::Catalogue(PlanCatalogue::OwnerHeir), 2);
    entered(&mut hot_plan.groups)[0].letter = PlanInput::Declared(Some('M'));
    entered(&mut hot_plan.groups)[0].origin = PlanInput::Declared(PlanSeedOrigin::HotChild {
        parent: PlanId(999),
        origin: PlanOrigin::Current,
        words: 24,
        index: PlanIndex::Declared(0),
    });
    entered(&mut hot_plan.groups)[1].letter = PlanInput::Declared(Some('P'));
    entered(&mut hot_plan.groups).push(PlanGroup {
        id: PlanId(999),
        letter: PlanInput::Declared(Some('B')),
        origin: PlanInput::Declared(PlanSeedOrigin::Independent),
    });
    entered(&mut hot_plan.roles)[0].held_groups = PlanInput::Declared(vec![PlanId(999)]);
    add_person(
        &mut hot_plan,
        301,
        "bob",
        PlanRoleKind::Heir,
        vec![group(1)],
    );
    let draft = analyze(&hot_plan);
    assert_eq!(
        path_sets(&draft.refuges[0]),
        vec![(vec![seat(0)], 1), (vec![seat(1)], 1)]
    );
    assert!(known(&draft.refuges[0].needs).is_empty());
    assert_eq!(known(&draft.refuges[0].seats)[0].group, group(0));
    assert_eq!(
        known(&draft.refuges[0].seats)[0].holders,
        vec![PlanHolder {
            person: PlanId(300),
            role: 0
        }]
    );
    assert_eq!(
        known(&draft.refuges[0].alone)[0].cells,
        vec![
            PlanFact::KnownUnderPlan(PlanAloneCell::Alone),
            PlanFact::KnownUnderPlan(PlanAloneCell::Never),
        ]
    );
    let typed = std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(|| {
            api::create_typed(
                actual_hot_request(),
                Network::Signet,
                &mut api::ScriptedIo::new("Alice's phone\n"),
            )
        })
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(
        typed.outcome.code(),
        0,
        "admitted hot fixture: {}",
        typed.outcome.stderr().as_str()
    );
    let minted = typed
        .outcome
        .result
        .as_ref()
        .unwrap()
        .1
        .as_ref()
        .expect("minted value");
    let card = mr_codec::chunked::decode_strings(&minted.strings, Network::Signet).unwrap();
    assert_eq!(
        card.seat_letters,
        vec![12, 15],
        "synthetic fixture chooses M and P"
    );
    assert_eq!(typed.kits.len(), 2);
    for kit in &typed.kits {
        let actual = &kit.refuges[0];
        assert_eq!(
            actual.paths.iter().map(|p| p.quorum).collect::<Vec<_>>(),
            vec![1, 1]
        );
        assert!(actual.needs.is_empty());
        assert_eq!(
            actual.seats[0].holder,
            Some(("alice".into(), api::typed::RoleKind::Creator))
        );
        assert_eq!(
            actual.seats[0].seed,
            api::typed::SeedForm::Hot {
                parent: 'B',
                len: 24,
                index: 0
            }
        );
        assert_eq!(
            actual.alone[0].cells,
            vec![api::typed::AloneCell::Alone, api::typed::AloneCell::Never]
        );
        assert_eq!(actual.creator, CreatorVerdict::Holds);
        assert_eq!(actual, &typed.kits[0].refuges[0]);
    }
}

#[test]
fn inspect_hot_refusal_boundaries() {
    let complete = root_hot_request();
    let cases: [(&str, usize, Vec<(Vec<u8>, usize)>); 4] = [
        ("wsh(multi(2,@0,@1,@2))", 3, vec![(vec![0,1,2],2)]),
        ("wsh(or_i(pk(@0),multi(2,@1,@2)))", 3, vec![(vec![0],1),(vec![1,2],2)]),
        ("wsh(and_v(v:pk(@0),or_i(pk(@1),pk(@2))))", 3, vec![(vec![0,1],2),(vec![0,2],2)]),
        ("wsh(thresh(2,pk(@0),a:or_d(pk(@2),pk(@1)),s:pk(@3)))", 4, vec![(vec![0,2,1,3],2)]),
    ];
    for (case_index, (text, count, expected)) in cases.into_iter().enumerate() {
        for pending_letter in [false, true] {
            let mut req = complete.clone();
            req.refuges[0].template = PlanInput::Declared(custom(text,800));
            if count == 4 {
                entered(&mut req.seats).push(PlanSeat {id:seat(3),typed:3,group:PlanInput::Declared(group(3))});
                entered(&mut req.groups).push(PlanGroup {id:group(3),letter:PlanInput::Declared(Some('F')),origin:PlanInput::Declared(PlanSeedOrigin::Independent)});
            }
            if pending_letter {
                entered(&mut req.groups)[2].letter=PlanInput::Declared(None);
            } else if let PlanSeedOrigin::HotChild {index,..}=entered(&mut entered(&mut req.groups)[2].origin) {
                *index=PlanIndex::Declared(0);
            }
            let result=analyze(&req);
            let refuge=&result.refuges[0];
            let order:Vec<u8>=if count==4 {vec![0,2,1,3]} else {vec![0,1,2]};
            let wanted:Vec<PlanMapping>=order.iter().enumerate().map(|(stored,&typed)| PlanMapping {id:seat(typed),typed,stored:stored as u8}).collect();
            assert_eq!(known(&result.mappings),&wanted);
            assert_eq!(known(&refuge.normalized).local_to_stored,(0..count as u8).collect::<Vec<_>>());
            let wanted_paths:Vec<_>=expected.iter().map(|(s,q)|(s.iter().copied().map(seat).collect(),*q)).collect();
            assert_eq!(path_sets(refuge),wanted_paths);
            assert_eq!(result.counts.refuges,PlanFact::KnownUnderPlan(1));
            assert_eq!(result.counts.people,PlanFact::KnownUnderPlan(3));
            assert_eq!(result.counts.groups,PlanFact::KnownUnderPlan(count+1));
            assert_eq!(result.counts.paths,PlanFact::KnownUnderPlan(expected.len()));
            invalid(&refuge.seats,PlanIssueCode::InvalidHot);
            invalid(&refuge.alone,PlanIssueCode::InvalidHot);
            invalid(&refuge.needs,PlanIssueCode::InvalidHot);
            invalid(&refuge.creator,PlanIssueCode::InvalidHot);
            invalid(&refuge.revocable_gift,PlanIssueCode::InvalidHot);
            if let PlanFact::Invalid(issues)=&refuge.creator {
                assert!(issues.iter().any(|issue|issue.code==PlanIssueCode::InvalidHot && issue.field=="groups.origin" && issue.input_index==Some(2) && issue.refuge==Some(PlanId(1000))));
            }
            println!("PASS case{} pending_letter={pending_letter}: mappings={:?}, paths={:?}, counts={:?}, creator={:?}",case_index+1,result.mappings,refuge.paths,result.counts,refuge.creator);
        }
    }
}
