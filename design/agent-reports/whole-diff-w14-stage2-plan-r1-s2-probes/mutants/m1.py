M = {}
def add(name, file, old, new, scope='pub', **kw):
    M[name] = dict(file=file, old=old, new=new, scope=scope, **kw)

# --- spending.rs ---
add('creator-holds-closed', 'spending.rs', 'if !seats.is_disjoint(direct) {', 'if !seats.is_disjoint(closed) {')
add('regrow-any-seat', 'spending.rs', '.position(|p| !p.is_empty() && p.is_subset(closed))', '.position(|p| !p.is_empty() && !p.is_disjoint(closed))')
add('regrow-allow-empty', 'spending.rs', '.position(|p| !p.is_empty() && p.is_subset(closed))', '.position(|p| p.is_subset(closed))')
add('hot-parent-grant-off', 'spending.rs', '''            if hot == Some(i) {
                hot_held
            } else {''', '''            if hot == Some(i) {
                ordinary(i)
            } else {''')
add('closed-all-people', 'spending.rs', '''    let mut closed = direct.clone();
    if creator {''', '''    let mut closed = direct.clone();
    if creator || true {''')
add('witness-desc', 'spending.rs', '''    for i in witness.clone() {
        let mut fewer = witness.clone();''', '''    for i in witness.clone().into_iter().rev() {
        let mut fewer = witness.clone();''')
add('witness-nodelete', 'spending.rs', '''        if satisfies(&fewer)? {
            witness = fewer;
        }''', '''        if satisfies(&fewer)? && false {
            witness = fewer;
        }''')
add('collab-size-desc', 'spending.rs', 'for size in 1..=others.len() {', 'for size in (1..=others.len()).rev() {')
add('gift-nolock', 'spending.rs', 'lockless |= opens_now && keys.is_subset(creator);', 'lockless |= keys.is_subset(creator);')
add('gift-subset', 'spending.rs', 'gifted |= !keys.is_disjoint(gift);', 'gifted |= keys.is_subset(gift);')
add('gift-any-creator', 'spending.rs', 'lockless |= opens_now && keys.is_subset(creator);', 'lockless |= opens_now && !keys.is_disjoint(creator);')
add('opens-reached-ge', 'spending.rs', 'most(LockKind::Height).filter(|h| *h > tip.height)', 'most(LockKind::Height).filter(|h| *h >= tip.height)')
add('opens-time-ge', 'spending.rs', 'most(LockKind::Time).filter(|s| *s > tip.time)', 'most(LockKind::Time).filter(|s| *s >= tip.time)')
add('opens-wait-min', 'spending.rs', '''        .max();
    if let Some(w) = wait {''', '''        .min();
    if let Some(w) = wait {''')
add('opens-wait-seconds-1', 'spending.rs', 'LockKind::Seconds => Some(i128::from(l.value) * 512),', 'LockKind::Seconds => Some(i128::from(l.value)),')
add('project-letters-skip-root', 'spending.rs', '''            Some(root) => {
                roots.entry(root).or_default().insert(letter?);
            }''', '''            Some(root) => {
                roots.entry(root).or_default().insert(letter?);
                letters.extend(letter);
            }''')
add('project-groups-dup', 'spending.rs', '''                if !groups.contains(&group) {
                    groups.push(group);
                }''', '''                groups.push(group);''')
add('project-groups-sorted', 'spending.rs', '''        held_groups: groups,
        held_letters''', '''        held_groups: { let mut g = groups; g.sort(); g },
        held_letters''')
# --- holders.rs ---
add('alone-no-disjoint-never', 'plan_analysis/holders.rs', '''                } else if person.closed.is_disjoint(&keys[j])
                    || !signs''', '''                } else if !signs''')
add('signs-nothing-empty', 'plan_analysis/holders.rs', 'let signs_nothing = person.closed.is_disjoint(&seats);', 'let signs_nothing = person.closed.is_empty();')
add('signs-nothing-cells', 'plan_analysis/holders.rs', 'if !signs_nothing {\n            for (j, signs) in signs.iter().enumerate() {', 'if true {\n            for (j, signs) in signs.iter().enumerate() {')
add('needs-quorum1', 'plan_analysis/holders.rs', 'if paths[j].quorum < 2 {', 'if paths[j].quorum < 1 {')
add('needs-creator-roots-all', 'plan_analysis/holders.rs', 'project(graph, &witness, person_index == graph.creator)?;', 'project(graph, &witness, true)?;')
add('project-root-nofilter', 'plan_analysis/holders.rs', 'let root = graph.root_seats.get(&seat).copied().filter(|_| creator);', 'let root = graph.root_seats.get(&seat).copied();')
add('seat-holders-first-only', 'plan_analysis/holders.rs', '.filter(|(_, held)| held.contains(&stored))', '.filter(|(r, held)| held.contains(&stored) && !roles[..*r].iter().any(|p| p.person == roles[*r].person))')
add('seatview-paths-0based', 'plan_analysis/holders.rs', '.map(|(j, _)| j + 1)\n                .collect(),\n        });', '.map(|(j, _)| j)\n                .collect(),\n        });')
add('creator-gift-closed', 'plan_analysis/holders.rs', '&creator.closed,\n        &graph.gift,', '&creator.direct,\n        &graph.gift,')
add('creator-regrow-path-number', 'plan_analysis/holders.rs', 'PlanCreator::Regrow { path: j + 1, roots }', 'PlanCreator::Regrow { path: j, roots }')
add('needs-path-number', 'plan_analysis/holders.rs', '''            needs.push(PlanNeeds {
                path: j + 1,''', '''            needs.push(PlanNeeds {
                path: j,''')
add('revocable-opens-nonempty', 'plan_analysis/holders.rs', 'paths.iter().map(|p| p.opens.is_empty())', 'paths.iter().map(|p| true)')
# --- graph.rs ---
add('graph-hot-parent-only', 'plan_analysis/graph.rs', 'held.contains(&child) || held.contains(&parent)', 'held.contains(&parent)')
add('graph-hot-child-only', 'plan_analysis/graph.rs', 'held.contains(&child) || held.contains(&parent)', 'held.contains(&child)')
add('graph-direct-first-role', 'plan_analysis/graph.rs', '''            let direct = indices
                .iter()
                .flat_map(|&i| role_seats[i].iter().copied())
                .collect();''', '''            let direct = indices
                .iter()
                .take(1)
                .flat_map(|&i| role_seats[i].iter().copied())
                .collect();''')
add('graph-gift-all-roles', 'plan_analysis/graph.rs', '.filter(|(_, r)| r.kind == PlanRoleKind::Gift)\n        .flat_map', '.filter(|(_, r)| r.kind != PlanRoleKind::Creator)\n        .flat_map')
add('graph-people-order-sorted', 'plan_analysis/graph.rs', '''    let people = people_order
        .into_iter()''', '''    let mut people_order = people_order; people_order.sort();
    let creator = people_order.iter().position(|id| *id == creator_id).unwrap();
    let people = people_order
        .into_iter()''')
add('graph-cold-nocreator', 'plan_analysis/graph.rs', '''    let cold: BTreeSet<u8> = root_seats.keys().copied().collect();''', '''    let cold: BTreeSet<u8> = BTreeSet::new();''')
