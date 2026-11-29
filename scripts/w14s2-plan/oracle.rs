// Spec fixture preflight only: existing codec primitives, never the proposed API.
// Mounted as a unit-test module in an isolated worktree by the spec gate.
use crate::api_stub::api::{self, plan::*};
use crate::eval::{EpochAxis, Evaluator, Lead, Tip};
use crate::paths::{LockKind, Quorum};
use crate::template::{parse_template, Keys};
use crate::{tree::ENode, Network};
use serde_json::Value;
use std::collections::BTreeSet;

fn data() -> Value {
    serde_json::from_str(include_str!("w14_plan_fixtures.json")).unwrap()
}
fn ev(text: &str, axis: EpochAxis) -> Evaluator {
    let parsed = parse_template(text, Keys::Synthetic, Network::Signet).unwrap();
    Evaluator::new(&parsed.descriptor, axis, Vec::new()).unwrap()
}
fn number(v: &Value) -> u64 {
    v.as_u64().unwrap()
}
fn qs(ev: &Evaluator, epoch: u64) -> Vec<usize> {
    ev.member_key_sets(epoch, 0)
        .unwrap()
        .iter()
        .map(|(p, _)| ev.min_signers_within(0, p, &p.keys).unwrap().unwrap())
        .collect()
}
fn ids(node: &ENode, out: &mut BTreeSet<u32>, bound: u32) {
    assert!(node.id < bound);
    assert!(out.insert(node.id), "duplicate existing walk ID");
    for child in node.children() {
        ids(child, out, bound);
    }
}

#[test]
fn w14_plan_preflight_signature() {
    let _signature: fn(&PlanRequest, Network) -> PlanAnalysis = api::analyze_create_plan;
    let catalogue = [
        PlanCatalogue::OwnerHeir,
        PlanCatalogue::OwnerHeirTr,
        PlanCatalogue::TwoOfThreeHeir,
        PlanCatalogue::TwoOfThreeHeirTr,
        PlanCatalogue::ThreeOfFiveTwoHeirs,
        PlanCatalogue::ThreeOfFiveTwoHeirsTr,
    ];
    assert_eq!(
        catalogue.len(),
        data()["catalogue"].as_array().unwrap().len()
    );
    let req = PlanRequest {
        id: PlanId(0),
        context: PlanInput::Declared(PlanContext::FirstCard),
        tip: PlanInput::Unentered,
        policy: PlanInput::Declared(PlanPolicy {
            room: None,
            horizon: None,
            min_lead_days: 30,
            accept_tip: false,
        }),
        refuges: Vec::new(),
        seats: PlanInput::Unentered,
        groups: PlanInput::Unentered,
        people: PlanInput::Unentered,
        roles: PlanInput::Unentered,
    };
    assert_eq!(req.clone(), req);
    assert_ne!(
        PlanInput::<Vec<PlanGroup>>::Unentered,
        PlanInput::Declared(Vec::new())
    );
    assert_ne!(PlanIndex::Undetermined, PlanIndex::Declared(0));
    assert_ne!(PlanOrigin::Earlier, PlanOrigin::Current);
    assert_eq!(PLAN_COLLABORATOR_STEPS, 65_536);
}

