M = {}
M['seam-q-count-none-default'] = dict(file='plan_analysis/paths.rs', old='                .ok_or_else(|| {\n                    invariant("a collapsed path has no signing witness with all its seats")\n                })?;', new='                .unwrap_or(path.keys.len());', scope='lib')
