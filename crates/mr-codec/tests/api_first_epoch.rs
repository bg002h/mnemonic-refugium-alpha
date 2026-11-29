//! `api::first_receivable_epoch` (API §3.10): the first receivable epoch of a
//! card's shape. Fixtures are signet cards made from the published test seeds
//! bacon, zebra, flag and gas (design/SPEC_mr_codec_api.md §3.10 *Fixtures*).

use mr_codec::api::{
    self, AddressRequest, FirstReceivableEpochRequest, Network, Outcome, ScriptedIo, TipRequest,
};
use mr_codec::seatcheck;

const A_CARD: &[&str] =
    &["mr1q2qgyter2sc5zz8l40veqyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc3e9cfazdr2smk"];
const B_CARD: &[&str] = &[
    "mr1ljpvcqsqzs3zzpqrmx9u34gvgqzpzrrz4hl27ejqpqqgqpsg5z6pxn2yk9jyvwpj3ln5ke",
    "mr1ljpvcqsgqsgyqqcyerqs3fnfwdsqp4rkq97vgcl39qpqkrtrn5hfcsdmq988lfys5kgak0",
];
const C_CARD: &[&str] = &[
    "mr1l74ywqsqzs3rz7g65xzqg3vyzqqsqs3latmxgpqqgqpsfxd9kcqe9vu7h7jkjqk8",
    "mr1l74ywqsgpgfzy95zdx5fvqyppqqxppsg2z7zf5639szhfcsdmqq430vz6smc969n",
];
const D_CARD: &[&str] =
    &["mr1q6zplmdfkhnvk6rzyqzqzpqqgqggl74anyqyppqqxppsg2z7zf5639szhfcsdmq582gh67nvy4ll"];
const S_CARD: &[&str] = &[
    "mr1lrnvlqsq2c4kn67ud2p6hlpqlak5mtektdpsgyter2sc5zz9040vs23ctzjh7f68gh",
    "mr1lrnvlqsvsqprqsyyqqcyc9zv6tkcqzvu7qz7zf5639srrr7y5qq8695rpyvc52a4",
];
const N_CARD: &[&str] =
    &["mr1q2qy9ter2sl4czpgzqq3latmxgqyppqqxppsg2z7zf5639szhfcsdmqnxcpdkujnal54"];
const T_CARD: &[&str] =
    &["mr1q2qyzgq7zvuqzqqgl74anyqyppqqxpxpgnxjak66f6gqqhsjdx5fvq46wyrwcv33p3tuxx5va5"];
const A_SEEDS: &str = "bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon,zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra";
const B_SEEDS: &str = "bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon,flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag,gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas gas,zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra";
const C_SEEDS: &str = "bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon,zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra";
const S_SEEDS: &str = "bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon,flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag flag";
const N_SEEDS: &str = "bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon,zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra";
const T_SEEDS: &str = "bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon bacon,zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra zebra";
const A_SC: &[&str] = &[
    "20ff6d4daf365b43:@0=sc:19fe-7dcb-19e4-0e41-65f8-027c-e55e-b8cb",
    "20ff6d4daf365b43:@1=sc:507d-f9c7-8e8b-a853-c32e-5f86-16cd-105e",
];
const B_SC: &[&str] = &[
    "93f0764514af303c:@0=sc:3442-831f-3262-d3da-9514-99c7-0951-8dbd",
    "93f0764514af303c:@1=sc:30be-9407-6c07-9d5b-6c63-66e2-04d7-57c9",
    "93f0764514af303c:@2=sc:3f2c-1308-b384-37d3-0c21-88f4-af34-c011",
    "93f0764514af303c:@3=sc:b448-212e-4289-bc4d-dc24-9a8d-fb1b-c97c",
];
const C_SC: &[&str] = &[
    "b2b67d85ca0db6dc:@0=sc:a8e3-3e0d-b5fe-d611-cf4b-089d-1ad2-a15b",
    "b2b67d85ca0db6dc:@1=sc:0dd9-86cf-a2d6-0233-ccb4-ff19-3df4-3385",
];
const N_SC: &[&str] = &[
    "e15321706aebd949:@0=sc:31df-7a06-abc3-5fdf-d1e3-fdfa-4d61-c2ba",
    "e15321706aebd949:@1=sc:95fc-5700-4fcc-55d2-9993-17af-b5d0-b548",
];
const T_SC: &[&str] = &[
    "0065dd9c317c7232:@0=sc:cb1d-3dc5-9dee-8e84-a172-8c7c-2693-f54a",
    "0065dd9c317c7232:@1=sc:633a-b378-2019-c2fb-61e7-7e83-22d1-024a",
];
const D_THEN_A_SC: &[&str] = &[
    "1c2ce1260fa3b10d:@0=sc:31c0-fc80-2f24-c545-cddf-da09-abc5-5615",
    "1c2ce1260fa3b10d:@1=sc:48a3-96b8-da2a-da7e-c99d-23cb-0543-0b68",
    "20ff6d4daf365b43:@0=sc:19fe-7dcb-19e4-0e41-65f8-027c-e55e-b8cb",
    "20ff6d4daf365b43:@1=sc:507d-f9c7-8e8b-a853-c32e-5f86-16cd-105e",
];
const S_THEN_A_SC: &[&str] = &[
    "d1a7f4fd9c6bc373:@0=sc:8250-2ec3-bb6e-24c1-3880-c5a8-758c-a0bd",
    "d1a7f4fd9c6bc373:@1=sc:43f2-ee95-d55c-c106-9bcf-5a1d-e68b-3495",
    "20ff6d4daf365b43:@0=sc:19fe-7dcb-19e4-0e41-65f8-027c-e55e-b8cb",
    "20ff6d4daf365b43:@1=sc:507d-f9c7-8e8b-a853-c32e-5f86-16cd-105e",
];
const A_THEN_S_SC: &[&str] = &[
    "20ff6d4daf365b43:@0=sc:19fe-7dcb-19e4-0e41-65f8-027c-e55e-b8cb",
    "20ff6d4daf365b43:@1=sc:507d-f9c7-8e8b-a853-c32e-5f86-16cd-105e",
    "d1a7f4fd9c6bc373:@0=sc:8250-2ec3-bb6e-24c1-3880-c5a8-758c-a0bd",
    "d1a7f4fd9c6bc373:@1=sc:43f2-ee95-d55c-c106-9bcf-5a1d-e68b-3495",
];

