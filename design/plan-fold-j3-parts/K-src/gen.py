#!/usr/bin/env python3
"""Section K's edit blocks, from one source: writes K-src/red-blocks.md and
K-src/green-blocks.md (plan-edits grammar). Run from anywhere."""
from pathlib import Path

SRC = Path(__file__).resolve().parent
J3 = "alice's journal is kept with alice's kit notes and a card copy. If something is lost or stolen, read its first page"
AT72 = "Yearly: run `mr export` with every card of this set, retired ones included, run its scans, and move any late deposit to the live card"
AT52_BOB = "If any plate or signer of yours is lost or stolen, tell alice the same day, even if you rarely sign. If you cannot reach alice, tell bob"


def block(eid, path, op, *texts, lang=""):
    out = [f"#### Edit {eid}: `{path}` ({op})", ""]
    for t in texts:
        if not t.endswith("\n"):
            t += "\n"
        assert "\n````\n" not in "\n" + t, eid
        out.append("````" + lang)
        out.append(t.rstrip("\n"))
        out.append("````")
        out.append("")
    return "\n".join(out)


red = []
green = []

# ---------------------------------------------------------------- RED rows
red.append(block("R700", "crates/mr-cli/tests/fj3_common/mod.rs", "append",
                 (SRC / "fj3_common_k.rs").read_text(), lang="rust"))
red.append(block("R701", "crates/mr-cli/tests/fj3_kits.rs", "append",
                 (SRC / "fj3_kits_k.rs").read_text(), lang="rust"))

# m13a_create_kitnote_placement_creator_lines
red.append(block("R702", "crates/mr-cli/tests/m13a_create_kits.rs", "replace",
'''    // The block table ends every kit's notes.
    assert_eq!(n.last().unwrap(), "P: useless … zoo");
    assert_eq!(b.last().unwrap(), "P: useless … zoo");
''',
f'''    // The block table ends every kit's notes but for fold J slice J3's kit
    // lines after it (spec §5f *Kit notes*): AT72 and AT73 in the
    // creator's kit (a card with room), AT73 in the heir's.
    assert_eq!(
        n[n.len() - 3..],
        [
            "P: useless … zoo",
            "{AT72}",
            "{J3}",
        ]
    );
    assert_eq!(
        b[b.len() - 2..],
        [
            "P: useless … zoo",
            "{J3}",
        ]
    );
''', lang="rust"))

# m11_member_compromised_dest_order_text
red.append(block("R703", "crates/mr-cli/tests/m11_member.rs", "replace",
'''    let b = e.find("(b) a member of the new set").expect("(b)");
''',
'''    let b = e
        .find("(b) a member of this card's successor")
        .expect("(b)");
''', lang="rust"))

# fj2_t21 x4: the rehearsal line is followed by AT72 and AT73.
for n, var in [(704, "rsp"), (705, "rs"), (706, "rjs"), (707, "rjs2")]:
    red.append(block(f"R{n}", "crates/mr-cli/tests/fj2_t21.rs", "replace",
f'''    let notes = {var}.notes("alice");
    let last = notes.last().expect("Alice's notes").clone();
''',
f'''    let notes = {var}.notes("alice");
    // Fold J slice J3 (spec §5f *Kit notes*): AT72 and AT73 follow the
    // rehearsal line, last.
    assert_eq!(
        notes[notes.len() - 2..],
        [
            "{AT72}",
            "{J3}",
        ],
        "Alice's notes end with AT72 and AT73"
    );
    let last = notes[notes.len() - 3].clone();
''', lang="rust"))

# m10a_kitnote_placement_order (codec)
red.append(block("R708", "crates/mr-codec/tests/m10a_kits.rs", "replace",
'''            assert_eq!(&notes[i..], &table[..], "{}: block table last", kit.name);
''',
f'''            let j = i + table.len();
            assert_eq!(&notes[i..j], &table[..], "{{}}: block table", kit.name);
            // Fold J slice J3 (spec §5f *Kit notes*): after the block table,
            // AT52 in a co-signer's kit, then AT73 in every kit (no AT72: no
            // card here prints AT53).
            let mut j3 = Vec::new();
            if kit.role == Role::Cosigner {{
                j3.push("{AT52_BOB}");
            }}
            j3.push("{J3}");
            assert_eq!(&notes[j..], &j3[..], "{{}}: J3's kit lines last", kit.name);
''', lang="rust"))

# m11_golden snapshots: the destination rule's (b) and (c).
OLD_B = "  (b) a member of the new set, once it is in every kit, where such a path is open"
OLD_C = "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, as a waypoint: move it into (b) as soon as (b) is in every kit"
NEW_B = "  (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its command), once it is in every kit, in a shape that replaces a swept one or a shape it carries over, where such a path is open (take it with `mr address` on the successor)"
NEW_C = "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of yours outside every card, on a fresh seed made from nothing you hold, as a waypoint: move it into (b) as soon as (b) is in every kit"
for n, f in [(709, "cli_tests__m11_golden__member_hot_compromised_for_spend.snap"),
             (710, "cli_tests__m11_golden__pinned_constants.snap")]:
    red.append(block(f"R{n}", f"crates/mr-cli/tests/snapshots/{f}", "replace",
                     OLD_B + "\n" + OLD_C + "\n", NEW_B + "\n" + NEW_C + "\n"))

import sys
sys.path.insert(0, str(SRC))
import gen_7a  # noqa: E402
red.extend(gen_7a.blocks(block, SRC))

