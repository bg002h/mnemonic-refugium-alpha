
#[test]
fn h_explore() {
    let show = |name: &str, o: &std::process::Output| {
        println!(
            "===== {name} exit {:?}\n--- stdout\n{}--- stderr\n{}",
            o.status.code(),
            out(o),
            err(o)
        );
    };
    let n = n();
    // r2 M-4: --held @0,@1,@2 on the no-plates run.
    let o = los_on(&[&n], "signer@0 ms1@0 --held @0,@1,@2");
    println!("r2M4 AT48 lines: {:?}", h_at48_lines(&o));
    // r3 M-2: `--seeds` with no value.
    let od = od();
    let o = los_on(&[&od], "--destroyed ms1@0 --destroyed signer@0 --held none");
    let older = out_lines(&o)
        .into_iter()
        .find(|l| l.starts_with("a deposit at another epoch"))
        .unwrap_or_default();
    println!("r3M2 older line: {older}");
    if !older.is_empty() {
        let mut a = h_fill(&older, 0, 0, H, &[], Some(&[od.plate(0)]));
        show("r3M2 typed --seeds empty", &mr(&a));
        a.retain(|x| x != "--seeds");
        show("r3M2 --seeds left out", &mr(&a));
    }
    // r4 N-1: OD's @0 plate's first string alone.
    let o = los_on(&[&od], "signer@0 --held @1");
    let l = h_at48_lines(&o)[0].clone();
    let p0 = od.plate(0);
    let first = p0.split_whitespace().next().unwrap().to_owned();
    show("r4N1 one string", &h_run(&l, 0, 0, H, &[words('C', 1)], Some(&[first])));
    // TL's member lines.
    let tl = h_tl();
    let o = los_on(&[&tl], "signer@0 --held @1");
    for l in h_at48_lines(&o) {
        let m = h_run(&l, 0, 0, H, &[words('C', 1)], Some(&[tl.plate(0)]));
        println!("TL run exit {:?}", m.status.code());
        for x in all(&m).lines().filter(|x| x.trim_start().starts_with("path @")) {
            println!("TL path line: {x}");
        }
    }
    let n2 = crate::fj1_common::n();
    let a = a(&n2);
    let sa = sa(&n2, &a);
    let o = los_on(&[&n2, &a, &sa], "signer@0 --held @1");
    let l = h_at48_lines(&o)[1].clone();
    let m = h_run(&l, 0, 0, H, &[words('C', 1)], Some(&[n2.plate(0), sa.plate(2), a.plate(3)]));
    println!("SA run exit {:?}", m.status.code());
    for x in all(&m).lines().filter(|x| x.trim_start().starts_with("path @")) {
        println!("SA path line: {x}");
    }
    // M-11: a runner who holds only the hot device: HN, hot child's seat
    // given by its mk1 plate only.
    let hn = hn();
    let o = los_on(&[&hn], "hot --held @1");
    let l = h_at48_lines(&o)[0].clone();
    show("M11 HN keys only", &h_run(&l, 0, 0, H, &[words('D', 1)], Some(&[hn.plate(0)])));
}
