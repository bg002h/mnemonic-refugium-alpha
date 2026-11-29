
// ---- step G: a path's keys in the shape summary's words (spec §5f AT43's <path>) ----

/// Step G (spec §5f *The triage*, item 5: AT43's \<path\>, "that path's
/// keys in the shape summary's words (§7 `address`, *A path in words*:
/// "B", "2 of {B, C, F}")"): the keys of `path`, a path of slot `slot` of
/// shape `k` of `card` as [`openings`] or [`shortfall`] gives it (its leaves
/// are node ids of the slot's tree), each key a card seat's letter (the hot
/// seat's: its child letter). A key is its letter; a `multi` "\<k\> of {B,
/// C, F}" (its keys in the order written); a hash "a hash preimage"; the
/// parts of an `and` joined by " and "; the branches an `or` keeps joined by
/// " or "; a `thresh` the path collapses (spec §7: one path) is the parts
/// of its children that every signing set of the path needs (each holding
/// one of the path's locks), then, of its other children, "\<k′\> of {…}"
/// with k′ its threshold less those, or their parts when k′ is their number;
/// an `or` within an `and`, and an `and` or an `or` within a list, in
/// parentheses (§7 `address`, *Lists and groups*); locks are left out.
/// "no key" when the path needs none.
pub fn path_key_words(card: &Card, k: usize, slot: usize, path: &Path) -> String {
    let Ok(shape) = card.shape(k) else {
        return "no key".to_owned();
    };
    let ev = shape.evaluator();
    let map = shape.card_seat_map();
    let Ok(tree) = ev.shape_tree(slot) else {
        return "no key".to_owned();
    };
    let letter = |j: u8| -> String {
        let i = map.to_card(j);
        match card.seat_letters.get(usize::from(i)) {
            Some(l) => char::from(b'A' + l).to_string(),
            None => format!("@{i}"),
        }
    };
    let locks: BTreeSet<u32> = path.locks.iter().map(|l| l.node).collect();
    match key_words(tree, path, &locks, &letter) {
        Some(w) if !w.text.is_empty() => w.text,
        _ => "no key".to_owned(),
    }
}

/// How a part of [`path_key_words`] is formed, for its parentheses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WordsKind {
    /// A key, a `multi`, a list or a hash: never in parentheses.
    Atom,
    /// Parts joined by " and ".
    And,
    /// Branches joined by " or ".
    Or,
}

/// A part of [`path_key_words`]: its words and how they are formed.
#[derive(Debug, Clone)]
struct KeyWords {
    text: String,
    kind: WordsKind,
}

/// `parts` joined by `sep` as a part of kind `kind`, each part of kind
/// `wrap` in parentheses; empty parts (a lock) left out; one part as it is.
fn joined(parts: Vec<KeyWords>, sep: &str, kind: WordsKind, wrap: WordsKind) -> KeyWords {
    let mut v: Vec<KeyWords> = parts.into_iter().filter(|p| !p.text.is_empty()).collect();
    if v.len() <= 1 {
        return v.pop().unwrap_or(KeyWords {
            text: String::new(),
            kind: WordsKind::Atom,
        });
    }
    let text = v
        .iter()
        .map(|p| {
            if p.kind == wrap {
                format!("({})", p.text)
            } else {
                p.text.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(sep);
    KeyWords { text, kind }
}

/// The parts joined as an `and` (an `or` part in parentheses).
fn and_of(parts: Vec<KeyWords>) -> KeyWords {
    joined(parts, " and ", WordsKind::And, WordsKind::Or)
}

/// The branches joined as an `or` (an `and` branch in parentheses).
fn or_of(parts: Vec<KeyWords>) -> KeyWords {
    joined(parts, " or ", WordsKind::Or, WordsKind::And)
}

/// The words of the part of `path` within node `n` ([`path_key_words`]);
/// `None` when no leaf or lock of the path is in `n`'s subtree.
fn key_words(
    n: &crate::tree::ENode,
    path: &Path,
    locks: &BTreeSet<u32>,
    letter: &dyn Fn(u8) -> String,
) -> Option<KeyWords> {
    use crate::tree::EBody;
    use md_codec::tag::Tag;
    let here = path.leaves.contains(&n.id);
    let atom = |text: String| KeyWords {
        text,
        kind: WordsKind::Atom,
    };
    match &n.body {
        EBody::KeyArg { index } => here.then(|| atom(letter(*index))),
        EBody::MultiKeys { k, indices } => here.then(|| {
            let keys: Vec<String> = indices.iter().map(|j| letter(*j)).collect();
            atom(format!("{k} of {{{}}}", keys.join(", ")))
        }),
        EBody::Hash256(_) | EBody::Hash160(_) => here.then(|| atom("a hash preimage".to_owned())),
        EBody::Lock(_) => (here || locks.contains(&n.id)).then(|| atom(String::new())),
        EBody::Empty => None,
        EBody::Tr { internal_key, tree } => {
            if path.key_path {
                if let md_codec::tree::InternalKey::Slot(i) = internal_key {
                    return here.then(|| atom(letter(*i)));
                }
                return None;
            }
            tree.as_deref()
                .and_then(|t| key_words(t, path, locks, letter))
        }
        EBody::Variable { k, children } => {
            let mut mand: Vec<KeyWords> = Vec::new();
            let mut rest: Vec<KeyWords> = Vec::new();
            for c in children {
                let Some(w) = key_words(c, path, locks, letter) else {
                    continue;
                };
                if locks.iter().any(|id| c.find(*id).is_some()) {
                    mand.push(w);
                } else {
                    rest.push(w);
                }
            }
            if mand.is_empty() && rest.is_empty() {
                return None;
            }
            let k_rest = usize::from(*k).saturating_sub(mand.len());
            let rest_words: Vec<KeyWords> =
                rest.into_iter().filter(|p| !p.text.is_empty()).collect();
            if k_rest > 0 && rest_words.len() > k_rest {
                let members: Vec<String> = rest_words
                    .iter()
                    .map(|p| {
                        if p.kind == WordsKind::Atom {
                            p.text.clone()
                        } else {
                            format!("({})", p.text)
                        }
                    })
                    .collect();
                mand.push(atom(format!("{k_rest} of {{{}}}", members.join(", "))));
            } else if k_rest > 0 {
                mand.extend(rest_words);
            }
            Some(and_of(mand))
        }
        EBody::Children(c) => {
            let parts = |v: &[crate::tree::ENode]| -> Vec<KeyWords> {
                v.iter()
                    .filter_map(|x| key_words(x, path, locks, letter))
                    .collect()
            };
            match n.tag {
                Tag::AndV | Tag::AndB => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| and_of(v))
                }
                Tag::TapTree | Tag::OrB | Tag::OrC | Tag::OrD | Tag::OrI => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| or_of(v))
                }
                Tag::AndOr if c.len() == 3 => {
                    let left = parts(&c[..2]);
                    let right = parts(&c[2..]);
                    if left.is_empty() && right.is_empty() {
                        return None;
                    }
                    let mut v = Vec::new();
                    if !left.is_empty() {
                        v.push(and_of(left));
                    }
                    v.extend(right);
                    Some(or_of(v))
                }
                _ => {
                    let v = parts(c);
                    (!v.is_empty()).then(|| and_of(v))
                }
            }
        }
    }
}
