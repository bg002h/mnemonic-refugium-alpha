M = {}
SRC='/scratch/code/shibboleth/mr-w14s2-r1s2-scratch/base/crates/mr-codec/src/'
def add(name, file, old, new, scope='pub', **kw):
    M[name] = dict(file=file, old=old, new=new, scope=scope, **kw)
def span(file, start, end):
    t=open(SRC+file).read(); i=t.index(start); j=t.index(end,i)+len(end); return t[i:j]
N='plan_analysis/normalize.rs'; P='plan_analysis/paths.rs'; G='plan_analysis/graph.rs'; H='plan_analysis/holders.rs'; I='plan_analysis/issues.rs'
# catalogue mapping swaps
pairs=[('OwnerHeir','OwnerHeirTr',0,1),('TwoOfThreeHeir','TwoOfThreeHeirTr',2,3),('ThreeOfFiveTwoHeirs','ThreeOfFiveTwoHeirsTr',4,5),('Gift','GiftTr',6,7),('GiftSolo','GiftSoloTr',8,9)]
for a,b,i,j in pairs:
    add('cat-swap-'+a+'-'+b, N, f'{a} => {i},\n                {b} => {j},', f'{a} => {j},\n                {b} => {i},')
add('cat-swap-OwnerHeir-Gift', N, '''                OwnerHeir => 0,
                OwnerHeirTr => 1,
                TwoOfThreeHeir => 2,
                TwoOfThreeHeirTr => 3,
                ThreeOfFiveTwoHeirs => 4,
                ThreeOfFiveTwoHeirsTr => 5,
                Gift => 6,
                GiftTr => 7,''', '''                OwnerHeir => 6,
                OwnerHeirTr => 7,
                TwoOfThreeHeir => 2,
                TwoOfThreeHeirTr => 3,
                ThreeOfFiveTwoHeirs => 4,
                ThreeOfFiveTwoHeirsTr => 5,
                Gift => 0,
                GiftTr => 1,''')
# issues
add('i-no-sort', I, '''        self.issues
            .sort_by_key(|issue| (field_order(&issue.field), issue.input_index));''', '')
add('i-sort-index-first', I, '(field_order(&issue.field), issue.input_index)', '(issue.input_index, field_order(&issue.field))')
add('i-field-order-rev', I, '"id", "context", "tip", "policy", "refuges", "seats", "groups", "people", "roles",', '"roles", "people", "groups", "seats", "refuges", "policy", "tip", "context", "id",')
add('i-no-dedup', I, '''        if !self.issues.contains(&issue) {
            self.issues.push(issue);
        }''', '''        self.issues.push(issue);''')
add('i-rank-missing-low', I, '''        self.push(
            2,
            at,
            PlanIssueCode::Missing,''', '''        self.push(
            0,
            at,
            PlanIssueCode::Missing,''')
add('i-rank-unavail-high', I, '        self.push(1, at, code, detail);', '        self.push(2, at, code, detail);')
add('i-rank-unavail-over-invalid', I, '        self.push(1, at, code, detail);', '        self.push(3, at, code, detail);')
add('i-add-fact-drop', I, '''    pub fn add_fact<T>(&mut self, fact: &PlanFact<T>) {
        self.add(&Self::from_fact(fact));''', '''    pub fn add_fact<T>(&mut self, fact: &PlanFact<T>) {
        if matches!(fact, PlanFact::Unavailable(_)) { return; }
        self.add(&Self::from_fact(fact));''')
# graph
add('g-dup-root-child-index', G, '|| !children.insert((*root, 24, *n))', '|| { children.insert((*root, 24, *n)); false }')
add('g-dup-hot-index', G, '|| !children.insert((*parent, *words, *n))', '|| { children.insert((*parent, *words, *n)); false }')
add('g-root-masks-overlap-ok', G, 'if root_masks.insert(l, *root).is_some_and(|old| old != *root) {', 'if { root_masks.insert(l, *root); false } {')
add('g-indep-vs-mask-ok', G, '&& letter(group).is_some_and(|l| root_masks.contains_key(&l))', '&& false')
add('g-gift-hot-ok', G, '''                        Some(PlanSeedOrigin::HotChild { .. })
                            if role.kind == PlanRoleKind::Gift =>''', '''                        Some(PlanSeedOrigin::HotChild { .. })
                            if false =>''')
add('g-cosigner-rootchild-ok', G, '''                        Some(PlanSeedOrigin::RootChild { .. })
                            if role.kind == PlanRoleKind::Cosigner =>''', '''                        Some(PlanSeedOrigin::RootChild { .. })
                            if false =>''')
