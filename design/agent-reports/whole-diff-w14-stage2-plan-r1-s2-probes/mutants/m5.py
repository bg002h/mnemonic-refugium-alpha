M = {}
M['gift-nolock-broad'] = dict(file='spending.rs', old='lockless |= opens_now && keys.is_subset(creator);', new='lockless |= keys.is_subset(creator);', scope='extra', filter='all()')
M['gift-subset-broad'] = dict(file='spending.rs', old='gifted |= !keys.is_disjoint(gift);', new='gifted |= keys.is_subset(gift);', scope='extra', filter='all()')
M['gift-any-creator-broad'] = dict(file='spending.rs', old='lockless |= opens_now && keys.is_subset(creator);', new='lockless |= opens_now && !keys.is_disjoint(creator);', scope='extra', filter='all()')
M['opens-time-ge-broad'] = dict(file='spending.rs', old='most(LockKind::Time).filter(|s| *s > tip.time)', new='most(LockKind::Time).filter(|s| *s >= tip.time)', scope='extra', filter='all()')
M['opens-wait-min-broad'] = dict(file='spending.rs', old='        .max();\n    if let Some(w) = wait {', new='        .min();\n    if let Some(w) = wait {', scope='extra', filter='all()')
M['opens-wait-seconds-1-broad'] = dict(file='spending.rs', old='LockKind::Seconds => Some(i128::from(l.value) * 512),', new='LockKind::Seconds => Some(i128::from(l.value)),', scope='extra', filter='all()')
M['project-letters-skip-root-broad'] = dict(file='spending.rs', old='            Some(root) => {\n                roots.entry(root).or_default().insert(letter?);\n            }', new='            Some(root) => {\n                roots.entry(root).or_default().insert(letter?);\n                letters.extend(letter);\n            }', scope='extra', filter='all()')
M['project-groups-sorted-broad'] = dict(file='spending.rs', old='        held_groups: groups,\n        held_letters', new='        held_groups: { let mut g = groups; g.sort(); g },\n        held_letters', scope='extra', filter='all()')
