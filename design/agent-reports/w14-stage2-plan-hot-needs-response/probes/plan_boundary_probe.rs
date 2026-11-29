use mr_codec::{Network, template::{parse_template, Keys}, walk::unit_walk, rows, eval::Row};

fn main() {
    for n in [16, 17] {
        let mut branch = format!("pk(@{})", n - 1);
        for i in (0..n-1).rev() { branch = format!("or_i(pk(@{i}),{branch})"); }
        let text = format!("wsh({branch})");
        let t = parse_template(&text, Keys::Synthetic, Network::Signet).unwrap();
        println!("threshold {n}: {:?}", unit_walk(&t.descriptor).map(|w| w.units.len()));
    }
    for start in [0, 16] {
        let keys = (start..start+16).map(|i| format!("@{i}")).collect::<Vec<_>>().join(",");
        let t = parse_template(&format!("wsh(multi(1,{keys}))"), Keys::Synthetic, Network::Signet).unwrap();
        println!("multi {start}: units={}, map={:?}", unit_walk(&t.descriptor).unwrap().units.len(), t.typed_to_stored);
    }
    let t = parse_template("wsh(and_v(v:pk(@0),older(144)))", Keys::Synthetic, Network::Signet).unwrap();
    let w = unit_walk(&t.descriptor).unwrap();
    for count in [31, 32] {
        let rows: Vec<Row> = (1..=count).map(|n| format!("set-wait:{n}").parse().unwrap()).collect();
        println!("rows {count}: {:?}", rows::writer_table(&w, mr_codec::eval::EpochAxis::default(), rows));
    }
}
