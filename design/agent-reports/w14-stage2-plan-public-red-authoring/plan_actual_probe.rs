use mr_codec::api::{self, CreateRequest, Network, ScriptedIo};
fn run() {
    let rec1 = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
    let mut r = CreateRequest::default();
    r.template = Some("wsh(or_i(pk(@0),multi(2,@0,@1)))".into());
    r.preset = Some("none".into());
    r.height = Some(324_700); r.time = Some(1_790_985_704);
    r.no_other_cards_on_these_paths = true;
    r.keys.keys = vec![rec1.into()];
    r.role = vec!["alice=creator:B,P".into(), "bob=heir:P".into()];
    r.hot = Some("@0".into()); r.hot_child = Some("B:24".into());
    r.first_hot_child = vec!["B".into()];
    r.seeds.seeds = ["bacon", "zebra"].iter().map(|word| vec![*word;24].join(" ")).collect();
    let mut io=ScriptedIo::new("Alice's phone\n");
    let out=api::create_typed(r,Network::Signet,&mut io);
    println!("code={} failure={:?}",out.outcome.code(),out.failure_kind);
    if out.outcome.code()!=0 { println!("{}{}",io.stderr(),out.outcome.stderr().as_str()); }
    for kit in &out.kits { println!("{}: {:?}",kit.name,kit.refuges[0].needs); }
}
fn main() { std::thread::Builder::new().stack_size(mr_codec::par::STACK_BYTES).spawn(run).unwrap().join().unwrap(); }
