use mr_codec::{Network, template::{parse_template, Keys}, walk::unit_walk, rows, eval::{EpochAxis, Row}};
fn main() {
 let t=parse_template("wsh(and_v(v:pk(@0),after(499999999)))",Keys::Synthetic,Network::Signet).unwrap();
 let w=unit_walk(&t.descriptor).unwrap();
 println!("units={:?}",w.units);
 let axis=EpochAxis{delta_height:Some(52560),..Default::default()};
 for text in ["keep shift:1","shift:1","shift:-1"] {
  let r:Row=text.parse().unwrap();
  println!("{text}: {:?}",rows::writer_table(&w,axis,vec![r]));
 }
}
