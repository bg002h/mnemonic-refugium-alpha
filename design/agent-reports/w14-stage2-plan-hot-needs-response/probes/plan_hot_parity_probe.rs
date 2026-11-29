use mr_codec::{api::{self, CreateRequest, ScriptedIo}, Network};

fn actual(template: Option<&str>) -> api::TypedOutcome {
    let mut req = CreateRequest::default();
    req.template_preset = template.is_none().then(|| "owner-heir".into());
    req.template = template.map(str::to_owned);
    req.preset = Some("none".into());
    req.height = Some(1_250_000);
    req.time = Some(1_800_000_000);
    req.no_other_cards_on_these_paths = true;
    req.keys.keys = vec!["@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn".into()];
    req.role = vec!["alice=creator:B".into(), "bob=heir:P".into()];
    req.hot = Some("@0".into());
    req.hot_child = Some("B:24".into());
    req.first_hot_child = vec!["B".into()];
    req.seeds.seeds = ["bacon", "zebra"].iter().map(|word| vec![*word;24].join(" ")).collect();
    let mut io = ScriptedIo::new("Alice's phone\n");
    let out = api::create_typed(req, Network::Signet, &mut io);
    println!("actual {} code={} kits={}", template.unwrap_or("owner-heir"), out.outcome.code(), out.kits.len());
    out
}

fn main() { std::thread::Builder::new().stack_size(mr_codec::par::STACK_BYTES).spawn(|| {
    let out=actual(None);assert_eq!(out.outcome.code(),0,"{}",out.outcome.stderr().as_str());
    let minted=out.outcome.result.as_ref().unwrap().1.as_ref().unwrap();
    let card=mr_codec::chunked::decode_strings(&minted.strings,Network::Signet).unwrap();
    println!("letters={:?}",card.seat_letters);
    for kit in out.kits {println!("{}: {:?}",kit.name,kit.refuges[0]);}
}).unwrap().join().unwrap();}
