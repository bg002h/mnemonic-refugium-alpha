use mr_codec::{Network,template::{parse_template,Keys},walk::unit_walk,eval::{EpochAxis,Evaluator}};
fn main(){let text="wsh(and_v(v:multi(2,@0,@1,@2),or_i(older(144),older(288))))";
let t=parse_template(text,Keys::Synthetic,Network::Signet).unwrap();let w=unit_walk(&t.descriptor).unwrap();
let table=mr_codec::rows::writer_table(&w,EpochAxis::none(),vec![]).unwrap();
let e=Evaluator::from_walk(w,EpochAxis::none(),vec![]).unwrap();
println!("table={table:?}; member={:?}",e.member(0,0));}
