use mr_codec::{api::{self, CreateRequest, ScriptedIo}, Network, template::{parse_template, Keys}, walk::unit_walk};

fn hot_shape(text: &str, hot: u32, want: Option<u8>) {
    let t = parse_template(text, Keys::Synthetic, Network::Signet).expect("valid structural probe template");
    let w = unit_walk(&t.descriptor).unwrap();
    let got = mr_codec::hot::hot_seat_test(&w, t.typed_to_stored[&hot]);
    match want {
        None => assert!(got.is_ok(), "{text}: {got:?}"),
        Some(want) => assert!(matches!(got, Err(mr_codec::Error::HotSeatTest{rule,..}) if rule == want), "{text}: {got:?}"),
    }
    println!("structural {text} hot={hot} => {got:?}");
}

fn actual(template: Option<&str>) -> api::TypedOutcome {
    let mut req = CreateRequest::default();
    req.template_preset = template.is_none().then(|| "owner-heir".into());
    req.template = template.map(str::to_owned);
    req.preset = Some("none".into());
    req.height = Some(324_700);
    req.time = Some(1_790_985_704);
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

fn run() {
    hot_shape("wsh(multi(2,@0,@1))", 0, Some(2));
    hot_shape("wsh(or_i(multi(2,@0,@1),pk(@2)))", 0, Some(3));
    hot_shape("wsh(and_v(v:pk(@2),or_i(pk(@0),pk(@1))))", 0, Some(4));
    hot_shape("wsh(thresh(2,pk(@1),a:or_i(pk(@0),pk(@2)),s:pk(@3)))", 0, Some(2));
    hot_shape("wsh(or_d(pk(@0),and_v(v:pkh(@1),after(1260000))))", 0, None);
    hot_shape("wsh(or_i(pk(@0),multi(2,@1,@2)))", 0, None);
    let out = actual(None);
    assert_eq!(out.outcome.code(), 0, "{}", out.outcome.stderr().as_str());
    assert_eq!(out.kits.len(), 2);
    for kit in &out.kits {
        assert_eq!(kit.refuges.len(), 1);
        let r = &kit.refuges[0];
        assert_eq!(r.paths.len(), 2);
        assert!(r.paths.iter().all(|p| p.quorum == 1));
        assert!(r.needs.is_empty());
        println!("actual kit={} paths={:?} needs={:?} alone={:?}", kit.name, r.paths.iter().map(|p|(&p.seats,p.quorum)).collect::<Vec<_>>(), r.needs, r.alone);
    }
    let rejected = actual(Some("wsh(multi(2,@0,@1))"));
    assert_ne!(rejected.outcome.code(), 0);
    assert!(rejected.kits.is_empty());
    assert!(rejected.outcome.stderr().as_str().contains("key must lie in a branch"), "{}", rejected.outcome.stderr().as_str());
    println!("actual multi2 rejected specifically by hot-seat rule2");
}

fn main() {
    std::thread::Builder::new().stack_size(mr_codec::par::STACK_BYTES).spawn(run).unwrap().join().unwrap();
}
