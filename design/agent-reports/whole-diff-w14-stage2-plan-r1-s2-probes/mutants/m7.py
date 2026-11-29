M = {}
def add(name, file, old, new, scope='pub', **kw):
    M[name] = dict(file=file, old=old, new=new, scope=scope, **kw)
N='plan_analysis/normalize.rs'; G='plan_analysis/graph.rs'; I='plan_analysis/issues.rs'
add('l-missing-held-index', G, '''            let held = input(
                &role.held_groups,
                At::field("roles.held_groups").at(i),''', '''            let held = input(
                &role.held_groups,
                At::field("roles.held_groups").at(0),''')
add('l-missing-held-field', G, '''            let held = input(
                &role.held_groups,
                At::field("roles.held_groups").at(i),''', '''            let held = input(
                &role.held_groups,
                At::field("roles").at(i),''')
add('l-seat-group-field', G, 'if let Some(group) = input(&seat.group, At::field("seats.group").at(i), &mut problems) {', 'if let Some(group) = input(&seat.group, At::field("seats").at(i), &mut problems) {')
add('l-seat-undeclared-index', G, '''                    problems.invalid(
                        At::field("seats.group").at(i),
                        PlanIssueCode::InvalidGroups,
                        "seat references an undeclared group",''', '''                    problems.invalid(
                        At::field("seats.group"),
                        PlanIssueCode::InvalidGroups,
                        "seat references an undeclared group",''')
add('l-refuge-loc-index0', N, '''    At::field(field)
        .at(i)
        .in_refuge((req.refuges.iter().filter(|r| r.id == id).count() == 1).then_some(id))''', '''    At::field(field)
        .at(0)
        .in_refuge((req.refuges.iter().filter(|r| r.id == id).count() == 1).then_some(id))''')
add('l-refuge-loc-always-id', N, '''        .in_refuge((req.refuges.iter().filter(|r| r.id == id).count() == 1).then_some(id))''', '''        .in_refuge(Some(id))''')
add('l-refuge-loc-never-id', N, '''        .in_refuge((req.refuges.iter().filter(|r| r.id == id).count() == 1).then_some(id))''', '''        .in_refuge(None)''')
add('l-template-line', N, 'PlanTemplate::Custom(text) => at0.text(text.id, Some(1)),', 'PlanTemplate::Custom(text) => at0.text(text.id, Some(2)),')
add('l-template-source', N, 'PlanTemplate::Custom(text) => at0.text(text.id, Some(1)),', 'PlanTemplate::Custom(text) => at0.text(PlanId(0), Some(1)),')
add('l-group-origin-field', G, 'let at = At::field("groups.origin").at(i);\n            let declared_letter', 'let at = At::field("groups").at(i);\n            let declared_letter')
add('l-group-origin-index', G, 'let at = At::field("groups.origin").at(i);\n            let declared_letter', 'let at = At::field("groups.origin").at(0);\n            let declared_letter')
add('l-groups-missing-field', N, 'let groups = input(&req.groups, At::field("groups"), &mut group_issues).map(|groups| {', 'let groups = input(&req.groups, At::field("people"), &mut group_issues).map(|groups| {')
add('l-dup-id-index', N, '''            issues.invalid(
                At::field(field).at(i),
                PlanIssueCode::DuplicateId,''', '''            issues.invalid(
                At::field(field).at(0),
                PlanIssueCode::DuplicateId,''')
add('l-detail-propagation', I, '''            PlanFact::Invalid(issues) => Self {
                rank: 3,
                issues: issues.clone(),
            },''', '''            PlanFact::Invalid(issues) => Self {
                rank: 3,
                issues: issues.iter().take(1).cloned().collect(),
            },''')
add('i-add-no-dedup', I, '''        for issue in &other.issues {
            if !self.issues.contains(issue) {
                self.issues.push(issue.clone());
            }
        }''', '''        for issue in &other.issues {
            self.issues.push(issue.clone());
        }''')