/// One fixture card with its seeds, seat checks and set id.
#[derive(Clone, Copy)]
struct Fx {
    card: &'static [&'static str],
    seeds: &'static str,
    checks: &'static [&'static str],
    set: &'static str,
}

const A: Fx = Fx {
    card: A_CARD,
    seeds: A_SEEDS,
    checks: A_SC,
    set: "20ff6d4daf365b43",
};
const B: Fx = Fx {
    card: B_CARD,
    seeds: B_SEEDS,
    checks: B_SC,
    set: "93f0764514af303c",
};
const C: Fx = Fx {
    card: C_CARD,
    seeds: C_SEEDS,
    checks: C_SC,
    set: "b2b67d85ca0db6dc",
};
const N: Fx = Fx {
    card: N_CARD,
    seeds: N_SEEDS,
    checks: N_SC,
    set: "e15321706aebd949",
};
const T: Fx = Fx {
    card: T_CARD,
    seeds: T_SEEDS,
    checks: T_SC,
    set: "0065dd9c317c7232",
};

/// Runs `f` on a thread of `mr_codec::par::STACK_BYTES`, as section 2.5 asks.
fn on_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
    std::thread::Builder::new()
        .stack_size(mr_codec::par::STACK_BYTES)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap()
}

/// A chain card argument: one card's strings joined by one space.
fn chain_args(others: &[&[&str]]) -> Vec<String> {
    others.iter().map(|c| c.join(" ")).collect()
}

/// The call's outcome and the `ScriptedIo`'s stderr (the rows assert it empty).
fn first(
    card: &'static [&'static str],
    others: &'static [&'static [&'static str]],
    shape: Option<usize>,
    height: u32,
    time: u32,
    min_lead: Option<u32>,
) -> (Outcome<Option<u64>>, String) {
    on_stack(move || {
        let mut req = FirstReceivableEpochRequest {
            card: card.iter().map(|s| (*s).to_owned()).collect(),
            shape,
            tip: TipRequest {
                height,
                time,
                accept_tip: false,
            },
            ..Default::default()
        };
        req.chain.card = chain_args(others);
        if let Some(l) = min_lead {
            req.min_lead = l;
        }
        let mut io = ScriptedIo::new("");
        let out = api::first_receivable_epoch(req, Network::Signet, &mut io);
        (out, io.stderr().to_owned())
    })
}

/// `api::address`'s outcome at `epoch`, slot 0, index 0.
#[allow(clippy::too_many_arguments)]
fn addr(
    card: &'static [&'static str],
    others: &'static [&'static [&'static str]],
    seeds: &'static str,
    checks: &'static [&'static str],
    shape: Option<usize>,
    epoch: u64,
    height: u32,
    time: u32,
    min_lead: Option<u32>,
    kits_updated: Option<&'static str>,
) -> Outcome<Option<String>> {
    on_stack(move || {
        let tip = TipRequest {
            height,
            time,
            accept_tip: false,
        };
        let mut a = AddressRequest {
            card: card.iter().map(|s| (*s).to_owned()).collect(),
            epoch,
            slot: 0,
            index: 0,
            shape,
            tip,
            kits_updated: kits_updated.map(str::to_owned),
            ..Default::default()
        };
        a.chain.card = chain_args(others);
        a.seeds.seeds = vec![seeds.to_owned()];
        a.seat_checks.seat_check = checks
            .iter()
            .map(|c| seatcheck::parse(c).unwrap())
            .collect();
        if let Some(l) = min_lead {
            a.guards.min_lead = l;
        }
        let mut io = ScriptedIo::new("");
        api::address(a, Network::Signet, &mut io)
    })
}

