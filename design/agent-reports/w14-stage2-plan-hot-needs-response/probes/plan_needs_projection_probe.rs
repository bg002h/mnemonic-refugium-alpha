use mr_codec::api::{self, Network};
const Q: api::plan::PlanTip = api::plan::PlanTip {id: api::plan::PlanId(900), height: 1250000, median_time: 1800000000};
const PLAN_KEY_B: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const PLAN_KEY_P: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";

fn actual_request() -> api::CreateRequest {
    let mut req = api::CreateRequest::default();
    req.template_preset = Some("owner-heir".into());
    req.preset = Some("none".into());
    req.height = Some(Q.height);
    req.time = Some(Q.median_time);
    req.keys.keys = vec![PLAN_KEY_B.into(), PLAN_KEY_P.into()];
    req.seat_map = Some("B,P".into());
    req.role = vec!["alice=creator:B".into(), "bob=heir:P".into()];
    req.no_other_cards_on_these_paths = true;
    req
}

fn actual_needs_request(same_letter: bool) -> api::CreateRequest {
    let mut req = actual_request();
    req.template_preset = None;
    req.template = Some("wsh(multi(2,@0,@1))".into());
    req.accept_typed_letter = vec!["@0".into(), "@1".into()];
    if same_letter {
        req.keys.keys[0] = PLAN_KEY_B.replace("9a6a2580", "00000000");
        req.seat_map = Some("B,B".into());
        req.same_seed = true;
        req.role = vec![
            "alice=creator:B#00000000,B#5d388376".into(),
            "bob=cosigner:B#5d388376".into(),
        ];
    } else {
        req.seat_map = Some("D,B".into());
        req.role = vec!["alice=creator:D,B".into(), "bob=cosigner:B".into()];
    }
    req
}


fn main() { std::thread::Builder::new().stack_size(mr_codec::par::STACK_BYTES).spawn(|| {
    for same in [false,true] {
        let mut io=api::ScriptedIo::new("");
        let typed=api::create_typed(actual_needs_request(same), Network::Signet, &mut io);
        println!("same={same}, code={}, kits={}", typed.outcome.code(), typed.kits.len());
        assert_eq!(typed.outcome.code(),0,"{}{}",io.stderr(),typed.outcome.stderr().as_str());
        assert_eq!(typed.kits.len(),2);
        for kit in typed.kits {println!("{}: {:?}",kit.name,kit.refuges[0].needs);}
    }
}).unwrap().join().unwrap(); }
