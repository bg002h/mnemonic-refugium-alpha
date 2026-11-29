//! `api::member_policy` (API §3.12): the registration policy `mr member --as policy`
//! prints. Fixtures: design/SPEC_mr_codec_api.md §3.12 *Fixtures* (signet).

use mr_codec::api::{
    self, ChainRequest, GuardRequest, KeyRequest, MemberRequest, Network, Outcome,
    RegistrationPolicy, ScriptedIo, SeatCheckRequest, SeedRequest, TipRequest,
};
use mr_codec::seatcheck;

const GCARD: &str = "mr1q2qyyter2scsqz8l40veqyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwcc7fysh2jx3q0s";
const REC0: &str = "@0=[9a6a2580/270028h/1h/0h]tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const REC1: &str = "@1=[5d388376/270028h/1h/1h]tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";
const PLATE0: &str = "@0=mk1qpe88wpqqsqs464za2dx5fvqlcpue0vssqygrqyqsqygpqyqsqyqgdv8eutaeecz7qknq3hrhwuhnmh73lskjz9v2ghy7gyfjmqank3knfxx mk1qpe88wppgwfe0xylqnymu87dk285xpcr597g4eyzh29tyvrw9ejqgqhkrlw43s0dmzrjhavp078mwhgwft5unnhzkumsmzh2ys08lyfdq";
const PLATE1: &str = "@1=mk1qplq0wpqqsqs464zafwn3qmklcpue0vssqygrqyqsqygrqyqsqyqgdv8eucqhdw0x6u65620g08tmhcu86w4a6jz8xu7jw49rgyrxvqy6c75 mk1qplq0wpp9fq27ft6c2shapn4vlvfgzszmv90fvh5r8gzfckx099fg9pwrdc7szuznkqum7msg7m4pgqsmv3ls8h9u5futln6j2m7t8pfq";
const GSC: &[&str] = &[
    "881b843e8775d317:@0=sc:f671-b294-bc16-fe0e-ecbb-5400-debe-d917",
    "881b843e8775d317:@1=sc:8d6b-b835-09b9-3411-13e5-e3be-dcd7-a193",
];
const D_CARD: &str =
    "mr1q6zplmdfkhnvk6rzyqzqzpqqgqggl74anyqyppqqxppsg2z7zf5639szhfcsdmq582gh67nvy4ll";
const A_CARD: &str = "mr1q2qgyter2sc5zz8l40veqyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc3e9cfazdr2smk";
const A_SEEDS: &str = "bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon,zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra";
const D_THEN_A_SC: &[&str] = &[
    "1c2ce1260fa3b10d:@0=sc:31c0-fc80-2f24-c545-cddf-da09-abc5-5615",
    "1c2ce1260fa3b10d:@1=sc:48a3-96b8-da2a-da7e-c99d-23cb-0543-0b68",
    "20ff6d4daf365b43:@0=sc:19fe-7dcb-19e4-0e41-65f8-027c-e55e-b8cb",
    "20ff6d4daf365b43:@1=sc:507d-f9c7-8e8b-a853-c32e-5f86-16cd-105e",
];

const V1_TEMPLATE: &str = "wsh(or_d(pk(@0/<0;1>/*),and_v(v:pkh(@1/<0;1>/*),after(1260000))))";
const V1_KEY0: &str = "[9a6a2580/270028'/1'/0']tpubDCCa6we38HRkaGX8Xt358NCHb2rmXZumb67Bh7JUP2nikAVaWnc6cQ4Ko2raVGuYmYTuQi7PiuvmvPPTdrsyWLydUyRuopMRyBXG3UCUZmZ";
const V1_KEY1: &str = "[5d388376/270028'/1'/1']tpubDCNt3mHoq5qgWM9DZioZUvebRTzW5HAC1fuYdGa81eKEkJvKjgcJqyY4SuxpQKE2SZ3LeUCLPvC5euRZLT8vzhLSHNLRQthM3h8gUvAJthn";

