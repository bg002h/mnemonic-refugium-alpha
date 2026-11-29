use mr_codec::{cost, template::{self, Keys}, Network};

fn main() {
    std::thread::Builder::new().stack_size(mr_codec::par::STACK_BYTES).spawn(|| {
        for (name, text) in [
            ("original", "wsh(and_v(v:multi(2,@0,@1,@2),or_i(older(144),older(288))))"),
            ("replacement", "wsh(or_i(and_v(v:multi(2,@0,@1,@2),older(144)),and_v(v:multi(2,@3,@4,@5),older(288))))"),
        ] {
            let parsed = template::parse_template(text, Keys::Synthetic, Network::Signet).unwrap();
            let result = cost::tree_costs(&parsed.descriptor.tree);
            println!("{name} actual cost::tree_costs={result:?}");
            assert_eq!(result.is_ok(), name == "replacement");
        }
    }).unwrap().join().unwrap();
}