add('g-direct-root-ok', G, span(G,'Some(PlanSeedOrigin::Root { .. }) => problems.invalid(\n                            at,\n                            PlanIssueCode::InvalidRoot,\n                            "roots belong','),'), 'Some(PlanSeedOrigin::Root { .. }) => {}')
add('g-hot-multi-ok', G, 'if hot_groups.len() > 1 {', 'if false {')
add('g-rootchild-letter-A-ok', G, "('B'..='P').contains(&l)", "('A'..='P').contains(&l)")
add('g-root-window-upper', G, '!(base..base + crate::bip85::GROWN_WINDOW).contains(n)', '!(base..base + crate::bip85::GROWN_WINDOW - 1).contains(n)')
add('g-root-window-lower', G, '!(base..base + crate::bip85::GROWN_WINDOW).contains(n)', '!(base + 1..base + crate::bip85::GROWN_WINDOW).contains(n)')
add('g-hot-index-16-ok', G, '*n >= crate::bip85::HOT_RESERVED', '*n > crate::bip85::HOT_RESERVED')
add('g-hot-words-12-bad', G, '!matches!(words, 12 | 24)', '!matches!(words, 24)')
add('g-creator-count', G, 'if creators.len() != 1 {', 'if creators.len() > 1 {')
add('g-creator-count-two', G, 'if creators.len() != 1 {', 'if creators.len() < 1 {')
add('g-helper-holds-ok', G, '(role.kind == PlanRoleKind::Helper && !held.is_empty())', '(false)')
add('g-heir-empty-ok', G, '''                    || (matches!(
                        role.kind,
                        PlanRoleKind::Heir | PlanRoleKind::Gift | PlanRoleKind::Cosigner
                    ) && held.is_empty())''', '')
add('g-held-dup-ok', G, 'if !seen.insert(*id) || (groups.is_some() && !by_id.contains_key(id)) {', 'if { seen.insert(*id); false } || (groups.is_some() && !by_id.contains_key(id)) {')
add('g-held-unknown-ok', G, 'if !seen.insert(*id) || (groups.is_some() && !by_id.contains_key(id)) {', 'if !seen.insert(*id) {')
add('g-rootchild-unlisted-ok', G, '''                        && used.contains(&group.id)
                        && !holdings.iter().any(|h| h.contains(&group.id))''', '''                        && used.contains(&group.id)
                        && false''')
add('g-seat-undeclared-group-ok', G, 'if groups.is_some() && !by_id.contains_key(group) {', 'if false {')
add('g-person-unknown-ok', G, 'if people.is_some_and(|ps| !ps.iter().any(|p| p.id == role.person)) {', 'if false {')
add('g-second-creator-role-ok', G, '''                || (role.kind != PlanRoleKind::Creator
                    && creators.iter().any(|r| r.person == role.person))''', '')
add('g-hot-letter-collision-ok', G, 'by_id.get(parent).and_then(|g| letter(g)) == Some(l)\n                            ||', 'by_id.get(parent).and_then(|g| letter(g)) == Some(l) && false\n                            ||')
add('g-hot-collide-others-ok', G, '''                            || bound
                                .values()
                                .filter(|&&id| id != group.id)
                                .any(|id| by_id.get(id).and_then(|g| letter(g)) == Some(l))''', '')
add('g-rootchild-index-lower', G, "if *root == group.id\n                        || (groups.len() == by_id.len() && !by_id.contains_key(root))", "if (groups.len() == by_id.len() && !by_id.contains_key(root))")
# holders
add('h-creator-roots-empty-ok', H, '''            if roots.is_empty() {
                return Err("regrown path has no root-attributed seat".into());
            }''', '')
add('h-gift-const-false', H, '''    Ok(Facts {
        seats: seat_rows,
        alone,
        needs,
        creator: verdict,
        gift,
    })''', '''    Ok(Facts {
        seats: seat_rows,
        alone,
        needs,
        creator: verdict,
        gift: false,
    })''')
add('h-gift-const-true', H, '''        creator: verdict,
        gift,
    })''', '''        creator: verdict,
        gift: true,
    })''')
add('h-budget-default-huge', H, '        PLAN_COLLABORATOR_STEPS\n    }', '        u32::MAX\n    }')
add('h-budget-default-small', H, '        PLAN_COLLABORATOR_STEPS\n    }', '        100\n    }')
add('h-union-check-removed', H, '''                    || !signs
                        .satisfied_precise(&all_people)
                        .map_err(|e| format!("union count failed: {e:?}"))?
                {
                    PlanFact::KnownUnderPlan(PlanAloneCell::Never)''', '''                {
                    PlanFact::KnownUnderPlan(PlanAloneCell::Never)''')
add('h-needs-person-order-rev', H, '        for (person_index, person) in graph.people.iter().enumerate() {\n            if !signs\n                .satisfied_precise(&person.closed)', '        for (person_index, person) in graph.people.iter().enumerate().rev() {\n            if !signs\n                .satisfied_precise(&person.closed)')