/// `addr` with the card's own seeds and seat checks, no chain.
fn addr_fx(
    fx: Fx,
    shape: Option<usize>,
    epoch: u64,
    height: u32,
    time: u32,
    lead: Option<u32>,
) -> Outcome<Option<String>> {
    addr(
        fx.card,
        &[],
        fx.seeds,
        fx.checks,
        shape,
        epoch,
        height,
        time,
        lead,
        None,
    )
}

/// The value of a call's outcome (`None` on a refusal).
fn value(out: &Outcome<Option<u64>>) -> Option<u64> {
    match &out.result {
        Ok((_, v)) => *v,
        Err(_) => None,
    }
}

fn tip_text(height: u32, time: u32) -> String {
    format!(
        "{}\n",
        mr_codec::tip::tip_line(
            TipRequest {
                height,
                time,
                accept_tip: false
            }
            .tip()
        )
    )
}

/// The chain's AT1 note for set `set`, with its newline.
fn at1(set: &str) -> String {
    format!(
        "this set may have addenda: 16 slots of room are free; an addendum card, if one exists, names set {set}; keep every card of this set together in every kit and give each to `mr` with `--card`\n"
    )
}

fn has_line(text: &str, line: &str) -> bool {
    text.lines().any(|l| l == line)
}

/// What `addr` gives at the value minus one.
enum Below {
    Nothing,
    /// exit 1, this `mr:` line.
    Refused(&'static str),
    /// exit 0, this member line.
    Hands(&'static str),
}

/// One line of the value-row table.
struct Row {
    fx: Fx,
    shape: Option<usize>,
    height: u32,
    time: u32,
    min_lead: Option<u32>,
    value: Option<u64>,
    member: &'static str,
    below: Below,
}

/// Checks a value row.
fn check_row(row: &Row) {
    let (out, io_err) = first(
        row.fx.card,
        &[],
        row.shape,
        row.height,
        row.time,
        row.min_lead,
    );
    let label = format!(
        "{} {:?} at {}/{}",
        row.fx.set, row.shape, row.height, row.time
    );
    assert_eq!(out.code(), 0, "{label}: {}", &*out.stderr());
    assert_eq!(value(&out), row.value, "{label}");
    assert_eq!(out.stdout(), tip_text(row.height, row.time), "{label}");
    assert_eq!(&*out.stderr(), &at1(row.fx.set), "{label}");
    assert_eq!(io_err, "", "{label}");
    let e = row.value.unwrap();
    let at = addr_fx(row.fx, row.shape, e, row.height, row.time, row.min_lead);
    assert_eq!(at.code(), 0, "{label}: address at {e}: {}", &*at.stderr());
    assert!(
        has_line(&at.stdout(), row.member),
        "{label}: address at {e}: {}",
        at.stdout()
    );
    match row.below {
        Below::Nothing => {}
        Below::Refused(line) => {
            let b = addr_fx(row.fx, row.shape, e - 1, row.height, row.time, row.min_lead);
            assert_eq!(b.code(), 1, "{label}: address at {}", e - 1);
            assert!(has_line(&b.stderr(), line), "{label}: {}", &*b.stderr());
        }
        Below::Hands(line) => {
            let b = addr_fx(row.fx, row.shape, e - 1, row.height, row.time, row.min_lead);
            assert_eq!(
                b.code(),
                0,
                "{label}: address at {}: {}",
                e - 1,
                &*b.stderr()
            );
            assert!(has_line(&b.stdout(), line), "{label}: {}", b.stdout());
        }
    }
}

fn check_rows(rows: &[Row]) {
    for row in rows {
        check_row(row);
    }
}

/// A at 330,000: `Some(0)`, the tip line, the AT1 note, no `Io` call.
#[test]
fn api_first_epoch_outcome_lines() {
    let rows = [Row {
        fx: A,
        shape: None,
        height: 330000,
        time: 1794268800,
        min_lead: None,
        value: Some(0),
        member: r#"member (0, 0): chain 0, receive chain; shape 0 (id e147e6c5)"#,
        below: Below::Nothing,
    }];
    check_rows(&rows);
    let (out, io_err) = first(A_CARD, &[], None, 330_000, 1_794_268_800, None);
    assert_eq!(
        out.stdout(),
        "tip = 330,000, ≈ 2026-11-10; this must be the current tip\n"
    );
    assert_eq!(&*out.stderr(), &at1("20ff6d4daf365b43"));
    assert_eq!(io_err, "");
}

/// A, the 9 sweep tips.
#[test]
fn api_first_epoch_one_refuge_sweep() {
    let rows = [
        Row {
            fx: A,
            shape: None,
            height: 1255000,
            time: 2349268800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: A,
            shape: None,
            height: 1255199,
            time: 2349388200,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: A,
            shape: None,
            height: 1255200,
            time: 2349388800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: A,
            shape: None,
            height: 1255500,
            time: 2349568800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: A,
            shape: None,
            height: 1255680,
            time: 2349676800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: A,
            shape: None,
            height: 1255681,
            time: 2349677400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Refused(
                r#"mr: deadline: height 1,260,000 (estimated between 2044-07-14 and 2044-07-17): closer than --min-lead to the tip"#,
            ),
        },
        Row {
            fx: A,
            shape: None,
            height: 1259999,
            time: 2352268200,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Refused(
                r#"mr: deadline: height 1,260,000 (estimated between 2044-07-16 and 2044-07-16): closer than --min-lead to the tip"#,
            ),
        },
        Row {
            fx: A,
            shape: None,
            height: 1260000,
            time: 2352268800,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Refused(r#"mr: deadline: height 1,260,000 (reached): already past"#),
        },
        Row {
            fx: A,
            shape: None,
            height: 1260001,
            time: 2352269400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Refused(r#"mr: deadline: height 1,260,000 (reached): already past"#),
        },
    ];
    check_rows(&rows);
}

/// C at Mint and the shape 0 sweep.
#[test]
fn api_first_epoch_late_start_sweep() {
    let rows = [
        Row {
            fx: C,
            shape: None,
            height: 330000,
            time: 1794268800,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 36, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(
                r#"mr: deadline: height 330,001 (estimated between 2026-11-10 and 2026-11-10): closer than --min-lead to the tip"#,
            ),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 377561,
            time: 1822805400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 36, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(r#"mr: deadline: height 330,001 (reached): already past"#),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 377760,
            time: 1822924800,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 36, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(r#"mr: deadline: height 330,001 (reached): already past"#),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 377761,
            time: 1822925400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 36, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(r#"mr: deadline: height 330,001 (reached): already past"#),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 378061,
            time: 1823105400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 36, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(r#"mr: deadline: height 330,001 (reached): already past"#),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 378241,
            time: 1823213400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 36, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(r#"mr: deadline: height 330,001 (reached): already past"#),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 378242,
            time: 1823214000,
            min_lead: None,
            value: Some(2),
            member: r#"member (2, 0): chain 72, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(
                r#"mr: deadline: height 382,561 (estimated between 2027-11-08 and 2027-11-11): closer than --min-lead to the tip"#,
            ),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 382560,
            time: 1825804800,
            min_lead: None,
            value: Some(2),
            member: r#"member (2, 0): chain 72, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(
                r#"mr: deadline: height 382,561 (estimated between 2027-11-10 and 2027-11-10): closer than --min-lead to the tip"#,
            ),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 382561,
            time: 1825805400,
            min_lead: None,
            value: Some(2),
            member: r#"member (2, 0): chain 72, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(r#"mr: deadline: height 382,561 (reached): already past"#),
        },
        Row {
            fx: C,
            shape: Some(0),
            height: 382562,
            time: 1825806000,
            min_lead: None,
            value: Some(2),
            member: r#"member (2, 0): chain 72, receive chain; shape 0 (id fe8adba2)"#,
            below: Below::Refused(r#"mr: deadline: height 382,561 (reached): already past"#),
        },
    ];
    check_rows(&rows);
}

/// B shape 1, the 9 sweep tips.
#[test]
fn api_first_epoch_second_refuge_sweep() {
    let rows = [
        Row {
            fx: B,
            shape: Some(1),
            height: 430120,
            time: 1854340800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 2, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 430319,
            time: 1854460200,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 2, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 430320,
            time: 1854460800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 2, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 430620,
            time: 1854640800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 2, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 430800,
            time: 1854748800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 2, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 430801,
            time: 1854749400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 38, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Refused(
                r#"mr: deadline: height 435,120 (estimated between 2028-11-07 and 2028-11-10): closer than --min-lead to the tip"#,
            ),
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 435119,
            time: 1857340200,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 38, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Refused(
                r#"mr: deadline: height 435,120 (estimated between 2028-11-08 and 2028-11-09): closer than --min-lead to the tip"#,
            ),
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 435120,
            time: 1857340800,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 38, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Refused(r#"mr: deadline: height 435,120 (reached): already past"#),
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 435121,
            time: 1857341400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 38, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Refused(r#"mr: deadline: height 435,120 (reached): already past"#),
        },
    ];
    check_rows(&rows);
}

/// B and C at 330,000, each shape: `Some(0)`.
#[test]
fn api_first_epoch_shapes() {
    let rows = [
        Row {
            fx: B,
            shape: None,
            height: 330000,
            time: 1794268800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id 3fb05f4e)"#,
            below: Below::Nothing,
        },
        Row {
            fx: B,
            shape: Some(0),
            height: 330000,
            time: 1794268800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id 3fb05f4e)"#,
            below: Below::Nothing,
        },
        Row {
            fx: B,
            shape: Some(1),
            height: 330000,
            time: 1794268800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 2, receive chain; shape 1 (id 5d5343e5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: C,
            shape: Some(1),
            height: 330000,
            time: 1794268800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 2, receive chain; shape 1 (id 43b0fd23)"#,
            below: Below::Nothing,
        },
    ];
    check_rows(&rows);
}

/// `min_lead`: 30, 60 and 0.
#[test]
fn api_first_epoch_min_lead() {
    let rows = [
        Row {
            fx: A,
            shape: None,
            height: 1252000,
            time: 2347468800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Nothing,
        },
        Row {
            fx: A,
            shape: None,
            height: 1252000,
            time: 2347468800,
            min_lead: Some(60),
            value: Some(1),
            member: r#"member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Refused(
                r#"mr: deadline: height 1,260,000 (estimated between 2044-07-13 and 2044-07-19): closer than --min-lead to the tip"#,
            ),
        },
        Row {
            fx: A,
            shape: None,
            height: 1260000,
            time: 2352268800,
            min_lead: Some(0),
            value: Some(1),
            member: r#"member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Refused(r#"mr: deadline: height 1,260,000 (reached): already past"#),
        },
        Row {
            fx: A,
            shape: None,
            height: 1260001,
            time: 2352269400,
            min_lead: Some(0),
            value: Some(1),
            member: r#"member (1, 0): chain 66, receive chain; shape 0 (id e147e6c5)"#,
            below: Below::Refused(r#"mr: deadline: height 1,260,000 (reached): already past"#),
        },
    ];
    check_rows(&rows);
}

/// N: the anchor deadline, as `create` prints it.
#[test]
fn api_first_epoch_anchor_only() {
    let rows = [
        Row {
            fx: N,
            shape: None,
            height: 335680,
            time: 1797676800,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id 248fedcf)"#,
            below: Below::Nothing,
        },
        Row {
            fx: N,
            shape: None,
            height: 335681,
            time: 1797677400,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 34, receive chain; shape 0 (id 248fedcf)"#,
            below: Below::Hands(r#"member (0, 0): chain 0, receive chain; shape 0 (id 248fedcf)"#),
        },
        Row {
            fx: N,
            shape: None,
            height: 338000,
            time: 1799068800,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 34, receive chain; shape 0 (id 248fedcf)"#,
            below: Below::Hands(r#"member (0, 0): chain 0, receive chain; shape 0 (id 248fedcf)"#),
        },
    ];
    check_rows(&rows);
}

/// T: the time half of the lead.
#[test]
fn api_first_epoch_time_lock() {
    let rows = [
        Row {
            fx: T,
            shape: None,
            height: 335000,
            time: 1797408000,
            min_lead: None,
            value: Some(0),
            member: r#"member (0, 0): chain 0, receive chain; shape 0 (id 0a1b5436)"#,
            below: Below::Nothing,
        },
        Row {
            fx: T,
            shape: None,
            height: 335000,
            time: 1797408001,
            min_lead: None,
            value: Some(1),
            member: r#"member (1, 0): chain 34, receive chain; shape 0 (id 0a1b5436)"#,
            below: Below::Refused(
                r#"mr: deadline: time 1,800,000,000 (≈ 2027-01-15): closer than --min-lead to the tip"#,
            ),
        },
    ];
    check_rows(&rows);
}

/// B `Some(2)`: code 2, T14's lines, as `address`.
#[test]
fn api_first_epoch_shape_past_last() {
    let (out, io_err) = first(B_CARD, &[], Some(2), 330_000, 1_794_268_800, None);
    assert_eq!(out.code(), 2);
    assert_eq!(value(&out), None);
    assert_eq!(out.stdout(), "");
    let expected = format!(
        "{}mr: this card has 2 shapes: give `--shape` 0 … 1\nshape 0 (id 3fb05f4e): seats @0\nshape 1 (id 5d5343e5): seats @1, @2, @3\n",
        at1("93f0764514af303c")
    );
    assert_eq!(&*out.stderr(), &expected);
    assert_eq!(io_err, "");
    let a = addr(
        B_CARD,
        &[],
        B_SEEDS,
        B_SC,
        Some(2),
        0,
        330_000,
        1_794_268_800,
        None,
        None,
    );
    assert_eq!(&*out.stderr(), &*a.stderr());
}

/// A string with a bad checksum: code 1, `read_card`'s text, as `address`.
#[test]
fn api_first_epoch_card_refused() {
    const BAD: &[&str] =
        &["mr1q2qgyter2sc5zz8l40veqyppqqxpxpgnxjakqqn88sqhsjdx5fvq46wyrwc3e9cfazdr2smq"];
    let (out, io_err) = first(BAD, &[], None, 330_000, 1_794_268_800, None);
    assert_eq!(out.code(), 1);
    assert_eq!(value(&out), None);
    assert_eq!(out.stdout(), "");
    assert_eq!(
        &*out.stderr(),
        "mr: the mr1 checksum does not verify (mr repair corrects up to 4 substituted characters); the string has 75 characters, `mr1` included: a character left out or added fails the checksum and `mr repair` cannot correct it, so count the engraved characters and compare them with 75, and with the card length on your kit notes' digest line, where it has one (the `card length` line `mr create` or `mr upgrade` printed)\n"
    );
    assert_eq!(io_err, "");
    let a = addr(
        BAD,
        &[],
        A_SEEDS,
        &[],
        None,
        0,
        330_000,
        1_794_268_800,
        None,
        None,
    );
    assert_eq!(&*out.stderr(), &*a.stderr());
}

/// Height 500,000,000 and time 0: code 1, the tip check's texts, as `address`.
#[test]
fn api_first_epoch_tip_refused() {
    let cases: [(u32, u32, &str); 2] = [
        (
            500_000_000,
            4_294_967_295,
            "mr: tip height 500,000,000 is not a block height: a block height is below 500,000,000, and a value from 500,000,000 on is a unix time; did you swap `--height` and `--time`? give the tip's block height as `--height` and its median time past as `--time`\n",
        ),
        (
            330_000,
            0,
            "mr: tip time 0 (1970-01-01) is before this network's genesis block (2020-09-01, time 1,598,918,400): did you swap `--height` and `--time`? give the tip's median time past, unix seconds, as `--time`\n",
        ),
    ];
    for (height, time, line) in cases {
        let (out, io_err) = first(A_CARD, &[], None, height, time, None);
        assert_eq!(out.code(), 1, "{height}/{time}");
        assert_eq!(value(&out), None);
        assert_eq!(out.stdout(), "");
        assert_eq!(
            &*out.stderr(),
            &format!("{}{line}", at1("20ff6d4daf365b43")),
            "{height}/{time}"
        );
        assert_eq!(io_err, "");
        let a = addr_fx(A, None, 0, height, time, None);
        assert_eq!(&*out.stderr(), &*a.stderr(), "{height}/{time}");
    }
}

/// The largest lead and a tip past the last deadline: no epoch is
/// receivable, `Ok((0, None))`, code 0 and no `mr:` line (errata E89).
#[test]
fn api_first_epoch_none() {
    // The largest lead: exactly the AT1 note and the refusal.
    let (out, io_err) = first(
        A_CARD,
        &[],
        None,
        330_000,
        1_794_268_800,
        Some(4_294_967_295),
    );
    assert!(matches!(out.result, Ok((0, None))), "{:?}", out.result);
    assert_eq!(out.code(), 0);
    assert_eq!(out.stdout(), tip_text(330_000, 1_794_268_800));
    assert_eq!(&*out.stderr(), &at1("20ff6d4daf365b43"));
    assert_eq!(io_err, "");
    // A tip past the last deadline: the tip check's two warnings between them.
    let (out, io_err) = first(A_CARD, &[], None, 499_950_000, 4_294_967_295, None);
    assert!(matches!(out.result, Ok((0, None))), "{:?}", out.result);
    assert_eq!(out.code(), 0);
    assert_eq!(out.stdout(), tip_text(499_950_000, 4_294_967_295));
    let err = out.stderr();
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 3, "{}", &*err);
    assert!(err.starts_with(&at1("20ff6d4daf365b43")), "{}", &*err);
    assert!(lines[1].starts_with("warning: "), "{}", lines[1]);
    assert!(lines[2].starts_with("warning: "), "{}", lines[2]);
    assert!(!err.contains("mr: "), "{}", &*err);
    assert_eq!(io_err, "");
    // `address` at the largest lead: the last epoch refused on its deadline,
    // the next as "does not exist".
    let last = addr_fx(A, None, 9488, 330_000, 1_794_268_800, Some(4_294_967_295));
    assert_eq!(last.code(), 1);
    assert!(
        has_line(
            &last.stderr(),
            "mr: deadline: height 499,949,280 (estimated after the year 9999): closer than --min-lead to the tip"
        ),
        "{}",
        &*last.stderr()
    );
    let past = addr_fx(A, None, 9489, 330_000, 1_794_268_800, Some(4_294_967_295));
    assert_eq!(past.code(), 1);
    assert!(
        has_line(
            &past.stderr(),
            "mr: epoch 9489 does not exist on this card: the last valid epoch is 9,488 (spec §5)"
        ),
        "{}",
        &*past.stderr()
    );
    // `address` at the far tip: epoch 0 and the last epoch are both past.
    let first_e = addr_fx(A, None, 0, 499_950_000, 4_294_967_295, None);
    assert_eq!(first_e.code(), 1);
    assert!(
        has_line(
            &first_e.stderr(),
            "mr: deadline: height 1,260,000 (reached): already past"
        ),
        "{}",
        &*first_e.stderr()
    );
    let last_e = addr_fx(A, None, 9488, 499_950_000, 4_294_967_295, None);
    assert_eq!(last_e.code(), 1);
    assert!(
        has_line(
            &last_e.stderr(),
            "mr: deadline: height 499,949,280 (reached): already past"
        ),
        "{}",
        &*last_e.stderr()
    );
}

/// D and S first, A retired by S: `Some(0)`, code 0, no AT3/AT6; `address`
/// refuses them without the digest.
#[test]
fn api_first_epoch_chain_cards() {
    const AT3_D: &str = "mr: every kit must hold the card with digest 210bcc29b8e5662b before an address is taken from it: an heir whose kit lacks it never finds these funds. Give `--kits-updated 210bcc29b8e5662b` only after every holder has told you that `mr verify --digest 210bcc29b8e5662b` passed at their kit; mailing the card is not enough. To register this card on a signer to sign, run `mr member` with `--for-spend --as policy` instead: it needs no `--kits-updated`. To watch this card's funds, import the descriptors `mr export` prints, given every card of this set with `--card`: your node hands out no address from them, so that needs no `--kits-updated`";
    const AT3_S: &str = "mr: every kit must hold the card with digest 01adf5b910d2351e before an address is taken from it: an heir whose kit lacks it never finds these funds. Give `--kits-updated 01adf5b910d2351e` only after every holder has told you that `mr verify --digest 01adf5b910d2351e` passed at their kit; mailing the card is not enough. To register this card on a signer to sign, run `mr member` with `--for-spend --as policy` instead: it needs no `--kits-updated`. To watch this card's funds, import the descriptors `mr export` prints, given every card of this set with `--card`: your node hands out no address from them, so that needs no `--kits-updated`";
    const AT6_A: &str = "mr: card 2b69ebdc6a83abfc is retired: successor 01adf5b910d2351e replaces it; take addresses from the successor (`--kits-updated 01adf5b910d2351e`)";
    const NOTE_D: &str = "this set may have more addenda: 15 slots of room are free; an additional addendum card, if one exists, names set 20ff6d4daf365b43; keep every card of this set together in every kit and give each to `mr` with `--card`\n";
    const OTHERS_A: &[&[&str]] = &[A_CARD];
    const OTHERS_S: &[&[&str]] = &[S_CARD];
    let stdout = "tip = 330,000, ≈ 2026-11-10; this must be the current tip\n";
    let (h, t) = (330_000, 1_794_268_800);
    let d_first = first(D_CARD, OTHERS_A, None, h, t, None);
    let s_first = first(S_CARD, OTHERS_A, None, h, t, None);
    let a_retired = first(A_CARD, OTHERS_S, None, h, t, None);
    let d_note = NOTE_D.to_owned();
    let s_note = at1("d1a7f4fd9c6bc373");
    for ((out, io_err), note) in [
        (d_first, d_note),
        (s_first, s_note.clone()),
        (a_retired, s_note),
    ] {
        assert_eq!(out.code(), 0, "{}", &*out.stderr());
        assert_eq!(value(&out), Some(0));
        assert_eq!(out.stdout(), stdout);
        assert_eq!(&*out.stderr(), &note);
        assert_eq!(io_err, "");
    }
    let d = addr(
        D_CARD,
        OTHERS_A,
        A_SEEDS,
        D_THEN_A_SC,
        None,
        0,
        h,
        t,
        None,
        None,
    );
    assert_eq!(d.code(), 1);
    assert!(has_line(&d.stderr(), AT3_D), "{}", &*d.stderr());
    let d = addr(
        D_CARD,
        OTHERS_A,
        A_SEEDS,
        D_THEN_A_SC,
        None,
        0,
        h,
        t,
        None,
        Some("210bcc29b8e5662b"),
    );
    assert_eq!(d.code(), 0, "{}", &*d.stderr());
    let s = addr(
        S_CARD,
        OTHERS_A,
        S_SEEDS,
        S_THEN_A_SC,
        None,
        0,
        h,
        t,
        None,
        None,
    );
    assert_eq!(s.code(), 1);
    assert!(has_line(&s.stderr(), AT3_S), "{}", &*s.stderr());
    let s = addr(
        S_CARD,
        OTHERS_A,
        S_SEEDS,
        S_THEN_A_SC,
        None,
        0,
        h,
        t,
        None,
        Some("01adf5b910d2351e"),
    );
    assert_eq!(s.code(), 0, "{}", &*s.stderr());
    for given in [None, Some("2b69ebdc6a83abfc")] {
        let a = addr(
            A_CARD,
            OTHERS_S,
            A_SEEDS,
            A_THEN_S_SC,
            None,
            0,
            h,
            t,
            None,
            given,
        );
        assert_eq!(a.code(), 1);
        assert!(has_line(&a.stderr(), AT6_A), "{}", &*a.stderr());
    }
}

const F217: &[&str] = &[
    "mr1lqsw7psqqyyzq9q2tvywz2fds3cf2qqvzrss59uym6kmaml02m0h0zhqj2cdha570yu4j226qm28fmn26j3kuc",
    "mr1lqsw7psf4ulf0y034fxe4k9yeuvmpdwtdxlr6hmeu55qc4v87smzgz760gqapmuadl4jp7c0wkm9p7rwtzy7hv",
    "mr1lqsw7pshmxql8z6tu9y6asnyvjtc8wumgvxj8crjpxau3cwjja3k4quvpmd0267zgc3cnnp7f34wd5t8msw5f5",
    "mr1lqsw7psef649p6gjqe9tfz48syjqunz2vasl85le9572rjqpdvu3hu40hxhqe2f3nknavqm8nt8cmwdve5v",
];

/// The card's own warnings are written (step 4).
#[test]
fn api_first_epoch_card_warning() {
    let (out, _) = first(F217, &[], None, 330_000, 1_794_268_800, None);
    assert_eq!(out.code(), 0);
    assert_eq!(value(&out), Some(0));
    assert!(
        has_line(
            &out.stderr(),
            "warning: @0 and @1 share the origin path m/48'/1'/0'/2': mk1 plates cannot be told apart by path, so seating needs fingerprints or seeds (spec §4)"
        ),
        "{}",
        &*out.stderr()
    );
}

/// The value is the first card's evaluator over the set, not the last card's.
#[test]
fn api_first_epoch_chain_value_follows_first_card() {
    const OTHERS_A: &[&[&str]] = &[A_CARD];
    const OTHERS_D: &[&[&str]] = &[D_CARD];
    let (h, t) = (1_255_681, 2_349_677_400);
    let (d, _) = first(D_CARD, OTHERS_A, None, h, t, None);
    assert_eq!(value(&d), Some(0));
    let (a, _) = first(A_CARD, OTHERS_D, None, h, t, None);
    assert_eq!(value(&a), Some(1));
}

const S2_CARD: &[&str] = &[
    "mr1lewvyqsq2c4kn67ud2p6hlpqlak5mtektdpsgyter2sc5zz9h40vsepljr2qy7c06m",
    "mr1lewvyqsvsqprqsyyqqcyc9zv6tkcqzvu7qz7zf5639szpvxk88q7d4wj67ln3ma7",
];

/// Step 2 refuses on the first chain warning, with the code and text `address`
/// gives: S and S2 are two successors of A (AT7, a `Chain::warnings()` entry,
/// not a `Chain::read` error).
#[test]
fn api_first_epoch_chain_warning_refused() {
    const OTHERS: &[&[&str]] = &[A_CARD, S2_CARD];
    const TWO_SUCCESSORS: &str = "mr: two successors of card 2b69ebdc6a83abfc: 01adf5b910d2351e and 8cd2d65c637947e5; a set has one live chain: give only the cards of this set's chain, and ask the creator which successor is live";
    let (h, t) = (330_000, 1_794_268_800);
    let (out, io_err) = first(S_CARD, OTHERS, None, h, t, None);
    let failure = out.result.as_ref().expect_err("a refusal, not a value");
    assert_eq!(failure.code, 1);
    assert_eq!(value(&out), None);
    assert!(
        has_line(&out.stderr(), TWO_SUCCESSORS),
        "{}",
        &*out.stderr()
    );
    let a = addr(S_CARD, OTHERS, S_SEEDS, &[], None, 0, h, t, None, None);
    let a_failure = a.result.as_ref().expect_err("address refuses too");
    assert_eq!(a_failure.code, failure.code);
    assert_eq!(a_failure.message, failure.message);
    assert_eq!(&*a.stderr(), &*out.stderr());
    assert_eq!(io_err, "");
}
