    req.refuges[0].template = PlanInput::Declared(custom(
        "wsh(or_i(and_v(v:multi(2,@0,@1,@2),older(144)),and_v(v:multi(2,@3,@4,@5),older(288))))",
        800,
    ));
    req.seats = PlanInput::Declared(
        (0..6)
            .map(|i| PlanSeat {
                id: seat(i),
                typed: i,
                group: PlanInput::Declared(group(i % 3)),
            })
            .collect(),
    );
    entered(&mut req.roles).swap(0, 1);
    let result = analyze(&req);
    assert_eq!(
        known(&result.refuges[0].normalized).local_to_stored,
        vec![0, 1, 2, 3, 4, 5]
    );
    assert_eq!(
        path_sets(&result.refuges[0]),
        vec![
            (vec![seat(0), seat(1), seat(2)], 2),
            (vec![seat(3), seat(4), seat(5)], 2),
        ]
    );
    assert_eq!(
        known(&result.refuges[0].needs),
        &vec![
            PlanNeeds {
                path: 1,
                quorum: 2,
                person: PlanId(301),
                held_groups: vec![group(0), group(1)],
                from_roots: vec![],
            },
            PlanNeeds {
                path: 1,
                quorum: 2,
                person: PlanId(300),
                held_groups: vec![group(1), group(2)],
                from_roots: vec![],
            },
            PlanNeeds {
                path: 2,
                quorum: 2,
                person: PlanId(301),
                held_groups: vec![group(0), group(1)],
                from_roots: vec![],
            },
            PlanNeeds {
                path: 2,
                quorum: 2,
                person: PlanId(300),
                held_groups: vec![group(1), group(2)],
                from_roots: vec![],
            },
        ]
    );