const T1: (u32, u32) = (324_700, 1_790_985_704);
const T2: (u32, u32) = (1_245_000, 2_343_165_704);
const T3: (u32, u32) = (330_000, 1_794_268_800);

fn on_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap()
}

fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

fn checks(v: &[&str]) -> SeatCheckRequest {
    SeatCheckRequest {
        seat_check: v.iter().map(|c| seatcheck::parse(c).unwrap()).collect(),
    }
}

fn tip((height, time): (u32, u32)) -> TipRequest {
    TipRequest {
        height,
        time,
        accept_tip: false,
    }
}

fn seeds_of(v: &str) -> SeedRequest {
    let mut r = SeedRequest::default();
    r.seeds = vec![v.to_owned()];
    r
}

fn v1() -> RegistrationPolicy {
    RegistrationPolicy {
        desc_template: V1_TEMPLATE.to_owned(),
        keys_info: s(&[V1_KEY0, V1_KEY1]),
    }
}

/// `R1`: the wallet's request on the GCARD Mint (spec §3.12 *Rows*).
fn r1() -> MemberRequest {
    MemberRequest {
        card: s(&[GCARD]),
        keys: KeyRequest {
            keys: s(&[PLATE0, PLATE1]),
            ..Default::default()
        },
        seat_checks: checks(GSC),
        epoch: 0,
        slot: 0,
        tip: tip(T1),
        guards: GuardRequest {
            min_lead: 180,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn call(req: MemberRequest) -> Outcome<Option<RegistrationPolicy>> {
    on_stack(move || {
        let mut io = ScriptedIo::new("");
        let o = api::member_policy(req, Network::Signet, &mut io);
        assert_eq!(io.stderr(), "", "nothing printed at once");
        o
    })
}

fn value(o: &Outcome<Option<RegistrationPolicy>>) -> Option<RegistrationPolicy> {
    o.result.as_ref().ok().and_then(|(_, v)| v.clone())
}

fn message(o: &Outcome<Option<RegistrationPolicy>>) -> String {
    o.result.as_ref().expect_err("a refusal").message.clone()
}

#[test]
fn api_member_policy_registration_value() {
    let o = call(r1());
    assert_eq!(o.code(), 0);
    assert_eq!(value(&o), Some(v1()));
    let out = o.stdout();
    let lines: Vec<&str> = out.lines().collect();
    let v = v1();
    assert!(lines.contains(&format!("policy template: {}", v.desc_template).as_str()));
    for (i, k) in v.keys_info.iter().enumerate() {
        assert!(lines.contains(&format!("policy key @{i}: {k}").as_str()));
    }
}

#[test]
fn api_member_policy_from_record_plates() {
    let o = on_stack(|| {
        let plates = api::record_plates(s(&[GCARD]), s(&[REC0, REC1]), Network::Signet).unwrap();
        let mut req = r1();
        req.keys.keys = plates;
        let mut io = ScriptedIo::new("");
        api::member_policy(req, Network::Signet, &mut io)
    });
    assert_eq!(o.code(), 0);
    assert_eq!(value(&o), Some(v1()));
}

#[test]
fn api_member_policy_refuses_records() {
    let mut req = r1();
    req.keys.keys = s(&[REC0, REC1]);
    let o = call(req);
    assert_eq!(o.code(), 1);
    assert_eq!(value(&o), None);
    assert_eq!(o.stdout(), "");
    assert!(
        message(&o).starts_with("seat @0, letter B: no seed and no plate given (record 1 at its path confirms a seat a seed fills, and never supplies its key here): "),
        "{}",
        message(&o)
    );
}

#[test]
fn api_member_policy_refuses_deadline_within_min_lead() {
    let mut req = r1();
    req.tip = tip(T2);
    let o = call(req);
    assert_eq!(o.code(), 1);
    assert_eq!(value(&o), None);
    assert_eq!(o.stdout(), "");
    let mut want = String::new();
    for l in [
        "this set may have addenda: 16 slots of room are free; an addendum card, if one exists, names set 881b843e8775d317; keep every card of this set together in every kit and give each to `mr` with `--card`",
        "mr: deadline: height 1,260,000 (estimated between 2044-07-09 and 2044-07-20): closer than --min-lead to the tip",
        "to spend from this member rather than hand it out, run `mr member` with `--for-spend`, which skips this guardrail",
        "why: a deadline already past or this close protects nothing",
        "override: --accept-deadline",
        "to hand out a member of this slot, take its epoch from `mr current mr1q2qyyter2scsqz8l40veqyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwcc7fysh2jx3q0s --network signet --height 1245000 --time 2343165704 --lead L --slot 0 --min-lead 180`",
    ] {
        want.push_str(l);
        want.push('\n');
    }
    assert_eq!(o.stderr().as_str(), want);

    let mut req = r1();
    req.tip = tip(T2);
    req.guards.min_lead = 30;
    let o = call(req);
    assert_eq!(o.code(), 0);
    assert_eq!(value(&o), Some(v1()));
}

#[test]
fn api_member_policy_refuses_compromised() {
    let mut req = r1();
    req.compromised = true;
    let o = call(req);
    assert_eq!(o.code(), 1);
    assert_eq!(value(&o), None);
    assert_eq!(o.stdout(), "");
    assert_eq!(message(&o), mr_codec::handout::COMPROMISED_MEMBER);
}

#[test]
fn api_member_policy_needs_keys() {
    let mut req = r1();
    req.keys = KeyRequest::default();
    req.seat_checks = SeatCheckRequest::default();
    let o = call(req);
    assert_eq!(o.code(), 2);
    assert_eq!(value(&o), None);
    assert_eq!(o.stdout(), "");
    assert_eq!(
        message(&o),
        "member needs the keys: --keys MK1_PLATES or --seeds -"
    );
}

#[test]
fn api_member_policy_kits_updated_either_case() {
    let base = || MemberRequest {
        card: s(&[D_CARD]),
        chain: ChainRequest { card: s(&[A_CARD]) },
        seeds: seeds_of(A_SEEDS),
        seat_checks: checks(D_THEN_A_SC),
        tip: tip(T3),
        guards: GuardRequest {
            min_lead: 180,
            ..Default::default()
        },
        epoch: 0,
        slot: 0,
        ..Default::default()
    };
    let want = Some(RegistrationPolicy {
        desc_template: "wsh(multi(2,@0/<34;35>/*,@1/<34;35>/*))".to_owned(),
        keys_info: v1().keys_info,
    });
    let mut upper = base();
    upper.kits_updated = Some("210BCC29B8E5662B".to_owned());
    let mut lower = base();
    lower.kits_updated = Some("210bcc29b8e5662b".to_owned());
    let (u, l) = (call(upper), call(lower));
    assert_eq!(u.code(), 0);
    assert_eq!(l.code(), 0);
    assert_eq!(u.stdout(), l.stdout());
    assert_eq!(u.stderr().as_str(), l.stderr().as_str());
    assert_eq!(value(&u), want);
    assert_eq!(value(&l), want);
    let n = call(base());
    assert_eq!(n.code(), 1);
    assert_eq!(value(&n), None);
    assert!(
        message(&n).starts_with("every kit must hold the card with digest 210bcc29b8e5662b before an address is taken from it: "),
        "{}",
        message(&n)
    );
}

#[test]
fn api_member_policy_refuses_beyond_horizon() {
    let mut req = r1();
    req.epoch = 1;
    let o = call(req);
    assert_eq!(o.code(), 1);
    assert_eq!(value(&o), None);
    assert_eq!(o.stdout(), "");
    assert!(
        message(&o).starts_with("epoch 1 is beyond the heir's default scan: "),
        "{}",
        message(&o)
    );
}
