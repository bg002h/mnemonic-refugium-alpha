use mr_codec::{eval::{self, EpochAxis, Evaluator}, guard, template::{self, Keys}, Network};

const ORIGINAL: &str = "wsh(and_v(v:multi(2,@0,@1,@2),or_i(older(144),older(288))))";
const REPLACEMENT: &str = "wsh(or_i(and_v(v:multi(2,@0,@1,@2),older(144)),and_v(v:multi(2,@3,@4,@5),older(288))))";
const REPEATED: &str = "wsh(or_i(and_v(v:multi(2,@0,@1,@2),older(144)),and_v(v:multi(2,@0,@1,@2),older(288))))";

fn probe() {
    for (label, text, admitted) in [
        ("original", ORIGINAL, false),
        ("replacement", REPLACEMENT, true),
        ("control", "wsh(sortedmulti(2,@0,@1,@2))", true),
    ] {
        println!("CASE {label}: {text}");
        let parsed = template::parse_template(text, Keys::Synthetic, Network::Signet).unwrap();
        println!("typed_to_stored={:?}", parsed.typed_to_stored);
        let analysis = eval::member_analysis(&parsed.descriptor.tree);
        println!("member_analysis={analysis:?}");
        let guard = guard::check_member_tree(&parsed.descriptor.tree, 0, 0);
        println!("check_member_tree={guard:?}");
        assert_eq!(analysis.passes(), admitted);
        assert_eq!(guard.is_ok(), admitted);
        let evaluator = Evaluator::new(&parsed.descriptor, EpochAxis::none(), vec![]).unwrap();
        println!("member_valid(0,0)={}", evaluator.member_valid(0, 0));
        // member_valid checks epoch/lock ranges only, not writer sanity.
        assert!(evaluator.member_valid(0, 0));
        if !admitted {
            assert_eq!(analysis.sanity_error.as_deref(), Some("Miniscript is malleable"));
            let reason = guard.unwrap_err().to_string();
            assert!(reason.contains("not sane miniscript: Miniscript is malleable"));
        } else {
            let paths = evaluator.member_key_sets(0, 0).unwrap();
            println!("member_key_sets={paths:?}");
            if label == "replacement" {
                assert_eq!(paths.len(), 2);
                for (i, (path, quorum)) in paths.iter().enumerate() {
                    let expected_keys: std::collections::BTreeSet<u8> = ((i * 3)..(i * 3 + 3)).map(|n| n as u8).collect();
                    assert_eq!(path.keys, expected_keys);
                    assert_eq!(path.locks.len(), 1);
                    assert_eq!(path.locks[0].value, if i == 0 { 144 } else { 288 });
                    match quorum {
                        mr_codec::paths::Quorum::Sets(sets) => {
                            assert_eq!(sets.len(), 3);
                            assert!(sets.iter().all(|s| s.len() == 2));
                        }
                        other => panic!("unexpected quorum {other:?}"),
                    }
                }
            }
        }
        println!("PASS {label}");
    }
    let repeated = template::parse_template(REPEATED, Keys::Synthetic, Network::Signet);
    println!("CASE reused_seats: {repeated:?}");
    assert!(repeated.is_err());
    println!("PASS reused_seats_rejected_by_template_lexer");
}

fn main() {
    std::thread::Builder::new().stack_size(mr_codec::par::STACK_BYTES)
        .spawn(probe).unwrap().join().unwrap();
}