extra = SRC / "red-extra.md"
if extra.exists():
    red.append(extra.read_text().rstrip("\n") + "\n")

# -------------------------------------------------------------- GREEN code
green.append(block("K1", "crates/mr-codec/src/lost_text.rs", "append",
                   (SRC / "lost_text_k.rs").read_text(), lang="rust"))
green.append(block("K2", "crates/mr-codec/src/kits.rs", "replace",
'''            &card.successor_rehearsal,
        ));
    }
    Ok(notes)
}
''',
'''            &card.successor_rehearsal,
        ));
    }
    // Spec §5f *Kit notes* (fold J, slice J3, Build impact (9)): after every
    // line above, in this order, each when its condition holds: AT72 in a
    // creator's kit on a card whose notes print AT53, AT52 in a co-signer's
    // kit, AT73 in every kit; <creator> the first `creator` role's name in
    // `--role` order (`check_roles` refuses a second).
    if let Some(c) = roles.iter().find(|x| x.role == Role::Creator) {
        if r.role == Role::Creator && card.newer_card_notes {
            notes.push(crate::lost_text::AT72.to_owned());
        }
        if r.role == Role::Cosigner {
            let heirs: Vec<&str> = roles
                .iter()
                .filter(|x| x.role == Role::Heir)
                .map(|x| x.name.as_str())
                .collect();
            notes.push(crate::lost_text::at52(&c.name, &heirs));
        }
        notes.push(crate::lost_text::at73(&c.name));
    }
    Ok(notes)
}
''', lang="rust"))
green.append(block("K3", "crates/mr-codec/src/handout.rs", "replace",
'''        "  (b) a member of the new set, once it is in every kit, where such a path is open".into(),
        "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of \\
         yours outside every card, as a waypoint: move it into (b) as soon as (b) is in every kit"
            .into(),
''',
'''        // Spec §5f *The hot-device recipe per shape* (fold J, slice J3,
        // Build impact (10)): the (b) and (c) lines; the others unchanged.
        "  (b) a member of this card's successor (`mr lost-or-stolen` with `hot` prints its \\
         command), once it is in every kit, in a shape that replaces a swept one or a shape it \\
         carries over, where such a path is open (take it with `mr address` on the successor)"
            .into(),
        "  (c) when neither is ready before the thief can act, a plain cold single-sig wallet of \\
         yours outside every card, on a fresh seed made from nothing you hold, as a waypoint: \\
         move it into (b) as soon as (b) is in every kit"
            .into(),
''', lang="rust"))

# J1 guard: J3's kit lines are lines the guard allows.
green.append(block("K4", "crates/mr-cli/tests/fj1_guard.rs", "insert-before",
'''    // Fold J slice J2 (plan step F, Build impact (17)): AT26, "root <n>: you
''',
'''    // Fold J slice J3 (plan step K, Build impact (9)): AT72, AT52 and AT73,
    // kit notes four spaces in (`fj3_kit_outputs_gain_only_j3_lines` pins
    // where they stand).
    if crate::fj3_common::k_j3_kit_line(line) {
        return true;
    }
''', lang="rust"))
# J2 guard.
green.append(block("K5", "crates/mr-cli/tests/fj2_guard.rs", "insert-before",
'''        assert_eq!(
            hl, bl,
''',
'''        // Fold J slice J3 (plan step K, Build impact (9)): AT72, AT52 and
        // AT73 end the kits' notes at HEAD (`fj3_kit_outputs_gain_only_j3_lines`
        // pins where they stand); the base has none.
        hl.retain(|l| !crate::fj3_common::k_j3_kit_line(l));
''', lang="rust"))

# The 12 snapshot files: the J3 lines after the block table's last line.
SNAP = [
    ("gs__create_height31_out.txt", True, "alice"),
    ("m13a_fold_r5__3of5_create.txt", True, "alice"),
    ("m13a_fold_r5__block_table_seeds.txt", True, "alice"),
    ("m13a_fold_r5__decaying_create.txt", True, "alice"),
    ("m13a_fold_r5__nums_create.txt", True, "alice"),
    ("m13a_fold_r5__oh_create.txt", True, "alice"),
    ("m13a_fold_r5__oh_tr_create.txt", True, "alice"),
    ("m13a_fold_r5__older12_create.txt", True, "alice"),
    ("m13a_fold_r5__role_vault.txt", True, "vault"),
    ("m13a_fold_r5__stress_create.txt", True, "alice"),
    ("m13a_fold_r5__word1_abandon.txt", True, "alice"),
    ("pe__create_height8_out.txt", True, "alice"),
]
for k, (f, at72, who) in enumerate(SNAP, start=6):
    lines = []
    if at72:
        lines.append("    " + AT72)
    lines.append(f"    {who}'s journal is kept with {who}'s kit notes and a card copy. If something is lost or stolen, read its first page")
    green.append(block(f"K{k}", f"crates/mr-cli/tests/snapshots/{f}", "insert-after",
                       "    P: useless … zoo\n", "\n".join(lines) + "\n"))

gextra = SRC / "green-extra.md"
if gextra.exists():
    green.append(gextra.read_text().rstrip("\n") + "\n")

(SRC / "red-blocks.md").write_text("\n".join(red))
(SRC / "green-blocks.md").write_text("\n".join(green))
print(len(red), "red blocks;", len(green), "green blocks")
