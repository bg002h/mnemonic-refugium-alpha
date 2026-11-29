from pathlib import Path

p = Path("/scratch/code/shibboleth/mr-j3-parts/H-src/lost_text_h.rs")
t = p.read_text()
a = t.index("/// §5f *AT48*, \"<path> is that path")
b = t.index("/// §5f *AT48*, <letters>:")
new = '''/// §5f *AT48*, "<path> is that path's keys in summary words" (§7
/// `address`, *A path in words* and *Lists and groups*: "B", "2 of {B, C,
/// F}", "1 of {B, D} and E"): the path's keys only, read from the shape's
/// template tree `root` over the path's leaves `leaves` (node ids), each
/// key by the letter of its card seat (`map` the shape's mapping, `letters`
/// the card's seat map, the hot seat's child letter at the hot seat). A key
/// is its letter; a `multi` (any of its four forms) "<k> of {…}" with its
/// keys' letters; a `thresh` "<k> of {…}" with each of its branches on
/// the path, a branch of two or more parts in parentheses; a `tr()` key
/// path its internal key's letter; any other node its parts on the path
/// (an `and` both, an `or` the branch on the path); locks and hashes add
/// no word. The parts are joined by " and ".
pub fn h_path_words(
    root: &crate::tree::ENode,
    leaves: &std::collections::BTreeSet<u32>,
    map: &crate::paths::CardSeatMap,
    letters: &[u8],
) -> String {
    h_parts(root, leaves, map, letters).join(" and ")
}

/// [`h_path_words`]' parts of node `n` on the path.
fn h_parts(
    n: &crate::tree::ENode,
    leaves: &std::collections::BTreeSet<u32>,
    map: &crate::paths::CardSeatMap,
    letters: &[u8],
) -> Vec<String> {
    use crate::tree::EBody;
    let letter = |j: u8| {
        letters
            .get(usize::from(map.to_card(j)))
            .map_or('?', |x| crate::header::letter_char(*x))
            .to_string()
    };
    let on = leaves.contains(&n.id);
    match &n.body {
        EBody::KeyArg { index } if on => vec![letter(*index)],
        EBody::MultiKeys { k, indices } if on => {
            let keys: Vec<String> = indices.iter().map(|j| letter(*j)).collect();
            vec![format!("{k} of {{{}}}", keys.join(", "))]
        }
        EBody::Tr {
            internal_key,
            tree,
        } => {
            let mut v = Vec::new();
            if let (true, md_codec::tree::InternalKey::Slot(i)) = (on, internal_key) {
                v.push(letter(*i));
            }
            if let Some(t) = tree {
                v.extend(h_parts(t, leaves, map, letters));
            }
            v
        }
        EBody::Variable { k, children } => {
            let members: Vec<String> = children
                .iter()
                .map(|c| h_parts(c, leaves, map, letters))
                .filter(|p| !p.is_empty())
                .map(|p| {
                    if p.len() >= 2 {
                        format!("({})", p.join(" and "))
                    } else {
                        p.join(" and ")
                    }
                })
                .collect();
            if members.is_empty() {
                Vec::new()
            } else {
                vec![format!("{k} of {{{}}}", members.join(", "))]
            }
        }
        EBody::Children(c) => c
            .iter()
            .flat_map(|x| h_parts(x, leaves, map, letters))
            .collect(),
        _ => Vec::new(),
    }
}

'''
p.write_text(t[:a] + new + t[b:])

s = Path("/scratch/code/shibboleth/mr-j3-parts/H-src/sweep.rs")
u = s.read_text()
u = u.replace(
    "lost_text::h_path_words(&o.path.keys, &o.quorum, letters)",
    "words(&o.path)",
)
u = u.replace(
    "lost_text::h_path_words(&x.path.keys, &x.quorum, letters)",
    "words(&x.path)",
)
old = "    let letters = &card.seat_letters;\n"
assert old in u
u = u.replace(
    old,
    "    let letters = &card.seat_letters;\n"
    "    let shape = card.shape(k).ok()?;\n"
    "    let map = shape.card_seat_map();\n"
    "    let root = &shape.evaluator().walk().root;\n"
    "    let words = |p: &mr_codec::paths::Path| lost_text::h_path_words(root, &p.leaves, &map, letters);\n",
)
s.write_text(u)
print(u.count("words(&"))
