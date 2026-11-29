use mr_codec::{Network,template::{parse_template,Keys},walk::unit_walk};
fn main() {
    for text in [
        "wsh(multi(2,@0,@1))",
        "wsh(thresh(2,pk(@1),a:or_i(pk(@0),pk(@2)),s:pk(@3)))",
        "wsh(thresh(2,pk(@1),a:or_i(pk(@0),older(144)),s:pk(@2)))",
        "wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))",
    ] {
        match parse_template(text,Keys::Synthetic,Network::Signet) {
            Ok(t) => {
                let w=unit_walk(&t.descriptor).unwrap();
                println!("{text}: {:?}",mr_codec::hot::hot_seat_test(&w,t.typed_to_stored[&0]));
            }
            Err(e) => println!("{text}: parse {e}"),
        }
    }
}