#[test]
fn w14_plan_preflight_catalogue() {
    let d = data();
    let fixtures = d["catalogue"].as_array().unwrap();
    assert_eq!(fixtures.len(), crate::app::create::TEMPLATE_PRESETS.len());
    for (fixture, (name, text, _)) in fixtures.iter().zip(crate::app::create::TEMPLATE_PRESETS) {
        assert_eq!(fixture["name"].as_str().unwrap(), name);
        let ev = ev(
            text,
            EpochAxis {
                delta_height: Some(52560),
                ..EpochAxis::none()
            },
        );
        let paths: Vec<Vec<u8>> = ev
            .member_paths(0, 0)
            .unwrap()
            .iter()
            .map(|p| p.keys.iter().copied().collect())
            .collect();
        assert_eq!(
            serde_json::to_value(&paths).unwrap(),
            fixture["paths"],
            "{name}"
        );
        assert_eq!(
            serde_json::to_value(qs(&ev, 0)).unwrap(),
            fixture["quorums"],
            "{name}"
        );
        let raw = parse_template(text, Keys::Synthetic, Network::Signet).unwrap();
        assert!(matches!(
            Evaluator::new(&raw.descriptor, EpochAxis::none(), Vec::new()),
            Err(crate::Error::DeltaMissing(_))
        ));
        let mut seen = BTreeSet::new();
        ids(&ev.walk().root, &mut seen, ev.template_id_limit());
        assert!(!seen.is_empty());
        let tip = Tip {
            height: 1250000,
            time: 1800000000,
        };
        assert_eq!(
            ev.try_first_receivable_epoch(
                tip,
                Lead {
                    blocks: 4320,
                    seconds: 2592000
                }
            )
            .unwrap(),
            Some(0)
        );
        assert_eq!(crate::rows::Preset::None.slots(&ev.walk().units), 1);
    }
}

#[test]
fn w14_plan_preflight_mapping() {
    let d = data();
    let m = &d["mapping"];
    let parsed = parse_template(
        m["first"].as_str().unwrap(),
        Keys::Synthetic,
        Network::Signet,
    )
    .unwrap();
    let map: Vec<(u32, u8)> = parsed.typed_to_stored.into_iter().collect();
    assert_eq!(serde_json::to_value(map).unwrap(), m["typed_to_stored"]);
    let mut locals = vec![vec![0u32, 1]];
    let mut counts = vec![ev(
        m["first"].as_str().unwrap(),
        EpochAxis {
            delta_height: Some(number(&m["first_delta_blocks"]) as u32),
            ..EpochAxis::none()
        },
    )
    .member_paths(0, 0)
    .unwrap()
    .len()];
    // These are independently specified canonical later strings, not a new
    // normalizer. The actual multi-shape normalization row is still owed.
    for source in m["later_canonical"].as_array().unwrap() {
        let text = source.as_str().unwrap();
        let parsed = parse_template(text, Keys::Synthetic, Network::Signet).unwrap();
        let mut local = vec![0; parsed.typed_to_stored.len()];
        for (stored, k) in parsed.typed_to_stored {
            local[usize::from(k)] = stored;
        }
        locals.push(local);
        counts.push(
            ev(text, EpochAxis::none())
                .member_paths(0, 0)
                .unwrap()
                .len(),
        );
    }
    assert_eq!(serde_json::to_value(locals).unwrap(), m["local_to_stored"]);
    assert_eq!(serde_json::to_value(counts).unwrap(), m["path_counts"]);
}

