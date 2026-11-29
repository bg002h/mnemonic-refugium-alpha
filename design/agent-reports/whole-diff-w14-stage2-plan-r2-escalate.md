r2-esc: I-1 FIX-TEXT CHANGE, I-2 FIX-TEXT CHANGE, I-3 FIX-TEXT CHANGE (all three grades CONFIRMED Important; spec gaps G-1, G-2)

# PR130 r2 escalation: grade and fix texts for r2-s1 I-1, I-2, I-3 (Opus xhigh)

Target `eac8783f`, own detached worktree (removed after), Rust 1.85.0, `cargo nextest run --locked -p mr-codec
--test codec_tests`, never `--release`. Mutants applied verbatim from
`mutants.out/diff/crates__mr-codec__src__plan_analysis__graph.rs_line_{116_col_69,126_col_25,126_col_42,127_col_25,190_col_25,191_col_25}.diff`.

## (a) Grades: all three CONFIRMED Important

On the head each probe input gives exactly one issue, and that issue is the one each fix text names. So no probe
passes by accident. Their unmutated controls are known: `root_request(..,2)` Regrow, `root_request(..,3)` Regrow,
`hot_parent_request('M')` Holds, `root_hot_request()` Regrow. What each mutant does, reproduced (creator / alone):

| Mutant | Input | Head | Mutant |
|---|---|---|---|
| 116:69 | Root letter F | Invalid InvalidRoot groups.origin[2] | Known Regrow(1, 700:[B,D]); alone Alone, Alone |
| 116:69 | Root bound to seats[2] | Invalid InvalidRoot groups.origin[2] | Known NoHeldSeatOrRegrowPath; alone Never, Never |
| 126:25, 126:42 | RootChild root=999 | Invalid InvalidRoot groups.origin[1] | Known NoHeldSeatOrRegrowPath; alone With[301], Alone |
| 127:25 | root=999 and root=group(0) | Invalid InvalidRoot groups.origin[1] | both Known NoHeldSeatOrRegrowPath |
| 190:25 | hot parent undeclared | Invalid InvalidHot groups.origin[0] | Known NoHeldSeatOrRegrowPath; creator signs_nothing; hot seat with no holders |
| 191:25 | undeclared parent; Root 700 as parent | Invalid InvalidHot groups.origin[0] / [2] | Known NoHeldSeatOrRegrowPath / Known Regrow(1, 700:[B,D]) |

