SU = "crates/mr-cli/src/lost_or_stolen/succ.rs"
CT = "crates/mr-codec/src/chain_text.rs"
M += [
    ("S-I1 need without hot child", SU, "    let need = seats.len() + usize::from(new_parent) + usize::from(hot_replaced);", "    let need = seats.len() + usize::from(new_parent);"),
    ("S-I1 what without hot child", CT, "        .chain(hot_child.then(|| \"the hot seat's new child\".to_owned()))\n", ""),
]
LT = "crates/mr-codec/src/lost_text.rs"
M += [
    ("front-I1 sibling takes md1", V, "    #[arg(long, value_name = \"mr1\", value_parser = crate::common::CardString { mr1_only: true, md1: false })]\n    pub sibling", "    #[arg(long, value_name = \"mr1\", value_parser = crate::common::CardString { mr1_only: false, md1: true })]\n    pub sibling"),
    ("front-I1 old hint text", LT, "if you have another mr1 card on these origin paths (one the command below takes as `--sibling`), run this again with each such mr1 card as `--sibling` before you make any seed; an md1 card names no letter: give it to the command below only", "if you have another card on these origin paths (one the command below takes as `--sibling`), run this again with each such card as `--sibling` before you make any seed"),
]
GO = "crates/mr-cli/src/lost_or_stolen/gone.rs"
M += [
    ("OG-I1 plan's old filter", GO, "            f.and_then(|f| f.iter().copied().find(|j| Some(*j) != hot))\n                .or_else(|| f.and_then(|f| f.first().copied()))\n                == Some(i)", "            f.and_then(|f| f.first().copied()) == Some(i)"),
]
CR = "crates/mr-cli/src/create.rs"
DE = "crates/mr-cli/src/decode.rs"
M += [
    ("M-I1 shape 0 table unmapped", CR, "        policy::table_lines(&ev, pol.marks.as_deref(), &source)\n            .into_iter()\n            .map(|l| mr_codec::card::in_card_seats(&l, &shape0_seats)),", "        policy::table_lines(&ev, pol.marks.as_deref(), &source),"),
    ("M-I1 shape 0 echo unmapped", CR, "        policy::echo_rows(&ev)\n            .into_iter()\n            .map(|l| mr_codec::card::in_card_seats(&l, &shape0_seats)),", "        policy::echo_rows(&ev),"),
    ("M-I2 M37 reverted", DE, "    if let Some(paths) = (!mapped)", "    if let Some(paths) = (card.shape_count() == 1)"),
]
M += [
    ("L-I2-1 AT40 root clause dropped", L, "            }) || (input.plain.contains(&Item::Root) && in_rl(h.entry.parent))\n", "            })\n"),
    ("L-I2-2 held hot seat ignores same_child", L, "                        if h.same_child {\n                            out.insert(h.seat);", "                        if true {\n                            out.insert(h.seat);"),
    ("L-I2-3 live cards keep retired addenda", L, "                    && !input.chain.is_retired(i)\n", ""),
    ("L-I2-4 copy all false", L, "    let copy: Vec<bool> = (0..n).map(|c| input.chain.dup_of(c).is_some()).collect();", "    let copy: Vec<bool> = (0..n).map(|_| false).collect();"),
    ("L-I2-5 -d hot gone ignores same_child", L, "            if h.same_child\n                && input.destroyed.contains(&Item::Hot)", "            if input.destroyed.contains(&Item::Hot)"),
    ("L-I2-6 ms1 plate of root-made never", L, "            let ms1_plate = !root_made || ms1_named;", "            let ms1_plate = !root_made;"),
]
M += [
    ("V-M20 hot_card ignores the addendum's base", V, "    if cards[0].header.is_addendum() {\n        mr_codec::lost::own_base_of(cards, 0).or(base)\n    } else {\n        Some(0)\n    }", "    Some(0)"),
]
