M = {}
def add(name, file, old, new, scope='lib', **kw):
    M[name] = dict(file=file, old=old, new=new, scope=scope, **kw)
P='plan_analysis/paths.rs'; H='plan_analysis/holders.rs'
add('q-tree-eq-walk', P, '    if tree != &walk.root\n        || tree != &ev.walk().root\n', '    if tree != &ev.walk().root\n')
add('q-tree-eq-evwalk', P, '    if tree != &walk.root\n        || tree != &ev.walk().root\n        || ev.template_id_limit()', '    if tree != &walk.root\n        || ev.template_id_limit()')
add('q-idlimit', P, '        || ev.template_id_limit() != walk.next_id\n', '')
add('q-axis', P, '        || ev.axis() != shape.axis\n', '')
add('q-slotcount', P, '        || ev.slot_count() != shape.rows.len() + 1\n', '')
add('q-rows', P, '''        || shape
            .rows
            .iter()
            .enumerate()
            .any(|(i, row)| ev.row(i + 1) != *row)
''', '')
add('q-unique-limit', P, '    tree.id < limit\n        && seen.insert(tree.id)', '    seen.insert(tree.id)')
add('q-unique-seen', P, '        && seen.insert(tree.id)\n', '        && { seen.insert(tree.id); true }\n')
add('q-map-dup-stored', P, '        && map.iter().copied().collect::<BTreeSet<_>>().len() == map.len()\n', '')
add('q-map-contains', P, '        && map.iter().all(|i| all.contains_key(i))', '        && true')
add('q-map-len', P, '        && map.len() == keys.len()\n', '')
add('q-map-contig', P, '        && keys.iter().copied().eq((0..map.len()).map(|i| i as u8))\n', '')
add('q-map-ids-unique', P, '        && mappings.iter().map(|m| m.id).collect::<BTreeSet<_>>().len() == mappings.len()\n', '')
add('q-map-stored-unique', P, '    all.len() == mappings.len()\n        &&', '    true\n        &&')
add('q-collapsed-code', P, 'Error::TooManyPaths(_) => (PlanIssueCode::CollapsedPathLimit, e.to_string()),', 'Error::TooManyPaths(_) => invariant("x"),')
add('q-count-err-default', P, '''            let count = count
                .map_err(|e| invariant(&format!("exact signing recurrence failed: {e:?}")))?
                .ok_or_else(|| {
                    invariant("a collapsed path has no signing witness with all its seats")
                })?;''', '''            let count = count.unwrap_or(None).unwrap_or(path.keys.len());''')
add('q-count-none-default', P, '''                .ok_or_else(|| {
                    invariant("a collapsed path has no signing witness with all its seats")
                })?;''', '''                .unwrap_or(path.keys.len());''')
add('q-lock-domain', P, '''                    .ok_or_else(|| invariant("lock value is outside its checked domain"))?,''', '''                    .unwrap_or_default(),''')
add('q-enum-other-err', P, '_ => invariant(&format!("checked slot-zero path evaluation failed: {e}")),', '_ => (PlanIssueCode::CollapsedPathLimit, e.to_string()),')
# holders-side translation sites
add('r-holder-count-default', H, '''                    .satisfied_precise(&person.closed)
                    .map_err(|e| format!("holder count failed: {e:?}"))?''', '''                    .satisfied_precise(&person.closed)
                    .unwrap_or(false)''')
add('r-union-count-default', H, '''                        .satisfied_precise(&all_people)
                        .map_err(|e| format!("union count failed: {e:?}"))?''', '''                        .satisfied_precise(&all_people)
                        .unwrap_or(false)''')
add('r-needs-count-default', H, '''                .satisfied_precise(&person.closed)
                .map_err(|e| format!("needs count failed: {e:?}"))?''', '''                .satisfied_precise(&person.closed)
                .unwrap_or(false)''')
add('r-limit-as-never', H, '''                            issues.unavailable(
                                at,
                                PlanIssueCode::CollaboratorLimit,
                                "collaborator search reached its candidate budget before a proof",
                            );
                            issues.fact(None, at)''', '''                            PlanFact::KnownUnderPlan(PlanAloneCell::Never)''')
add('r-budget-gt', 'spending.rs', 'if budget.is_some_and(|budget| steps >= budget) {', 'if budget.is_some_and(|budget| steps > budget) {')
add('r-budget-after', 'spending.rs', '''            if budget.is_some_and(|budget| steps >= budget) {
                return Err(CollaborationFailure::Limit(steps));
            }
            // Exact for every bounded draft run. The unbounded actual adapter
            // never uses this counter to terminate or classify its result.
            steps = steps.saturating_add(1);''', '''            steps = steps.saturating_add(1);
            if budget.is_some_and(|budget| steps >= budget) {
                return Err(CollaborationFailure::Limit(steps));
            }''')
add('r-counting-limit-gt', 'paths.rs', '    if a.len() > MAX_PATHS {\n        Err(CountingFailure::Limit)', '    if a.len() >= MAX_PATHS {\n        Err(CountingFailure::Limit)')
add('r-cross-limit-ge', 'paths.rs', 'if a.len().saturating_mul(b.len()) > MAX_PATHS {\n        return Err(CountingFailure::Limit);', 'if a.len().saturating_mul(b.len()) >= MAX_PATHS {\n        return Err(CountingFailure::Limit);')
add('r-cross-limit-off', 'paths.rs', 'if a.len().saturating_mul(b.len()) > MAX_PATHS {\n        return Err(CountingFailure::Limit);', 'if a.len().saturating_mul(b.len()) > MAX_PATHS * 2 {\n        return Err(CountingFailure::Limit);')
add('r-alt-limit-off', 'paths.rs', '    if a.len() > MAX_PATHS {\n        Err(CountingFailure::Limit)', '    if a.len() > MAX_PATHS * 2 {\n        Err(CountingFailure::Limit)')
