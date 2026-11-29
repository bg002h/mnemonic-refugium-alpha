#!/usr/bin/env python3
"""J3 plan review r1 fold, after replay 1: L I-2's leg 4 split by home. The
sweep-order line stays in `fj3_at47_chain_flags` (homed S; step O prints it);
the one-AT48-line check moves to `fj3_at48_chain_cards_order` (homed H).
Usage: fix_leg4.py <file holding chain_flags> <file holding at48_chain_cards_order>"""
import pathlib, sys
a, b = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
OLD = '''    // A card given twice is read once in the sweep order and AT48 too (J3
    // plan review r1 L I-2, row 4).
    let o = los_on(&[&n, &n], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!("sweep order: shape 0 of card {}", n.digest),
    );
    assert_eq!(
        out_lines(&o)
            .iter()
            .filter(|l| l.starts_with("you cannot sweep shape 0"))
            .count(),
        1,
        "one AT48 line:\\n{}",
        out(&o)
    );
'''
NEW = '''    // A card given twice is read once in the sweep order too (J3 plan
    // review r1 L I-2, row 4; its AT48 half is `fj3_at48_chain_cards_order`'s,
    // step H's).
    let o = los_on(&[&n, &n], "ms1@2 --held @0");
    exit(&o, 0);
    has_line(
        &out(&o),
        &format!("sweep order: shape 0 of card {}", n.digest),
    );
'''
s = a.read_text(); assert s.count(OLD) == 1, a; a.write_text(s.replace(OLD, NEW))
LEG = '''    // A card given twice prints its AT48 line once (J3 plan review r1 L I-2,
    // row 4's AT48 half): N with `--card <N's strings>`, `ms1@2 --held @0`.
    let n = n();
    let o = los_on(&[&n, &n], "ms1@2 --held @0");
    exit(&o, 0);
    assert_eq!(
        out_lines(&o)
            .iter()
            .filter(|l| l.starts_with("you cannot sweep shape 0"))
            .count(),
        1,
        "one AT48 line:\\n{}",
        out(&o)
    );
'''
s = b.read_text(); head = "fn fj3_at48_chain_cards_order() {\n"
assert s.count(head) == 1
i = s.index(head); j = s.index("\n}\n", i)
body = s[i:j]
if "let n = n();" in body:
    LEG = LEG.replace("    let n = n();\n", "")
b.write_text(s[: j + 1] + LEG + s[j + 1:])
print("ok", "n reused" if "let n = n();" in body else "n bound")
