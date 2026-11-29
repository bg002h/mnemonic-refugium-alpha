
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
