use mr_codec::{eval::{self, EpochAxis, Evaluator}, guard, hot, template::{self, Keys}, walk, Network};

fn main() {
    std::thread::Builder::new().stack_size(mr_codec::par::STACK_BYTES).spawn(|| {
        for (name, text, sane, rule) in [
            ("root-multisig", "wsh(multi(2,@0,@1,@2))", true, 2),
            ("multikey-branch", "wsh(or_i(pk(@0),multi(2,@1,@2)))", true, 3),
            ("enclosing-conjunction", "wsh(and_v(v:pk(@0),or_i(pk(@1),pk(@2))))", true, 4),
            ("threshold-hidden-original", "wsh(thresh(2,pk(@0),a:or_i(pk(@2),pk(@1)),s:pk(@3)))", false, 2),
            ("threshold-hidden-replacement", "wsh(thresh(2,pk(@0),a:or_d(pk(@2),pk(@1)),s:pk(@3)))", true, 2),
        ] {
            println!("CASE {name}: {text}");
            let parsed = template::parse_template(text, Keys::Synthetic, Network::Signet).unwrap();
            let analysis = eval::member_analysis(&parsed.descriptor.tree);
            let guard = guard::check_member_tree(&parsed.descriptor.tree, 0, 0);
            let walk = walk::unit_walk(&parsed.descriptor).unwrap();
            let hot = parsed.typed_to_stored[&2];
            let hot_result = hot::hot_seat_test(&walk, hot);
            println!("map={:?}; analysis={analysis:?}; guard={guard:?}",parsed.typed_to_stored);
            println!("hot typed2/stored{hot}: {hot_result:?}; units={:?}",walk.units);
            assert_eq!(analysis.passes(),sane);
            assert_eq!(guard.is_ok(),sane);
            assert!(matches!(hot_result,Err(mr_codec::Error::HotSeatTest{seat,rule:actual}) if seat==hot && actual==rule));
            let ev = Evaluator::new(&parsed.descriptor, EpochAxis::none(), vec![]).unwrap();
            println!("member_key_sets={:?}",ev.member_key_sets(0,0));
            println!("actual_cost={:?}",mr_codec::cost::tree_costs(&parsed.descriptor.tree));
            println!("PASS {name}");
        }
    }).unwrap().join().unwrap();
}