#[test]
fn w14_plan_preflight_timing() {
    let d = data();
    let t = &d["timing"];
    let base_tip = Tip {
        height: number(&t["height"]) as i64,
        time: number(&t["time"]) as i64,
    };
    let lead = Lead {
        blocks: number(&t["lead_blocks"]) as i64,
        seconds: number(&t["lead_seconds"]) as i64,
    };
    let axis = EpochAxis {
        delta_height: Some(52560),
        ..EpochAxis::none()
    };
    let custom = "wsh(or_i(and_v(v:pk(@0),after(1260000)),and_v(v:pkh(@1),after(1312560))))";
    let e = ev(custom, axis);
    for (i, height) in [base_tip.height, 1260000].into_iter().enumerate() {
        let epoch = e
            .try_first_receivable_epoch(Tip { height, ..base_tip }, lead)
            .unwrap()
            .unwrap();
        assert_eq!(epoch, number(&t["epochs"][i]));
        let locks: Vec<i64> = e
            .member_paths(epoch, 0)
            .unwrap()
            .iter()
            .map(|p| {
                p.locks
                    .iter()
                    .filter(|l| l.kind == LockKind::Height)
                    .map(|l| l.value)
                    .max()
                    .unwrap()
            })
            .collect();
        assert_eq!(serde_json::to_value(locks).unwrap(), t["locks"][i]);
    }
    assert_eq!(number(&t["reached_lead_days"]), 0);
    let reached = ev("wsh(and_v(v:pk(@0),after(1250100)))", axis);
    for height in [1250000, 1250100] {
        assert_eq!(
            reached
                .try_first_receivable_epoch(
                    Tip { height, ..base_tip },
                    Lead {
                        blocks: 0,
                        seconds: 0
                    }
                )
                .unwrap(),
            Some(0)
        );
        let paths = reached.member_paths(0, 0).unwrap();
        let lock = paths[0]
            .locks
            .iter()
            .find(|l| l.kind == LockKind::Height)
            .unwrap();
        assert_eq!(lock.value, 1250100);
        assert_eq!(lock.value <= height, height == 1250100);
    }
    let band = crate::tip::height_band(
        base_tip.height + number(&t["height_offset"]) as i64,
        base_tip,
    );
    let dates = t["band_seconds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| crate::tip::format_date(base_tip.time + number(s) as i64))
        .collect::<Vec<_>>();
    assert_eq!(vec![band.0, band.1], dates);
    assert_eq!(
        number(&t["wait_blocks"]) * 540,
        number(&t["wait_display_seconds"])
    );
    assert_eq!(
        crate::guard::delta_duration(&axis),
        t["delta_duration"].as_str().unwrap()
    );
    let height = number(&t["no_epoch_height"]) as i64;
    let e = ev("wsh(and_v(v:pk(@0),after(499999999)))", axis);
    assert_eq!(
        e.try_first_receivable_epoch(Tip { height, ..base_tip }, lead)
            .unwrap(),
        None
    );
}

#[test]
fn w14_plan_preflight_limits() {
    let d = data();
    let t = &d["threshold"];
    let subs: Vec<String> = (1..16).map(|i| format!("s:pk(@{i})")).collect();
    let e = ev(
        &format!("wsh(thresh(8,pk(@0),{}))", subs.join(",")),
        EpochAxis::none(),
    );
    let paths = e.member_key_sets(0, 0).unwrap();
    assert_eq!(paths.len(), 1);
    assert!(matches!(paths[0].1, Quorum::Groups { .. }));
    assert_eq!(qs(&e, 0), vec![number(&t["groups_quorum"]) as usize]);
    let subs: Vec<String> = (1..15).map(|i| format!("s:pk(@{i})")).collect();
    let e = ev(
        &format!("wsh(thresh(8,pk(@0),{},sln:older(144)))", subs.join(",")),
        EpochAxis::none(),
    );
    let mut actual: Vec<(bool, usize)> = e
        .member_key_sets(0, 0)
        .unwrap()
        .iter()
        .map(|(p, q)| {
            assert!(matches!(q, Quorum::Over));
            (
                p.is_lockless(),
                e.min_signers_within(0, p, &p.keys).unwrap().unwrap(),
            )
        })
        .collect();
    actual.sort_by_key(|(lockless, _)| !*lockless);
    assert_eq!(actual.len(), 2);
    assert_eq!(
        serde_json::to_value(actual.iter().map(|(_, q)| *q).collect::<Vec<_>>()).unwrap(),
        t["over_quorums"]
    );
    // Independent arithmetic, not a claim these arbitrary lock-set recurrences
    // are admissible public templates or prove the new route's DP bound.
    fn choose(n: u64, k: u64) -> u64 {
        (1..=k).fold(1, |v, i| v * (n - k + i) / i)
    }
    assert_eq!(choose(16, 8), number(&t["signing_sets"]));
    for c in t["combinations"].as_array().unwrap() {
        assert_eq!(choose(number(&c[0]), number(&c[1])), number(&c[2]));
    }
    for p in t["products"].as_array().unwrap() {
        assert_eq!(number(&p[0]) * number(&p[1]), number(&p[2]));
    }
}

#[test]
fn w14_plan_preflight_review_fixtures() {
    // Check concrete fixture inputs and independent set/order expectations.
    // The future analyzer's InvalidRoot/Regrow/Needs behavior is NOT executed.
    let d = data();
    let r = &d["review_fixtures"];
    let root = PlanId(number(&r["root_id"]));
    let children = r["child_ids"].as_array().unwrap();
    assert_eq!(children.len(), 2);
    assert_ne!(children[0], children[1]);
    let letter = r["child_letter"].as_str().unwrap().chars().next().unwrap();
    assert_eq!(letter, 'B');
    let cases = r["root_duplicates"].as_array().unwrap();
    assert_eq!(cases.len(), 4);
    for case in cases {
        let mut groups = Vec::new();
        for (i, child) in children.iter().enumerate() {
            let index = match case["indices"][i].as_u64() {
                None => PlanIndex::Undetermined,
                Some(n) => {
                    let base = u64::from(crate::bip85::GROWN_BASE + crate::bip85::GROWN_WINDOW);
                    assert!((base..base + u64::from(crate::bip85::GROWN_WINDOW)).contains(&n));
                    PlanIndex::Declared(u32::try_from(n).unwrap())
                }
            };
            let origin = match case["origins"][i].as_str().unwrap() {
                "Current" => PlanOrigin::Current,
                "Earlier" => PlanOrigin::Earlier,
                _ => panic!("bad origin fixture"),
            };
            groups.push(PlanGroup {
                id: PlanId(number(child)),
                letter: PlanInput::Declared(Some(letter)),
                origin: PlanInput::Declared(PlanSeedOrigin::RootChild {
                    root,
                    origin,
                    index,
                }),
            });
        }
        assert_ne!(groups[0].id, groups[1].id);
        assert_eq!(groups[0].letter, groups[1].letter);
        for g in &groups {
            assert!(
                matches!(g.origin, PlanInput::Declared(PlanSeedOrigin::RootChild { root: x, .. }) if x == root)
            );
        }
    }
    // Positive fixture reuses ONE group rather than two declarations.
    let reused = [PlanId(number(&children[0])); 2];
    assert_eq!(reused.into_iter().collect::<BTreeSet<_>>().len(), 1);
    let later = &r["regrow_later"];
    let e = ev(
        later["template"].as_str().unwrap(),
        EpochAxis {
            delta_height: Some(number(&later["delta_blocks"]) as u32),
            ..EpochAxis::none()
        },
    );
    let paths = e.member_paths(0, 0).unwrap();
    assert_eq!(
        serde_json::to_value(
            paths
                .iter()
                .map(|p| p.keys.iter().copied().collect::<Vec<_>>())
                .collect::<Vec<_>>()
        )
        .unwrap(),
        later["paths"]
    );
    let creator: BTreeSet<u8> = later["creator_seats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| number(v) as u8)
        .collect();
    assert!(!paths[0].keys.is_subset(&creator));
    assert!(paths[1].keys.is_subset(&creator));
    assert_eq!(number(&later["qualifying_path"]), 2);
    for case in r["needs_projection"].as_array().unwrap() {
        let groups = case["groups"].as_array().unwrap();
        assert_eq!(groups.len(), 2);
        assert_ne!(groups[0], groups[1]);
        let letters = case["letters"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap())
            .collect::<BTreeSet<_>>();
        assert_eq!(serde_json::to_value(letters).unwrap(), case["actual"]);
    }
    let hot = &r["neutral_hot_witness"];
    assert_eq!(hot["domain"], "neutral-projection-only");
    assert_eq!(hot["planned_groups"][0], hot["child_group"]);
    assert_ne!(hot["planned_groups"][0], hot["parent_group"]);
    let letters = [
        hot["child_letter"].as_str().unwrap(),
        hot["other_letter"].as_str().unwrap(),
    ]
    .into_iter()
    .collect::<BTreeSet<_>>();
    assert_eq!(
        serde_json::to_value(letters).unwrap(),
        hot["projected_letters"]
    );
    assert!(!hot["projected_letters"]
        .as_array()
        .unwrap()
        .contains(&hot["parent_letter"]));
}
