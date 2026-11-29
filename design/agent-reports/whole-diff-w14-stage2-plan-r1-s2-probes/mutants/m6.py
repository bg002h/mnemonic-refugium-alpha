M = {}
def add(name, file, old, new, scope='pub', **kw):
    M[name] = dict(file=file, old=old, new=new, scope=scope, **kw)
N='plan_analysis/normalize.rs'
add('c-people-count-roles', N, '        people.len()\n    });', '        match &req.roles { PlanInput::Declared(r) => r.len(), _ => people.len() }\n    });')
add('c-groups-by-letter', N, '        groups.len()\n    });', '        groups.iter().map(|g| format!("{:?}", g.letter)).collect::<BTreeSet<_>>().len()\n    });')
add('b-basis-normalized-room', N, 'basis: req.clone(),', 'basis: { let mut b = req.clone(); if let PlanInput::Declared(p) = &mut b.policy { p.room = p.room.or(Some(16)); } b },')
add('b-network-signet', N, '            network,\n            context,\n', '            network: Network::Signet,\n            context,\n')
add('c-mapping-sort-typed', N, 'result.sort_by_key(|m| m.stored);', 'result.sort_by_key(|m| m.typed);')
add('c-refuges-count-valid-only', N, 'refuges: refuge_issues.fact(Some(req.refuges.len()), At::field("refuges")),', 'refuges: refuge_issues.fact(Some(req.refuges.len().min(8)), At::field("refuges")),')
add('c-paths-count-first-only', 'plan_analysis/paths.rs', '                                count += paths.len();', '                                count += paths.len().min(1);')
add('c-paths-unavailable-ignored', 'plan_analysis/paths.rs', '        aggregate.add_fact(&refuge.paths);', '')