Each mutant removes one §5 rule: "A Root has no seat letter", "A root never fills a seat", "RootChild names that
Root", or "HotChild names an ordinary Independent or seated RootChild parent". Each one turns a graph that §2
defines as Invalid ("contradictory ... cannot describe the claimed structural plan") into known creator, alone
and seats facts. That includes a known negative W-LOUD verdict, which §6 forbids ("Missing provenance or
exhausted analysis cannot establish the negative case"), and invented Never cells, which §2 forbids ("never
become Never"). The likelihood test cannot lower the grade, because the code does not fail closed: it returns a
wrong known result. The grade is not Critical either: the code at `eac8783f` is correct, and the defect is a
missing test.

## (b) Fix texts: correct status, fact and index; they pin a code (and for F-1 a field) the spec does not decide

F-1, F-2 and F-3 run as written: each passes on the head, fails under its own mutants, and no other mutant
breaks it. What the spec decides they assert correctly:
- the status is `Invalid`, on `refuges[0].creator` (§4 table: creator needs the complete supported graph; §2:
  a dependent fact carries the original issues);
- the index is the declaration's own list index;
- for F-2 and F-3 the field is `groups.origin`, following §5's one location sentence ("InvalidHot at
  groups.origin and the HotChild's group-list index").

None of them asserts `refuge`, so nothing about the refuge is pinned. Two points are not decided by the spec:

**Spec gap G-1 (issue code).** §5 names no code for these rules: "A Root has no seat letter", "RootChild names
that Root", "HotChild names an ordinary Independent or seated RootChild parent" (all §5 paragraph 2) and "A root
never fills a seat" (paragraph 4). "These are InvalidRoot" sits in paragraph 3 and covers that paragraph's
index, uniqueness, mask, growth and T6 rules. "A declared structural contradiction is InvalidHot" sits in
paragraph 5 and covers the hot-seat test. For unknown references, §5 paragraph 1 says only "Unknown group
references ... are invalid", and TRACE `w14s2_plan_invalid` says they fail "with the named category" without
§5 naming one.
- Reading A, the group kind's code: InvalidRoot for Root/RootChild rules, InvalidHot for HotChild rules. This
  is the implementation, and paragraphs 3 and 5 read broadly support it.
- Reading B, InvalidGroups: the entry is a contradictory group declaration or an unknown group reference. This
  matches the implementation's own InvalidGroups at `seats.group` and `roles.held_groups` for unknown
  references, and the TRACE plan leg's list-based "unknown people report InvalidPeople".

Under reading B the head emits the wrong code, so the gap is a product question, not only a test question.

**Spec gap G-2 (F-1's field).** The spec does not say which field carries these two issues:
- Root with a letter. Reading A: `groups.origin` (the Root's declaration; the implementation). Reading B:
  `groups.letter`, the field that holds the forbidden value. The implementation already reports "independent
  group needs a letter" and "letter must be A through P" there.
- Root bound to a seat. Reading A: `groups.origin` at the Root's group index (the implementation). Reading B:
  `seats.group` at the binding's seat index, like "seat references an undeclared group". In F-1's fixture both
  indices are 2.

If the architect rules reading A on G-1 and G-2, F-1, F-2 and F-3 are exact as written, and the fold should use
them unchanged. Until then, the replacements below assert only what the spec decides and accept both readings.
They pass on the head and fail with exactly their own mutants (evidence below), and `cargo clippy --locked -p
mr-codec --test codec_tests -- -D warnings` is clean with them in.

### FIX-TEXT CHANGE I-1: replace F-1 (append to `w14s2_plan_root_hot`)
Follows §5 "A Root has no seat letter", "A root never fills a seat"; §2 Invalid; §4 creator prerequisites.
```rust
    // §5: a Root has no seat letter and never fills a seat; either alone makes the holder graph
    // Invalid at index 2 (the Root's group index; the bound seat is also seats[2]). §5 names no
    // code or field for these two rules (r2-esc spec gaps G-1, G-2): both readings are admitted.
    let root_issue = |req: &PlanRequest, fields: [&str; 2]| match &analyze(req).refuges[0].creator {
        PlanFact::Invalid(issues) => assert!(
            issues.iter().any(|i| i.input_index == Some(2)
                && matches!(i.code, PlanIssueCode::InvalidRoot | PlanIssueCode::InvalidGroups)
                && fields.contains(&i.field.as_str())),
            "{issues:?}"
        ),
        other => panic!("expected Invalid, got {other:?}"),
    };
    let mut root_letter = root_request("wsh(multi(2,@0,@1))", 2);
    entered(&mut root_letter.groups)[2].letter = PlanInput::Declared(Some('F'));
    root_issue(&root_letter, ["groups.origin", "groups.letter"]);
    let mut root_seated = root_request("wsh(multi(3,@0,@1,@2))", 3);
    entered(&mut root_seated.groups).remove(2);
    entered(&mut root_seated.seats)[2].group = PlanInput::Declared(PlanId(700));
    entered(&mut root_seated.roles)[1].held_groups = PlanInput::Declared(vec![group(0), group(1)]);
    root_issue(&root_seated, ["groups.origin", "seats.group"]);
```

### FIX-TEXT CHANGE I-2: replace F-2 (append to `w14s2_plan_invalid`)
Follows §5 "RootChild names that Root", "Unknown group references ... are invalid"; §2 Invalid.
```rust
    // §5: a RootChild must name a declared Root (undeclared id; a RootChild is not a Root). The
    // issue sits at the child's groups.origin; §5 names no code for it (r2-esc spec gap G-1).
    for target in [PlanId(999), group(0)] {
        let mut req = root_request("wsh(multi(2,@0,@1))", 2);
        if let PlanSeedOrigin::RootChild { root, .. } = entered(&mut entered(&mut req.groups)[1].origin) {
            *root = target;
        }
        match &analyze(&req).refuges[0].creator {
            PlanFact::Invalid(issues) => assert!(
                issues.iter().any(|i| i.field == "groups.origin"
                    && i.input_index == Some(1)
                    && matches!(i.code, PlanIssueCode::InvalidRoot | PlanIssueCode::InvalidGroups)),
                "{target:?}: {issues:?}"
            ),
            other => panic!("{target:?}: expected Invalid, got {other:?}"),
        }
    }
```

### FIX-TEXT CHANGE I-3: replace F-3 (append to `w14s2_plan_root_hot`)
Follows §5 "HotChild names an ordinary Independent or seated RootChild parent", the §5 hot location sentence
(groups.origin, HotChild group-list index), "Unknown group references ... are invalid"; §2 Invalid.
```rust
    // §5: a HotChild parent must be a declared Independent or seated RootChild. The issue sits at
    // the HotChild's groups.origin and group index (§5 hot location); its code is r2-esc gap G-1.
    let hot_issue = |req: &PlanRequest, index: usize| match &analyze(req).refuges[0].creator {
        PlanFact::Invalid(issues) => assert!(
            issues.iter().any(|i| i.field == "groups.origin"
                && i.input_index == Some(index)
                && matches!(i.code, PlanIssueCode::InvalidHot | PlanIssueCode::InvalidGroups)),
            "{issues:?}"
        ),
        other => panic!("expected Invalid, got {other:?}"),
    };
    let mut no_parent = hot_parent_request('M');
    entered(&mut no_parent.groups).pop();
    entered(&mut no_parent.roles)[0].held_groups = PlanInput::Declared(vec![]);
    hot_issue(&no_parent, 0);
    let mut root_parent = root_hot_request();
    if let PlanSeedOrigin::HotChild { parent, .. } = entered(&mut entered(&mut root_parent.groups)[2].origin) {
        *parent = PlanId(700);
    }
    hot_issue(&root_parent, 2);
```

### Evidence (one nextest run per state; F = original fix text, N = replacement)

| State | F-1 | N-1 | F-2 | N-2 | F-3 | N-3 |
|---|---|---|---|---|---|---|
| head `eac8783f` | PASS | PASS | PASS | PASS | PASS | PASS |
| 116:69 | FAIL | FAIL | PASS | PASS | PASS | PASS |
| 126:25 | PASS | PASS | FAIL | FAIL | PASS | PASS |
| 126:42 | PASS | PASS | FAIL | FAIL | PASS | PASS |
| 127:25 | PASS | PASS | FAIL | FAIL | PASS | PASS |
| 190:25 | PASS | PASS | PASS | PASS | FAIL | FAIL |
| 191:25 | PASS | PASS | PASS | PASS | FAIL | FAIL |

Which inputs kill which mutants (from the dumps): 116:69 by both F-1 inputs; 126:25 and 126:42 by root=999 only;
127:25 by both F-2 targets; 190:25 by the undeclared-parent input only (the self-parent case is still caught by
the third term); 191:25 by both F-3 inputs.

Not reported, as the brief directs: r2-s1 I-4..I-7, M-1..M-4, N-1, N-2 and all of r2-s2.
